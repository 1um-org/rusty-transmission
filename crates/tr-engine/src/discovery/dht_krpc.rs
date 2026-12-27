//! KRPC packet handling, query dispatch, and reply processing.

use std::net::SocketAddr;

use tokio::sync::{mpsc, watch};
use tr_codec::InfoHash;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcReply, KrpcWant};

use super::DhtEvent;
use super::dht::DhtControl;
use super::dht_peers::{MaintState, PeerStorage, RateLimit};
use super::dht_persist::{compact_addr, socket_addr};
use super::dht_search::{InFlightKey, Queries, QueryKind, Request};
use super::dht_table::{NodeId, Routing};
use crate::net::IpFamily;
use crate::net::udp_mux::UdpTx;

const SECRET_TTL: i64 = 1800;

pub(super) struct Krpc {
    pub(super) id: NodeId,
    pub(super) queries: Queries,
    pub(super) peers: mpsc::Sender<DhtEvent>,
    pub(super) enabled: KrpcWant,
    pub(super) limiter: RateLimit,
    pub(super) maint: MaintState,
    pub(super) storage: PeerStorage,
    pub(super) secret: [u8; 32],
    pub(super) ctrl: Option<watch::Receiver<DhtControl>>,
    pub(super) inbound_queries: u64,
    pub(super) rate_limit_drops: u64,
    pub(super) peers_found: u64,
}

impl Krpc {
    pub fn new(
        id: NodeId,
        udp: UdpTx,
        peers: mpsc::Sender<DhtEvent>,
        enabled: KrpcWant,
        secret: [u8; 32],
        now: i64,
    ) -> Self {
        Self {
            id,
            queries: Queries::new(udp, id, enabled, secret),
            peers,
            enabled,
            secret,
            limiter: RateLimit::new(now),
            maint: MaintState::new(now),
            storage: PeerStorage::default(),
            ctrl: None,
            inbound_queries: 0,
            rate_limit_drops: 0,
            peers_found: 0,
        }
    }

    pub fn with_control(mut self, ctrl: watch::Receiver<DhtControl>) -> Self {
        self.ctrl = Some(ctrl);
        self
    }

    pub fn is_eligible(&self, hash: InfoHash, generation: u64) -> bool {
        self.ctrl
            .as_ref()
            .is_none_or(|rx| rx.borrow().is_eligible(hash, generation))
    }

    pub fn packet(&mut self, src: SocketAddr, msg: KrpcMessage, routing: &mut Routing, now: i64) {
        if !self.allows(src) {
            return;
        }
        match msg.body {
            KrpcBody::Query(query) => {
                self.inbound_queries = self.inbound_queries.saturating_add(1);
                if self.limiter.take(now) {
                    let body = self.query(src, query, routing, now);
                    self.queries.send(src, msg.tid, body);
                } else {
                    self.rate_limit_drops = self.rate_limit_drops.saturating_add(1);
                }
            }
            KrpcBody::Reply(reply) => {
                if let Some(request) = self.queries.complete(src, &msg.tid, now) {
                    self.queries.stats.ok = self.queries.stats.ok.saturating_add(1);
                    self.reply(src, reply, request, routing, now);
                }
            }
            KrpcBody::Error(_, _) => {
                if let Some(request) = self.queries.complete(src, &msg.tid, now) {
                    self.queries.stats.krpc_errors =
                        self.queries.stats.krpc_errors.saturating_add(1);
                    if let Request::Lookup(hash, _, generation) = request {
                        if self.is_eligible(hash, generation) {
                            self.queries.drive(hash, src.is_ipv4(), now);
                        } else {
                            self.cancel(hash, Some(generation));
                        }
                    }
                }
            }
        }
    }

    fn query(
        &mut self,
        src: SocketAddr,
        query: KrpcQuery,
        routing: &mut Routing,
        now: i64,
    ) -> KrpcBody {
        let mut reply = KrpcReply {
            id: self.id,
            ..KrpcReply::default()
        };
        let family = IpFamily::of(src.ip());
        let id = match query {
            KrpcQuery::Ping(id) => id,
            KrpcQuery::FindNode { id, target, want } => {
                routing.fill_nodes(self.enabled, &mut reply, target, want, src, now);
                id
            }
            KrpcQuery::GetPeers {
                id,
                info_hash,
                want,
            } => {
                reply.token = Some(self.token(src, now.div_euclid(SECRET_TTL)));
                reply.values = self
                    .storage
                    .get(info_hash, family, now)
                    .take(16)
                    .map(compact_addr)
                    .collect();
                if reply.values.is_empty() {
                    routing.fill_nodes(
                        self.enabled,
                        &mut reply,
                        *info_hash.as_bytes(),
                        want,
                        src,
                        now,
                    );
                }
                id
            }
            KrpcQuery::AnnouncePeer {
                id,
                info_hash,
                port,
                implied_port,
                token,
            } => {
                let period = now.div_euclid(SECRET_TTL);
                if token != self.token(src, period)
                    && token != self.token(src, period.saturating_sub(1))
                {
                    return KrpcBody::Error(203, "Invalid token".into());
                }
                let addr = SocketAddr::new(src.ip(), if implied_port { src.port() } else { port });
                if self.allows(addr) && addr.port() > 1 {
                    self.storage.insert(info_hash, addr, now);
                }
                id
            }
        };
        routing.heard(id, src, now, false);
        KrpcBody::Reply(reply)
    }

    fn reply(
        &mut self,
        src: SocketAddr,
        reply: KrpcReply,
        request: Request,
        routing: &mut Routing,
        now: i64,
    ) {
        if reply.id == self.id {
            return;
        }
        let was_ready = routing.family_ready(src, now);
        routing.heard(reply.id, src, now, true);
        if let Request::Probe(qk) = request
            && !was_ready
            && routing.knows(src)
        {
            let ready = routing.family_ready(src, now);
            if !self.queries.has_in_flight(src, InFlightKey::Find)
                && self.maint.take_budget(src, ready, now)
            {
                self.request(src, Request::Find(qk), None, now);
            }
        }
        let nodes = reply.nodes.into_iter().chain(reply.nodes6);
        match request {
            Request::Find(qk) => {
                for node in nodes {
                    let addr = socket_addr(node.addr);
                    if self.allows(addr)
                        && !routing.knows(addr)
                        && routing.can_admit(node.id, addr, now)
                    {
                        let ready = routing.family_ready(addr, now);
                        let kind = if ready { QueryKind::Maint } else { qk };
                        if !self.queries.has_in_flight(addr, InFlightKey::Probe)
                            && self.maint.admit_probe(addr, now, false)
                            && self.maint.take_budget(addr, ready, now)
                        {
                            self.request(addr, Request::Probe(kind), None, now);
                        }
                    }
                }
            }
            Request::Lookup(hash, port, generation) => {
                if !self.is_eligible(hash, generation) {
                    self.cancel(hash, Some(generation));
                    return;
                }
                let candidates: Vec<_> = nodes
                    .map(|node| (node.id, socket_addr(node.addr)))
                    .filter(|(_, addr)| self.allows(*addr))
                    .collect();
                self.queries.add(hash, candidates);
                self.queries.drive(hash, true, now);
                self.queries.drive(hash, false, now);
                if let Some(token) = reply.token
                    && self.is_eligible(hash, generation)
                {
                    let req = Request::Lookup(hash, port, generation);
                    self.request(src, req, Some(token), now);
                }
                let peers: Vec<_> = reply
                    .values
                    .into_iter()
                    .map(socket_addr)
                    .filter(|addr| addr.port() > 1 && self.allows(*addr))
                    .collect();
                self.peers_found = self
                    .peers_found
                    .saturating_add(u64::try_from(peers.len()).unwrap_or(u64::MAX));
                if !peers.is_empty() && self.is_eligible(hash, generation) {
                    let _ = self.peers.try_send(DhtEvent {
                        info_hash: hash,
                        peers,
                    });
                }
            }
            Request::Probe(_) | Request::Publish(..) => {}
        }
    }
}

impl Queries {
    pub fn cancel(&mut self, hash: InfoHash, max_gen: Option<u64>) {
        self.searches
            .retain(|&(h, _), s| h != hash || max_gen.is_some_and(|g| s.generation > g));
        let by_addr = &mut self.by_addr;
        self.pending.retain(|&(addr, _), (_, req)| {
            let drop_it = match *req {
                Request::Lookup(h, _, g) | Request::Publish(h, g) => {
                    h == hash && max_gen.is_none_or(|m| g <= m)
                }
                Request::Probe(_) | Request::Find(_) => false,
            };
            if drop_it {
                by_addr.remove(&(addr, req.key()));
            }
            !drop_it
        });
    }

    pub fn tick(&mut self, now: i64) -> Vec<SocketAddr> {
        let (mut timeouts, mut missed, by_addr) = (Vec::new(), Vec::new(), &mut self.by_addr);
        self.pending.retain(|&(addr, _), (until, req)| {
            if *until > now {
                return true;
            }
            by_addr.remove(&(addr, req.key()));
            missed.push(addr);
            self.stats.timeout = self.stats.timeout.saturating_add(1);
            if let Request::Lookup(h, ..) = *req {
                timeouts.push((h, addr));
            }
            false
        });
        for (h, a) in timeouts {
            self.finish_candidate(h, a, false);
        }
        self.searches
            .retain(|_, s| s.until > now && !s.candidates.iter().all(|n| n.finished));
        for (h, v4) in self.searches.keys().copied().collect::<Vec<_>>() {
            self.drive(h, v4, now);
        }
        missed
    }
}
