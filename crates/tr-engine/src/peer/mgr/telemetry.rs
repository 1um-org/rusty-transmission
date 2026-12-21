//! Plain, single-threaded transport/swarm counters accumulated by `PeerManager`.

use std::fmt;

use crate::peer::wire::piece_io::PieceCounts;
use crate::peer::{PeerDirection, PeerSource, TransportKind};
use crate::stats::telemetry::{DisconnectReason, Telemetry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialOutcome {
    Ok,
    Err,
    Timeout,
}

#[derive(Default)]
pub struct PeerTelemetryDelta {
    accepts_tcp: u64,
    accepts_utp: u64,
    accepts_inbound: u64,
    accepts_outbound: u64,
    dials_tcp_ok: u64,
    dials_tcp_err: u64,
    dials_tcp_timeout: u64,
    dials_utp_ok: u64,
    dials_utp_err: u64,
    dials_utp_timeout: u64,
    disconnects_redundant_seed: u64,
    disconnects_limit_refusal: u64,
    disconnects_eviction: u64,
    disconnects_metadata_reset: u64,
    retries_after_redundant_seed: u64,
    by_source: [u64; 6],
    disconnects: [u64; 8],
    peers_peak: u64,
    endgame_blocks: u64,
    dup_block_bytes: u64,
    dup_completed_block_bytes: u64,
    late_unrequested_block_bytes: u64,
    corrupt_bytes: u64,
    hash_ok: u64,
    hash_fail: u64,
    down_bytes: u64,
    up_bytes: u64,
    down_peak: u64,
    up_peak: u64,
    upload_credit_capped: u64,
    upload_blocks_served: u64,
    block_requests_sent: u64,
    block_requests_cancelled: u64,
    block_requests_timed_out: u64,
    peer_snubs: u64,
    blocklist_hits: u64,
}

impl fmt::Debug for PeerTelemetryDelta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeerTelemetryDelta")
    }
}

fn add(slot: &mut u64, n: u64) {
    *slot = slot.saturating_add(n);
}

fn bump(slots: &mut [u64], idx: usize, n: u64) {
    if let Some(slot) = slots.get_mut(idx) {
        add(slot, n);
    }
}

impl PeerTelemetryDelta {
    pub fn record_accept(
        &mut self,
        transport: TransportKind,
        direction: PeerDirection,
        src: PeerSource,
        connected: usize,
    ) {
        match transport {
            TransportKind::Tcp => add(&mut self.accepts_tcp, 1),
            TransportKind::Utp => add(&mut self.accepts_utp, 1),
        }
        match direction {
            PeerDirection::Inbound => add(&mut self.accepts_inbound, 1),
            PeerDirection::Outbound => add(&mut self.accepts_outbound, 1),
        }
        bump(&mut self.by_source, source_index(src), 1);
        self.peers_peak = self.peers_peak.max(connected as u64);
    }

    pub fn note_redundant_seed_disconnect(&mut self) {
        add(&mut self.disconnects_redundant_seed, 1);
    }
    pub fn note_limit_refusal(&mut self) {
        add(&mut self.disconnects_limit_refusal, 1);
    }
    pub fn note_eviction(&mut self) {
        add(&mut self.disconnects_eviction, 1);
    }
    pub fn note_metadata_reset(&mut self) {
        add(&mut self.disconnects_metadata_reset, 1);
    }
    pub fn note_retry_after_redundant_seed(&mut self) {
        add(&mut self.retries_after_redundant_seed, 1);
    }
    pub(super) fn undo_retry_after_redundant_seed(&mut self) {
        self.retries_after_redundant_seed = self.retries_after_redundant_seed.saturating_sub(1);
    }

    pub fn record_dial(&mut self, transport: TransportKind, outcome: DialOutcome) {
        let slot = match (transport, outcome) {
            (TransportKind::Tcp, DialOutcome::Ok) => &mut self.dials_tcp_ok,
            (TransportKind::Tcp, DialOutcome::Err) => &mut self.dials_tcp_err,
            (TransportKind::Tcp, DialOutcome::Timeout) => &mut self.dials_tcp_timeout,
            (TransportKind::Utp, DialOutcome::Ok) => &mut self.dials_utp_ok,
            (TransportKind::Utp, DialOutcome::Err) => &mut self.dials_utp_err,
            (TransportKind::Utp, DialOutcome::Timeout) => &mut self.dials_utp_timeout,
        };
        add(slot, 1);
    }

    pub fn record_disconnect(&mut self, reason: DisconnectReason) {
        bump(&mut self.disconnects, reason.index(), 1);
    }

    /// Counts a received block; `endgame` marks blocks requested while in endgame mode.
    pub fn note_block(&mut self, bytes: u64, endgame: bool) {
        add(&mut self.down_bytes, bytes);
        add(&mut self.endgame_blocks, u64::from(endgame));
    }

    /// Counts accepted payload bytes that did not arrive through a peer block (webseeds).
    pub fn note_downloaded(&mut self, bytes: u64) {
        add(&mut self.down_bytes, bytes);
    }

    pub fn note_uploaded(&mut self, bytes: u64) {
        add(&mut self.up_bytes, bytes);
    }

    pub fn note_upload_credit_capped(&mut self) {
        add(&mut self.upload_credit_capped, 1);
    }

    pub fn note_upload_block_served(&mut self) {
        add(&mut self.upload_blocks_served, 1);
    }

    pub fn note_requests_sent(&mut self, n: u64) {
        add(&mut self.block_requests_sent, n);
    }

    pub fn note_requests_cancelled(&mut self, n: u64) {
        add(&mut self.block_requests_cancelled, n);
    }

    pub fn note_request_timeouts(&mut self, timed_out: u64, snubs: u64) {
        add(&mut self.block_requests_timed_out, timed_out);
        add(&mut self.peer_snubs, snubs);
    }

    /// One peer address refused because the blocklist matched it.
    pub fn note_blocklist_hit(&mut self) {
        self.note_blocklist_hits(1);
    }

    pub fn note_blocklist_hits(&mut self, n: u64) {
        add(&mut self.blocklist_hits, n);
    }

    pub fn note_piece_hash(&mut self, ok: bool, bytes: u64) {
        add(
            if ok {
                &mut self.hash_ok
            } else {
                &mut self.hash_fail
            },
            1,
        );
        if !ok {
            add(&mut self.corrupt_bytes, bytes);
        }
    }

    pub fn note_speed(&mut self, down_bps: u64, up_bps: u64) {
        self.down_peak = self.down_peak.max(down_bps);
        self.up_peak = self.up_peak.max(up_bps);
    }

    pub fn absorb_pieces(&mut self, c: PieceCounts) {
        add(&mut self.dup_block_bytes, c.dup_block_bytes);
        add(&mut self.dup_completed_block_bytes, c.dup_completed_block_bytes);
        add(&mut self.late_unrequested_block_bytes, c.late_unrequested_block_bytes);
        add(&mut self.down_bytes, c.block_bytes);
    }

    pub fn drain_into(&mut self, out: &mut Telemetry, tcp_now: usize, utp_now: usize) {
        let peers_now = tcp_now.saturating_add(utp_now);
        let (t, s) = (&mut out.transport, &mut out.swarm);
        t.peers_now = peers_now as u64;
        t.peers_tcp_now = tcp_now as u64;
        t.peers_utp_now = utp_now as u64;
        t.peers_peak = t.peers_peak.max(self.peers_peak.max(t.peers_now));
        add(&mut t.accepts_tcp, self.accepts_tcp);
        add(&mut t.accepts_utp, self.accepts_utp);
        add(&mut t.accepts_inbound, self.accepts_inbound);
        add(&mut t.accepts_outbound, self.accepts_outbound);
        add(&mut t.dials_tcp_ok, self.dials_tcp_ok);
        add(&mut t.dials_tcp_err, self.dials_tcp_err);
        add(&mut t.dials_tcp_timeout, self.dials_tcp_timeout);
        add(&mut t.dials_utp_ok, self.dials_utp_ok);
        add(&mut t.dials_utp_err, self.dials_utp_err);
        add(&mut t.dials_utp_timeout, self.dials_utp_timeout);
        add(
            &mut t.disconnects_redundant_seed,
            self.disconnects_redundant_seed,
        );
        add(
            &mut t.disconnects_limit_refusal,
            self.disconnects_limit_refusal,
        );
        add(&mut t.disconnects_eviction, self.disconnects_eviction);
        add(
            &mut t.disconnects_metadata_reset,
            self.disconnects_metadata_reset,
        );
        add(
            &mut t.retries_after_redundant_seed,
            self.retries_after_redundant_seed,
        );
        for (dst, n) in t.peers_by_source.iter_mut().zip(self.by_source) {
            add(dst, n);
        }
        for (dst, n) in t
            .peer_disconnects_by_reason
            .iter_mut()
            .zip(self.disconnects)
        {
            add(dst, n);
        }
        add(&mut s.endgame_blocks, self.endgame_blocks);
        add(&mut s.dup_block_bytes, self.dup_block_bytes);
        add(&mut s.dup_completed_block_bytes, self.dup_completed_block_bytes);
        add(&mut s.late_unrequested_block_bytes, self.late_unrequested_block_bytes);
        add(&mut s.corrupt_bytes, self.corrupt_bytes);
        add(&mut s.piece_hash_ok, self.hash_ok);
        add(&mut s.piece_hash_fail, self.hash_fail);
        add(&mut s.downloaded_bytes, self.down_bytes);
        add(&mut s.uploaded_bytes, self.up_bytes);
        s.speed_down_peak_bps = s.speed_down_peak_bps.max(self.down_peak);
        s.speed_up_peak_bps = s.speed_up_peak_bps.max(self.up_peak);
        add(&mut s.upload_credit_capped, self.upload_credit_capped);
        add(&mut s.upload_blocks_served, self.upload_blocks_served);
        add(&mut s.block_requests_sent, self.block_requests_sent);
        add(
            &mut s.block_requests_cancelled,
            self.block_requests_cancelled,
        );
        add(
            &mut s.block_requests_timed_out,
            self.block_requests_timed_out,
        );
        add(&mut s.peer_snubs, self.peer_snubs);
        add(&mut out.discovery.blocklist_hits, self.blocklist_hits);
        let peak = self.peers_peak;
        *self = Self::default();
        self.peers_peak = peak.min(peers_now as u64);
    }
}

impl super::PeerManager {
    pub fn drain_telemetry(&mut self, out: &mut Telemetry) {
        let (mut tcp, mut utp) = (0usize, 0usize);
        for (id, tor) in &self.by_conn {
            if let Some(conn) = self.swarms.get(tor).and_then(|s| s.connected.get(id)) {
                match conn.transport {
                    TransportKind::Tcp => tcp += 1,
                    TransportKind::Utp => utp += 1,
                }
            }
        }
        self.tele.drain_into(out, tcp, utp);
    }
}

fn source_index(src: PeerSource) -> usize {
    match src {
        PeerSource::Incoming => 0,
        PeerSource::Lpd => 1,
        PeerSource::Tracker => 2,
        PeerSource::Dht => 3,
        PeerSource::Pex | PeerSource::Ltep => 4,
        PeerSource::Resume => 5,
    }
}

#[cfg(test)]
#[path = "telemetry_tests.rs"]
mod tests;
