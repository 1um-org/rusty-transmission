//! Unit tests for announcer scheduling, transfer accounting, and tracker telemetry.

use std::time::Instant;

use super::*;

mod warn;

fn hash(n: u32) -> InfoHash {
    let mut bytes = [0u8; 20];
    bytes[..4].copy_from_slice(&n.to_be_bytes());
    InfoHash::from_bytes(bytes)
}

fn loaded(count: u32, now: i64) -> Announcer {
    let list = AnnounceList::from_tiers(&[vec!["http://tracker.example/announce".to_owned()]]);
    let mut announcer = Announcer::new(false);
    for n in 0..count {
        announcer.register(hash(n), &list, now);
        announcer.queue_event(hash(n), AnnounceEvent::Started, now);
    }
    announcer
}

#[test]
fn tick_with_10k_torrents_is_fast_and_scales_budget() {
    let now = 1_000_000;
    let mut announcer = loaded(10_000, now);
    let start = Instant::now();
    let batch = announcer.tick(now);
    assert!(start.elapsed().as_secs() < 5);
    assert!(batch.announces.len() > MAX_ANNOUNCES_PER_TICK);
    assert!(batch.announces.len() <= 500);
}

#[test]
fn backwards_wall_clock_does_not_freeze_scheduler() {
    let now = 1_000_000;
    let mut announcer = loaded(20, now);
    let first = announcer.tick(now);
    assert_eq!(first.announces.len(), 20);
    for due in &first.announces {
        let mut rng = RngMode::Seeded(1);
        let update = AnnounceUpdate {
            interval: 600,
            ..AnnounceUpdate::default()
        };
        announcer.finish_announce(due, Ok(update), now, &mut rng);
    }
    // NTP steps the wall clock back one hour; time still advances by 700 s.
    let scrapes = announcer.tick(now - 3600);
    assert!(scrapes.announces.is_empty());
    for scrape in &scrapes.scrapes {
        let mut rng = RngMode::Seeded(2);
        announcer.finish_scrape(scrape, Ok(ScrapeUpdate::default()), now - 3600, &mut rng);
    }
    let later = announcer.tick(now - 3600 + 700);
    assert_eq!(later.announces.len(), 20);
}

#[test]
fn remove_clears_due_entries() {
    let mut announcer = loaded(3, 10);
    announcer.remove(hash(1));
    assert_eq!(announcer.tick(10).announces.len(), 2);
}

#[test]
fn deferred_announce_retries_in_one_second_without_failure() {
    let now = 1_000_000;
    let mut announcer = loaded(1, now);
    let first = announcer.tick(now);
    assert_eq!(first.announces.len(), 1);
    for due in &first.announces {
        assert!(announcer.defer_announce(due, now));
        assert!(!announcer.defer_announce(due, now));
    }
    assert!(announcer.tick(now).announces.is_empty());
    assert_eq!(announcer.tick(now + 1).announces.len(), 1);
}

#[test]
fn tracker_stats_populates_sitename() {
    let list =
        AnnounceList::from_tiers(&[vec!["http://tracker.example.com:80/announce".to_owned()]]);
    let mut announcer = Announcer::new(false);
    announcer.register(hash(9), &list, 100);
    let rows = announcer.tracker_stats(hash(9));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows.first().map(|r| r.sitename.as_str()), Some("example"));
}

#[test]
fn stop_clears_only_acknowledged_bytes_for_its_tier() -> Result<(), &'static str> {
    let mut a = Announcer::new(false);
    let h = hash(1);
    let list = AnnounceList::from_tiers(&[
        vec!["https://a.example/announce".into()],
        vec!["https://b.example/announce".into()],
    ]);
    a.register(h, &list, 0);
    a.queue_event(h, AnnounceEvent::Started, 0);
    let mut rng = RngMode::Seeded(42);
    let ok = || {
        Ok(AnnounceUpdate {
            interval: 600,
            ..Default::default()
        })
    };
    for req in a.tick(0).announces {
        assert_eq!(req.bytes, Default::default());
        assert!(a.finish_announce(&req, ok(), 0, &mut rng));
    }
    a.upload(h, 49);
    a.download(h, 100);
    a.corrupt(h, 10);
    a.queue_event(h, AnnounceEvent::Stopped, 1);
    let stops = a.tick(1).announces;
    assert_eq!(stops.len(), 2);
    a.queue_event(h, AnnounceEvent::Started, 2);
    a.upload(h, 7);
    for (i, stop) in stops.iter().enumerate() {
        assert_eq!(
            (
                stop.bytes.uploaded,
                stop.bytes.downloaded,
                stop.bytes.corrupt
            ),
            (49, 90, 10)
        );
        let result = if i == 0 {
            ok()
        } else {
            Err(TrackerFailure {
                kind: TrackerErrorKind::TimedOut,
            })
        };
        assert!(a.finish_announce(stop, result, 2, &mut rng));
        assert!(!a.finish_announce(stop, ok(), 2, &mut rng));
        let tier = a.tiers.get(&stop.tier).ok_or("tier")?;
        assert_eq!(tier.bytes.uploaded, if i == 0 { 7 } else { 56 });
        assert_eq!(tier.bytes.downloaded, if i == 0 { 0 } else { 90 });
    }
    Ok(())
}

#[test]
fn periodic_and_completed_announces_preserve_the_session_total() -> Result<(), &'static str> {
    let mut a = loaded(1, 10);
    let h = hash(0);
    let mut rng = RngMode::Seeded(1);
    for (time, event, expected) in [
        (10, AnnounceEvent::Started, 0),
        (710, AnnounceEvent::None, 12),
        (720, AnnounceEvent::Completed, 24),
    ] {
        if event == AnnounceEvent::Completed {
            a.queue_event(h, event, time);
        }
        let batch = a.tick(time);
        for scrape in &batch.scrapes {
            a.finish_scrape(scrape, Ok(ScrapeUpdate::default()), time, &mut rng);
        }
        let due = batch
            .announces
            .into_iter()
            .next()
            .or_else(|| a.tick(time).announces.into_iter().next())
            .ok_or("due")?;
        assert_eq!(due.event, event);
        assert_eq!(due.bytes.uploaded, expected);
        assert!(a.finish_announce(
            &due,
            Ok(AnnounceUpdate {
                interval: 600,
                ..Default::default()
            }),
            time,
            &mut rng
        ));
        a.upload(h, 12);
    }
    Ok(())
}

#[test]
fn multi_tier_failover_multiscrape_and_zero_urls_exported() -> Result<(), &'static str> {
    use crate::discovery::telemetry::TrackerOutcomeReason as R;
    use crate::stats::json::to_json;
    use crate::stats::telemetry::{MetaSnapshot, RpcTelemetrySnapshot, Telemetry};

    let primary = "http://primary-secret.invalid/passkeyA/announce";
    let backup = "http://backup-secret.invalid/passkeyB/announce";
    let tier1 = "udp://tier1-secret.invalid:6969/announce";
    let list = AnnounceList::from_tiers(&[vec![primary.into(), backup.into()], vec![tier1.into()]]);
    let (mut a, mut rng) = (Announcer::new(true), RngMode::Seeded(7));
    for h in [hash(10), hash(11), hash(12)] {
        a.register(h, &list, 100);
        a.queue_event(h, AnnounceEvent::Started, 100);
    }
    let fail = |kind| TrackerFailure { kind };
    // Tick 1 dispatches multiscrape batches (3 hashes each); each batch is counted once.
    let scrapes = a.tick(100);
    let http_scrape = scrapes
        .scrapes
        .iter()
        .find(|s| s.url.starts_with("http://"))
        .ok_or("http scrape")?;
    let udp_scrape = scrapes
        .scrapes
        .iter()
        .find(|s| s.url.starts_with("udp://"))
        .ok_or("udp scrape")?;
    assert_eq!((http_scrape.hashes.len(), udp_scrape.hashes.len()), (3, 3));
    a.note_scrape_outcome(http_scrape, R::Http5xx, Some(4_500));
    a.finish_scrape(
        http_scrape,
        Err(fail(TrackerErrorKind::Http5xx)),
        100,
        &mut rng,
    );
    a.note_scrape_outcome(udp_scrape, R::Ok, Some(10));
    a.finish_scrape(udp_scrape, Ok(ScrapeUpdate::default()), 100, &mut rng);

    // Tick 2 dispatches announces: tier 0 primary times out -> rotates to backup; tier 1 preflights.
    let batch = a.tick(100);
    let t0_first = batch
        .announces
        .iter()
        .find(|r| r.tier.info_hash == hash(10) && r.tier.tier == 0)
        .ok_or("t0 primary")?;
    assert_eq!(t0_first.url, primary);
    a.note_announce_outcome(t0_first, R::Timeout, Some(1_500));
    assert!(a.finish_announce(
        t0_first,
        Err(fail(TrackerErrorKind::TimedOut)),
        100,
        &mut rng
    ));
    let t1_req = batch
        .announces
        .iter()
        .find(|r| r.tier.info_hash == hash(10) && r.tier.tier == 1)
        .ok_or("t1 udp")?;
    assert_eq!(t1_req.url, tier1);
    a.note_announce_outcome(t1_req, R::Privacy, None);
    assert!(a.finish_announce(
        t1_req,
        Err(fail(TrackerErrorKind::PrivacyBlocked)),
        100,
        &mut rng
    ));
    // Shutdown abort: releases tier state without calling note_announce_outcome.
    let aborted = batch
        .announces
        .iter()
        .find(|r| r.tier.info_hash == hash(11) && r.tier.tier == 0)
        .ok_or("aborted")?;
    assert!(a.finish_announce(
        aborted,
        Err(fail(TrackerErrorKind::RequestFailed)),
        100,
        &mut rng
    ));

    // Tick 3 immediately retries rotated backup (failures == 0) and succeeds.
    let retry = a.tick(100);
    let t0_backup = retry
        .announces
        .iter()
        .find(|r| r.tier.info_hash == hash(10) && r.tier.tier == 0)
        .ok_or("t0 backup")?;
    assert_eq!(t0_backup.url, backup);
    a.note_announce_outcome(t0_backup, R::Ok, Some(20));
    let ok = Ok(AnnounceUpdate {
        interval: 600,
        ..Default::default()
    });
    assert!(a.finish_announce(t0_backup, ok, 100, &mut rng));

    let mut tel = Telemetry::default();
    a.drain_telemetry(&mut tel);
    let d = &tel.discovery;
    assert_eq!((d.tracker_http_ok, d.tracker_http_err), (1, 2));
    assert_eq!((d.tracker_udp_ok, d.tracker_udp_err), (1, 1));
    assert_eq!(
        d.tracker_outcomes_by_reason,
        [2, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0]
    );
    assert_eq!(
        d.tracker_udp_outcomes_by_reason,
        [1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0]
    );
    assert_eq!(d.tracker_latency_ms_buckets, [0, 0, 2, 0, 0, 2]);
    assert_eq!(d.tracker_latency_gt500_buckets, [0, 1, 1, 0]);
    let json = to_json(
        &tel,
        &MetaSnapshot::default(),
        &RpcTelemetrySnapshot::default(),
    );
    for secret in [
        "primary-secret",
        "backup-secret",
        "tier1-secret",
        "passkeyA",
        "passkeyB",
        "http://",
        "udp://",
    ] {
        assert!(!json.contains(secret), "leaked {secret}");
    }
    Ok(())
}

const PRIMARY: &str = "http://primary.example/tracker";
const BACKUP: &str = "http://backup.example/tracker";
const RETIRED: ([u8; 20], u32) = ([5; 20], 42);

fn rotated_for_retirement() -> Result<(Announcer, AnnounceList, RngMode), &'static str> {
    let list = AnnounceList::from_tiers(&[vec![PRIMARY.into(), BACKUP.into()]]);
    let (mut a, mut rng) = (Announcer::new(false), RngMode::Seeded(9));
    a.register(hash(1), &list, 100);
    a.queue_event(hash(1), AnnounceEvent::Started, 100);
    let started = a.tick(100).announces.pop().ok_or("primary started")?;
    assert_eq!(started.url, PRIMARY);
    let accepted = AnnounceUpdate {
        interval: 10,
        tracker_id: Some("primary-token".into()),
        ..Default::default()
    };
    assert!(a.finish_announce(&started, Ok(accepted), 100, &mut rng));
    let next = a.tick(110).announces.pop().ok_or("primary periodic")?;
    assert!(a.finish_announce(&next, Ok(AnnounceUpdate::default()), 110, &mut rng));
    let failed = a.tick(120).announces.pop().ok_or("primary periodic")?;
    assert_eq!(failed.url, PRIMARY);
    let failure = TrackerFailure {
        kind: TrackerErrorKind::TimedOut,
    };
    assert!(a.finish_announce(&failed, Err(failure), 120, &mut rng));
    Ok((a, list, rng))
}

#[test]
fn retirement_targets_accepted_tracker_with_its_token_after_rotation() -> Result<(), &'static str> {
    let (mut a, list, mut rng) = rotated_for_retirement()?;
    a.register_retiring(hash(1), &list, RETIRED, 120);
    let stopped = a.tick(120).announces.pop().ok_or("retiring stop")?;
    assert_eq!(stopped.event, AnnounceEvent::Stopped);
    assert_eq!(stopped.url, PRIMARY);
    assert_eq!(stopped.tracker_token.as_deref(), Some("primary-token"));
    assert_eq!(stopped.retired, Some(RETIRED));
    assert!(a.finish_announce(&stopped, Ok(AnnounceUpdate::default()), 120, &mut rng));
    assert!(a.tick(120).announces.is_empty());
    Ok(())
}

#[test]
fn retirement_targets_each_accepted_tracker_once() -> Result<(), &'static str> {
    let (mut a, list, mut rng) = rotated_for_retirement()?;
    let retry = a.tick(120).announces.pop().ok_or("backup retry")?;
    assert_eq!(retry.url, BACKUP);
    assert!(a.finish_announce(&retry, Ok(AnnounceUpdate::default()), 120, &mut rng));
    a.register_retiring(hash(1), &list, RETIRED, 120);
    a.queue_event(hash(1), AnnounceEvent::Started, 120);
    let mut urls = Vec::new();
    for _ in 0..2 {
        let stopped = a.tick(120).announces.pop().ok_or("retiring stop")?;
        assert_eq!(stopped.event, AnnounceEvent::Stopped);
        assert_eq!(stopped.retired, Some(RETIRED));
        urls.push(stopped.url.clone());
        let failure = TrackerFailure {
            kind: TrackerErrorKind::TimedOut,
        };
        assert!(a.finish_announce(&stopped, Err(failure), 120, &mut rng));
    }
    urls.sort_unstable();
    assert_eq!(urls, [BACKUP, PRIMARY]);
    let started = a.tick(120).announces.pop().ok_or("replacement started")?;
    assert_eq!(started.event, AnnounceEvent::Started);
    assert_eq!(started.url, PRIMARY);
    assert_eq!(started.retired, None);
    Ok(())
}

#[test]
fn retirement_waits_for_in_flight_success_then_stops_both_trackers() -> Result<(), &'static str> {
    let (mut a, list, mut rng) = rotated_for_retirement()?;
    let retry = a.tick(120).announces.pop().ok_or("backup retry")?;
    assert_eq!(retry.url, BACKUP);
    a.register_retiring(hash(1), &list, RETIRED, 120);
    a.queue_event(hash(1), AnnounceEvent::Started, 120);
    assert!(
        a.tick(120).announces.is_empty(),
        "backup is still in flight"
    );
    assert!(!a.finish_announce(
        &retry,
        Ok(AnnounceUpdate {
            interval: 9_000,
            tracker_id: Some("late-token".into()),
            ..Default::default()
        }),
        121,
        &mut rng
    ));

    let mut urls = Vec::new();
    for _ in 0..2 {
        let stop = a.tick(121).announces.pop().ok_or("retiring stop")?;
        assert_eq!(stop.event, AnnounceEvent::Stopped);
        assert_eq!(stop.retired, Some(RETIRED));
        if stop.url == BACKUP {
            assert_eq!(stop.tracker_token.as_deref(), Some("late-token"));
        }
        urls.push(stop.url.clone());
        assert!(a.finish_announce(&stop, Ok(AnnounceUpdate::default()), 121, &mut rng));
    }
    urls.sort_unstable();
    assert_eq!(urls, [BACKUP, PRIMARY]);
    let started = a.tick(121).announces.pop().ok_or("replacement started")?;
    assert_eq!(started.event, AnnounceEvent::Started);
    assert_eq!(started.url, PRIMARY);
    Ok(())
}

#[test]
fn retirement_releases_stale_announce_on_defer_or_abort() -> Result<(), &'static str> {
    for abort in [false, true] {
        let (mut a, list, mut rng) = rotated_for_retirement()?;
        let retry = a.tick(120).announces.pop().ok_or("backup retry")?;
        a.register_retiring(hash(1), &list, RETIRED, 120);
        if abort {
            a.abort_in_flight(false);
        }
        assert!(
            a.tick(120).announces.is_empty(),
            "backup is still in flight"
        );
        assert!(
            !a.is_announcing(&retry),
            "don't send an unresolved stale job"
        );
        if abort {
            a.abort_in_flight(true);
        } else {
            assert!(!a.defer_announce(&retry, 120));
        }
        assert!(!a.finish_announce(&retry, Ok(AnnounceUpdate::default()), 120, &mut rng));
        let stop = a.tick(120).announces.pop().ok_or("retiring stop")?;
        assert_eq!(
            (stop.event, stop.url.as_str()),
            (AnnounceEvent::Stopped, PRIMARY)
        );
        assert!(a.finish_announce(&stop, Ok(AnnounceUpdate::default()), 120, &mut rng));
        assert!(a.tick(120).announces.is_empty());
    }
    Ok(())
}
