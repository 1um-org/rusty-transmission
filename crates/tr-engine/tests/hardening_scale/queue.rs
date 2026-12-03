use std::time::{Duration, Instant};

use tr_engine::torrent::TorrentId;
use tr_engine::torrent::queue::{QueueCandidate, QueueConfig, TorrentQueue};
use tr_engine::torrent::state::{Activity, QueueDirection};

use super::common::TestResult;

const N: u64 = 10_000;
const BOUND: Duration = Duration::from_secs(10);

fn filled() -> TorrentQueue {
    let mut queue = TorrentQueue::new();
    for id in 0..N {
        assert_eq!(queue.add(TorrentId(id)), id as usize);
    }
    queue
}

fn assert_consistent(queue: &TorrentQueue) {
    assert_eq!(queue.ids().len(), N as usize);
    for (pos, &id) in queue.ids().iter().enumerate() {
        assert_eq!(queue.get_pos(id), pos);
    }
    let mut sorted: Vec<u64> = queue.ids().iter().map(|id| id.0).collect();
    sorted.sort_unstable();
    assert!(
        sorted.iter().copied().eq(0..N),
        "ids must stay a permutation"
    );
}

#[test]
fn ten_thousand_queue_mutations_stay_consistent_and_fast() -> TestResult {
    let start = Instant::now();
    let mut queue = filled();
    assert_consistent(&queue);
    // Duplicate add keeps the original position.
    assert_eq!(queue.add(TorrentId(7)), 7);

    // Far set_pos moves, both directions.
    let changed = queue.set_pos(TorrentId(0), (N - 1) as usize);
    assert_eq!(changed.len(), N as usize);
    assert_eq!(queue.get_pos(TorrentId(0)), (N - 1) as usize);
    queue.set_pos(TorrentId(0), 0);
    assert_eq!(queue.get_pos(TorrentId(0)), 0);
    // Out-of-range clamps to the tail.
    queue.set_pos(TorrentId(5), usize::MAX);
    assert_eq!(queue.get_pos(TorrentId(5)), (N - 1) as usize);
    queue.set_pos(TorrentId(5), 5);

    // Many small moves.
    for id in (100..2_100).step_by(10) {
        queue.set_pos(TorrentId(id), (id + 3) as usize);
    }
    assert_consistent(&queue);

    // Batch edge moves keep relative order of the picked ids.
    let picked: Vec<TorrentId> = (0..N).filter(|n| n % 10 == 3).map(TorrentId).collect();
    queue.move_top(&picked);
    assert_consistent(&queue);
    assert!(
        queue
            .ids()
            .iter()
            .take(picked.len())
            .all(|id| id.0 % 10 == 3)
    );
    queue.move_bottom(&picked);
    assert_consistent(&queue);
    assert!(
        queue
            .ids()
            .iter()
            .rev()
            .take(picked.len())
            .all(|id| id.0 % 10 == 3)
    );
    assert!(queue.is_dirty());
    assert!(
        start.elapsed() < BOUND,
        "queue ops took {:?}",
        start.elapsed()
    );
    Ok(())
}

#[test]
fn next_queued_torrents_selects_by_queue_order_at_scale() -> TestResult {
    let mut queue = filled();
    // Reverse order of the first 10 ids so queue order differs from id order.
    for id in 0..10u64 {
        queue.set_pos(TorrentId(id), (N - 1 - id) as usize);
    }
    let candidates: Vec<QueueCandidate> = (0..N)
        .map(|id| QueueCandidate {
            id: TorrentId(id),
            activity: Activity::DownloadWait,
            is_queued: true,
            is_done: false,
            idle_secs: None,
        })
        .collect();
    let cfg = QueueConfig {
        download_queue_size: 5,
        ..QueueConfig::default()
    };
    let start = Instant::now();
    let next = queue.next_queued_torrents(QueueDirection::Down, &cfg, &candidates);
    assert!(start.elapsed() < BOUND);
    let expected: Vec<TorrentId> = (10..15).map(TorrentId).collect();
    assert_eq!(next, expected);
    // Seeding direction selects nothing: no done candidates and seed queue disabled → usize::MAX
    // slots but zero matching candidates.
    let up = queue.next_queued_torrents(QueueDirection::Up, &cfg, &candidates);
    assert!(up.is_empty());
    Ok(())
}
