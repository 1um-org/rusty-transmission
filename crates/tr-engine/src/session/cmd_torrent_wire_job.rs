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
