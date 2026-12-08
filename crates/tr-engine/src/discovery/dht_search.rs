use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;

use tr_codec::crypto::Sha1Hasher;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht_table::{NodeId, distance};
use crate::net::udp_mux::UdpTx;

const MAX_PENDING: usize = 1024;
const MAX_SEARCHES: usize = 1024;
const MAX_CANDIDATES: usize = 14;
const MAX_IN_FLIGHT: usize = 4;
const REQUEST_TTL: i64 = 10;
const SEARCH_TTL: i64 = 62 * 60;
const MAX_ATTEMPTS: u8 = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Request {
    Probe,
    Find,
    Lookup(InfoHash, Port),
    Publish,
}

type SearchKey = (InfoHash, bool);
type PendingKey = (SocketAddr, Vec<u8>);

struct Candidate {
    addr: SocketAddr,
    distance: NodeId,
    attempts: u8,
    in_flight: bool,
    finished: bool,
}

struct Search {
    until: i64,
    port: Port,
    candidates: Vec<Candidate>,
}

/// Cumulative query lifecycle counters; every request kind converges here.
#[derive(Clone, Copy, Default)]
pub(super) struct QueryStats {
    pub sent: u64,
    pub ok: u64,
    pub timeout: u64,
}

pub(super) struct Queries {
    pub stats: QueryStats,
    udp: UdpTx,
    id: NodeId,
    want: KrpcWant,
    secret: [u8; 32],
    sequence: u64,
    pending: HashMap<PendingKey, (i64, Request)>,
    searches: BTreeMap<SearchKey, Search>,
}

impl Queries {
    pub fn new(udp: UdpTx, id: NodeId, want: KrpcWant, secret: [u8; 32]) -> Self {
        Self {
            stats: QueryStats::default(),
            udp,
            id,
            want,
            secret,
            sequence: 0,
            pending: HashMap::new(),
            searches: BTreeMap::new(),
        }
    }

    pub fn send(&self, addr: SocketAddr, tid: Vec<u8>, body: KrpcBody) -> bool {
        KrpcMessage { tid, body }
            .encode()
            .is_ok_and(|bytes| self.udp.try_send_vec(addr, bytes))
    }

    pub fn request(
        &mut self,
        addr: SocketAddr,
        request: Request,
        token: Option<Vec<u8>>,
        now: i64,
    ) -> bool {
        let (query, kind) = match (request, token) {
            (Request::Probe, _) => (KrpcQuery::Ping(self.id), request),
            (Request::Find, _) => (
                KrpcQuery::FindNode {
                    id: self.id,
                    target: self.id,
                    want: self.want,
                },
                request,
            ),
            (Request::Lookup(hash, port), Some(token)) => (
                KrpcQuery::AnnouncePeer {
                    id: self.id,
                    info_hash: hash,
                    port: port.get(),
                    implied_port: false,
                    token,
                },
                Request::Publish,
            ),
            (Request::Lookup(info_hash, _), None) => (
                KrpcQuery::GetPeers {
                    id: self.id,
                    info_hash,
                    want: self.want,
                },
                request,
            ),
            (Request::Publish, _) => return false,
        };
        if self.pending.len() >= MAX_PENDING
            || self
                .pending
                .iter()
                .any(|((peer, _), (_, query))| *peer == addr && *query == kind)
        {
            return false;
        }
        self.sequence = self.sequence.wrapping_add(1);
        let mut digest = Sha1Hasher::new();
        digest.update(&self.secret);
        digest.update(&self.sequence.to_be_bytes());
        let tid: Vec<_> = digest.finalize().into_iter().take(8).collect();
        if !self.send(addr, tid.clone(), KrpcBody::Query(query)) {
            return false;
        }
        self.pending
            .insert((addr, tid), (now.saturating_add(REQUEST_TTL), kind));
        self.stats.sent = self.stats.sent.saturating_add(1);
        true
    }

    pub fn start(&mut self, hash: InfoHash, port: Port, v4: bool, now: i64) {
        let key = (hash, v4);
        if self.searches.len() < MAX_SEARCHES || self.searches.contains_key(&key) {
            self.searches.entry(key).or_insert_with(|| Search {
                until: now.saturating_add(SEARCH_TTL),
                port,
                candidates: Vec::new(),
            });
        }
    }

    pub fn add(&mut self, hash: InfoHash, nodes: impl IntoIterator<Item = (NodeId, SocketAddr)>) {
        for (id, addr) in nodes {
            let Some(search) = self.searches.get_mut(&(hash, addr.is_ipv4())) else {
                continue;
            };
            if search.candidates.iter().any(|node| node.addr == addr) {
                continue;
            }
            let candidate = Candidate {
                addr,
                distance: distance(id, *hash.as_bytes()),
                attempts: 0,
                in_flight: false,
                finished: false,
            };
            if search.candidates.len() == MAX_CANDIDATES {
                let Some(replace) = search.candidates.iter_mut().rev().find(|node| {
                    !node.in_flight && !node.finished && node.distance > candidate.distance
                }) else {
                    continue;
                };
                *replace = candidate;
            } else {
                search.candidates.push(candidate);
            }
            search.candidates.sort_unstable_by_key(|node| node.distance);
        }
    }

    pub fn complete(&mut self, addr: SocketAddr, tid: Vec<u8>, now: i64) -> Option<Request> {
        let (until, request) = self.pending.remove(&(addr, tid))?;
        if let Request::Lookup(hash, _) = request {
            self.finish_candidate(hash, addr, until > now);
        }
        if until <= now {
            self.stats.timeout = self.stats.timeout.saturating_add(1);
            return None;
        }
        Some(request)
    }

    fn finish_candidate(&mut self, hash: InfoHash, addr: SocketAddr, answered: bool) {
        if let Some(search) = self.searches.get_mut(&(hash, addr.is_ipv4()))
            && let Some(node) = search.candidates.iter_mut().find(|node| node.addr == addr)
        {
            node.in_flight = false;
            node.finished = answered || node.attempts >= MAX_ATTEMPTS;
        }
    }

    pub fn drive(&mut self, hash: InfoHash, v4: bool, now: i64) {
        let Some(search) = self.searches.get(&(hash, v4)) else {
            return;
        };
        let slots = MAX_IN_FLIGHT.saturating_sub(
            search
                .candidates
                .iter()
                .filter(|node| node.in_flight)
                .count(),
        );
        let port = search.port;
        let batch: Vec<_> = search
            .candidates
            .iter()
            .filter(|node| !node.in_flight && !node.finished)
            .take(slots)
            .map(|node| node.addr)
            .collect();
        for addr in batch {
            if self.request(addr, Request::Lookup(hash, port), None, now)
                && let Some(search) = self.searches.get_mut(&(hash, v4))
                && let Some(node) = search.candidates.iter_mut().find(|node| node.addr == addr)
            {
                node.in_flight = true;
                node.attempts += 1;
            }
        }
    }

    pub fn tick(&mut self, now: i64) -> Vec<SocketAddr> {
        let mut timeouts = Vec::new();
        let mut missed = Vec::new();
        self.pending.retain(|(addr, _), (until, request)| {
            if *until > now {
                return true;
            }
            missed.push(*addr);
            self.stats.timeout = self.stats.timeout.saturating_add(1);
            if let Request::Lookup(hash, _) = request {
                timeouts.push((*hash, *addr));
            }
            false
        });
        for (hash, addr) in timeouts {
            self.finish_candidate(hash, addr, false);
        }
        self.searches.retain(|_, search| {
            search.until > now && !search.candidates.iter().all(|node| node.finished)
        });
        let active: Vec<_> = self.searches.keys().copied().collect();
        for (hash, v4) in active {
            self.drive(hash, v4, now);
        }
        missed
    }
}

pub(super) struct RateLimit {
    tokens: i64,
    last_refill: i64,
}

impl RateLimit {
    pub fn new(now: i64) -> Self {
        Self {
            tokens: 400,
            last_refill: now,
        }
    }

    pub fn take(&mut self, now: i64) -> bool {
        if self.tokens == 0 {
            self.tokens = now
                .saturating_sub(self.last_refill)
                .saturating_mul(100)
                .clamp(0, 400);
            self.last_refill = now;
        }
        if self.tokens == 0 {
            return false;
        }
        self.tokens -= 1;
        true
    }
}
