//! Unit tests for telemetry schema v1 JSON serialization and string allowlist.

use super::*;
use tr_codec::json::{Value, parse};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SECTIONS: [&str; 8] = [
    "meta",
    "process",
    "reactor_disk",
    "transport",
    "swarm",
    "discovery",
    "network_privacy",
    "rpc",
];

#[rustfmt::skip]
const REQUIRED_PTRS: &[&str] = &[
    "/meta/boot_unix_s", "/meta/torrents_errored", "/meta/torrents_errored_tracker",
    "/meta/torrents_errored_local", "/meta/cfg_peer_limit_global", "/meta/cfg_peer_limit_per_torrent",
    "/meta/cfg_cache_size_mib", "/meta/cfg_upload_slots_per_torrent", "/meta/cfg_encryption_mode",
    "/meta/cfg_utp_enabled", "/meta/cfg_dht_enabled", "/process/io_bytes_available",
    "/process/rss_ring_hour", "/process/rss_anon_kib_now", "/process/rss_anon_kib_peak",
    "/process/rss_file_kib_now", "/process/vm_hwm_kib", "/process/vm_swap_kib_now",
    "/process/ctxt_switches_voluntary", "/process/ctxt_switches_nonvoluntary",
    "/process/io_read_bytes", "/process/io_write_bytes", "/process/logical_disk_read_bytes",
    "/process/logical_disk_write_bytes", "/process/vm_data_kib_now", "/process/vm_size_kib_now",
    "/process/mem_metainfo_bytes", "/process/mem_torrent_buffers_bytes",
    "/process/mem_torrent_resume_bytes", "/process/mem_block_pool_bytes",
    "/process/mem_peer_buffers_bytes", "/process/mem_peer_mgr_bytes",
    "/process/mem_utp_bytes", "/process/mem_work_queues_bytes", "/process/mem_blocklist_bytes",
    "/process/smaps_pss_kib_now", "/process/smaps_pss_anon_kib_now",
    "/process/smaps_private_dirty_kib_now", "/process/smaps_shared_clean_kib_now",
    "/reactor_disk/reactor_busy_ms", "/reactor_disk/reactor_wakeups",
    "/reactor_disk/reactor_empty_wakeups",
    "/reactor_disk/block_cache_bytes_now", "/reactor_disk/block_cache_bytes_peak",
    "/reactor_disk/block_cache_hits", "/reactor_disk/block_cache_misses",
    "/reactor_disk/block_cache_evictions", "/reactor_disk/block_pool_spare_bytes",
    "/reactor_disk/piece_hash_read_bytes",
    "/reactor_disk/upload_read_jobs", "/reactor_disk/upload_read_bytes",
    "/transport/peers_tcp_now", "/transport/peers_utp_now", "/transport/accepts_inbound",
    "/transport/accepts_outbound", "/transport/utp_buffered_bytes_now",
    "/transport/utp_buffered_bytes_peak", "/transport/dials_tcp_ok", "/transport/dials_tcp_err",
    "/transport/dials_tcp_timeout", "/transport/dials_utp_ok", "/transport/dials_utp_err",
    "/transport/dials_utp_timeout", "/transport/disconnects_redundant_seed",
    "/transport/disconnects_limit_refusal", "/transport/disconnects_eviction",
    "/transport/disconnects_metadata_reset", "/transport/retries_after_redundant_seed",
    "/swarm/dup_completed_block_bytes", "/swarm/late_unrequested_block_bytes",
    "/swarm/upload_queue_depth_now", "/swarm/upload_queue_depth_peak",
    "/swarm/upload_credit_capped", "/swarm/upload_blocks_served", "/swarm/unchoked_peers_now",
    "/swarm/block_requests_sent", "/swarm/block_requests_cancelled",
    "/swarm/block_requests_timed_out", "/swarm/peer_snubs", "/discovery/dht_effective_running",
    "/discovery/dht_stored_peers", "/discovery/dht_krpc_errors", "/discovery/dht_send_drops",
    "/discovery/blocklist_reload_err", "/discovery/tracker_udp_connect_coalesced",
    "/discovery/dht_inbound_queries", "/discovery/dht_inbound_rate_limit_drops",
    "/discovery/dht_outbound_queries", "/discovery/dht_outbound_timeouts",
    "/discovery/dht_outbound_rate_limit_drops", "/network_privacy/vpn_strict_setting_locks",
    "/network_privacy/dns_neg_hits", "/network_privacy/dns_err_degraded",
    "/network_privacy/tracker_err_degraded", "/network_privacy/http_pool_retry_ok",
    "/network_privacy/http_pool_https_hits", "/network_privacy/http_pool_https_misses",
    "/rpc/rpc_healthcheck_probes",
];

fn render(profile: PrivacyProfile, build_commit: &'static str) -> String {
    let meta = MetaSnapshot {
        privacy_profile: profile,
        build_commit,
        ..MetaSnapshot::default()
    };
    to_json(
        &Telemetry::default(),
        &meta,
        &RpcTelemetrySnapshot::default(),
    )
}

#[test]
fn push_u64_formats_decimals() {
    for v in [0, 7, 10, 12345, u64::MAX] {
        let mut s = String::new();
        push_u64(&mut s, v);
        assert_eq!(s, v.to_string());
    }
}

#[test]
fn valid_json_with_all_sections_keys_and_array_lengths() -> TestResult {
    for (profile, tag) in [
        (PrivacyProfile::UpstreamCompat, "upstream_compat"),
        (PrivacyProfile::VpnStrict, "vpn_strict"),
        (PrivacyProfile::VpnNetns, "vpn_netns"),
    ] {
        let v = parse(render(profile, "faacada61234567890").as_bytes())?;
        for s in SECTIONS {
            assert!(v.get(s).and_then(Value::as_object).is_some(), "{s}");
        }
        let len = |p: &str| v.pointer(p).and_then(Value::as_array).map(Vec::len);
        assert_eq!(
            v.pointer("/meta/schema_version").and_then(Value::as_u64),
            Some(2)
        );
        assert_eq!(
            v.pointer("/meta/privacy_profile").and_then(Value::as_str),
            Some(tag)
        );
        assert_eq!(
            v.pointer("/meta/build_commit").and_then(Value::as_str),
            Some("faacada61234")
        );
        for (ptr, want) in [
            ("/process/rss_kib_48h_min", 48),
            ("/process/rss_kib_48h_max", 48),
            ("/transport/peer_disconnects_by_reason", 8),
            ("/discovery/dht_queries_by_kind", 4),
            ("/discovery/tracker_outcomes_by_reason", 12),
            ("/discovery/tracker_udp_outcomes_by_reason", 12),
            ("/discovery/tracker_udp_timeouts_by_phase", 3),
            ("/discovery/webseed_errors_by_reason", 5),
            ("/discovery/tracker_latency_ok_ms_buckets", 6),
            ("/discovery/tracker_latency_timeout_ms_buckets", 6),
            ("/network_privacy/http_pool_idle_age_ms_buckets", 6),
            ("/reactor_disk/slow_handlers_by_kind", 10),
            ("/swarm/strikes_by_reason", 3),
            ("/swarm/corrupt_bytes_by_source", 3),
            ("/swarm/piece_hash_fail_by_source", 3),
            ("/discovery/tracker_latency_gt500_buckets", 4),
            ("/rpc/by_method", 24),
            ("/rpc/http_status", 10),
        ] {
            assert_eq!(len(ptr), Some(want), "{ptr}");
        }
        assert!(v.pointer("/process/rss_hour").is_none());
        assert!(v.pointer("/process/rss_kib_24h").is_none());
        for ptr in REQUIRED_PTRS {
            assert!(v.pointer(ptr).is_some(), "missing {ptr}");
        }
    }
    Ok(())
}

#[test]
fn additive_fields_serialize_nonzero_values() -> TestResult {
    let mut t = Telemetry::default();
    t.process.io_bytes_available = true;
    t.process.rss_ring_hour = 497_123;
    t.process.logical_disk_read_bytes = 11;
    t.process.logical_disk_write_bytes = 22;
    t.reactor_disk.upload_read_jobs = 3;
    t.reactor_disk.upload_read_bytes = 49_152;
    t.reactor_disk.piece_hash_read_bytes = 65_536;
    t.transport.accepts_inbound = 4;
    t.transport.accepts_outbound = 5;
    t.transport.disconnects_redundant_seed = 6;
    t.transport.disconnects_limit_refusal = 7;
    t.transport.disconnects_eviction = 8;
    t.transport.disconnects_metadata_reset = 9;
    t.transport.retries_after_redundant_seed = 10;
    t.swarm.dup_completed_block_bytes = 16_384;
    t.swarm.late_unrequested_block_bytes = 32_768;
    t.discovery.dht_effective_running = true;
    t.discovery.dht_stored_peers = 12;
    t.discovery.dht_queries_by_kind = [1, 2, 3, 4];
    t.discovery.dht_krpc_errors = 13;
    t.discovery.dht_send_drops = 14;
    t.discovery.tracker_outcomes_by_reason = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    t.transport.repeat_retries_after_redundant_seed = 16;
    t.transport.utp_rto_events = 17;
    t.transport.utp_mtu_probe_failures = 18;
    t.reactor_disk.handler_wall_max_ms = 19;
    t.reactor_disk.disk_worker_failures = 20;
    t.discovery.tracker_latency_gt500_buckets = [10, 20, 30, 40];
    t.process.vm_data_kib_now = 21;
    t.process.vm_size_kib_now = 22;
    t.process.smaps_pss_kib_now = 43;
    t.process.smaps_pss_anon_kib_now = 44;
    t.process.smaps_private_dirty_kib_now = 45;
    t.process.smaps_shared_clean_kib_now = 46;
    t.process.mem_metainfo_bytes = 23;
    t.process.mem_torrent_buffers_bytes = 24;
    t.process.mem_torrent_resume_bytes = 47;
    t.process.mem_block_pool_bytes = 37;
    t.process.mem_peer_buffers_bytes = 38;
    t.process.mem_peer_mgr_bytes = 39;
    t.process.mem_utp_bytes = 48;
    t.process.mem_work_queues_bytes = 49;
    t.process.mem_blocklist_bytes = 40;
    t.reactor_disk.reactor_wakeups = 41;
    t.reactor_disk.reactor_empty_wakeups = 42;
    t.discovery.tracker_udp_connect_coalesced = 25;
    t.discovery.dht_inbound_queries = 26;
    t.discovery.dht_inbound_rate_limit_drops = 27;
    t.discovery.dht_outbound_queries = 28;
    t.discovery.dht_outbound_timeouts = 29;
    t.discovery.dht_outbound_rate_limit_drops = 30;
    t.discovery.webseed_errors_by_reason = [1, 2, 3, 4, 5];
    t.discovery.tracker_latency_ok_ms_buckets = [2, 4, 6, 8, 10, 12];
    t.discovery.tracker_latency_timeout_ms_buckets = [3, 6, 9, 12, 15, 18];
    t.network_privacy.dns_neg_hits = 31;
    t.network_privacy.dns_err_degraded = 32;
    t.network_privacy.tracker_err_degraded = 33;
    t.network_privacy.http_pool_retry_ok = 34;
    t.network_privacy.http_pool_https_hits = 35;
    t.network_privacy.http_pool_https_misses = 36;
    t.network_privacy.http_pool_idle_age_ms_buckets = [5, 10, 15, 20, 25, 30];
    let rpc = RpcTelemetrySnapshot {
        rpc_healthcheck_probes: 15,
        ..RpcTelemetrySnapshot::default()
    };
    let meta = MetaSnapshot {
        torrents_errored: 3,
        torrents_errored_tracker: 2,
        torrents_errored_local: 1,
        ..MetaSnapshot::default()
    };
    let v = parse(to_json(&t, &meta, &rpc).as_bytes())?;
    for (ptr, want) in [
        ("/meta/torrents_errored", 3u64),
        ("/meta/torrents_errored_tracker", 2),
        ("/meta/torrents_errored_local", 1),
        ("/process/io_bytes_available", 1u64),
        ("/process/rss_ring_hour", 497_123),
        ("/process/logical_disk_read_bytes", 11),
        ("/process/logical_disk_write_bytes", 22),
        ("/reactor_disk/upload_read_jobs", 3),
        ("/reactor_disk/upload_read_bytes", 49_152),
        ("/reactor_disk/piece_hash_read_bytes", 65_536),
        ("/transport/accepts_inbound", 4),
        ("/transport/accepts_outbound", 5),
        ("/transport/disconnects_redundant_seed", 6),
        ("/transport/disconnects_limit_refusal", 7),
        ("/transport/disconnects_eviction", 8),
        ("/transport/disconnects_metadata_reset", 9),
        ("/transport/retries_after_redundant_seed", 10),
        ("/swarm/dup_completed_block_bytes", 16_384),
        ("/swarm/late_unrequested_block_bytes", 32_768),
        ("/discovery/dht_effective_running", 1),
        ("/discovery/dht_stored_peers", 12),
        ("/discovery/dht_krpc_errors", 13),
        ("/discovery/dht_send_drops", 14),
        ("/rpc/rpc_healthcheck_probes", 15),
        ("/transport/repeat_retries_after_redundant_seed", 16),
        ("/transport/utp_rto_events", 17),
        ("/transport/utp_mtu_probe_failures", 18),
        ("/reactor_disk/handler_wall_max_ms", 19),
        ("/reactor_disk/disk_worker_failures", 20),
        ("/process/vm_data_kib_now", 21),
        ("/process/vm_size_kib_now", 22),
        ("/process/smaps_pss_kib_now", 43),
        ("/process/smaps_pss_anon_kib_now", 44),
        ("/process/smaps_private_dirty_kib_now", 45),
        ("/process/smaps_shared_clean_kib_now", 46),
        ("/process/mem_metainfo_bytes", 23),
        ("/process/mem_torrent_buffers_bytes", 24),
        ("/process/mem_torrent_resume_bytes", 47),
        ("/process/mem_block_pool_bytes", 37),
        ("/process/mem_peer_buffers_bytes", 38),
        ("/process/mem_peer_mgr_bytes", 39),
        ("/process/mem_utp_bytes", 48),
        ("/process/mem_work_queues_bytes", 49),
        ("/process/mem_blocklist_bytes", 40),
        ("/reactor_disk/reactor_wakeups", 41),
        ("/reactor_disk/reactor_empty_wakeups", 42),
        ("/discovery/tracker_udp_connect_coalesced", 25),
        ("/discovery/dht_inbound_queries", 26),
        ("/discovery/dht_inbound_rate_limit_drops", 27),
        ("/discovery/dht_outbound_queries", 28),
        ("/discovery/dht_outbound_timeouts", 29),
        ("/discovery/dht_outbound_rate_limit_drops", 30),
        ("/network_privacy/dns_neg_hits", 31),
        ("/network_privacy/dns_err_degraded", 32),
        ("/network_privacy/tracker_err_degraded", 33),
        ("/network_privacy/http_pool_retry_ok", 34),
        ("/network_privacy/http_pool_https_hits", 35),
        ("/network_privacy/http_pool_https_misses", 36),
    ] {
        assert_eq!(v.pointer(ptr).and_then(Value::as_u64), Some(want), "{ptr}");
    }
    for (ptr, want) in [
        ("/discovery/dht_queries_by_kind/3", 4),
        ("/discovery/tracker_outcomes_by_reason/8", 9),
        ("/discovery/tracker_latency_gt500_buckets/3", 40),
        ("/discovery/webseed_errors_by_reason/4", 5),
        ("/discovery/tracker_latency_ok_ms_buckets/5", 12),
        ("/discovery/tracker_latency_timeout_ms_buckets/5", 18),
        ("/network_privacy/http_pool_idle_age_ms_buckets/5", 30),
    ] {
        assert_eq!(v.pointer(ptr).and_then(Value::as_u64), Some(want), "{ptr}");
    }
    Ok(())
}

#[test]
fn leaves_are_integers_or_sanitized_meta_tags() -> TestResult {
    let v = parse(render(PrivacyProfile::VpnStrict, "bad\"commit").as_bytes())?;
    assert_eq!(
        v.pointer("/meta/build_commit").and_then(Value::as_str),
        Some("unknown")
    );
    let upper = parse(render(PrivacyProfile::VpnStrict, "DEADBEEF01234567").as_bytes())?;
    assert_eq!(
        upper.pointer("/meta/build_commit").and_then(Value::as_str),
        Some("unknown")
    );
    let root = v.as_object().ok_or("root")?;
    assert_eq!(root.len(), 8);
    for (section, body) in root {
        for (name, leaf) in body.as_object().ok_or("section")? {
            let ok = match leaf {
                Value::Number(n) => n.is_u64(),
                Value::Array(items) => items.iter().all(Value::is_u64),
                Value::String(s) => {
                    (section == "meta"
                        && name == "privacy_profile"
                        && matches!(s.as_str(), "upstream_compat" | "vpn_strict" | "vpn_netns"))
                        || (section == "meta"
                            && name == "build_commit"
                            && (s == "unknown"
                                || ((7..=12).contains(&s.len())
                                    && s.bytes().all(|b| {
                                        b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
                                    }))))
                }
                _ => false,
            };
            assert!(ok, "{section}.{name}");
        }
    }
    Ok(())
}
