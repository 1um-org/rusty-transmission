#![forbid(unsafe_code)]

use std::collections::BTreeMap;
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

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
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
    deadline: Instant,
    fallback: Vec<SocketAddr>,
}
#[derive(Debug, Default)]
pub struct UdpTracker {
    pending: BTreeMap<u32, Pending>,
    connections: BTreeMap<SocketAddr, (u64, Instant)>,
    start_fallback: Option<(SocketAddr, TrackerRequest, Vec<SocketAddr>)>,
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
    pub fn arm_fallback(&mut self, destination: SocketAddr, request: TrackerRequest,
        fallback: Vec<SocketAddr>) {
        self.start_fallback = (!fallback.is_empty()).then_some((destination, request, fallback));
    }
    pub fn begin(
        &mut self,
        tx: &UdpTx,
        rng: &mut RngMode,
        destination: SocketAddr,
        mut request: TrackerRequest,
        options: UdpOptions,
    ) -> Result<u32, EngineError> {
        let (fallback_request, fallback) = self.start_fallback.take()
            .filter(|(target, _, _)| *target == destination)
            .map_or_else(|| (request.clone(), Vec::new()), |(_, request, addresses)| (request, addresses));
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
        if self.pending.len() >= MAX_PENDING {
            return Err(Error::new(ErrorKind::WouldBlock, "UDP tracker queue is full").into());
        }
        let transaction = self.allocate_transaction(rng, None)?;
        let mut pending = Pending {
            destination,
            request,
            fallback_request,
            connect_transaction: None,
            deadline: deadline(options.now, CONNECT_TIMEOUT),
            fallback,
        };
        let sent = if let Some(&(id, _)) = self
            .connections
            .get(&destination)
            .filter(|(_, expires)| *expires > options.now)
        {
            pending.send_request(tx, id, transaction, options.now)
        } else {
            let connect = self.allocate_transaction(rng, Some(transaction))?;
            pending.connect_transaction = Some(connect);
            tx.try_send(destination, &encode_udp_connect(connect))
        };
        if !sent {
            self.set_failure(family, Some(UdpFailure::Send));
            return Err(Error::new(
                ErrorKind::WouldBlock,
                "could not queue UDP tracker datagram",
            )
            .into());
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
        let mut pending = self.pending.remove(&transaction)?;
        let family = if source.is_ipv4() {
            UdpFamily::V4
        } else {
            UdpFamily::V6
        };
        let mut tracker_message = None;
        let result = if now >= pending.deadline {
            Err(UdpFailure::Timeout)
        } else {
            match UdpResponse::decode(packet, family) {
                Ok(UdpResponse::Connect { conn_id, .. })
                    if pending.connect_transaction.is_some() =>
                {
                    self.remember_connection(source, conn_id, now);
                    if pending.send_request(tx, conn_id, transaction, now) {
                        self.pending.insert(transaction, pending);
                        return None;
                    }
                    Err(UdpFailure::Send)
                }
                Ok(UdpResponse::Error(_, message)) => {
                    self.connections.remove(&source);
                    tracker_message = Some(message);
                    Err(UdpFailure::Tracker)
                }
                Ok(response)
                    if pending.connect_transaction.is_none() && pending.matches(&response) =>
                {
                    Ok(response)
                }
                _ => Err(UdpFailure::Protocol),
            }
        };
        self.set_failure(IpFamily::of(source.ip()), result.as_ref().err().copied());
        let fallback = result
            .as_ref()
            .err()
            .filter(|failure| **failure != UdpFailure::Send)
            .and_then(|_| {
                (!pending.fallback.is_empty()).then(|| {
                    (
                        pending.fallback_request.clone(),
                        std::mem::take(&mut pending.fallback),
                    )
                })
            });
        Some(UdpOutcome {
            destination: source,
            transaction,
            result,
            tracker_message,
            fallback,
        })
    }
    pub fn expire(&mut self, now: Instant) -> Vec<UdpOutcome> {
        self.connections.retain(|_, (_, expires)| *expires > now);
        let transactions: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(&id, pending)| (now >= pending.deadline).then_some(id))
            .collect();
        let mut expired = Vec::with_capacity(transactions.len());
        for transaction in transactions {
            if let Some(pending) = self.pending.remove(&transaction) {
                let destination = pending.destination;
                let fallback = (!pending.fallback.is_empty())
                    .then(|| (pending.fallback_request.clone(), pending.fallback));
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
mod pending;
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
fn deadline(now: Instant, timeout: Duration) -> Instant {
    now.checked_add(timeout).unwrap_or(now)
}
fn invalid(message: &str) -> EngineError {
    CodecError::Invalid(message.into()).into()
}
