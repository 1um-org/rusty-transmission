//! IP blocklist v3 binary and text (PeerGuardian, eMule DAT, CIDR) codecs.

use core::cmp::Ordering;

use crate::ip::{parse_ip, parse_ipv4, parse_ipv6};
use crate::{CodecError, IpAddr, IpCidr};

pub const BIN_V3_PREFIX: &[u8] = b"-tr-blocklist-file-format-v3-"; // 29 bytes
pub const BIN_V3_RECORD_LEN: usize = 40; // 20B first + 20B second
const MIN_MERGE_CHUNK: usize = 65_536;
const MAX_MERGE_SLACK: usize = 524_288;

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

pub fn v3_chunks(bytes: &[u8]) -> Result<&[[u8; BIN_V3_RECORD_LEN]], CodecError> {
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
    Ok(rest.as_chunks::<BIN_V3_RECORD_LEN>().0)
}

pub fn decode_v3_record(chunk: &[u8; BIN_V3_RECORD_LEN]) -> Result<Range, CodecError> {
    let (first_buf, second_buf) = chunk
        .split_at_checked(20)
        .ok_or(CodecError::Truncated("blocklist v3 record"))?;
    Ok(Range {
        first: decode_addr20(first_buf)?,
        second: decode_addr20(second_buf)?,
    })
}

pub fn parse_v3(bytes: &[u8]) -> Result<Vec<Range>, CodecError> {
    let chunks = v3_chunks(bytes)?;
    let mut out = Vec::with_capacity(chunks.len().min(65_536));
    for chunk in chunks {
        out.push(decode_v3_record(chunk)?);
    }
    Ok(out)
}

pub fn encode_v3(ranges: &[Range]) -> Vec<u8> {
    let cap = ranges
        .len()
        .checked_mul(BIN_V3_RECORD_LEN)
        .and_then(|n| n.checked_add(BIN_V3_PREFIX.len()))
        .unwrap_or(0);
    let mut out = Vec::with_capacity(cap);
    out.extend_from_slice(BIN_V3_PREFIX);
    for r in ranges {
        encode_addr20(&mut out, r.first);
        encode_addr20(&mut out, r.second);
    }
    out
}

fn parse_peerguardian(line: &str) -> Option<Range> {
    let (left, b_s) = line.rsplit_once('-')?;
    let second = parse_ip(b_s).ok()?;
    let first = match second {
        IpAddr::V4(_) => {
            let (_, a_s) = left.rsplit_once(':')?;
            IpAddr::V4(parse_ipv4(a_s).ok()?)
        }
        IpAddr::V6(_) => {
            let tail = left.len().saturating_sub(46);
            left.as_bytes()
                .iter()
                .enumerate()
                .skip(tail)
                .filter(|&(_, &b)| b == b':')
                .find_map(|(i, _)| left.get(i + 1..).and_then(|s| parse_ipv6(s).ok()))
                .map(IpAddr::V6)?
        }
    };
    Some(Range { first, second })
}

fn parse_emule_ipv4(s: &str) -> Option<[u8; 4]> {
    let (mut out, mut n) = ([0u8; 4], 0usize);
    for part in s.split('.') {
        if n >= 4 || !(1..=3).contains(&part.len()) || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *out.get_mut(n)? = part.parse::<u8>().ok()?;
        n += 1;
    }
    (n == 4).then_some(out)
}

fn parse_emule_ip(s: &str) -> Option<IpAddr> {
    let s = s.trim();
    if s.contains(':') {
        parse_ipv6(s).ok().map(IpAddr::V6)
    } else {
        parse_emule_ipv4(s).map(IpAddr::V4)
    }
}

fn parse_emule_dat(line: &str) -> Option<Range> {
    let (a_s, rest) = line.split_once('-')?;
    let (b_s, _) = rest.split_once(',')?;
    Some(Range {
        first: parse_emule_ip(a_s)?,
        second: parse_emule_ip(b_s)?,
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
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut r = parse_emule_dat(line)
        .or_else(|| parse_peerguardian(line))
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

pub fn parse_text_line_bytes(line: &[u8]) -> Option<Range> {
    let text = String::from_utf8_lossy(line);
    parse_text_line(&text)
}

pub fn compact_ranges(ranges: &mut Vec<Range>) {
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
}

pub fn merge_ranges(ranges: &mut Vec<Range>) {
    compact_ranges(ranges);
    ranges.shrink_to_fit();
}

fn next_merge_limit(len: usize) -> usize {
    len.saturating_add(len.clamp(MIN_MERGE_CHUNK, MAX_MERGE_SLACK))
}

pub fn parse_text(input: &str) -> Vec<Range> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut ranges = Vec::new();
    let mut next_merge = MIN_MERGE_CHUNK;
    for range in input.lines().filter_map(parse_text_line) {
        ranges.push(range);
        if ranges.len() >= next_merge {
            compact_ranges(&mut ranges);
            next_merge = next_merge_limit(ranges.len());
        }
    }
    merge_ranges(&mut ranges);
    ranges
}

pub fn parse_text_bytes(input: &[u8]) -> Vec<Range> {
    let input = input.strip_prefix(b"\xef\xbb\xbf").unwrap_or(input);
    let mut ranges = Vec::new();
    let mut next_merge = MIN_MERGE_CHUNK;
    for range in input
        .split(|&b| b == b'\n')
        .filter_map(parse_text_line_bytes)
    {
        ranges.push(range);
        if ranges.len() >= next_merge {
            compact_ranges(&mut ranges);
            next_merge = next_merge_limit(ranges.len());
        }
    }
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
