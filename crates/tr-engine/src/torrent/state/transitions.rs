//! Typestate transitions, activity derivation, and completion byte accounting.

use std::time::Instant;

use tr_codec::geometry::BlockInfo;

use super::{Activity, QueueDirection, TorrentEntry, TorrentFlags, VerifyState};
use crate::disk::MoveJournal;
use crate::error::TorrentError;
use crate::torrent::completion::{Completeness, completeness};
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

/// True when the torrent has metadata and every wanted file is complete (`Seed` or `PartialSeed`).
pub fn is_done(entry: &TorrentEntry) -> bool {
    if is_complete(&entry.torrent) {
        return true;
    }
    if !entry.resume.dnd.iter().any(|&dnd| dnd) {
        return false;
    }
    completeness(entry) != Completeness::Leech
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

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use tr_codec::bitfield::Bitfield;
    use tr_codec::resume::ResumeData;

    use super::{Activity, is_complete, is_done};
    use crate::seams::PrivacyProfile;
    use crate::torrent::queue::QueueConfig;
    use crate::torrent::state::TorrentEntry;
    use crate::torrent::storage_loc::{find_torrent_file, refresh_current_dir};
    use crate::torrent::torrent_core_tests::{TempDir, TestResult, ih, meta};
    use crate::torrent::{Torrent, TorrentId, TorrentState};

    const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

    #[test]
    fn is_done_handles_partial_seed_with_dnd_activity_and_seeding_time() -> TestResult {
        let cfg = QueueConfig::default();
        let mut mag = TorrentEntry::new(
            Torrent::from_magnet(TorrentId(1), ih(1)),
            "/dl".into(),
            None,
            10,
        );
        mag.resume.dnd = vec![true];
        assert!(!is_complete(&mag.torrent) && !is_done(&mag));

        let m = meta(
            2,
            "pair",
            16_384,
            &[("a.bin", &[1u8; 16_384]), ("b.bin", &[2u8; 16_384])],
        );
        let mut entry = TorrentEntry::new(
            Torrent::from_metainfo(TorrentId(2), m)?,
            "/dl".into(),
            None,
            10,
        );
        entry.torrent.state = TorrentState::Running;
        entry.mark_started(100);
        entry.torrent.completed_blocks.set(0, true);
        assert!(!is_complete(&entry.torrent) && !is_done(&entry));
        assert_eq!(entry.activity(&cfg), Activity::Download);
        assert!(!entry.to_candidate(&cfg, 120).is_done);

        // Marking the incomplete second file DND promotes the torrent to PartialSeed (`is_done`).
        entry.resume.dnd = vec![false, true];
        assert!(!is_complete(&entry.torrent));
        assert!(is_done(&entry));
        assert_eq!(entry.activity(&cfg), Activity::Seed);
        let cand = entry.to_candidate(&cfg, 120);
        assert!(cand.is_done && cand.activity == Activity::Seed);

        entry.stop_entry(150)?;
        assert_eq!(entry.resume.seconds_seeding, Some(50));
        assert_eq!(entry.resume.seconds_downloading, None);

        // All files marked DND with zero blocks downloaded is also PartialSeed (`is_done`).
        entry.torrent.completed_blocks.set(0, false);
        entry.resume.dnd = vec![true, true];
        assert!(!is_complete(&entry.torrent) && is_done(&entry));
        Ok(())
    }

    #[test]
    fn apply_resume_data_honors_incomplete_dir_and_never_resurrects_global() -> TestResult {
        let m = meta(3, "solo", 16_384, &[("solo.bin", &[3u8; 16_384])]);
        let mut no_resurrect = TorrentEntry::new(
            Torrent::from_metainfo(TorrentId(3), m.clone())?,
            "/dl".into(),
            Some("/global-inc".into()),
            10,
        );
        no_resurrect.apply_resume_data(
            ResumeData {
                download_dir: Some("/dl".into()),
                incomplete_dir: None,
                ..Default::default()
            },
            false,
        );
        assert_eq!(no_resurrect.resume.incomplete_dir, None);

        let mut all_blocks = Bitfield::new(1);
        all_blocks.set_has_all();
        let mut keep_inc = TorrentEntry::new(
            Torrent::from_metainfo(TorrentId(4), m)?,
            "/dl".into(),
            None,
            10,
        );
        keep_inc.apply_resume_data(
            ResumeData {
                download_dir: Some("/dl".into()),
                incomplete_dir: Some("/custom-inc".into()),
                blocks: Some(all_blocks),
                ..Default::default()
            },
            false,
        );
        assert!(is_done(&keep_inc));
        assert_eq!(
            keep_inc.resume.incomplete_dir.as_deref(),
            Some("/custom-inc")
        );
        Ok(())
    }

    #[test]
    fn find_torrent_file_probes_incomplete_dir_before_download_dir() -> TestResult {
        let dl = TempDir::new("probe-dl")?;
        let inc = TempDir::new("probe-inc")?;
        fs::write(dl.0.join("a.bin"), b"stale-dl")?;
        fs::write(inc.0.join("a.bin"), b"active-inc")?;
        let m = meta(5, "a", 16_384, &[("a.bin", b"data")]);
        let entry = TorrentEntry::new(
            Torrent::from_metainfo(TorrentId(5), m)?,
            dl.0.to_string_lossy().into_owned(),
            Some(inc.0.to_string_lossy().into_owned()),
            10,
        );
        assert_eq!(
            find_torrent_file(&entry, 0, COMPAT)?,
            Some((inc.0.clone(), PathBuf::from("a.bin")))
        );
        assert_eq!(refresh_current_dir(&entry, COMPAT)?, Some(inc.0.clone()));

        fs::remove_file(inc.0.join("a.bin"))?;
        assert_eq!(
            find_torrent_file(&entry, 0, COMPAT)?,
            Some((dl.0.clone(), PathBuf::from("a.bin")))
        );
        assert_eq!(refresh_current_dir(&entry, COMPAT)?, Some(dl.0.clone()));
        Ok(())
    }
}
