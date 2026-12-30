#![forbid(unsafe_code)]

//! Per-peer rates, periodic upkeep, DND sync and swarm statistics.

use super::{PeerBook, PeerControl};
use crate::peer::mgr::PeerManager;
use crate::peer::wire::{KEEPALIVE_INTERVAL, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::torrent::TorrentId;
use crate::torrent::peers_stats::{PeerSourceCounts, SwarmStats};
use tr_codec::{bitfield::Bitfield, wire::bt_msg::BtMsg};

impl PeerBook {
    pub fn get(&self, id: PeerConnectionId) -> Option<&super::ActivePeer> {
        self.peers.get(&id)
    }
    pub fn torrent_peers(&self, id: TorrentId) -> &[PeerConnectionId] {
        self.by_torrent.get(&id).map_or(&[], Vec::as_slice)
    }
    pub fn active_torrents(&self) -> impl Iterator<Item = TorrentId> + '_ {
        self.by_torrent.keys().copied()
    }
    pub fn mailbox(&self, id: PeerConnectionId) -> Option<&crate::peer::PeerIoMailbox> {
        self.peers.get(&id).map(|peer| &peer.mailbox)
    }
    pub fn take_pex_peers(&mut self) -> u64 {
        std::mem::take(&mut self.pex_peers)
    }
    pub fn has_other_pending(&self, torrent: TorrentId, exclude: PeerConnectionId) -> bool {
        self.torrent_peers(torrent)
            .iter()
            .any(|&id| id != exclude && self.peers.get(&id).is_some_and(|p| p.pieces.pending() > 0))
    }
    pub fn upload_credit_available(&self) -> usize {
        self.credit.available()
    }
    pub fn peer_upload_backlog(&self, id: PeerConnectionId) -> usize {
        self.credit.peer_used(id)
    }
    pub fn unchoked_count(&self) -> u64 {
        self.peers
            .values()
            .filter(|p| !p.wire.local_choking)
            .count() as u64
    }
    /// Estimated heap bytes held by active peer buffers and wire state.
    pub fn memory_bytes(&self) -> u64 {
        let mut total = self
            .peers
            .len()
            .saturating_mul(std::mem::size_of::<super::ActivePeer>());
        for p in self.peers.values() {
            total = total
                .saturating_add(p.input.capacity())
                .saturating_add(p.outbound.queued_bytes())
                .saturating_add(p.inbound.availability().raw_slice().map_or(0, <[u8]>::len))
                .saturating_add(p.pieces.memory_bytes())
                .saturating_add(
                    p.uploads
                        .len()
                        .saturating_mul(std::mem::size_of::<BlockRequest>()),
                );
        }
        u64::try_from(total).unwrap_or(u64::MAX)
    }
    pub fn stamp_connected(&mut self, id: PeerConnectionId, now_ms: u64) {
        self.last_now_ms = now_ms;
        if let Some(peer) = self.peers.get_mut(&id) {
            self.connected_at_ms.insert(id, now_ms);
            (peer.wire.last_received_ms, peer.wire.last_sent_ms) = (now_ms, now_ms);
        }
    }
    pub fn rates(&self, id: PeerConnectionId, now_ms: u64) -> (u64, u64) {
        self.peers.get(&id).map_or((0, 0), |p| {
            (p.rates.download.rate(now_ms), p.rates.upload.rate(now_ms))
        })
    }

    /// Applies a choke decision only when it changes state; choking rejects queued uploads.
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
            let dropped = if choke {
                peer.wire.local_choking = true;
                std::mem::take(&mut peer.uploads)
            } else {
                Default::default()
            };
            let _ = self.queue(
                control,
                id,
                if choke { BtMsg::Choke } else { BtMsg::Unchoke },
                options,
                now,
            );
            for req in dropped {
                let _ = self.reject(control, id, req, options, now);
            }
        }
    }

    pub fn reject_upload(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        req: BlockRequest,
        options: WireOptions,
        now: u64,
    ) {
        if let Some(peer) = self.peers.get_mut(&id) {
            peer.uploads.remove(&req);
        }
        let _ = self.reject(control, id, req, options, now);
    }

    /// Peers that are upload-only while our torrent is complete (redundant seed-to-seed links).
    pub fn seed_to_seed_peers(
        &self,
        is_local_done: impl Fn(TorrentId) -> bool,
    ) -> Vec<PeerConnectionId> {
        self.peers
            .iter()
            .filter(|(_, p)| is_local_done(p.connection.torrent) && p.inbound.is_upload_only())
            .map(|(&id, _)| id)
            .collect()
    }

    pub fn idle_scores(&mut self, now: u64) -> Vec<(PeerConnectionId, TorrentId, u64)> {
        self.last_now_ms = now;
        self.peers
            .iter()
            .map(|(&id, p)| {
                let ms = if p.wire.last_received_ms != 0 {
                    now.saturating_sub(p.wire.last_received_ms)
                } else {
                    0
                };
                (id, p.connection.torrent, ms)
            })
            .collect()
    }

    /// Expires stale requests, sends keepalives, and returns idle peers to drop.
    pub fn tick(
        &mut self,
        control: &mut PeerControl<'_>,
        options: WireOptions,
        now: u64,
    ) -> Vec<PeerConnectionId> {
        self.last_now_ms = now;
        let idle_ms = 4 * KEEPALIVE_INTERVAL.as_millis() as u64;
        let (mut idle, mut msgs, mut pending) = (Vec::new(), Vec::new(), Vec::new());
        let (mut timed_out, mut snubs) = (0u64, 0u64);
        for (&id, peer) in &mut self.peers {
            if peer.wire.last_received_ms == 0 {
                (peer.wire.last_received_ms, peer.wire.last_sent_ms) = (now, now);
            }
            if now.saturating_sub(peer.wire.last_received_ms) > idle_ms {
                idle.push(id);
                continue;
            }
            let expired = peer.pieces.expire(now);
            if !expired.is_empty() {
                timed_out = timed_out.saturating_add(expired.len() as u64);
                snubs = snubs.saturating_add(1);
                msgs.extend(expired.into_iter().map(|r| (id, cancel_msg(r))));
            }
            if peer.wire.keepalive_due(now) {
                msgs.push((id, BtMsg::KeepAlive));
            }
            if !peer.outbound.is_empty() {
                pending.push(id);
            }
        }
        if timed_out > 0 {
            control
                .manager
                .telemetry_mut()
                .note_request_timeouts(timed_out, snubs);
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

    /// Cancels requests for DND pieces and refreshes our interest.
    pub fn sync_dnd(
        &mut self,
        control: &mut PeerControl<'_>,
        torrent: TorrentId,
        (wanted, have): (&Bitfield, &Bitfield),
        options: WireOptions,
        now: u64,
    ) {
        let mut cancelled = 0u64;
        for id in self.by_torrent.get(&torrent).cloned().unwrap_or_default() {
            let Some(peer) = self.peers.get_mut(&id) else {
                continue;
            };
            let mut msgs = Vec::new();
            if wanted.count() < wanted.size() {
                let dropped = peer.pieces.cancel_unwanted(wanted);
                cancelled = cancelled.saturating_add(dropped.len() as u64);
                msgs.extend(dropped.into_iter().map(cancel_msg));
            }
            msgs.extend(interest_msg(peer, wanted, have));
            for msg in msgs {
                let _ = self.queue(control, id, msg, options, now);
            }
        }
        if cancelled > 0 {
            control
                .manager
                .telemetry_mut()
                .note_requests_cancelled(cancelled);
        }
    }

    pub fn sync_interest(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        (wanted, have): (&Bitfield, &Bitfield),
        options: WireOptions,
        now: u64,
    ) {
        if let Some(m) = self
            .peers
            .get(&id)
            .and_then(|p| interest_msg(p, wanted, have))
        {
            let _ = self.queue(control, id, m, options, now);
        }
    }

    pub fn swarm_stats(&self, manager: &PeerManager, id: TorrentId) -> SwarmStats {
        let Some(swarm) = manager.swarm(id) else {
            return SwarmStats::default();
        };
        let (mut peers_from, mut known_peers_from) = Default::default();
        swarm
            .connected
            .values()
            .for_each(|c| record_source(&mut peers_from, c.source));
        swarm
            .candidates
            .values()
            .for_each(|c| record_source(&mut known_peers_from, c.source));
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

fn interest_msg(
    peer: &super::ActivePeer,
    wanted: &Bitfield,
    have: &Bitfield,
) -> Option<BtMsg<'static>> {
    let avail = peer.inbound.availability();
    let want = !avail.has_none()
        && (0..wanted.size()).any(|p| wanted.test(p) && !have.test(p) && avail.test(p));
    let msg = if want {
        BtMsg::Interested
    } else {
        BtMsg::NotInterested
    };
    (want != peer.wire.local_interested).then_some(msg)
}

fn cancel_msg(r: BlockRequest) -> BtMsg<'static> {
    BtMsg::Cancel {
        index: r.piece,
        offset: r.offset,
        length: r.length,
    }
}

fn record_source(c: &mut PeerSourceCounts, source: PeerSource) {
    let slot = match source {
        PeerSource::Incoming => &mut c.incoming,
        PeerSource::Lpd => &mut c.lpd,
        PeerSource::Tracker => &mut c.tracker,
        PeerSource::Dht => &mut c.dht,
        PeerSource::Pex => &mut c.pex,
        PeerSource::Resume => &mut c.resume,
        PeerSource::Ltep => &mut c.ltep,
    };
    *slot = slot.saturating_add(1);
}

#[cfg(test)]
#[path = "on_peer_tick_tests.rs"]
mod tests;
