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
            Some(1)
        );
        assert_eq!(
            v.pointer("/meta/privacy_profile").and_then(Value::as_str),
            Some(tag)
        );
        assert_eq!(
            v.pointer("/meta/build_commit").and_then(Value::as_str),
            Some("faacada61234")
        );
        assert_eq!(len("/process/rss_kib_48h_min"), Some(48));
        assert_eq!(len("/process/rss_kib_48h_max"), Some(48));
        assert_eq!(len("/transport/peer_disconnects_by_reason"), Some(8));
        assert_eq!(len("/rpc/by_method"), Some(24));
        assert_eq!(len("/rpc/http_status"), Some(10));
        assert!(v.pointer("/process/rss_hour").is_none());
        assert!(v.pointer("/process/rss_kib_24h").is_none());
        for ptr in [
            "/meta/boot_unix_s",
            "/meta/cfg_peer_limit_global",
            "/meta/cfg_peer_limit_per_torrent",
            "/meta/cfg_cache_size_mib",
            "/meta/cfg_upload_slots_per_torrent",
            "/meta/cfg_encryption_mode",
            "/meta/cfg_utp_enabled",
            "/meta/cfg_dht_enabled",
            "/process/rss_anon_kib_now",
            "/process/rss_anon_kib_peak",
            "/process/rss_file_kib_now",
            "/process/vm_hwm_kib",
            "/process/vm_swap_kib_now",
            "/process/ctxt_switches_voluntary",
            "/process/ctxt_switches_nonvoluntary",
            "/process/io_read_bytes",
            "/process/io_write_bytes",
            "/reactor_disk/reactor_busy_ms",
            "/reactor_disk/block_cache_bytes_now",
            "/reactor_disk/block_cache_bytes_peak",
            "/reactor_disk/block_cache_hits",
            "/reactor_disk/block_cache_misses",
            "/reactor_disk/block_cache_evictions",
            "/reactor_disk/block_pool_spare_bytes",
            "/transport/peers_tcp_now",
            "/transport/peers_utp_now",
            "/transport/utp_inflight_bytes_now",
            "/transport/utp_inflight_bytes_peak",
            "/transport/dials_tcp_ok",
            "/transport/dials_tcp_err",
            "/transport/dials_tcp_timeout",
            "/transport/dials_utp_ok",
            "/transport/dials_utp_err",
            "/transport/dials_utp_timeout",
            "/swarm/upload_queue_depth_now",
            "/swarm/upload_queue_depth_peak",
            "/swarm/upload_credit_capped",
            "/swarm/upload_blocks_served",
            "/swarm/unchoked_peers_now",
            "/swarm/block_requests_sent",
            "/swarm/block_requests_cancelled",
            "/swarm/block_requests_timed_out",
            "/swarm/peer_snubs",
            "/discovery/blocklist_reload_err",
            "/network_privacy/vpn_strict_setting_locks",
        ] {
            assert!(v.pointer(ptr).is_some(), "missing {ptr}");
        }
    }
    Ok(())
}

#[test]
fn leaves_are_integers_or_sanitized_meta_tags() -> TestResult {
    // Even unsafe or uppercase build_commit values sanitize to "unknown" before emission.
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
