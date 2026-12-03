//! Partitioned, per-IP bounded pending-handshake set.

use std::collections::BTreeMap;
use std::future::Future;
use std::io;
use std::net::IpAddr;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::JoinError;
use tokio::time::{Instant, timeout_at};

use crate::error::EngineError;
use crate::spawner::ReactorTasks;

pub const PENDING_HANDSHAKE_CAPACITY: usize = 64;
pub const PENDING_PER_DIRECTION: usize = PENDING_HANDSHAKE_CAPACITY / 2;
pub const PENDING_PER_IP: usize = 4;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

type Slot = Option<(IpAddr, bool)>;

/// Releases its slot when the task finishes, panics, or is aborted.
struct SlotGuard(Slot, mpsc::UnboundedSender<Slot>);

impl Drop for SlotGuard {
    fn drop(&mut self) {
        let _ = self.1.send(self.0);
    }
}

pub struct PendingHandshakes<T> {
    tasks: ReactorTasks<Result<T, EngineError>>,
    count: usize,
    inbound: usize,
    outbound: usize,
    per_ip: BTreeMap<IpAddr, usize>,
    release_tx: mpsc::UnboundedSender<Slot>,
    release_rx: mpsc::UnboundedReceiver<Slot>,
}

impl<T: Send + 'static> Default for PendingHandshakes<T> {
    fn default() -> Self {
        let (release_tx, release_rx) = mpsc::unbounded_channel();
        Self {
            tasks: ReactorTasks::default(),
            count: 0,
            inbound: 0,
            outbound: 0,
            per_ip: BTreeMap::new(),
            release_tx,
            release_rx,
        }
    }
}

impl<T: Send + 'static> PendingHandshakes<T> {
    /// Compat: true when the combined pool is exhausted.
    pub fn is_full(&self) -> bool {
        self.count >= PENDING_HANDSHAKE_CAPACITY
    }

    pub fn is_full_for(&self, is_inbound: bool) -> bool {
        let used = if is_inbound {
            self.inbound
        } else {
            self.outbound
        };
        self.is_full() || used >= PENDING_PER_DIRECTION
    }

    pub fn try_start(
        &mut self,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        self.try_start_until(Instant::now() + HANDSHAKE_TIMEOUT, handshake)
    }

    /// Compat: untracked by IP, counted against the outbound partition.
    pub fn try_start_until(
        &mut self,
        expires: Instant,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        self.start(expires, None, handshake)
    }

    pub fn try_start_peer(
        &mut self,
        ip: IpAddr,
        is_inbound: bool,
        expires: Instant,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        self.drain_released();
        if self.is_full_for(is_inbound)
            || self.per_ip.get(&ip).copied().unwrap_or(0) >= PENDING_PER_IP
        {
            return Ok(false);
        }
        self.start(expires, Some((ip, is_inbound)), handshake)
    }

    fn start(
        &mut self,
        expires: Instant,
        slot: Slot,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        if self.is_full() || Instant::now() >= expires {
            return Ok(false);
        }
        let guard = SlotGuard(slot, self.release_tx.clone());
        self.tasks
            .spawn(async move {
                let _guard = guard;
                timeout_at(expires, handshake)
                    .await
                    .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?
            })
            .map_err(io::Error::other)?;
        self.count += 1;
        match slot {
            Some((ip, true)) => {
                self.inbound += 1;
                *self.per_ip.entry(ip).or_insert(0) += 1;
            }
            Some((ip, false)) => {
                self.outbound += 1;
                *self.per_ip.entry(ip).or_insert(0) += 1;
            }
            None => self.outbound += 1,
        }
        Ok(true)
    }

    fn drain_released(&mut self) {
        while let Ok(slot) = self.release_rx.try_recv() {
            match slot {
                Some((ip, inbound)) => {
                    let used = if inbound {
                        &mut self.inbound
                    } else {
                        &mut self.outbound
                    };
                    *used = used.saturating_sub(1);
                    if let Some(n) = self.per_ip.get_mut(&ip) {
                        *n = n.saturating_sub(1);
                        if *n == 0 {
                            self.per_ip.remove(&ip);
                        }
                    }
                }
                None => self.outbound = self.outbound.saturating_sub(1),
            }
        }
    }

    pub async fn join_next(&mut self) -> Option<Result<Result<T, EngineError>, JoinError>> {
        let result = self.tasks.join_next().await?;
        self.count = self.count.saturating_sub(1);
        self.drain_released();
        Some(result)
    }

    pub async fn shutdown(&mut self) {
        self.tasks.shutdown().await;
        self.count = 0;
        self.drain_released();
        self.inbound = 0;
        self.outbound = 0;
        self.per_ip.clear();
    }
}
