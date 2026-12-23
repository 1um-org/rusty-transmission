use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;

use crate::discovery::announcer::{AnnounceEvent, AnnounceUpdate, Announcer, TrackerFailure};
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
    res: Result<AnnounceUpdate, TrackerFailure<'_>>,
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
    let fail = |message| {
        Err(TrackerFailure {
            message,
            retry_after: 0,
        })
    };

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
        fail("tracker request timed out"),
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
    assert!(ann.finish_announce(t0, fail("tracker request timed out"), 105, &mut rng));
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
        fail("could not connect to tracker"),
        10_005,
        &mut rng
    ));
    assert_eq!(
        ann.tracker_error(hash(2)),
        Some("tracker request timed out")
    );
    // Unregistered on tier 0 while tier 1 recovers -> hidden globally, kept in stats.
    assert!(ann.finish_announce(t0_retry, fail("unregistered torrent"), 10_005, &mut rng));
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
