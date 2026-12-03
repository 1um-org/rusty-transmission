#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use tr_codec::geometry::{BlockInfo, FilePieceMap};

use crate::disk::ConfinedDir;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::OpenFiles;
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{RelocateOutcome, RelocateRequest, relocate_files};
use crate::error::EngineError;
use crate::seams::{PrivacyProfile, StorageRoots};
use crate::session::on_io::{LayoutSpec, ReadyLayout, resolve_layout};
use crate::session::scripts::{CheckedPiece, PieceCheck};
use crate::torrent::TorrentId;
use crate::torrent::storage_loc::{find_file, with_part_suffix};

use super::{MoveResult, MoveTicket, command_error, invalid};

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
    pub(super) paths: Vec<PathBuf>,
    pub(super) pieces: Option<FilePieceMap>,
    pub(super) preallocation: Preallocation,
    pub(super) rename_partial: bool,
    pub(super) blocks: Vec<(u32, Bytes)>,
    pub(super) ticket: MoveTicket,
}

impl MoveJob {
    pub(in crate::session) fn run(self) -> Result<Vec<MoveResult>, EngineError> {
        if self.profile.is_strict() {
            self.roots.validate(&self.target)?;
            for work in &self.work {
                for path in [&work.download, &work.incomplete].into_iter().flatten() {
                    self.roots.validate(path)?;
                }
            }
        }
        if !self.target.is_absolute() {
            return Err(invalid("path is not absolute"));
        }
        Ok(self.work.iter().map(|work| work.relocate(&self)).collect())
    }
}

impl MoveWork {
    fn relocate(&self, job: &MoveJob) -> MoveResult {
        let target = &self.ticket.journal.destination_root;
        let destination = open_or_create(job, target).map_err(|error| self.ticket.error(error))?;
        let source = self
            .find_source(job)
            .map_err(|error| self.ticket.error(error))?;
        let Some((base, dir)) = source else {
            return Ok(RelocateOutcome::Moved {
                files_moved: 0,
                cross_fs: false,
            });
        };
        self.flush_blocks(job, &dir)
            .map_err(|error| self.ticket.error(error))?;
        let paths = self
            .existing_paths(&dir, job.profile)
            .map_err(|error| self.ticket.error(error))?;
        let paths: Vec<_> = paths.into_iter().flatten().collect();
        relocate_files(&RelocateRequest {
            info_hash: self.ticket.journal.info_hash,
            source_root_path: base,
            destination_root_path: target,
            source_dir: &dir,
            destination_dir: &destination,
            config_dir: &job.config_dir,
            files: &paths,
            profile: job.profile,
        })
    }

    fn existing_paths(
        &self,
        dir: &ConfinedDir,
        profile: PrivacyProfile,
    ) -> Result<Vec<Option<PathBuf>>, EngineError> {
        self.paths
            .iter()
            .map(|p| find_file(dir, p, profile).map_err(command_error))
            .collect()
    }

    fn flush_blocks(&self, job: &MoveJob, dir: &ConfinedDir) -> Result<(), EngineError> {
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
            .map(|(ex, p)| {
                ex.unwrap_or_else(|| {
                    if self.rename_partial {
                        with_part_suffix(p)
                    } else {
                        p.clone()
                    }
                })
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
        for (block, bytes) in &self.blocks {
            storage.write_torrent_bytes(id, u64::from(*block) * bs, bytes)?;
        }
        Ok(())
    }

    fn find_source(&self, job: &MoveJob) -> Result<Option<(&Path, ConfinedDir)>, EngineError> {
        let mut fallback = None;
        for path in [&self.download, &self.incomplete].into_iter().flatten() {
            if job.profile.is_strict() {
                job.roots.validate(path)?;
            }
            let Some(dir) = open_dir(path, job.profile)? else {
                continue;
            };
            if let Some(first) = self.paths.first()
                && find_file(&dir, first, job.profile)
                    .map_err(command_error)?
                    .is_some()
            {
                return Ok(Some((path, dir)));
            }
            if self.incomplete.as_ref() == Some(path) || self.incomplete.is_none() {
                fallback = Some((path.as_path(), dir));
            }
        }
        if fallback.is_none() && !self.blocks.is_empty() {
            let base = self
                .incomplete
                .as_deref()
                .or(self.download.as_deref())
                .ok_or_else(|| io::Error::other("cached move has no source root"))?;
            fallback = Some((base, open_or_create(job, base)?));
        }
        Ok(fallback)
    }
}

fn open_or_create(job: &MoveJob, path: &Path) -> Result<ConfinedDir, EngineError> {
    if job.profile.is_strict() {
        job.roots.validate(path)?;
    }
    if let Some(dir) = open_dir(path, job.profile)? {
        return Ok(dir);
    }
    let root = Path::new("/");
    let relative = path
        .strip_prefix(root)
        .map_err(|_| EngineError::PathEscape(path.into()))?;
    ConfinedDir::open_root(root, job.profile)?.create_subdir_all(relative, job.profile)
}

fn open_dir(path: &Path, profile: PrivacyProfile) -> Result<Option<ConfinedDir>, EngineError> {
    match ConfinedDir::open_root(path, profile) {
        Ok(dir) => Ok(Some(dir)),
        Err(EngineError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(in crate::session) struct DiskWorker {
    files: OpenFiles,
    dirs: BTreeMap<PathBuf, ConfinedDir>,
    write_buf: Vec<u8>,
    hashes: crate::session::scripts::HashPrefixCache,
}

impl DiskWorker {
    pub(in crate::session) fn new() -> Self {
        Self {
            files: OpenFiles::with_limit(56),
            dirs: BTreeMap::new(),
            write_buf: Vec::new(),
            hashes: BTreeMap::new(),
        }
    }

    pub(in crate::session) fn close_torrent(&mut self, id: u64) {
        self.files.close_torrent(id);
        self.hashes.retain(|&(tid, _), _| tid != id);
    }
}

pub(in crate::session) struct WireDiskJob {
    pub(in crate::session) id: TorrentId,
    pub(in crate::session) layout: Option<ReadyLayout>,
    pub(in crate::session) spec: Option<LayoutSpec>,
    pub(in crate::session) check: Option<PieceCheck>,
    pub(in crate::session) blocks: Option<BlockInfo>,
    pub(in crate::session) writes: Vec<(u32, Bytes)>,
    pub(in crate::session) profile: PrivacyProfile,
}

pub(in crate::session) type WireDiskEntry = (
    TorrentId,
    Vec<(u32, Bytes)>,
    Result<Vec<CheckedPiece>, EngineError>,
);

impl WireDiskJob {
    pub(in crate::session) fn run_batch(
        items: Vec<Self>,
        mut worker: DiskWorker,
    ) -> (Vec<WireDiskEntry>, DiskWorker) {
        let out = items.into_iter().map(|j| j.run(&mut worker)).collect();
        (out, worker)
    }

    fn run(self, worker: &mut DiskWorker) -> WireDiskEntry {
        let (id, writes, profile) = (self.id, self.writes, self.profile);
        let result = (|| {
            let ready = match self.layout {
                Some(l) => l,
                None => resolve_layout(
                    self.spec.ok_or_else(|| io::Error::other("missing spec"))?,
                    profile,
                )?,
            };
            let root = worker_root(&mut worker.dirs, &ready.root_path, profile)?;
            let resolve = |_| {
                Some(TorrentFileLayout {
                    root,
                    file_pieces: &ready.file_pieces,
                    paths: &ready.paths,
                    preallocation: ready.preallocation,
                    profile,
                })
            };
            let (buf, hashes) = (&mut worker.write_buf, &mut worker.hashes);
            let mut store = TorrentDiskIo {
                open_files: &mut worker.files,
                resolve,
            };
            super::write_coalesced(id.0, &writes, buf, &mut store)?;
            let out = match self.check {
                Some(c) => c.run(id, root, profile, &writes, (buf, hashes), &mut store)?,
                None => Vec::new(),
            };
            if let Some(blocks) = self.blocks {
                let done: Vec<u32> = out.iter().map(|p| p.piece).collect();
                crate::session::scripts::absorb_piece_hashes(hashes, id.0, blocks, &writes, &done);
            }
            Ok(out)
        })();
        (id, writes, result)
    }
}

fn worker_root<'a>(
    dirs: &'a mut BTreeMap<PathBuf, ConfinedDir>,
    path: &Path,
    profile: PrivacyProfile,
) -> Result<&'a ConfinedDir, EngineError> {
    if !dirs.contains_key(path) {
        if dirs.len() >= 8 {
            dirs.pop_first();
        }
        dirs.insert(path.to_path_buf(), ConfinedDir::open_root(path, profile)?);
    }
    dirs.get(path)
        .ok_or_else(|| io::Error::other("missing worker root").into())
}
