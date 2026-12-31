//! Zero-PII JSON serializer for telemetry snapshots.

use super::telemetry::{
    MetaSnapshot, RpcTelemetrySnapshot, TELEMETRY_SCHEMA_VERSION, Telemetry, sanitize_build_commit,
};
use crate::seams::PrivacyProfile;

#[inline(never)]
fn push_u64(out: &mut String, mut value: u64) {
    let mut digits = [0u8; 20];
    let mut len = 0;
    loop {
        if let Some(slot) = digits.get_mut(len) {
            *slot = b'0' + u8::try_from(value % 10).unwrap_or(0);
        }
        len += 1;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for d in digits.iter().take(len).rev() {
        out.push(char::from(*d));
    }
}

fn push_key(out: &mut String, first: &mut bool, name: &str) {
    if !*first {
        out.push(',');
    }
    *first = false;
    out.push('"');
    out.push_str(name);
    out.push_str("\":");
}

#[inline(never)]
fn write_nums(out: &mut String, first: &mut bool, keys: &[&str], vals: &[u64]) {
    for (name, val) in keys.iter().zip(vals) {
        push_key(out, first, name);
        push_u64(out, *val);
    }
}

#[inline(never)]
fn write_section(
    out: &mut String,
    name: &str,
    keys: &[&str],
    vals: &[u64],
    arrs: &[(&str, &[u64])],
) {
    out.push('"');
    out.push_str(name);
    out.push_str("\":{");
    let mut first = true;
    write_nums(out, &mut first, keys, vals);
    for (key, values) in arrs {
        push_key(out, &mut first, key);
        out.push('[');
        for (i, v) in values.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            push_u64(out, *v);
        }
        out.push(']');
    }
    out.push_str("},");
}

/// Emits `"name":{...}` followed by a comma; every leaf is an integer or integer array.
macro_rules! section {
    ($out:ident, $name:literal, $src:expr;
        $(bool: $($b:ident),*;)?
        $(u32: $($u:ident),*;)?
        $(flat: $($f:ident),*;)?
        num: $($n:ident),*;
        arr: $($a:ident),*;
    ) => {
        write_section(
            &mut $out,
            $name,
            &[$($(stringify!($b),)*)? $($(stringify!($u),)*)? $(stringify!($n)),*],
            &[$($(u64::from($src.$b),)*)? $($(u64::from($src.$u),)*)? $($src.$n),*],
            &[
                $((stringify!($a), $src.$a.as_slice()),)*
                $($((stringify!($f), $src.$f.as_flattened()),)*)?
            ],
        );
    };
}

fn write_meta(out: &mut String, meta: &MetaSnapshot) {
    out.push_str("{\"meta\":{\"schema_version\":");
    push_u64(out, u64::from(TELEMETRY_SCHEMA_VERSION));
    out.push_str(",\"privacy_profile\":");
    out.push_str(match meta.privacy_profile {
        PrivacyProfile::UpstreamCompat => "\"upstream_compat\"",
        PrivacyProfile::VpnStrict => "\"vpn_strict\"",
        PrivacyProfile::VpnNetns => "\"vpn_netns\"",
    });
    out.push_str(",\"build_commit\":\"");
    out.push_str(sanitize_build_commit(Some(meta.build_commit)));
    out.push('"');
    let mut first = false;
    write_nums(
        out,
        &mut first,
        &[
            "boot_unix_s",
            "uptime_s",
            "captured_unix_s",
            "torrents_active",
            "torrents_paused",
            "torrents_seeding",
            "torrents_downloading",
            "torrents_errored",
            "torrents_errored_tracker",
            "torrents_errored_local",
            "torrents_total",
            "torrents_queued",
            "torrents_verifying",
            "torrents_relocating",
            "torrents_stalled",
            "cfg_peer_limit_global",
            "cfg_peer_limit_per_torrent",
            "cfg_cache_size_mib",
            "cfg_upload_slots_per_torrent",
            "cfg_encryption_mode",
            "cfg_utp_enabled",
            "cfg_dht_enabled",
        ],
        &[
            meta.boot_unix_s,
            meta.uptime_s,
            meta.captured_unix_s,
            meta.torrents_active,
            meta.torrents_paused,
            meta.torrents_seeding,
            meta.torrents_downloading,
            meta.torrents_errored,
            meta.torrents_errored_tracker,
            meta.torrents_errored_local,
            meta.torrents_total,
            meta.torrents_queued,
            meta.torrents_verifying,
            meta.torrents_relocating,
            meta.torrents_stalled,
            meta.cfg_peer_limit_global,
            meta.cfg_peer_limit_per_torrent,
            meta.cfg_cache_size_mib,
            meta.cfg_upload_slots_per_torrent,
            meta.cfg_encryption_mode,
            meta.cfg_utp_enabled,
            meta.cfg_dht_enabled,
        ],
    );
    out.push_str("},");
}

pub fn to_json(telemetry: &Telemetry, meta: &MetaSnapshot, rpc: &RpcTelemetrySnapshot) -> String {
    let mut out = String::with_capacity(8192);
    write_meta(&mut out, meta);
    section!(out, "process", telemetry.process;
        bool: io_bytes_available;
        u32: rss_ring_hour;
        num: rss_kib_start, rss_kib_now, rss_kib_peak, rss_anon_kib_now, rss_anon_kib_peak,
            rss_file_kib_now, vm_hwm_kib, vm_swap_kib_now, ctxt_switches_voluntary,
            ctxt_switches_nonvoluntary, prev_exit_reason, io_read_errno, clk_tck,
            task_ctxt_switches_voluntary, task_ctxt_switches_nonvoluntary, io_read_bytes, io_write_bytes, logical_disk_read_bytes,
            logical_disk_write_bytes, fds_now, fds_peak, fds_limit_soft, threads_now,
            threads_peak, cpu_user_ticks, cpu_sys_ticks, open_files_now, open_files_peak,
            open_files_hits, open_files_misses, open_files_evict_idle, open_files_evict_cap,
            vm_data_kib_now, vm_size_kib_now, smaps_pss_kib_now, smaps_pss_anon_kib_now,
            smaps_private_dirty_kib_now, smaps_shared_clean_kib_now, mem_metainfo_bytes,
            mem_torrent_buffers_bytes, mem_torrent_resume_bytes, mem_block_pool_bytes,
            mem_peer_buffers_bytes, mem_peer_mgr_bytes, mem_utp_bytes, mem_work_queues_bytes,
            mem_blocklist_bytes;
        arr: rss_kib_48h_min, rss_kib_48h_max;
    );
    section!(out, "reactor_disk", telemetry.reactor_disk;
        flat: disk_wait_ms_by_kind, disk_run_ms_by_kind;
        num: tick_lag_max_ms, reactor_busy_ms, reactor_wakeups, reactor_empty_wakeups,
            disk_queue_depth_now, disk_queue_depth_peak,
            disk_pool_full_rejects, disk_pool_throttled_trips, disk_pool_throttled_ms,
            disk_pool_throttled_us,
            disk_dropped_skips, disk_worker_failures, block_cache_bytes_now, block_cache_bytes_peak, block_cache_hits,
            block_cache_misses, block_cache_evictions, block_pool_spare_bytes,
            piece_hash_read_bytes, verify_enqueued,
            verify_completed, verify_completed_no_data, verify_cancelled, verify_superseded, verify_bytes_hashed,
            tamper_detected, persist_save_failures, sync_failures_total, preserve_resume_enters,
            preserve_resume_clears, preserve_resume_skips, hook_runs, hook_timeouts, hook_nonzero,
            upload_read_jobs, upload_read_bytes, handler_wall_max_ms, peer_wire_us, peer_refill_us,
            peer_flush_us, peer_batch_budget_hits, commands, command_queue_us,
            command_queue_max_us, command_exec_us, command_exec_max_us;
        arr: tick_lag_ms_buckets, disk_jobs_by_kind, disk_wait_ms_buckets, disk_run_ms_buckets,
            io_faults_by_kind, slow_handlers_by_kind;
    );
    section!(out, "transport", telemetry.transport;
        num: peers_now, peers_peak, peers_tcp_now, peers_utp_now, accepts_tcp, accepts_utp,
            accepts_inbound, accepts_outbound, dials_tcp_ok, dials_tcp_err, dials_tcp_timeout,
            dials_utp_ok, dials_utp_err, dials_utp_timeout, utp_to_tcp_fallbacks,
            mse_to_plain_fallbacks, mse_plain, mse_rc4, mse_failed, utp_rto, utp_fast_resend,
            utp_mtu_probes, utp_sack, utp_burst_cap_hits, utp_rx_drops, utp_malformed_closes,
            utp_buffered_bytes_now, utp_buffered_bytes_peak, disconnects_redundant_seed,
            disconnects_limit_refusal, disconnects_eviction, disconnects_metadata_reset,
            retries_after_redundant_seed, repeat_retries_after_redundant_seed, utp_rto_events,
            utp_mtu_probe_failures, plain_failed;
        arr: peers_by_source, peer_disconnects_by_reason, mse_failed_by_reason,
            plain_failed_by_reason, utp_rx_drops_by_reason, peer_session_duration_ms_buckets,
            peer_redials_by_reason, pre_admission_rejects_by_reason;
    );
    section!(out, "swarm", telemetry.swarm;
        num: downloaded_bytes, uploaded_bytes, corrupt_bytes, dup_block_bytes,
            dup_completed_block_bytes, late_unrequested_block_bytes, endgame_blocks,
            piece_hash_ok, piece_hash_fail, strikes_issued, strikes_map_full_drops,
            peers_banned, speed_down_peak_bps, speed_up_peak_bps, upload_queue_depth_now,
            upload_queue_depth_peak, upload_credit_capped, upload_blocks_served,
            unchoked_peers_now, block_requests_sent, block_requests_cancelled,
            block_requests_timed_out, peer_snubs, metadata_serves, metadata_serve_bytes, metadata_rejects;
        arr: strikes_by_reason, corrupt_bytes_by_source, piece_hash_fail_by_source;
    );
    section!(out, "discovery", telemetry.discovery;
        bool: dht_effective_running;
        num: tracker_http_ok, tracker_http_err, tracker_udp_ok, tracker_udp_err, dht_nodes_now,
            dht_stored_peers, dht_queries_sent, dht_queries_ok, dht_queries_timeout,
            dht_krpc_errors, dht_send_drops, dht_rate_limit_drops, dht_peers_found, pex_peers,
            lpd_peers, webseed_ok, webseed_err, webseed_backoffs, webseed_bytes,
            portmap_upnp_ok, portmap_upnp_err, portmap_natpmp_ok, portmap_natpmp_err,
            blocklist_rules, blocklist_hits, blocklist_reload_ok, blocklist_reload_err,
            tracker_udp_connect_coalesced, dht_inbound_queries, dht_inbound_rate_limit_drops,
            dht_outbound_queries, dht_outbound_timeouts, dht_outbound_rate_limit_drops;
        arr: dht_queries_by_kind, tracker_latency_ms_buckets, tracker_outcomes_by_reason,
            tracker_latency_gt500_buckets, tracker_udp_outcomes_by_reason,
            tracker_udp_timeouts_by_phase, webseed_errors_by_reason,
            tracker_latency_ok_ms_buckets, tracker_latency_timeout_ms_buckets;
    );
    section!(out, "network_privacy", telemetry.network_privacy;
        num: dns_hits, dns_misses, dns_err, http_pool_hits, http_pool_misses, http_pool_stale,
            proxy_connect_ok, proxy_connect_err, vpn_strict_rebind_rollbacks,
            vpn_strict_setting_locks, dns_neg_hits, dns_err_degraded, tracker_err_degraded,
            http_pool_retry_ok, http_pool_https_hits, http_pool_https_misses;
        arr: ssrf_blocks_by_reason, http_pool_idle_age_ms_buckets;
    );
    section!(out, "rpc", rpc;
        num: requests_total, batches_total, abf_blocks, watchdir_added, watchdir_errors,
            rpc_healthcheck_probes;
        arr: by_method, http_status, latency_ms_buckets;
    );
    out.pop();
    out.push('}');
    out
}

#[cfg(test)]
#[path = "telemetry_schema_tests.rs"]
mod schema_tests;
#[cfg(test)]
#[path = "json_tests.rs"]
mod tests;
