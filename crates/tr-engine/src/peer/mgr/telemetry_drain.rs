//! Folds a `PeerTelemetryDelta` into the cumulative snapshot.

use super::{PeerTelemetryDelta, add};
use crate::stats::telemetry::Telemetry;

impl PeerTelemetryDelta {
    pub fn drain_into(&mut self, out: &mut Telemetry, tcp_now: usize, utp_now: usize) {
        let peers_now = tcp_now.saturating_add(utp_now);
        let (t, s) = (&mut out.transport, &mut out.swarm);
        t.peers_now = peers_now as u64;
        t.peers_tcp_now = tcp_now as u64;
        t.peers_utp_now = utp_now as u64;
        t.peers_peak = t.peers_peak.max(self.peers_peak.max(t.peers_now));
        macro_rules! d {
            ($dst:expr, $src:ident) => {
                add(&mut $dst, self.$src);
            };
        }
        d!(t.accepts_tcp, accepts_tcp);
        d!(t.accepts_utp, accepts_utp);
        d!(t.accepts_inbound, accepts_inbound);
        d!(t.accepts_outbound, accepts_outbound);
        d!(t.dials_tcp_ok, dials_tcp_ok);
        d!(t.dials_tcp_err, dials_tcp_err);
        d!(t.dials_tcp_timeout, dials_tcp_timeout);
        d!(t.dials_utp_ok, dials_utp_ok);
        d!(t.dials_utp_err, dials_utp_err);
        d!(t.dials_utp_timeout, dials_utp_timeout);
        d!(t.disconnects_redundant_seed, disconnects_redundant_seed);
        d!(t.disconnects_limit_refusal, disconnects_limit_refusal);
        d!(t.disconnects_eviction, disconnects_eviction);
        d!(t.disconnects_metadata_reset, disconnects_metadata_reset);
        let [first, repeat] = self.seed_retries;
        let all = first.saturating_add(repeat);
        add(&mut t.retries_after_redundant_seed, all);
        add(&mut t.repeat_retries_after_redundant_seed, repeat);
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
        d!(s.endgame_blocks, endgame_blocks);
        d!(s.dup_block_bytes, dup_block_bytes);
        d!(s.dup_completed_block_bytes, dup_completed_block_bytes);
        d!(s.late_unrequested_block_bytes, late_unrequested_block_bytes);
        d!(s.corrupt_bytes, corrupt_bytes);
        d!(s.piece_hash_ok, hash_ok);
        d!(s.piece_hash_fail, hash_fail);
        for (dst, n) in s
            .corrupt_bytes_by_source
            .iter_mut()
            .zip(self.corrupt_by_source)
        {
            add(dst, n);
        }
        for (dst, n) in s
            .piece_hash_fail_by_source
            .iter_mut()
            .zip(self.hash_fail_by_source)
        {
            add(dst, n);
        }
        d!(s.downloaded_bytes, down_bytes);
        d!(s.uploaded_bytes, up_bytes);
        d!(s.upload_credit_capped, upload_credit_capped);
        d!(s.upload_blocks_served, upload_blocks_served);
        d!(s.block_requests_sent, block_requests_sent);
        d!(s.block_requests_cancelled, block_requests_cancelled);
        d!(s.block_requests_timed_out, block_requests_timed_out);
        d!(s.peer_snubs, peer_snubs);
        d!(out.discovery.blocklist_hits, blocklist_hits);
        s.speed_down_peak_bps = s.speed_down_peak_bps.max(self.down_peak);
        s.speed_up_peak_bps = s.speed_up_peak_bps.max(self.up_peak);
        let peak = self.peers_peak;
        *self = Self::default();
        self.peers_peak = peak.min(peers_now as u64);
    }
}
