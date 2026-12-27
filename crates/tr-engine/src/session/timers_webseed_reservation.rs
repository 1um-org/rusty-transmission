use std::time::Instant as StdInstant;

use crate::bandwidth::{BandwidthTree, WebseedReservation};
use crate::error::EngineError;
use crate::peer::webseed::{WebseedErrorReason, classify_error};
use crate::session::mediators::WebseedTask;

#[cfg(test)]
use super::BLOCKS_PER_TASK;
use super::WebseedState;

enum TaskOutcome<'a> {
    Finished {
        error: Option<&'a EngineError>,
        synthesized_failure: bool,
        used: Option<u64>,
    },
    Cancelled,
}

impl WebseedState {
    pub(crate) fn finish_reserved_task(
        &mut self,
        task: &WebseedTask,
        success: bool,
        used: Option<u64>,
        bandwidth: &mut BandwidthTree,
        now_ms: i64,
        now: StdInstant,
    ) {
        self.release_task(
            task.task_id,
            TaskOutcome::Finished {
                error: None,
                synthesized_failure: !success,
                used,
            },
            Some(bandwidth),
            (now_ms, now),
        );
    }

    pub(crate) fn finish_reserved_task_with_error(
        &mut self,
        task: &WebseedTask,
        error: Option<&EngineError>,
        used: Option<u64>,
        bandwidth: &mut BandwidthTree,
        now_ms: i64,
        now: StdInstant,
    ) {
        self.release_task(
            task.task_id,
            TaskOutcome::Finished {
                error,
                synthesized_failure: false,
                used,
            },
            Some(bandwidth),
            (now_ms, now),
        );
    }

    /// True while `task` holds a live seed ticket, so a failed finish applies the seed's backoff.
    pub(crate) fn backoff_pending(&self, task: &WebseedTask) -> bool {
        let pending = self.pending.iter().find(|p| p.task_id == task.task_id);
        pending.is_some_and(|p| {
            self.entries.get(&p.torrent).is_some_and(|entry| {
                entry.generation == p.seed_gen && entry.seeds.get(p.url_idx).is_some()
            })
        })
    }

    pub(crate) fn cancel_task(
        &mut self,
        task: &WebseedTask,
        bandwidth: &mut BandwidthTree,
        now_ms: i64,
        now: StdInstant,
    ) {
        self.release_task(
            task.task_id,
            TaskOutcome::Cancelled,
            Some(bandwidth),
            (now_ms, now),
        );
    }

    fn release_task(
        &mut self,
        task_id: u64,
        outcome: TaskOutcome<'_>,
        bandwidth: Option<&mut BandwidthTree>,
        timing: (i64, StdInstant),
    ) {
        let (completed, error, synthesized_failure, used) = match outcome {
            TaskOutcome::Finished {
                error,
                synthesized_failure,
                used,
            } => (true, error, synthesized_failure, used),
            TaskOutcome::Cancelled => (false, None, false, Some(0)),
        };
        let (now_ms, now) = timing;
        let pending = self
            .pending
            .iter()
            .position(|p| p.task_id == task_id)
            .map(|idx| self.pending.remove(idx));
        let Some(pending) = pending else { return };
        let torrent = pending.torrent;
        if let Some(count) = self.active.get_mut(&torrent) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.active.remove(&torrent);
            }
        }
        for block in pending.blocks {
            self.in_flight.remove(&(torrent, block));
        }
        let mut recorded_reason = None;
        if let Some(entry) = self.entries.get_mut(&torrent)
            && entry.generation == pending.seed_gen
            && let Some(seed) = entry.seeds.get_mut(pending.url_idx)
        {
            if completed {
                if let Some(err) = error {
                    let (_, reason) = seed.1.finish_with_error(pending.ticket, Some(err), now);
                    recorded_reason = reason.or_else(|| Some(classify_error(err).0));
                } else {
                    seed.1.finish(pending.ticket, !synthesized_failure, now);
                    if synthesized_failure {
                        recorded_reason = Some(WebseedErrorReason::Other);
                    }
                }
            } else {
                seed.1.cancel(pending.ticket);
            }
        } else if completed {
            if let Some(err) = error {
                recorded_reason = Some(classify_error(err).0);
            } else if synthesized_failure {
                recorded_reason = Some(WebseedErrorReason::Other);
            }
        }
        if let Some(reason) = recorded_reason {
            self.record_error(reason);
        }
        if let (Some(reservation), Some(bandwidth)) = (pending.reservation, bandwidth) {
            let charged = used.unwrap_or(reservation.bytes());
            bandwidth.finish_webseed(reservation, charged, now_ms);
        }
    }

    pub(crate) fn reserve_task(&mut self, task: &WebseedTask, reservation: WebseedReservation) {
        if let Some(pending) = self.pending.iter_mut().find(|p| p.task_id == task.task_id) {
            pending.reservation = Some(reservation);
        }
    }

    pub(crate) fn trim_task(&mut self, task: &mut WebseedTask, budget: u64) -> u64 {
        let (mut kept, mut used) = (Vec::new(), 0u64);
        for item in std::mem::take(&mut task.blocks) {
            let size = u64::from(item.1.length);
            if used.saturating_add(size) <= budget {
                used = used.saturating_add(size);
                kept.push(item);
            } else {
                self.in_flight.remove(&(task.torrent, item.0));
            }
        }
        task.blocks = kept;
        if let Some(pending) = self.pending.iter_mut().find(|p| p.task_id == task.task_id) {
            pending.blocks = task.blocks.iter().map(|(id, _)| *id).collect();
        }
        used
    }
}

#[cfg(test)]
#[path = "timers_webseed_reservation_tests.rs"]
mod tests;
