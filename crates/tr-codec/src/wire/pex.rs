//! BEP-11 `ut_pex` peer-exchange wire codec.

use super::ltep::{Dict, dec_dict, gb, inv, opt_b};
use crate::bencode::{BencValue::Dict as D, encode};
use crate::{CodecError, SocketAddr4, SocketAddr6};

pub const MAX_PEX_PEERS: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PexPeer<T> {
    pub addr: T,
    pub flags: u8,
}
pub type PexPeer4 = PexPeer<SocketAddr4>;
pub type PexPeer6 = PexPeer<SocketAddr6>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UtPex {
    pub added: Vec<PexPeer4>,
    pub dropped: Vec<SocketAddr4>,
    pub added6: Vec<PexPeer6>,
    pub dropped6: Vec<SocketAddr6>,
}

fn push_pex<const N: usize>(
    d: &mut Dict,
    keys: (&[u8], &[u8]),
    iter: impl Iterator<Item = ([u8; N], u16, u8)>,
) {
    let (mut peers, mut flags) = (Vec::new(), Vec::new());
    for (ip, port, f) in iter.take(MAX_PEX_PEERS) {
        peers.extend(ip);
        peers.extend(port.to_be_bytes());
        flags.extend((!keys.1.is_empty()).then_some(f));
    }
    if !peers.is_empty() {
        opt_b(d, keys.0, Some(&peers));
        opt_b(d, keys.1, (!keys.1.is_empty()).then_some(flags.as_slice()));
    }
}

fn decode_pex<const N: usize, T>(
    d: &Dict,
    keys: (&[u8], &[u8]),
    make: fn([u8; N], u16, u8) -> T,
) -> Vec<T> {
    let chunks = gb(d, keys.0).unwrap_or(&[]).chunks_exact(N + 2);
    let flags = gb(d, keys.1).filter(|f| f.len() == chunks.len());
    chunks
        .take(MAX_PEX_PEERS)
        .enumerate()
        .filter_map(|(i, c)| {
            let (ip, p) = c.split_at_checked(N)?;
            let port = u16::from_be_bytes(p.try_into().ok()?);
            Some(make(
                ip.try_into().ok()?,
                port,
                flags.and_then(|f| f.get(i).copied()).unwrap_or(0),
            ))
        })
        .collect()
}

impl UtPex {
    pub fn encode(&self) -> Vec<u8> {
        let mut d = Dict::new();
        let a4 = self.added.iter().map(|p| (p.addr.ip, p.addr.port, p.flags));
        let a6 = self
            .added6
            .iter()
            .map(|p| (p.addr.ip, p.addr.port, p.flags));
        let d4 = self.dropped.iter().map(|a| (a.ip, a.port, 0));
        let d6 = self.dropped6.iter().map(|a| (a.ip, a.port, 0));
        push_pex(&mut d, (b"added", b"added.f"), a4);
        push_pex(&mut d, (b"dropped", b""), d4);
        push_pex(&mut d, (b"added6", b"added6.f"), a6);
        push_pex(&mut d, (b"dropped6", b""), d6);
        encode(&D(d))
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        let (root, _) = dec_dict(bytes, false)?;
        let d = root.as_dict().ok_or_else(|| inv("ut_pex dict"))?;
        Ok(Self {
            added: decode_pex(d, (b"added", b"added.f"), |ip, port, flags| PexPeer4 {
                addr: SocketAddr4 { ip, port },
                flags,
            }),
            dropped: Vec::new(),
            added6: decode_pex(d, (b"added6", b"added6.f"), |ip, port, flags| PexPeer6 {
                addr: SocketAddr6 { ip, port },
                flags,
            }),
            dropped6: Vec::new(),
        })
    }
}
