#![forbid(unsafe_code)]

//! DHT announced peer storage with per-torrent and global caps.

use std::collections::BTreeMap;
use std::net::SocketAddr;

use tr_codec::InfoHash;

use crate::net::IpFamily;

const PEER_TTL: i64 = 32 * 60;

#[derive(Default)]
pub(super) struct PeerStorage(BTreeMap<InfoHash, BTreeMap<SocketAddr, i64>>);

impl PeerStorage {
    pub fn expire(&mut self, now: i64) {
        self.0.retain(|_, peers| {
            peers.retain(|_, expires| *expires > now);
            !peers.is_empty()
        });
    }

    pub fn insert(&mut self, hash: InfoHash, addr: SocketAddr, now: i64) {
        if self.0.len() >= 16_384 && !self.0.contains_key(&hash) {
            return;
        }
        let peers = self.0.entry(hash).or_default();
        if peers.len() < 2048 || peers.contains_key(&addr) {
            peers.insert(addr, now.saturating_add(PEER_TTL));
        }
    }

    pub fn get(
        &self,
        hash: InfoHash,
        family: IpFamily,
        now: i64,
    ) -> impl Iterator<Item = SocketAddr> + '_ {
        self.0
            .get(&hash)
            .into_iter()
            .flat_map(|peers| peers.iter())
            .filter_map(move |(&addr, &expires)| {
                (expires > now && IpFamily::of(addr.ip()) == family).then_some(addr)
            })
    }
}
