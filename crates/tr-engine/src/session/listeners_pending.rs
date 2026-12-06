//! Partitioned, per-IP bounded pending-handshake set.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::task::JoinError;
use tokio::time::{Instant, timeout_at};
use tr_codec::InfoHash;

use crate::error::EngineError;
use crate::spawner::ReactorTasks;

pub const PENDING_HANDSHAKE_CAPACITY: usize = 64;
pub const PENDING_PER_DIRECTION: usize = PENDING_HANDSHAKE_CAPACITY / 2;
pub const PENDING_PER_IP: usize = 4;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) type DialKey = (InfoHash, SocketAddr);
type Slot = Option<(IpAddr, bool, Option<DialKey>)>;

/// Releases its slot when the task finishes, panics, or is aborted.
struct SlotGuard {
    slot: Slot,
    failed: Option<bool>,
    tx: mpsc::Sender<(Slot, Option<bool>)>,
}

impl Drop for SlotGuard {
    fn drop(&mut self) {
        let _ = self.tx.try_send((self.slot, self.failed));
    }
}

pub struct PendingHandshakes<T> {
    tasks: ReactorTasks<Result<T, EngineError>>,
    count: usize,
    inbound: usize,
    outbound: usize,
    per_ip: BTreeMap<IpAddr, usize>,
    dialing: BTreeSet<DialKey>,
    failed: Vec<(DialKey, bool)>,
    release_tx: mpsc::Sender<(Slot, Option<bool>)>,
    release_rx: mpsc::Receiver<(Slot, Option<bool>)>,
}

impl<T: Send + 'static> Default for PendingHandshakes<T> {
    fn default() -> Self {
        let (release_tx, release_rx) = mpsc::channel(PENDING_HANDSHAKE_CAPACITY * 2);
        Self {
            tasks: ReactorTasks::default(),
            count: 0,
            inbound: 0,
            outbound: 0,
            per_ip: BTreeMap::new(),
            dialing: BTreeSet::new(),
            failed: Vec::new(),
            release_tx,
            release_rx,
        }
    }
}

impl<T: Send + 'static> PendingHandshakes<T> {
    fn is_full(&self) -> bool {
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

    pub fn can_accept_peer(&mut self, ip: IpAddr, is_inbound: bool) -> bool {
        self.drain_released();
        !self.is_full_for(is_inbound) && self.per_ip.get(&ip).copied().unwrap_or(0) < PENDING_PER_IP
    }

    pub(crate) fn can_start_outbound(&mut self, key: DialKey) -> bool {
        self.can_accept_peer(key.1.ip(), false) && !self.dialing.contains(&key)
    }

    pub(crate) fn has_outbound(&self, key: &DialKey) -> bool {
        self.dialing.contains(key)
    }

    pub(crate) fn take_failed(&mut self) -> Vec<(DialKey, bool)> {
        self.drain_released();
        std::mem::take(&mut self.failed)
    }

    pub fn try_start_peer(
        &mut self,
        ip: IpAddr,
        is_inbound: bool,
        expires: Instant,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        if !self.can_accept_peer(ip, is_inbound) {
            return Ok(false);
        }
        self.start(expires, Some((ip, is_inbound, None)), handshake)
    }

    pub(crate) fn try_start_outbound(
        &mut self,
        key: DialKey,
        expires: Instant,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        if !self.can_start_outbound(key) {
            return Ok(false);
        }
        self.start(expires, Some((key.1.ip(), false, Some(key))), handshake)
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
        let mut guard = SlotGuard {
            slot,
            failed: None,
            tx: self.release_tx.clone(),
        };
        self.tasks
            .spawn(async move {
                let res = timeout_at(expires, handshake)
                    .await
                    .map_err(|e| EngineError::from(io::Error::new(io::ErrorKind::TimedOut, e)))
                    .and_then(|r| r);
                guard.failed = match &res {
                    Ok(_) => None,
                    Err(EngineError::Io(e)) if e.kind() == io::ErrorKind::TimedOut => Some(true),
                    Err(_) => Some(false),
                };
                drop(guard);
                res
            })
            .map_err(io::Error::other)?;
        self.count += 1;
        match slot {
            Some((ip, true, _)) => {
                self.inbound += 1;
                *self.per_ip.entry(ip).or_insert(0) += 1;
            }
            Some((ip, false, dial)) => {
                self.outbound += 1;
                *self.per_ip.entry(ip).or_insert(0) += 1;
                if let Some(key) = dial {
                    self.dialing.insert(key);
                }
            }
            None => self.outbound += 1,
        }
        Ok(true)
    }

    pub(crate) fn drain_released(&mut self) {
        while let Ok((slot, failed)) = self.release_rx.try_recv() {
            match slot {
                Some((ip, inbound, dial)) => {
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
                    if let Some(key) = dial {
                        self.dialing.remove(&key);
                        if let Some(timed_out) = failed {
                            self.failed.push((key, timed_out));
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
        self.dialing.clear();
        self.failed.clear();
    }
}
