//! Reloadable blocklist with bounded decompression and ordered IP lookup.

use std::net::IpAddr;

use tr_codec::blocklist::{
    BIN_V3_PREFIX, Range, encode_v3, lookup, merge_ranges, parse_text_line, parse_v3,
};
use tr_codec::gzip::{MAX_BLOCKLIST_BODY, decode_blocklist};
use tr_codec::{CodecError, IpAddr as CodecIp};

use crate::error::EngineError;

/// A single-owner snapshot. An invalid reload leaves the prior snapshot intact.
#[derive(Debug, Default, Clone)]
pub struct Blocklist {
    enabled: bool,
    ranges: Vec<Range>,
}

impl Blocklist {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ranges: Vec::new(),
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
        self.ranges = ranges;
        Ok(self.ranges.len())
    }

    pub fn ranges(&self) -> &[Range] {
        &self.ranges
    }

    pub fn from_merged_ranges(
        enabled: bool,
        ranges: Vec<(std::net::Ipv4Addr, std::net::Ipv4Addr)>,
    ) -> Self {
        let mut codec_ranges: Vec<Range> = ranges
            .into_iter()
            .map(|(first, second)| Range {
                first: CodecIp::V4(first.octets()),
                second: CodecIp::V4(second.octets()),
            })
            .collect();
        tr_codec::blocklist::merge_ranges(&mut codec_ranges);
        Self {
            enabled,
            ranges: codec_ranges,
        }
    }

    pub fn encode_v3(&self) -> Vec<u8> {
        encode_v3(&self.ranges)
    }

    pub fn is_blocked(&self, ip: IpAddr) -> bool {
        self.enabled
            && match ip {
                IpAddr::V4(address) => {
                    lookup(&self.ranges, CodecIp::V4(address.octets()))
                        || lookup(&self.ranges, CodecIp::V6(address.to_ipv6_mapped().octets()))
                }
                IpAddr::V6(address) => {
                    lookup(&self.ranges, CodecIp::V6(address.octets()))
                        || address.to_ipv4_mapped().is_some_and(|mapped| {
                            lookup(&self.ranges, CodecIp::V4(mapped.octets()))
                        })
                }
            }
    }
}

fn parse_ranges(bytes: &[u8]) -> Result<Vec<Range>, CodecError> {
    if bytes.len() > MAX_BLOCKLIST_BODY {
        return Err(CodecError::TooLarge {
            max: MAX_BLOCKLIST_BODY,
        });
    }
    let mut ranges = if bytes.starts_with(BIN_V3_PREFIX) {
        let ranges = parse_v3(bytes)?;
        if ranges.iter().any(|range| {
            std::mem::discriminant(&range.first) != std::mem::discriminant(&range.second)
        }) {
            return Err(CodecError::Invalid(
                "mixed address families in blocklist range".into(),
            ));
        }
        ranges
    } else {
        let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let ranges: Vec<_> = text
            .split(|&byte| byte == b'\n')
            .filter_map(|line| std::str::from_utf8(line).ok())
            .filter_map(|line| parse_text_line(line.trim_end_matches('\r')))
            .collect();
        if ranges.is_empty() {
            return Err(CodecError::Invalid(
                "blocklist contains no valid rules".into(),
            ));
        }
        ranges
    };
    merge_ranges(&mut ranges);
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapped_v6_matches_v4_rule_and_back() -> Result<(), Box<dyn std::error::Error>> {
        let mut list = Blocklist::new(true);
        list.reload(b"bad:10.1.2.3-10.1.2.3\n")?;
        assert!(list.is_blocked("10.1.2.3".parse()?));
        assert!(list.is_blocked("::ffff:10.1.2.3".parse()?));
        assert!(!list.is_blocked("::ffff:10.1.2.4".parse()?));
        let mut mapped = Blocklist::new(true);
        mapped.reload(b"bad:::ffff:10.9.9.9-::ffff:10.9.9.9\n")?;
        assert!(mapped.is_blocked("10.9.9.9".parse()?));
        Ok(())
    }
}
