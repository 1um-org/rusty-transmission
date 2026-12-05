#![forbid(unsafe_code)]

//! Per-peer rates, periodic upkeep, DND sync and swarm statistics.

use super::{PeerBook, PeerControl};
use crate::peer::mgr::PeerManager;
use crate::peer::wire::{KEEPALIVE_INTERVAL, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::torrent::TorrentId;
use crate::torrent::peers_stats::{PeerSourceCounts, SwarmStats};
use tr_codec::bitfield::Bitfield;
use tr_codec::wire::bt_msg::BtMsg;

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
        if let Some(peer) = self.peers.get_mut(&id)
            && peer.wire.local_choking != choke
        {
            if choke {
                peer.wire.local_choking = true;
                peer.uploads.clear();
            }
            let msg = if choke { BtMsg::Choke } else { BtMsg::Unchoke };
            let _ = self.queue(control, id, msg, options, now);
        }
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
        let idle = |p: &super::ActivePeer| {
            if p.wire.last_received_ms != 0 {
                now.saturating_sub(p.wire.last_received_ms)
            } else {
                0
            }
        };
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
        let idle_ms = 4 * KEEPALIVE_INTERVAL.as_millis() as u64;
        let (mut idle, mut msgs, mut pending) = (Vec::new(), Vec::new(), Vec::new());
        for (&id, peer) in &mut self.peers {
            if peer.wire.last_received_ms == 0 {
                (peer.wire.last_received_ms, peer.wire.last_sent_ms) = (now, now);
            }
            if now.saturating_sub(peer.wire.last_received_ms) > idle_ms {
                idle.push(id);
                continue;
            }
            for r in peer.pieces.expire(now) {
                msgs.push((id, cancel_msg(r)));
            }
            if peer.wire.keepalive_due(now) {
                msgs.push((id, BtMsg::KeepAlive));
            }
            if !peer.outbound.is_empty() {
                pending.push(id);
            }
        }
        for (id, msg) in msgs {
            let _ = self.queue(control, id, msg, options, now);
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
            let mut msgs = Vec::new();
            if wanted.count() < wanted.size() {
                for r in peer.pieces.cancel_unwanted(wanted) {
                    msgs.push(cancel_msg(r));
                }
            }
            let avail = peer.inbound.availability();
            let interested = !avail.has_none()
                && (0..wanted.size()).any(|p| wanted.test(p) && !have.test(p) && avail.test(p));
            let flip = interested != peer.wire.local_interested;
            if flip && interested {
                msgs.push(BtMsg::Interested);
            } else if flip {
                msgs.push(BtMsg::NotInterested);
            }
            for msg in msgs {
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
        for peer in swarm.connected.keys().filter_map(|pid| self.peers.get(pid)) {
            sending = sending.saturating_add(u16::from(peer.pieces.pending() > 0));
            let up = !peer.uploads.is_empty()
                || (!peer.wire.local_choking && peer.wire.remote_interested);
            getting = getting.saturating_add(u16::from(up));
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

fn cancel_msg(r: BlockRequest) -> BtMsg<'static> {
    BtMsg::Cancel {
        index: r.piece,
        offset: r.offset,
        length: r.length,
    }
}

fn record_source(c: &mut PeerSourceCounts, source: PeerSource) {
    match source {
        PeerSource::Incoming => c.incoming = c.incoming.saturating_add(1),
        PeerSource::Lpd => c.lpd = c.lpd.saturating_add(1),
        PeerSource::Tracker => c.tracker = c.tracker.saturating_add(1),
        PeerSource::Dht => c.dht = c.dht.saturating_add(1),
        PeerSource::Pex => c.pex = c.pex.saturating_add(1),
        PeerSource::Resume => c.resume = c.resume.saturating_add(1),
        PeerSource::Ltep => c.ltep = c.ltep.saturating_add(1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peer::{handshake::*, io::PeerTransport, *};
    use crate::spawner::ReactorTasks;
    use crate::torrent::{Torrent, TorrentState, state::TorrentEntry};
    use crate::{bandwidth::BandwidthTree, disk::cache::BlockPool, net::FamilyPolicy};
    use bytes::{Bytes, BytesMut};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::{InfoHash, PeerId};
    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
    struct Ctx(PeerManager, BandwidthTree, BlockPool);
    fn ctrl(c: &mut Ctx) -> PeerControl<'_> {
        PeerControl {
            manager: &mut c.0,
            bandwidth: &mut c.1,
            pool: &mut c.2,
        }
    }
    type Rig = (PeerBook, PeerConnectionId, Ctx, ReactorTasks<()>);

    async fn setup(peer_id: [u8; 20]) -> Res<Rig> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let remote = listener.local_addr()?;
        let (stream, _a) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
        let peer = PeerAddr::new(remote)?;
        let tp = PeerTransport::tcp(stream, peer, FamilyPolicy::V4Only)?;
        let (tid, hash, peer_id) = (TorrentId(1), InfoHash([1; 20]), PeerId(peer_id));
        let mut entry = TorrentEntry::new(Torrent::from_magnet(tid, hash), String::new(), None, 0);
        entry.torrent.state = TorrentState::Running;
        let hs = HandshakeOutcome {
            torrent: HandshakeTorrent {
                torrent: tid,
                info_hash: hash,
                peer_id,
                private: false,
            },
            peer,
            peer_id,
            flags: Default::default(),
            transport: TransportKind::Tcp,
            direction: PeerDirection::Outbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Default::default(),
        };
        let mgr = PeerManager::new(200, FamilyPolicy::V4Only);
        let mut ctx = Ctx(mgr, BandwidthTree::default(), BlockPool::new());
        let (mut tasks, mut book) = (ReactorTasks::default(), PeerBook::default());
        let (bl, (tx, _rx)) = (Default::default(), peer_io_event_channel());
        let id = book.attach(&mut ctrl(&mut ctx), &entry, hs, tp, &bl, (&mut tasks, tx))?;
        Ok((book, id, ctx, tasks))
    }

    #[tokio::test]
    async fn seed_to_seed_requires_local_done_and_upload_only() -> Res {
        let (mut book, id, _ctx, mut tasks) = setup([2; 20]).await?;
        assert!(book.seed_to_seed_peers(|_| true).is_empty());
        let a = book.peers.get_mut(&id).ok_or("peer missing")?;
        let mut buf = BytesMut::from(&[0, 0, 0, 2, 5, 0xFF][..]);
        a.inbound
            .receive(&mut a.wire, &mut buf, Default::default(), 1)?;
        assert_eq!(book.seed_to_seed_peers(|_| true), vec![id]);
        assert!(book.seed_to_seed_peers(|_| false).is_empty());
        tasks.shutdown().await;
        Ok(())
    }

    #[tokio::test]
    async fn choke_dnd_stats_and_active_torrents() -> Res {
        let (mut book, id, mut ctx, mut tasks) = setup(*b"-TR4140-000000000000").await?;
        let mut ctrl = ctrl(&mut ctx);
        let opts = WireOptions::default();
        let active: Vec<_> = book.active_torrents().collect();
        assert_eq!(active, vec![TorrentId(1)]);
        let peer = book.get(id).ok_or("missing")?;
        assert_eq!(peer.client_name, "Transmission 4.1.4");
        let w = PeerIoEvent::Written {
            peer: id,
            bytes: 50,
            upload_credit: 0,
            piece_bytes: 0,
        };
        let r = PeerIoEvent::Read {
            peer: id,
            bytes: Bytes::from_static(&[0; 4]),
        };
        book.on_event(&mut ctrl, w, opts, 1)?;
        book.on_event(&mut ctrl, r, opts, 2)?;
        let active = book.peers.get_mut(&id).ok_or("missing")?;
        assert_eq!((active.bytes_to_peer, active.bytes_to_client), (50, 4));
        let mut bf = BytesMut::from(&[0, 0, 0, 2, 5, 0x40][..]);
        active.inbound.receive(&mut active.wire, &mut bf, opts, 2)?;
        let (mut wanted, have) = (Bitfield::new(8), Bitfield::new(8));
        for (bit, now, exp) in [(0, 3, false), (1, 4, true)] {
            wanted.set(bit, true);
            book.sync_dnd(&mut ctrl, TorrentId(1), (&wanted, &have), opts, now);
            assert_eq!(book.get(id).ok_or("missing")?.wire.local_interested, exp);
        }
        book.set_choke(&mut ctrl, id, false, opts, 5);
        if let Some(mb) = book.mailbox(id) {
            while mb.try_send(PeerIoCommand::ReadAllowance(0)).is_ok() {}
        }
        book.set_choke(&mut ctrl, id, true, opts, 6);
        assert!(book.get(id).ok_or("missing")?.wire.local_choking);
        assert!(book.disconnect(&mut ctrl, id) && book.active_torrents().next().is_none());
        tasks.shutdown().await;
        Ok(())
    }
}
