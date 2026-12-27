use super::*;

#[test]
fn from_error_round_trips_and_ignores_other_privacy_blocks() {
    let mut c = NetCounters::default();
    for reason in SsrfBlockReason::ALL {
        assert_eq!(
            SsrfBlockReason::from_error(&reason.into_error()),
            Some(reason)
        );
        c.ssrf_watch(&reason.into_error());
    }
    for msg in [
        "IPv6 is disabled",
        "port testing is disabled",
        "setting is locked",
    ] {
        c.ssrf_watch(&EngineError::PrivacyBlocked(msg.into()));
    }
    assert_eq!(c.ssrf_blocks_by_reason, [1, 1, 1, 1, 1, 1, 1, 0]);
    assert!(SsrfBlockReason::from_error(&EngineError::ConfigCorrupt).is_none());
}

#[test]
fn counters_take_and_reset() {
    let mut c = NetCounters::default();
    c.dns(true, true);
    c.dns(false, true);
    c.dns(false, false);
    c.pool(true);
    c.pool(false);
    c.pool_stale();
    c.proxy(true);
    c.proxy(false);
    c.vpn_rollback();
    c.vpn_setting_watch(&EngineError::PrivacyBlocked(
        "session setting x is locked".into(),
    ));
    c.vpn_setting_watch(&EngineError::PrivacyBlocked("other".into()));
    let t = c.take_telemetry();
    assert_eq!((t.dns_hits, t.dns_misses, t.dns_err), (1, 1, 1));
    assert_eq!(
        (t.http_pool_hits, t.http_pool_misses, t.http_pool_stale),
        (1, 1, 1)
    );
    assert_eq!((t.proxy_connect_ok, t.proxy_connect_err), (1, 1));
    assert_eq!(
        (t.vpn_strict_rebind_rollbacks, t.vpn_strict_setting_locks),
        (1, 1)
    );
    assert_eq!(c.dns_hits, 0);
    assert!(!c.degraded_window);
}

#[test]
fn new_counters_merge_take_and_respect_degraded_window() {
    let mut a = NetCounters::default();
    a.set_degraded_window(true);
    a.dns(false, false);
    a.dns_neg_hit();
    a.tracker_err();
    a.pool_for(true, true);
    a.pool_for(true, false);
    a.pool_retry_ok();
    for ms in [0, 1_500, 10_000, 20_000, 45_000, 75_000] {
        a.pool_idle_age(Duration::from_millis(ms));
    }

    let mut b = NetCounters::default();
    b.dns(false, false);
    b.tracker_err();
    assert_eq!((b.dns_err_degraded, b.tracker_err_degraded), (0, 0));

    b.merge(&a);
    assert!(b.degraded_window);
    assert_eq!(
        (
            b.dns_err,
            b.dns_neg_hits,
            b.dns_err_degraded,
            b.tracker_err_degraded
        ),
        (2, 1, 1, 1)
    );
    assert_eq!(
        (
            b.http_pool_hits,
            b.http_pool_misses,
            b.http_pool_https_hits,
            b.http_pool_https_misses,
            b.http_pool_retry_ok
        ),
        (1, 1, 1, 1, 1)
    );
    assert_eq!(b.http_pool_idle_age_ms_buckets, [1, 1, 1, 1, 1, 1]);

    let drained = b.take_telemetry();
    assert!(drained.degraded_window);
    assert_eq!(drained.http_pool_idle_age_ms_buckets, [1, 1, 1, 1, 1, 1]);
    assert!(!b.degraded_window);
    assert_eq!(b.dns_err_degraded, 0);
    assert_eq!(b.http_pool_idle_age_ms_buckets, [0; 6]);
}
