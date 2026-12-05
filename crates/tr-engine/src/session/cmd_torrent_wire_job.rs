//! Peer-wire disk worker and batched write/check jobs.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;

use crate::disk::ConfinedDir;
use crate::disk::cache::{TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::OpenFiles;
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
}

impl DiskWorker {
    pub(in crate::session) fn new() -> Self {
        Self {
            files: OpenFiles::with_limit(56),
            dirs: BTreeMap::new(),
            write_buf: Vec::new(),
            hashes: HashPrefixCache::new(),
        }
    }

    pub(in crate::session) fn close_torrent(&mut self, id: u64) {
        self.files.close_torrent(id);
        self.hashes.drop_torrent(id);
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
    pub(in crate::session) complete_move: Option<CompleteMove>,
}

pub(in crate::session) struct WireDiskItem {
    pub(in crate::session) id: TorrentId,
    pub(in crate::session) writes: Vec<(u32, Bytes)>,
    pub(in crate::session) pieces: Result<Vec<CheckedPiece>, EngineError>,
    pub(in crate::session) moved_to: Option<Result<PathBuf, EngineError>>,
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
        let out = items.into_iter().map(|j| j.run(&mut worker)).collect();
        (out, worker)
    }

    fn run(self, worker: &mut DiskWorker) -> WireDiskItem {
        let (id, writes, profile) = (self.id, self.writes, self.profile);
        let mut moved_to = None;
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
            crate::session::cmd_torrent::cmd_torrent_move::write_coalesced(
                id.0, &writes, buf, &mut store,
            )?;
            let out = match self.check {
                Some(c) => c.run(id, root, profile, &writes, (buf, hashes), &mut store)?,
                None => Vec::new(),
            };
            if let Some(blocks) = self.blocks {
                let done: Vec<u32> = out.iter().map(|p| p.piece).collect();
                crate::session::scripts::absorb_piece_hashes(hashes, id.0, blocks, &writes, &done);
            }
            if let Some(mv) = self.complete_move
                && !out.is_empty()
                && out.iter().all(|p| p.passed)
            {
                if ready.root_path == mv.source_root {
                    worker.files.close_torrent(id.0);
                    worker.hashes.drop_torrent(id.0);
                    moved_to = Some(mv.run(root, profile));
                } else if ready.root_path == mv.target_root {
                    moved_to = Some(Ok(mv.target_root));
                }
            }
            Ok(out)
        })();
        WireDiskItem {
            id,
            writes,
            pieces: result,
            moved_to,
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
        dirs.insert(path.to_path_buf(), ConfinedDir::open_root(path, profile)?);
    }
    dirs.get(path)
        .ok_or_else(|| io::Error::other("missing worker root").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_complete_move_part_files() -> Result<(), Box<dyn std::error::Error>> {
        let tmp = tempdir()?;
        let source_root = tmp.path().join("source");
        let target_root = tmp.path().join("target");
        std::fs::create_dir_all(&source_root)?;
        
        let profile = PrivacyProfile::Permissive;
        let source_dir = ConfinedDir::open_root(&source_root, profile)?;
        
        // Create a .part file in source
        let _part_file_rel = Path::new("f1.part");
        std::fs::write(source_root.join("f1.part"), b"data")?;

        let complete_move = CompleteMove {
            info_hash: tr_codec::InfoHash([0; 20]),
            source_root: source_root.clone(),
            target_root: target_root.clone(),
            config_dir: ConfinedDir::open_root(tmp.path(), profile)?,
            roots: crate::seams::StorageRoots::new_unvalidated(),
            paths: vec![PathBuf::from("f1")],
        };

        let res = complete_move.run(&source_dir, profile);
        assert!(res.is_ok());
        assert!(target_root.join("f1").exists() || target_root.join("f1.part").exists());
        Ok(())
    }
}
