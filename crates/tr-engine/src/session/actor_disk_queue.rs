#![forbid(unsafe_code)]

//! Per-torrent disk mutation admission (`torrent_remove`, `torrent_set_location`,
//! `torrent_rename_path`): queue behind a pending per-torrent disk job (removes also behind a
//! state save) instead of failing `Busy`.

use tr_codec::json::Value;

use super::SessionActor;
use super::actor_commands::{busy, respond};
use super::actor_persist::SaveCompletion;
use crate::error::EngineError;
use crate::session::cmd_torrent::select_ids_for_args;
use crate::session::{EngineHandleError, Reply};
use crate::torrent::TorrentId;

/// A queued mutation is answered `Busy` once it has waited this long, as it was before queueing.
const MUTATION_WAIT_MS: i64 = 10_000;

/// The disk mutations that queue; each runs through its usual command path once admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MutationKind {
    Remove,
    SetLocation,
    RenamePath,
}

/// A mutation waiting for a torrent job slot (or a save); `queued_at_ms` is the first queue time.
#[derive(Debug)]
pub struct QueuedMutation {
    kind: MutationKind,
    args: Value,
    reply: Reply<Value>,
    queued_at_ms: i64,
}

impl SessionActor {
    /// Runs a mutation now, or queues it (FIFO, bounded) while one of its torrents holds a
    /// `torrent_jobs` slot (e.g. the post-verify path refresh or a wire flush), is moving, or is
    /// fenced by an earlier queued mutation; a remove also queues while a save is pending.
    /// Selections that match no torrent change no state and run now.
    pub(super) fn submit_mutation(&mut self, kind: MutationKind, args: Value, reply: Reply<Value>) {
        let queued_at_ms = self.inbox.seams.clock.now_millis();
        self.submit_queued(QueuedMutation {
            kind,
            args,
            reply,
            queued_at_ms,
        });
    }

    /// Returns whether the mutation went back on the queue.
    fn submit_queued(&mut self, queued: QueuedMutation) -> bool {
        if self.work.closing {
            respond(queued.reply, Err(EngineHandleError::Closed.into()));
            return false;
        }
        let ids = self.selected(&queued.args);
        // `slot_taken` covers the active fence too, so a later mutation of a fenced torrent always
        // queues behind the earlier one; a drain clears the fence and rebuilds it in order.
        let blocked = ids.iter().any(|id| {
            self.work.slot_taken(id)
                || self.work.mutation_fence.contains(id)
                || self.work.pending_move_torrents.contains(id)
        });
        let saving = self.work.saving && queued.kind == MutationKind::Remove;
        if ids.is_empty() || !(saving || blocked) {
            self.run_mutation(queued);
            return false;
        }
        match self.reload_pin.defer_mutation(queued) {
            Ok(()) => {
                self.work.mutation_fence.extend(ids);
                true
            }
            Err(queued) => {
                respond(queued.reply, Err(busy("deferred mutation queue is full")));
                false
            }
        }
    }

    fn run_mutation(&mut self, queued: QueuedMutation) {
        let (args, reply) = (queued.args, queued.reply);
        match queued.kind {
            MutationKind::Remove => self.torrent_disk(reply, |ctx| ctx.prepare_remove(&args)),
            MutationKind::SetLocation => self.set_location(args, reply),
            MutationKind::RenamePath => self.rename_path(args, reply),
        }
    }

    /// `Busy` when a queued mutation fences a selected torrent, else the usual admission check;
    /// used by mutations that bypass `torrent_disk` (`set_location` with `move`, also from uploads).
    pub(super) fn unfenced(&mut self, args: &Value) -> Result<(), EngineError> {
        if self
            .selected(args)
            .iter()
            .any(|id| self.work.mutation_fence.contains(id))
        {
            return Err(busy("torrent mutation pending"));
        }
        self.work.admit()
    }

    fn selected(&self, args: &Value) -> Vec<TorrentId> {
        let now = self.inbox.seams.clock.now_unix();
        select_ids_for_args(&self.inbox.state, args, now)
    }

    /// Re-submits queued mutations in order with their first queue time; still-blocked ones queue
    /// again (rebuilding the fence), and closing answers every one with `Closed`.
    pub(super) fn drain_deferred_mutations(&mut self) {
        self.retry_deferred_mutations(true);
    }

    /// Any completion can free a save or a `torrent_jobs` slot or a move a queued mutation waits on.
    pub(super) fn drain_mutations_after_completion(&mut self) {
        if !self.work.saving {
            self.drain_deferred_mutations();
        }
    }

    /// Queued mutations run before a deferred reload, which may start a new save.
    pub(super) async fn finish_save_then_drain(&mut self, done: SaveCompletion) {
        self.finish_save(done);
        self.drain_deferred_mutations();
        self.drain_deferred_reload().await;
    }

    /// Peer tick, also while saving: answers mutations queued for `MUTATION_WAIT_MS` with `Busy`,
    /// re-submits the rest, and resumes disk work the fence held back.
    pub(super) fn expire_deferred_mutations(&mut self) {
        self.retry_deferred_mutations(false);
    }

    fn retry_deferred_mutations(&mut self, resume_if_still_queued: bool) {
        let queued = self.reload_pin.take_deferred_mutations();
        if queued.is_empty() {
            return;
        }
        let now_ms = self.inbox.seams.clock.now_millis();
        self.work.mutation_fence.clear();
        let mut resume = resume_if_still_queued;
        for q in queued {
            // A wall clock stepped backwards counts as expired, so the wait stays bounded.
            let waited = now_ms.saturating_sub(q.queued_at_ms);
            if !self.work.closing && !(0..MUTATION_WAIT_MS).contains(&waited) {
                respond(q.reply, Err(busy("torrent disk operation still pending")));
                resume = true;
            } else {
                resume |= !self.submit_queued(q);
            }
        }
        if resume && !self.work.closing {
            self.resume_held_work();
        }
    }

    /// Restarts the wire flush and verify the fence may have held back.
    fn resume_held_work(&mut self) {
        self.rearm_disk_flush();
        if let Err(error) = self.start_verify() {
            log::debug!("verify resume after a queued mutation failed: {error}");
        }
    }
}
