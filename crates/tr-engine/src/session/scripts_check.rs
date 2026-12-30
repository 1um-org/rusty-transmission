//! Hash checks of completed pieces on the disk worker.

use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;

use bytes::Bytes;
use tr_codec::geometry::{BlockInfo, Span};

use super::HashPrefixCache;
use crate::disk::ConfinedDir;
use crate::disk::cache::BlockStorage;
use crate::disk::open_files::{OpenFiles, OpenFilesDeltas};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::init::init_torrents::hash_piece_counted;
use crate::session::on_io::finish_checked_files;
use crate::session::timers::block_hashes_counted;
use crate::torrent::TorrentId;
use crate::torrent::completion::file_complete;
use crate::torrent::state::{FileStamp, TorrentEntry};
use crate::torrent::storage_loc::{file_subpath, file_wanted};

pub(crate) struct CheckedPiece {
    pub(crate) id: TorrentId,
    pub(crate) piece: u32,
    pub(crate) passed: bool,
    pub(crate) files: Vec<(usize, FileStamp)>,
    /// Per-block SHA-1, only for a failed piece or one that failed before.
    pub(crate) block_hashes: Vec<[u8; 20]>,
}

struct PieceHashItem {
    piece: u32,
    expected: [u8; 20],
    byte_span: Span<u64>,
    block_span: Span<u32>,
    completing: Vec<(usize, PathBuf, bool)>,
    failed_before: bool,
}

pub(crate) struct PieceCheck {
    blocks: BlockInfo,
    pieces: Vec<PieceHashItem>,
    rename: bool,
}

impl PieceCheck {
    pub(crate) fn new(
        entry: &TorrentEntry,
        pieces: Vec<u32>,
        rename: bool,
    ) -> Result<Self, EngineError> {
        let err = io::Error::other;
        let (meta, map) = (&entry.torrent.metainfo, &entry.torrent.file_pieces);
        let meta = meta.as_ref().ok_or_else(|| err("missing metadata"))?;
        let map = map.as_ref().ok_or_else(|| err("missing file layout"))?;
        let blocks = entry.torrent.blocks;
        let items = pieces
            .into_iter()
            .map(|piece| {
                let expected = *meta
                    .pieces
                    .get(piece as usize)
                    .ok_or_else(|| io::Error::other("missing piece hash"))?;
                let fspan = map.file_span_for_piece(piece);
                let mut completing = Vec::new();
                for f in fspan.begin..fspan.end {
                    if !crate::torrent::storage_loc::is_pad_file(&entry.torrent, f)
                        && file_complete(&entry.torrent, f)
                    {
                        let sub = file_subpath(entry, f)
                            .ok_or_else(|| io::Error::other("missing file path"))?;
                        let empty = map.byte_span_for_file(f).is_some_and(|s| s.begin == s.end)
                            && file_wanted(entry, f);
                        completing.push((f, PathBuf::from(sub), empty));
                    }
                }
                Ok(PieceHashItem {
                    piece,
                    expected,
                    byte_span: blocks.byte_span_for_piece(piece),
                    block_span: blocks.block_span_for_piece(piece),
                    completing,
                    failed_before: false,
                })
            })
            .collect::<Result<Vec<_>, io::Error>>()?;
        Ok(Self {
            blocks,
            pieces: items,
            rename,
        })
    }

    /// Also hashes the blocks of pieces that failed before, to compare with the bad copy.
    pub(crate) fn compare_blocks(mut self, failed_before: impl Fn(u32) -> bool) -> Self {
        for item in &mut self.pieces {
            item.failed_before = failed_before(item.piece);
        }
        self
    }

    pub(crate) fn run(
        self,
        id: TorrentId,
        root: &ConfinedDir,
        profile: PrivacyProfile,
        writes: &[(u32, Bytes)],
        scratch: (&mut Vec<u8>, &mut HashPrefixCache, &mut OpenFilesDeltas),
        store: &mut dyn BlockStorage,
    ) -> Result<(Vec<CheckedPiece>, u64), EngineError> {
        let (scratch, hashes, deltas) = scratch;
        let mut read_bytes = 0u64;
        let (mut failed_files, mut checked) =
            (BTreeSet::new(), Vec::with_capacity(self.pieces.len()));
        for item in self.pieces {
            let partial = hashes.remove(&(id.0, item.piece)).filter(|&(end, _)| {
                !writes.iter().any(|(blk, _)| {
                    *blk >= item.block_span.begin
                        && *blk < item.block_span.end
                        && self.blocks.block_loc(*blk).byte < end
                })
            });
            let passed = hash_piece_counted(
                self.blocks,
                (item.byte_span, item.block_span, &item.expected, partial),
                id.0,
                writes,
                scratch,
                store,
                &mut read_bytes,
            )?;
            if !passed {
                failed_files.extend(item.completing.iter().map(|(f, _, _)| *f));
            }
            let hashes = if passed && !item.failed_before {
                Vec::new()
            } else {
                let spans = (item.byte_span, item.block_span);
                block_hashes_counted(
                    self.blocks,
                    spans,
                    id.0,
                    writes,
                    scratch,
                    store,
                    &mut read_bytes,
                )?
            };
            checked.push((passed, item.piece, item.completing, hashes));
        }
        let (mut open, mut out, mut err) = (None, Vec::with_capacity(checked.len()), None);
        for (passed, piece, completing, block_hashes) in checked {
            let mut files = Vec::new();
            if passed && !completing.is_empty() {
                store.close_torrent_files(id.0);
                let open = open.get_or_insert_with(OpenFiles::new);
                let f = finish_checked_files(
                    id.0,
                    root,
                    profile,
                    self.rename,
                    open,
                    completing,
                    &failed_files,
                );
                match f {
                    Ok(done) => files = done,
                    Err(e) => {
                        err = Some(e);
                        break;
                    }
                }
            }
            out.push(CheckedPiece {
                id,
                piece,
                passed,
                files,
                block_hashes,
            });
        }
        if let Some(mut open) = open {
            deltas.fold(open.take_deltas());
        }
        err.map_or(Ok((out, read_bytes)), Err)
    }
}
