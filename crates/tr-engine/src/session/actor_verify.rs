//! Advance torrent verification through bounded disk jobs.

use std::io;
use std::path::PathBuf;

use tr_codec::wire::ltep::UtMetadata;

use crate::disk::open_files::OpenFiles;
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::on_io::{
    MetadataServeDone, VerifyResult, can_serve_metadata, on_verify_result, prepare_metadata_serve,
    read_metadata_piece,
};
use crate::session::shutdown::CacheLayout;
use crate::torrent::TorrentId;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{file_subpath, find_file};
use crate::torrent::verify::{VERIFY_CHUNK_SIZE, VerifyCursor, VerifyStep, VerifyTarget};

use super::{
    SessionActor, accepts_wire, actor_metadata::MetadataDiskDone, actor_persist::Completion,
};

impl SessionActor {
    pub(super) fn serve_metadata(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        piece: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let torrents = &self.inbox.state.torrents.torrents;
        let Some(entry) = torrents.get(&torrent).filter(|e| accepts_wire(e)) else {
            return Ok(());
        };
        let dir = &self.inbox.state.dirs.torrents;
        let Some((dir, hash, meta, total_size)) = prepare_metadata_serve(entry, dir, piece)? else {
            return self.send_metadata_msg(peer, UtMetadata::Reject { piece }, options, now);
        };
        let profile = self.inbox.config.profile;
        let sent = self.work.disk(
            DiskJobKind::Read,
            move || read_metadata_piece(&dir, hash, &meta, piece, profile),
            move |res| {
                let bytes = res.and_then(std::convert::identity);
                let done = MetadataServeDone {
                    peer,
                    torrent,
                    piece,
                    total_size,
                    bytes,
                };
                Completion::Metadata(Box::new(MetadataDiskDone::Serve(done)))
            },
        );
        if sent.is_err() {
            self.send_metadata_msg(peer, UtMetadata::Reject { piece }, options, now)?;
        }
        Ok(())
    }

    pub(super) fn finish_serve_metadata(&mut self, done: MetadataServeDone) {
        let torrents = &self.inbox.state.torrents.torrents;
        let same = self.network.peers_by_id.get(&done.peer) == Some(&done.torrent);
        if same && torrents.get(&done.torrent).is_some_and(can_serve_metadata) {
            let (options, now) = (self.wire_options(), self.now_utp());
            let _ = self.send_metadata_msg(done.peer, done.into_msg(), options, now);
        }
    }
}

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
            self.promote_queued(now);
            self.touch_view();
            return;
        }
        if self
            .work
            .disk(
                DiskJobKind::Verify,
                move || next.chunk(),
                move |r| {
                    super::Completion::Verify(VerifyCompletion {
                        id,
                        generation,
                        result: r,
                    })
                },
            )
            .is_ok()
        {
            self.work.verifying = Some((id, generation));
        }
    }

    pub(super) fn promote_queued(&mut self, now: i64) {
        let mut ann = self.inbox.state.torrents.promote_queued(now);
        for (qid, qhash) in ann.drain(..) {
            self.network.discovery.announcer.queue_event(
                qhash,
                crate::discovery::announcer::AnnounceEvent::Started,
                now,
            );
            self.prepare_layout(qid);
            self.touch_view();
        }
    }
}
pub(super) struct LayoutSpec {
    base: PathBuf,
    download_dir: Option<PathBuf>,
    paths: Vec<PathBuf>,
    pieces: tr_codec::geometry::FilePieceMap,
}

pub(super) fn layout_spec(entry: &TorrentEntry) -> Result<LayoutSpec, EngineError> {
    let pieces = entry
        .torrent
        .file_pieces
        .clone()
        .ok_or_else(|| io::Error::other("missing file layout"))?;
    let incomplete = entry
        .resume
        .incomplete_dir
        .as_deref()
        .filter(|path| !path.is_empty() && !crate::torrent::state::is_complete(&entry.torrent));
    let base = incomplete
        .or(entry.resume.download_dir.as_deref())
        .ok_or_else(|| io::Error::other("missing download directory"))?;
    let download_dir = incomplete
        .and(entry.resume.download_dir.as_deref())
        .filter(|path| !path.is_empty())
        .map(PathBuf::from);
    let paths = (0..pieces.file_count())
        .map(|index| {
            file_subpath(entry, index)
                .map(PathBuf::from)
                .ok_or_else(|| io::Error::other("missing torrent file path"))
        })
        .collect::<Result<_, _>>()?;
    Ok(LayoutSpec {
        base: base.into(),
        download_dir,
        paths,
        pieces,
    })
}

pub(super) fn open_layout(
    spec: LayoutSpec,
    profile: crate::seams::PrivacyProfile,
) -> Result<CacheLayout, EngineError> {
    let has_any = |dir: &ConfinedDir| {
        spec.paths
            .iter()
            .any(|p| matches!(find_file(dir, p, profile), Ok(Some(_))))
    };
    let root = match spec
        .download_dir
        .as_deref()
        .and_then(|dl| ConfinedDir::open_root(dl, profile).ok())
    {
        Some(dl) if has_any(&dl) => dl,
        _ => ConfinedDir::open_root(&spec.base, profile)?,
    };
    let paths = spec
        .paths
        .into_iter()
        .map(|p| find_file(&root, &p, profile).ok().flatten().unwrap_or(p))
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
