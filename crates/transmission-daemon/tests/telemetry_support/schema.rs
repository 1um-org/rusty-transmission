//! Frozen telemetry schema v1: exact key sets, leaf kinds and array lengths.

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
    ("meta", &[s("schema_version"), s("uptime_s"), s("captured_unix_s"), s("torrents_active"),
        s("torrents_paused"), s("torrents_seeding"), s("torrents_downloading"),
        s("torrents_errored"), s("torrents_total")]),
    ("process", &[s("rss_kib_start"), s("rss_kib_now"), s("rss_kib_peak"), s("fds_now"),
        s("fds_peak"), s("fds_limit_soft"), s("threads_now"), s("threads_peak"),
        s("cpu_user_ticks"), s("cpu_sys_ticks"), s("open_files_now"), s("open_files_peak"),
        s("open_files_hits"), s("open_files_misses"), s("open_files_evict_idle"),
        s("open_files_evict_cap"), a("rss_kib_24h", 24)]),
    ("reactor_disk", &[s("tick_lag_max_ms"), s("disk_queue_depth_now"), s("disk_queue_depth_peak"),
        s("disk_pool_full_rejects"), s("disk_pool_throttled_trips"), s("disk_pool_throttled_ms"),
        s("disk_dropped_skips"), s("verify_enqueued"), s("verify_completed"), s("verify_cancelled"),
        s("verify_superseded"), s("verify_bytes_hashed"), s("tamper_detected"),
        s("persist_save_failures"), s("sync_failures_total"), s("preserve_resume_enters"),
        s("preserve_resume_clears"), s("preserve_resume_skips"), s("hook_runs"),
        s("hook_timeouts"), s("hook_nonzero"), a("tick_lag_ms_buckets", 6),
        a("disk_jobs_by_kind", 6), a("disk_wait_ms_buckets", 6), a("disk_run_ms_buckets", 6),
        a("io_faults_by_kind", 4)]),
    ("transport", &[s("peers_now"), s("peers_peak"), s("accepts_tcp"), s("accepts_utp"),
        s("utp_to_tcp_fallbacks"), s("mse_to_plain_fallbacks"), s("mse_plain"), s("mse_rc4"),
        s("mse_failed"), s("utp_rto"), s("utp_fast_resend"), s("utp_mtu_probes"), s("utp_sack"),
        s("utp_burst_cap_hits"), s("utp_rx_drops"), s("utp_malformed_closes"),
        a("peers_by_source", 6)]),
    ("swarm", &[s("downloaded_bytes"), s("uploaded_bytes"), s("corrupt_bytes"),
        s("dup_block_bytes"), s("endgame_blocks"), s("piece_hash_ok"), s("piece_hash_fail"),
        s("strikes_issued"), s("strikes_map_full_drops"), s("peers_banned"),
        s("speed_down_peak_bps"), s("speed_up_peak_bps")]),
    ("discovery", &[s("tracker_http_ok"), s("tracker_http_err"), s("tracker_udp_ok"),
        s("tracker_udp_err"), s("dht_nodes_now"), s("dht_queries_sent"), s("dht_queries_ok"),
        s("dht_queries_timeout"), s("dht_rate_limit_drops"), s("dht_peers_found"), s("pex_peers"),
        s("lpd_peers"), s("webseed_ok"), s("webseed_err"), s("webseed_backoffs"),
        s("webseed_bytes"), s("portmap_upnp_ok"), s("portmap_upnp_err"), s("portmap_natpmp_ok"),
        s("portmap_natpmp_err"), s("blocklist_rules"), s("blocklist_hits"),
        s("blocklist_reload_ok"), s("blocklist_reload_err"), a("tracker_latency_ms_buckets", 6)]),
    ("network_privacy", &[s("dns_hits"), s("dns_misses"), s("dns_err"), s("http_pool_hits"),
        s("http_pool_misses"), s("http_pool_stale"), s("proxy_connect_ok"),
        s("proxy_connect_err"), s("vpn_strict_rebind_rollbacks"), s("vpn_strict_setting_locks"),
        a("ssrf_blocks_by_reason", 8)]),
    ("rpc", &[s("requests_total"), s("batches_total"), s("abf_blocks"), s("watchdir_added"),
        s("watchdir_errors"), a("by_method", 24), a("http_status", 10),
        a("latency_ms_buckets", 6)]),
];

/// Asserts the exact frozen schema v1 layout of one telemetry document.
pub fn assert_schema_v1(doc: &Value) -> Result<(), Box<dyn std::error::Error>> {
    let root = doc.as_object().ok_or("root object")?;
    assert_eq!(root.len(), SCHEMA.len(), "section set: {:?}", root.keys());
    for (name, keys) in SCHEMA {
        let section = root.get(name).and_then(Value::as_object).ok_or(name)?;
        let mut want = keys.len();
        if name == "meta" {
            want += 1; // privacy_profile
            let tag = section.get("privacy_profile").and_then(Value::as_str);
            assert!(
                matches!(tag, Some("upstream_compat" | "vpn_strict")),
                "{tag:?}"
            );
            assert_eq!(section.get("schema_version"), Some(&Value::from(1)));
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
