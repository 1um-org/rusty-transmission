//! Resume snapshot and normalization helpers for `TorrentEntry`.

use std::time::Instant;

use tr_codec::resume::ResumeData;

use super::{TorrentEntry, active_secs};
use crate::torrent::TorrentState;
use crate::torrent::queue::QueueConfig;
use crate::torrent::state::Activity;

pub(super) fn snapshot_entry_resume(entry: &TorrentEntry) -> ResumeData {
    let (mut out, t) = (entry.resume.clone(), &entry.torrent);
    out.paused = Some(!entry.flags.start_when_stable);
    out.pieces = (!t.checked_pieces.is_empty()).then(|| t.checked_pieces.clone());
    out.blocks = (!t.completed_blocks.is_empty()).then(|| t.completed_blocks.clone());
    let (start, now) = (entry.date_started, unix_now());
    if t.state == TorrentState::Running && start > 0 {
        let done = out.done_date.unwrap_or_default();
        let seed = if done == 0 {
            0
        } else {
            now.saturating_sub(done.max(start))
        };
        let down = match done {
            0 => now.saturating_sub(start),
            d if d > start => d.saturating_sub(start),
            _ => 0,
        };
        for (dst, d) in [
            (&mut out.seconds_downloading, down),
            (&mut out.seconds_seeding, seed),
        ] {
            if d > 0 {
                *dst = Some(
                    dst.unwrap_or(0)
                        .saturating_add(active_secs(d, entry.started_mono)),
                );
            }
        }
    }
    normalize_resume_defaults(&mut out);
    out
}

/// A torrent that was stalled before a restart stays stalled until it moves data again.
pub(super) fn restored_stall_secs(
    entry: &TorrentEntry,
    act: Activity,
    cfg: &QueueConfig,
) -> Option<i64> {
    let restored = entry.resume.queue_stalled == Some(true)
        && entry.flags.last_active_instant.is_none()
        && matches!(act, Activity::Download | Activity::Seed);
    // Past the limit for the strict `isStalled` comparison too.
    let secs = cfg
        .queue_stalled_minutes
        .saturating_mul(60)
        .saturating_add(1);
    restored.then(|| i64::try_from(secs).unwrap_or(i64::MAX))
}

pub(super) fn elapsed_ms(i: Instant) -> u64 {
    u64::try_from(i.elapsed().as_millis()).unwrap_or(u64::MAX)
}

pub(super) fn normalize_resume_defaults(r: &mut ResumeData) {
    if r.dnd.iter().all(|&b| !b) {
        r.dnd = Vec::new();
    }
    if r.file_priorities.iter().all(|&p| p == 0) {
        r.file_priorities = Vec::new();
    }
}

fn unix_now() -> i64 {
    let d = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok();
    d.and_then(|d| i64::try_from(d.as_secs()).ok()).unwrap_or(0)
}
