//! Stage durable torrent changes and commit their worker results.

use tr_codec::json::Value;

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::Reply;
use crate::session::cmd_torrent::{
    AddPlan, AddRequest, AddSource, MoveResult, MoveTicket, PreparedAdd, TorrentCommands,
    TorrentDiskCancel, TorrentDiskCommit, TorrentDiskPlan, TorrentReply, prepare_add,
};

use super::actor_commands::respond;
use super::{Completion, SessionActor};

pub(super) struct DiskDone {
    ids: Vec<crate::torrent::TorrentId>,
    reply: Reply<Value>,
    cancel: Option<TorrentDiskCancel>,
    result: Result<TorrentDiskCommit, EngineError>,
    stopping: Vec<tr_codec::InfoHash>,
    drain_pending: bool,
}

impl SessionActor {
    pub(super) fn add(&mut self, args: Value, sync: bool, reply: Reply<Value>) {
        if !sync && let Some(result) = self.magnet_duplicate(&args) {
            return respond(reply, result);
        }
        if let Err(error) = self.work.admit() {
            return respond(reply, Err(error));
        }
        let cfg = self.inbox.config.clone();
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || prepare_add(&cfg, args, sync).map(Box::new),
            |result| Completion::AddRequest(reply, result.and_then(std::convert::identity)),
        );
    }

    pub(super) fn dispatch_add(
        &mut self,
        reply: Reply<Value>,
        result: Result<Box<AddRequest>, EngineError>,
    ) {
        let request = match result {
            Ok(request) => *request,
            Err(error) => return respond(reply, Err(error)),
        };
        match &request.source {
            AddSource::Url { url, cookies } => {
                let (u, c) = (url.clone(), cookies.clone());
                self.add_from_url(request, u, c, reply);
            }
            _ => self.complete_add(request, reply, None),
        }
    }

    pub(super) fn complete_add(
        &mut self,
        mut request: AddRequest,
        reply: Reply<Value>,
        bytes: Option<Result<Vec<u8>, EngineError>>,
    ) {
        match bytes {
            Some(Ok(bytes)) => request.source = AddSource::Metainfo(bytes),
            Some(Err(error)) => return respond(reply, Err(error)),
            None => {}
        }
        self.start_loaded_add(request, reply);
    }

    pub(super) fn with_torrents(
        &mut self,
        reply: Reply<Value>,
        apply: impl FnOnce(&mut TorrentCommands<'_>) -> Result<TorrentReply, EngineError>,
    ) -> bool {
        let result = self.with_context(apply).and_then(|reply| {
            for event in reply.events {
                self.apply_event_effects(&event);
                self.publish(event);
            }
            reply.error.map_or(Ok(reply.result), Err)
        });
        let ok = result.is_ok();
        respond(reply, result);
        ok
    }

    pub(super) fn with_context<T>(
        &mut self,
        apply: impl FnOnce(&mut TorrentCommands<'_>) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let dns = self.work.dns.as_mut();
        apply(&mut TorrentCommands {
            state: &mut self.inbox.state,
            config: &self.inbox.config,
            seams: &self.inbox.seams,
            discovery: &mut self.network.discovery,
            torrent_jobs: &self.work.torrent_jobs,
            dns,
        })
    }

    pub(super) fn set_location(&mut self, args: Value, reply: Reply<Value>) {
        if args.get("move").and_then(Value::as_bool) != Some(true) {
            return self.torrent_disk(reply, |ctx| ctx.prepare_location(&args));
        }
        let admitted = self.work.admit();
        let plan = match admitted.and_then(|()| self.with_context(|ctx| ctx.prepare_move(&args))) {
            Ok(plan) => plan,
            Err(error) => return respond(reply, Err(error)),
        };
        let tickets = plan.tickets;
        for t in &tickets {
            self.work.close_torrent_files(t.id);
            self.cancel_paused_verify(t.id);
            self.work.pending_move_torrents.insert(t.id);
        }
        let complete = tickets.clone();
        let cb = move |r: Result<_, _>| Completion::Move(complete, reply, r.and_then(|x| x));
        let run = move || plan.job.run();
        if self.work.disk(DiskJobKind::DurableWrite, run, cb).is_ok() {
            self.work.pending_moves += 1;
            let _ = self.with_context(|ctx| {
                ctx.mark_move_started(&tickets);
                Ok(())
            });
        } else {
            for t in &tickets {
                self.work.pending_move_torrents.remove(&t.id);
            }
            let _ = self.with_context(|ctx| {
                ctx.cancel_move(tickets);
                Ok(())
            });
        }
    }

    pub(super) fn finish_relocation(
        &mut self,
        tickets: Vec<MoveTicket>,
        reply: Reply<Value>,
        results: Result<Vec<MoveResult>, EngineError>,
    ) {
        self.work.pending_moves = self.work.pending_moves.saturating_sub(1);
        for t in &tickets {
            self.work.pending_move_torrents.remove(&t.id);
        }
        self.with_torrents(reply, |ctx| ctx.finish_move(tickets, results));
    }

    pub(super) fn rename_path(&mut self, args: Value, reply: Reply<Value>) {
        if let super::actor_work::VerifySlot::Paused(pid, ..) = self.work.verifying {
            let now = self.inbox.seams.clock.now_unix();
            if crate::session::cmd_torrent::select_ids_for_args(&self.inbox.state, &args, now)
                .contains(&pid)
            {
                return respond(reply, Err(super::busy("verification is in progress")));
            }
        }
        self.torrent_disk(reply, |ctx| ctx.prepare_rename(&args));
    }

    pub(super) fn torrent_disk(
        &mut self,
        reply: Reply<Value>,
        prepare: impl FnOnce(&mut TorrentCommands<'_>) -> Result<TorrentDiskPlan, EngineError>,
    ) {
        let plan = match self.work.admit().and_then(|()| self.with_context(prepare)) {
            Ok(plan) => plan,
            Err(error) => return respond(reply, Err(error)),
        };
        let (ids, job, cancel, stopping) = (plan.ids, plan.job, plan.cancel, plan.stopping);
        let (drain_pending, disconnect) = (plan.drain_pending, plan.disconnect);
        let submitted = if ids.iter().any(|id| self.work.torrent_jobs.contains(id)) {
            Err(super::busy("torrent disk operation already pending"))
        } else {
            self.work.reserve_handle().and_then(|handle| {
                ids.iter().for_each(|&id| self.work.release_torrent(id));
                let rx = self.work.disk.try_submit(DiskJobKind::DurableWrite, job);
                rx.map(|rx| (handle, rx)).map_err(super::busy)
            })
        };
        let (handle, receiver) = match submitted {
            Ok(pair) => pair,
            Err(error) => {
                self.cancel_torrent_disk(cancel);
                return respond(reply, Err(error));
            }
        };
        let (track, announce) = (ids.clone(), stopping.clone());
        self.work.spawn_reserved(&handle, async move {
            let result = receiver.await.map_err(|e| std::io::Error::other(e).into());
            Completion::TorrentDisk(Box::new(DiskDone {
                ids,
                reply,
                cancel,
                result,
                stopping,
                drain_pending,
            }))
        });
        if drain_pending {
            track.iter().for_each(|&id| self.cancel_paused_verify(id));
        }
        if disconnect {
            for &id in &track {
                self.work.pending_pieces.remove(&id);
                self.cancel_paused_verify(id);
                self.clear_layout_state(id);
                self.network.layout_queue.remove(id);
                self.network.local.layout_pending.remove(&id);
                for peer in self.network.manager.remove_torrent(id) {
                    self.disconnect(peer);
                }
            }
        }
        self.work.torrent_jobs.extend(track);
        self.announce_stopped(&announce);
    }

    fn cancel_torrent_disk(&mut self, cancel: Option<TorrentDiskCancel>) {
        if let Some(cancel) = cancel {
            let _ = self.with_context(|ctx| {
                cancel(ctx);
                Ok(())
            });
        }
    }

    pub(super) fn finish_torrent_disk(&mut self, done: DiskDone) {
        self.work.torrent_jobs.retain(|id| !done.ids.contains(id));
        for &id in &done.ids {
            self.network.dial.want_plans.remove(&id);
        }
        match done.result {
            Ok(commit) => {
                let ok = self.with_torrents(done.reply, commit);
                if ok && done.drain_pending {
                    for &id in &done.ids {
                        self.work.pending_pieces.remove(&id);
                        self.work.release_torrent(id);
                        self.cancel_paused_verify(id);
                    }
                }
            }
            Err(error) => {
                self.cancel_torrent_disk(done.cancel);
                respond(done.reply, Err(error));
            }
        }
        self.pump_layouts();
        self.reannounce_survivors(&done.stopping);
    }

    pub(super) fn start_loaded_add(&mut self, request: AddRequest, reply: Reply<Value>) {
        let sync = request.sync;
        let admitted = self.work.admit();
        let plan = admitted.and_then(|()| self.with_context(|ctx| ctx.prepare_loaded_add(request)));
        let prepared = match plan {
            Ok(AddPlan::New(prepared)) => prepared,
            Ok(AddPlan::Duplicate(duplicate, stored_name)) => {
                let out = duplicate.error.map_or(Ok(duplicate.result), Err);
                if sync {
                    self.sync_duplicate_add(stored_name, reply, out);
                } else {
                    respond(reply, out);
                }
                return;
            }
            Err(error) => return respond(reply, Err(error)),
        };
        let hash = prepared.hash();
        if !self.work.pending_adds.insert(hash) {
            return respond(reply, Err(super::busy("torrent add already pending")));
        }
        let cb = move |r: Result<_, _>| Completion::Add(hash, reply, r.and_then(|x| x));
        let run = move || prepared.persist();
        if self.work.disk(DiskJobKind::DurableWrite, run, cb).is_err() {
            self.work.pending_adds.remove(&hash);
        }
    }

    pub(super) fn finish_add(
        &mut self,
        hash: tr_codec::InfoHash,
        reply: Reply<Value>,
        result: Result<Box<PreparedAdd>, EngineError>,
    ) {
        self.work.pending_adds.remove(&hash);
        let rollback = result.as_ref().ok().and_then(|add| add.rollback_target());
        let committed = self.with_torrents(reply, |ctx| ctx.commit_add(result?));
        if committed {
            self.flush_due_announces();
        } else {
            PreparedAdd::rollback_unlink(&mut self.work.disk, rollback);
        }
    }
}
