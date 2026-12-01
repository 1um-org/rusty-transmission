//! Advance torrent verification through bounded disk jobs.

use std::io;
use std::path::{Path, PathBuf};

use crate::disk::open_files::OpenFiles;
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::session::on_io::{VerifyResult, on_verify_result};
use crate::session::shutdown::CacheLayout;
use crate::torrent::TorrentId;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{file_subpath, with_part_suffix};
use crate::torrent::verify::{VERIFY_CHUNK_SIZE, VerifyCursor, VerifyStep, VerifyTarget};

use super::SessionActor;

pub(super) struct VerifyCompletion {
    id: TorrentId,
    generation: u64,
    result: Result<(Box<VerifyWork>, VerifyStep), EngineError>,
}

struct VerifyWork {
    target: VerifyTarget,
    cursor: VerifyCursor,
    files: OpenFiles,
}

impl VerifyWork {
    fn chunk(mut self: Box<Self>) -> (Box<Self>, VerifyStep) {
        let mut bytes = vec![0; VERIFY_CHUNK_SIZE];
        let step = self
            .cursor
            .step_chunk(&self.target, &mut self.files, &mut bytes);
        (self, step)
    }
}

impl SessionActor {
    pub(super) fn start_verify(&mut self) -> Result<(), EngineError> {
        let Some((id, generation)) = self.inbox.state.torrents.verify.active() else {
            return Ok(());
        };
        if self.work.verifying.is_some() || self.work.torrent_jobs.contains(&id) {
            return Ok(());
        }
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return Ok(());
        };
        let profile = self.inbox.config.profile;
        let layout = layout_spec(entry)?;
        let blocks = entry.torrent.blocks;
        let piece_hashes = entry
            .torrent
            .metainfo
            .as_ref()
            .map_or_else(Vec::new, |meta| meta.pieces.clone());
        self.work.disk(
            DiskJobKind::Verify,
            move || {
                let layout = open_layout(layout, profile)?;
                let work = Box::new(VerifyWork {
                    target: VerifyTarget {
                        torrent_id: id,
                        verify_gen: generation,
                        root: layout.root,
                        profile,
                        file_paths: layout.paths,
                        blocks,
                        file_pieces: layout.file_pieces,
                        piece_hashes,
                    },
                    cursor: VerifyCursor::new(),
                    files: OpenFiles::new(),
                });
                Ok(work.chunk())
            },
            move |result| {
                super::Completion::Verify(VerifyCompletion {
                    id,
                    generation,
                    result: result.and_then(std::convert::identity),
                })
            },
        )?;
        self.work.verifying = Some((id, generation));
        Ok(())
    }

    pub(super) fn finish_verify(&mut self, complete: VerifyCompletion) {
        self.work.verifying = None;
        let VerifyCompletion {
            id,
            generation,
            result,
        } = complete;
        let lifecycle = &mut self.inbox.state.torrents;
        if !lifecycle.verify.is_current(id, generation) {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        let (next, step) = match result {
            Ok(v) => v,
            Err(error) => {
                let _ = lifecycle.stop(id, now, false);
                log::warn!("Verify disk job failed: {error}");
                self.touch_view();
                return;
            }
        };
        if let VerifyStep::Piece(piece, passed, _) = step {
            let _ = on_verify_result(
                lifecycle,
                id,
                generation,
                VerifyResult::Piece { piece, passed },
                now,
            );
            self.touch_view();
        }
        if matches!(step, VerifyStep::Finished | VerifyStep::Piece(_, _, true)) {
            let _ = on_verify_result(
                &mut self.inbox.state.torrents,
                id,
                generation,
                VerifyResult::Finished,
                now,
            );
            self.touch_view();
            return;
        }
        if self
            .work
            .disk(
                DiskJobKind::Verify,
                move || next.chunk(),
                move |result| {
                    super::Completion::Verify(VerifyCompletion {
                        id,
                        generation,
                        result,
                    })
                },
            )
            .is_ok()
        {
            self.work.verifying = Some((id, generation));
        }
    }
}
pub(super) struct LayoutSpec {
    base: PathBuf,
    paths: Vec<PathBuf>,
    pieces: tr_codec::geometry::FilePieceMap,
}

pub(super) fn layout_spec(entry: &TorrentEntry) -> Result<LayoutSpec, EngineError> {
    let pieces = entry
        .torrent
        .file_pieces
        .clone()
        .ok_or_else(|| io::Error::other("missing file layout"))?;
    let base = entry
        .resume
        .incomplete_dir
        .as_deref()
        .filter(|path| !path.is_empty() && !crate::torrent::state::is_complete(&entry.torrent))
        .or(entry.resume.download_dir.as_deref())
        .ok_or_else(|| io::Error::other("missing download directory"))?;
    let paths = (0..pieces.file_count())
        .map(|index| {
            file_subpath(entry, index)
                .map(Path::new)
                .map(Path::to_path_buf)
                .ok_or_else(|| io::Error::other("missing torrent file path"))
        })
        .collect::<Result<_, _>>()?;
    Ok(LayoutSpec {
        base: base.into(),
        paths,
        pieces,
    })
}

pub(super) fn open_layout(
    spec: LayoutSpec,
    profile: crate::seams::PrivacyProfile,
) -> Result<CacheLayout, EngineError> {
    let root = ConfinedDir::open_root(&spec.base, profile)?;
    let follow = !profile.is_strict();
    let paths = spec
        .paths
        .into_iter()
        .map(|path| {
            let partial = with_part_suffix(&path);
            if root.stat_entry(&path, follow).is_err() && root.stat_entry(&partial, follow).is_ok()
            {
                partial
            } else {
                path
            }
        })
        .collect();
    Ok(CacheLayout {
        root,
        file_pieces: spec.pieces,
        paths,
        preallocation: Default::default(),
    })
}

pub(super) struct CheckedPiece {
    pub(super) id: TorrentId,
    pub(super) piece: u32,
    pub(super) passed: bool,
    pub(super) files: Vec<usize>,
}

pub(super) struct PieceCheck {
    entry: TorrentEntry,
    pieces: Vec<u32>,
    rename: bool,
}

impl PieceCheck {
    pub(super) fn new(
        entry: &TorrentEntry,
        pieces: Vec<u32>,
        rename: bool,
    ) -> Result<Self, EngineError> {
        let meta = entry
            .torrent
            .metainfo
            .clone()
            .ok_or_else(|| io::Error::other("missing metadata"))?;
        let mut snapshot = crate::torrent::Torrent::from_metainfo(entry.torrent.id, meta)
            .map_err(io::Error::other)?;
        snapshot.completed_blocks = entry.torrent.completed_blocks.clone();
        snapshot.checked_pieces = entry.torrent.checked_pieces.clone();
        let mut copy = TorrentEntry::new(snapshot, String::new(), None, 0);
        copy.resume.name.clone_from(&entry.resume.name);
        Ok(Self {
            entry: copy,
            pieces,
            rename,
        })
    }

    pub(super) fn run(
        mut self,
        id: TorrentId,
        layout: &CacheLayout,
        profile: crate::seams::PrivacyProfile,
        store: &mut dyn crate::disk::cache::BlockStorage,
    ) -> Result<Vec<CheckedPiece>, EngineError> {
        use crate::disk::cache::{BlockCache, BlockPool};
        use crate::peer::wire::piece_io::PieceStorage;
        use crate::session::on_io::{check_piece, on_piece_completed, on_piece_failed};
        use crate::torrent::completion::CompletionIo;
        let mut cache = BlockCache::new(0);
        let mut pool = BlockPool::new();
        let mut results = Vec::new();
        for piece in self.pieces {
            let mut storage = PieceStorage {
                torrent: id,
                cache: &mut cache,
                pool: &mut pool,
                files: store,
            };
            let passed = check_piece(&self.entry, piece, &mut storage).map_err(io::Error::other)?;
            if !passed {
                on_piece_failed(&mut self.entry, piece, 0).map_err(io::Error::other)?;
            }
            results.push(CheckedPiece {
                id,
                piece,
                passed,
                files: Vec::new(),
            });
        }
        store.close_torrent_files(id.0);
        let mut files = OpenFiles::new();
        for check in results.iter_mut().filter(|check| check.passed) {
            let io = CompletionIo {
                root: &layout.root,
                profile,
                rename_partial_files: self.rename,
                now: 0,
            };
            check.files =
                on_piece_completed(&mut self.entry, check.piece, &mut files, io, || Ok(()))
                    .map_err(std::io::Error::other)?
                    .completed_files;
        }
        Ok(results)
    }
}
