//! Fixed-size engine telemetry counters and versioned snapshot types.

use super::proc::ProcSample;

#[path = "telemetry_process.rs"]
mod process;
#[cfg(test)]
use process::HOUR_S;
pub use process::{MetaSnapshot, ProcessTelemetry, build_commit, sanitize_build_commit};

#[path = "telemetry_discovery.rs"]
mod discovery_counters;
pub use discovery_counters::{DiscoveryTelemetry, NetworkPrivacyTelemetry};

#[path = "telemetry_reasons.rs"]
mod reasons;
pub use reasons::{
    CorruptSource, DisconnectReason, HandshakeFailReason, PreAdmissionRejectReason, RedialReason,
    UtpRxDropReason,
};

pub const TELEMETRY_SCHEMA_VERSION: u32 = 2;

/// Saturating element-wise `dst += src`.
pub(crate) fn add_all(dst: &mut [u64], src: &[u64]) {
    for (slot, n) in dst.iter_mut().zip(src) {
        *slot = slot.saturating_add(*n);
    }
}

/// What the reactor was running; the discriminant is the `slow_handlers_by_kind` index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum HandlerKind {
    Timer = 0,
    Command = 1,
    Completion = 2,
    DiskWait = 3,
    Peer = 4,
    Udp = 5,
    UtpCommand = 6,
    Handshake = 7,
    Tcp = 8,
    Dht = 9,
}

#[derive(Default)]
pub struct ReactorDiskTelemetry {
    pub tick_lag_max_ms: u64,
    pub reactor_busy_ms: u64,
    pub reactor_wakeups: u64,
    pub reactor_empty_wakeups: u64,
    pub disk_queue_depth_now: u64,
    pub disk_queue_depth_peak: u64,
    pub disk_pool_full_rejects: u64,
    pub disk_pool_throttled_trips: u64,
    pub disk_pool_throttled_ms: u64,
    pub disk_pool_throttled_us: u64,
    pub disk_dropped_skips: u64,
    /// Blocking disk tasks that panicked or were cancelled before returning.
    pub disk_worker_failures: u64,
    pub block_cache_bytes_now: u64,
    pub block_cache_bytes_peak: u64,
    /// `BlockCache` is a write-staging buffer drained by `take_torrent_blocks`/`take_evictable`
    /// before `checked_pieces` becomes true; upload lookups only inspect it for checked pieces,
    /// so `block_cache_hits == 0` under normal operation while `block_cache_misses` counts
    /// upload reads for checked pieces on torrents that still have other unchecked blocks cached.
    pub block_cache_hits: u64,
    pub block_cache_misses: u64,
    pub block_cache_evictions: u64,
    pub block_pool_spare_bytes: u64,
    /// Bytes re-read from disk during completed-piece SHA-1 checks (for blocks evicted earlier
    /// from the write-staging cache or missing from the partial hash prefix cache); also folded
    /// into `process.logical_disk_read_bytes`.
    pub piece_hash_read_bytes: u64,
    pub verify_enqueued: u64,
    pub verify_completed: u64,
    /// The share of `verify_completed` that found no data, so hashed nothing.
    pub verify_completed_no_data: u64,
    pub verify_cancelled: u64,
    pub verify_superseded: u64,
    pub verify_bytes_hashed: u64,
    pub tamper_detected: u64,
    pub persist_save_failures: u64,
    pub sync_failures_total: u64,
    pub preserve_resume_enters: u64,
    pub preserve_resume_clears: u64,
    pub preserve_resume_skips: u64,
    pub hook_runs: u64,
    pub hook_timeouts: u64,
    pub hook_nonzero: u64,
    pub upload_read_jobs: u64,
    pub upload_read_bytes: u64,
    /// Cumulative time of peer batches by step, and batches cut short by their time budget.
    pub peer_wire_us: u64,
    pub peer_refill_us: u64,
    pub peer_flush_us: u64,
    pub peer_batch_budget_hits: u64,
    /// Engine commands (RPC): mailbox wait and reactor time.
    pub commands: u64,
    pub command_queue_us: u64,
    pub command_queue_max_us: u64,
    pub command_exec_us: u64,
    pub command_exec_max_us: u64,
    pub tick_lag_ms_buckets: [u64; 6],
    /// 0=other read, 1=verify, 2=durable write (writes and fsync), 3=io, 4=upload read,
    /// 5=metadata read, 6=layout, 7=sample.
    pub disk_jobs_by_kind: [u64; 8],
    /// Latency buckets for each of those kinds, emitted as one flat kind-major array.
    pub disk_wait_ms_by_kind: [[u64; 6]; 8],
    pub disk_run_ms_by_kind: [[u64; 6]; 8],
    pub disk_wait_ms_buckets: [u64; 6],
    pub disk_run_ms_buckets: [u64; 6],
    pub io_faults_by_kind: [u64; 4],
    /// Longest wall time of one reactor handler, including time suspended in an await.
    pub handler_wall_max_ms: u64,
    /// Handlers over 100 ms of wall time, indexed by `HandlerKind`. Tick lag without a slow
    /// handler points at another task or the host, not at the reactor.
    pub slow_handlers_by_kind: [u64; 10],
}

impl ReactorDiskTelemetry {
    pub fn note_handler(&mut self, kind: HandlerKind, wall_ms: u64) {
        self.handler_wall_max_ms = self.handler_wall_max_ms.max(wall_ms);
        if wall_ms > 100
            && let Some(slot) = self.slow_handlers_by_kind.get_mut(kind as usize)
        {
            *slot = slot.saturating_add(1);
        }
    }
}

#[derive(Default)]
pub struct TransportTelemetry {
    pub peers_now: u64,
    pub peers_peak: u64,
    pub peers_tcp_now: u64,
    pub peers_utp_now: u64,
    pub accepts_tcp: u64,
    pub accepts_utp: u64,
    pub accepts_inbound: u64,
    pub accepts_outbound: u64,
    pub dials_tcp_ok: u64,
    pub dials_tcp_err: u64,
    pub dials_tcp_timeout: u64,
    pub dials_utp_ok: u64,
    pub dials_utp_err: u64,
    pub dials_utp_timeout: u64,
    pub utp_to_tcp_fallbacks: u64,
    pub mse_to_plain_fallbacks: u64,
    pub mse_plain: u64,
    pub mse_rc4: u64,
    pub mse_failed: u64,
    /// Packets resent because their RTO expired; one expiry can resend many.
    pub utp_rto: u64,
    /// Expiries that reset a congestion window.
    pub utp_rto_events: u64,
    pub utp_fast_resend: u64,
    pub utp_mtu_probes: u64,
    pub utp_mtu_probe_failures: u64,
    pub utp_sack: u64,
    pub utp_burst_cap_hits: u64,
    pub utp_rx_drops: u64,
    pub utp_malformed_closes: u64,
    /// Bytes buffered in all uTP receive and send queues, not only unacknowledged ones.
    pub utp_buffered_bytes_now: u64,
    pub utp_buffered_bytes_peak: u64,
    pub disconnects_redundant_seed: u64,
    pub disconnects_limit_refusal: u64,
    pub disconnects_eviction: u64,
    pub disconnects_metadata_reset: u64,
    /// Dials picked for a candidate whose redundant-seed cooldown had run out.
    pub retries_after_redundant_seed: u64,
    /// The subset that followed an earlier retry with no new redundant drop in between.
    pub repeat_retries_after_redundant_seed: u64,
    pub peers_by_source: [u64; 6],
    /// 0=idle_timeout, 1=remote_eof, 2=io_error, 3=protocol_error,
    /// 4=choke_or_limit, 5=banned, 6=duplicate, 7=stop_or_shutdown.
    pub peer_disconnects_by_reason: [u64; 8],
    pub plain_failed: u64,
    /// 0=eof, 1=timeout, 2=protocol, 3=io_other.
    pub mse_failed_by_reason: [u64; 4],
    /// 0=eof, 1=timeout, 2=protocol, 3=io_other.
    pub plain_failed_by_reason: [u64; 4],
    /// 0=window, 1=reorder, 2=space.
    pub utp_rx_drops_by_reason: [u64; 3],
    /// 0=<5s, 1=5s..30s, 2=30s..5m, 3=5m..30m, 4=30m..2h, 5=>=2h.
    pub peer_session_duration_ms_buckets: [u64; 6],
    /// 0=fresh, 1=short_session_backoff, 2=dial_retry, 3=redundant_seed_retry.
    pub peer_redials_by_reason: [u64; 4],
    /// 0=duplicate_ip, 1=pending_dial_race, 2=limit_refusal, 3=banned_or_blocked, 4=unavailable_torrent.
    pub pre_admission_rejects_by_reason: [u64; 5],
}

#[derive(Default)]
pub struct SwarmTelemetry {
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
    pub corrupt_bytes: u64,
    pub dup_block_bytes: u64,
    pub dup_completed_block_bytes: u64,
    pub late_unrequested_block_bytes: u64,
    pub endgame_blocks: u64,
    pub piece_hash_ok: u64,
    pub piece_hash_fail: u64,
    pub strikes_issued: u64,
    /// `ut_metadata` pieces sent, their payload bytes, and requests refused.
    pub metadata_serves: u64,
    pub metadata_serve_bytes: u64,
    pub metadata_rejects: u64,
    pub strikes_map_full_drops: u64,
    pub peers_banned: u64,
    pub speed_down_peak_bps: u64,
    pub speed_up_peak_bps: u64,
    pub upload_queue_depth_now: u64,
    pub upload_queue_depth_peak: u64,
    pub upload_credit_capped: u64,
    pub upload_blocks_served: u64,
    pub unchoked_peers_now: u64,
    pub block_requests_sent: u64,
    pub block_requests_cancelled: u64,
    pub block_requests_timed_out: u64,
    pub peer_snubs: u64,
    /// 0=wire, 1=metadata, 2=piece_hash.
    pub strikes_by_reason: [u64; 3],
    /// Split of `corrupt_bytes`, indexed by `CorruptSource`.
    pub corrupt_bytes_by_source: [u64; 3],
    /// Split of `piece_hash_fail`, indexed by `CorruptSource`.
    pub piece_hash_fail_by_source: [u64; 3],
}

#[derive(Default)]
pub struct Telemetry {
    pub process: ProcessTelemetry,
    pub reactor_disk: ReactorDiskTelemetry,
    pub transport: TransportTelemetry,
    pub swarm: SwarmTelemetry,
    pub discovery: DiscoveryTelemetry,
    pub network_privacy: NetworkPrivacyTelemetry,
}

#[derive(Clone, Copy, Default)]
pub struct RpcTelemetrySnapshot {
    pub requests_total: u64,
    pub batches_total: u64,
    pub by_method: [u64; 24],
    pub http_status: [u64; 10],
    pub latency_ms_buckets: [u64; 6],
    pub abf_blocks: u64,
    pub watchdir_added: u64,
    pub watchdir_errors: u64,
    pub rpc_healthcheck_probes: u64,
}

/// Maps a latency in milliseconds to one of six buckets (<=1, <=5, <=25, <=100, <=500, >500).
pub const fn bucket_ms(ms: u64) -> usize {
    match ms {
        0..=1 => 0,
        2..=5 => 1,
        6..=25 => 2,
        26..=100 => 3,
        101..=500 => 4,
        _ => 5,
    }
}

pub fn bump_bucket(buckets: &mut [u64; 6], ms: u64) {
    if let Some(slot) = buckets.get_mut(bucket_ms(ms)) {
        *slot = slot.saturating_add(1);
    }
}

impl Telemetry {
    pub fn record_proc_sample(&mut self, sample: ProcSample, now_unix_s: u64) {
        self.process.record_sample(sample, now_unix_s);
    }
}

#[cfg(test)]
#[path = "telemetry_tests.rs"]
mod tests;
