//! Advance torrent verification through bounded disk jobs.

use tr_codec::wire::ltep::UtMetadata;

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::DiskJobKind;
use crate::disk::open_files::OpenFiles;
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
use crate::torrent::completion::{Completeness, completeness, paths_equal};
use crate::torrent::verify::{VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget};

use super::{
    SessionActor, accepts_wire,
    actor_metadata::MetadataDiskDone,
    actor_persist::Completion,
    actor_work::{VerifyCompletion, VerifySlot, VerifyWork},
};

#[path = "actor_verify_post.rs"]
pub(super) mod post;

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

impl SessionActor {
    fn dispatch_verify<F>(
        &mut self,
        id: TorrentId,
        generation: u64,
        progress: f64,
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
        self.work.verifying = VerifySlot::Running(id, progress);
        self.work.torrent_jobs.insert(id);
        Ok(())
    }

    pub(super) fn start_verify(&mut self) -> Result<(), EngineError> {
        let Some((id, generation)) = self.inbox.state.torrents.verify.active() else {
            if matches!(self.work.verifying, VerifySlot::Paused(..)) {
                self.work.verifying = VerifySlot::Idle;
            }
            return Ok(());
        };
        if matches!(self.work.verifying, VerifySlot::Running(..))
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
            let progress = work.progress();
            return self
                .dispatch_verify(id, generation, progress, move || Ok(step_verify_work(work)));
        }
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return Ok(());
        };
        let (profile, spec, blocks) = (
            self.inbox.config.profile,
            layout_spec(entry)?,
            entry.torrent.blocks,
        );
        let wanted: Vec<bool> = (0..entry
            .torrent
            .file_pieces
            .as_ref()
            .map_or(0, |m| m.file_count()))
            .map(|f| crate::torrent::storage_loc::file_wanted(entry, f))
            .collect();
        let hashes = entry
            .torrent
            .metainfo
            .as_ref()
            .map_or_else(Vec::new, |m| m.pieces.clone());
        self.dispatch_verify(id, generation, 0.0, move || {
            let (layout, any_found) = open_layout_checked(spec, profile)?;
            if !any_found {
                return Ok((None, VerifyStep::Finished));
            }
            let target = VerifyTarget {
                torrent_id: id,
                verify_gen: generation,
                root: layout.root,
                profile,
                file_paths: layout.paths,
                blocks,
                file_pieces: layout.file_pieces,
                piece_hashes: hashes,
            };
            let w = |i: usize| wanted.get(i).copied().unwrap_or(false);
            if !target.all_wanted_empty_exist(w) {
                return Ok((None, VerifyStep::Finished));
            }
            let work = Box::new(VerifyWork {
                target,
                cursor: VerifyCursor::new(),
                files: OpenFiles::new(),
                buf: vec![0; VERIFY_SPAN_SIZE],
            });
            Ok(step_verify_work(work))
        })
    }

    pub(super) fn finish_verify(&mut self, c: VerifyCompletion) {
        self.work.verifying = VerifySlot::Idle;
        self.network.dial.want_plans.remove(&c.id);
        let (id, vgen, now) = (c.id, c.generation, self.inbox.seams.clock.now_unix());
        if !self.inbox.state.torrents.verify.is_current(id, vgen) {
            self.work.torrent_jobs.remove(&id);
            self.pump_layouts();
            return;
        }
        let (next, step) = match c.result {
            Ok(v) => v,
            Err(error) => {
                self.work.torrent_jobs.remove(&id);
                self.pump_layouts();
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
            let (mut pending_move, mut in_dl) = (false, false);
            if let Some(e) = torrents.get(&id)
                && let Some(inc) = e.resume.incomplete_dir.as_deref().filter(|d| !d.is_empty())
                && completeness(e) != Completeness::Leech
            {
                let dl = e.resume.download_dir.as_deref().unwrap_or_default();
                (pending_move, in_dl) = (!paths_equal(inc, dl), paths_equal(inc, dl));
            }
            if finished && let Some(hash) = running {
                let ann = &mut self.network.discovery.announcer;
                if !ann.is_running(hash) {
                    ann.queue_event(hash, AnnounceEvent::Started, now);
                }
            }
            if finished
                && in_dl
                && let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id)
            {
                e.resume.incomplete_dir = None;
                e.flags.mark_dirty(&mut e.torrent);
            }
            let move_prev = (finished && pending_move).then(|| self.previous_completeness(id));
            self.refresh_verified_paths(id, now, finished, move_prev);
            self.promote_queued(now);
            self.touch_view();
            let _ = self.start_verify();
            return;
        }
        if let Some(work) = next {
            if self.work.reserve().is_err() || !self.work.disk.has_capacity() {
                self.work.torrent_jobs.remove(&id);
                self.work.verifying = VerifySlot::Paused(id, vgen, work);
                self.pump_layouts();
            } else {
                let progress = work.progress();
                if self
                    .dispatch_verify(id, vgen, progress, move || Ok(step_verify_work(work)))
                    .is_err()
                {
                    self.work.torrent_jobs.remove(&id);
                    self.pump_layouts();
                }
            }
        } else {
            self.work.torrent_jobs.remove(&id);
            self.pump_layouts();
        }
    }

    pub(super) fn promote_queued(&mut self, now: i64) {
        let mut ann = self.inbox.state.torrents.promote_queued(now);
        for (qid, qhash) in ann.drain(..) {
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&qid)
                && e.torrent.completed_blocks.count() > 0
            {
                e.flags.needs_tamper_check = true;
            }
            let ann = &mut self.network.discovery.announcer;
            if !ann.is_running(qhash) {
                ann.queue_event(qhash, AnnounceEvent::Started, now);
            }
            self.prepare_layout(qid);
            self.touch_view();
        }
    }
}

fn step_verify_work(mut work: Box<VerifyWork>) -> (Option<Box<VerifyWork>>, VerifyStep) {
    let step = work
        .cursor
        .step_span(&work.target, &mut work.files, &mut work.buf);
    (Some(work), step)
}
