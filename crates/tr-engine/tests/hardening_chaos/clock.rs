//! NTP-style wall-clock steps (-1h, +10y) against time-sensitive subsystems.

use std::time::Duration;

use tr_codec::InfoHash;
use tr_codec::metainfo::AnnounceList;
use tr_engine::bandwidth::{
    BandwidthScope, BandwidthTree, Direction, PeerKey, TorrentBandwidth, TorrentKey,
};
use tr_engine::discovery::announcer::{AnnounceEvent, AnnounceUpdate, Announcer, ScrapeUpdate};
use tr_engine::torrent::queue::{idle_seconds, idle_seconds_mono};
use tr_engine::torrent::state::Activity;
use tr_engine::{ClockMode, ManualClock, RngMode};

use super::common::TestResult;

const HOUR_MS: i64 = 3_600_000;
const TEN_YEARS_MS: i64 = 10 * 365 * 24 * HOUR_MS;
const T0_MS: i64 = 1_700_000_000_000;

fn tree() -> Result<BandwidthTree, &'static str> {
    let mut tree = BandwidthTree::default();
    tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    if !tree.set_peer_torrent(PeerKey(1), TorrentKey(1)) {
        return Err("peer not attached");
    }
    Ok(tree)
}

fn session_rate(tree: &BandwidthTree, now_ms: i64) -> u64 {
    tree.rates(BandwidthScope::Session, Direction::Download, now_ms)
        .map_or(u64::MAX, |rates| rates.raw_bytes_per_second)
}

#[test]
fn manual_clock_models_backward_and_forward_steps() {
    let manual = ManualClock::new(T0_MS);
    let clock = ClockMode::Manual(manual.clone());
    assert_eq!(clock.now_unix(), T0_MS / 1000);
    manual.set_millis(T0_MS - HOUR_MS);
    assert_eq!(clock.now_unix(), T0_MS / 1000 - 3600);
    manual.set_millis(T0_MS + TEN_YEARS_MS);
    assert_eq!(clock.now_unix(), (T0_MS + TEN_YEARS_MS) / 1000);
    manual.advance(Duration::from_secs(5));
    assert_eq!(clock.now_millis(), T0_MS + TEN_YEARS_MS + 5_000);
}

#[test]
fn bandwidth_rates_stay_bounded_across_clock_steps() -> TestResult {
    let mut tree = tree()?;
    tree.consume(PeerKey(1), Direction::Download, 4_000, false, T0_MS);
    assert_eq!(session_rate(&tree, T0_MS), 2_000);
    // A backward step never inflates the rate beyond what was consumed.
    assert!(session_rate(&tree, T0_MS - HOUR_MS) <= 2_000);
    // A forward step of ten years expires the history instead of overflowing.
    assert_eq!(session_rate(&tree, T0_MS + TEN_YEARS_MS), 0);
    assert_eq!(session_rate(&tree, i64::MAX), 0);
    assert!(session_rate(&tree, i64::MIN) <= 2_000);
    Ok(())
}

#[test]
fn bandwidth_samples_after_backward_step_are_not_merged_into_old_bucket() -> TestResult {
    let mut tree = tree()?;
    tree.consume(PeerKey(1), Direction::Download, 8_000, false, T0_MS);
    let stepped = T0_MS - HOUR_MS;
    tree.consume(PeerKey(1), Direction::Download, 1_000, false, stepped);
    assert_eq!(session_rate(&tree, stepped), 500);
    tree.consume(PeerKey(1), Direction::Download, 1_000, false, stepped + 600);
    assert_eq!(session_rate(&tree, stepped + 600), 1_000);
    // Forward jump of ten years, then consumption keeps working.
    let later = T0_MS + TEN_YEARS_MS;
    tree.consume(PeerKey(1), Direction::Download, 2_000, false, later);
    assert_eq!(session_rate(&tree, later), 1_000);
    Ok(())
}

#[test]
fn bandwidth_allocation_does_not_depend_on_wall_clock() -> TestResult {
    let mut tree = tree()?;
    tree.session.download = Some(10_000);
    let mut rng = RngMode::Seeded(7);
    let before = tree.grant_pulse(Direction::Download, 500, &mut rng);
    tree.consume(
        PeerKey(1),
        Direction::Download,
        100,
        false,
        T0_MS + TEN_YEARS_MS,
    );
    tree.consume(PeerKey(1), Direction::Download, 100, false, T0_MS - HOUR_MS);
    let after = tree.grant_pulse(Direction::Download, 500, &mut rng);
    let bytes = |grants: &[tr_engine::bandwidth::PeerGrant]| {
        grants.iter().map(|grant| grant.bytes).max().unwrap_or(0)
    };
    assert_eq!(bytes(&before), 5_000);
    assert_eq!(bytes(&after), 5_000);
    Ok(())
}

fn hash(n: u8) -> InfoHash {
    InfoHash::from_bytes([n; 20])
}

fn finish_all(
    announcer: &mut Announcer,
    due: &[tr_engine::discovery::announcer::DueAnnounce],
    now: i64,
) {
    for (index, request) in due.iter().enumerate() {
        let update = AnnounceUpdate {
            interval: 600,
            ..AnnounceUpdate::default()
        };
        let mut rng = RngMode::Seeded(index as u64 + 1);
        announcer.finish_announce(request, Ok(update), now, &mut rng);
    }
}

#[test]
fn announcer_is_monotonic_and_bounded_across_clock_steps() {
    let now = 1_700_000_000;
    let list = AnnounceList::from_tiers(&[vec!["http://tracker.example/announce".to_owned()]]);
    let mut announcer = Announcer::new(false);
    for n in 0..5 {
        announcer.register(hash(n), &list, now);
        announcer.queue_event(hash(n), AnnounceEvent::Started, now);
    }
    let first = announcer.tick(now);
    assert_eq!(first.announces.len(), 5);
    finish_all(&mut announcer, &first.announces, now);

    // +10 years: everything is overdue, but a single tick stays within the budget.
    let jumped = now + 10 * 365 * 24 * 3600;
    let mut second = announcer.tick(jumped);
    for scrape in &second.scrapes {
        let mut rng = RngMode::Seeded(3);
        announcer.finish_scrape(scrape, Ok(ScrapeUpdate::default()), jumped, &mut rng);
    }
    if second.announces.is_empty() {
        second = announcer.tick(jumped);
    }
    assert!(!second.announces.is_empty() && second.announces.len() <= 500);
    finish_all(&mut announcer, &second.announces, jumped);

    // -1h afterwards: the scheduler neither fires early nor freezes.
    let back = jumped - 3600;
    assert!(announcer.tick(back).announces.is_empty());
    assert!(announcer.tick(back + 300).announces.is_empty());
    let third = announcer.tick(back + 700);
    assert_eq!(third.announces.len(), second.announces.len());
    // Extreme timestamps must saturate rather than panic.
    let _ = announcer.tick(i64::MAX);
    let _ = announcer.tick(0);
    let _ = announcer.tick(i64::MIN);
}

#[test]
fn idle_seconds_never_negative_and_never_wraps() {
    let (started, active) = (1_700_000_000, 1_700_000_100);
    for act in [Activity::Seed, Activity::Download] {
        let normal = idle_seconds(act, started, active, active + 50);
        assert_eq!(normal, Some(50));
        // NTP -1h: clamped to zero idle.
        assert_eq!(idle_seconds(act, started, active, active - 3600), Some(0));
        // NTP +10y: large but finite and ordered.
        let ten_years = 10 * 365 * 24 * 3600;
        let jumped = idle_seconds(act, started, active, active + ten_years);
        assert_eq!(jumped, Some(ten_years));
        assert_eq!(idle_seconds(act, started, active, i64::MIN), Some(0));
        assert!(idle_seconds(act, started, active, i64::MAX).is_some_and(|secs| secs > 0));
    }
    assert_eq!(
        idle_seconds(Activity::Stopped, started, active, active),
        None
    );
}

#[test]
fn monotonic_idle_ignores_wall_clock_entirely() {
    let last = Some(5_000);
    assert_eq!(idle_seconds_mono(Activity::Seed, last, 65_000), Some(60));
    // The monotonic counter going "backwards" saturates to zero instead of wrapping.
    assert_eq!(idle_seconds_mono(Activity::Seed, last, 1_000), Some(0));
    assert_eq!(
        idle_seconds_mono(Activity::Seed, last, u64::MAX),
        idle_seconds_mono(Activity::Seed, last, u64::MAX)
    );
    assert!(idle_seconds_mono(Activity::Seed, last, u64::MAX).is_some_and(|secs| secs > 0));
    assert_eq!(idle_seconds_mono(Activity::Download, None, 10), None);
    assert_eq!(idle_seconds_mono(Activity::Stopped, last, 10), None);
}
