//! Schema compatibility: the shape is pinned per version, and v2 keeps what v1 readers use.

use std::collections::BTreeMap;

use tr_codec::json::parse;

use super::*;
use crate::stats::telemetry::TELEMETRY_SCHEMA_VERSION;

/// Digest of the v2 field names and array lengths.
const V2_DIGEST: u64 = 3_113_529_801_566_055_219;

/// The v1 layout: a section, then its fields; `name:n` is an array of `n`.
#[rustfmt::skip]
const V1: [(&str, &str); 8] = [
    ("meta", "schema_version privacy_profile build_commit boot_unix_s uptime_s captured_unix_s \
        torrents_active torrents_paused torrents_seeding torrents_downloading torrents_errored \
        torrents_total cfg_peer_limit_global cfg_peer_limit_per_torrent cfg_cache_size_mib \
        cfg_upload_slots_per_torrent cfg_encryption_mode cfg_utp_enabled cfg_dht_enabled"),
    ("process", "io_bytes_available rss_ring_hour rss_kib_start rss_kib_now rss_kib_peak \
        rss_anon_kib_now rss_anon_kib_peak rss_file_kib_now vm_hwm_kib vm_swap_kib_now \
        ctxt_switches_voluntary ctxt_switches_nonvoluntary io_read_bytes io_write_bytes \
        logical_disk_read_bytes logical_disk_write_bytes fds_now fds_peak fds_limit_soft \
        threads_now threads_peak cpu_user_ticks cpu_sys_ticks open_files_now open_files_peak \
        open_files_hits open_files_misses open_files_evict_idle open_files_evict_cap \
        rss_kib_48h_min:48 rss_kib_48h_max:48"),
    ("reactor_disk", "tick_lag_max_ms reactor_busy_ms disk_queue_depth_now disk_queue_depth_peak \
        disk_pool_full_rejects disk_pool_throttled_trips disk_pool_throttled_ms \
        disk_dropped_skips disk_worker_failures block_cache_bytes_now block_cache_bytes_peak \
        block_cache_hits block_cache_misses block_cache_evictions block_pool_spare_bytes \
        verify_enqueued verify_completed verify_cancelled verify_superseded verify_bytes_hashed \
        tamper_detected persist_save_failures sync_failures_total preserve_resume_enters \
        preserve_resume_clears preserve_resume_skips hook_runs hook_timeouts hook_nonzero \
        upload_read_jobs upload_read_bytes handler_wall_max_ms tick_lag_ms_buckets:6 \
        disk_jobs_by_kind:6 disk_wait_ms_buckets:6 disk_run_ms_buckets:6 io_faults_by_kind:4 \
        slow_handlers_by_kind:10"),
    ("transport", "peers_now peers_peak peers_tcp_now peers_utp_now accepts_tcp accepts_utp \
        accepts_inbound accepts_outbound dials_tcp_ok dials_tcp_err dials_tcp_timeout \
        dials_utp_ok dials_utp_err dials_utp_timeout utp_to_tcp_fallbacks mse_to_plain_fallbacks \
        mse_plain mse_rc4 mse_failed utp_rto utp_fast_resend utp_mtu_probes utp_sack \
        utp_burst_cap_hits utp_rx_drops utp_malformed_closes utp_inflight_bytes_now \
        utp_inflight_bytes_peak disconnects_redundant_seed disconnects_limit_refusal \
        disconnects_eviction disconnects_metadata_reset retries_after_redundant_seed \
        repeat_retries_after_redundant_seed utp_rto_events utp_mtu_probe_failures \
        peers_by_source:6 peer_disconnects_by_reason:8"),
    ("swarm", "downloaded_bytes uploaded_bytes corrupt_bytes dup_block_bytes \
        dup_completed_block_bytes late_unrequested_block_bytes endgame_blocks piece_hash_ok \
        piece_hash_fail strikes_issued strikes_map_full_drops peers_banned speed_down_peak_bps \
        speed_up_peak_bps upload_queue_depth_now upload_queue_depth_peak upload_credit_capped \
        upload_blocks_served unchoked_peers_now block_requests_sent block_requests_cancelled \
        block_requests_timed_out peer_snubs strikes_by_reason:3"),
    ("discovery", "dht_effective_running tracker_http_ok tracker_http_err tracker_udp_ok \
        tracker_udp_err dht_nodes_now dht_stored_peers dht_queries_sent dht_queries_ok \
        dht_queries_timeout dht_krpc_errors dht_send_drops dht_rate_limit_drops dht_peers_found \
        pex_peers lpd_peers webseed_ok webseed_err webseed_backoffs webseed_bytes \
        portmap_upnp_ok portmap_upnp_err portmap_natpmp_ok portmap_natpmp_err blocklist_rules \
        blocklist_hits blocklist_reload_ok blocklist_reload_err dht_queries_by_kind:4 \
        tracker_latency_ms_buckets:6 tracker_outcomes_by_reason:12 \
        tracker_latency_gt500_buckets:4 tracker_udp_outcomes_by_reason:12 \
        tracker_udp_timeouts_by_phase:3"),
    ("network_privacy", "dns_hits dns_misses dns_err http_pool_hits http_pool_misses \
        http_pool_stale proxy_connect_ok proxy_connect_err vpn_strict_rebind_rollbacks \
        vpn_strict_setting_locks ssrf_blocks_by_reason:8"),
    ("rpc", "requests_total batches_total abf_blocks watchdir_added watchdir_errors \
        rpc_healthcheck_probes by_method:24 http_status:10 latency_ms_buckets:6"),
];

/// v1 field to its v2 name.
const RENAMED: [(&str, &str); 2] = [
    ("utp_inflight_bytes_now", "utp_buffered_bytes_now"),
    ("utp_inflight_bytes_peak", "utp_buffered_bytes_peak"),
];

type Shape = BTreeMap<(String, String), Option<usize>>;

/// `(section, field)` to array length (`None` for scalars) of a rendered snapshot.
fn rendered() -> Result<Shape, Box<dyn std::error::Error>> {
    let meta = MetaSnapshot::default();
    let json = to_json(
        &Telemetry::default(),
        &meta,
        &RpcTelemetrySnapshot::default(),
    );
    let doc = parse(json.as_bytes())?;
    let mut shape = Shape::new();
    for (section, body) in doc.as_object().ok_or("root")? {
        for (field, leaf) in body.as_object().ok_or("section")? {
            let len = leaf.as_array().map(Vec::len);
            shape.insert((section.to_string(), field.to_string()), len);
        }
    }
    Ok(shape)
}

/// FNV-1a over the sorted shape.
fn digest(shape: &Shape) -> u64 {
    let text: String = shape
        .iter()
        .map(|((section, field), len)| format!("{section}/{field}/{len:?};"))
        .collect();
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[test]
fn any_shape_change_needs_a_new_schema_version() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(
        TELEMETRY_SCHEMA_VERSION, 2,
        "pin a digest for the new version"
    );
    assert_eq!(
        digest(&rendered()?),
        V2_DIGEST,
        "shape changed: bump TELEMETRY_SCHEMA_VERSION"
    );
    Ok(())
}

/// Arrays may grow but never shrink.
#[test]
fn v2_keeps_every_v1_field() -> Result<(), Box<dyn std::error::Error>> {
    let v2 = rendered()?;
    for (section, fields) in V1 {
        for spec in fields.split_whitespace() {
            let (name, len) = spec
                .split_once(':')
                .map_or((spec, None), |(name, n)| (name, n.parse::<usize>().ok()));
            let renamed = RENAMED.iter().find(|(old, _)| *old == name);
            let new = renamed.map_or(name, |(_, new)| new);
            let now = v2.get(&(section.to_owned(), new.to_owned()));
            assert!(
                now.is_some_and(|now| *now >= len),
                "{section} {name}: {len:?} -> {now:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn static_legend_covers_every_schema_v2_array_and_length() -> Result<(), Box<dyn std::error::Error>>
{
    let doc = parse(crate::stats::legend::TELEMETRY_LEGEND_JSON.as_bytes())?;
    assert_eq!(
        doc.pointer("/schema_version")
            .and_then(tr_codec::json::Value::as_u64),
        Some(2)
    );
    let arrays = doc
        .get("arrays")
        .and_then(tr_codec::json::Value::as_object)
        .ok_or("arrays")?;
    let v2 = rendered()?;
    let schema_arrays: BTreeMap<String, usize> = v2
        .into_iter()
        .filter_map(|((s, f), len)| len.map(|n| (format!("{s}/{f}"), n)))
        .collect();
    assert_eq!(
        arrays.len(),
        schema_arrays.len(),
        "legend array count mismatch"
    );
    for (key, len) in schema_arrays {
        let entry = arrays
            .get(&key)
            .and_then(tr_codec::json::Value::as_object)
            .ok_or_else(|| format!("missing legend entry for {key}"))?;
        assert_eq!(
            entry.get("len").and_then(tr_codec::json::Value::as_u64),
            Some(len as u64),
            "length mismatch for {key}"
        );
        if let Some(labels) = entry
            .get("labels")
            .and_then(tr_codec::json::Value::as_array)
        {
            assert_eq!(labels.len(), len, "labels length mismatch for {key}");
        }
    }
    Ok(())
}
