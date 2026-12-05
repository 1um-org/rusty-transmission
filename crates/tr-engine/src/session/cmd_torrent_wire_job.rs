//! Peer-wire disk worker and batched write/check jobs.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;

use crate::disk::ConfinedDir;
use crate::disk::cache::{TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::{LayoutCache, OpenFiles};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::on_io::{LayoutSpec, ReadyLayout, resolve_layout};
use crate::session::scripts::{CheckedPiece, HashPrefixCache, PieceCheck};
use crate::torrent::TorrentId;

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
            files: OpenFiles::with_limit(56),
            dirs: BTreeMap::new(),
            write_buf: Vec::new(),
            hashes: HashPrefixCache::new(),
            layouts: LayoutCache::new(),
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

    pub(in crate::session) fn has_layout(&self, id: TorrentId, layout_gen: u64) -> bool {
        layout_gen != 0 && self.layouts.lookup(id.0, layout_gen).is_some()
    }

    pub(in crate::session) fn set_fd_epoch(&mut self, fd_epoch: u64) {
        self.fd_epoch = fd_epoch;
    }

    pub(in crate::session) fn sync_fd_epoch(&mut self, fd_epoch: u64) {
        if self.fd_epoch != fd_epoch {
            self.files.close_all();
            self.dirs.clear();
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
    ) -> Result<PathBuf, EngineError> {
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
        Ok(self.target_root)
    }
}

impl WireDiskJob {
    pub(in crate::session) fn run_batch(
        items: Vec<Self>,
        mut worker: DiskWorker,
    ) -> (Vec<WireDiskItem>, DiskWorker) {
        worker.prune_idle();
        let out = items.into_iter().map(|j| j.run(&mut worker)).collect();
        worker.prune_idle();
        (out, worker)
    }

    fn run(self, worker: &mut DiskWorker) -> WireDiskItem {
        let (id, writes, profile, layout_gen) = (self.id, self.writes, self.profile, self.layout_gen);
        let (mut moved_to, mut file_stamps) = (None, Vec::new());
        let result = (|| {
            let mut owned_layout: Option<ReadyLayout> = None;
            let ready: &ReadyLayout = if let Some(l) = self.layout {
                if layout_gen != 0 {
                    worker.layouts.insert(id.0, layout_gen, l);
                    worker
                        .layouts
                        .lookup(id.0, layout_gen)
                        .ok_or_else(|| io::Error::other("missing cached layout"))?
                } else {
                    &*owned_layout.insert(l)
                }
            } else if layout_gen != 0 && worker.layouts.lookup(id.0, layout_gen).is_some() {
                worker
                    .layouts
                    .lookup(id.0, layout_gen)
                    .ok_or_else(|| io::Error::other("missing cached layout"))?
            } else {
                let spec = self.spec.ok_or_else(|| io::Error::other("missing spec"))?;
                let resolved = resolve_layout(spec, profile)?;
                if layout_gen != 0 {
                    worker.layouts.insert(id.0, layout_gen, resolved);
                    worker
                        .layouts
                        .lookup(id.0, layout_gen)
                        .ok_or_else(|| io::Error::other("missing cached layout"))?
                } else {
                    &*owned_layout.insert(resolved)
                }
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
                crate::session::cmd_torrent::cmd_torrent_move::write_coalesced(
                    id.0, &writes, buf, &mut store,
                )?;
                file_stamps = super::stamp_written_files(
                    id.0, &writes, ready, root, store.open_files, profile,
                );
                let out = match self.check {
                    Some(c) => c.run(id, root, profile, &writes, (buf, hashes), &mut store)?,
                    None => Vec::new(),
                };
                if let Some(blocks) = self.blocks {
                    let done: Vec<u32> = out.iter().map(|p| p.piece).collect();
                    crate::session::scripts::absorb_piece_hashes(
                        hashes, id.0, blocks, &writes, &done,
                    );
                }
                let is_source = self
                    .complete_move
                    .as_ref()
                    .is_some_and(|mv| ready.root_path == mv.source_root);
                let is_target = self
                    .complete_move
                    .as_ref()
                    .is_some_and(|mv| ready.root_path == mv.target_root);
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
                    moved_to = Some(mv.run(source_dir, profile));
                } else if is_target {
                    moved_to = Some(Ok(mv.target_root));
                }
            }
            Ok(out)
        })();
        WireDiskItem { id, writes, pieces: result, moved_to, file_stamps }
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

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);
    impl Drop for TempDir {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn test_complete_move_part_files() -> Result<(), Box<dyn std::error::Error>> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().canonicalize()?.join(format!("tr-wire-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&root)?;
        let _tmp = TempDir(root.clone());
        let source_root = root.join("source");
        let target_root = root.join("target");
        std::fs::create_dir_all(&source_root)?;

        let profile = PrivacyProfile::UpstreamCompat;
        let source_dir = ConfinedDir::open_root(&source_root, profile)?;

        // Create a .part file in source
        let _part_file_rel = Path::new("f1.part");
        std::fs::write(source_root.join("f1.part"), b"data")?;

        let complete_move = CompleteMove {
            info_hash: tr_codec::InfoHash([0; 20]),
            source_root: source_root.clone(),
            target_root: target_root.clone(),
            config_dir: ConfinedDir::open_root(&root, profile)?,
            roots: crate::seams::StorageRoots::default(),
            paths: vec![PathBuf::from("f1")],
        };

        let res = complete_move.run(&source_dir, profile);
        assert!(res.is_ok());
        assert!(target_root.join("f1").exists() || target_root.join("f1.part").exists());
        Ok(())
    }
}
