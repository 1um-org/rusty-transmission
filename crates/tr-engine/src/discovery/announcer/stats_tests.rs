use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;

use crate::discovery::TrackerErrorKind;
use crate::discovery::announcer::{
    AnnounceEvent, AnnounceUpdate, Announcer, TrackerFailure, TrackerRunState,
};
use crate::seams::RngMode;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn hash(n: u8) -> InfoHash {
    InfoHash::from_bytes([n; 20])
}

fn finish(
    ann: &mut Announcer,
    hash: InfoHash,
    tier: u32,
    now: i64,
    res: Result<AnnounceUpdate, TrackerFailure>,
    rng: &mut RngMode,
) -> TestResult {
    let req = ann
        .tick(now)
        .announces
        .into_iter()
        .find(|a| a.tier.info_hash == hash && a.tier.tier == tier)
        .ok_or_else(|| format!("missing due announce for tier {tier}"))?;
    assert!(ann.finish_announce(&req, res, now, rng));
    Ok(())
}

#[test]
fn tracker_error_only_reports_when_every_tier_fails() -> TestResult {
    let mut ann = Announcer::new(false);
    let mut rng = RngMode::Seeded(11);
    let ok = || {
        Ok(AnnounceUpdate {
            interval: 600,
            ..Default::default()
        })
    };
    let fail = |kind| Err(TrackerFailure { kind });

    assert_eq!(ann.tracker_error(hash(99)), None);

    let one = AnnounceList::from_tiers(&[vec!["udp://t0.test:80/announce".into()]]);
    ann.register(hash(1), &one, 100);
    assert_eq!(ann.tracker_error(hash(1)), None);
    ann.queue_event(hash(1), AnnounceEvent::Started, 100);
    finish(
        &mut ann,
        hash(1),
        0,
        100,
        fail(TrackerErrorKind::TimedOut),
        &mut rng,
    )?;
    assert_eq!(
        ann.tracker_error(hash(1)),
        Some("tracker request timed out")
    );
    finish(&mut ann, hash(1), 0, 120, ok(), &mut rng)?;
    assert_eq!(ann.tracker_error(hash(1)), None);
    ann.remove(hash(1));

    let two = AnnounceList::from_tiers(&[
        vec!["https://t0.test/stream".into()],
        vec!["https://t1.test/stream".into()],
    ]);
    ann.register(hash(2), &two, 100);
    ann.queue_event(hash(2), AnnounceEvent::Started, 100);
    let due = ann.tick(100).announces;
    let t0 = due.iter().find(|a| a.tier.tier == 0).ok_or("t0")?;
    let t1 = due.iter().find(|a| a.tier.tier == 1).ok_or("t1")?;
    assert!(ann.finish_announce(t0, fail(TrackerErrorKind::TimedOut), 105, &mut rng));
    assert_eq!(ann.tracker_error(hash(2)), None); // tier 1 still pending
    assert!(ann.finish_announce(t1, ok(), 105, &mut rng));
    assert_eq!(ann.tracker_error(hash(2)), None); // tier 1 succeeded
    let last0 = ann
        .tracker_stats(hash(2))
        .into_iter()
        .find(|r| r.tier == 0)
        .and_then(|r| r.last_announce)
        .ok_or("t0 last")?;
    assert!(last0.timed_out && !last0.succeeded);

    ann.queue_event(hash(2), AnnounceEvent::None, 10_000);
    let due2 = ann.tick(10_000).announces;
    let t0_retry = due2.iter().find(|a| a.tier.tier == 0).ok_or("t0 retry")?;
    let t1_retry = due2.iter().find(|a| a.tier.tier == 1).ok_or("t1 retry")?;
    assert!(ann.finish_announce(
        t1_retry,
        fail(TrackerErrorKind::ConnectionFailed),
        10_005,
        &mut rng
    ));
    assert_eq!(
        ann.tracker_error(hash(2)),
        Some("tracker request timed out")
    );
    // Unregistered on tier 0 while tier 1 recovers -> hidden globally, kept in stats.
    assert!(ann.finish_announce(
        t0_retry,
        fail(TrackerErrorKind::UnregisteredTorrent),
        10_005,
        &mut rng
    ));
    finish(&mut ann, hash(2), 1, 10_030, ok(), &mut rng)?;
    assert_eq!(ann.tracker_error(hash(2)), None);
    let unreg0 = ann
        .tracker_stats(hash(2))
        .into_iter()
        .find(|r| r.tier == 0)
        .and_then(|r| r.last_announce)
        .ok_or("t0 unreg")?;
    assert_eq!(unreg0.result, "unregistered torrent");
    Ok(())
}

#[test]
fn rebind_announce_restores_stopped() -> TestResult {
    check_abort(AnnounceEvent::Stopped, None)
}

#[test]
fn rebind_announce_preserves_completed_before_later_events() -> TestResult {
    use AnnounceEvent::{Completed, Started, Stopped};
    check_abort(Completed, Some(Started))?;
    check_abort(Completed, Some(Stopped))
}

fn check_abort(event: AnnounceEvent, next: Option<AnnounceEvent>) -> TestResult {
    use AnnounceEvent::{Started, Stopped};
    let mut rng = RngMode::Seeded(1);
    let list = AnnounceList::from_tiers(&[vec!["udp://t0.test:80/announce".into()]]);

    let mut ann = Announcer::new(false);
    ann.register(hash(1), &list, 100);
    ann.queue_event(hash(1), event, 100);
    let old = ann.tick(100).announces.pop().ok_or("initial event")?;
    if next == Some(Stopped) {
        ann.queue_event(hash(1), Stopped, 101);
    }
    ann.abort_udp_in_flight();
    if next == Some(Started) {
        ann.queue_event(hash(1), Started, 101);
    }
    for expected in std::iter::once(event).chain(next) {
        let req = ann.tick(101).announces.pop().ok_or("missing event")?;
        assert_eq!(req.event, expected);
        assert!(!ann.finish_announce(&old, Ok(Default::default()), 101, &mut rng));
        assert!(ann.finish_announce(&req, Ok(Default::default()), 101, &mut rng));
    }
    assert!(ann.tick(101).announces.is_empty());
    Ok(())
}

#[test]
fn rebind_announce_leaves_http_announce_in_flight() -> TestResult {
    let mut ann = Announcer::new(false);
    let list = AnnounceList::from_tiers(&[vec!["http://tracker.example/tr".into()]]);
    ann.register(hash(1), &list, 100);
    ann.queue_event(hash(1), AnnounceEvent::Started, 100);
    let req = ann.tick(100).announces.pop().ok_or("initial announce")?;
    ann.abort_udp_in_flight();
    ann.queue_event(hash(1), AnnounceEvent::Started, 101);
    assert!(ann.tick(101).announces.is_empty());
    assert!(ann.finish_announce(&req, Ok(Default::default()), 101, &mut RngMode::Seeded(1)));
    assert_eq!(
        ann.tick(101).announces.pop().map(|a| a.event),
        Some(AnnounceEvent::Started)
    );
    Ok(())
}

#[test]
fn announce_state_follows_the_next_announce_time() -> TestResult {
    let mut ann = Announcer::new(false);
    let mut rng = RngMode::Seeded(3);
    let list = AnnounceList::from_tiers(&[vec!["https://t0.test/announce".into()]]);
    ann.register(hash(1), &list, 100);
    let state = |ann: &Announcer| {
        let row = ann.tracker_stats(hash(1)).into_iter().next();
        row.map(|r| (r.state, r.next_at))
    };
    let is = |ann: &Announcer, want| state(ann).is_some_and(|(s, _)| s == want);

    assert!(is(&ann, TrackerRunState::Inactive));
    ann.queue_event(hash(1), AnnounceEvent::Started, 100);
    assert!(is(&ann, TrackerRunState::Queued));
    let req = ann.tick(100).announces.pop().ok_or("started")?;
    assert!(is(&ann, TrackerRunState::Active));
    let update = AnnounceUpdate {
        interval: 600,
        ..Default::default()
    };
    assert!(ann.finish_announce(&req, Ok(update), 100, &mut rng));
    assert!(is(&ann, TrackerRunState::Waiting));
    assert_eq!(state(&ann).and_then(|(_, at)| at), Some(700));

    ann.queue_event(hash(1), AnnounceEvent::Stopped, 101);
    assert!(is(&ann, TrackerRunState::Inactive));
    assert!(ann.has_pending_announce(hash(1)));
    Ok(())
}
