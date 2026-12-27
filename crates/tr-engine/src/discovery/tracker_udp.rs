#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error, ErrorKind};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use tr_codec::wire::tracker_dht::{UdpAnnounceReq, UdpFamily, UdpResponse, encode_udp_connect};
use tr_codec::{CodecError, InfoHash};

use crate::error::EngineError;
use crate::net::ssrf::SsrfPolicy;
use crate::net::udp_mux::UdpTx;
use crate::net::{FamilyPolicy, IpFamily};
use crate::seams::{PrivacyProfile, RngMode};

#[derive(Debug, thiserror::Error)]
#[error("could not queue UDP tracker datagram")]
pub(crate) struct DatagramSendError;

#[derive(Debug, thiserror::Error)]
#[error("UDP tracker endpoint is in failure backoff")]
pub(crate) struct EndpointCooldownError;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// First BEP 15 retransmission; the second one (45 s) would exceed `CONNECT_TIMEOUT`.
const CONNECT_RETRANSMIT: Duration = Duration::from_secs(15);
const ANNOUNCE_TIMEOUT: Duration = Duration::from_secs(45);
const SCRAPE_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECTION_TTL: Duration = Duration::from_secs(45);
const MAX_PENDING: usize = 256;
const MAX_SCRAPE_HASHES: usize = 74;
#[derive(Debug, Clone)]
pub enum TrackerRequest {
    Announce(UdpAnnounceReq),
    Scrape(Vec<InfoHash>),
}
#[derive(Debug, Clone, Copy)]
pub struct UdpOptions {
    pub family: FamilyPolicy,
    pub profile: PrivacyProfile,
    pub proxied: bool,
    pub now: Instant,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UdpFailure {
    Timeout,
    Send,
    Protocol,
    Tracker,
}
#[derive(Debug)]
pub struct UdpOutcome {
    pub destination: SocketAddr,
    pub transaction: u32,
    pub result: Result<UdpResponse, UdpFailure>,
    pub tracker_message: Option<String>,
    pub fallback: Option<(TrackerRequest, Vec<SocketAddr>)>,
}
#[derive(Debug)]
struct Pending {
    destination: SocketAddr,
    request: TrackerRequest,
    fallback_request: TrackerRequest,
    connect_transaction: Option<u32>,
    /// When to repeat an unanswered connect request; `None` once that is done.
    retransmit_at: Option<Instant>,
    deadline: Instant,
    fallback: Vec<SocketAddr>,
}
#[derive(Debug, Clone, Copy)]
struct EndpointHealth {
    failures: u32,
    cooldown_until: Instant,
}
#[derive(Debug, Default)]
pub struct UdpTracker {
    pending: BTreeMap<u32, Pending>,
    connections: BTreeMap<SocketAddr, (u64, Instant)>,
    health: BTreeMap<SocketAddr, EndpointHealth>,
    deferred_outcomes: Vec<UdpOutcome>,
    start_fallback: Option<(SocketAddr, TrackerRequest, Vec<SocketAddr>)>,
    timeouts: [u64; 3],
    udp_connect_coalesced: u64,
    failure_v4: Option<UdpFailure>,
    failure_v6: Option<UdpFailure>,
    ssrf: Option<SsrfPolicy>,
}
impl UdpTracker {
    /// Enforce the SSRF policy on every tracker destination.
    pub fn with_ssrf(mut self, policy: SsrfPolicy) -> Self {
        self.ssrf = Some(policy);
        self
    }

    pub const fn udp_connect_coalesced(&self) -> u64 {
        self.udp_connect_coalesced
    }

    pub fn take_connect_coalesced(&mut self) -> u64 {
        std::mem::take(&mut self.udp_connect_coalesced)
    }

    pub fn drain_outcomes(&mut self) -> Vec<UdpOutcome> {
        std::mem::take(&mut self.deferred_outcomes)
    }

    pub fn endpoint_failures(&self, addr: SocketAddr) -> u32 {
        self.health.get(&addr).map_or(0, |h| h.failures)
    }

    pub fn endpoint_cooldown(&self, addr: SocketAddr, now: Instant) -> Option<Duration> {
        self.health
            .get(&addr)
            .filter(|h| h.cooldown_until > now)
            .map(|h| h.cooldown_until.saturating_duration_since(now))
    }

    pub fn begin(
        &mut self,
        tx: &UdpTx,
        rng: &mut RngMode,
        destination: SocketAddr,
        mut request: TrackerRequest,
        options: UdpOptions,
    ) -> Result<u32, EngineError> {
        let (fallback_request, fallback) = self.take_fallback(destination, &request);
        options.check_privacy()?;
        let family = IpFamily::of(destination.ip());
        options.family.require(family)?;
        if destination.port() == 0
            || matches!(destination, SocketAddr::V6(v6) if v6.ip().to_ipv4_mapped().is_some())
        {
            return Err(invalid("invalid UDP tracker endpoint"));
        }
        if let Some(policy) = &self.ssrf {
            policy.check_target(destination)?;
        }
        match &mut request {
            TrackerRequest::Scrape(hashes) if !(1..=MAX_SCRAPE_HASHES).contains(&hashes.len()) => {
                return Err(invalid("invalid UDP scrape hash count"));
            }
            TrackerRequest::Announce(req)
                if options.profile.is_strict() || destination.is_ipv6() =>
            {
                req.ip_v4 = 0;
            }
            _ => {}
        }
        if self
            .health
            .get(&destination)
            .is_some_and(|h| h.cooldown_until > options.now)
        {
            return Err(Error::new(ErrorKind::TimedOut, EndpointCooldownError).into());
        }
        if self.pending.len() >= MAX_PENDING {
            return Err(Error::new(ErrorKind::WouldBlock, "UDP tracker queue is full").into());
        }
        let transaction = self.allocate_transaction(rng, None)?;
        let mut pending = Pending {
            destination,
            request,
            fallback_request,
            connect_transaction: None,
            retransmit_at: None,
            deadline: deadline(options.now, CONNECT_TIMEOUT),
            fallback,
        };
        if let Some(&(id, _)) = self
            .connections
            .get(&destination)
            .filter(|(_, expires)| *expires > options.now)
        {
            if !pending.send_request(tx, id, transaction, options.now) {
                self.set_failure(family, Some(UdpFailure::Send));
                return Err(Error::new(ErrorKind::WouldBlock, DatagramSendError).into());
            }
            self.pending.insert(transaction, pending);
            return Ok(transaction);
        }
        if let Some((connect_tid, leader_deadline)) = self.pending.values().find_map(|p| {
            (p.destination == destination)
                .then(|| {
                    p.connect_transaction
                        .filter(|_| p.deadline > options.now)
                        .map(|tid| (tid, p.deadline))
                })
                .flatten()
        }) {
            pending.connect_transaction = Some(connect_tid);
            pending.retransmit_at = None;
            pending.deadline = leader_deadline;
            self.udp_connect_coalesced = self.udp_connect_coalesced.saturating_add(1);
            self.pending.insert(transaction, pending);
            return Ok(transaction);
        }
        let connect = self.allocate_transaction(rng, Some(transaction))?;
        pending.connect_transaction = Some(connect);
        pending.retransmit_at = Some(deadline(options.now, CONNECT_RETRANSMIT));
        if !tx.try_send(destination, &encode_udp_connect(connect)) {
            self.set_failure(family, Some(UdpFailure::Send));
            return Err(Error::new(ErrorKind::WouldBlock, DatagramSendError).into());
        }
        self.pending.insert(transaction, pending);
        Ok(transaction)
    }
    pub fn receive(
        &mut self,
        tx: &UdpTx,
        source: SocketAddr,
        packet: &[u8],
        now: Instant,
    ) -> Option<UdpOutcome> {
        let response_id = u32::from_be_bytes(packet.get(4..8)?.try_into().ok()?);
        let (&transaction, _) = self.pending.iter().find(|(id, pending)| {
            pending.destination == source
                && pending.connect_transaction.unwrap_or(**id) == response_id
        })?;
        let pending = self.pending.remove(&transaction)?;
        if let Some(connect_tid) = pending.connect_transaction {
            return self.receive_connect(
                tx,
                source,
                packet,
                now,
                transaction,
                pending,
                connect_tid,
            );
        }
        let family = if source.is_ipv4() {
            UdpFamily::V4
        } else {
            UdpFamily::V6
        };
        let mut tracker_message = None;
        let result = if now >= pending.deadline {
            self.note_timeout(&pending);
            self.record_endpoint_failure(source, now);
            Err(UdpFailure::Timeout)
        } else {
            match UdpResponse::decode(packet, family) {
                Ok(UdpResponse::Error(_, message)) => {
                    self.connections.remove(&source);
                    self.reset_health(source);
                    tracker_message = Some(message);
                    Err(UdpFailure::Tracker)
                }
                Ok(response) if pending.matches(&response) => {
                    self.reset_health(source);
                    Ok(response)
                }
                _ => {
                    self.record_endpoint_failure(source, now);
                    Err(UdpFailure::Protocol)
                }
            }
        };
        self.set_failure(IpFamily::of(source.ip()), result.as_ref().err().copied());
        let mut pending = pending;
        let fallback = pending.fallback_after(result.as_ref().err().copied());
        Some(UdpOutcome {
            destination: source,
            transaction,
            result,
            tracker_message,
            fallback,
        })
    }
    #[allow(clippy::too_many_arguments)]
    fn receive_connect(
        &mut self,
        tx: &UdpTx,
        source: SocketAddr,
        packet: &[u8],
        now: Instant,
        first_tx: u32,
        first_pending: Pending,
        connect_tid: u32,
    ) -> Option<UdpOutcome> {
        let sibling_ids: Vec<u32> = self
            .pending
            .iter()
            .filter_map(|(&id, p)| {
                (p.destination == source && p.connect_transaction == Some(connect_tid))
                    .then_some(id)
            })
            .collect();
        let mut waiters = Vec::with_capacity(1 + sibling_ids.len());
        waiters.push((first_tx, first_pending));
        for id in sibling_ids {
            if let Some(p) = self.pending.remove(&id) {
                waiters.push((id, p));
            }
        }
        let family = if source.is_ipv4() {
            UdpFamily::V4
        } else {
            UdpFamily::V6
        };
        let mut tracker_message: Option<String> = None;
        let failure = if waiters.first().is_some_and(|(_, p)| now >= p.deadline) {
            if let Some((_, first)) = waiters.first() {
                self.note_timeout(first);
            }
            self.record_endpoint_failure(source, now);
            UdpFailure::Timeout
        } else {
            match UdpResponse::decode(packet, family) {
                Ok(UdpResponse::Connect { conn_id, .. }) => {
                    self.remember_connection(source, conn_id, now);
                    self.reset_health(source);
                    let mut send_failures = Vec::new();
                    for (tx_id, mut waiter) in waiters {
                        if waiter.send_request(tx, conn_id, tx_id, now) {
                            self.pending.insert(tx_id, waiter);
                        } else {
                            let fallback = waiter.fallback_after(Some(UdpFailure::Send));
                            send_failures.push(UdpOutcome {
                                destination: source,
                                transaction: tx_id,
                                result: Err(UdpFailure::Send),
                                tracker_message: None,
                                fallback,
                            });
                        }
                    }
                    if send_failures.is_empty() {
                        return None;
                    }
                    self.set_failure(IpFamily::of(source.ip()), Some(UdpFailure::Send));
                    let mut iter = send_failures.into_iter();
                    let first = iter.next();
                    self.deferred_outcomes.extend(iter);
                    return first;
                }
                Ok(UdpResponse::Error(_, message)) => {
                    self.connections.remove(&source);
                    self.reset_health(source);
                    tracker_message = Some(message);
                    UdpFailure::Tracker
                }
                _ => {
                    self.record_endpoint_failure(source, now);
                    UdpFailure::Protocol
                }
            }
        };
        self.set_failure(IpFamily::of(source.ip()), Some(failure));
        let mut iter = waiters.into_iter().map(|(tx_id, mut waiter)| {
            let fallback = waiter.fallback_after(Some(failure));
            UdpOutcome {
                destination: source,
                transaction: tx_id,
                result: Err(failure),
                tracker_message: tracker_message.clone(),
                fallback,
            }
        });
        let first = iter.next();
        self.deferred_outcomes.extend(iter);
        first
    }
    pub fn expire(&mut self, now: Instant) -> Vec<UdpOutcome> {
        self.connections.retain(|_, (_, expires)| *expires > now);
        let transactions: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(&id, pending)| (now >= pending.deadline).then_some(id))
            .collect();
        let mut expired = std::mem::take(&mut self.deferred_outcomes);
        expired.reserve(transactions.len());
        let mut failed_connects: BTreeSet<(SocketAddr, u32)> = BTreeSet::new();
        let mut failed_endpoints: BTreeSet<SocketAddr> = BTreeSet::new();
        for transaction in transactions {
            if let Some(pending) = self.pending.remove(&transaction) {
                let destination = pending.destination;
                let count_timeout = match pending.connect_transaction {
                    Some(cid) => failed_connects.insert((destination, cid)),
                    None => true,
                };
                if count_timeout {
                    self.note_timeout(&pending);
                }
                if failed_endpoints.insert(destination) {
                    self.record_endpoint_failure(destination, now);
                }
                let fallback = pending.fallback_timeout();
                self.set_failure(IpFamily::of(destination.ip()), Some(UdpFailure::Timeout));
                expired.push(UdpOutcome {
                    destination,
                    transaction,
                    result: Err(UdpFailure::Timeout),
                    tracker_message: None,
                    fallback,
                });
            }
        }
        expired
    }
    fn reset_health(&mut self, addr: SocketAddr) {
        self.health.remove(&addr);
    }
    fn record_endpoint_failure(&mut self, addr: SocketAddr, now: Instant) {
        self.connections.remove(&addr);
        if self.health.len() >= MAX_PENDING && !self.health.contains_key(&addr) {
            self.health.retain(|_, h| h.cooldown_until > now);
            if self.health.len() >= MAX_PENDING
                && let Some(oldest) = self
                    .health
                    .iter()
                    .min_by_key(|(_, h)| h.cooldown_until)
                    .map(|(&k, _)| k)
            {
                self.health.remove(&oldest);
            }
        }
        let entry = self.health.entry(addr).or_insert(EndpointHealth {
            failures: 0,
            cooldown_until: now,
        });
        entry.failures = entry.failures.saturating_add(1);
        entry.cooldown_until = deadline(now, endpoint_backoff(entry.failures));
    }
    pub const fn failure(&self, family: IpFamily) -> Option<UdpFailure> {
        match family {
            IpFamily::V4 => self.failure_v4,
            IpFamily::V6 => self.failure_v6,
        }
    }
    fn set_failure(&mut self, family: IpFamily, failure: Option<UdpFailure>) {
        match family {
            IpFamily::V4 => self.failure_v4 = failure,
            IpFamily::V6 => self.failure_v6 = failure,
        }
    }
    fn allocate_transaction(
        &self,
        rng: &mut RngMode,
        reserved: Option<u32>,
    ) -> Result<u32, EngineError> {
        let mut seed = [0; 4];
        rng.fill_bytes(&mut seed)?;
        let mut id = u32::from_be_bytes(seed);
        while reserved == Some(id)
            || self.pending.contains_key(&id)
            || self
                .pending
                .values()
                .any(|pending| pending.connect_transaction == Some(id))
        {
            id = id.wrapping_add(1);
        }
        Ok(id)
    }
    fn remember_connection(&mut self, addr: SocketAddr, id: u64, now: Instant) {
        if self.connections.len() >= MAX_PENDING {
            self.connections.pop_first();
        }
        self.connections
            .insert(addr, (id, deadline(now, CONNECTION_TTL)));
    }
}
#[path = "tracker_udp/fallback.rs"]
mod fallback;
mod pending;
#[cfg(test)]
mod retransmit_tests;
#[cfg(test)]
mod ssrf_tests;
impl UdpOptions {
    pub fn check_privacy(self) -> Result<(), EngineError> {
        if self.profile.is_strict() && self.proxied {
            return Err(EngineError::PrivacyBlocked(
                "UDP trackers are disabled with a proxy".into(),
            ));
        }
        Ok(())
    }
}
fn endpoint_backoff(failures: u32) -> Duration {
    let secs = match failures {
        0 => 0,
        1 => 20,
        2 => 300,
        3 => 900,
        4 => 1800,
        _ => 3600,
    };
    Duration::from_secs(secs)
}
fn deadline(now: Instant, timeout: Duration) -> Instant {
    now.checked_add(timeout).unwrap_or(now)
}
fn invalid(message: &str) -> EngineError {
    CodecError::Invalid(message.into()).into()
}
