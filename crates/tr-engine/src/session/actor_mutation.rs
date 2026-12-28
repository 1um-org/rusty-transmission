//! Stage durable torrent changes and commit their worker results.

use std::path::PathBuf;

use tr_codec::{InfoHash, json::Value};

use crate::disk::{DiskJobKind, open_files::OpenFilesDeltas};
use crate::error::EngineError;
use crate::session::Reply;
use crate::session::cmd_torrent::{
    AddPlan, AddRequest, AddSource, MoveResult, PreparedAdd, TorrentCommands, TorrentDiskCancel,
    TorrentDiskCommit, TorrentDiskPlan, TorrentReply, prepare_add, select_ids_for_args,
};
use crate::torrent::TorrentId;

use super::actor_commands::respond;
use super::{Completion, SessionActor, actor_work::VerifySlot};

type Res<T> = Result<T, EngineError>;
type VReply = Reply<Value>;

pub(super) struct DiskDone {
    ids: Vec<TorrentId>,
    reply: VReply,
    cancel: Option<TorrentDiskCancel>,
    result: Res<TorrentDiskCommit>,
    stopping: Vec<InfoHash>,
    drain_pending: bool,
}

impl SessionActor {
    pub(super) fn add(&mut self, args: Value, sync: bool, reply: VReply) {
        if !sync && let Some(result) = self.magnet_duplicate(&args) {
            return respond(reply, result);
        }
        if let Err(error) = self.work.admit() {
            return respond(reply, Err(error));
        }
        let cfg = self.inbox.config.clone();
        let cb = |r: Res<_>| Completion::AddRequest(reply, r.and_then(|x| x));
        let run = move || prepare_add(&cfg, args, sync).map(Box::new);
        let _ = self.work.disk(DiskJobKind::Read, run, cb);
    }
    pub(super) fn dispatch_add(&mut self, reply: VReply, result: Res<Box<AddRequest>>) {
        let request = match result {
            Ok(request) => *request,
            Err(error) => return respond(reply, Err(error)),
        };
        if let AddSource::Url { url, cookies } = &request.source {
            let (u, c) = (url.clone(), cookies.clone());
            self.add_from_url(request, u, c, reply);
        } else {
            self.complete_add(request, reply, None);
        }
    }
    pub(super) fn complete_add(
        &mut self,
        mut request: AddRequest,
        reply: VReply,
        bytes: Option<Res<Vec<u8>>>,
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
        reply: VReply,
        apply: impl FnOnce(&mut TorrentCommands<'_>) -> Res<TorrentReply>,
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
        apply: impl FnOnce(&mut TorrentCommands<'_>) -> Res<T>,
    ) -> Res<T> {
        let dns = self.work.dns.as_mut();
        apply(&mut TorrentCommands {
            state: &mut self.inbox.state,
            config: &self.inbox.config,
            seams: &self.inbox.seams,
            discovery: &mut self.network.discovery,
            job_running: &|id| self.work.ownership.job_running(id),
            dns,
        })
    }
    fn with_ctx_unit(&mut self, apply: impl FnOnce(&mut TorrentCommands<'_>)) {
        let _ = self.with_context(|ctx| {
            apply(ctx);
            Ok(())
        });
    }
    pub(super) fn set_location(&mut self, args: Value, reply: VReply) {
        self.set_location_from(args, None, reply);
    }
    pub(super) fn set_location_from(&mut self, args: Value, src: Option<PathBuf>, reply: VReply) {
        if args.get("move").and_then(Value::as_bool) != Some(true) {
            return self.torrent_disk(reply, |ctx| ctx.prepare_location(&args));
        }
        let prep = |c: &mut TorrentCommands<'_>| match src {
            Some(s) => c.prepare_move_from(&args, Some(s)),
            None => c.prepare_move(&args),
        };
        let plan = match self.unfenced(&args).and_then(|()| self.with_context(prep)) {
            Ok(plan) => plan,
            Err(error) => return respond(reply, Err(error)),
        };
        let tickets = plan.tickets;
        for t in &tickets {
            self.work.close_torrent_files(t.id);
            self.cancel_paused_verify(t.id);
            self.work.ownership.begin_move(t.id);
        }
        let complete = tickets.clone();
        let cb = move |r: Res<(Res<Vec<MoveResult>>, OpenFilesDeltas)>| {
            let (results, deltas) = r.unwrap_or_else(|e| (Err(e), Default::default()));
            Completion::Move(Box::new(super::actor_work::MoveDone {
                tickets: complete,
                reply,
                results,
                deltas,
            }))
        };
        let run = move || plan.job.run();
        if self.work.disk(DiskJobKind::DurableWrite, run, cb).is_ok() {
            self.work.pending_moves += 1;
            self.with_ctx_unit(|c| c.mark_move_started(&tickets));
        } else {
            for t in &tickets {
                self.work.ownership.end_move(&t.id);
            }
            self.with_ctx_unit(|c| c.cancel_move(tickets));
        }
    }
    pub(super) fn finish_relocation(&mut self, done: super::actor_work::MoveDone) {
        let (tickets, reply, results) = (done.tickets, done.reply, done.results);
        super::actor_telemetry::sync::fold_file_deltas(&mut self.telemetry.process, done.deltas);
        self.work.pending_moves = self.work.pending_moves.saturating_sub(1);
        for t in &tickets {
            self.work.ownership.end_move(&t.id);
        }
        let (mut faults, moved) = (0, results.iter().flatten().any(Result::is_ok));
        self.with_torrents(reply, |ctx| ctx.finish_move(tickets, results, &mut faults));
        self.rearm_disk_flush();
        for _ in 0..faults {
            self.count_fault(crate::session::io_faults::IoFault::Write);
        }
        // The move journal is gone: until this save, a crash boots from the old folder.
        if moved
            && !self.work.closing
            && let Err(error) = self.save_state(&mut None)
        {
            log::debug!("relocation resume save deferred: {error}");
            self.network.timers.save_soon(tokio::time::Instant::now());
        }
    }
    pub(super) fn rename_path(&mut self, args: Value, reply: VReply) {
        let now = self.inbox.seams.clock.now_unix();
        if let VerifySlot::Paused(pid, ..) = self.work.verifying
            && select_ids_for_args(&self.inbox.state, &args, now).contains(&pid)
        {
            return respond(reply, Err(super::busy("verification is in progress")));
        }
        self.torrent_disk(reply, |ctx| ctx.prepare_rename(&args));
    }
    pub(super) fn torrent_disk(
        &mut self,
        reply: VReply,
        prepare: impl FnOnce(&mut TorrentCommands<'_>) -> Res<TorrentDiskPlan>,
    ) {
        let plan = match self.work.admit().and_then(|()| self.with_context(prepare)) {
            Ok(plan) => plan,
            Err(error) => return respond(reply, Err(error)),
        };
        let (ids, job, cancel, stopping) = (plan.ids, plan.job, plan.cancel, plan.stopping);
        let (drain_pending, disconnect) = (plan.drain_pending, plan.disconnect);
        let submitted = if ids.iter().any(|id| self.work.ownership.slot_taken(id)) {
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
        for &id in &track {
            if drain_pending || disconnect {
                self.cancel_paused_verify(id);
            }
            if disconnect {
                self.clear_layout_state(id);
                self.network.layout_queue.remove(id);
                self.network.local.layout_pending.remove(&id);
                let stop = crate::stats::telemetry::DisconnectReason::StopOrShutdown;
                for peer in self.network.manager.remove_torrent(id) {
                    self.disconnect_with(peer, stop);
                }
            }
        }
        for id in track {
            self.work.ownership.claim_job(id);
        }
        self.announce_stopped(&announce);
    }
    fn cancel_torrent_disk(&mut self, cancel: Option<TorrentDiskCancel>) {
        if let Some(cancel) = cancel {
            self.with_ctx_unit(cancel);
        }
    }
    pub(super) fn finish_torrent_disk(&mut self, done: DiskDone) {
        for id in &done.ids {
            self.work.ownership.release_job(id);
        }
        let plans = &mut self.network.dial.want_plans;
        plans.retain(|id, _| !done.ids.contains(id));
        match done.result {
            Ok(commit) => {
                if self.with_torrents(done.reply, commit) && done.drain_pending {
                    self.network.timers.save_soon(tokio::time::Instant::now());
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
    pub(super) fn start_loaded_add(&mut self, request: AddRequest, reply: VReply) {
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
        let cb = move |r: Res<_>| Completion::Add(hash, reply, r.and_then(|x| x));
        let run = move || prepared.persist();
        if self.work.disk(DiskJobKind::DurableWrite, run, cb).is_err() {
            self.work.pending_adds.remove(&hash);
        }
    }
    pub(super) fn finish_add(&mut self, hash: InfoHash, r: VReply, res: Res<Box<PreparedAdd>>) {
        self.work.pending_adds.remove(&hash);
        let rollback = res.as_ref().ok().and_then(|add| add.rollback_target());
        let committed = self.with_torrents(r, |ctx| ctx.commit_add(res?));
        if committed {
            self.submit_added_hook(hash);
            self.flush_due_announces();
        } else {
            PreparedAdd::rollback_unlink(&mut self.work.disk, rollback);
        }
    }
}
