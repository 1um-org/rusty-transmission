use std::time::Instant;

use super::*;

#[test]
fn ten_thousand_queue_ops_are_fast() {
    let mut q = TorrentQueue::new();
    let ids: Vec<TorrentId> = (1..=10_000).map(TorrentId).collect();
    let start = Instant::now();
    for &id in &ids {
        q.add(id);
    }
    for &id in &ids {
        assert_ne!(q.get_pos(id), MAX_QUEUE_POSITION);
    }
    let (low, high) = ids.split_at(5_000);
    q.move_top(high);
    q.move_bottom(low.get(..2_500).unwrap_or_default());
    assert_eq!(q.ids().first(), Some(&TorrentId(5_001)));
    assert_eq!(q.ids().last(), Some(&TorrentId(2_500)));
    assert_eq!(q.get_pos(TorrentId(5_002)), 1);
    assert!(start.elapsed().as_millis() < 500);
}

#[test]
fn monotonic_idle_ignores_wall_clock_jump() {
    let ten_years = 10 * 365 * 86_400;
    let wall = idle_seconds(Activity::Download, 1_000, 0, 1_000 + ten_years);
    assert_eq!(wall, Some(ten_years));
    assert_eq!(
        idle_seconds_mono(Activity::Download, Some(5_000), 65_000),
        Some(60)
    );
    assert_eq!(idle_seconds_mono(Activity::Stopped, Some(0), 9), None);
    assert_eq!(idle_seconds(Activity::Seed, 1_000, 0, i64::MIN), Some(0));
}
