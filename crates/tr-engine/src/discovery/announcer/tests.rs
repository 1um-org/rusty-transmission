//! Unit tests for announcer scheduling, transfer accounting, and tracker telemetry.

use std::time::Instant;

use super::*;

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
                message: "timeout",
                retry_after: 1,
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
    let fail = |message| TrackerFailure {
        message,
        retry_after: 0,
    };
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
    a.finish_scrape(http_scrape, Err(fail("HTTP 5xx")), 100, &mut rng);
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
    assert!(a.finish_announce(t0_first, Err(fail("timed out")), 100, &mut rng));
    let t1_req = batch
        .announces
        .iter()
        .find(|r| r.tier.info_hash == hash(10) && r.tier.tier == 1)
        .ok_or("t1 udp")?;
    assert_eq!(t1_req.url, tier1);
    a.note_announce_outcome(t1_req, R::Privacy, None);
    assert!(a.finish_announce(t1_req, Err(fail("privacy")), 100, &mut rng));
    // Shutdown abort: releases tier state without calling note_announce_outcome.
    let aborted = batch
        .announces
        .iter()
        .find(|r| r.tier.info_hash == hash(11) && r.tier.tier == 0)
        .ok_or("aborted")?;
    assert!(a.finish_announce(aborted, Err(fail("abort")), 100, &mut rng));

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

#[test]
fn tracker_warn_uses_group_id_phase_bounded_cause_and_hourly_suppression()
-> Result<(), &'static str> {
    let url_a = "https://Secret-Tracker.example/announce?passkey=TOPSECRET";
    let url_a_scrape = "https://secret-tracker.example:443/scrape?passkey=OTHER";
    let url_b = "udp://other-tracker.example:6969/announce";
    let gid_a = tracker_group_id(url_a);
    let gid_b = tracker_group_id(url_b);
    assert!(gid_a.starts_with("tracker-") && gid_a.len() == 16);
    assert_eq!(gid_a, tracker_group_id(url_a_scrape));
    assert_ne!(gid_a, gid_b);
    assert!(!gid_a.contains("secret") && !gid_a.contains("TOPSECRET"));

    let mut ann = Announcer::new(true);
    let m1 = ann
        .record_tracker_warn(url_a, "announce", "HTTP status 503", 100)
        .ok_or("first warn")?;
    assert!(m1.contains("announce"));
    assert!(m1.contains(&gid_a));
    assert!(m1.contains("HTTP status 503"));
    assert!(!m1.contains("Secret-Tracker") && !m1.contains("TOPSECRET"));

    // Subsequent failures within 1 hour for group A are suppressed and counted.
    for t in [110, 500, 3699] {
        assert!(
            ann.record_tracker_warn(url_a_scrape, "scrape", "HTTP status 503", t)
                .is_none()
        );
    }
    assert_eq!(ann.warn_suppressed_count(url_a), 3);

    // Group B has an independent suppression window.
    let mb = ann
        .record_tracker_warn(url_b, "announce", "tracker request timed out", 200)
        .ok_or("group b warn")?;
    assert!(mb.contains(&gid_b) && mb.contains("announce"));

    // At +3600s, group A rolls over and reports the previous hour's suppressed total.
    let m2 = ann
        .record_tracker_warn(url_a, "scrape", "HTTP status 502", 3700)
        .ok_or("rollover warn")?;
    assert!(m2.contains("scrape"));
    assert!(m2.contains(&gid_a));
    assert!(m2.contains("HTTP status 502"));
    assert!(m2.contains("suppressed=3"));
    assert_eq!(ann.warn_suppressed_count(url_a), 0);

    // Raw URLs inside reason text are never echoed into WARN messages.
    let redacted = ann
        .record_tracker_warn(
            url_b,
            "announce",
            "https://leaked.example/passkey=1234",
            3800,
        )
        .ok_or("redacted warn")?;
    assert!(!redacted.contains("leaked.example") && !redacted.contains("1234"));
    Ok(())
}
