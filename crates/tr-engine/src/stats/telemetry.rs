use super::proc::ProcSample;
use crate::seams::PrivacyProfile;

pub const TELEMETRY_SCHEMA_VERSION: u32 = 1;
const HOUR_S: u64 = 3600;

#[derive(Default)]
pub struct ProcessTelemetry {
    pub rss_hour: u64,
    pub rss_kib_start: u64,
    pub rss_kib_now: u64,
    pub rss_kib_peak: u64,
    pub fds_now: u64,
    pub fds_peak: u64,
    pub fds_limit_soft: u64,
    pub threads_now: u64,
    pub threads_peak: u64,
    pub cpu_user_ticks: u64,
    pub cpu_sys_ticks: u64,
    pub open_files_now: u64,
    pub open_files_peak: u64,
    pub open_files_hits: u64,
    pub open_files_misses: u64,
    pub open_files_evict_idle: u64,
    pub open_files_evict_cap: u64,
    pub rss_kib_24h: [u64; 24],
}

#[derive(Default)]
pub struct ReactorDiskTelemetry {
    pub tick_lag_max_ms: u64,
    pub disk_queue_depth_now: u64,
    pub disk_queue_depth_peak: u64,
    pub disk_pool_full_rejects: u64,
    pub disk_pool_throttled_trips: u64,
    pub disk_pool_throttled_ms: u64,
    pub disk_dropped_skips: u64,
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
    pub tick_lag_ms_buckets: [u64; 6],
    pub disk_jobs_by_kind: [u64; 6],
    pub disk_wait_ms_buckets: [u64; 6],
    pub disk_run_ms_buckets: [u64; 6],
    pub io_faults_by_kind: [u64; 4],
}

#[derive(Default)]
pub struct TransportTelemetry {
    pub peers_now: u64,
    pub peers_peak: u64,
    pub accepts_tcp: u64,
    pub accepts_utp: u64,
    pub utp_to_tcp_fallbacks: u64,
    pub mse_to_plain_fallbacks: u64,
    pub mse_plain: u64,
    pub mse_rc4: u64,
    pub mse_failed: u64,
    pub utp_rto: u64,
    pub utp_fast_resend: u64,
    pub utp_mtu_probes: u64,
    pub utp_sack: u64,
    pub utp_burst_cap_hits: u64,
    pub utp_rx_drops: u64,
    pub utp_malformed_closes: u64,
    pub peers_by_source: [u64; 6],
}

#[derive(Default)]
pub struct SwarmTelemetry {
    pub downloaded_bytes: u64,
    pub uploaded_bytes: u64,
    pub corrupt_bytes: u64,
    pub dup_block_bytes: u64,
    pub endgame_blocks: u64,
    pub piece_hash_ok: u64,
    pub piece_hash_fail: u64,
    pub strikes_issued: u64,
    pub strikes_map_full_drops: u64,
    pub peers_banned: u64,
    pub speed_down_peak_bps: u64,
    pub speed_up_peak_bps: u64,
}

#[derive(Default)]
pub struct DiscoveryTelemetry {
    pub tracker_http_ok: u64,
    pub tracker_http_err: u64,
    pub tracker_udp_ok: u64,
    pub tracker_udp_err: u64,
    pub dht_nodes_now: u64,
    pub dht_queries_sent: u64,
    pub dht_queries_ok: u64,
    pub dht_queries_timeout: u64,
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
    pub tracker_latency_ms_buckets: [u64; 6],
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
pub struct MetaSnapshot {
    pub privacy_profile: PrivacyProfile,
    pub uptime_s: u64,
    pub captured_unix_s: u64,
    pub torrents_active: u64,
    pub torrents_paused: u64,
    pub torrents_seeding: u64,
    pub torrents_downloading: u64,
    pub torrents_errored: u64,
    pub torrents_total: u64,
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
        let p = &mut self.process;
        if p.rss_kib_start == 0 {
            p.rss_kib_start = sample.rss_kib;
        }
        p.rss_kib_now = sample.rss_kib;
        p.rss_kib_peak = p.rss_kib_peak.max(sample.rss_kib);
        let hour = now_unix_s / HOUR_S;
        if hour > p.rss_hour {
            // Every slot from the previous sample's hour (exclusive) up to now is stale.
            let gap = (hour - p.rss_hour).min(24);
            for step in 0..gap {
                let idx = usize::try_from(hour.saturating_sub(step) % 24).unwrap_or(0);
                if let Some(cell) = p.rss_kib_24h.get_mut(idx) {
                    *cell = 0;
                }
            }
            p.rss_hour = hour;
        }
        if hour >= p.rss_hour {
            let slot = usize::try_from(hour % 24).unwrap_or(0);
            if let Some(cell) = p.rss_kib_24h.get_mut(slot) {
                *cell = (*cell).max(sample.rss_kib);
            }
        }
        p.fds_now = sample.fds_now;
        p.fds_peak = p.fds_peak.max(sample.fds_now);
        p.fds_limit_soft = sample.fds_limit_soft;
        p.threads_now = sample.threads_now;
        p.threads_peak = p.threads_peak.max(sample.threads_now);
        p.cpu_user_ticks = sample.cpu_user_ticks;
        p.cpu_sys_ticks = sample.cpu_sys_ticks;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rss(kib: u64) -> ProcSample {
        ProcSample {
            rss_kib: kib,
            ..ProcSample::default()
        }
    }

    #[test]
    fn buckets_cover_edges() {
        let edges = [(0, 0), (1, 0), (2, 1), (5, 1), (6, 2), (25, 2), (26, 3)];
        for (ms, want) in edges {
            assert_eq!(bucket_ms(ms), want, "ms={ms}");
        }
        assert_eq!(bucket_ms(100), 3);
        assert_eq!(bucket_ms(101), 4);
        assert_eq!(bucket_ms(500), 4);
        assert_eq!(bucket_ms(501), 5);
        assert_eq!(bucket_ms(u64::MAX), 5);
        let mut b = [0u64; 6];
        bump_bucket(&mut b, 3);
        bump_bucket(&mut b, 9_999);
        assert_eq!(b, [0, 1, 0, 0, 0, 1]);
    }

    #[test]
    fn ring_keeps_same_hour_max_and_wraps() {
        let mut t = Telemetry::default();
        let base = 100 * HOUR_S;
        t.record_proc_sample(rss(10), base);
        t.record_proc_sample(rss(30), base + 5);
        t.record_proc_sample(rss(20), base + 10);
        assert_eq!(t.process.rss_kib_start, 10);
        assert_eq!(t.process.rss_kib_peak, 30);
        assert_eq!(t.process.rss_kib_now, 20);
        let idx = usize::try_from(100 % 24).unwrap_or(0);
        assert_eq!(t.process.rss_kib_24h.get(idx), Some(&30));
        t.record_proc_sample(rss(5), base + HOUR_S);
        assert_eq!(t.process.rss_kib_24h.get(idx + 1), Some(&5));
        // 24 hours later the same slot is reset rather than keeping the old max.
        t.record_proc_sample(rss(7), base + 24 * HOUR_S);
        assert_eq!(t.process.rss_kib_24h.get(idx), Some(&7));
    }

    #[test]
    fn ring_multi_hour_jump_clears_skipped_slots() {
        let mut t = Telemetry::default();
        let base = 48 * HOUR_S;
        t.record_proc_sample(rss(9), base);
        t.record_proc_sample(rss(4), base + 3 * HOUR_S);
        assert_eq!(t.process.rss_kib_24h.first(), Some(&9));
        assert_eq!(t.process.rss_kib_24h.get(3), Some(&4));
        t.record_proc_sample(rss(1), base + 100 * HOUR_S);
        let live = t.process.rss_kib_24h.iter().filter(|v| **v != 0).count();
        assert_eq!(live, 1);
    }

    #[test]
    fn telemetry_is_fixed_and_small() {
        assert!(size_of::<Telemetry>() <= 2048);
    }
}
