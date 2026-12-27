//! Fixed-size engine telemetry counters and schema v1 snapshot types.

use super::proc::ProcSample;

#[path = "telemetry_process.rs"]
mod process;
#[cfg(test)]
use process::HOUR_S;
pub use process::{MetaSnapshot, ProcessTelemetry, build_commit, sanitize_build_commit};

pub const TELEMETRY_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum DisconnectReason {
    IdleTimeout = 0,
    RemoteEof = 1,
    IoError = 2,
    ProtocolError = 3,
    ChokeOrLimit = 4,
    Banned = 5,
    Duplicate = 6,
    StopOrShutdown = 7,
}

impl DisconnectReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum HandshakeFailReason {
    Eof = 0,
    Timeout = 1,
    Protocol = 2,
    IoOther = 3,
}

impl HandshakeFailReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum UtpRxDropReason {
    Window = 0,
    Reorder = 1,
    Space = 2,
}

impl UtpRxDropReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum RedialReason {
    Fresh = 0,
    ShortSessionBackoff = 1,
    DialRetry = 2,
    RedundantSeedRetry = 3,
}

impl RedialReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum PreAdmissionRejectReason {
    DuplicateIp = 0,
    PendingDialRace = 1,
    LimitRefusal = 2,
    BannedOrBlocked = 3,
    UnavailableTorrent = 4,
}

impl PreAdmissionRejectReason {
    pub const fn index(self) -> usize {
        self as usize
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
    pub disk_queue_depth_now: u64,
    pub disk_queue_depth_peak: u64,
    pub disk_pool_full_rejects: u64,
    pub disk_pool_throttled_trips: u64,
    pub disk_pool_throttled_ms: u64,
    pub disk_dropped_skips: u64,
    /// Blocking disk tasks that panicked or were cancelled before returning.
    pub disk_worker_failures: u64,
    pub block_cache_bytes_now: u64,
    pub block_cache_bytes_peak: u64,
    pub block_cache_hits: u64,
    pub block_cache_misses: u64,
    pub block_cache_evictions: u64,
    pub block_pool_spare_bytes: u64,
    pub verify_enqueued: u64,
    pub verify_completed: u64,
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
    pub tick_lag_ms_buckets: [u64; 6],
    pub disk_jobs_by_kind: [u64; 6],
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
    pub utp_inflight_bytes_now: u64,
    pub utp_inflight_bytes_peak: u64,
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
}

#[derive(Default)]
pub struct DiscoveryTelemetry {
    pub tracker_http_ok: u64,
    pub tracker_http_err: u64,
    pub tracker_udp_ok: u64,
    pub tracker_udp_err: u64,
    pub dht_effective_running: bool,
    pub dht_nodes_now: u64,
    pub dht_stored_peers: u64,
    pub dht_queries_sent: u64,
    pub dht_queries_ok: u64,
    pub dht_queries_timeout: u64,
    pub dht_krpc_errors: u64,
    pub dht_send_drops: u64,
    pub dht_rate_limit_drops: u64,
    pub dht_peers_found: u64,
    pub pex_peers: u64,
    pub lpd_peers: u64,
    pub webseed_ok: u64,
    pub webseed_err: u64,
    pub webseed_backoffs: u64,
    pub webseed_bytes: u64,
    pub portmap_upnp_ok: u64,
    pub portmap_upnp_err: u64,
    pub portmap_natpmp_ok: u64,
    pub portmap_natpmp_err: u64,
    pub blocklist_rules: u64,
    pub blocklist_hits: u64,
    pub blocklist_reload_ok: u64,
    pub blocklist_reload_err: u64,
    /// 0=bootstrap, 1=maint, 2=lookup, 3=announce.
    pub dht_queries_by_kind: [u64; 4],
    pub tracker_latency_ms_buckets: [u64; 6],
    /// 0=ok, 1=dns, 2=tcp, 3=tls, 4=timeout, 5=http_4xx, 6=http_5xx, 7=reject, 8=malformed,
    /// 9=privacy, 10=local (bad URL, full queue) or unclassified, 11=udp_send.
    pub tracker_outcomes_by_reason: [u64; 12],
    /// The UDP share of `tracker_outcomes_by_reason`; the rest is HTTP.
    pub tracker_udp_outcomes_by_reason: [u64; 12],
    /// 0=connect, 1=announce, 2=scrape; every expiry, also when another address is tried next.
    pub tracker_udp_timeouts_by_phase: [u64; 3],
    /// 0=500ms_1s, 1=1_3s, 2=3_10s, 3=gt10s.
    pub tracker_latency_gt500_buckets: [u64; 4],
}

#[derive(Default)]
pub struct NetworkPrivacyTelemetry {
    pub dns_hits: u64,
    pub dns_misses: u64,
    pub dns_err: u64,
    pub http_pool_hits: u64,
    pub http_pool_misses: u64,
    pub http_pool_stale: u64,
    pub proxy_connect_ok: u64,
    pub proxy_connect_err: u64,
    pub vpn_strict_rebind_rollbacks: u64,
    pub vpn_strict_setting_locks: u64,
    pub ssrf_blocks_by_reason: [u64; 8],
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
