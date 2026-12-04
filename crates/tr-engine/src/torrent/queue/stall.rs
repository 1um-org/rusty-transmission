//! Stall thresholds, idle accounting, and free-slot counting for the torrent queue.

use super::{QueueCandidate, QueueConfig};
use crate::torrent::state::{Activity, QueueDirection};

/// Queue slot counting uses `>=` (`session.cc:688-693`).
pub fn is_stalled_for_queue(idle_secs: Option<i64>, enabled: bool, minutes: u64) -> bool {
    let limit = minutes.saturating_mul(60);
    enabled && idle_secs.is_some_and(|s| s >= 0 && (s as u64) >= limit)
}

/// `tr_stat.isStalled` uses strict `>` (`torrent.cc:1279-1282`).
pub fn is_stalled_stat(idle_secs: Option<i64>, enabled: bool, minutes: u64) -> bool {
    let limit = minutes.saturating_mul(60);
    enabled && idle_secs.is_some_and(|s| s >= 0 && (s as u64) > limit)
}

/// Wall-clock idle seconds; saturating, never negative.
pub fn idle_seconds(act: Activity, started: i64, active: i64, now: i64) -> Option<i64> {
    if !matches!(act, Activity::Download | Activity::Seed) {
        return None;
    }
    let last = started.max(active);
    (last > 0).then(|| now.saturating_sub(last).max(0))
}

/// Idle seconds from monotonic milliseconds, immune to wall-clock steps.
pub fn idle_seconds_mono(act: Activity, last_active_ms: Option<u64>, now_ms: u64) -> Option<i64> {
    if !matches!(act, Activity::Download | Activity::Seed) {
        return None;
    }
    let secs = now_ms.saturating_sub(last_active_ms?) / 1000;
    Some(i64::try_from(secs).unwrap_or(i64::MAX))
}

/// Idle seconds for queue stall checks: monotonic when a `(last_ms, now_ms)` anchor
/// is available, so a wall-clock jump cannot flip active torrents to stalled.
/// Falls back to wall-clock accounting only when no monotonic anchor exists.
pub fn queue_idle_secs(
    act: Activity,
    started: i64,
    active: i64,
    wall_now: i64,
    mono: Option<(u64, u64)>,
) -> Option<i64> {
    match mono {
        Some((last_ms, now_ms)) => idle_seconds_mono(act, Some(last_ms), now_ms),
        None => idle_seconds(act, started, active, wall_now),
    }
}

pub fn count_queue_free_slots(
    dir: QueueDirection,
    cfg: &QueueConfig,
    torrents: &[QueueCandidate],
) -> usize {
    let (enabled, max_slots, target) = match dir {
        QueueDirection::Up => (cfg.seed_queue_enabled, cfg.seed_queue_size, Activity::Seed),
        QueueDirection::Down => (
            cfg.download_queue_enabled,
            cfg.download_queue_size,
            Activity::Download,
        ),
    };
    if !enabled {
        return usize::MAX;
    }
    let active = torrents
        .iter()
        .filter(|t| {
            t.activity == target
                && !is_stalled_for_queue(
                    t.idle_secs,
                    cfg.queue_stalled_enabled,
                    cfg.queue_stalled_minutes,
                )
        })
        .count();
    max_slots.saturating_sub(active)
}

#[cfg(test)]
mod stall_tests {
    use super::*;

    #[test]
    fn wall_clock_jump_does_not_stall_active_torrent() {
        // Monotonic anchor: active 10 s ago. Wall clock jumped forward by a day.
        let secs = queue_idle_secs(Activity::Download, 1, 1, 1 + 86_400, Some((0, 10_000)));
        assert_eq!(secs, Some(10));
        assert!(!is_stalled_for_queue(secs, true, 5));
    }

    #[test]
    fn wall_clock_fallback_when_no_monotonic_anchor() {
        let secs = queue_idle_secs(Activity::Seed, 100, 200, 500, None);
        assert_eq!(secs, Some(300));
        assert_eq!(
            queue_idle_secs(Activity::Stopped, 1, 1, 9, Some((0, 9))),
            None
        );
    }
}
