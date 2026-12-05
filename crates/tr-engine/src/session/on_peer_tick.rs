#![forbid(unsafe_code)]

//! Per-peer rates, periodic upkeep, DND sync and swarm statistics.

use tr_codec::bitfield::Bitfield;
use tr_codec::wire::bt_msg::BtMsg;

use crate::peer::mgr::PeerManager;
use crate::peer::wire::{KEEPALIVE_INTERVAL, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::torrent::TorrentId;
use crate::torrent::peers_stats::{PeerSourceCounts, SwarmStats};

use super::{PeerBook, PeerControl};

const IDLE_TIMEOUT_MS: u64 = 4 * KEEPALIVE_INTERVAL.as_millis() as u64;

impl PeerBook {
    /// 20s `(download, upload)` bytes/second for one peer.
    pub fn rates(&self, id: PeerConnectionId, now_ms: u64) -> (u64, u64) {
        self.peers.get(&id).map_or((0, 0), |p| {
            (p.rates.download.rate(now_ms), p.rates.upload.rate(now_ms))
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
            peer.wire.local_choking = true;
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
        let (mut idle, mut cancels, mut alive, mut pending) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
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
            if !peer.outbound.is_empty() {
                pending.push(id);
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
        for id in pending {
            if self.peers.get(&id).is_some_and(|p| !p.outbound.is_empty()) {
                self.flush(control, id, options, now);
            }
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
        for id in ids {
            let Some(peer) = self.peers.get_mut(&id) else {
                continue;
            };
            let cancels = if wanted.count() < wanted.size() {
                peer.pieces.cancel_unwanted(wanted)
            } else {
                Vec::new()
            };
            let avail = peer.inbound.availability();
            let interested = !avail.has_none()
                && (0..wanted.size()).any(|p| wanted.test(p) && !have.test(p) && avail.test(p));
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
    use bytes::{Bytes, BytesMut};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::{InfoHash, PeerId};

    use crate::net::FamilyPolicy;
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::io::PeerTransport;
    use crate::peer::{PeerAddr, PeerDirection, PeerIoCommand, PeerIoEvent, TransportKind};
    use crate::spawner::ReactorTasks;
    use crate::torrent::state::TorrentEntry;
    use crate::torrent::{Torrent, TorrentState};

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;
    type TestRig = (PeerBook, PeerConnectionId, PeerManager, crate::bandwidth::BandwidthTree, crate::disk::cache::BlockPool, ReactorTasks<()>);

    async fn setup(peer_id: [u8; 20]) -> Result<TestRig, Box<dyn std::error::Error>> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let remote = listener.local_addr()?;
        let (stream, _a) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
        let peer = PeerAddr::new(remote)?;
        let tp = PeerTransport::tcp(stream, peer, FamilyPolicy::V4Only)?;
        let (tid, hash) = (TorrentId(1), InfoHash([1; 20]));
        let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
        entry.torrent.state = TorrentState::Running;
        let hs = HandshakeOutcome {
            torrent: HandshakeTorrent { torrent: tid, info_hash: hash, peer_id: PeerId(peer_id), private: false },
            peer,
            peer_id: PeerId(peer_id),
            flags: Default::default(),
            transport: TransportKind::Tcp,
            direction: PeerDirection::Outbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Default::default(),
        };
        let (mut mgr, mut bw, mut pool) = (PeerManager::new(200, FamilyPolicy::V4Only), Default::default(), crate::disk::cache::BlockPool::new());
        let mut ctrl = PeerControl { manager: &mut mgr, bandwidth: &mut bw, pool: &mut pool };
        let (mut tasks, (tx, _rx)) = (ReactorTasks::default(), crate::peer::peer_io_event_channel());
        let (mut book, bl) = (PeerBook::default(), Default::default());
        let id = book.attach(&mut ctrl, &entry, hs, tp, &bl, (&mut tasks, tx))?;
        Ok((book, id, mgr, bw, pool, tasks))
    }

    #[tokio::test]
    async fn seed_to_seed_requires_local_done_and_upload_only() -> TestResult {
        let (mut book, id, _mgr, _bw, _pool, mut tasks) = setup([2; 20]).await?;
        assert!(book.seed_to_seed_peers(|_| true).is_empty());
        let opts = WireOptions::default();
        let active = book.peers.get_mut(&id).ok_or("peer missing")?;
        let mut input = BytesMut::from(&[0, 0, 0, 2, 5, 0xFF][..]);
        active.inbound.receive(&mut active.wire, &mut input, opts, 1)?;
        assert_eq!(book.seed_to_seed_peers(|_| true), vec![id]);
        assert!(book.seed_to_seed_peers(|_| false).is_empty());
        tasks.shutdown().await;
        Ok(())
    }

    #[tokio::test]
    async fn choke_dnd_stats_and_active_torrents() -> TestResult {
        let (mut book, id, mut mgr, mut bw, mut pool, mut tasks) = setup(*b"-TR4140-000000000000").await?;
        let mut ctrl = PeerControl { manager: &mut mgr, bandwidth: &mut bw, pool: &mut pool };
        let opts = WireOptions::default();
        assert_eq!(book.active_torrents().collect::<Vec<_>>(), vec![TorrentId(1)]);
        assert_eq!(book.get(id).ok_or("missing")?.client_name, "Transmission 4.1.4");
        book.on_event(&mut ctrl, PeerIoEvent::Written { peer: id, bytes: 50, upload_credit: 0, piece_bytes: 0 }, opts, 1)?;
        book.on_event(&mut ctrl, PeerIoEvent::Read { peer: id, bytes: Bytes::from_static(&[0; 4]) }, opts, 2)?;
        let active = book.peers.get_mut(&id).ok_or("missing")?;
        assert_eq!((active.bytes_to_peer, active.bytes_to_client), (50, 4));
        let mut bf = BytesMut::from(&[0, 0, 0, 2, 5, 0x40][..]);
        active.inbound.receive(&mut active.wire, &mut bf, opts, 2)?;
        let (mut wanted, have) = (Bitfield::new(8), Bitfield::new(8));
        wanted.set(0, true);
        book.sync_dnd(&mut ctrl, TorrentId(1), (&wanted, &have), opts, 3);
        assert!(!book.get(id).ok_or("missing")?.wire.local_interested);
        wanted.set(1, true);
        book.sync_dnd(&mut ctrl, TorrentId(1), (&wanted, &have), opts, 4);
        assert!(book.get(id).ok_or("missing")?.wire.local_interested);
        book.set_choke(&mut ctrl, id, false, opts, 5);
        if let Some(mb) = book.mailbox(id) { while mb.try_send(PeerIoCommand::ReadAllowance(0)).is_ok() {} }
        book.set_choke(&mut ctrl, id, true, opts, 6);
        assert!(book.get(id).ok_or("missing")?.wire.local_choking);
        assert!(book.disconnect(&mut ctrl, id) && book.active_torrents().next().is_none());
        tasks.shutdown().await;
        Ok(())
    }
}
