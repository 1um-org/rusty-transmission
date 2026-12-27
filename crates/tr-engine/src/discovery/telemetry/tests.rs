use super::*;

#[test]
fn counts_drain_and_reset() {
    let mut c = DiscoveryCounters::default();
    for (u, ok, ms) in [(false, true, 3), (false, false, 900)] {
        c.tracker(u, ok, ms);
    }
    for (u, ok, ms) in [(true, true, 0), (true, false, 40)] {
        c.tracker(u, ok, ms);
    }
    c.pex_peers(2);
    c.lpd_peers(1);
    c.webseed(true, 100);
    c.webseed(false, 0);
    c.webseed_backoff();
    for (u, ok) in [(true, true), (true, false), (false, true), (false, false)] {
        c.portmap(u, ok);
    }
    c.blocklist_hit();
    c.blocklist_reload(true);
    c.blocklist_reload(false);
    c.http_outcome(true, &Ok(vec![0; 4]));
    let blocked = crate::net::telemetry::SsrfBlockReason::PrivateAddress.into_error();
    c.http_outcome(true, &Err(blocked));
    let v6_off = EngineError::PrivacyBlocked("IPv6 is disabled".into());
    c.http_outcome(false, &Err(v6_off));
    c.net.dns(true, true);
    c.net.set_degraded_window(true);
    c.net.dns_neg_hit();
    c.net.dns(false, false);
    c.net.tracker_err();
    c.net.pool_for(true, true);
    c.net.pool_for(true, false);
    c.net.pool_retry_ok();
    c.net.pool_idle_age(std::time::Duration::from_millis(2_000));
    c.set_blocklist_rules(9);
    c.tracker_outcome(true, TrackerOutcomeReason::Ok, Some(15));
    c.tracker_outcome(true, TrackerOutcomeReason::Timeout, Some(3_500));
    c.tracker_outcome(false, TrackerOutcomeReason::Http5xx, Some(200));
    c.note_udp_connect_coalesced(4);
    assert_eq!(c.tracker_latency_ok_ms_buckets(), &[1, 1, 1, 0, 0, 0]);
    assert_eq!(c.tracker_latency_timeout_ms_buckets(), &[0, 0, 0, 0, 0, 1]);
    assert_eq!(c.udp_connect_coalesced(), 4);
    let mut t = Telemetry::default();
    c.drain_telemetry(&mut t);
    let d = &t.discovery;
    assert_eq!((d.tracker_http_ok, d.tracker_http_err), (1, 2));
    assert_eq!((d.tracker_udp_ok, d.tracker_udp_err), (2, 2));
    assert_eq!(d.tracker_udp_connect_coalesced, 4);
    assert_eq!(d.tracker_latency_ms_buckets, [1, 1, 1, 1, 1, 2]);
    assert_eq!(d.tracker_latency_ok_ms_buckets, [1, 1, 1, 0, 0, 0]);
    assert_eq!(d.tracker_latency_timeout_ms_buckets, [0, 0, 0, 0, 0, 1]);
    assert_eq!(
        d.tracker_outcomes_by_reason,
        [3, 0, 0, 0, 1, 0, 1, 0, 0, 0, 2, 0]
    );
    assert_eq!(d.tracker_latency_gt500_buckets, [1, 0, 1, 0]);
    assert_eq!((d.pex_peers, d.lpd_peers), (2, 1));
    assert_eq!((d.webseed_ok, d.webseed_err), (2, 2));
    assert_eq!((d.webseed_backoffs, d.webseed_bytes), (1, 100));
    assert_eq!(t.network_privacy.ssrf_blocks_by_reason.get(5), Some(&1));
    assert_eq!(t.network_privacy.dns_hits, 1);
    assert_eq!(
        (
            t.network_privacy.dns_neg_hits,
            t.network_privacy.dns_err_degraded,
            t.network_privacy.tracker_err_degraded,
            t.network_privacy.http_pool_retry_ok,
            t.network_privacy.http_pool_https_hits,
            t.network_privacy.http_pool_https_misses,
        ),
        (1, 1, 1, 1, 1, 1)
    );
    assert_eq!(
        t.network_privacy.http_pool_idle_age_ms_buckets,
        [0, 1, 0, 0, 0, 0]
    );
    assert_eq!((d.portmap_upnp_ok, d.portmap_upnp_err), (1, 1));
    assert_eq!((d.portmap_natpmp_ok, d.portmap_natpmp_err), (1, 1));
    assert_eq!((d.blocklist_rules, d.blocklist_hits), (9, 1));
    assert_eq!((d.blocklist_reload_ok, d.blocklist_reload_err), (1, 1));
    c.drain_telemetry(&mut t);
    assert_eq!(t.discovery.tracker_http_ok, 1);
}
