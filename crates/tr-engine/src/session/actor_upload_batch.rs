//! Completion of upload read batches: worker return, reset, and telemetry settlement.

use super::MAX_UPLOAD_WORKERS;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_work::{UploadBatchDone, UploadWorker};

pub(super) fn reset_upload_worker(worker: &mut UploadWorker, epoch: u64) {
    worker.files.close_all();
    worker.layouts.clear();
    worker.fd_epoch = epoch;
}

impl SessionActor {
    pub(in crate::session) fn finish_upload_batch(&mut self, done: UploadBatchDone) {
        self.work.upload_active = self.work.upload_active.saturating_sub(1);
        let mut worker = done.worker;
        // Settle occupancy and fold counters first: the worker may be dropped below.
        self.note_checkin(done.open_at_checkout, worker.as_mut().map(|w| &mut w.files));
        for (peer, req, res) in done.items {
            self.finish_upload(peer, req, res);
        }
        if let Some(mut worker) = worker
            && !self.work.closing
        {
            if done.epoch != self.work.fd_epoch {
                reset_upload_worker(&mut worker, self.work.fd_epoch);
            }
            if self.work.upload_workers.len() < MAX_UPLOAD_WORKERS {
                self.work.upload_workers.push(worker);
            }
        }
        if !self.work.closing {
            self.pump_uploads();
        }
    }
}
