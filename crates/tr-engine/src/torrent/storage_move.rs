//! Relocation transitions for the torrent's storage location.

use std::path::{Path, PathBuf};

use super::{
    Outcome, bad_path, file_count, file_subpath, find_file, find_file_and_length, optional,
};
use crate::disk::cache::{BlockCache, BlockPool, BlockStorage};
use crate::disk::relocate::{RelocateOutcome, RelocateRequest, relocate_files};
use crate::disk::{ConfinedDir, MoveFileEntry, MoveJournal, MovePhase};
use crate::error::{EngineError, TorrentError};
use crate::seams::{PrivacyProfile, StorageRoots};
use crate::torrent::TorrentState;
use crate::torrent::state::{TorrentEntry, VerifyState, finish_relocate, set_state};
use crate::torrent::verify::VerifyQueue;

pub struct LocationRequest<'a> {
    pub target: &'a Path,
    pub move_data: bool,
    pub config_dir: &'a ConfinedDir,
    pub profile: PrivacyProfile,
    pub roots: Option<&'a StorageRoots>,
    pub now: i64,
}

pub struct LocationIo<'a> {
    pub cache: &'a mut BlockCache,
    pub pool: &'a mut BlockPool,
    pub storage: &'a mut dyn BlockStorage,
    pub verify: &'a mut VerifyQueue,
}

/// Searches the download directory before the incomplete directory for this file.
pub fn find_torrent_file(
    entry: &TorrentEntry,
    index: usize,
    profile: PrivacyProfile,
) -> Outcome<Option<(PathBuf, PathBuf)>> {
    let Some(file) = file_subpath(entry, index) else {
        return Ok(None);
    };
    for base in [
        entry.resume.download_dir.as_deref(),
        entry.resume.incomplete_dir.as_deref(),
    ]
    .into_iter()
    .flatten()
    .filter(|path| !path.is_empty())
    {
        if let Some(root) = optional(ConfinedDir::open_root(base, profile))?
            && let Some(path) = find_file(&root, Path::new(file), profile)?
        {
            return Ok(Some((base.into(), path)));
        }
    }
    Ok(None)
}

pub fn refresh_current_dir(
    entry: &TorrentEntry,
    profile: PrivacyProfile,
) -> Outcome<Option<PathBuf>> {
    let incomplete = entry
        .resume
        .incomplete_dir
        .as_deref()
        .filter(|path| !path.is_empty());
    if incomplete.is_some() {
        // Sparse torrents may lack file 0; any existing file identifies the live directory.
        for index in 0..file_count(entry) {
            if let Some((base, _)) = find_torrent_file(entry, index, profile)? {
                return Ok(Some(base));
            }
        }
    }
    Ok(incomplete
        .or(entry.resume.download_dir.as_deref())
        .map(PathBuf::from))
}

fn create_root(path: &Path, profile: PrivacyProfile) -> Outcome<ConfinedDir> {
    if let Some(dir) = optional(ConfinedDir::open_root(path, profile))? {
        return Ok(dir);
    }
    let absolute = std::path::absolute(path).map_err(EngineError::from)?;
    let root = Path::new("/");
    let relative = absolute.strip_prefix(root).map_err(|_| bad_path(path))?;
    Ok(ConfinedDir::open_root(root, profile)?.create_subdir_all(relative, profile)?)
}

pub fn set_location(
    entry: &mut TorrentEntry,
    request: LocationRequest<'_>,
    io: Option<LocationIo<'_>>,
) -> Outcome<Option<RelocateOutcome>> {
    let LocationRequest {
        target,
        move_data,
        config_dir,
        profile,
        roots,
        now,
    } = request;
    if target.as_os_str().is_empty() {
        return Ok(None);
    }
    if profile.is_strict() {
        roots
            .ok_or_else(|| EngineError::PathEscape(target.into()))?
            .validate(target)?;
    }
    let text = target.to_str().ok_or_else(|| bad_path(target))?;
    if !move_data {
        entry.resume.download_dir = Some(text.to_owned());
        entry.mark_edited(now);
        return Ok(None);
    }
    if matches!(entry.torrent.state, TorrentState::Relocating(_)) {
        return Err(TorrentError::InvalidState(
            "torrent is already relocating".into(),
        ));
    }
    let io =
        io.ok_or_else(|| TorrentError::InvalidState("relocation requires disk state".into()))?;
    let result =
        prepare_move(entry, io).and_then(|()| move_files(entry, target, config_dir, profile));
    match result {
        Ok(outcome) => {
            entry.resume.download_dir = Some(text.to_owned());
            entry.resume.incomplete_dir = None;
            entry.flags.local_error = None;
            entry.mark_edited(now);
            Ok(Some(outcome))
        }
        Err(error) => {
            entry.stop_entry(now)?;
            entry.flags.local_error = Some(error.to_string());
            Err(error)
        }
    }
}

fn prepare_move(entry: &mut TorrentEntry, io: LocationIo<'_>) -> Outcome<()> {
    let id = entry.torrent.id;
    io.cache.flush_torrent(io.pool, id.0, io.storage)?;
    io.storage.close_torrent_files(id.0);
    let aborted = io.verify.abort_torrent(id);
    let verifying = matches!(entry.torrent.state, TorrentState::Verifying);
    if verifying || aborted {
        entry.flags.verify_state = VerifyState::None;
        entry.torrent.verify_generation = entry.torrent.verify_generation.saturating_add(1);
    }
    if verifying {
        set_state(&mut entry.torrent.state, TorrentState::Stopped)?;
    }
    Ok(())
}

fn move_files(
    entry: &mut TorrentEntry,
    target: &Path,
    config_dir: &ConfinedDir,
    profile: PrivacyProfile,
) -> Outcome<RelocateOutcome> {
    let target = std::path::absolute(target).map_err(EngineError::from)?;
    let destination = create_root(&target, profile)?;
    let empty = RelocateOutcome::Moved {
        files_moved: 0,
        cross_fs: false,
    };
    let Some(source_path) = refresh_current_dir(entry, profile)? else {
        return Ok(empty);
    };
    let source_path = std::path::absolute(source_path).map_err(EngineError::from)?;
    let Some(source) = optional(ConfinedDir::open_root(&source_path, profile))? else {
        return Ok(empty);
    };
    let count = file_count(entry);
    let mut paths = Vec::new();
    let mut files = Vec::new();
    for subpath in (0..count).filter_map(|index| file_subpath(entry, index)) {
        if let Some((path, expected_len)) =
            find_file_and_length(&source, Path::new(subpath), profile)?
        {
            paths.push(path.clone());
            files.push(MoveFileEntry {
                source: path.clone(),
                destination: path,
                expected_len,
            });
        }
    }
    let info_hash = entry.torrent.info_hash;
    let previous = entry.torrent.state.clone();
    let journal = MoveJournal {
        info_hash,
        source_root: source_path.clone(),
        destination_root: target.clone(),
        files,
        phase: MovePhase::Copying,
    };
    set_state(&mut entry.torrent.state, TorrentState::Relocating(journal))?;
    let req = RelocateRequest {
        info_hash,
        source_root_path: &source_path,
        destination_root_path: &target,
        source_dir: &source,
        destination_dir: &destination,
        config_dir,
        files: &paths,
        profile,
    };
    let result = relocate_files(&req);
    finish_relocate(&mut entry.torrent.state, previous == TorrentState::Running)?;
    if previous == TorrentState::Queued && result.is_ok() {
        set_state(&mut entry.torrent.state, TorrentState::Queued)?;
    }
    result.map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::torrent::torrent_core_tests::{TempDir, ih, meta};
    use crate::torrent::{Torrent, TorrentId};

    #[test]
    fn refresh_finds_sparse_torrent_without_index_zero() -> Result<(), Box<dyn std::error::Error>> {
        let tmp = TempDir::new("sparse-move")?;
        fs::write(tmp.0.join("b.bin"), b"data")?;
        let m = meta(
            4,
            "n",
            16_384,
            &[("a.bin", &[1u8; 8]), ("b.bin", &[2u8; 4])],
        );
        let torrent = Torrent::from_metainfo(TorrentId(1), m)?;
        let mut entry = TorrentEntry::new(torrent, "/nonexistent-dl".into(), None, 0);
        let live = tmp.0.to_string_lossy().into_owned();
        entry.resume.incomplete_dir = Some(live.clone());
        let found = refresh_current_dir(&entry, PrivacyProfile::UpstreamCompat)?;
        assert_eq!(found, Some(PathBuf::from(live)));
        assert_eq!(ih(4), entry.torrent.info_hash);
        Ok(())
    }
}
