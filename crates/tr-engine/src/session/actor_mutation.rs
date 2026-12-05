//! Stage durable torrent changes and commit their worker results.

use tr_codec::json::Value;

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::session::Reply;
use crate::session::cmd_torrent::{
    AddPlan, AddRequest, AddSource, MoveResult, MoveTicket, PreparedAdd, TorrentCommands,
    TorrentDiskCancel, TorrentDiskCommit, TorrentDiskPlan, TorrentReply, prepare_add,
};

use super::{Completion, SessionActor};

impl SessionActor {
    pub(super) fn add(&mut self, args: Value, reply: Reply<Value>) {
        if let Some(result) = self.magnet_duplicate(&args) {
            let _ = reply.send(result);
            return;
        }
        if let Err(error) = self.work.admit() {
            let _ = reply.send(Err(error));
            return;
        }
        let cfg = self.inbox.config.clone();
        let _ = self.work.disk(
            DiskJobKind::Read,
            move || prepare_add(&cfg, args).map(Box::new),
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
            Err(error) => {
                let _ = reply.send(Err(error));
                return;
            }
        };
        match &request.source {
            AddSource::Url { url, cookies } => {
                let url = url.clone();
                let cookies = cookies.clone();
                self.add_from_url(request, url, cookies, reply);
            }
            AddSource::Path(path) => {
                let path = path.clone();
                self.add_from_path(request, path, reply);
            }
            AddSource::Metainfo(_) | AddSource::Magnet(_) => {
                self.complete_add(request, reply, None)
            }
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
            Some(Err(error)) => {
                let _ = reply.send(Err(error));
                return;
            }
            None => {}
        }
        self.start_loaded_add(request, reply);
    }

    pub(super) fn with_torrents(
        &mut self,
        reply: Reply<Value>,
        apply: impl FnOnce(&mut TorrentCommands<'_>) -> Result<TorrentReply, EngineError>,
    ) {
        let result = self.with_context(apply).and_then(|reply| {
            for event in reply.events {
                self.apply_event_effects(&event);
                self.publish(event);
            }
            reply.error.map_or(Ok(reply.result), Err)
        });
        let _ = reply.send(result);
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
        let plan = match self
            .work
            .admit()
            .and_then(|()| self.with_context(|ctx| ctx.prepare_move(&args)))
        {
            Ok(plan) => plan,
            Err(error) => {
                let _ = reply.send(Err(error));
                return;
            }
        };
        let tickets = plan.tickets;
        for t in &tickets {
            self.work.close_torrent_files(t.id);
            self.work.pending_move_torrents.insert(t.id);
        }
        let complete = tickets.clone();
        if self
            .work
            .disk(
                DiskJobKind::DurableWrite,
                move || plan.job.run(),
                move |result| {
                    Completion::Move(complete, reply, result.and_then(std::convert::identity))
                },
            )
            .is_ok()
        {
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
}

pub(super) struct DiskDone {
    ids: Vec<crate::torrent::TorrentId>,
    reply: Reply<Value>,
    cancel: Option<TorrentDiskCancel>,
    result: Result<TorrentDiskCommit, EngineError>,
    stopping: Vec<tr_codec::InfoHash>,
}

impl SessionActor {
    pub(super) fn torrent_disk(
        &mut self,
        reply: Reply<Value>,
        prepare: impl FnOnce(&mut TorrentCommands<'_>) -> Result<TorrentDiskPlan, EngineError>,
    ) {
        let plan = self.work.admit().and_then(|()| self.with_context(prepare));
        let TorrentDiskPlan { ids, job, cancel, stopping } = match plan {
            Ok(plan) => plan,
            Err(error) => {
                let _ = reply.send(Err(error));
                return;
            }
        };
        ids.iter().for_each(|&id| self.work.release_torrent(id));
        let worker = if ids.iter().any(|id| self.work.torrent_jobs.contains(id)) {
            Err(super::busy("torrent disk operation already pending"))
        } else {
            self.work
                .disk
                .try_submit(DiskJobKind::DurableWrite, job)
                .map_err(super::busy)
        };
        let receiver = match worker {
            Ok(receiver) => receiver,
            Err(error) => {
                self.cancel_torrent_disk(cancel);
                let _ = reply.send(Err(error));
                return;
            }
        };
        self.announce_stopped(&stopping);
        self.work.torrent_jobs.extend(&ids);
        let _ = self.work.spawn(async move {
            let result = receiver
                .await
                .map_err(std::io::Error::other)
                .map_err(EngineError::from);
            Completion::TorrentDisk(Box::new(DiskDone {
                ids,
                reply,
                cancel,
                result,
                stopping,
            }))
        });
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
        match done.result {
            Ok(commit) => self.with_torrents(done.reply, commit),
            Err(error) => {
                self.cancel_torrent_disk(done.cancel);
                let _ = done.reply.send(Err(error));
            }
        }
        self.reannounce_survivors(&done.stopping);
    }

    pub(super) fn start_loaded_add(&mut self, request: AddRequest, reply: Reply<Value>) {
        let plan = self
            .work
            .admit()
            .and_then(|()| self.with_context(|ctx| ctx.prepare_loaded_add(request)));
        let prepared = match plan {
            Ok(AddPlan::New(prepared)) => prepared,
            Ok(AddPlan::Duplicate(duplicate)) => {
                let _ = reply.send(duplicate.error.map_or(Ok(duplicate.result), Err));
                return;
            }
            Err(error) => {
                let _ = reply.send(Err(error));
                return;
            }
        };
        let hash = prepared.hash();
        if !self.work.pending_adds.insert(hash) {
            let _ = reply.send(Err(super::busy("torrent add already pending")));
            return;
        }
        if self
            .work
            .disk(
                DiskJobKind::DurableWrite,
                move || prepared.persist(),
                move |result| Completion::Add(hash, reply, result.and_then(std::convert::identity)),
            )
            .is_err()
        {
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
        let mut committed = false;
        self.with_torrents(reply, |ctx| {
            let out = ctx.commit_add(result?);
            committed = out.is_ok();
            out
        });
        if !committed {
            PreparedAdd::rollback_unlink(&mut self.work.disk, rollback);
        }
    }
}
