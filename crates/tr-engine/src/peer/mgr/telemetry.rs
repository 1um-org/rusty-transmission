//! Plain, single-threaded transport/swarm counters accumulated by `PeerManager`.

use std::fmt;

use crate::peer::wire::piece_io::PieceCounts;
use crate::peer::{PeerDirection, PeerSource, TransportKind};
use crate::stats::telemetry::{
    CorruptSource, DisconnectReason, PreAdmissionRejectReason, RedialReason, Telemetry,
};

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
    /// Retries after a redundant-seed hold: `[first, repeat]`.
    seed_retries: [u64; 2],
    by_source: [u64; 6],
    disconnects: [u64; 8],
    session_duration_buckets: [u64; 6],
    redials: [u64; 4],
    pre_admission_rejects: [u64; 5],
    peers_peak: u64,
    endgame_blocks: u64,
    dup_block_bytes: u64,
    dup_completed_block_bytes: u64,
    late_unrequested_block_bytes: u64,
    corrupt_bytes: u64,
    hash_ok: u64,
    hash_fail: u64,
    corrupt_by_source: [u64; 3],
    hash_fail_by_source: [u64; 3],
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

#[path = "telemetry_drain.rs"]
mod drain;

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
    pub fn note_retry_after_redundant_seed(&mut self, repeat: bool) {
        bump(&mut self.seed_retries, usize::from(repeat), 1);
    }
    pub(super) fn undo_retry_after_redundant_seed(&mut self, repeat: bool) {
        if let Some(n) = self.seed_retries.get_mut(usize::from(repeat)) {
            *n = n.saturating_sub(1);
        }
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

    pub fn record_session_duration(&mut self, duration_ms: u64) {
        bump(
            &mut self.session_duration_buckets,
            session_duration_bucket(duration_ms),
            1,
        );
    }

    pub fn record_redial(&mut self, reason: RedialReason) {
        bump(&mut self.redials, reason.index(), 1);
    }

    pub(super) fn undo_redial(&mut self, reason: RedialReason) {
        if let Some(n) = self.redials.get_mut(reason.index()) {
            *n = n.saturating_sub(1);
        }
    }

    pub fn record_pre_admission_reject(&mut self, reason: PreAdmissionRejectReason) {
        bump(&mut self.pre_admission_rejects, reason.index(), 1);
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

    /// Splits one `note_piece_hash(false, bytes)` by who supplied the piece.
    pub fn note_corrupt_source(&mut self, source: CorruptSource, bytes: u64) {
        bump(&mut self.hash_fail_by_source, source as usize, 1);
        bump(&mut self.corrupt_by_source, source as usize, bytes);
    }

    pub fn note_speed(&mut self, down_bps: u64, up_bps: u64) {
        self.down_peak = self.down_peak.max(down_bps);
        self.up_peak = self.up_peak.max(up_bps);
    }

    pub fn absorb_pieces(&mut self, c: PieceCounts) {
        let s = self;
        add(&mut s.dup_block_bytes, c.dup_block_bytes);
        add(
            &mut s.dup_completed_block_bytes,
            c.dup_completed_block_bytes,
        );
        let late = c.late_unrequested_block_bytes;
        add(&mut s.late_unrequested_block_bytes, late);
        add(&mut s.down_bytes, c.block_bytes);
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

fn session_duration_bucket(duration_ms: u64) -> usize {
    match duration_ms {
        0..=4_999 => 0,
        5_000..=29_999 => 1,
        30_000..=299_999 => 2,
        300_000..=1_799_999 => 3,
        1_800_000..=7_199_999 => 4,
        _ => 5,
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
