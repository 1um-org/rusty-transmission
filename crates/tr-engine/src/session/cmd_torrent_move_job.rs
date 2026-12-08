#![forbid(unsafe_code)]

use super::{MoveResult, MoveTicket, command_error, invalid};
use crate::disk::ConfinedDir;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout, is_pad_path};
use crate::disk::open_files::{OpenFiles, OpenFilesDeltas};
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{RelocateOutcome, RelocateRequest, relocate_files};
use crate::error::EngineError;
use crate::seams::{PrivacyProfile, StorageRoots};
use crate::session::on_io::{ReadyLayout, stat_stamp};
use crate::torrent::state::FileStamp;
use crate::torrent::storage_loc::{find_file, with_part_suffix};
use bytes::Bytes;
use std::io;
use std::path::{Path, PathBuf};
use tr_codec::geometry::{BlockInfo, FilePieceMap};

pub(in crate::session) struct MoveJob {
    pub(super) config_dir: ConfinedDir,
    pub(super) target: PathBuf,
    pub(super) profile: PrivacyProfile,
    pub(super) roots: StorageRoots,
    pub(super) work: Vec<MoveWork>,
}

pub(super) struct MoveWork {
    pub(super) download: Option<PathBuf>,
    pub(super) incomplete: Option<PathBuf>,
    pub(super) is_done: bool,
    pub(super) paths: Vec<PathBuf>,
    pub(super) pieces: Option<FilePieceMap>,
    pub(super) preallocation: Preallocation,
    pub(super) rename_partial: bool,
    pub(super) blocks: Vec<(u32, Bytes)>,
    pub(super) ticket: MoveTicket,
}

impl MoveJob {
    pub(in crate::session) fn run(self) -> (Result<Vec<MoveResult>, EngineError>, OpenFilesDeltas) {
        let mut deltas = OpenFilesDeltas::default();
        let res = (|| {
            if self.profile.is_strict() {
                self.roots.validate(&self.target)?;
                for w in &self.work {
                    for p in [&w.download, &w.incomplete].into_iter().flatten() {
                        self.roots.validate(p)?;
                    }
                }
            }
            if !self.target.is_absolute() {
                return Err(invalid("path is not absolute"));
            }
            Ok(self
                .work
                .iter()
                .map(|w| w.relocate(&self, &mut deltas))
                .collect())
        })();
        (res, deltas)
    }
}

impl MoveWork {
    /// Retries on ENOENT: a concurrent `.part` strip may rename a file between probe and move.
    fn relocate(&self, job: &MoveJob, deltas: &mut OpenFilesDeltas) -> MoveResult {
        let mut result = self.relocate_once(job, deltas);
        for _ in 0..3 {
            match &result {
                Err(error) if error.errno == Some(2) => result = self.relocate_once(job, deltas),
                _ => break,
            }
        }
        result
    }

    fn relocate_once(&self, job: &MoveJob, deltas: &mut OpenFilesDeltas) -> MoveResult {
        let target = &self.ticket.journal.destination_root;
        let map_e = |e| self.ticket.error(e);
        let destination = open_or_create_dir(target, job.profile, &job.roots).map_err(map_e)?;
        let Some((base, dir)) = self.find_source(job).map_err(map_e)? else {
            let moved = RelocateOutcome::Moved {
                files_moved: 0,
                cross_fs: false,
            };
            return Ok((moved, Vec::new()));
        };
        self.flush_blocks(job, &dir, deltas).map_err(map_e)?;
        let raw = self.existing_paths(&dir, job.profile).map_err(map_e)?;
        let paths: Vec<_> = raw.into_iter().flatten().collect();
        let outcome = relocate_files(&RelocateRequest {
            info_hash: self.ticket.journal.info_hash,
            source_root_path: base,
            destination_root_path: target,
            source_dir: &dir,
            destination_dir: &destination,
            config_dir: &job.config_dir,
            files: &paths,
            profile: job.profile,
        })?;
        let stamps = crate::torrent::state::stamp_dir_files(&destination, &self.paths, job.profile);
        Ok((outcome, stamps))
    }

    fn existing_paths(
        &self,
        dir: &ConfinedDir,
        profile: PrivacyProfile,
    ) -> Result<Vec<Option<PathBuf>>, EngineError> {
        self.paths
            .iter()
            .map(|p| match is_pad_path(p) {
                true => Ok(None),
                false => find_file(dir, p, profile).map_err(command_error),
            })
            .collect()
    }

    fn flush_blocks(
        &self,
        job: &MoveJob,
        dir: &ConfinedDir,
        deltas: &mut OpenFilesDeltas,
    ) -> Result<(), EngineError> {
        if self.blocks.is_empty() {
            return Ok(());
        }
        let pieces = self
            .pieces
            .as_ref()
            .ok_or_else(|| io::Error::other("cached move has no file layout"))?;
        let paths: Vec<_> = self
            .existing_paths(dir, job.profile)?
            .into_iter()
            .zip(&self.paths)
            .map(|(ex, p)| match ex {
                _ if is_pad_path(p) => PathBuf::new(),
                Some(path) => path,
                None if self.rename_partial => with_part_suffix(p),
                None => p.clone(),
            })
            .collect();
        let id = self.ticket.id.0;
        let mut open_files = OpenFiles::new();
        let mut storage = TorrentDiskIo {
            open_files: &mut open_files,
            resolve: |key| {
                (key == id).then_some(TorrentFileLayout {
                    root: dir,
                    file_pieces: pieces,
                    paths: &paths,
                    preallocation: self.preallocation,
                    profile: job.profile,
                })
            },
        };
        let bs = u64::from(BlockInfo::BLOCK_SIZE);
        let res = self
            .blocks
            .iter()
            .try_for_each(|(b, d)| storage.write_torrent_bytes(id, u64::from(*b) * bs, d));
        deltas.fold(open_files.take_deltas());
        res
    }

    /// Probes every file so a missing or skipped first file cannot hide the source root.
    fn has_any_file(
        &self,
        dir: &ConfinedDir,
        profile: PrivacyProfile,
    ) -> Result<bool, EngineError> {
        for path in self.paths.iter().filter(|p| !is_pad_path(p)) {
            if find_file(dir, path, profile)
                .map_err(command_error)?
                .is_some()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn find_source(&self, job: &MoveJob) -> Result<Option<(&Path, ConfinedDir)>, EngineError> {
        let [first, second] = match self.is_done {
            true => [self.download.as_deref(), self.incomplete.as_deref()],
            false => [self.incomplete.as_deref(), self.download.as_deref()],
        };
        let mut fallback = None;
        for path in [first, second].into_iter().flatten() {
            if job.profile.is_strict() {
                job.roots.validate(path)?;
            }
            let Some(dir) = open_dir(path, job.profile)? else {
                continue;
            };
            if self.has_any_file(&dir, job.profile)? {
                return Ok(Some((path, dir)));
            }
            if first == Some(path) || first.is_none() {
                fallback = Some((path, dir));
            }
        }
        if fallback.is_none() && !self.blocks.is_empty() {
            let base = first
                .or(second)
                .ok_or_else(|| io::Error::other("cached move has no source root"))?;
            fallback = Some((base, open_or_create_dir(base, job.profile, &job.roots)?));
        }
        Ok(fallback)
    }
}

pub(in crate::session) fn open_or_create_dir(
    path: &Path,
    profile: PrivacyProfile,
    roots: &StorageRoots,
) -> Result<ConfinedDir, EngineError> {
    if profile.is_strict() {
        roots.validate(path)?;
    }
    if let Some(dir) = open_dir(path, profile)? {
        return Ok(dir);
    }
    let root = Path::new("/");
    let relative = path
        .strip_prefix(root)
        .map_err(|_| EngineError::PathEscape(path.into()))?;
    ConfinedDir::open_root(root, profile)?.create_subdir_all(relative, profile)
}

fn open_dir(path: &Path, profile: PrivacyProfile) -> Result<Option<ConfinedDir>, EngineError> {
    match ConfinedDir::open_root(path, profile) {
        Ok(dir) => Ok(Some(dir)),
        Err(EngineError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn stamp_written_files(
    id: u64,
    writes: &[(u32, Bytes)],
    ready: &ReadyLayout,
    root: &ConfinedDir,
    open_files: &mut OpenFiles,
    profile: PrivacyProfile,
) -> Vec<(usize, FileStamp)> {
    const BLOCK_BYTES: u64 = BlockInfo::BLOCK_SIZE as u64;
    if writes.is_empty() {
        return Vec::new();
    }
    let stamp_one = |idx: usize, open_files: &mut OpenFiles| {
        open_files
            .get_cached(id, idx as u32, false)
            .and_then(|fd| fd.as_file().metadata().ok())
            .map(|m| FileStamp::from_meta(&m))
            .or_else(|| {
                ready
                    .paths
                    .get(idx)
                    .filter(|p| !is_pad_path(p))
                    .and_then(|p| stat_stamp(root, p, profile))
            })
    };
    if ready.file_pieces.file_count() == 1 {
        return stamp_one(0, open_files).map_or_else(Vec::new, |s| vec![(0, s)]);
    }
    let mut touched = std::collections::BTreeSet::new();
    for (blk, data) in writes {
        let (mut off, mut rem) = (u64::from(*blk) * BLOCK_BYTES, data.len());
        while let Some((idx, foff)) = (rem > 0)
            .then(|| ready.file_pieces.file_offset(off))
            .flatten()
            && let Some(sp) = ready.file_pieces.byte_span_for_file(idx)
        {
            let take = sp.end.saturating_sub(sp.begin + foff).min(rem as u64) as usize;
            if take == 0 {
                break;
            }
            touched.insert(idx);
            (off, rem) = (off + take as u64, rem - take);
        }
    }
    touched
        .into_iter()
        .filter_map(|idx| stamp_one(idx, open_files).map(|s| (idx, s)))
        .collect()
}

#[path = "cmd_torrent_wire_job.rs"]
mod cmd_torrent_wire_job;
pub(in crate::session) use cmd_torrent_wire_job::{
    CompleteMove, DiskWorker, WireDiskItem, WireDiskJob,
};
