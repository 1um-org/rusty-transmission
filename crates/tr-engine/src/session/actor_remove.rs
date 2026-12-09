#![forbid(unsafe_code)]

//! `torrent_remove` admission: queue behind a state save or a pending per-torrent disk job.

use tr_codec::json::Value;

use super::SessionActor;
use super::actor_commands::{busy, respond};
use super::actor_persist::SaveCompletion;
use crate::error::EngineError;
use crate::session::cmd_torrent::select_ids_for_args;
use crate::session::{EngineHandleError, Reply};
use crate::torrent::TorrentId;

/// A queued remove is answered `Busy` once it has waited this long, as it was before queueing.
const REMOVE_WAIT_MS: i64 = 10_000;

/// A `torrent_remove` waiting for a save or a torrent job slot; `queued_at_ms` is the first queue time.
#[derive(Debug)]
pub struct QueuedRemove {
    args: Value,
    reply: Reply<Value>,
    queued_at_ms: i64,
}

impl SessionActor {
    /// Runs a remove now, or queues it (FIFO, bounded) while a save is pending, one of its
    /// torrents holds a `torrent_jobs` slot (e.g. the post-verify path refresh), or an earlier
    /// queued remove fences it. Selections that match no torrent change no state and run now.
    pub(super) fn submit_remove(&mut self, args: Value, reply: Reply<Value>) {
        let queued_at_ms = self.inbox.seams.clock.now_millis();
        self.submit_queued(QueuedRemove {
            args,
            reply,
            queued_at_ms,
        });
    }

    fn submit_queued(&mut self, queued: QueuedRemove) {
        if self.work.closing {
            return respond(queued.reply, Err(EngineHandleError::Closed.into()));
        }
        let ids = self.selected(&queued.args);
        let blocked = ids.iter().any(|id| self.work.slot_taken(id));
        if ids.is_empty() || !(self.work.saving || blocked) {
            let args = queued.args;
            return self.torrent_disk(queued.reply, |ctx| ctx.prepare_remove(&args));
        }
        match self.reload_pin.defer_remove(queued) {
            Ok(()) => self.work.remove_fence.extend(ids),
            Err(queued) => respond(queued.reply, Err(busy("deferred remove queue is full"))),
        }
    }

    /// `Busy` when a queued remove fences a selected torrent, else the usual admission check;
    /// used by mutations that bypass `torrent_disk` (`set_location` with `move`).
    pub(super) fn unfenced(&mut self, args: &Value) -> Result<(), EngineError> {
        if self
            .selected(args)
            .iter()
            .any(|id| self.work.remove_fence.contains(id))
        {
            return Err(busy("torrent remove pending"));
        }
        self.work.admit()
    }

    fn selected(&self, args: &Value) -> Vec<TorrentId> {
        let now = self.inbox.seams.clock.now_unix();
        select_ids_for_args(&self.inbox.state, args, now)
    }

    /// Re-submits queued removes in order with their first queue time; still-blocked ones queue
    /// again (rebuilding the fence), and closing answers every one with `Closed`.
    pub(super) fn drain_deferred_removes(&mut self) {
        let queued = self.reload_pin.take_deferred_removes();
        if queued.is_empty() {
            return;
        }
        self.work.remove_fence.clear();
        queued.into_iter().for_each(|q| self.submit_queued(q));
        if !self.work.closing {
            self.resume_held_work();
        }
    }

    /// Any completion can free a save or a `torrent_jobs` slot a queued remove waits on.
    pub(super) fn drain_removes_after_completion(&mut self) {
        if !self.work.saving {
            self.drain_deferred_removes();
        }
    }

    /// Queued removes run before a deferred reload, which may start a new save.
    pub(super) async fn finish_save_then_drain(&mut self, done: SaveCompletion) {
        self.finish_save(done);
        self.drain_deferred_removes();
        self.drain_deferred_reload().await;
    }

    /// Peer tick, also while saving: answers removes queued for `REMOVE_WAIT_MS` with `Busy`,
    /// re-submits the rest, and resumes disk work the fence held back.
    pub(super) fn expire_deferred_removes(&mut self) {
        let now_ms = self.inbox.seams.clock.now_millis();
        let queued = self.reload_pin.take_deferred_removes();
        if queued.is_empty() {
            return;
        }
        // A wall clock stepped backwards counts as expired, so the wait stays bounded.
        let (expired, kept): (Vec<_>, Vec<_>) = queued.into_iter().partition(|q| {
            let waited = now_ms.saturating_sub(q.queued_at_ms);
            !(0..REMOVE_WAIT_MS).contains(&waited)
        });
        self.work.remove_fence.clear();
        kept.into_iter().for_each(|q| self.submit_queued(q));
        if expired.is_empty() {
            return;
        }
        for q in expired {
            respond(q.reply, Err(busy("torrent disk operation still pending")));
        }
        self.resume_held_work();
    }

    /// Restarts the wire flush and verify the fence may have held back.
    fn resume_held_work(&mut self) {
        self.rearm_disk_flush();
        if let Err(error) = self.start_verify() {
            log::debug!("verify resume after a queued remove failed: {error}");
        }
    }
}
