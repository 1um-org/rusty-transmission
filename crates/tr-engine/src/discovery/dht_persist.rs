use std::collections::BTreeMap;
use std::io::{ErrorKind, Read};
use std::net::{SocketAddr, SocketAddrV4, SocketAddrV6};
use std::path::Path;

use nix::fcntl::OFlag;
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_TRACKER};
use tr_codec::{CodecError, CompactAddr, SocketAddr4, SocketAddr6};

use super::dht_table::{NodeId, Routing};
use crate::disk::confined_fs::{ConfinedDir, FileOpenOptions};
use crate::disk::lock::write_state_atomic;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::seams::{PrivacyProfile, RngMode};

pub(super) const MAX_NODES: usize = 300;
pub const ID_TTL: i64 = 30 * 24 * 60 * 60;
const MAX_FILE: usize = 32_768;
const STATE_FILE: &str = "dht.dat";

pub(super) struct Identity {
    pub id: NodeId,
    pub timestamp: i64,
}

impl Identity {
    pub fn load(
        dir: &ConfinedDir,
        profile: PrivacyProfile,
        rng: &mut RngMode,
        now: i64,
    ) -> Result<(Self, Vec<SocketAddr>), EngineError> {
        let raw = match read_optional(dir, Path::new(STATE_FILE), profile) {
            Err(EngineError::Codec(CodecError::TooLarge { max })) => {
                log::warn!("Ignoring oversized {STATE_FILE} (limit {max} bytes)");
                None
            }
            other => other?,
        };
        let state = raw.and_then(|bytes| bencode::decode(&bytes, MAX_DEPTH_TRACKER).ok());
        let mut id = [0; 20];
        rng.fill_bytes(&mut id)?;
        Ok(Self::restore(state.as_ref(), id, now))
    }

    pub fn restore(
        state: Option<&BencValue>,
        fresh_id: NodeId,
        now: i64,
    ) -> (Self, Vec<SocketAddr>) {
        let mut identity = Self {
            id: fresh_id,
            timestamp: now,
        };
        let mut nodes = Vec::new();
        if let Some(state) = state {
            if let Some(timestamp) = state.get(b"id_timestamp").and_then(BencValue::as_int)
                && timestamp.saturating_add(ID_TTL) > now
                && let Some(id) = state.get(b"id").and_then(BencValue::as_bytes)
                && let Ok(id) = <NodeId>::try_from(id)
            {
                identity = Self { id, timestamp };
            }
            if let Some(bytes) = state.get(b"nodes").and_then(BencValue::as_bytes)
                && bytes.len().is_multiple_of(6)
                && let Ok(addrs) = CompactAddr::decode_v4(
                    bytes
                        .get(..bytes.len().min(MAX_NODES * 6))
                        .unwrap_or_default(),
                )
            {
                nodes.extend(
                    addrs
                        .into_iter()
                        .map(|addr| socket_addr(CompactAddr::V4(addr))),
                );
            }
            if let Some(bytes) = state.get(b"nodes6").and_then(BencValue::as_bytes)
                && bytes.len().is_multiple_of(18)
                && let Ok(addrs) = CompactAddr::decode_v6(
                    bytes
                        .get(..bytes.len().min(MAX_NODES * 18))
                        .unwrap_or_default(),
                )
            {
                nodes.extend(
                    addrs
                        .into_iter()
                        .map(|addr| socket_addr(CompactAddr::V6(addr))),
                );
            }
        }
        (identity, nodes)
    }

    pub fn snapshot(&self, routing: &Routing, now: i64) -> Option<Vec<u8>> {
        let v4 = routing.table(IpFamily::V4);
        let v6 = routing.table(IpFamily::V6);
        if !(v4.ready(now) || v6.ready(now)) {
            return None;
        }
        let v4: Vec<_> = v4
            .good_addrs(now)
            .take(MAX_NODES)
            .filter_map(|addr| match compact_addr(addr) {
                CompactAddr::V4(addr) => Some(addr),
                CompactAddr::V6(_) => None,
            })
            .collect();
        let v6: Vec<_> = v6
            .good_addrs(now)
            .take(MAX_NODES)
            .filter_map(|addr| match compact_addr(addr) {
                CompactAddr::V6(addr) => Some(addr),
                CompactAddr::V4(_) => None,
            })
            .collect();
        let mut dict = BTreeMap::from([
            (b"id".to_vec(), BencValue::Bytes(self.id.to_vec())),
            (b"id_timestamp".to_vec(), BencValue::Int(self.timestamp)),
        ]);
        if !v4.is_empty() {
            dict.insert(
                b"nodes".to_vec(),
                BencValue::Bytes(CompactAddr::encode_v4(&v4)),
            );
        }
        if !v6.is_empty() {
            dict.insert(
                b"nodes6".to_vec(),
                BencValue::Bytes(CompactAddr::encode_v6(&v6)),
            );
        }
        Some(bencode::encode(&BencValue::Dict(dict)))
    }
}

pub(super) fn save(dir: &ConfinedDir, bytes: &[u8]) -> Result<(), EngineError> {
    write_state_atomic(dir, STATE_FILE, bytes, true)
}

pub(super) fn bootstrap_hosts(
    dir: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Result<Vec<(String, u16)>, EngineError> {
    if path.as_os_str().is_empty() {
        return Ok(Vec::new());
    }
    let Some(bytes) = read_optional(dir, path, profile)? else {
        return Ok(Vec::new());
    };
    Ok(String::from_utf8_lossy(&bytes)
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let host = fields.next()?;
            let port: u16 = fields.next()?.parse().ok()?;
            (port != 0).then(|| (host.to_owned(), port))
        })
        .take(MAX_NODES)
        .collect())
}

fn read_optional(
    dir: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Result<Option<Vec<u8>>, EngineError> {
    let (file, _) = match dir.open_file(path, FileOpenOptions::new(OFlag::O_RDONLY, 0), profile) {
        Ok(files) => files,
        Err(EngineError::Io(error)) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > MAX_FILE {
        return Err(CodecError::TooLarge { max: MAX_FILE }.into());
    }
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests;

pub(super) fn compact_addr(addr: SocketAddr) -> CompactAddr {
    match addr {
        SocketAddr::V4(addr) => CompactAddr::V4(SocketAddr4 {
            ip: addr.ip().octets(),
            port: addr.port(),
        }),
        SocketAddr::V6(addr) => CompactAddr::V6(SocketAddr6 {
            ip: addr.ip().octets(),
            port: addr.port(),
        }),
    }
}

pub(super) fn socket_addr(addr: CompactAddr) -> SocketAddr {
    match addr {
        CompactAddr::V4(addr) => SocketAddrV4::new(addr.ip.into(), addr.port).into(),
        CompactAddr::V6(addr) => SocketAddrV6::new(addr.ip.into(), addr.port, 0, 0).into(),
    }
}
