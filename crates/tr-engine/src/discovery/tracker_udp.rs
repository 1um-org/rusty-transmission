#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use tr_codec::wire::tracker_dht::{UdpAnnounceReq, UdpResponse};
use tr_codec::{CodecError, InfoHash};

use crate::error::EngineError;
use crate::net::ssrf::SsrfPolicy;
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
const MAX_PENDING: usize = 1024;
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
mod begin;
#[path = "tracker_udp/fallback.rs"]
mod fallback;
mod pending;
mod receive;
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
