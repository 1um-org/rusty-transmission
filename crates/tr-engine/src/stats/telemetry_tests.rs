//! Unit tests for telemetry buckets, 48-hour RSS ring, and contract defaults.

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
fn ring_48h_tracks_min_max_and_wraps() {
    let mut t = Telemetry::default();
    let base = 100 * HOUR_S;
    t.record_proc_sample(
        ProcSample {
            rss_kib: 10,
            rss_anon_kib: 8,
            rss_file_kib: 2,
            vm_hwm_kib: 12,
            vm_swap_kib: 1,
            ctxt_switches_voluntary: 100,
            ctxt_switches_nonvoluntary: 5,
            io_bytes_available: true,
            io_read_bytes: 4096,
            io_write_bytes: 8192,
            ..ProcSample::default()
        },
        base,
    );
    assert!(t.process.io_bytes_available);
    assert_eq!(t.process.rss_ring_hour, 100);
    t.record_proc_sample(
        ProcSample {
            rss_kib: 30,
            rss_anon_kib: 25,
            rss_file_kib: 5,
            vm_hwm_kib: 35,
            vm_swap_kib: 0,
            ctxt_switches_voluntary: 150,
            ctxt_switches_nonvoluntary: 9,
            io_bytes_available: false,
            io_read_bytes: 0,
            io_write_bytes: 0,
            ..ProcSample::default()
        },
        base + 5,
    );
    assert!(!t.process.io_bytes_available);
    t.record_proc_sample(rss(20), base + 10);
    // A zero RSS sample within the same hour must not clobber the recorded min.
    t.record_proc_sample(rss(0), base + 15);
    let p = &t.process;
    assert_eq!(p.rss_kib_start, 10);
    assert_eq!(p.rss_kib_peak, 30);
    assert_eq!(p.rss_kib_now, 0);
    assert_eq!(p.rss_anon_kib_peak, 25);
    assert_eq!(p.vm_hwm_kib, 35);
    let idx = usize::try_from(100 % 48).unwrap_or(0);
    assert_eq!(p.rss_kib_48h_min.get(idx), Some(&10));
    assert_eq!(p.rss_kib_48h_max.get(idx), Some(&30));

    t.record_proc_sample(rss(5), base + HOUR_S);
    assert_eq!(t.process.rss_ring_hour, 101);
    assert_eq!(t.process.rss_kib_48h_min.get(idx + 1), Some(&5));
    assert_eq!(t.process.rss_kib_48h_max.get(idx + 1), Some(&5));

    // 48 hours later the same slot is reset while the 47h-old neighbor stays intact.
    t.record_proc_sample(rss(7), base + 48 * HOUR_S);
    assert_eq!(t.process.rss_ring_hour, 148);
    assert_eq!(t.process.rss_kib_48h_min.get(idx), Some(&7));
    assert_eq!(t.process.rss_kib_48h_max.get(idx), Some(&7));
    assert_eq!(t.process.rss_kib_48h_min.get(idx + 1), Some(&5));
    assert_eq!(t.process.rss_kib_48h_max.get(idx + 1), Some(&5));
    // One more hour expires the neighbor (now 48h old) as well.
    t.record_proc_sample(rss(11), base + 49 * HOUR_S);
    assert_eq!(t.process.rss_ring_hour, 149);
    assert_eq!(t.process.rss_kib_48h_min.get(idx + 1), Some(&11));
    assert_eq!(t.process.rss_kib_48h_max.get(idx + 1), Some(&11));
}

#[test]
fn ring_48h_multi_hour_jump_clears_skipped_slots() {
    let mut t = Telemetry::default();
    let base = 96 * HOUR_S;
    t.record_proc_sample(rss(9), base);
    t.record_proc_sample(rss(4), base + 3 * HOUR_S);
    assert_eq!(t.process.rss_ring_hour, 99);
    assert_eq!(t.process.rss_kib_48h_min.first(), Some(&9));
    assert_eq!(t.process.rss_kib_48h_max.first(), Some(&9));
    assert_eq!(t.process.rss_kib_48h_min.get(3), Some(&4));
    assert_eq!(t.process.rss_kib_48h_max.get(3), Some(&4));
    t.record_proc_sample(rss(1), base + 100 * HOUR_S);
    assert_eq!(t.process.rss_ring_hour, 196);
    let live_min = t
        .process
        .rss_kib_48h_min
        .iter()
        .filter(|v| **v != 0)
        .count();
    let live_max = t
        .process
        .rss_kib_48h_max
        .iter()
        .filter(|v| **v != 0)
        .count();
    assert_eq!((live_min, live_max), (1, 1));
}

#[test]
fn ring_48h_clock_regression_does_not_corrupt_ring() {
    let mut t = Telemetry::default();
    let base = 100 * HOUR_S;
    t.record_proc_sample(rss(50), base);
    t.record_proc_sample(rss(25), base - 2 * HOUR_S);
    let idx = usize::try_from(100 % 48).unwrap_or(0);
    let earlier = usize::try_from(98 % 48).unwrap_or(0);
    assert_eq!(t.process.rss_hour, 100);
    assert_eq!(t.process.rss_ring_hour, 100);
    assert_eq!(t.process.rss_kib_48h_min.get(idx), Some(&50));
    assert_eq!(t.process.rss_kib_48h_max.get(idx), Some(&50));
    assert_eq!(t.process.rss_kib_48h_min.get(earlier), Some(&0));
    assert_eq!(t.process.rss_kib_48h_max.get(earlier), Some(&0));
    assert_eq!(t.process.rss_kib_now, 25);
}

#[test]
fn build_commit_sanitization_rejects_invalid_and_truncates() {
    assert_eq!(sanitize_build_commit(None), "unknown");
    assert_eq!(sanitize_build_commit(Some("")), "unknown");
    assert_eq!(sanitize_build_commit(Some("unknown")), "unknown");
    assert_eq!(sanitize_build_commit(Some("abcdef")), "unknown");
    assert_eq!(sanitize_build_commit(Some("abcdef0")), "abcdef0");
    assert_eq!(
        sanitize_build_commit(Some("faacada61234567890abcdef")),
        "faacada61234"
    );
    assert_eq!(
        sanitize_build_commit(Some("  deadbeef01234567\n")),
        "deadbeef0123"
    );
    assert_eq!(sanitize_build_commit(Some("DEADBEEF01234567")), "unknown");
    assert_eq!(sanitize_build_commit(Some("faacada6ABCD")), "unknown");
    assert_eq!(sanitize_build_commit(Some("faacada6-dirty")), "unknown");
    assert_eq!(sanitize_build_commit(Some("faacada6\"injected")), "unknown");
    let live = build_commit();
    assert!(
        live == "unknown"
            || ((7..=12).contains(&live.len())
                && live
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
    );
}

#[test]
fn additive_defaults_and_disconnect_slots_are_preserved() {
    let t = Telemetry::default();
    let rpc = RpcTelemetrySnapshot::default();
    assert!(!t.process.io_bytes_available && t.process.rss_ring_hour == 0);
    assert_eq!(
        (
            t.process.logical_disk_read_bytes,
            t.process.logical_disk_write_bytes
        ),
        (0, 0)
    );
    assert!(!t.discovery.dht_effective_running && t.discovery.dht_stored_peers == 0);
    assert_eq!(t.discovery.dht_queries_by_kind, [0; 4]);
    assert_eq!(
        (t.discovery.dht_krpc_errors, t.discovery.dht_send_drops),
        (0, 0)
    );
    assert_eq!(t.discovery.tracker_outcomes_by_reason, [0; 12]);
    assert_eq!(t.discovery.tracker_latency_gt500_buckets, [0; 4]);
    assert_eq!(t.transport.peer_disconnects_by_reason.len(), 8);
    assert_eq!(DisconnectReason::StopOrShutdown.index(), 7);
    assert_eq!(
        (
            t.transport.disconnects_redundant_seed,
            t.transport.disconnects_limit_refusal,
            t.transport.disconnects_eviction,
            t.transport.disconnects_metadata_reset,
            t.transport.retries_after_redundant_seed,
            t.transport.accepts_inbound,
            t.transport.accepts_outbound,
        ),
        (0, 0, 0, 0, 0, 0, 0)
    );
    assert_eq!(
        (
            t.swarm.dup_completed_block_bytes,
            t.swarm.late_unrequested_block_bytes,
            t.reactor_disk.upload_read_jobs,
            t.reactor_disk.upload_read_bytes,
            rpc.rpc_healthcheck_probes,
        ),
        (0, 0, 0, 0, 0)
    );
}

#[test]
fn telemetry_is_fixed_and_small() {
    assert!(size_of::<Telemetry>() <= 4096);
}
