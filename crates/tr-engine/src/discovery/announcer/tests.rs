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
