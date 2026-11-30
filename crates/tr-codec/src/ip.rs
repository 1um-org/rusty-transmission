use core::fmt;
use core::str::FromStr;

use crate::CodecError;

fn inv(msg: impl Into<String>) -> CodecError {
    CodecError::Invalid(msg.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IpAddr {
    V4([u8; 4]),
    V6([u8; 16]),
}

impl fmt::Display for IpAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::V4([a, b, c, d]) => write!(f, "{a}.{b}.{c}.{d}"),
            Self::V6(bytes) => {
                let mut g = [0u16; 8];
                for (dst, p) in g.iter_mut().zip(bytes.chunks_exact(2)) {
                    if let &[hi, lo] = p {
                        *dst = u16::from_be_bytes([hi, lo]);
                    }
                }
                let (mut bs, mut bl, mut cs, mut cl) = (0usize, 0usize, 0usize, 0usize);
                for (i, &v) in g.iter().enumerate() {
                    (cs, cl) = if v == 0 {
                        (if cl == 0 { i } else { cs }, cl + 1)
                    } else {
                        (0, 0)
                    };
                    if cl > bl {
                        (bs, bl) = (cs, cl);
                    }
                }
                let mut i = 0usize;
                while i < 8 {
                    if bl >= 2 && i == bs {
                        f.write_str("::")?;
                        i += bl;
                        continue;
                    }
                    if i > 0 && !(bl >= 2 && i == bs + bl) {
                        f.write_str(":")?;
                    }
                    if let Some(&v) = g.get(i) {
                        write!(f, "{v:x}")?;
                    }
                    i += 1;
                }
                Ok(())
            }
        }
    }
}

impl FromStr for IpAddr {
    type Err = CodecError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        parse_ip(s)
    }
}

pub fn parse_ipv4(s: &str) -> Result<[u8; 4], CodecError> {
    let (mut out, mut n) = ([0u8; 4], 0usize);
    for part in s.split('.') {
        if n >= 4
            || part.is_empty()
            || (part.len() > 1 && part.starts_with('0'))
            || !part.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(inv("invalid IPv4"));
        }
        let val = part.parse::<u8>().map_err(|_| inv("invalid IPv4"))?;
        if let Some(slot) = out.get_mut(n) {
            *slot = val;
        }
        n += 1;
    }
    (n == 4).then_some(out).ok_or_else(|| inv("invalid IPv4"))
}

fn parse_v6_groups(part: &str, allow_v4: bool) -> Result<([u16; 8], usize), CodecError> {
    let (mut out, mut len) = ([0u16; 8], 0usize);
    if part.is_empty() {
        return Ok((out, 0));
    }
    let mut iter = part.split(':').peekable();
    while let Some(seg) = iter.next() {
        if seg.contains('.') {
            if !allow_v4 || iter.peek().is_some() || len + 2 > 8 {
                return Err(inv("invalid IPv6 v4-tail"));
            }
            let [a, b, c, d] = parse_ipv4(seg)?;
            if let Some(s) = out.get_mut(len) {
                *s = u16::from_be_bytes([a, b]);
            }
            if let Some(s) = out.get_mut(len + 1) {
                *s = u16::from_be_bytes([c, d]);
            }
            len += 2;
        } else {
            if !(1..=4).contains(&seg.len())
                || !seg.bytes().all(|b| b.is_ascii_hexdigit())
                || len >= 8
            {
                return Err(inv("invalid IPv6 group"));
            }
            let val = u16::from_str_radix(seg, 16).map_err(|_| inv("invalid IPv6 group"))?;
            if let Some(slot) = out.get_mut(len) {
                *slot = val;
            }
            len += 1;
        }
    }
    Ok((out, len))
}

pub fn parse_ipv6(s: &str) -> Result<[u8; 16], CodecError> {
    let mut groups = [0u16; 8];
    if let Some((head, tail)) = s.split_once("::") {
        if tail.contains("::")
            || head.starts_with(':')
            || head.ends_with(':')
            || tail.starts_with(':')
            || tail.ends_with(':')
        {
            return Err(inv("invalid IPv6"));
        }
        let ((h, hl), (t, tl)) = (parse_v6_groups(head, false)?, parse_v6_groups(tail, true)?);
        if hl + tl >= 8 {
            return Err(inv("invalid IPv6"));
        }
        if let (Some(dh), Some(sh)) = (groups.get_mut(..hl), h.get(..hl)) {
            dh.copy_from_slice(sh);
        }
        if let (Some(dt), Some(st)) = (groups.get_mut(8 - tl..), t.get(..tl)) {
            dt.copy_from_slice(st);
        }
    } else {
        if s.starts_with(':') || s.ends_with(':') {
            return Err(inv("invalid IPv6"));
        }
        let (parsed, len) = parse_v6_groups(s, true)?;
        if len != 8 {
            return Err(inv("invalid IPv6"));
        }
        groups = parsed;
    }
    let mut out = [0u8; 16];
    for (dst, &g) in out.chunks_exact_mut(2).zip(groups.iter()) {
        dst.copy_from_slice(&g.to_be_bytes());
    }
    Ok(out)
}

pub fn parse_ip(s: &str) -> Result<IpAddr, CodecError> {
    if s.contains(':') {
        parse_ipv6(s).map(IpAddr::V6)
    } else {
        parse_ipv4(s).map(IpAddr::V4)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SocketAddr4 {
    pub ip: [u8; 4],
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SocketAddr6 {
    pub ip: [u8; 16],
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IpCidr {
    pub addr: IpAddr,
    pub prefix_len: u8,
}

impl IpCidr {
    pub fn parse(s: &str) -> Result<Self, CodecError> {
        let Some((ip_s, len_s)) = s.split_once('/') else {
            let addr = parse_ip(s)?;
            return Ok(Self {
                addr,
                prefix_len: if matches!(addr, IpAddr::V4(_)) {
                    32
                } else {
                    128
                },
            });
        };
        if len_s.is_empty() || !len_s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(inv("invalid CIDR"));
        }
        let addr = parse_ip(ip_s)?;
        let prefix_len = len_s.parse::<u8>().map_err(|_| inv("invalid CIDR"))?;
        let max = if matches!(addr, IpAddr::V4(_)) {
            32
        } else {
            128
        };
        if prefix_len > max {
            return Err(inv("CIDR prefix out of range"));
        }
        Ok(Self { addr, prefix_len })
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        match (self.addr, ip) {
            (IpAddr::V4(n), IpAddr::V4(t)) if self.prefix_len <= 32 => {
                self.prefix_len == 0 || {
                    let m = u32::MAX << (32 - u32::from(self.prefix_len));
                    (u32::from_be_bytes(n) & m) == (u32::from_be_bytes(t) & m)
                }
            }
            (IpAddr::V6(n), IpAddr::V6(t)) if self.prefix_len <= 128 => {
                self.prefix_len == 0 || {
                    let m = u128::MAX << (128 - u32::from(self.prefix_len));
                    (u128::from_be_bytes(n) & m) == (u128::from_be_bytes(t) & m)
                }
            }
            _ => false,
        }
    }
}
