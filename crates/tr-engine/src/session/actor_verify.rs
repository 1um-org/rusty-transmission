//! Advance torrent verification through bounded disk jobs.

use tr_codec::wire::ltep::UtMetadata;

use crate::disk::open_files::OpenFiles;
use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::io_faults::{IoFault, record_io_fault};
pub(super) use crate::session::on_io::layout_spec;
use crate::session::on_io::{
    MetadataServeDone, VerifyResult, can_serve_metadata, on_verify_result, open_layout_checked,
    prepare_metadata_serve, read_metadata_piece,
};
use crate::torrent::TorrentId;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::verify::{VERIFY_CHUNK_SIZE, VerifyCursor, VerifyStep, VerifyTarget};

use super::{
    SessionActor, accepts_wire, actor_metadata::MetadataDiskDone, actor_persist::Completion,
};

#[path = "actor_verify_post.rs"]
mod post;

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
                Completion::Metadata(Box::new(MetadataDiskDone::Serve(MetadataServeDone {
                    peer,
                    torrent,
                    piece,
                    total_size,
                    bytes: res.and_then(std::convert::identity),
                })))
            },
        );
        if sent.is_err() {
            self.send_metadata_msg(peer, UtMetadata::Reject { piece }, options, now)?;
        }
        Ok(())
    }

    pub(super) fn finish_serve_metadata(&mut self, done: MetadataServeDone) {
        let torrents = &self.inbox.state.torrents.torrents;
        if self.network.peers_by_id.get(&done.peer) == Some(&done.torrent)
            && torrents.get(&done.torrent).is_some_and(can_serve_metadata)
        {
            let (options, now) = (self.wire_options(), self.now_utp());
            let _ = self.send_metadata_msg(done.peer, done.into_msg(), options, now);
        }
    }
}

#[derive(Default)]
pub(super) enum VerifySlot {
    #[default]
    Idle,
    Running,
    Paused(TorrentId, u64, Box<VerifyWork>),
}

pub(super) struct VerifyCompletion {
    id: TorrentId,
    generation: u64,
    result: Result<(Option<Box<VerifyWork>>, VerifyStep), EngineError>,
}

pub(super) struct VerifyWork {
    target: VerifyTarget,
    cursor: VerifyCursor,
    files: OpenFiles,
    buf: Vec<u8>,
}

impl VerifyWork {
    fn chunk(mut self: Box<Self>) -> (Option<Box<Self>>, VerifyStep) {
        let step = self
            .cursor
            .step_chunk(&self.target, &mut self.files, &mut self.buf);
        (Some(self), step)
    }
}

impl SessionActor {
    fn dispatch_verify<F>(
        &mut self,
        id: TorrentId,
        generation: u64,
        job: F,
    ) -> Result<(), EngineError>
    where
        F: FnOnce() -> Result<(Option<Box<VerifyWork>>, VerifyStep), EngineError> + Send + 'static,
    {
        self.work.reserve()?;
        self.work.disk(DiskJobKind::Verify, job, move |result| {
            super::Completion::Verify(VerifyCompletion {
                id,
                generation,
                result: result.and_then(std::convert::identity),
            })
        })?;
        self.work.verifying = VerifySlot::Running;
        Ok(())
    }

    pub(super) fn start_verify(&mut self) -> Result<(), EngineError> {
        let Some((id, generation)) = self.inbox.state.torrents.verify.active() else {
            return Ok(());
        };
        if matches!(self.work.verifying, VerifySlot::Running)
            || self.work.torrent_jobs.contains(&id)
            || self.inbox.state.cache.has_torrent_blocks(id.0)
        {
            // Cached blocks must reach disk first or verify would hash them as missing;
            // the periodic tick retries once the cache is drained.
            return Ok(());
        }
        if let VerifySlot::Paused(pid, pgen, work) = std::mem::take(&mut self.work.verifying)
            && (pid, pgen) == (id, generation)
        {
            if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                self.work.verifying = VerifySlot::Paused(id, generation, work);
                return Ok(());
            }
            return self.dispatch_verify(id, generation, move || Ok(work.chunk()));
        }
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return Ok(());
        };
        let (profile, spec, blocks) = (
            self.inbox.config.profile,
            layout_spec(entry)?,
            entry.torrent.blocks,
        );
        let hashes = entry
            .torrent
            .metainfo
            .as_ref()
            .map_or_else(Vec::new, |m| m.pieces.clone());
        self.dispatch_verify(id, generation, move || {
            let (layout, any_found) = open_layout_checked(spec, profile)?;
            if !any_found {
                return Ok((None, VerifyStep::Finished));
            }
            let work = Box::new(VerifyWork {
                target: VerifyTarget {
                    torrent_id: id,
                    verify_gen: generation,
                    root: layout.root,
                    profile,
                    file_paths: layout.paths,
                    blocks,
                    file_pieces: layout.file_pieces,
                    piece_hashes: hashes,
                },
                cursor: VerifyCursor::new(),
                files: OpenFiles::new(),
                buf: vec![0; VERIFY_CHUNK_SIZE],
            });
            Ok(work.chunk())
        })
    }

    pub(super) fn finish_verify(&mut self, c: VerifyCompletion) {
        self.work.verifying = VerifySlot::Idle;
        let (id, vgen, now) = (c.id, c.generation, self.inbox.seams.clock.now_unix());
        if !self.inbox.state.torrents.verify.is_current(id, vgen) {
            return;
        }
        let (next, step) = match c.result {
            Ok(v) => v,
            Err(error) => {
                let _ = self.inbox.state.torrents.stop(id, now, false);
                if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                    record_io_fault(entry, IoFault::Verify, &error.to_string(), now);
                }
                return self.touch_view();
            }
        };
        if next.is_none()
            && let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id)
        {
            for piece in 0..entry.torrent.blocks.piece_count() {
                crate::torrent::verify::apply_piece_result(&mut entry.torrent, piece, false);
            }
            entry.torrent.mark_changed(now);
            entry.flags.mark_dirty(&mut entry.torrent);
        } else if let VerifyStep::Piece(piece, passed, _) = step {
            let _ = on_verify_result(
                &mut self.inbox.state.torrents,
                id,
                vgen,
                VerifyResult::Piece { piece, passed },
                now,
            );
            self.touch_view();
        }
        if matches!(step, VerifyStep::Finished | VerifyStep::Piece(_, _, true)) {
            let torrents = &mut self.inbox.state.torrents;
            let finished = on_verify_result(torrents, id, vgen, VerifyResult::Finished, now);
            let finished = matches!(finished, Ok(true));
            let torrents = &self.inbox.state.torrents.torrents;
            let running = torrents
                .get(&id)
                .filter(|e| e.torrent.state == crate::torrent::TorrentState::Running)
                .map(|e| e.torrent.info_hash);
            let pending_move = torrents.get(&id).is_some_and(|e| {
                let inc = e.resume.incomplete_dir.as_deref().filter(|d| !d.is_empty());
                inc.is_some()
                    && inc != e.resume.download_dir.as_deref()
                    && completeness(e) != Completeness::Leech
            });
            if finished && let Some(hash) = running {
                let ann = &mut self.network.discovery.announcer;
                ann.queue_event(
                    hash,
                    crate::discovery::announcer::AnnounceEvent::Started,
                    now,
                );
            }
            if finished && pending_move {
                self.strip_parts_inline(id);
                self.recheck_after_commit(id, Completeness::Leech);
            } else {
                self.refresh_verified_paths(id, now);
            }
            self.promote_queued(now);
            self.touch_view();
            let _ = self.start_verify();
            return;
        }
        if let Some(work) = next {
            if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                self.work.verifying = VerifySlot::Paused(id, vgen, work);
            } else {
                let _ = self.dispatch_verify(id, vgen, move || Ok(work.chunk()));
            }
        }
    }

    fn strip_parts_inline(&mut self, id: TorrentId) {
        use crate::torrent::{completion as c, storage_loc::refresh_current_dir};
        let (profile, cfg) = (self.inbox.config.profile, &self.inbox.config.raw_settings);
        let rename = crate::session::settings::flag(cfg, "rename_partial_files", true);
        self.inbox.state.open_files.close_torrent(id.0);
        self.work.close_torrent_files(id);
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let base = refresh_current_dir(entry, profile).ok().flatten();
        if let Some(root) = base.and_then(|b| ConfinedDir::open_root(&b, profile).ok()) {
            let (rename_partial_files, now) = (rename, 0);
            let io = c::CompletionIo {
                root: &root,
                profile,
                rename_partial_files,
                now,
            };
            c::refresh_file_paths_after_verify(entry, &io);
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
