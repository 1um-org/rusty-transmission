//! Peer-wire disk worker and batched write/check jobs.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;

use crate::disk::ConfinedDir;
use crate::disk::cache::{TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::{LayoutCache, OpenFiles, OpenFilesDeltas, WORKER_LAYOUT_CACHE};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::cmd_torrent::write_coalesced;
use crate::session::on_io::{LayoutSpec, ReadyLayout, resolve_layout};
use crate::session::scripts::{CheckedPiece, HashPrefixCache, PieceCheck, absorb_piece_hashes};
use crate::torrent::TorrentId;

use super::stamp_written_files;

pub(in crate::session) struct DiskWorker {
    files: OpenFiles,
    dirs: BTreeMap<PathBuf, ConfinedDir>,
    write_buf: Vec<u8>,
    hashes: HashPrefixCache,
    layouts: LayoutCache<ReadyLayout>,
    fd_epoch: u64,
}

impl DiskWorker {
    pub(in crate::session) fn new() -> Self {
        Self {
            files: OpenFiles::with_limit(104),
            dirs: BTreeMap::new(),
            write_buf: Vec::new(),
            hashes: HashPrefixCache::new(),
            layouts: LayoutCache::with_capacity(WORKER_LAYOUT_CACHE),
            fd_epoch: 0,
        }
    }

    pub(in crate::session) fn close_torrent(&mut self, id: u64) {
        self.files.close_torrent(id);
        self.hashes.drop_torrent(id);
        self.layouts.invalidate(id);
        if self.files.is_empty() {
            self.dirs.clear();
        }
    }

    pub(in crate::session) fn open_count(&self) -> u64 {
        self.files.open_count()
    }

    pub(in crate::session) fn files_mut(&mut self) -> &mut OpenFiles {
        &mut self.files
    }

    /// Moves a cached layout into its job, which caches it again when it runs. Until then another
    /// torrent's failure or insert could drop it from the cache.
    pub(in crate::session) fn take_layout(&mut self, id: TorrentId, g: u64) -> Option<ReadyLayout> {
        self.layouts.take(id.0, g)
    }

    pub(in crate::session) const fn fd_epoch(&self) -> u64 {
        self.fd_epoch
    }

    pub(in crate::session) fn set_fd_epoch(&mut self, fd_epoch: u64) {
        self.fd_epoch = fd_epoch;
    }

    pub(in crate::session) fn sync_fd_epoch(&mut self, fd_epoch: u64) {
        if self.fd_epoch != fd_epoch {
            self.files.close_all();
            self.dirs.clear();
            self.hashes.clear();
            self.layouts.clear();
            self.fd_epoch = fd_epoch;
        }
    }

    pub(in crate::session) fn prune_idle(&mut self) {
        self.files.prune();
        if self.files.is_empty() {
            self.dirs.clear();
        }
    }
}

pub(in crate::session) struct WireDiskJob {
    pub(in crate::session) id: TorrentId,
    pub(in crate::session) layout: Option<ReadyLayout>,
    pub(in crate::session) layout_gen: u64,
    pub(in crate::session) spec: Option<LayoutSpec>,
    pub(in crate::session) check: Option<PieceCheck>,
    pub(in crate::session) blocks: Option<BlockInfo>,
    pub(in crate::session) writes: Vec<(u32, Bytes)>,
    pub(in crate::session) profile: PrivacyProfile,
    pub(in crate::session) complete_move: Option<CompleteMove>,
}

pub(in crate::session) struct WireDiskItem {
    pub(in crate::session) id: TorrentId,
    pub(in crate::session) writes: Vec<(u32, Bytes)>,
    pub(in crate::session) pieces: Result<Vec<CheckedPiece>, EngineError>,
    pub(in crate::session) piece_hash_read_bytes: u64,
    pub(in crate::session) moved_to: Option<Result<PathBuf, EngineError>>,
    pub(in crate::session) file_stamps: Vec<(usize, crate::torrent::state::FileStamp)>,
}

pub(in crate::session) struct CompleteMove {
    pub info_hash: tr_codec::InfoHash,
    pub source_root: PathBuf,
    pub target_root: PathBuf,
    pub config_dir: ConfinedDir,
    pub roots: crate::seams::StorageRoots,
    pub paths: Vec<PathBuf>,
}

impl CompleteMove {
    fn run(
        self,
        source_dir: &ConfinedDir,
        profile: PrivacyProfile,
    ) -> Result<(PathBuf, Vec<(usize, crate::torrent::state::FileStamp)>), EngineError> {
        if profile.is_strict() {
            self.roots.validate(&self.source_root)?;
            self.roots.validate(&self.target_root)?;
        }
        let destination = super::open_or_create_dir(&self.target_root, profile, &self.roots)?;
        let mut files = Vec::new();
        for path in &self.paths {
            let found = crate::torrent::storage_loc::find_file(source_dir, path, profile)
                .map_err(|e| EngineError::Io(io::Error::other(e)))?;
            if let Some(found) = found {
                files.push(found);
            }
        }
        crate::disk::relocate::relocate_files(&crate::disk::relocate::RelocateRequest {
            info_hash: self.info_hash,
            source_root_path: &self.source_root,
            destination_root_path: &self.target_root,
            source_dir,
            destination_dir: &destination,
            config_dir: &self.config_dir,
            files: &files,
            profile,
        })
        .map_err(|e| EngineError::Io(io::Error::other(e)))?;
        let stamps = crate::torrent::state::stamp_dir_files(&destination, &self.paths, profile);
        Ok((self.target_root, stamps))
    }
}

impl WireDiskJob {
    pub(in crate::session) fn run_batch(
        items: impl IntoIterator<Item = Self>,
        mut worker: DiskWorker,
        finished: std::sync::mpsc::Sender<WireDiskItem>,
    ) -> DiskWorker {
        worker.prune_idle();
        for job in items {
            // Durable writes still run if the actor has shut down.
            let _ = finished.send(job.run(&mut worker));
        }
        worker.prune_idle();
        worker
    }

    fn run(self, worker: &mut DiskWorker) -> WireDiskItem {
        let (id, writes, profile, lg) = (self.id, self.writes, self.profile, self.layout_gen);
        let (mut moved_to, mut file_stamps, mut piece_hash_read_bytes) =
            (None, Vec::new(), 0u64);
        let result = (|| {
            let mut owned_layout: Option<ReadyLayout> = None;
            let miss = || io::Error::other("missing cached layout");
            let fresh = match self.layout {
                Some(l) => Some(l),
                None if lg != 0 && worker.layouts.lookup(id.0, lg).is_some() => None,
                None => {
                    let spec = self.spec.ok_or_else(|| io::Error::other("missing spec"))?;
                    Some(resolve_layout(spec, profile)?)
                }
            };
            if let Some(l) = fresh {
                if lg != 0 {
                    worker.layouts.insert(id.0, lg, l);
                } else {
                    owned_layout = Some(l);
                }
            }
            let ready: &ReadyLayout = match owned_layout.as_ref() {
                Some(l) => l,
                None => worker.layouts.lookup(id.0, lg).ok_or_else(miss)?,
            };
            let (out, is_source, is_target) = {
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
                write_coalesced(id.0, &writes, buf, &mut store)?;
                file_stamps =
                    stamp_written_files(id.0, &writes, ready, root, store.open_files, profile);
                let mut check_deltas = OpenFilesDeltas::default();
                let checked = match self.check {
                    Some(c) => {
                        let scratch = (&mut *buf, &mut *hashes, &mut check_deltas);
                        c.run(id, root, profile, &writes, scratch, &mut store)
                    }
                    None => Ok((Vec::new(), 0)),
                };
                store.open_files.fold_deltas(check_deltas);
                let (out, read_bytes) = checked?;
                piece_hash_read_bytes = read_bytes;
                if let Some(blocks) = self.blocks {
                    let done: Vec<u32> = out.iter().map(|p| p.piece).collect();
                    absorb_piece_hashes(hashes, id.0, blocks, &writes, &done);
                }
                let mv_ref = self.complete_move.as_ref();
                let is_source = mv_ref.is_some_and(|mv| ready.root_path == mv.source_root);
                let is_target = mv_ref.is_some_and(|mv| ready.root_path == mv.target_root);
                (out, is_source, is_target)
            };
            if let Some(mv) = self.complete_move
                && !out.is_empty()
                && out.iter().all(|p| p.passed)
            {
                if is_source {
                    worker.files.close_torrent(id.0);
                    worker.hashes.drop_torrent(id.0);
                    worker.layouts.invalidate(id.0);
                    let source_dir = worker_root(&mut worker.dirs, &mv.source_root, profile)?;
                    match mv.run(source_dir, profile) {
                        Ok((target, stamps)) => {
                            file_stamps = stamps;
                            moved_to = Some(Ok(target));
                        }
                        Err(err) => moved_to = Some(Err(err)),
                    }
                } else if is_target {
                    moved_to = Some(Ok(mv.target_root));
                }
            }
            Ok(out)
        })();
        if result.is_err() {
            worker.close_torrent(id.0);
        }
        WireDiskItem {
            id,
            writes,
            pieces: result,
            piece_hash_read_bytes,
            moved_to,
            file_stamps,
        }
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
        let dir = match ConfinedDir::open_root(path, profile) {
            Ok(dir) => dir,
            Err(EngineError::Io(err)) if err.kind() == io::ErrorKind::NotFound => {
                let clean: PathBuf = path.components().collect();
                crate::session::init::open_or_create_root(&clean, profile)?
            }
            Err(err) => return Err(err),
        };
        dirs.insert(path.to_path_buf(), dir);
    }
    dirs.get(path)
        .ok_or_else(|| io::Error::other("missing worker root").into())
}

#[cfg(test)]
#[path = "cmd_torrent_wire_job_tests.rs"]
mod tests;
