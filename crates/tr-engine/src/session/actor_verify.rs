//! Advance torrent verification through bounded disk jobs.

use tr_codec::wire::ltep::UtMetadata;

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::io_faults::IoFault;
use crate::session::on_io::{
    MetadataServeDone, VerifyResult, can_serve_metadata, on_verify_result, prepare_metadata_serve,
    read_metadata_piece,
};
use crate::torrent::TorrentId;
use crate::torrent::completion::{Completeness, completeness, paths_equal};
use crate::torrent::verify::VerifyStep;

use super::{
    SessionActor, accepts_wire,
    actor_metadata::MetadataDiskDone,
    actor_persist::Completion,
    actor_work::{VerifyCompletion, VerifySlot},
};

#[path = "actor_verify_post.rs"]
pub(super) mod post;
#[path = "actor_verify_start.rs"]
mod start;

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
                self.fail_torrent_io(id, IoFault::Verify, &error.to_string(), now);
                self.pump_layouts();
                let _ = self.start_verify();
                return;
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
                    .dispatch_verify(id, vgen, progress, move || {
                        Ok(start::step_verify_work(work))
                    })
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
