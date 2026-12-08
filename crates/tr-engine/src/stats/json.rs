use super::telemetry::{MetaSnapshot, RpcTelemetrySnapshot, TELEMETRY_SCHEMA_VERSION, Telemetry};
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
    ($out:ident, $name:literal, $src:expr; num: $($n:ident),*; arr: $($a:ident),*;) => {
        write_section(
            &mut $out,
            $name,
            &[$(stringify!($n)),*],
            &[$($src.$n),*],
            &[$((stringify!($a), $src.$a.as_slice())),*],
        );
    };
}

pub fn to_json(telemetry: &Telemetry, meta: &MetaSnapshot, rpc: &RpcTelemetrySnapshot) -> String {
    let mut out = String::with_capacity(4096);
    out.push_str("{\"meta\":{\"schema_version\":");
    push_u64(&mut out, u64::from(TELEMETRY_SCHEMA_VERSION));
    out.push_str(",\"privacy_profile\":");
    out.push_str(match meta.privacy_profile {
        PrivacyProfile::UpstreamCompat => "\"upstream_compat\"",
        PrivacyProfile::VpnStrict => "\"vpn_strict\"",
    });
    let mut first = false;
    write_nums(
        &mut out,
        &mut first,
        &[
            "uptime_s",
            "captured_unix_s",
            "torrents_active",
            "torrents_paused",
            "torrents_seeding",
            "torrents_downloading",
            "torrents_errored",
            "torrents_total",
        ],
        &[
            meta.uptime_s,
            meta.captured_unix_s,
            meta.torrents_active,
            meta.torrents_paused,
            meta.torrents_seeding,
            meta.torrents_downloading,
            meta.torrents_errored,
            meta.torrents_total,
        ],
    );
    out.push_str("},");
    section!(out, "process", telemetry.process;
        num: rss_kib_start, rss_kib_now, rss_kib_peak, fds_now, fds_peak, fds_limit_soft,
            threads_now, threads_peak, cpu_user_ticks, cpu_sys_ticks, open_files_now,
            open_files_peak, open_files_hits, open_files_misses, open_files_evict_idle,
            open_files_evict_cap;
        arr: rss_kib_24h;
    );
    section!(out, "reactor_disk", telemetry.reactor_disk;
        num: tick_lag_max_ms, disk_queue_depth_now, disk_queue_depth_peak,
            disk_pool_full_rejects, disk_pool_throttled_trips, disk_pool_throttled_ms,
            disk_dropped_skips, verify_enqueued, verify_completed, verify_cancelled,
            verify_superseded, verify_bytes_hashed, tamper_detected, persist_save_failures,
            sync_failures_total, preserve_resume_enters, preserve_resume_clears,
            preserve_resume_skips, hook_runs, hook_timeouts, hook_nonzero;
        arr: tick_lag_ms_buckets, disk_jobs_by_kind, disk_wait_ms_buckets, disk_run_ms_buckets,
            io_faults_by_kind;
    );
    section!(out, "transport", telemetry.transport;
        num: peers_now, peers_peak, accepts_tcp, accepts_utp, utp_to_tcp_fallbacks,
            mse_to_plain_fallbacks, mse_plain, mse_rc4, mse_failed, utp_rto, utp_fast_resend,
            utp_mtu_probes, utp_sack, utp_burst_cap_hits, utp_rx_drops, utp_malformed_closes;
        arr: peers_by_source;
    );
    section!(out, "swarm", telemetry.swarm;
        num: downloaded_bytes, uploaded_bytes, corrupt_bytes, dup_block_bytes, endgame_blocks,
            piece_hash_ok, piece_hash_fail, strikes_issued, strikes_map_full_drops,
            peers_banned, speed_down_peak_bps, speed_up_peak_bps;
        arr: ;
    );
    section!(out, "discovery", telemetry.discovery;
        num: tracker_http_ok, tracker_http_err, tracker_udp_ok, tracker_udp_err, dht_nodes_now,
            dht_queries_sent, dht_queries_ok, dht_queries_timeout, dht_rate_limit_drops,
            dht_peers_found, pex_peers, lpd_peers, webseed_ok, webseed_err, webseed_backoffs,
            webseed_bytes, portmap_upnp_ok, portmap_upnp_err, portmap_natpmp_ok,
            portmap_natpmp_err, blocklist_rules, blocklist_hits, blocklist_reload_ok,
            blocklist_reload_err;
        arr: tracker_latency_ms_buckets;
    );
    section!(out, "network_privacy", telemetry.network_privacy;
        num: dns_hits, dns_misses, dns_err, http_pool_hits, http_pool_misses, http_pool_stale,
            proxy_connect_ok, proxy_connect_err, vpn_strict_rebind_rollbacks,
            vpn_strict_setting_locks;
        arr: ssrf_blocks_by_reason;
    );
    section!(out, "rpc", rpc;
        num: requests_total, batches_total, abf_blocks, watchdir_added, watchdir_errors;
        arr: by_method, http_status, latency_ms_buckets;
    );
    out.pop();
    out.push('}');
    out
}

#[cfg(test)]
mod tests {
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

    fn render(profile: PrivacyProfile) -> String {
        let meta = MetaSnapshot {
            privacy_profile: profile,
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
    fn valid_json_with_all_sections_and_profiles() -> TestResult {
        for (profile, tag) in [
            (PrivacyProfile::UpstreamCompat, "upstream_compat"),
            (PrivacyProfile::VpnStrict, "vpn_strict"),
        ] {
            let v = parse(render(profile).as_bytes())?;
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
            assert_eq!(len("/process/rss_kib_24h"), Some(24));
            assert_eq!(len("/rpc/by_method"), Some(24));
            assert_eq!(len("/rpc/http_status"), Some(10));
            assert!(v.pointer("/process/rss_hour").is_none());
            assert!(v.pointer("/discovery/blocklist_reload_err").is_some());
            assert!(
                v.pointer("/network_privacy/vpn_strict_setting_locks")
                    .is_some()
            );
        }
        Ok(())
    }

    #[test]
    fn leaves_are_integers_or_profile_tags() -> TestResult {
        let v = parse(render(PrivacyProfile::VpnStrict).as_bytes())?;
        let root = v.as_object().ok_or("root")?;
        assert_eq!(root.len(), 8);
        for (section, body) in root {
            for (name, leaf) in body.as_object().ok_or("section")? {
                let ok = match leaf {
                    Value::Number(n) => n.is_u64(),
                    Value::Array(items) => items.iter().all(Value::is_u64),
                    Value::String(s) => {
                        name == "privacy_profile" && (s == "upstream_compat" || s == "vpn_strict")
                    }
                    _ => false,
                };
                assert!(ok, "{section}.{name}");
            }
        }
        Ok(())
    }
}
