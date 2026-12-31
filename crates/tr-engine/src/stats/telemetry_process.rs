//! Process-level telemetry state, 48-hour RSS ring, and build metadata snapshots.

use crate::seams::PrivacyProfile;
use crate::stats::proc::ProcSample;

pub(super) const HOUR_S: u64 = 3600;
const RING_HOURS: usize = 48;

pub struct ProcessTelemetry {
    pub rss_hour: u64,
    /// Current hour epoch (`unix_s / 3600`) of the 48-hour RSS ring head (`slot = rss_ring_hour % 48`).
    pub rss_ring_hour: u32,
    pub rss_kib_start: u64,
    pub rss_kib_now: u64,
    pub rss_kib_peak: u64,
    pub rss_anon_kib_now: u64,
    pub rss_anon_kib_peak: u64,
    pub rss_file_kib_now: u64,
    pub vm_hwm_kib: u64,
    pub vm_swap_kib_now: u64,
    pub vm_data_kib_now: u64,
    pub vm_size_kib_now: u64,
    pub smaps_pss_kib_now: u64,
    pub smaps_pss_anon_kib_now: u64,
    pub smaps_private_dirty_kib_now: u64,
    pub smaps_shared_clean_kib_now: u64,
    pub mem_metainfo_bytes: u64,
    pub mem_torrent_buffers_bytes: u64,
    pub mem_torrent_resume_bytes: u64,
    pub mem_block_pool_bytes: u64,
    pub mem_peer_buffers_bytes: u64,
    pub mem_peer_mgr_bytes: u64,
    pub mem_utp_bytes: u64,
    pub mem_work_queues_bytes: u64,
    pub mem_blocklist_bytes: u64,
    /// Process-wide cumulative context switches (`getrusage(RUSAGE_SELF)` `ru_nvcsw`/`ru_nivcsw`,
    /// falling back to `/proc/self/status`). Strictly monotonic even when worker threads exit.
    pub ctxt_switches_voluntary: u64,
    pub ctxt_switches_nonvoluntary: u64,
    pub io_bytes_available: bool,
    /// Why the previous run exited: 0=unknown or ordinary, 1=netns_rejoin.
    pub prev_exit_reason: u64,
    /// See the `ProcSample` fields of the same names.
    pub io_read_errno: u64,
    pub clk_tck: u64,
    pub task_ctxt_switches_voluntary: u64,
    pub task_ctxt_switches_nonvoluntary: u64,
    pub io_read_bytes: u64,
    pub io_write_bytes: u64,
    pub logical_disk_read_bytes: u64,
    pub logical_disk_write_bytes: u64,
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
    pub rss_kib_48h_min: [u64; RING_HOURS],
    pub rss_kib_48h_max: [u64; RING_HOURS],
}

impl Default for ProcessTelemetry {
    fn default() -> Self {
        Self {
            rss_hour: 0,
            rss_ring_hour: 0,
            rss_kib_start: 0,
            rss_kib_now: 0,
            rss_kib_peak: 0,
            rss_anon_kib_now: 0,
            rss_anon_kib_peak: 0,
            rss_file_kib_now: 0,
            vm_hwm_kib: 0,
            vm_swap_kib_now: 0,
            vm_data_kib_now: 0,
            vm_size_kib_now: 0,
            smaps_pss_kib_now: 0,
            smaps_pss_anon_kib_now: 0,
            smaps_private_dirty_kib_now: 0,
            smaps_shared_clean_kib_now: 0,
            mem_metainfo_bytes: 0,
            mem_torrent_buffers_bytes: 0,
            mem_torrent_resume_bytes: 0,
            mem_block_pool_bytes: 0,
            mem_peer_buffers_bytes: 0,
            mem_peer_mgr_bytes: 0,
            mem_utp_bytes: 0,
            mem_work_queues_bytes: 0,
            mem_blocklist_bytes: 0,
            ctxt_switches_voluntary: 0,
            ctxt_switches_nonvoluntary: 0,
            io_bytes_available: false,
            prev_exit_reason: 0,
            io_read_errno: 0,
            clk_tck: 0,
            task_ctxt_switches_voluntary: 0,
            task_ctxt_switches_nonvoluntary: 0,
            io_read_bytes: 0,
            io_write_bytes: 0,
            logical_disk_read_bytes: 0,
            logical_disk_write_bytes: 0,
            fds_now: 0,
            fds_peak: 0,
            fds_limit_soft: 0,
            threads_now: 0,
            threads_peak: 0,
            cpu_user_ticks: 0,
            cpu_sys_ticks: 0,
            open_files_now: 0,
            open_files_peak: 0,
            open_files_hits: 0,
            open_files_misses: 0,
            open_files_evict_idle: 0,
            open_files_evict_cap: 0,
            rss_kib_48h_min: [0; RING_HOURS],
            rss_kib_48h_max: [0; RING_HOURS],
        }
    }
}

impl ProcessTelemetry {
    pub fn record_sample(&mut self, sample: ProcSample, now_unix_s: u64) {
        if self.rss_kib_start == 0 {
            self.rss_kib_start = sample.rss_kib;
        }
        self.rss_kib_now = sample.rss_kib;
        self.rss_kib_peak = self.rss_kib_peak.max(sample.rss_kib);
        self.rss_anon_kib_now = sample.rss_anon_kib;
        self.rss_anon_kib_peak = self.rss_anon_kib_peak.max(sample.rss_anon_kib);
        self.rss_file_kib_now = sample.rss_file_kib;
        self.vm_hwm_kib = self.vm_hwm_kib.max(sample.vm_hwm_kib);
        self.vm_swap_kib_now = sample.vm_swap_kib;
        self.vm_data_kib_now = sample.vm_data_kib_now;
        self.vm_size_kib_now = sample.vm_size_kib_now;
        self.smaps_pss_kib_now = sample.smaps_pss_kib_now;
        self.smaps_pss_anon_kib_now = sample.smaps_pss_anon_kib_now;
        self.smaps_private_dirty_kib_now = sample.smaps_private_dirty_kib_now;
        self.smaps_shared_clean_kib_now = sample.smaps_shared_clean_kib_now;
        self.ctxt_switches_voluntary = sample.ctxt_switches_voluntary;
        self.ctxt_switches_nonvoluntary = sample.ctxt_switches_nonvoluntary;
        self.io_bytes_available = sample.io_bytes_available;
        self.io_read_bytes = sample.io_read_bytes;
        self.io_write_bytes = sample.io_write_bytes;
        self.io_read_errno = sample.io_read_errno;
        self.clk_tck = sample.clk_tck;
        self.task_ctxt_switches_voluntary = sample.task_ctxt_switches_voluntary;
        self.task_ctxt_switches_nonvoluntary = sample.task_ctxt_switches_nonvoluntary;
        let hour = now_unix_s / HOUR_S;
        let ring_u64 = RING_HOURS as u64;
        if hour > self.rss_hour {
            let gap = (hour - self.rss_hour).min(ring_u64);
            for step in 0..gap {
                let idx = usize::try_from(hour.saturating_sub(step) % ring_u64).unwrap_or(0);
                if let Some(cell) = self.rss_kib_48h_min.get_mut(idx) {
                    *cell = 0;
                }
                if let Some(cell) = self.rss_kib_48h_max.get_mut(idx) {
                    *cell = 0;
                }
            }
            self.rss_hour = hour;
            self.rss_ring_hour = u32::try_from(hour).unwrap_or(u32::MAX);
        }
        if hour >= self.rss_hour {
            let slot = usize::try_from(hour % ring_u64).unwrap_or(0);
            if let Some(cell) = self.rss_kib_48h_max.get_mut(slot) {
                *cell = (*cell).max(sample.rss_kib);
            }
            if sample.rss_kib > 0
                && let Some(cell) = self.rss_kib_48h_min.get_mut(slot)
            {
                *cell = if *cell == 0 {
                    sample.rss_kib
                } else {
                    (*cell).min(sample.rss_kib)
                };
            }
        }
        self.fds_now = sample.fds_now;
        self.fds_peak = self.fds_peak.max(self.fds_now);
        self.fds_limit_soft = sample.fds_limit_soft;
        self.threads_now = sample.threads_now;
        self.threads_peak = self.threads_peak.max(self.threads_now);
        self.cpu_user_ticks = sample.cpu_user_ticks;
        self.cpu_sys_ticks = sample.cpu_sys_ticks;
    }
}

#[derive(Clone, Copy)]
pub struct MetaSnapshot {
    pub privacy_profile: PrivacyProfile,
    pub build_commit: &'static str,
    pub boot_unix_s: u64,
    pub uptime_s: u64,
    pub captured_unix_s: u64,
    pub torrents_active: u64,
    pub torrents_paused: u64,
    pub torrents_seeding: u64,
    pub torrents_downloading: u64,
    pub torrents_errored: u64,
    pub torrents_errored_tracker: u64,
    pub torrents_errored_local: u64,
    pub torrents_total: u64,
    pub torrents_queued: u64,
    pub torrents_verifying: u64,
    pub torrents_relocating: u64,
    /// The idle share of `torrents_downloading`.
    pub torrents_stalled: u64,
    pub cfg_peer_limit_global: u64,
    pub cfg_peer_limit_per_torrent: u64,
    pub cfg_cache_size_mib: u64,
    pub cfg_upload_slots_per_torrent: u64,
    pub cfg_encryption_mode: u64,
    pub cfg_utp_enabled: u64,
    pub cfg_dht_enabled: u64,
}

impl Default for MetaSnapshot {
    fn default() -> Self {
        Self {
            privacy_profile: PrivacyProfile::default(),
            build_commit: build_commit(),
            boot_unix_s: 0,
            uptime_s: 0,
            captured_unix_s: 0,
            torrents_active: 0,
            torrents_paused: 0,
            torrents_seeding: 0,
            torrents_downloading: 0,
            torrents_errored: 0,
            torrents_errored_tracker: 0,
            torrents_errored_local: 0,
            torrents_total: 0,
            torrents_queued: 0,
            torrents_verifying: 0,
            torrents_relocating: 0,
            torrents_stalled: 0,
            cfg_peer_limit_global: 0,
            cfg_peer_limit_per_torrent: 0,
            cfg_cache_size_mib: 0,
            cfg_upload_slots_per_torrent: 0,
            cfg_encryption_mode: 0,
            cfg_utp_enabled: 0,
            cfg_dht_enabled: 0,
        }
    }
}

/// Returns `raw` truncated to 12 lowercase ASCII hex chars if valid with len >= 7, else `"unknown"`.
pub fn sanitize_build_commit(raw: Option<&str>) -> &str {
    let Some(s) = raw.map(str::trim) else {
        return "unknown";
    };
    if s.len() >= 7
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        s.get(..12).unwrap_or(s)
    } else {
        "unknown"
    }
}

/// Returns the compile-time sanitized commit hash (`TR_GIT_COMMIT`) or `"unknown"`.
pub fn build_commit() -> &'static str {
    sanitize_build_commit(option_env!("TR_GIT_COMMIT"))
}
