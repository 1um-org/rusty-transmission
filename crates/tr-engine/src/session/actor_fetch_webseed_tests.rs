//! Webseed rejection, DNS cache and degraded-window telemetry.

use super::*;

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn rejected_webseed_counts_one_error_one_backoff_and_one_ssrf_block() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "ws-reject")?;
    let task = webseed_task(&mut actor)?;
    let error = SsrfBlockReason::LocalRpc.into_error();
    Operation::Webseed(task).reject(error, &mut actor);
    let ssrf = ssrf_total(&mut actor);
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.network.discovery.announcer.drain_telemetry(&mut t);
    let d = t.discovery;
    assert_eq!((d.webseed_err, d.webseed_backoffs, ssrf), (1, 1, 1));
    assert_eq!(d.webseed_ok, 0);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn webseed_batch_uses_the_shared_dns_cache_and_rechecks_ssrf_on_hits() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "ws-dns")?;
    let task = webseed_task(&mut actor)?;
    let dns = crate::seams::DnsHandle::new(1, 1);
    let ttl = std::time::Duration::from_secs(60);
    dns.store("localhost", 1, vec!["127.0.0.1:1".parse()?], ttl);
    for allow_private in [true, false] {
        let mut job = actor.fetch_job(task.url.clone(), HeaderMap::new(), None)?;
        let (profile, env) = (PrivacyProfile::UpstreamCompat, job.env.clone());
        job.policy = SsrfPolicy::new(profile, Some(allow_private), false, 9091, &env)?;
        let (mut tx, mut lazy, mut net) = (0, LazyTls::default(), Default::default());
        let kind = crate::net::http_caps::ResponseKind::General;
        let state = (&mut lazy, &mut net, None);
        let run = job.run_op_lazy_dns(&dns, None, kind, Some(&task), &mut tx, state);
        let error = run.await.err().ok_or("port 1 must not serve")?;
        assert_eq!((net.dns_hits, net.dns_misses), (1, 0));
        let blocked = SsrfBlockReason::from_error(&error).is_some();
        assert_eq!(blocked, !allow_private, "{error}");
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn degraded_window_tags_tracker_and_dns_errors_until_cleared() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "degraded-tag")?;
    let due = due_announce(&mut actor)?;
    let mut job = TrackerJob::Announce(due, Dispatched::pending());
    job.mark_sent();
    let timeout = std::io::Error::new(std::io::ErrorKind::TimedOut, "timeout");
    actor.apply_http_result(Operation::Tracker(job), Err(timeout.into()));
    assert_eq!(
        actor
            .network
            .discovery
            .announcer
            .net_counters()
            .tracker_err_degraded,
        0
    );

    // Explicit degraded window tags tracker failures and DNS failures, while Closed aborts stay untagged.
    actor.set_degraded_window(true);
    let due = due_announce(&mut actor)?;
    let mut job = TrackerJob::Announce(due, Dispatched::pending());
    job.mark_sent();
    let closed = crate::session::EngineHandleError::Closed.into();
    actor.apply_http_result(Operation::Tracker(job), Err(closed));
    assert_eq!(
        actor
            .network
            .discovery
            .announcer
            .net_counters()
            .tracker_err_degraded,
        0
    );

    let due = due_announce(&mut actor)?;
    let mut job = TrackerJob::Announce(due, Dispatched::pending());
    job.mark_sent();
    let timeout = std::io::Error::new(std::io::ErrorKind::TimedOut, "timeout");
    actor.apply_http_result(Operation::Tracker(job), Err(timeout.into()));
    assert_eq!(
        actor
            .network
            .discovery
            .announcer
            .net_counters()
            .tracker_err_degraded,
        1
    );

    let mut dns_net = crate::net::telemetry::NetCounters::default();
    let res = crate::net::dns::resolve_counted(
        &actor.network.dns,
        "degraded.invalid",
        80,
        false,
        &mut dns_net,
    )
    .await;
    assert!(res.is_err());
    assert_eq!((dns_net.dns_err, dns_net.dns_err_degraded), (1, 1));

    actor.set_degraded_window(false);
    let due = due_announce(&mut actor)?;
    let mut job = TrackerJob::Announce(due, Dispatched::pending());
    job.mark_sent();
    let timeout = std::io::Error::new(std::io::ErrorKind::TimedOut, "timeout");
    actor.apply_http_result(Operation::Tracker(job), Err(timeout.into()));
    assert_eq!(
        actor
            .network
            .discovery
            .announcer
            .net_counters()
            .tracker_err_degraded,
        1
    );
    Ok(())
}
