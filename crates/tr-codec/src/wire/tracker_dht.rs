pub use super::krpc::*;

use super::krpc::inv;
use crate::{CodecError, CompactAddr, InfoHash, PeerId};

pub const UDP_CONNECT_MAGIC: u64 = 0x0417_2710_1980;
pub const UDP_ACTION_CONNECT: u32 = 0;
pub const UDP_ACTION_ANNOUNCE: u32 = 1;
pub const UDP_ACTION_SCRAPE: u32 = 2;
pub const UDP_ACTION_ERROR: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum UdpEvent {
    None = 0,
    Completed = 1,
    Started = 2,
    Stopped = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UdpFamily {
    V4,
    V6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UdpAnnounceReq {
    pub conn_id: u64,
    pub tid: u32,
    pub info_hash: InfoHash,
    pub peer_id: PeerId,
    pub down: u64,
    pub left: u64,
    pub up: u64,
    pub event: UdpEvent,
    pub ip_v4: u32,
    pub key: u32,
    pub num_want: u32,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpResponse {
    Connect {
        tid: u32,
        conn_id: u64,
    },
    Announce {
        tid: u32,
        interval: u32,
        leechers: u32,
        seeders: u32,
        peers: Vec<CompactAddr>,
    },
    Scrape {
        tid: u32,
        entries: Vec<[u32; 3]>,
    },
    Error(u32, String),
}

pub fn encode_udp_connect(tid: u32) -> [u8; 16] {
    let mut o = Vec::with_capacity(16);
    o.extend_from_slice(&UDP_CONNECT_MAGIC.to_be_bytes());
    for x in [UDP_ACTION_CONNECT, tid] {
        o.extend_from_slice(&x.to_be_bytes());
    }
    o.try_into().unwrap_or([0; 16])
}

pub fn encode_udp_scrape(conn_id: u64, tid: u32, hashes: &[InfoHash], out: &mut Vec<u8>) {
    out.reserve(16usize.saturating_add(hashes.len().saturating_mul(20)));
    out.extend_from_slice(&conn_id.to_be_bytes());
    for x in [UDP_ACTION_SCRAPE, tid] {
        out.extend_from_slice(&x.to_be_bytes());
    }
    for ih in hashes {
        out.extend_from_slice(ih.as_bytes());
    }
}

impl UdpAnnounceReq {
    pub fn encode(&self) -> [u8; 98] {
        let mut o = Vec::with_capacity(98);
        o.extend_from_slice(&self.conn_id.to_be_bytes());
        for x in [UDP_ACTION_ANNOUNCE, self.tid] {
            o.extend_from_slice(&x.to_be_bytes());
        }
        o.extend_from_slice(self.info_hash.as_bytes());
        o.extend_from_slice(self.peer_id.as_bytes());
        for x in [self.down, self.left, self.up] {
            o.extend_from_slice(&x.to_be_bytes());
        }
        for x in [self.event as u32, self.ip_v4, self.key, self.num_want] {
            o.extend_from_slice(&x.to_be_bytes());
        }
        o.extend_from_slice(&self.port.to_be_bytes());
        o.try_into().unwrap_or([0; 98])
    }
}

impl UdpResponse {
    pub fn decode(mut buf: &[u8], family: UdpFamily) -> Result<Self, CodecError> {
        let act = take_u32(&mut buf, "udp header")?;
        let tid = take_u32(&mut buf, "udp header")?;
        match act {
            UDP_ACTION_CONNECT => {
                let conn_id = u64::from_be_bytes(take_be(&mut buf, "udp connect")?);
                if !buf.is_empty() {
                    return Err(inv("udp connect too long"));
                }
                Ok(Self::Connect { tid, conn_id })
            }
            UDP_ACTION_ANNOUNCE => {
                let interval = take_u32(&mut buf, "udp announce")?;
                let leechers = take_u32(&mut buf, "udp announce")?;
                let seeders = take_u32(&mut buf, "udp announce")?;
                let peers = udp_peers(buf, family)?;
                Ok(Self::Announce {
                    tid,
                    interval,
                    leechers,
                    seeders,
                    peers,
                })
            }
            UDP_ACTION_SCRAPE => {
                if buf.len() < 12 {
                    return Err(CodecError::Truncated("udp scrape"));
                }
                let mut entries = Vec::new();
                let (chunks, _) = buf.as_chunks::<12>();
                for chunk in chunks {
                    let mut r = chunk.as_slice();
                    let s = take_u32(&mut r, "udp scrape")?;
                    let c = take_u32(&mut r, "udp scrape")?;
                    let l = take_u32(&mut r, "udp scrape")?;
                    entries.push([s, c, l]);
                }
                Ok(Self::Scrape { tid, entries })
            }
            UDP_ACTION_ERROR => {
                let m = if buf.is_empty() {
                    "Unknown error".into()
                } else {
                    String::from_utf8_lossy(buf).into_owned()
                };
                Ok(Self::Error(tid, m))
            }
            _ => Err(inv(format!("unknown udp action: {act}"))),
        }
    }
}

fn udp_peers(buf: &[u8], family: UdpFamily) -> Result<Vec<CompactAddr>, CodecError> {
    let n = if family == UdpFamily::V4 { 6 } else { 18 };
    let s = buf
        .get(..(buf.len() / n) * n)
        .ok_or(CodecError::Truncated("udp peers"))?;
    Ok(match family {
        UdpFamily::V4 => CompactAddr::decode_v4(s)?
            .into_iter()
            .map(CompactAddr::V4)
            .collect(),
        UdpFamily::V6 => CompactAddr::decode_v6(s)?
            .into_iter()
            .map(CompactAddr::V6)
            .collect(),
    })
}

fn take_be<const N: usize>(buf: &mut &[u8], ctx: &'static str) -> Result<[u8; N], CodecError> {
    let (h, t) = buf.split_at_checked(N).ok_or(CodecError::Truncated(ctx))?;
    *buf = t;
    h.try_into().map_err(|_| CodecError::Truncated(ctx))
}

fn take_u32(buf: &mut &[u8], ctx: &'static str) -> Result<u32, CodecError> {
    Ok(u32::from_be_bytes(take_be(buf, ctx)?))
}
