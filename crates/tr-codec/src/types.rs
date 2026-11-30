use core::fmt::{self, Write as _};
use core::num::NonZeroU16;
use core::str::FromStr;

use crate::CodecError;

pub use crate::ip::*;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Style {
    Tr4,
    Tr5,
}

fn inv(msg: impl Into<String>) -> CodecError {
    CodecError::Invalid(msg.into())
}

fn hex_str(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn parse_hex<const N: usize>(s: &str) -> Result<[u8; N], CodecError> {
    if s.len() != N * 2 {
        return Err(inv(format!("expected {} hex chars", N * 2)));
    }
    let nib = |b| match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    };
    let mut out = [0u8; N];
    for (dst, p) in out.iter_mut().zip(s.as_bytes().chunks_exact(2)) {
        let &[hi, lo] = p else {
            return Err(inv("bad hex"));
        };
        let (Some(h), Some(l)) = (nib(hi), nib(lo)) else {
            return Err(inv("invalid hex"));
        };
        *dst = (h << 4) | l;
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InfoHash(pub [u8; 20]);

impl InfoHash {
    pub const fn from_bytes(bytes: [u8; 20]) -> Self {
        Self(bytes)
    }
    pub const fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }
    pub fn to_hex(&self) -> String {
        hex_str(&self.0)
    }
    pub fn from_hex(s: &str) -> Result<Self, CodecError> {
        parse_hex(s).map(Self)
    }
    pub fn from_base32(s: &str) -> Result<Self, CodecError> {
        if s.len() != 32 {
            return Err(inv("expected 32 base32 chars"));
        }
        let (mut out, mut acc, mut bits, mut idx) = ([0u8; 20], 0u64, 0u32, 0usize);
        for b in s.bytes() {
            let v = match b {
                b'A'..=b'Z' => b - b'A',
                b'a'..=b'z' => b - b'a',
                b'2'..=b'7' => b - b'2' + 26,
                _ => return Err(inv("invalid base32")),
            };
            acc = (acc << 5) | u64::from(v);
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                if let Some(slot) = out.get_mut(idx) {
                    *slot = (acc >> bits) as u8;
                }
                idx += 1;
            }
        }
        Ok(Self(out))
    }
}
impl fmt::Display for InfoHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}
impl FromStr for InfoHash {
    type Err = CodecError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() == 32 {
            Self::from_base32(s)
        } else {
            Self::from_hex(s)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InfoHashV2(pub [u8; 32]);

impl InfoHashV2 {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
    pub fn to_hex(&self) -> String {
        hex_str(&self.0)
    }
    pub fn from_hex(s: &str) -> Result<Self, CodecError> {
        parse_hex(s).map(Self)
    }
    pub fn from_btmh(s: &str) -> Result<Self, CodecError> {
        let hex = s
            .strip_prefix("urn:btmh:")
            .unwrap_or(s)
            .strip_prefix("1220")
            .ok_or_else(|| inv("invalid btmh"))?;
        Self::from_hex(hex)
    }
}
impl fmt::Display for InfoHashV2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}
impl FromStr for InfoHashV2 {
    type Err = CodecError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() == 64 {
            Self::from_hex(s)
        } else {
            Self::from_btmh(s)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PeerId(pub [u8; 20]);

impl PeerId {
    pub const TR4140_PREFIX: [u8; 8] = *b"-TR4140-";
    pub const MOD36_POOL: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    pub const fn from_bytes(bytes: [u8; 20]) -> Self {
        Self(bytes)
    }
    pub const fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }
    pub fn from_random_bytes(prefix: [u8; 8], rand: [u8; 12]) -> Self {
        let mut id = [0u8; 20];
        if let Some(head) = id.get_mut(..8) {
            head.copy_from_slice(&prefix);
        }
        let mut sum = 0usize;
        for (dst, &r) in id.iter_mut().skip(8).take(11).zip(rand.iter()) {
            let idx = usize::from(r % 36);
            sum += idx;
            if let Some(&ch) = Self::MOD36_POOL.get(idx) {
                *dst = ch;
            }
        }
        if let (Some(last), Some(&ch)) =
            (id.last_mut(), Self::MOD36_POOL.get((36 - (sum % 36)) % 36))
        {
            *last = ch;
        }
        Self(id)
    }
    pub fn is_valid_mod36(&self) -> bool {
        let mut sum = 0usize;
        for &b in self.0.iter().skip(8) {
            sum += match b {
                b'0'..=b'9' => usize::from(b - b'0'),
                b'a'..=b'z' => usize::from(b - b'a' + 10),
                _ => return false,
            };
        }
        sum.is_multiple_of(36)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Port(pub NonZeroU16);
impl Port {
    pub fn new(port: u16) -> Result<Self, CodecError> {
        NonZeroU16::new(port).map(Self).ok_or_else(|| inv("port 0"))
    }
    pub const fn get(self) -> u16 {
        self.0.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CompactAddr {
    V4(SocketAddr4),
    V6(SocketAddr6),
}

impl CompactAddr {
    pub fn decode_v4(bytes: &[u8]) -> Result<Vec<SocketAddr4>, CodecError> {
        if !bytes.len().is_multiple_of(6) {
            return Err(inv("compact v4 len"));
        }
        Ok(bytes
            .chunks_exact(6)
            .filter_map(|c| {
                let &[a, b, c2, d, p0, p1] = c else {
                    return None;
                };
                Some(SocketAddr4 {
                    ip: [a, b, c2, d],
                    port: u16::from_be_bytes([p0, p1]),
                })
            })
            .collect())
    }
    pub fn encode_v4(addrs: &[SocketAddr4]) -> Vec<u8> {
        addrs
            .iter()
            .flat_map(|a| a.ip.into_iter().chain(a.port.to_be_bytes()))
            .collect()
    }
    pub fn decode_v6(bytes: &[u8]) -> Result<Vec<SocketAddr6>, CodecError> {
        if !bytes.len().is_multiple_of(18) {
            return Err(inv("compact v6 len"));
        }
        Ok(bytes
            .chunks_exact(18)
            .filter_map(|c| {
                let (ip_s, p_s) = c.split_at_checked(16)?;
                Some(SocketAddr6 {
                    ip: ip_s.try_into().ok()?,
                    port: u16::from_be_bytes(p_s.try_into().ok()?),
                })
            })
            .collect())
    }
    pub fn encode_v6(addrs: &[SocketAddr6]) -> Vec<u8> {
        addrs
            .iter()
            .flat_map(|a| a.ip.into_iter().chain(a.port.to_be_bytes()))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedBody {
    data: Vec<u8>,
    max_bytes: usize,
}

impl BoundedBody {
    pub const MAX_RPC_BODY: usize = 32 * 1024 * 1024;
    pub const MAX_HTTP_BODY: usize = 64 * 1024 * 1024;
    pub const MAX_BLOCKLIST_BODY: usize = 256 * 1024 * 1024;
    pub fn new(data: Vec<u8>, max_bytes: usize) -> Result<Self, CodecError> {
        (data.len() <= max_bytes)
            .then_some(Self { data, max_bytes })
            .ok_or(CodecError::TooLarge { max: max_bytes })
    }
    pub fn rpc(data: Vec<u8>) -> Result<Self, CodecError> {
        Self::new(data, Self::MAX_RPC_BODY)
    }
    pub fn http(data: Vec<u8>) -> Result<Self, CodecError> {
        Self::new(data, Self::MAX_HTTP_BODY)
    }
    pub fn blocklist(data: Vec<u8>) -> Result<Self, CodecError> {
        Self::new(data, Self::MAX_BLOCKLIST_BODY)
    }
    pub fn as_slice(&self) -> &[u8] {
        &self.data
    }
    pub fn into_vec(self) -> Vec<u8> {
        self.data
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub const fn max_bytes(&self) -> usize {
        self.max_bytes
    }
}
