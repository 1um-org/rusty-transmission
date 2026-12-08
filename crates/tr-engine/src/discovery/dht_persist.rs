use std::collections::{BTreeMap, VecDeque};
use std::io::{ErrorKind, Read};
use std::net::{IpAddr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::path::Path;

use nix::fcntl::OFlag;
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_TRACKER};
use tr_codec::{CodecError, CompactAddr, SocketAddr4, SocketAddr6};

use super::dht_table::{NodeId, Routing};
use crate::disk::confined_fs::{ConfinedDir, FileOpenOptions};
use crate::disk::lock::write_state_atomic;
use crate::error::EngineError;
use crate::net::{IpFamily, dns};
use crate::seams::{PrivacyProfile, RngMode};
use crate::spawner::DnsProcPool;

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
                && let Some(slice) = bytes.get(..bytes.len().min(MAX_NODES * 6))
                && let Ok(addrs) = CompactAddr::decode_v4(slice)
            {
                nodes.extend(addrs.into_iter().map(|a| socket_addr(CompactAddr::V4(a))));
            }
            if let Some(bytes) = state.get(b"nodes6").and_then(BencValue::as_bytes)
                && bytes.len().is_multiple_of(18)
                && let Some(slice) = bytes.get(..bytes.len().min(MAX_NODES * 18))
                && let Ok(addrs) = CompactAddr::decode_v6(slice)
            {
                nodes.extend(addrs.into_iter().map(|a| socket_addr(CompactAddr::V6(a))));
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
        let mut v4_out = Vec::new();
        for addr in v4.good_addrs(now).take(MAX_NODES) {
            if let CompactAddr::V4(addr) = compact_addr(addr) {
                v4_out.push(addr);
            }
        }
        let mut v6_out = Vec::new();
        for addr in v6.good_addrs(now).take(MAX_NODES) {
            if let CompactAddr::V6(addr) = compact_addr(addr) {
                v6_out.push(addr);
            }
        }
        let mut dict = BTreeMap::from([
            (b"id".to_vec(), BencValue::Bytes(self.id.to_vec())),
            (b"id_timestamp".to_vec(), BencValue::Int(self.timestamp)),
        ]);
        if !v4_out.is_empty() {
            let bytes = CompactAddr::encode_v4(&v4_out);
            dict.insert(b"nodes".to_vec(), BencValue::Bytes(bytes));
        }
        if !v6_out.is_empty() {
            let bytes = CompactAddr::encode_v6(&v6_out);
            dict.insert(b"nodes6".to_vec(), BencValue::Bytes(bytes));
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

pub(super) type DnsQueue = VecDeque<dns::DnsReply>;

pub(super) fn bootstrap_delay(added: usize) -> u64 {
    match added {
        0..=7 => 2,
        8..=15 => 15,
        _ => 40,
    }
}

pub(super) fn collect_bootstrap_hosts(
    hosts: Vec<(String, u16)>,
    nodes: &mut Vec<SocketAddr>,
    allows: &dyn Fn(SocketAddr) -> bool,
) -> Vec<(String, u16)> {
    let mut names = Vec::new();
    for (host, port) in hosts {
        if let Ok(ip) = host.parse::<IpAddr>() {
            let addr = SocketAddr::new(ip, port);
            if allows(addr) && !nodes.contains(&addr) && nodes.len() < MAX_NODES * 2 {
                nodes.push(addr);
            }
        } else {
            names.push((host, port));
        }
    }
    names
}

pub(super) fn record_dns_seeds(
    addrs: Vec<SocketAddr>,
    dns_seeds: &mut Vec<SocketAddr>,
    bootstrap: &mut VecDeque<SocketAddr>,
    allows: &dyn Fn(SocketAddr) -> bool,
) {
    for addr in addrs.into_iter().take(MAX_NODES).filter(|&a| allows(a)) {
        if dns_seeds.len() < MAX_NODES * 2 && !dns_seeds.contains(&addr) {
            dns_seeds.push(addr);
        }
        if bootstrap.len() < MAX_NODES * 2 && !bootstrap.contains(&addr) {
            bootstrap.push_back(addr);
        }
    }
}

pub(super) fn queue_dns_hosts(
    pool: &mut DnsProcPool,
    hosts: &[(String, u16)],
    v6: bool,
    queue: &mut DnsQueue,
) -> u64 {
    let mut queued = 0;
    for (host, port) in hosts {
        match dns::submit_lookup(pool, host, *port, v6) {
            Ok(reply) => {
                queue.push_back(reply);
                queued += 1;
            }
            Err(e) => log::debug!("DHT bootstrap DNS lookup skipped for {host}: {e}"),
        }
    }
    queued
}

pub(super) async fn next_dns(p: &mut DnsQueue) -> Option<Result<Vec<SocketAddr>, EngineError>> {
    let result = p.front_mut()?.await;
    p.pop_front();
    result.ok()
}
