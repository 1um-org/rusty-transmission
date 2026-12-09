#![forbid(unsafe_code)]

//! `torrent_remove` admission: queue behind a state save or a pending per-torrent disk job.

use tr_codec::json::Value;

use super::SessionActor;
use super::actor_commands::{busy, respond};
use crate::session::cmd_torrent::select_ids_for_args;
use crate::session::{EngineHandleError, Reply};

impl SessionActor {
    /// Runs a remove now, or queues it (FIFO, bounded) while a save is pending or one of its
    /// torrents holds a `torrent_jobs` slot, e.g. the post-verify path refresh. Selections that
    /// match no busy torrent (including unparseable `ids`) are never queued.
    pub(super) fn submit_remove(&mut self, args: Value, reply: Reply<Value>) {
        if self.work.closing {
            return respond(reply, Err(EngineHandleError::Closed.into()));
        }
        if !self.work.saving && !self.remove_blocked(&args) {
            return self.torrent_disk(reply, |ctx| ctx.prepare_remove(&args));
        }
        if let Err(reply) = self.reload_pin.defer_remove(args, reply) {
            respond(reply, Err(busy("deferred remove queue is full")));
        }
    }

    fn remove_blocked(&self, args: &Value) -> bool {
        let now = self.inbox.seams.clock.now_unix();
        select_ids_for_args(&self.inbox.state, args, now)
            .iter()
            .any(|id| self.work.torrent_jobs.contains(id))
    }

    /// Re-submits queued removes in order; still-blocked ones queue again, and closing answers
    /// every one with `Closed`.
    pub(super) fn drain_deferred_removes(&mut self) {
        for (args, reply) in self.reload_pin.take_deferred_removes() {
            self.submit_remove(args, reply);
        }
    }
}
