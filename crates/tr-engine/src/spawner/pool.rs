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
    pub worker_failures: u64,
    pub jobs_by_kind: [u64; DiskJobKind::COUNT],
    /// The latency buckets above, split by `DiskJobKind`.
    pub wait_ms_by_kind: [[u64; 6]; DiskJobKind::COUNT],
    pub run_ms_by_kind: [[u64; 6]; DiskJobKind::COUNT],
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
    kind: DiskJobKind,
    wait_ms: u64,
    run_ms: u64,
    ran: bool,
}

pub(super) struct BlockingPool {
    pub(super) pending: VecDeque<QueuedJob>,
    pub(super) capacity: usize,
    limit: usize,
    pub(super) active: usize,
    joins: JoinSet<JobSample>,
    stats: DiskPoolStats,
    /// Uploads started ahead of the queued verify at the front.
    verify_skips: u8,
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

impl BlockingPool {
    pub(super) fn new(limit: usize, capacity: usize) -> Self {
        Self {
            pending: VecDeque::new(),
            capacity: capacity.max(1),
            limit: limit.max(1),
            active: 0,
            joins: JoinSet::new(),
            stats: DiskPoolStats::default(),
            verify_skips: 0,
        }
    }

    /// Cumulative counters with the current queue depth filled in.
    #[inline(never)]
    pub(super) fn stats(&self) -> DiskPoolStats {
        DiskPoolStats {
            queue_now: self.pending.len() as u64,
            ..self.stats
        }
    }

    #[inline(never)]
    fn enqueue(
        &mut self,
        kind: DiskJobKind,
        run: Box<dyn FnOnce() -> bool + Send>,
    ) -> Result<(), PoolFull> {
        self.pump();
        if self.pending.len() == self.capacity {
            self.stats.full_rejects = self.stats.full_rejects.saturating_add(1);
            return Err(PoolFull);
        }
        let queued = Instant::now();
        self.pending.push_back(QueuedJob { kind, queued, run });
        self.stats.queue_peak = self.stats.queue_peak.max(self.pending.len() as u64);
        self.pump();
        Ok(())
    }

    pub(super) fn try_submit<T: Send + 'static>(
        &mut self,
        kind: DiskJobKind,
        task: impl FnOnce() -> T + Send + 'static,
    ) -> Result<oneshot::Receiver<T>, PoolFull> {
        let (sender, receiver) = oneshot::channel();
        let run = Box::new(move || {
            let run = kind == DiskJobKind::DurableWrite || !sender.is_closed();
            if run {
                let _ = sender.send(task());
            }
            run
        });
        self.enqueue(kind, run)?;
        Ok(receiver)
    }

    #[inline(never)]
    fn record(&mut self, done: Result<JobSample, JoinError>) {
        self.active = self.active.saturating_sub(1);
        let Ok(sample) = done else {
            self.stats.worker_failures = self.stats.worker_failures.saturating_add(1);
            return;
        };
        if !sample.ran {
            self.stats.dropped_skips = self.stats.dropped_skips.saturating_add(1);
            return;
        }
        bump(&mut self.stats.wait_ms_buckets, sample.wait_ms);
        bump(&mut self.stats.run_ms_buckets, sample.run_ms);
        if let Some(b) = self.stats.wait_ms_by_kind.get_mut(sample.kind as usize) {
            bump(b, sample.wait_ms);
        }
        if let Some(b) = self.stats.run_ms_by_kind.get_mut(sample.kind as usize) {
            bump(b, sample.run_ms);
        }
        if let Some(n) = self.stats.jobs_by_kind.get_mut(sample.kind as usize) {
            *n = n.saturating_add(1);
        }
    }

    pub(super) fn reap(&mut self) {
        while let Some(done) = self.joins.try_join_next() {
            self.record(done);
        }
    }

    /// FIFO, except that queued uploads go before a queued verify, at most eight times in a row.
    fn next_job(&mut self) -> Option<QueuedJob> {
        if self.pending.front()?.kind == DiskJobKind::Verify {
            let upload = |job: &QueuedJob| job.kind == DiskJobKind::Upload;
            if self.verify_skips < 8
                && let Some(at) = self.pending.iter().position(upload)
            {
                self.verify_skips += 1;
                return self.pending.remove(at);
            }
            self.verify_skips = 0;
        }
        self.pending.pop_front()
    }

    pub(super) fn pump(&mut self) {
        self.reap();
        let Ok(handle) = Handle::try_current() else {
            return;
        };
        while self.active < self.limit {
            let Some(job) = self.next_job() else {
                break;
            };
            let (run, kind, queued) = (job.run, job.kind, job.queued);
            self.joins.spawn_blocking_on(
                move || {
                    // Wait ends when the worker thread actually starts the closure.
                    let start = Instant::now();
                    let wait = start.saturating_duration_since(queued);
                    let wait_ms = u64::try_from(wait.as_millis()).unwrap_or(u64::MAX);
                    let ran = run();
                    let run_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                    JobSample {
                        kind,
                        wait_ms,
                        run_ms,
                        ran,
                    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn skipped_jobs_count_only_as_dropped() {
        let mut pool = BlockingPool::new(1, 4);
        // The first job holds the only slot so the second is still queued when dropped.
        let first = pool.try_submit(DiskJobKind::Read, || {
            std::thread::sleep(std::time::Duration::from_millis(40));
        });
        drop(pool.try_submit(DiskJobKind::Verify, || 1u8));
        while pool.wait_next().await || !pool.pending.is_empty() {
            pool.pump();
        }
        assert!(first.is_ok());
        let s = pool.stats();
        assert_eq!(s.dropped_skips, 1);
        assert_eq!(s.jobs_by_kind, [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(s.run_ms_buckets.iter().sum::<u64>(), 1);
        assert_eq!(s.wait_ms_buckets.iter().sum::<u64>(), 1);
    }

    #[tokio::test]
    async fn uploads_pass_a_queued_verify_but_cannot_starve_it() {
        use DiskJobKind::{Upload, Verify};
        let mut pool = BlockingPool::new(1, 32);
        let (tx, rx) = std::sync::mpsc::channel();
        let gate = pool.try_submit(DiskJobKind::Read, || {
            std::thread::sleep(std::time::Duration::from_millis(40));
        });
        let kinds = [Verify].into_iter().chain([Upload; 10]);
        let kept: Vec<_> = kinds
            .map(|kind| {
                let tx = tx.clone();
                pool.try_submit(kind, move || {
                    let _ = tx.send(kind);
                })
            })
            .collect();
        while pool.wait_next().await || !pool.pending.is_empty() {
            pool.pump();
        }
        assert!(gate.is_ok() && kept.iter().all(Result::is_ok));
        let ran: Vec<_> = rx.try_iter().collect();
        assert_eq!(ran.iter().position(|k| *k == Verify), Some(8));
        let s = pool.stats();
        let runs = |kind: DiskJobKind| s.run_ms_by_kind.get(kind as usize).map(|b| b.iter().sum());
        assert_eq!((runs(Upload), runs(Verify)), (Some(10u64), Some(1u64)));
    }

    #[tokio::test]
    async fn executed_jobs_record_wait_and_run() {
        let mut pool = BlockingPool::new(1, 4);
        let a = pool.try_submit(DiskJobKind::Read, || {
            std::thread::sleep(std::time::Duration::from_millis(30));
            1u8
        });
        let b = pool.try_submit(DiskJobKind::Read, || 2u8);
        assert!(a.is_ok() && b.is_ok());
        while pool.wait_next().await || pool.pending.front().is_some() {
            pool.pump();
        }
        pool.reap();
        let s = pool.stats();
        assert_eq!((s.dropped_skips, s.jobs_by_kind.first()), (0, Some(&2)));
        assert_eq!(s.run_ms_buckets.iter().sum::<u64>(), 2);
        assert_eq!(s.wait_ms_buckets.iter().sum::<u64>(), 2);
        // The 30ms job ran in bucket >=2 (6..=25 or higher), second job waited behind it.
        assert!(s.run_ms_buckets.iter().skip(2).sum::<u64>() >= 1);
        assert!(s.wait_ms_buckets.iter().skip(1).sum::<u64>() >= 1);
    }
}
