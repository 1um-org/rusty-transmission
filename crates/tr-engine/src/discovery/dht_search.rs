//! Outbound KRPC query tracking, fixed `[u8; 8]` TIDs, O(1) pending index, and searches.

use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;

use tr_codec::crypto::Sha1Hasher;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht_table::{NodeId, distance};
use crate::net::udp_mux::UdpTx;

pub(super) const MAX_PENDING: usize = 1024;
const MAX_SEARCHES: usize = 1024;
const MAX_CANDIDATES: usize = 14;
const MAX_IN_FLIGHT: usize = 4;
const REQUEST_TTL: i64 = 10;
const SEARCH_TTL: i64 = 62 * 60;
pub(super) const MAX_ATTEMPTS: u8 = 3;

pub(super) type Tid = [u8; 8];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub(super) enum QueryKind {
    Bootstrap = 0,
    Maint = 1,
    Lookup = 2,
    Announce = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Request {
    Probe(QueryKind),
    Find(QueryKind),
    Lookup(InfoHash, Port, u64),
    Publish(InfoHash, u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum InFlightKey {
    Probe,
    Find,
    Lookup(InfoHash),
    Publish(InfoHash),
}

impl Request {
    pub(super) const fn key(self) -> InFlightKey {
        match self {
            Self::Probe(_) => InFlightKey::Probe,
            Self::Find(_) => InFlightKey::Find,
            Self::Lookup(h, ..) => InFlightKey::Lookup(h),
            Self::Publish(h, _) => InFlightKey::Publish(h),
        }
    }
}

pub(super) struct Candidate {
    pub addr: SocketAddr,
    pub distance: NodeId,
    pub attempts: u8,
    pub in_flight: bool,
    pub finished: bool,
}

pub(super) struct Search {
    pub until: i64,
    pub port: Port,
    pub generation: u64,
    pub candidates: Vec<Candidate>,
}

/// Cumulative query lifecycle counters; every request kind converges here.
#[derive(Clone, Copy, Default)]
pub(super) struct QueryStats {
    pub sent: u64,
    pub ok: u64,
    pub timeout: u64,
    pub krpc_errors: u64,
    pub send_drops: u64,
    pub outbound_rate_limit_drops: u64,
    pub by_kind: [u64; 4],
}

pub(super) struct Queries {
    pub stats: QueryStats,
    udp: UdpTx,
    id: NodeId,
    want: KrpcWant,
    secret: [u8; 32],
    sequence: u64,
    pub(super) pending: HashMap<(SocketAddr, Tid), (i64, Request)>,
    pub(super) by_addr: HashMap<(SocketAddr, InFlightKey), Tid>,
    pub(super) searches: BTreeMap<(InfoHash, bool), Search>,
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
            by_addr: HashMap::new(),
            searches: BTreeMap::new(),
        }
    }

    pub fn has_in_flight(&self, addr: SocketAddr, key: InFlightKey) -> bool {
        self.by_addr.contains_key(&(addr, key))
    }

    pub fn send(&mut self, addr: SocketAddr, tid: Vec<u8>, body: KrpcBody) -> bool {
        let ok = KrpcMessage { tid, body }
            .encode()
            .is_ok_and(|b| self.udp.try_send_vec(addr, b));
        self.stats.send_drops = self.stats.send_drops.saturating_add(u64::from(!ok));
        ok
    }

    pub fn request(
        &mut self,
        addr: SocketAddr,
        req: Request,
        tok: Option<Vec<u8>>,
        now: i64,
    ) -> bool {
        let (id, want) = (self.id, self.want);
        let (q, kind, qk) = match (req, tok) {
            (Request::Probe(qk), _) => (KrpcQuery::Ping(id), req, qk),
            (Request::Find(qk), _) => (
                KrpcQuery::FindNode {
                    id,
                    target: id,
                    want,
                },
                req,
                qk,
            ),
            (Request::Lookup(info_hash, p, g), Some(token)) => (
                KrpcQuery::AnnouncePeer {
                    id,
                    info_hash,
                    port: p.get(),
                    implied_port: false,
                    token,
                },
                Request::Publish(info_hash, g),
                QueryKind::Announce,
            ),
            (Request::Lookup(info_hash, ..), None) => (
                KrpcQuery::GetPeers {
                    id,
                    info_hash,
                    want,
                },
                req,
                QueryKind::Lookup,
            ),
            (Request::Publish(..), _) => return false,
        };
        let addr_key = (addr, kind.key());
        if self.by_addr.contains_key(&addr_key) {
            return false;
        }
        if self.pending.len() >= MAX_PENDING {
            self.stats.outbound_rate_limit_drops =
                self.stats.outbound_rate_limit_drops.saturating_add(1);
            return false;
        }
        self.sequence = self.sequence.wrapping_add(1);
        let mut d = Sha1Hasher::new();
        d.update(&self.secret);
        d.update(&self.sequence.to_be_bytes());
        let [b0, b1, b2, b3, b4, b5, b6, b7, ..] = d.finalize();
        let tid: Tid = [b0, b1, b2, b3, b4, b5, b6, b7];
        if !self.send(addr, tid.to_vec(), KrpcBody::Query(q)) {
            self.stats.outbound_rate_limit_drops =
                self.stats.outbound_rate_limit_drops.saturating_add(1);
            return false;
        }
        self.pending
            .insert((addr, tid), (now.saturating_add(REQUEST_TTL), kind));
        self.by_addr.insert(addr_key, tid);
        self.stats.sent = self.stats.sent.saturating_add(1);
        if let Some(s) = self.stats.by_kind.get_mut(qk as usize) {
            *s = s.saturating_add(1);
        }
        true
    }

    /// Returns false when the search table is full.
    pub fn start(
        &mut self,
        hash: InfoHash,
        port: Port,
        generation: u64,
        v4: bool,
        now: i64,
    ) -> bool {
        let key = (hash, v4);
        if self
            .searches
            .get(&key)
            .is_some_and(|s| s.generation != generation)
        {
            self.searches.remove(&key);
        }
        if self.searches.len() < MAX_SEARCHES || self.searches.contains_key(&key) {
            self.searches.entry(key).or_insert_with(|| Search {
                until: now.saturating_add(SEARCH_TTL),
                port,
                generation,
                candidates: Vec::new(),
            });
            return true;
        }
        false
    }

    pub fn add(&mut self, hash: InfoHash, nodes: impl IntoIterator<Item = (NodeId, SocketAddr)>) {
        for (id, addr) in nodes {
            let Some(s) = self.searches.get_mut(&(hash, addr.is_ipv4())) else {
                continue;
            };
            if s.candidates.iter().any(|n| n.addr == addr) {
                continue;
            }
            let cand = Candidate {
                addr,
                distance: distance(id, *hash.as_bytes()),
                attempts: 0,
                in_flight: false,
                finished: false,
            };
            if s.candidates.len() == MAX_CANDIDATES {
                let Some(slot) = s
                    .candidates
                    .iter_mut()
                    .rev()
                    .find(|n| !n.in_flight && !n.finished && n.distance > cand.distance)
                else {
                    continue;
                };
                *slot = cand;
            } else {
                s.candidates.push(cand);
            }
            s.candidates.sort_unstable_by_key(|n| n.distance);
        }
    }

    pub fn drive(&mut self, hash: InfoHash, v4: bool, now: i64) {
        let Some(s) = self.searches.get(&(hash, v4)) else {
            return;
        };
        let slots =
            MAX_IN_FLIGHT.saturating_sub(s.candidates.iter().filter(|n| n.in_flight).count());
        let (port, g) = (s.port, s.generation);
        let batch: Vec<_> = s
            .candidates
            .iter()
            .filter(|n| !n.in_flight && !n.finished)
            .take(slots)
            .map(|n| n.addr)
            .collect();
        for addr in batch {
            if self.request(addr, Request::Lookup(hash, port, g), None, now)
                && let Some(s) = self.searches.get_mut(&(hash, v4))
                && let Some(n) = s.candidates.iter_mut().find(|n| n.addr == addr)
            {
                (n.in_flight, n.attempts) = (true, n.attempts + 1);
            }
        }
    }

    pub fn complete(&mut self, addr: SocketAddr, tid: &[u8], now: i64) -> Option<Request> {
        let tid = Tid::try_from(tid).ok()?;
        let (until, req) = self.pending.remove(&(addr, tid))?;
        self.by_addr.remove(&(addr, req.key()));
        if let Request::Lookup(hash, ..) = req {
            self.finish_candidate(hash, addr, until > now);
        }
        if until <= now {
            self.stats.timeout = self.stats.timeout.saturating_add(1);
            return None;
        }
        Some(req)
    }

    pub(super) fn finish_candidate(&mut self, hash: InfoHash, addr: SocketAddr, answered: bool) {
        if let Some(s) = self.searches.get_mut(&(hash, addr.is_ipv4()))
            && let Some(n) = s.candidates.iter_mut().find(|n| n.addr == addr)
        {
            (n.in_flight, n.finished) = (false, answered || n.attempts >= MAX_ATTEMPTS);
        }
    }

    pub fn suspend(&mut self) {
        self.searches.clear();
        self.pending.clear();
        self.by_addr.clear();
    }
}
