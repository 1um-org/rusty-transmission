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
use crate::peer::PeerAddr;
use crate::peer::handshake::mse::RetryPlan;
use crate::peer::utp::UtpConnectionId;
use crate::spawner::ReactorTasks;

pub const PENDING_HANDSHAKE_CAPACITY: usize = 64;
pub const PENDING_PER_DIRECTION: usize = PENDING_HANDSHAKE_CAPACITY / 2;
pub const PENDING_PER_IP: usize = 4;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

pub(crate) type DialKey = (InfoHash, SocketAddr);
type Slot = Option<(IpAddr, bool, Option<DialKey>)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HandshakeRetry {
    pub(crate) hash: InfoHash,
    pub(crate) peer: PeerAddr,
    pub(crate) plan: RetryPlan,
    pub(crate) utp: Option<UtpConnectionId>,
}

struct SlotRelease {
    slot: Slot,
    failed: Option<bool>,
    retry: Option<HandshakeRetry>,
    close_utp: Option<UtpConnectionId>,
}

/// Releases its slot when the task finishes, panics, or is aborted.
struct SlotGuard {
    slot: Slot,
    failed: Option<bool>,
    retry: Option<HandshakeRetry>,
    close_utp: Option<UtpConnectionId>,
    tx: mpsc::Sender<SlotRelease>,
}

impl Drop for SlotGuard {
    fn drop(&mut self) {
        let _ = self.tx.try_send(SlotRelease {
            slot: self.slot,
            failed: self.failed,
            retry: self.retry,
            close_utp: self.close_utp,
        });
    }
}

pub struct PendingHandshakes<T> {
    tasks: ReactorTasks<Result<T, EngineError>>,
    count: usize,
    inbound: usize,
    outbound: usize,
    per_ip: BTreeMap<IpAddr, usize>,
    dialing: BTreeSet<DialKey>,
    utp_dial_started: BTreeMap<UtpConnectionId, (InfoHash, PeerAddr, Instant)>,
    utp_staggered_tcp: BTreeSet<UtpConnectionId>,
    failed: Vec<(DialKey, bool)>,
    retries: Vec<HandshakeRetry>,
    closed_utp: Vec<UtpConnectionId>,
    release_tx: mpsc::Sender<SlotRelease>,
    release_rx: mpsc::Receiver<SlotRelease>,
}

impl<T: Send + 'static> Default for PendingHandshakes<T> {
    fn default() -> Self {
        let (release_tx, release_rx) = mpsc::channel(PENDING_HANDSHAKE_CAPACITY * 2);
        let (count, inbound, outbound) = (0, 0, 0);
        Self {
            tasks: ReactorTasks::default(),
            count,
            inbound,
            outbound,
            per_ip: BTreeMap::new(),
            dialing: BTreeSet::new(),
            utp_dial_started: BTreeMap::new(),
            utp_staggered_tcp: BTreeSet::new(),
            failed: Vec::new(),
            retries: Vec::new(),
            closed_utp: Vec::new(),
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

    pub fn has_pending_ip(&self, ip: IpAddr) -> bool {
        self.per_ip.get(&ip).copied().unwrap_or(0) > 0
    }

    pub fn has_pending_outbound_addr(&self, addr: SocketAddr) -> bool {
        self.dialing.iter().any(|&(_, a)| a == addr)
    }

    pub(crate) fn has_outbound_ip(&self, hash: InfoHash, ip: IpAddr) -> bool {
        self.dialing.iter().any(|&(h, a)| h == hash && a.ip() == ip)
    }

    pub(crate) fn can_start_outbound(&mut self, key: DialKey) -> bool {
        self.can_accept_peer(key.1.ip(), false)
            && !self.dialing.contains(&key)
            && !self.has_outbound_ip(key.0, key.1.ip())
    }

    pub(crate) fn has_outbound(&self, key: &DialKey) -> bool {
        self.dialing.contains(key)
    }

    pub(crate) fn note_utp_dial_started(
        &mut self,
        id: UtpConnectionId,
        hash: InfoHash,
        peer: PeerAddr,
        started: Instant,
    ) {
        self.utp_dial_started.insert(id, (hash, peer, started));
        self.utp_staggered_tcp.remove(&id);
    }

    pub(crate) fn clear_utp_dial(&mut self, id: &UtpConnectionId) {
        self.utp_dial_started.remove(id);
        self.utp_staggered_tcp.remove(id);
    }

    pub(crate) fn due_utp_staggered_dials(
        &mut self,
        waiting: &BTreeMap<UtpConnectionId, (InfoHash, PeerAddr, bool)>,
        now: Instant,
        delay: Duration,
    ) -> Vec<(UtpConnectionId, InfoHash, PeerAddr)> {
        self.utp_dial_started
            .retain(|id, _| waiting.get(id).is_some_and(|&(_, _, conn)| !conn));
        self.utp_staggered_tcp
            .retain(|id| self.utp_dial_started.contains_key(id));
        let mut due = Vec::new();
        for (&id, &(hash, peer, started)) in &self.utp_dial_started {
            if !self.utp_staggered_tcp.contains(&id)
                && now.saturating_duration_since(started) >= delay
            {
                due.push((id, hash, peer));
            }
        }
        for &(id, _, _) in &due {
            self.utp_staggered_tcp.insert(id);
        }
        due
    }

    pub(crate) fn take_failed(&mut self) -> Vec<(DialKey, bool)> {
        self.drain_released();
        std::mem::take(&mut self.failed)
    }

    pub(crate) fn take_retries(&mut self) -> Vec<HandshakeRetry> {
        self.drain_released();
        std::mem::take(&mut self.retries)
    }

    pub(crate) fn push_retry(&mut self, retry: HandshakeRetry) {
        self.retries.push(retry);
    }

    pub(crate) fn take_closed_utp(&mut self) -> Vec<UtpConnectionId> {
        self.drain_released();
        std::mem::take(&mut self.closed_utp)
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
        self.start(expires, Some((ip, is_inbound, None)), None, async move {
            handshake.await.map_err(|e| (e, None))
        })
    }

    #[cfg(test)]
    pub(crate) fn try_start_outbound(
        &mut self,
        key: DialKey,
        expires: Instant,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        self.try_start_outbound_planned(key, None, expires, async move {
            handshake.await.map_err(|e| (e, None))
        })
    }

    pub(crate) fn try_start_outbound_planned(
        &mut self,
        key: DialKey,
        utp: Option<UtpConnectionId>,
        expires: Instant,
        handshake: impl Future<Output = Result<T, (EngineError, Option<HandshakeRetry>)>>
        + Send
        + 'static,
    ) -> Result<bool, EngineError> {
        if !self.can_start_outbound(key) {
            return Ok(false);
        }
        self.start(
            expires,
            Some((key.1.ip(), false, Some(key))),
            utp,
            handshake,
        )
    }

    fn start(
        &mut self,
        expires: Instant,
        slot: Slot,
        utp: Option<UtpConnectionId>,
        handshake: impl Future<Output = Result<T, (EngineError, Option<HandshakeRetry>)>>
        + Send
        + 'static,
    ) -> Result<bool, EngineError> {
        if self.is_full() || Instant::now() >= expires {
            return Ok(false);
        }
        let mut guard = SlotGuard {
            slot,
            failed: None,
            retry: None,
            close_utp: None,
            tx: self.release_tx.clone(),
        };
        self.tasks
            .spawn(async move {
                let res = match timeout_at(expires, handshake).await {
                    Ok(Ok(val)) => Ok(val),
                    Ok(Err((err, retry))) => {
                        guard.retry = retry;
                        if retry.is_none() {
                            let to = matches!(&err, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut);
                            (guard.failed, guard.close_utp) = (Some(to), utp);
                        }
                        Err(err)
                    }
                    Err(e) => {
                        (guard.failed, guard.close_utp) = (Some(true), utp);
                        Err(io::Error::new(io::ErrorKind::TimedOut, e).into())
                    }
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
        while let Ok(rel) = self.release_rx.try_recv() {
            if let Some(id) = rel.close_utp {
                self.closed_utp.push(id);
            }
            if let Some(retry) = rel.retry {
                self.retries.push(retry);
            }
            match rel.slot {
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
                        if let Some(timed_out) = rel.failed {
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
        (self.count, self.inbound, self.outbound) = (0, 0, 0);
        self.drain_released();
        self.per_ip.clear();
        self.dialing.clear();
        self.utp_dial_started.clear();
        self.utp_staggered_tcp.clear();
        self.failed.clear();
        self.retries.clear();
        self.closed_utp.clear();
    }
}
