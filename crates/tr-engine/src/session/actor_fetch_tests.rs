use super::*;
use crate::discovery::announcer::{AnnounceEvent, DueAnnounce};
use crate::net::ssrf::SsrfPolicy;
use crate::net::telemetry::SsrfBlockReason;
use crate::seams::{EnvMode, ManualClock, PrivacyProfile};
use crate::session::actor::actor_discovery::{Dispatched, TrackerJob};
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use tokio::sync::oneshot;
use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;

type R = Result<(), Box<dyn std::error::Error>>;

fn real_ssrf_errors() -> Result<Vec<EngineError>, Box<dyn std::error::Error>> {
    let env = EnvMode::Fixed(Default::default());
    let policy = SsrfPolicy::new(
        PrivacyProfile::UpstreamCompat,
        Some(false),
        false,
        9091,
        &env,
    )?;
    let mut errors = Vec::new();
    for addr in ["127.0.0.1:9091", "10.0.0.1:80", "169.254.169.254:80"] {
        errors.extend(policy.check_target(addr.parse()?).err());
    }
    Ok(errors)
}

fn ssrf_total(actor: &mut SessionActor) -> u64 {
    let net = actor.network.discovery.announcer.net_counters();
    net.ssrf_blocks_by_reason.iter().sum()
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn real_ssrf_errors_count_exactly_once_per_http_result() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "ssrf-once")?;
    let errors = real_ssrf_errors()?;
    assert_eq!(errors.len(), 3);
    for error in errors {
        assert!(SsrfBlockReason::from_error(&error).is_some(), "{error}");
        let before = ssrf_total(&mut actor);
        let (tx, _rx) = oneshot::channel();
        actor.work.blocklist_updates = 1;
        actor.apply_http_result(Operation::Blocklist(tx), Err(error));
        assert_eq!(ssrf_total(&mut actor), before + 1);
        let (tx, _rx) = oneshot::channel();
        actor.apply_http_result(
            Operation::Port(None, tx),
            Err(SsrfBlockReason::LocalRpc.into_error()),
        );
        assert_eq!(ssrf_total(&mut actor), before + 2);
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn non_ssrf_privacy_blocks_are_not_counted() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "ssrf-none")?;
    for msg in [
        "IPv6 is disabled",
        "port testing is disabled",
        "setting is locked",
    ] {
        let (tx, _rx) = oneshot::channel();
        actor.apply_http_result(
            Operation::Port(None, tx),
            Err(EngineError::PrivacyBlocked(msg.into())),
        );
    }
    assert_eq!(ssrf_total(&mut actor), 0);
    Ok(())
}

fn due_announce(actor: &mut SessionActor) -> Result<DueAnnounce, Box<dyn std::error::Error>> {
    let hash = InfoHash::from_bytes([1; 20]);
    let list = AnnounceList::from_tiers(&[vec!["http://tracker.example/tr".to_owned()]]);
    let now = actor.inbox.seams.clock.now_unix();
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &list, now);
    ann.queue_event(hash, AnnounceEvent::Started, now);
    Ok(ann.tick(now).announces.pop().ok_or("due announce")?)
}

fn tracker_counts(actor: &mut SessionActor) -> (u64, u64, [u64; 6]) {
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.network.discovery.announcer.drain_telemetry(&mut t);
    let d = t.discovery;
    (
        d.tracker_http_ok,
        d.tracker_http_err,
        d.tracker_latency_ms_buckets,
    )
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn preflight_failure_counts_an_error_but_never_a_latency_bucket() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "lat-pre")?;
    let due = due_announce(&mut actor)?;
    actor.tracker_failed(TrackerJob::Announce(due, Dispatched::pending()));
    assert_eq!(tracker_counts(&mut actor), (0, 1, [0; 6]));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn dispatched_failure_records_latency_and_shutdown_abort_records_nothing() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "lat-sent")?;
    let due = due_announce(&mut actor)?;
    let mut job = TrackerJob::Announce(due, Dispatched::pending());
    job.mark_sent();
    actor.tracker_failed(job);
    let (ok, err, buckets) = tracker_counts(&mut actor);
    assert_eq!((ok, err, buckets.iter().sum::<u64>()), (0, 1, 1));
    let due = due_announce(&mut actor)?;
    let op = Operation::Tracker(TrackerJob::Announce(due, Dispatched::pending()));
    actor.apply_http_result(op, Err(crate::session::EngineHandleError::Closed.into()));
    assert_eq!(tracker_counts(&mut actor), (0, 0, [0; 6]));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn stopped_announce_prep_does_not_count_pending_jobs_as_errors() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "lat-stop")?;
    let due = due_announce(&mut actor)?;
    actor
        .network
        .tracker_jobs
        .insert(7, TrackerJob::Announce(due, Dispatched::pending()));
    let _stopped = actor.prepare_stopped(tokio::time::Instant::now());
    assert_eq!(tracker_counts(&mut actor), (0, 0, [0; 6]));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn spawn_http_reserve_failure_is_an_unsent_error_without_latency() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "lat-full")?;
    let due = due_announce(&mut actor)?;
    let job = actor.fetch_job(
        "http://tracker.example/tr".into(),
        http::HeaderMap::new(),
        None,
    )?;
    actor.work.pending = crate::session::actor::WORK_CAPACITY;
    let op = Operation::Tracker(TrackerJob::Announce(due, Dispatched::pending()));
    assert!(!actor.spawn_http(op, job));
    assert_eq!(tracker_counts(&mut actor), (0, 1, [0; 6]));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn cancelled_sent_tracker_request_is_aborted_not_an_error() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "lat-cancel")?;
    let due = due_announce(&mut actor)?;
    let mut sent = TrackerJob::Announce(due, Dispatched::pending());
    sent.mark_sent();
    let closed = crate::session::EngineHandleError::Closed.into();
    actor.apply_http_result(Operation::Tracker(sent), Err(closed));
    assert_eq!(tracker_counts(&mut actor), (0, 0, [0; 6]));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn announce_records_the_peer_count_of_the_response() -> R {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _tmp) = make_actor(&clock, "ann-peers")?;
    let due = due_announce(&mut actor)?;
    let hash = due.tier.info_hash;
    let mut body = b"d8:intervali1800e5:peers12:".to_vec();
    body.extend_from_slice(&[9, 9, 9, 9, 0x1a, 0xe1, 9, 9, 9, 8, 0x1a, 0xe1]);
    body.push(b'e');
    actor.tracker_http_result(TrackerJob::Announce(due, Dispatched::pending()), body);
    let rows = actor.network.discovery.announcer.tracker_stats(hash);
    let last = rows
        .first()
        .and_then(|r| r.last_announce.clone())
        .ok_or("last")?;
    assert!(last.succeeded);
    assert_eq!(last.peers, Some(2));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn http_tracker_result_distinguishes_policy_transport_and_remote_failure() -> R {
    use crate::discovery::telemetry::TrackerOutcomeReason as Reason;
    use std::io::{Error, ErrorKind};
    for (result, reason) in [
        (
            Err(EngineError::PrivacyBlocked(
                "DNS returned no addresses in an enabled family".into(),
            )),
            Reason::Privacy,
        ),
        (
            Err(Error::new(ErrorKind::TimedOut, "port 414").into()),
            Reason::Timeout,
        ),
        (
            Err(Error::other("unregistered torrent").into()),
            Reason::Local,
        ),
        (
            Ok(b"d14:failure reason11:DNS timeoute".to_vec()),
            Reason::Reject,
        ),
        (Ok(b"broken response".to_vec()), Reason::Malformed),
    ] {
        assert_http_outcome(result, reason)?;
    }
    Ok(())
}
pub(super) fn assert_http_outcome(
    result: Result<Vec<u8>, EngineError>,
    reason: crate::discovery::telemetry::TrackerOutcomeReason,
) -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "http-reasons")?;
    let mut job = TrackerJob::Announce(due_announce(&mut actor)?, Dispatched::pending());
    job.mark_sent();
    actor.apply_http_result(Operation::Tracker(job), result);
    let mut tel = crate::stats::telemetry::Telemetry::default();
    actor.network.discovery.announcer.drain_telemetry(&mut tel);
    let d = tel.discovery;
    assert_eq!((d.tracker_http_err, d.tracker_udp_err), (1, 0));
    assert_eq!(
        d.tracker_outcomes_by_reason.get(reason.index()),
        Some(&1),
        "{reason:?}"
    );
    assert_eq!(d.tracker_udp_outcomes_by_reason, [0; 12]);
    assert_eq!(d.tracker_latency_ms_buckets.iter().sum::<u64>(), 1);
    Ok(())
}

fn webseed_task(
    actor: &mut SessionActor,
) -> Result<crate::session::mediators::WebseedTask, Box<dyn std::error::Error>> {
    use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};
    let mut meta = crate::session::on_peer::PeerBook::sample_meta(5, false);
    meta.webseeds = vec!["http://localhost:1/f".into()];
    let id = TorrentId(5);
    let mut torrent = Torrent::from_metainfo(id, meta)?;
    torrent.state = TorrentState::Running;
    let entry = TorrentEntry::new(torrent, String::new(), None, 0);
    let (torrents, ids) = ([(id, entry)].into(), [id].into());
    let now = std::time::Instant::now();
    let task = actor
        .work
        .webseeds
        .next_task(&torrents, &ids, |_| true, now);
    Ok(task.ok_or("webseed task")?)
}

#[path = "actor_fetch_webseed_tests.rs"]
mod webseed;

#[path = "actor_fetch_payload_tests.rs"]
mod payload;
