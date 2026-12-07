//! Reloadable blocklist with bounded decompression and ordered IP lookup.

use std::cmp::Ordering;
use std::net::{IpAddr, Ipv4Addr};

pub use tr_codec::blocklist::Range as IpRange;
use tr_codec::blocklist::{
    BIN_V3_PREFIX, encode_v3, lookup, merge_ranges, parse_text_line_bytes, parse_v3,
};
use tr_codec::gzip::{MAX_BLOCKLIST_BODY, decode_blocklist};
use tr_codec::{CodecError, IpAddr as CodecIp};

use crate::error::EngineError;

const MERGE_CHUNK: usize = 32_768;
pub const MAX_BLOCKLIST_RANGES: usize = 2_000_000;

/// A single-owner snapshot. An invalid reload leaves the prior snapshot intact.
#[derive(Debug, Default, Clone)]
pub struct Blocklist {
    enabled: bool,
    ranges: Vec<IpRange>,
    v6_start: usize,
    v6_has_mapped: bool,
}

impl Blocklist {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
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
        self.reload_with_cap(bytes, MAX_BLOCKLIST_RANGES)
    }
    fn reload_with_cap(&mut self, bytes: &[u8], max_ranges: usize) -> Result<usize, EngineError> {
        let ranges = if bytes.starts_with(&[0x1f, 0x8b]) {
            match decode_blocklist(bytes) {
                Ok(body) => parse_ranges_with_cap(body.as_slice(), max_ranges)?,
                Err(CodecError::Invalid(_)) => parse_ranges_with_cap(bytes, max_ranges)?,
                Err(error) => return Err(error.into()),
            }
        } else {
            parse_ranges_with_cap(bytes, max_ranges)?
        };
        self.install(ranges);
        Ok(self.ranges.len())
    }
    pub fn ranges(&self) -> &[IpRange] {
        &self.ranges
    }
    /// Build a merged IPv4+IPv6 blocklist from codec ranges, preserving `enabled`.
    pub fn try_from_codec_ranges(
        enabled: bool,
        ranges: impl IntoIterator<Item = IpRange>,
    ) -> Result<Self, EngineError> {
        let mut list = Self::new(enabled);
        list.install(merge_bounded_with_cap(
            &mut ranges.into_iter(),
            MAX_BLOCKLIST_RANGES,
        )?);
        Ok(list)
    }
    fn install(&mut self, ranges: Vec<IpRange>) {
        let v6_start = ranges.partition_point(|r| matches!(r.first, CodecIp::V4(_)));
        self.v6_has_mapped = v6_has_mapped(ranges.get(v6_start..).unwrap_or_default());
        (self.v6_start, self.ranges) = (v6_start, ranges);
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
                (!v4.is_empty() && lookup_v4(v4, address.octets()))
                    || (self.v6_has_mapped
                        && lookup(v6, CodecIp::V6(address.to_ipv6_mapped().octets())))
            }
            IpAddr::V6(address) => {
                (!v6.is_empty() && lookup(v6, CodecIp::V6(address.octets())))
                    || (!v4.is_empty()
                        && address
                            .to_ipv4_mapped()
                            .is_some_and(|mapped| lookup_v4(v4, mapped.octets())))
            }
        }
    }
}

fn lookup_v4(ranges: &[IpRange], target: [u8; 4]) -> bool {
    ranges
        .binary_search_by(|r| match (r.first, r.second) {
            (CodecIp::V4(_), CodecIp::V4(hi)) if hi < target => Ordering::Less,
            (CodecIp::V4(lo), _) if target < lo => Ordering::Greater,
            (CodecIp::V4(_), CodecIp::V4(_)) => Ordering::Equal,
            _ => Ordering::Greater,
        })
        .is_ok()
}

fn v6_has_mapped(v6: &[IpRange]) -> bool {
    let lo = CodecIp::V6(Ipv4Addr::UNSPECIFIED.to_ipv6_mapped().octets());
    let hi = CodecIp::V6(Ipv4Addr::BROADCAST.to_ipv6_mapped().octets());
    let idx = v6.partition_point(|r| r.second < lo);
    v6.get(idx).is_some_and(|r| r.first <= hi)
}

fn same_family(range: &IpRange) -> bool {
    matches!(
        (range.first, range.second),
        (CodecIp::V4(_), CodecIp::V4(_)) | (CodecIp::V6(_), CodecIp::V6(_))
    )
}

fn merge_bounded_with_cap(
    ranges: &mut dyn Iterator<Item = IpRange>,
    max_ranges: usize,
) -> Result<Vec<IpRange>, CodecError> {
    let mut merged = Vec::new();
    let mut next_merge = MERGE_CHUNK;
    let compact = |m: &mut Vec<IpRange>| -> Result<(), CodecError> {
        merge_ranges(m);
        if m.len() > max_ranges {
            return Err(CodecError::TooLarge { max: max_ranges });
        }
        Ok(())
    };
    for range in ranges.filter(same_family) {
        merged.push(range);
        if merged.len() >= next_merge {
            compact(&mut merged)?;
            next_merge = merged.len().saturating_add(MERGE_CHUNK);
        }
    }
    compact(&mut merged)?;
    Ok(merged)
}

fn parse_ranges_with_cap(bytes: &[u8], max_ranges: usize) -> Result<Vec<IpRange>, CodecError> {
    if bytes.len() > MAX_BLOCKLIST_BODY {
        let max = MAX_BLOCKLIST_BODY;
        return Err(CodecError::TooLarge { max });
    }
    let inv = |msg: &str| CodecError::Invalid(msg.into());
    if bytes.starts_with(BIN_V3_PREFIX) {
        let ranges = parse_v3(bytes)?;
        if ranges.iter().any(|range| !same_family(range)) {
            return Err(inv("mixed address families in blocklist range"));
        }
        merge_bounded_with_cap(&mut ranges.into_iter(), max_ranges)
    } else {
        let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let mut dropped = 0usize;
        let ranges = merge_bounded_with_cap(
            &mut text.split(|&byte| byte == b'\n').filter_map(|line| {
                let trimmed = line.trim_ascii();
                if trimmed.is_empty() || trimmed.starts_with(b"#") {
                    return None;
                }
                parse_text_line_bytes(trimmed).or_else(|| {
                    dropped += 1;
                    None
                })
            }),
            max_ranges,
        )?;
        if dropped > 0 {
            log::warn!("Blocklist skipped {dropped} unparseable line(s)");
        }
        if ranges.is_empty() {
            return Err(inv("blocklist contains no valid rules"));
        }
        Ok(ranges)
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv6Addr;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn mapped_v6_matches_v4_rule_and_back() -> TestResult {
        let mut list = Blocklist::new(true);
        list.reload(b"bad:10.1.2.3-10.1.2.3\n")?;
        assert_eq!(
            (list.v6_start, list.ranges().len(), list.v6_has_mapped),
            (1, 1, false)
        );
        assert!(list.is_blocked("10.1.2.3".parse()?) && !list.is_blocked("10.1.2.4".parse()?));
        assert!(
            list.is_blocked("::ffff:10.1.2.3".parse()?)
                && !list.is_blocked("::ffff:10.1.2.4".parse()?)
        );
        let mut mapped = Blocklist::new(true);
        mapped.reload(b"bad:::ffff:10.9.9.9-::ffff:10.9.9.9\n")?;
        assert_eq!((mapped.v6_start, mapped.v6_has_mapped), (0, true));
        assert!(mapped.is_blocked("10.9.9.9".parse()?));
        let mut wide = Blocklist::new(true);
        wide.reload(b"all:::-ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff\n")?;
        assert!(wide.v6_has_mapped && wide.is_blocked("198.51.100.1".parse()?));
        Ok(())
    }

    fn v4_range(a: [u8; 4], b: [u8; 4]) -> IpRange {
        let (first, second) = (CodecIp::V4(a), CodecIp::V4(b));
        IpRange { first, second }
    }

    fn v6_range(lo: u16, hi: u16) -> IpRange {
        let mk = |n| CodecIp::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, n).octets());
        let (first, second) = (mk(lo), mk(hi));
        IpRange { first, second }
    }

    #[test]
    fn try_from_codec_ranges_merges_v4_and_v6_preserves_enabled() -> TestResult {
        let (v4_a, v4_b) = (
            v4_range([10, 0, 0, 1], [10, 0, 0, 10]),
            v4_range([10, 0, 0, 5], [10, 0, 0, 20]),
        );
        let (v6_a, v6_b) = (v6_range(1, 0x10), v6_range(0x08, 0x20));
        let mixed = IpRange {
            first: CodecIp::V4([1, 1, 1, 1]),
            second: CodecIp::V6(Ipv6Addr::LOCALHOST.octets()),
        };
        let en = Blocklist::try_from_codec_ranges(true, [v6_b, v4_b, mixed, v6_a, v4_a])?;
        assert!(en.is_enabled() && !en.v6_has_mapped && (en.ranges().len(), en.v6_start) == (2, 1));
        assert!(en.is_blocked("10.0.0.15".parse()?) && en.is_blocked("2001:db8::18".parse()?));
        assert!(!en.is_blocked("2001:db8::21".parse()?) && !en.is_blocked("1.1.1.1".parse()?));

        let dis = Blocklist::try_from_codec_ranges(false, [v4_a, v6_a])?;
        assert!(!dis.is_enabled() && (dis.ranges().len(), dis.v6_start) == (2, 1));
        assert!(!dis.is_blocked("10.0.0.5".parse()?) && !dis.is_blocked("2001:db8::5".parse()?));
        let mut reloaded = Blocklist::new(true);
        assert_eq!(reloaded.reload(&en.encode_v3())?, 2);
        assert!(reloaded.v6_start == 1 && reloaded.is_blocked("2001:db8::18".parse()?));
        Ok(())
    }

    #[test]
    fn reload_over_cap_rejects_and_preserves_prior_snapshot() -> TestResult {
        assert_eq!(MAX_BLOCKLIST_RANGES, 2_000_000);
        let (v4, v6) = (v4_range([10, 0, 0, 1], [10, 0, 0, 10]), v6_range(1, 9));
        let collapsed = Blocklist::try_from_codec_ranges(
            true,
            (0..40_000u32).map(|i| if i.is_multiple_of(2) { v4 } else { v6 }),
        )?;
        assert_eq!((collapsed.ranges().len(), collapsed.v6_start), (2, 1));

        let mut list = Blocklist::new(true);
        list.reload(b"keep:10.0.0.1-10.0.0.2\n")?;
        let over = b"a:10.1.0.1-10.1.0.1\nb:10.1.0.3-10.1.0.3\nc:10.1.0.5-10.1.0.5\n";
        let err = list.reload_with_cap(over, 2);
        assert!(matches!(
            err,
            Err(EngineError::Codec(CodecError::TooLarge { max: 2 }))
        ));
        assert_eq!(list.ranges().len(), 1);
        assert!(list.is_blocked("10.0.0.1".parse()?) && !list.is_blocked("10.1.0.1".parse()?));
        let chunk_err = merge_bounded_with_cap(
            &mut (0..40_000u32).map(|i| v4_range((i * 2).to_be_bytes(), (i * 2).to_be_bytes())),
            100,
        );
        assert_eq!(chunk_err, Err(CodecError::TooLarge { max: 100 }));
        Ok(())
    }

    #[test]
    fn reload_accepts_latin1_peerguardian_and_skips_bad_lines() -> TestResult {
        let mut list = Blocklist::new(true);
        let raw = b"# comment\nCaf\xe9:10.20.30.1-10.20.30.2\nbad line\n";
        assert_eq!(list.reload(raw)?, 1);
        assert!(list.is_blocked("10.20.30.1".parse()?) && !list.is_blocked("10.20.30.3".parse()?));
        Ok(())
    }
}
