//! Do-not-download files: `.part` suffixing, completeness rechecks, and seed limits.

use std::path::Path;

use tr_engine::disk::ConfinedDir;
use tr_engine::disk::open_files::OpenFiles;
use tr_engine::torrent::TorrentId;
use tr_engine::torrent::completion::{
    Completeness, CompletionAction, CompletionCheck, CompletionIo, completeness,
    on_piece_completed, recheck_completeness,
};
use tr_engine::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use tr_engine::torrent::limits::{
    SeedLimitReason, SeedLimitState, SessionLimitValues, TorrentLimits,
};
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::storage_loc::{file_wanted, set_files_wanted};

use super::common::{Built, COMPAT, Fixture, TestResult, build, pattern};

pub const PIECE: u32 = 32 * 1024;

/// Two single-piece files: `a` (piece 0) and `b` (piece 1).
pub fn two_files() -> TestResult<Built> {
    let files = [
        ("a.bin", pattern(PIECE as usize, 1)),
        ("b.bin", pattern(PIECE as usize, 2)),
    ];
    build("pair", &files, PIECE)
}

pub fn lifecycle_with(
    fixture: &Fixture,
    built: &Built,
) -> TestResult<(TorrentLifecycle, TorrentId)> {
    let mut lifecycle = TorrentLifecycle::default();
    let id = lifecycle.add(AddTorrentParams {
        info_hash: built.hash,
        metainfo: Some(built.meta.clone()),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: fixture.download.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 10,
        has_local_data_override: Some(true),
    })?;
    Ok((lifecycle, id))
}

fn check(previous: Completeness, dir: &Path) -> CompletionCheck<'_> {
    CompletionCheck {
        previous,
        verify_when_complete: false,
        just_verified: false,
        downloaded_this_session: 0,
        current_dir: dir,
        now: 50,
    }
}

fn entry_mut(lifecycle: &mut TorrentLifecycle, id: TorrentId) -> TestResult<&mut TorrentEntry> {
    Ok(lifecycle.torrents.get_mut(&id).ok_or("missing entry")?)
}

fn exists(fixture: &Fixture, rel: &str) -> bool {
    fixture.download.join(rel).exists()
}

#[test]
fn unwanted_file_keeps_part_suffix_while_wanted_file_is_renamed() -> TestResult {
    let fixture = Fixture::new("dnd-part")?;
    let built = two_files()?;
    built.write_payload(&fixture, ".part")?;
    let (mut lifecycle, id) = lifecycle_with(&fixture, &built)?;
    let root = ConfinedDir::open_root(&fixture.download, COMPAT)?;
    let io = CompletionIo {
        root: &root,
        profile: COMPAT,
        rename_partial_files: true,
        now: 20,
    };
    let entry = entry_mut(&mut lifecycle, id)?;
    assert!(set_files_wanted(entry, &[1], false)?);
    assert!(file_wanted(entry, 0) && !file_wanted(entry, 1));
    let mut files = OpenFiles::new();
    let done = on_piece_completed(entry, 0, &mut files, io, || Ok(()))?;
    assert_eq!(done.completed_files, vec![0]);
    assert!(exists(&fixture, "pair/a.bin"));
    assert!(!exists(&fixture, "pair/a.bin.part"));
    // The unwanted file never completes, so it keeps its `.part` suffix.
    assert!(exists(&fixture, "pair/b.bin.part"));
    assert!(!exists(&fixture, "pair/b.bin"));
    Ok(())
}

#[test]
fn recheck_completeness_tracks_wanted_set_in_both_directions() -> TestResult {
    let fixture = Fixture::new("dnd-recheck")?;
    let built = two_files()?;
    built.write_payload(&fixture, ".part")?;
    let (mut lifecycle, id) = lifecycle_with(&fixture, &built)?;
    let root = ConfinedDir::open_root(&fixture.download, COMPAT)?;
    let io = CompletionIo {
        root: &root,
        profile: COMPAT,
        rename_partial_files: true,
        now: 20,
    };
    let entry = entry_mut(&mut lifecycle, id)?;
    let mut files = OpenFiles::new();
    on_piece_completed(entry, 0, &mut files, io, || Ok(()))?;
    assert_eq!(completeness(entry), Completeness::Leech);
    let dir = fixture.download.clone();
    // Nothing changed yet: no actions.
    assert!(recheck_completeness(entry, check(Completeness::Leech, &dir)).is_empty());

    assert!(set_files_wanted(entry, &[1], false)?);
    assert_eq!(completeness(entry), Completeness::PartialSeed);
    let actions = recheck_completeness(entry, check(Completeness::Leech, &dir));
    assert!(actions.contains(&CompletionAction::SaveResume));
    assert!(actions.iter().any(|a| matches!(
        a,
        CompletionAction::Changed {
            completeness: Completeness::PartialSeed,
            ..
        }
    )));
    assert!(
        actions
            .iter()
            .any(|a| matches!(a, CompletionAction::Done { .. }))
    );
    assert!(entry.resume.done_date.is_some());

    // Wanting the file again demotes the torrent back to a leech without a done event.
    assert!(set_files_wanted(entry, &[1], true)?);
    assert_eq!(completeness(entry), Completeness::Leech);
    let actions = recheck_completeness(entry, check(Completeness::PartialSeed, &dir));
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, CompletionAction::Done { .. }))
    );
    assert!(actions.iter().any(|a| matches!(
        a,
        CompletionAction::Changed {
            completeness: Completeness::Leech,
            ..
        }
    )));
    Ok(())
}

fn wanted_bytes(entry: &TorrentEntry) -> u64 {
    entry.torrent.metainfo.as_ref().map_or(0, |meta| {
        meta.files
            .iter()
            .enumerate()
            .filter(|(index, _)| file_wanted(entry, *index))
            .map(|(_, file)| file.length)
            .sum()
    })
}

#[test]
fn seed_limit_applies_only_once_the_wanted_files_are_done() -> TestResult {
    let fixture = Fixture::new("dnd-seed")?;
    let built = two_files()?;
    built.write_payload(&fixture, ".part")?;
    let (mut lifecycle, id) = lifecycle_with(&fixture, &built)?;
    let root = ConfinedDir::open_root(&fixture.download, COMPAT)?;
    let io = CompletionIo {
        root: &root,
        profile: COMPAT,
        rename_partial_files: true,
        now: 20,
    };
    let entry = entry_mut(&mut lifecycle, id)?;
    let mut files = OpenFiles::new();
    on_piece_completed(entry, 0, &mut files, io, || Ok(()))?;
    let limits = TorrentLimits::from_resume(
        &entry.resume,
        SessionLimitValues {
            seed_ratio: 1.0,
            ..SessionLimitValues::default()
        },
    );
    let state = |entry: &TorrentEntry| SeedLimitState {
        running: true,
        stopping: false,
        done: completeness(entry) != Completeness::Leech,
        uploaded_ever: u64::from(PIECE),
        size_when_done: wanted_bytes(entry),
        idle_seconds: None,
    };
    // Still leeching file b: the ratio limit must not stop the torrent.
    assert_eq!(wanted_bytes(entry), u64::from(PIECE) * 2);
    assert_eq!(limits.stop_seed_reason(Some(1.0), None, state(entry)), None);
    // Marking b unwanted shrinks size-when-done, so uploading one file reaches ratio 1.0.
    assert!(set_files_wanted(entry, &[1], false)?);
    assert_eq!(wanted_bytes(entry), u64::from(PIECE));
    assert_eq!(
        limits.stop_seed_reason(Some(1.0), None, state(entry)),
        Some(SeedLimitReason::Ratio)
    );
    Ok(())
}
