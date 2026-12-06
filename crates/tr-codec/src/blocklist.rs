//! IP blocklist v3 binary and text (PeerGuardian, eMule DAT, CIDR) codecs.

use core::cmp::Ordering;

use crate::ip::parse_ip;
use crate::{CodecError, IpAddr, IpCidr};

pub const BIN_V3_PREFIX: &[u8] = b"-tr-blocklist-file-format-v3-"; // 29 bytes
pub const BIN_V3_RECORD_LEN: usize = 40; // 20B first + 20B second

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Range {
    pub first: IpAddr,
    pub second: IpAddr,
}

fn decode_addr20(buf: &[u8]) -> Result<IpAddr, CodecError> {
    match buf.first().copied() {
        Some(0) => {
            let octets: [u8; 4] = buf
                .get(4..8)
                .and_then(|s| s.try_into().ok())
                .ok_or(CodecError::Truncated("blocklist v3 ipv4"))?;
            Ok(IpAddr::V4(octets))
        }
        Some(1) => {
            let octets: [u8; 16] = buf
                .get(4..20)
                .and_then(|s| s.try_into().ok())
                .ok_or(CodecError::Truncated("blocklist v3 ipv6"))?;
            Ok(IpAddr::V6(octets))
        }
        _ => Err(CodecError::Invalid("invalid v3 address family".into())),
    }
}

fn encode_addr20(out: &mut Vec<u8>, addr: IpAddr) {
    match addr {
        IpAddr::V4([a, b, c, d]) => {
            out.extend_from_slice(&[0, 0, 0, 0, a, b, c, d, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        }
        IpAddr::V6(b) => {
            out.extend_from_slice(&[1, 0, 0, 0]);
            out.extend_from_slice(&b);
        }
    }
}

pub fn parse_v3(bytes: &[u8]) -> Result<Vec<Range>, CodecError> {
    if bytes.len() < BIN_V3_PREFIX.len() {
        return Err(CodecError::Truncated("blocklist v3 header"));
    }
    let Some(rest) = bytes.strip_prefix(BIN_V3_PREFIX) else {
        return Err(CodecError::Invalid("invalid blocklist v3 prefix".into()));
    };
    if !rest.len().is_multiple_of(BIN_V3_RECORD_LEN) {
        return Err(CodecError::Invalid(
            "invalid blocklist v3 record length".into(),
        ));
    }
    let mut out = Vec::with_capacity(rest.len() / BIN_V3_RECORD_LEN);
    let (chunks, _) = rest.as_chunks::<BIN_V3_RECORD_LEN>();
    for chunk in chunks {
        let (first_buf, second_buf) = chunk
            .split_at_checked(20)
            .ok_or(CodecError::Truncated("blocklist v3 record"))?;
        out.push(Range {
            first: decode_addr20(first_buf)?,
            second: decode_addr20(second_buf)?,
        });
    }
    Ok(out)
}

pub fn encode_v3(ranges: &[Range]) -> Vec<u8> {
    let mut out = Vec::with_capacity(BIN_V3_PREFIX.len() + ranges.len() * BIN_V3_RECORD_LEN);
    out.extend_from_slice(BIN_V3_PREFIX);
    for r in ranges {
        encode_addr20(&mut out, r.first);
        encode_addr20(&mut out, r.second);
    }
    out
}

fn parse_peerguardian(line: &str) -> Option<Range> {
    let (_, rest) = line.split_once(':')?;
    let (a_s, b_s) = rest.split_once('-')?;
    Some(Range {
        first: parse_ip(a_s).ok()?,
        second: parse_ip(b_s).ok()?,
    })
}

fn parse_emule_dat(line: &str) -> Option<Range> {
    let (a_s, rest) = line.split_once(" - ")?;
    let (b_s, _) = rest.split_once(" , ")?;
    Some(Range {
        first: parse_ip(a_s).ok()?,
        second: parse_ip(b_s).ok()?,
    })
}

fn parse_cidr(line: &str) -> Option<Range> {
    if !line.contains('/') {
        return None;
    }
    let cidr = IpCidr::parse(line).ok()?;
    let p = u32::from(cidr.prefix_len);
    Some(match cidr.addr {
        IpAddr::V4(b) => {
            let ip = u32::from_be_bytes(b);
            let m = if p == 0 { 0 } else { u32::MAX << (32 - p) };
            Range {
                first: IpAddr::V4((ip & m).to_be_bytes()),
                second: IpAddr::V4((ip | !m).to_be_bytes()),
            }
        }
        IpAddr::V6(b) => {
            let ip = u128::from_be_bytes(b);
            let m = if p == 0 { 0 } else { u128::MAX << (128 - p) };
            Range {
                first: IpAddr::V6((ip & m).to_be_bytes()),
                second: IpAddr::V6((ip | !m).to_be_bytes()),
            }
        }
    })
}

pub fn parse_text_line(line: &str) -> Option<Range> {
    let mut r = parse_peerguardian(line)
        .or_else(|| parse_emule_dat(line))
        .or_else(|| parse_cidr(line))?;
    let same = matches!(
        (r.first, r.second),
        (IpAddr::V4(_), IpAddr::V4(_)) | (IpAddr::V6(_), IpAddr::V6(_))
    );
    if !same {
        return None;
    }
    if r.first > r.second {
        core::mem::swap(&mut r.first, &mut r.second);
    }
    Some(r)
}

pub fn merge_ranges(ranges: &mut Vec<Range>) {
    for r in ranges.iter_mut() {
        if r.first > r.second {
            core::mem::swap(&mut r.first, &mut r.second);
        }
    }
    ranges.sort_unstable_by_key(|r| r.first);
    ranges.dedup_by(|next, last| {
        if last.second < next.first {
            return false;
        }
        if last.second < next.second {
            last.second = next.second;
        }
        true
    });
    ranges.shrink_to_fit();
}

pub fn parse_text(input: &str) -> Vec<Range> {
    let mut ranges: Vec<Range> = input.lines().filter_map(parse_text_line).collect();
    merge_ranges(&mut ranges);
    ranges
}

pub fn lookup(ranges: &[Range], addr: IpAddr) -> bool {
    ranges
        .binary_search_by(|r| {
            if r.second < addr {
                Ordering::Less
            } else if addr < r.first {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
        IpAddr::V4([a, b, c, d])
    }

    #[test]
    fn v3_roundtrip_and_errors() {
        assert_eq!(
            parse_v3(b"short"),
            Err(CodecError::Truncated("blocklist v3 header"))
        );
        assert!(matches!(parse_v3(&[b'x'; 29]), Err(CodecError::Invalid(_))));
        let bad_len = [BIN_V3_PREFIX, &[0]].concat();
        assert!(matches!(parse_v3(&bad_len), Err(CodecError::Invalid(_))));
        let rs = [
            Range {
                first: v4(1, 2, 3, 4),
                second: v4(1, 2, 3, 9),
            },
            Range {
                first: IpAddr::V6([1; 16]),
                second: IpAddr::V6([2; 16]),
            },
        ];
        let mut bin = encode_v3(&rs);
        if let Some(p) = bin.get_mut(BIN_V3_PREFIX.len() + 1) {
            *p = 0xff;
        }
        assert_eq!(parse_v3(&bin), Ok(rs.to_vec()));
        if let Some(s) = bin.get_mut(BIN_V3_PREFIX.len()) {
            *s = 2;
        }
        assert!(matches!(parse_v3(&bin), Err(CodecError::Invalid(_))));
    }

    #[test]
    fn text_merge_and_lookup() {
        assert_eq!(parse_text_line("10.0.0.1"), None);
        assert_eq!(parse_text_line("bad:10.0.0.1-::1"), None);
        assert_eq!(parse_text_line("10.0.0.1/33"), None);
        assert_eq!(
            parse_text_line("0.0.0.0/0"),
            Some(Range {
                first: v4(0, 0, 0, 0),
                second: v4(255, 255, 255, 255)
            })
        );
        assert_eq!(
            parse_text_line("::/0"),
            Some(Range {
                first: IpAddr::V6([0; 16]),
                second: IpAddr::V6([0xff; 16])
            })
        );
        let rs = parse_text(
            "# c\npg:10.0.0.10-10.0.0.5\n10.0.0.1 - 10.0.0.3 , 1 , e\n10.0.0.4 - 10.0.0.6 , 1 , s\n192.168.1.5/24\n2001:db8::/126\n",
        );
        assert_eq!(rs.len(), 4);
        assert!(
            lookup(&rs, v4(10, 0, 0, 3))
                && lookup(&rs, v4(10, 0, 0, 4))
                && lookup(&rs, v4(10, 0, 0, 10))
        );
        assert!(!lookup(&rs, v4(10, 0, 0, 11)) && lookup(&rs, v4(192, 168, 1, 255)));
        assert!(lookup(
            &rs,
            IpAddr::V6([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3])
        ));
        assert!(!lookup(
            &rs,
            IpAddr::V6([0x20, 1, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4])
        ));
    }

    #[test]
    fn merge_ranges_compacts_capacity() {
        let mut ranges: Vec<Range> = (0u32..10_000)
            .map(|i| Range {
                first: IpAddr::V4((0x0a00_0000 + i).to_be_bytes()),
                second: IpAddr::V4((0x0a00_0000 + i + 2).to_be_bytes()),
            })
            .collect();
        merge_ranges(&mut ranges);
        assert_eq!(
            ranges,
            vec![Range {
                first: IpAddr::V4(0x0a00_0000u32.to_be_bytes()),
                second: IpAddr::V4((0x0a00_0000u32 + 10_001).to_be_bytes()),
            }]
        );
        assert!(ranges.capacity() < 128);
    }
}
