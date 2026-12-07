//! Reloadable blocklist with bounded decompression and ordered IP lookup.

use std::net::IpAddr;

pub use tr_codec::blocklist::Range as IpRange;
use tr_codec::blocklist::{
    BIN_V3_PREFIX, encode_v3, lookup, merge_ranges, parse_text_line, parse_v3,
};
use tr_codec::gzip::{MAX_BLOCKLIST_BODY, decode_blocklist};
use tr_codec::{CodecError, IpAddr as CodecIp};

use crate::error::EngineError;

const MERGE_CHUNK: usize = 32_768;
pub const MAX_BLOCKLIST_RANGES: usize = 500_000;

/// A single-owner snapshot. An invalid reload leaves the prior snapshot intact.
#[derive(Debug, Default, Clone)]
pub struct Blocklist {
    enabled: bool,
    ranges: Vec<IpRange>,
    v6_start: usize,
}

impl Blocklist {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ranges: Vec::new(),
            v6_start: 0,
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Accepts plaintext, v3 binary, or their gzip-wrapped forms.
    pub fn reload(&mut self, bytes: &[u8]) -> Result<usize, EngineError> {
        let ranges = if bytes.starts_with(&[0x1f, 0x8b]) {
            match decode_blocklist(bytes) {
                Ok(body) => parse_ranges(body.as_slice())?,
                Err(CodecError::Invalid(_)) => parse_ranges(bytes)?,
                Err(error) => return Err(error.into()),
            }
        } else {
            parse_ranges(bytes)?
        };
        self.v6_start = v6_start(&ranges);
        self.ranges = ranges;
        Ok(self.ranges.len())
    }

    pub fn ranges(&self) -> &[IpRange] {
        &self.ranges
    }

    /// Build a merged IPv4+IPv6 blocklist from codec ranges, preserving `enabled`.
    pub fn from_codec_ranges(enabled: bool, ranges: impl IntoIterator<Item = IpRange>) -> Self {
        let ranges = merge_bounded(ranges);
        let v6_start = v6_start(&ranges);
        Self {
            enabled,
            ranges,
            v6_start,
        }
    }

    pub fn from_merged_ranges(
        enabled: bool,
        ranges: Vec<(std::net::Ipv4Addr, std::net::Ipv4Addr)>,
    ) -> Self {
        Self::from_codec_ranges(
            enabled,
            ranges.into_iter().map(|(first, second)| IpRange {
                first: CodecIp::V4(first.octets()),
                second: CodecIp::V4(second.octets()),
            }),
        )
    }

    pub fn encode_v3(&self) -> Vec<u8> {
        encode_v3(&self.ranges)
    }

    pub fn is_blocked(&self, ip: IpAddr) -> bool {
        if !self.enabled {
            return false;
        }
        let v4 = self.ranges.get(..self.v6_start).unwrap_or_default();
        let v6 = self.ranges.get(self.v6_start..).unwrap_or_default();
        match ip {
            IpAddr::V4(address) => {
                lookup(v4, CodecIp::V4(address.octets()))
                    || (!v6.is_empty()
                        && lookup(v6, CodecIp::V6(address.to_ipv6_mapped().octets())))
            }
            IpAddr::V6(address) => {
                (!v6.is_empty() && lookup(v6, CodecIp::V6(address.octets())))
                    || address
                        .to_ipv4_mapped()
                        .is_some_and(|mapped| lookup(v4, CodecIp::V4(mapped.octets())))
            }
        }
    }
}

fn same_family(range: &IpRange) -> bool {
    matches!(
        (range.first, range.second),
        (CodecIp::V4(_), CodecIp::V4(_)) | (CodecIp::V6(_), CodecIp::V6(_))
    )
}

fn v6_start(ranges: &[IpRange]) -> usize {
    ranges.partition_point(|range| matches!(range.first, CodecIp::V4(_)))
}

fn merge_bounded(ranges: impl IntoIterator<Item = IpRange>) -> Vec<IpRange> {
    let mut merged = Vec::new();
    let mut next_merge = MERGE_CHUNK;
    let mut truncated = false;
    for range in ranges {
        if !same_family(&range) {
            continue;
        }
        merged.push(range);
        if merged.len() >= next_merge {
            merge_ranges(&mut merged);
            if merged.len() > MAX_BLOCKLIST_RANGES {
                merged.truncate(MAX_BLOCKLIST_RANGES);
                merged.shrink_to_fit();
                truncated = true;
                break;
            }
            next_merge = merged.len().saturating_add(MERGE_CHUNK);
        }
    }
    if !truncated {
        merge_ranges(&mut merged);
        if merged.len() > MAX_BLOCKLIST_RANGES {
            merged.truncate(MAX_BLOCKLIST_RANGES);
            merged.shrink_to_fit();
            truncated = true;
        }
    }
    if truncated {
        log::warn!("Blocklist exceeded {MAX_BLOCKLIST_RANGES} merged ranges; truncating");
    }
    merged
}

fn parse_ranges(bytes: &[u8]) -> Result<Vec<IpRange>, CodecError> {
    if bytes.len() > MAX_BLOCKLIST_BODY {
        return Err(CodecError::TooLarge {
            max: MAX_BLOCKLIST_BODY,
        });
    }
    if bytes.starts_with(BIN_V3_PREFIX) {
        let ranges = parse_v3(bytes)?;
        if ranges.iter().any(|range| !same_family(range)) {
            return Err(CodecError::Invalid(
                "mixed address families in blocklist range".into(),
            ));
        }
        Ok(merge_bounded(ranges))
    } else {
        let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let ranges = merge_bounded(
            text.split(|&byte| byte == b'\n')
                .filter_map(|line| std::str::from_utf8(line).ok())
                .filter_map(|line| parse_text_line(line.trim_end_matches('\r'))),
        );
        if ranges.is_empty() {
            return Err(CodecError::Invalid(
                "blocklist contains no valid rules".into(),
            ));
        }
        Ok(ranges)
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, Ipv6Addr};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn mapped_v6_matches_v4_rule_and_back() -> TestResult {
        let mut list = Blocklist::new(true);
        list.reload(b"bad:10.1.2.3-10.1.2.3\n")?;
        assert_eq!(list.v6_start, 1);
        assert!(list.is_blocked("10.1.2.3".parse()?));
        assert!(list.is_blocked("::ffff:10.1.2.3".parse()?));
        assert!(!list.is_blocked("::ffff:10.1.2.4".parse()?));
        let mut mapped = Blocklist::new(true);
        mapped.reload(b"bad:::ffff:10.9.9.9-::ffff:10.9.9.9\n")?;
        assert_eq!(mapped.v6_start, 0);
        assert!(mapped.is_blocked("10.9.9.9".parse()?));
        Ok(())
    }

    fn v4_range(a: [u8; 4], b: [u8; 4]) -> IpRange {
        IpRange {
            first: CodecIp::V4(a),
            second: CodecIp::V4(b),
        }
    }

    fn v6_range(lo: u16, hi: u16) -> IpRange {
        IpRange {
            first: CodecIp::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, lo).octets()),
            second: CodecIp::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, hi).octets()),
        }
    }

    #[test]
    fn from_codec_ranges_merges_v4_and_v6_preserves_enabled_and_sets_v6_start() -> TestResult {
        let v4_a = v4_range([10, 0, 0, 1], [10, 0, 0, 10]);
        let v4_b = v4_range([10, 0, 0, 5], [10, 0, 0, 20]);
        let v6_a = v6_range(1, 0x10);
        let v6_b = v6_range(0x08, 0x20);
        let mixed_invalid = IpRange {
            first: CodecIp::V4([1, 1, 1, 1]),
            second: CodecIp::V6(Ipv6Addr::LOCALHOST.octets()),
        };

        let enabled = Blocklist::from_codec_ranges(true, [v6_b, v4_b, mixed_invalid, v6_a, v4_a]);
        assert!(enabled.is_enabled());
        assert_eq!((enabled.ranges().len(), enabled.v6_start), (2, 1));
        assert!(enabled.is_blocked(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 15))));
        assert!(enabled.is_blocked("2001:db8::18".parse()?));
        assert!(!enabled.is_blocked("2001:db8::21".parse()?));
        assert!(!enabled.is_blocked("1.1.1.1".parse()?));

        let disabled = Blocklist::from_codec_ranges(false, [v4_a, v6_a]);
        assert!(!disabled.is_enabled());
        assert_eq!((disabled.ranges().len(), disabled.v6_start), (2, 1));
        assert!(!disabled.is_blocked(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 5))));
        assert!(!disabled.is_blocked("2001:db8::5".parse()?));

        let mut reloaded = Blocklist::new(true);
        assert_eq!(reloaded.reload(&enabled.encode_v3())?, 2);
        assert_eq!(reloaded.v6_start, 1);
        assert!(reloaded.is_blocked("2001:db8::18".parse()?));
        Ok(())
    }

    #[test]
    fn from_codec_ranges_merges_incrementally_and_caps_at_500k() {
        let v4 = v4_range([10, 0, 0, 1], [10, 0, 0, 10]);
        let v6 = v6_range(1, 9);
        let collapsed = Blocklist::from_codec_ranges(
            true,
            (0..40_000u32).map(|i| if i.is_multiple_of(2) { v4 } else { v6 }),
        );
        assert_eq!((collapsed.ranges().len(), collapsed.v6_start), (2, 1));

        let capped = Blocklist::from_codec_ranges(
            true,
            (0..525_000u32).map(|i| {
                let ip = (i * 2).to_be_bytes();
                v4_range(ip, ip)
            }),
        );
        assert_eq!(
            (capped.ranges().len(), capped.v6_start),
            (MAX_BLOCKLIST_RANGES, MAX_BLOCKLIST_RANGES)
        );
    }
}
