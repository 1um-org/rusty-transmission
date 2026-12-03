//! Typestate transitions, activity derivation, and completion byte accounting.

use std::time::Instant;

use tr_codec::geometry::BlockInfo;

use super::{Activity, QueueDirection, TorrentFlags, VerifyState};
use crate::disk::MoveJournal;
use crate::error::TorrentError;
use crate::torrent::{Torrent, TorrentState};

/// Wall-clock disagreement beyond this many seconds defers to the monotonic clock.
const SKEW_SLACK_SECS: u64 = 3_600;

/// Active seconds from a wall delta, bounded by monotonic elapsed time (NTP steps).
pub fn active_secs(wall_delta: i64, started: Option<Instant>) -> u64 {
    let wall = wall_delta.max(0) as u64;
    match started {
        Some(at) => {
            let mono = at.elapsed().as_secs();
            if wall.abs_diff(mono) > SKEW_SLACK_SECS {
                mono
            } else {
                wall
            }
        }
        None => wall,
    }
}

pub fn set_state(s: &mut TorrentState, next: TorrentState) -> Result<(), TorrentError> {
    use TorrentState::{Queued, Relocating, Running, Stopped, Verifying};
    let ok = matches!(
        (&*s, &next),
        (Stopped | Queued, Running | Verifying | Relocating(_))
            | (Stopped, Queued)
            | (Queued, Stopped)
            | (Verifying, Stopped | Queued | Running)
            | (Running, Stopped | Verifying | Relocating(_))
            | (Relocating(_), Stopped)
    );
    if !ok {
        return Err(bad_transition("transition", s));
    }
    *s = next;
    Ok(())
}

pub fn finish_relocate(s: &mut TorrentState, resume: bool) -> Result<MoveJournal, TorrentError> {
    let prev = std::mem::replace(s, TorrentState::Stopped);
    if let TorrentState::Relocating(j) = prev {
        if resume {
            *s = TorrentState::Running;
        }
        Ok(j)
    } else {
        *s = prev;
        Err(bad_transition("finish_relocate", s))
    }
}

fn bad_transition(act: &str, s: &TorrentState) -> TorrentError {
    let name = match s {
        TorrentState::Stopped => "Stopped",
        TorrentState::Queued => "Queued",
        TorrentState::Verifying => "Verifying",
        TorrentState::Running => "Running",
        TorrentState::Relocating(_) => "Relocating",
    };
    TorrentError::InvalidState(format!("cannot {act} from {name}"))
}

pub fn derive_activity(
    s: &TorrentState,
    f: &TorrentFlags,
    d: bool,
    dl: bool,
    sd: bool,
) -> Activity {
    if f.verify_state == VerifyState::Active {
        return Activity::Check;
    }
    if f.verify_state == VerifyState::Queued {
        return Activity::CheckWait;
    }
    if matches!(s, TorrentState::Verifying) {
        return Activity::Check;
    }
    let (act, wait) = match d {
        true => (Activity::Seed, Activity::SeedWait),
        false => (Activity::Download, Activity::DownloadWait),
    };
    if matches!(s, TorrentState::Running) {
        return act;
    }
    if (f.is_queued || matches!(s, TorrentState::Queued)) && ((d && sd) || (!d && dl)) {
        return wait;
    }
    Activity::Stopped
}

pub const fn queue_direction(is_done: bool) -> QueueDirection {
    match is_done {
        true => QueueDirection::Up,
        false => QueueDirection::Down,
    }
}

pub fn is_complete(t: &Torrent) -> bool {
    t.has_metadata() && (t.blocks.block_count() == 0 || t.completed_blocks.has_all())
}

/// Completed bytes from the cached block count; no per-block loop.
pub fn has_total_bytes(t: &Torrent) -> u64 {
    let (n, b) = (t.blocks.block_count(), &t.completed_blocks);
    if !t.blocks.is_initialized() || n == 0 || b.has_none() {
        return 0;
    }
    if b.has_all() {
        return t.blocks.total_size();
    }
    let last = n.saturating_sub(1);
    let has_last = b.test(last as usize);
    let full = b.count().saturating_sub(usize::from(has_last)) as u64;
    let tail = u64::from(has_last) * u64::from(t.blocks.block_size_at(last));
    full.saturating_mul(u64::from(BlockInfo::BLOCK_SIZE))
        .saturating_add(tail)
}
