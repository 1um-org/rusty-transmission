#![forbid(unsafe_code)]

//! Per-peer rates, periodic upkeep, DND sync and swarm statistics.

use std::collections::BTreeMap;

use tr_codec::bitfield::Bitfield;
use tr_codec::wire::bt_msg::BtMsg;

use crate::peer::mgr::PeerManager;
use crate::peer::wire::{KEEPALIVE_INTERVAL, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::torrent::TorrentId;
use crate::torrent::peers_stats::{PeerSourceCounts, SwarmStats};

use super::{PeerBook, PeerControl};

const RATE_WINDOW_SECS: u64 = 20;
const IDLE_TIMEOUT_MS: u64 = 4 * KEEPALIVE_INTERVAL.as_millis() as u64;

/// Sliding window of per-second byte buckets.
#[derive(Default)]
pub struct RateWindow(BTreeMap<u64, u64>);

impl RateWindow {
    pub fn add(&mut self, bytes: u64, now_ms: u64) {
        let sec = now_ms / 1000;
        let slot = self.0.entry(sec).or_default();
        *slot = slot.saturating_add(bytes);
        self.0.retain(|&s, _| s + RATE_WINDOW_SECS > sec);
    }

    pub fn rate(&self, now_ms: u64) -> u64 {
        let sec = now_ms / 1000;
        let total = self
            .0
            .iter()
            .filter(|&(&s, _)| s + RATE_WINDOW_SECS > sec)
            .fold(0u64, |acc, (_, &b)| acc.saturating_add(b));
        total / RATE_WINDOW_SECS
    }
}

#[derive(Default)]
pub struct PeerRates {
    pub down: RateWindow,
    pub up: RateWindow,
}

impl PeerBook {
    /// 20s `(download, upload)` bytes/second for one peer.
    pub fn rates(&self, id: PeerConnectionId, now_ms: u64) -> (u64, u64) {
        self.peers.get(&id).map_or((0, 0), |p| {
            (p.rates.down.rate(now_ms), p.rates.up.rate(now_ms))
        })
    }

    /// Applies a choke decision only when it changes state; choking drops queued uploads.
    pub fn set_choke(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        choke: bool,
        options: WireOptions,
        now: u64,
    ) {
        let Some(peer) = self.peers.get_mut(&id) else {
            return;
        };
        if peer.wire.local_choking == choke {
            return;
        }
        if choke {
            peer.uploads.clear();
        }
        let msg = if choke { BtMsg::Choke } else { BtMsg::Unchoke };
        let _ = self.queue(control, id, msg, options, now);
    }

    /// Peers that are upload-only while our torrent is complete (redundant seed-to-seed links).
    pub fn seed_to_seed_peers(
        &self,
        is_local_done: impl Fn(TorrentId) -> bool,
    ) -> Vec<PeerConnectionId> {
        let seeds = self.peers.iter();
        let both = |p: &super::ActivePeer| {
            is_local_done(p.connection.torrent) && p.inbound.is_upload_only()
        };
        seeds.filter(|(_, p)| both(p)).map(|(&id, _)| id).collect()
    }

    /// Per-peer idle time (ms since last receive) for eviction scoring.
    pub fn idle_scores(&self, now: u64) -> Vec<(PeerConnectionId, TorrentId, u64)> {
        let peers = self.peers.iter();
        let idle = |p: &super::ActivePeer| now.saturating_sub(p.wire.last_received_ms);
        peers
            .map(|(&id, p)| (id, p.connection.torrent, idle(p)))
            .collect()
    }

    /// Expires stale requests, sends keepalives, and returns idle peers to drop.
    pub fn tick(
        &mut self,
        control: &mut PeerControl<'_>,
        options: WireOptions,
        now: u64,
    ) -> Vec<PeerConnectionId> {
        let (mut idle, mut cancels, mut alive) = (Vec::new(), Vec::new(), Vec::new());
        for (&id, peer) in &mut self.peers {
            if peer.wire.last_received_ms == 0 {
                peer.wire.last_received_ms = now;
                peer.wire.last_sent_ms = now;
            }
            if now.saturating_sub(peer.wire.last_received_ms) > IDLE_TIMEOUT_MS {
                idle.push(id);
                continue;
            }
            cancels.extend(peer.pieces.expire(now).into_iter().map(|r| (id, r)));
            if peer.wire.keepalive_due(now) {
                alive.push(id);
            }
        }
        for (id, r) in cancels {
            let (index, offset, length) = (r.piece, r.offset, r.length);
            let msg = BtMsg::Cancel {
                index,
                offset,
                length,
            };
            let _ = self.queue(control, id, msg, options, now);
        }
        for id in alive {
            let _ = self.queue(control, id, BtMsg::KeepAlive, options, now);
        }
        idle
    }

    /// Cancels outstanding requests for unwanted pieces and refreshes our interest.
    pub fn sync_dnd(
        &mut self,
        control: &mut PeerControl<'_>,
        torrent: TorrentId,
        (wanted, have): (&Bitfield, &Bitfield),
        options: WireOptions,
        now: u64,
    ) {
        let ids = self.by_torrent.get(&torrent).cloned().unwrap_or_default();
        let missing = (0..wanted.size()).any(|p| wanted.test(p) && !have.test(p));
        for id in ids {
            let Some(peer) = self.peers.get_mut(&id) else {
                continue;
            };
            let cancels = if wanted.count() < wanted.size() {
                peer.pieces.cancel_unwanted(wanted)
            } else {
                Vec::new()
            };
            let interested = missing && !peer.inbound.availability().has_none();
            let flip = interested != peer.wire.local_interested;
            for BlockRequest {
                piece: index,
                offset,
                length,
            } in cancels
            {
                let msg = BtMsg::Cancel {
                    index,
                    offset,
                    length,
                };
                let _ = self.queue(control, id, msg, options, now);
            }
            if flip {
                let msg = if interested {
                    BtMsg::Interested
                } else {
                    BtMsg::NotInterested
                };
                let _ = self.queue(control, id, msg, options, now);
            }
        }
    }

    pub fn swarm_stats(&self, manager: &PeerManager, id: TorrentId) -> SwarmStats {
        let Some(swarm) = manager.swarm(id) else {
            return SwarmStats::default();
        };
        let (mut peers_from, mut known_peers_from) = Default::default();
        for src in swarm.ever_from.values() {
            record_source(&mut peers_from, *src);
        }
        for cand in swarm.candidates.values() {
            record_source(&mut known_peers_from, cand.source);
        }
        let (mut sending, mut getting) = (0u16, 0u16);
        for pid in swarm.connected.keys() {
            if let Some(peer) = self.peers.get(pid) {
                if peer.pieces.pending() > 0 {
                    sending = sending.saturating_add(1);
                }
                if !peer.uploads.is_empty()
                    || (!peer.wire.local_choking && peer.wire.remote_interested)
                {
                    getting = getting.saturating_add(1);
                }
            }
        }
        SwarmStats {
            peers_connected: u16::try_from(swarm.connected.len()).unwrap_or(u16::MAX),
            peers_sending_to_us: sending,
            peers_getting_from_us: getting,
            webseeds_sending_to_us: 0,
            peers_from,
            known_peers_from,
        }
    }
}

fn record_source(counts: &mut PeerSourceCounts, source: PeerSource) {
    let slot = match source {
        PeerSource::Incoming => &mut counts.incoming,
        PeerSource::Lpd => &mut counts.lpd,
        PeerSource::Tracker => &mut counts.tracker,
        PeerSource::Dht => &mut counts.dht,
        PeerSource::Pex => &mut counts.pex,
        PeerSource::Resume => &mut counts.resume,
        PeerSource::Ltep => &mut counts.ltep,
    };
    *slot = slot.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use bytes::BytesMut;
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::{InfoHash, PeerId};

    use crate::net::FamilyPolicy;
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::io::PeerTransport;
    use crate::peer::{PeerAddr, PeerDirection, TransportKind};
    use crate::spawner::ReactorTasks;
    use crate::torrent::state::TorrentEntry;
    use crate::torrent::{Torrent, TorrentState};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[tokio::test]
    async fn seed_to_seed_requires_local_done_and_upload_only() -> TestResult {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let remote = listener.local_addr()?;
        let (stream, _a) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
        let peer = PeerAddr::new(remote)?;
        let tp = PeerTransport::tcp(stream, peer, FamilyPolicy::V4Only)?;
        let (tid, hash) = (TorrentId(1), InfoHash([1; 20]));
        let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
        entry.torrent.state = TorrentState::Running;
        let hs = HandshakeOutcome {
            torrent: HandshakeTorrent {
                torrent: tid,
                info_hash: hash,
                peer_id: PeerId([2; 20]),
                private: false,
            },
            peer,
            peer_id: PeerId([2; 20]),
            flags: Default::default(),
            transport: TransportKind::Tcp,
            direction: PeerDirection::Outbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Default::default(),
        };
        let mut mgr = PeerManager::new(200, FamilyPolicy::V4Only);
        let (mut bw, mut pool) = (Default::default(), crate::disk::cache::BlockPool::new());
        let mut ctrl = PeerControl {
            manager: &mut mgr,
            bandwidth: &mut bw,
            pool: &mut pool,
        };
        let mut tasks = ReactorTasks::default();
        let (tx, _rx) = crate::peer::peer_io_event_channel();
        let (mut book, bl) = (PeerBook::default(), Default::default());
        let id = book.attach(&mut ctrl, &entry, hs, tp, &bl, (&mut tasks, tx))?;
        assert!(book.seed_to_seed_peers(|_| true).is_empty());
        let opts = WireOptions::default();
        let active = book.peers.get_mut(&id).ok_or("peer missing")?;
        let mut input = BytesMut::from(&[0, 0, 0, 2, 5, 0xFF][..]);
        active
            .inbound
            .receive(&mut active.wire, &mut input, opts, 1)?;
        assert_eq!(book.seed_to_seed_peers(|_| true), vec![id]);
        assert!(book.seed_to_seed_peers(|_| false).is_empty());
        tasks.shutdown().await;
        Ok(())
    }
}
