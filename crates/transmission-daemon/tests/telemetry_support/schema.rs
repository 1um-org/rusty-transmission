//! Frozen telemetry schema v2: exact key sets, leaf kinds and array lengths.

use serde_json::Value;

/// `(key, array length)`; `None` marks a scalar `u64`.
type Keys = &'static [(&'static str, Option<usize>)];

const fn s(k: &'static str) -> (&'static str, Option<usize>) {
    (k, None)
}

const fn a(k: &'static str, n: usize) -> (&'static str, Option<usize>) {
    (k, Some(n))
}

#[rustfmt::skip]
const SCHEMA: [(&str, Keys); 8] = [
    ("meta", &[s("schema_version"), s("boot_unix_s"), s("uptime_s"), s("captured_unix_s"),
        s("torrents_active"), s("torrents_paused"), s("torrents_seeding"),
        s("torrents_downloading"), s("torrents_errored"), s("torrents_errored_tracker"),
        s("torrents_errored_local"), s("torrents_total"),
        s("torrents_queued"), s("torrents_verifying"), s("torrents_relocating"), s("torrents_stalled"),
        s("cfg_peer_limit_global"), s("cfg_peer_limit_per_torrent"), s("cfg_cache_size_mib"),
        s("cfg_upload_slots_per_torrent"), s("cfg_encryption_mode"), s("cfg_utp_enabled"),
        s("cfg_dht_enabled")]),
    ("process", &[s("io_bytes_available"), s("rss_ring_hour"), s("rss_kib_start"),
        s("rss_kib_now"), s("rss_kib_peak"), s("rss_anon_kib_now"), s("rss_anon_kib_peak"),
        s("rss_file_kib_now"), s("vm_hwm_kib"), s("vm_swap_kib_now"),
        s("ctxt_switches_voluntary"), s("ctxt_switches_nonvoluntary"), s("prev_exit_reason"), s("io_read_errno"), s("clk_tck"), s("task_ctxt_switches_voluntary"),
        s("task_ctxt_switches_nonvoluntary"), s("io_read_bytes"),
        s("io_write_bytes"), s("logical_disk_read_bytes"), s("logical_disk_write_bytes"),
        s("fds_now"), s("fds_peak"), s("fds_limit_soft"), s("threads_now"), s("threads_peak"),
        s("cpu_user_ticks"), s("cpu_sys_ticks"), s("open_files_now"), s("open_files_peak"),
        s("open_files_hits"), s("open_files_misses"), s("open_files_evict_idle"),
        s("open_files_evict_cap"), s("vm_data_kib_now"), s("vm_size_kib_now"),
        s("smaps_pss_kib_now"), s("smaps_pss_anon_kib_now"),
        s("smaps_private_dirty_kib_now"), s("smaps_shared_clean_kib_now"),
        s("mem_metainfo_bytes"), s("mem_torrent_buffers_bytes"),
        s("mem_torrent_resume_bytes"), s("mem_block_pool_bytes"),
        s("mem_peer_buffers_bytes"), s("mem_peer_mgr_bytes"),
        s("mem_utp_bytes"), s("mem_work_queues_bytes"), s("mem_blocklist_bytes"),
        a("rss_kib_48h_min", 48),
        a("rss_kib_48h_max", 48)]),
    ("reactor_disk", &[s("tick_lag_max_ms"), s("reactor_busy_ms"), s("reactor_wakeups"),
        s("reactor_empty_wakeups"), s("disk_queue_depth_now"),
        s("disk_queue_depth_peak"), s("disk_pool_full_rejects"), s("disk_pool_throttled_trips"),
        s("disk_pool_throttled_ms"), s("disk_pool_throttled_us"), s("disk_dropped_skips"), s("disk_worker_failures"), s("block_cache_bytes_now"),
        s("block_cache_bytes_peak"), s("block_cache_hits"), s("block_cache_misses"),
        s("block_cache_evictions"), s("block_pool_spare_bytes"), s("piece_hash_read_bytes"),
        s("verify_enqueued"),
        s("verify_completed"), s("verify_completed_no_data"), s("verify_cancelled"), s("verify_superseded"),
        s("verify_bytes_hashed"), s("tamper_detected"), s("persist_save_failures"),
        s("sync_failures_total"), s("preserve_resume_enters"), s("preserve_resume_clears"),
        s("preserve_resume_skips"), s("hook_runs"), s("hook_timeouts"), s("hook_nonzero"),
        s("upload_read_jobs"), s("upload_read_bytes"), s("handler_wall_max_ms"), s("peer_wire_us"),
        s("peer_refill_us"), s("peer_flush_us"), s("peer_batch_budget_hits"), s("commands"),
        s("command_queue_us"), s("command_queue_max_us"), s("command_exec_us"),
        s("command_exec_max_us"), a("tick_lag_ms_buckets", 6),
        a("disk_jobs_by_kind", 8), a("disk_wait_ms_by_kind", 48),
        a("disk_run_ms_by_kind", 48), a("disk_wait_ms_buckets", 6), a("disk_run_ms_buckets", 6),
        a("io_faults_by_kind", 4), a("slow_handlers_by_kind", 10)]),
    ("transport", &[s("peers_now"), s("peers_peak"), s("peers_tcp_now"), s("peers_utp_now"),
        s("accepts_tcp"), s("accepts_utp"), s("accepts_inbound"), s("accepts_outbound"),
        s("dials_tcp_ok"), s("dials_tcp_err"), s("dials_tcp_timeout"), s("dials_utp_ok"),
        s("dials_utp_err"), s("dials_utp_timeout"), s("utp_to_tcp_fallbacks"),
        s("mse_to_plain_fallbacks"), s("mse_plain"), s("mse_rc4"), s("mse_failed"), s("utp_rto"),
        s("utp_fast_resend"), s("utp_mtu_probes"), s("utp_sack"), s("utp_burst_cap_hits"),
        s("utp_rx_drops"), s("utp_malformed_closes"), s("utp_buffered_bytes_now"),
        s("utp_buffered_bytes_peak"), s("disconnects_redundant_seed"),
        s("disconnects_limit_refusal"), s("disconnects_eviction"),
        s("disconnects_metadata_reset"), s("retries_after_redundant_seed"),
        s("repeat_retries_after_redundant_seed"), s("utp_rto_events"), s("utp_mtu_probe_failures"),
        s("plain_failed"),
        a("peers_by_source", 6), a("peer_disconnects_by_reason", 8),
        a("mse_failed_by_reason", 4), a("plain_failed_by_reason", 4),
        a("utp_rx_drops_by_reason", 3), a("peer_session_duration_ms_buckets", 6),
        a("peer_redials_by_reason", 4), a("pre_admission_rejects_by_reason", 5)]),
    ("swarm", &[s("downloaded_bytes"), s("uploaded_bytes"), s("corrupt_bytes"),
        s("dup_block_bytes"), s("dup_completed_block_bytes"), s("late_unrequested_block_bytes"),
        s("endgame_blocks"), s("piece_hash_ok"), s("piece_hash_fail"), s("strikes_issued"),
        s("strikes_map_full_drops"), s("peers_banned"), s("speed_down_peak_bps"),
        s("speed_up_peak_bps"), s("upload_queue_depth_now"), s("upload_queue_depth_peak"),
        s("upload_credit_capped"), s("upload_blocks_served"), s("unchoked_peers_now"),
        s("block_requests_sent"), s("block_requests_cancelled"), s("block_requests_timed_out"),
        s("peer_snubs"), s("metadata_serves"), s("metadata_serve_bytes"), s("metadata_rejects"), a("strikes_by_reason", 3),
        a("corrupt_bytes_by_source", 3), a("piece_hash_fail_by_source", 3)]),
    ("discovery", &[s("dht_effective_running"), s("tracker_http_ok"), s("tracker_http_err"),
        s("tracker_udp_ok"), s("tracker_udp_err"), s("dht_nodes_now"), s("dht_stored_peers"),
        s("dht_queries_sent"), s("dht_queries_ok"), s("dht_queries_timeout"),
        s("dht_krpc_errors"), s("dht_send_drops"), s("dht_rate_limit_drops"),
        s("dht_peers_found"), s("pex_peers"), s("lpd_peers"), s("webseed_ok"), s("webseed_err"),
        s("webseed_backoffs"), s("webseed_bytes"), s("portmap_upnp_ok"), s("portmap_upnp_err"),
        s("portmap_natpmp_ok"), s("portmap_natpmp_err"), s("blocklist_rules"),
        s("blocklist_hits"), s("blocklist_reload_ok"), s("blocklist_reload_err"),
        s("tracker_udp_connect_coalesced"), s("dht_inbound_queries"),
        s("dht_inbound_rate_limit_drops"), s("dht_outbound_queries"),
        s("dht_outbound_timeouts"), s("dht_outbound_rate_limit_drops"),
        a("dht_queries_by_kind", 4), a("tracker_latency_ms_buckets", 6),
        a("tracker_outcomes_by_reason", 12), a("tracker_latency_gt500_buckets", 4),
        a("tracker_udp_outcomes_by_reason", 12), a("tracker_udp_timeouts_by_phase", 3),
        a("webseed_errors_by_reason", 5), a("tracker_latency_ok_ms_buckets", 6),
        a("tracker_latency_timeout_ms_buckets", 6)]),
    ("network_privacy", &[s("dns_hits"), s("dns_misses"), s("dns_err"), s("http_pool_hits"),
        s("http_pool_misses"), s("http_pool_stale"), s("proxy_connect_ok"),
        s("proxy_connect_err"), s("vpn_strict_rebind_rollbacks"), s("vpn_strict_setting_locks"),
        s("dns_neg_hits"), s("dns_err_degraded"), s("tracker_err_degraded"),
        s("http_pool_retry_ok"), s("http_pool_https_hits"), s("http_pool_https_misses"),
        a("ssrf_blocks_by_reason", 8), a("http_pool_idle_age_ms_buckets", 6)]),
    ("rpc", &[s("requests_total"), s("batches_total"), s("abf_blocks"), s("watchdir_added"),
        s("watchdir_errors"), s("rpc_healthcheck_probes"), a("by_method", 24),
        a("http_status", 10), a("latency_ms_buckets", 6)]),
];

fn is_valid_build_commit(commit: &str) -> bool {
    commit == "unknown"
        || ((7..=12).contains(&commit.len())
            && commit
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
}

/// Asserts the exact frozen schema v2 layout of one telemetry document.
pub fn assert_schema_v2(doc: &Value) -> Result<(), Box<dyn std::error::Error>> {
    let root = doc.as_object().ok_or("root object")?;
    assert_eq!(root.len(), SCHEMA.len(), "section set: {:?}", root.keys());
    for (name, keys) in SCHEMA {
        let section = root.get(name).and_then(Value::as_object).ok_or(name)?;
        let mut want = keys.len();
        if name == "meta" {
            want += 2; // privacy_profile, build_commit
            let tag = section.get("privacy_profile").and_then(Value::as_str);
            assert!(
                matches!(tag, Some("upstream_compat" | "vpn_strict" | "vpn_netns")),
                "{tag:?}"
            );
            let commit = section.get("build_commit").and_then(Value::as_str);
            assert!(commit.is_some_and(is_valid_build_commit), "{commit:?}");
            assert_eq!(section.get("schema_version"), Some(&Value::from(2)));
        }
        assert_eq!(section.len(), want, "{name} keys: {:?}", section.keys());
        for (key, len) in keys {
            let leaf = section.get(*key).unwrap_or(&Value::Null);
            match len {
                None => assert!(leaf.is_u64(), "{name}.{key}: {leaf}"),
                Some(n) => {
                    let items = leaf.as_array().map_or(0, Vec::len);
                    assert_eq!(items, *n, "{name}.{key} length");
                    assert!(leaf.as_array().is_some_and(|v| v.iter().all(Value::is_u64)));
                }
            }
        }
    }
    Ok(())
}
