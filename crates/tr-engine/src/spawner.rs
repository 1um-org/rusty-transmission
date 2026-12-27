//! Reactor-owned scheduling for async tasks and bounded blocking work.

use std::future::Future;
use std::time::Instant;

use tokio::runtime::{Handle, TryCurrentError};
use tokio::sync::oneshot;
use tokio::task::{AbortHandle, JoinError, JoinSet};

/// Runs blocking work through the clonable DNS handle's bounded queue.
/// Dropping the receiver before the job starts cancels it.
pub fn submit_dns<T: Send + 'static>(
    handle: &crate::seams::DnsHandle,
    task: impl FnOnce() -> T + Send + 'static,
) -> std::io::Result<oneshot::Receiver<T>> {
    let runtime = Handle::try_current().map_err(std::io::Error::other)?;
    let slot = handle.admit()?;
    let (sender, receiver) = oneshot::channel();
    #[allow(clippy::disallowed_methods)] // ENG_M: spawner.rs is the only allowed site
    runtime.spawn(async move {
        if let Some(permit) = slot.permit().await
            && !sender.is_closed()
            && let Ok(out) = tokio::task::spawn_blocking(move || {
                let out = task();
                drop(permit);
                out
            })
            .await
        {
            let _ = sender.send(out);
        }
        slot.release();
    });
    Ok(receiver)
}

#[cfg(test)]
#[path = "spawner_tests.rs"]
mod tests;

/// Reactor tasks are tracked together so shutdown can abort and reap them.
pub struct ReactorTasks<T>(JoinSet<T>);

impl<T: Send + 'static> Default for ReactorTasks<T> {
    fn default() -> Self {
        Self(JoinSet::new())
    }
}

impl<T: Send + 'static> ReactorTasks<T> {
    pub fn spawn(
        &mut self,
        future: impl Future<Output = T> + Send + 'static,
    ) -> Result<AbortHandle, TryCurrentError> {
        let handle = Handle::try_current()?;
        Ok(self.spawn_on(&handle, future))
    }

    pub fn spawn_on(
        &mut self,
        handle: &Handle,
        future: impl Future<Output = T> + Send + 'static,
    ) -> AbortHandle {
        self.0.spawn_on(future, handle)
    }

    pub async fn join_next(&mut self) -> Option<Result<T, JoinError>> {
        self.0.join_next().await
    }

    pub fn try_join_next(&mut self) -> Option<Result<T, JoinError>> {
        self.0.try_join_next()
    }

    pub async fn shutdown(&mut self) {
        self.0.shutdown().await;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskJobKind {
    Read,
    Verify,
    DurableWrite,
    /// Cancellable lookups and process work.
    Io,
    /// Block reads for uploads.
    Upload,
    /// Info dictionary reads for `ut_metadata` serving.
    Metadata,
    /// Torrent file layout resolution.
    Layout,
    /// Process and free-space sampling.
    Sample,
}

impl DiskJobKind {
    /// Number of kinds; `kind as usize` indexes the per-kind counters.
    pub const COUNT: usize = 8;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("blocking work queue is full")]
pub struct PoolFull;

#[path = "spawner/pool.rs"]
mod pool;
use pool::BlockingPool;
pub use pool::DiskPoolStats;

/// Queues disk operations with at most twelve blocking tasks in flight.
pub struct DiskPool(BlockingPool);

impl DiskPool {
    pub fn new(capacity: usize) -> Self {
        Self(BlockingPool::new(12, capacity))
    }

    pub fn has_active(&self) -> bool {
        self.0.has_active()
    }

    pub fn try_submit<T: Send + 'static>(
        &mut self,
        kind: DiskJobKind,
        task: impl FnOnce() -> T + Send + 'static,
    ) -> Result<oneshot::Receiver<T>, PoolFull> {
        self.0.try_submit(kind, task)
    }

    /// Starts queued work after the reactor has handled a completion.
    pub fn pump(&mut self) {
        self.0.pump();
    }

    /// Waits for an active task to finish, then starts the next queued work.
    pub async fn wait_next(&mut self) -> bool {
        let finished = self.0.wait_next().await;
        self.0.pump();
        finished
    }

    pub fn active(&mut self) -> usize {
        self.0.active()
    }

    pub fn stats(&self) -> DiskPoolStats {
        self.0.stats()
    }

    /// Returns whether the blocking queue can accept another job without waiting.
    pub fn has_capacity(&mut self) -> bool {
        self.0.pump();
        self.0.pending.len() < self.0.capacity
    }

    /// Drops unstarted verify work and drains the rest before the shutdown deadline.
    pub async fn drain(&mut self, deadline: Instant) -> bool {
        self.0.pending.retain(|job| job.kind != DiskJobKind::Verify);
        loop {
            self.0.reap();
            if self.0.active == 0 && self.0.pending.is_empty() {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            self.0.pump();
            let completion = tokio::time::timeout_at(deadline.into(), self.0.wait_next()).await;
            match completion {
                Ok(true) => {}
                Ok(false) => return self.0.pending.is_empty(),
                Err(_) => return false,
            }
        }
    }
}

/// Shared blocking executor for DNS lookups and child processes.
pub struct DnsProcPool(BlockingPool);

impl DnsProcPool {
    pub fn new(capacity: usize) -> Self {
        Self(BlockingPool::new(2, capacity))
    }

    pub fn has_active(&self) -> bool {
        self.0.has_active()
    }

    pub fn try_submit<T: Send + 'static>(
        &mut self,
        task: impl FnOnce() -> T + Send + 'static,
    ) -> Result<oneshot::Receiver<T>, PoolFull> {
        self.0.try_submit(DiskJobKind::DurableWrite, task)
    }

    /// Submits a cancellable blocking job (`DiskJobKind::Io`, skipped if receiver drops).
    pub fn try_submit_cancellable<T: Send + 'static>(
        &mut self,
        task: impl FnOnce() -> T + Send + 'static,
    ) -> Result<oneshot::Receiver<T>, PoolFull> {
        self.0.try_submit(DiskJobKind::Io, task)
    }

    pub fn pump(&mut self) {
        self.0.pump();
    }

    pub async fn wait_next(&mut self) -> bool {
        let finished = self.0.wait_next().await;
        self.0.pump();
        finished
    }

    pub fn active(&mut self) -> usize {
        self.0.active()
    }

    /// Returns whether the blocking queue can accept another job without waiting.
    pub fn has_capacity(&mut self) -> bool {
        self.0.pump();
        self.0.pending.len() < self.0.capacity
    }

    pub fn queued(&self) -> usize {
        self.0.pending.len()
    }

    /// Drops unstarted operations and reports the still-running blocking tasks.
    pub fn drop_queued_and_count_active(&mut self) -> usize {
        self.0.pending.clear();
        self.0.active()
    }
}
