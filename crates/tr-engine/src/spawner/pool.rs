//! Bounded blocking pool core with reactor-side latency accounting.

use std::collections::VecDeque;
use std::time::Instant;

use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::task::{JoinError, JoinSet};

use super::{DiskJobKind, PoolFull};

/// Plain pool counters; the session drains these into telemetry.
#[derive(Clone, Copy, Default)]
pub struct DiskPoolStats {
    pub queue_now: u64,
    pub queue_peak: u64,
    pub full_rejects: u64,
    pub dropped_skips: u64,
    pub jobs_by_kind: [u64; 4],
    pub wait_ms_buckets: [u64; 6],
    pub run_ms_buckets: [u64; 6],
}

pub(super) struct QueuedJob {
    pub(super) kind: DiskJobKind,
    queued: Instant,
    run: Box<dyn FnOnce() -> bool + Send>,
}

/// Returned from each blocking task to the reactor thread by `JoinSet`.
pub(super) struct JobSample {
    run_ms: u64,
    ran: bool,
}

pub(super) struct BlockingPool<const LIMIT: usize> {
    pub(super) pending: VecDeque<QueuedJob>,
    pub(super) capacity: usize,
    pub(super) active: usize,
    joins: JoinSet<JobSample>,
    stats: DiskPoolStats,
}

const fn bucket(ms: u64) -> usize {
    match ms {
        0..=1 => 0,
        2..=5 => 1,
        6..=25 => 2,
        26..=100 => 3,
        101..=500 => 4,
        _ => 5,
    }
}

fn bump(buckets: &mut [u64; 6], ms: u64) {
    if let Some(slot) = buckets.get_mut(bucket(ms)) {
        *slot = slot.saturating_add(1);
    }
}

const fn kind_index(kind: DiskJobKind) -> usize {
    match kind {
        DiskJobKind::Read => 0,
        DiskJobKind::Verify => 1,
        DiskJobKind::DurableWrite => 2,
        DiskJobKind::Io => 3,
    }
}

impl<const LIMIT: usize> BlockingPool<LIMIT> {
    pub(super) fn new(capacity: usize) -> Self {
        Self {
            pending: VecDeque::new(),
            capacity: capacity.max(1),
            active: 0,
            joins: JoinSet::new(),
            stats: DiskPoolStats::default(),
        }
    }

    /// Cumulative counters with the current queue depth filled in.
    pub(super) fn stats(&self) -> DiskPoolStats {
        DiskPoolStats {
            queue_now: self.pending.len() as u64,
            ..self.stats
        }
    }

    pub(super) fn try_submit<T: Send + 'static>(
        &mut self,
        kind: DiskJobKind,
        task: impl FnOnce() -> T + Send + 'static,
    ) -> Result<oneshot::Receiver<T>, PoolFull> {
        self.pump();
        if self.pending.len() == self.capacity {
            self.stats.full_rejects = self.stats.full_rejects.saturating_add(1);
            return Err(PoolFull);
        }
        let (sender, receiver) = oneshot::channel();
        let run = Box::new(move || {
            let run = kind == DiskJobKind::DurableWrite || !sender.is_closed();
            if run {
                let _ = sender.send(task());
            }
            run
        });
        let queued = Instant::now();
        self.pending.push_back(QueuedJob { kind, queued, run });
        self.stats.queue_peak = self.stats.queue_peak.max(self.pending.len() as u64);
        self.pump();
        Ok(receiver)
    }

    fn record(&mut self, done: Result<JobSample, JoinError>) {
        self.active -= 1;
        if let Ok(sample) = done {
            bump(&mut self.stats.run_ms_buckets, sample.run_ms);
            if !sample.ran {
                self.stats.dropped_skips = self.stats.dropped_skips.saturating_add(1);
            }
        }
    }

    pub(super) fn reap(&mut self) {
        while let Some(done) = self.joins.try_join_next() {
            self.record(done);
        }
    }

    pub(super) fn pump(&mut self) {
        self.reap();
        let Ok(handle) = Handle::try_current() else {
            return;
        };
        while self.active < LIMIT {
            let Some(job) = self.pending.pop_front() else {
                break;
            };
            let wait_ms = u64::try_from(job.queued.elapsed().as_millis()).unwrap_or(u64::MAX);
            bump(&mut self.stats.wait_ms_buckets, wait_ms);
            if let Some(n) = self.stats.jobs_by_kind.get_mut(kind_index(job.kind)) {
                *n = n.saturating_add(1);
            }
            let run = job.run;
            self.joins.spawn_blocking_on(
                move || {
                    let start = Instant::now();
                    let ran = run();
                    let run_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                    JobSample { run_ms, ran }
                },
                &handle,
            );
            self.active += 1;
        }
    }

    pub(super) async fn wait_next(&mut self) -> bool {
        match self.joins.join_next().await {
            Some(done) => {
                self.record(done);
                true
            }
            None => false,
        }
    }

    pub(super) fn has_active(&self) -> bool {
        !self.joins.is_empty()
    }

    pub(super) fn active(&mut self) -> usize {
        self.reap();
        self.active
    }
}
