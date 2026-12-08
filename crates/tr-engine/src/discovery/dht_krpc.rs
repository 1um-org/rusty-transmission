use std::net::SocketAddr;

use tokio::sync::mpsc;
use tr_codec::crypto::Sha1Hasher;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::DhtEvent;
use super::dht_persist::{compact_addr, socket_addr};
use super::dht_search::{Queries, RateLimit, Request};
use super::dht_table::{NodeId, PeerStorage, Routing};
use super::dht_telemetry::DhtTelemetrySnapshot;
use crate::net::IpFamily;
use crate::net::udp_mux::UdpTx;

const SECRET_TTL: i64 = 1800;

pub(super) struct Krpc {
    id: NodeId,
    queries: Queries,
    peers: mpsc::Sender<DhtEvent>,
    enabled: KrpcWant,
    limiter: RateLimit,
    storage: PeerStorage,
    secret: [u8; 32],
    rate_limit_drops: u64,
    peers_found: u64,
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
            storage: PeerStorage::default(),
            rate_limit_drops: 0,
            peers_found: 0,
        }
    }

    pub fn allows(&self, addr: SocketAddr) -> bool {
        addr.port() != 0
            && !addr.ip().is_unspecified()
            && !addr.ip().is_multicast()
            && match addr {
                SocketAddr::V4(addr) => self.enabled.v4 && !addr.ip().is_broadcast(),
                SocketAddr::V6(addr) => self.enabled.v6 && addr.ip().to_ipv4_mapped().is_none(),
            }
    }

    pub fn probe(&mut self, addr: SocketAddr, now: i64) {
        self.request(addr, Request::Probe, None, now);
    }

    pub fn refresh(&mut self, addr: SocketAddr, now: i64) {
        self.request(addr, Request::Find, None, now);
    }

    fn request(&mut self, addr: SocketAddr, request: Request, token: Option<Vec<u8>>, now: i64) {
        if self.allows(addr) {
            self.queries.request(addr, request, token, now);
        }
    }

    pub fn start_lookup(&mut self, hash: InfoHash, port: Port, routing: &Routing, now: i64) {
        for family in [IpFamily::V4, IpFamily::V6] {
            let v4 = family == IpFamily::V4;
            let nodes = routing.table(family).closest(*hash.as_bytes(), now, 14);
            if !nodes.is_empty() {
                self.queries.start(hash, port, v4, now);
                self.queries
                    .add(hash, nodes.into_iter().map(|node| (node.id, node.addr)));
                self.queries.drive(hash, v4, now);
            }
        }
    }

    pub fn packet(&mut self, src: SocketAddr, msg: KrpcMessage, routing: &mut Routing, now: i64) {
        if !self.allows(src) {
            return;
        }
        match msg.body {
            KrpcBody::Query(query) if self.limiter.take(now) => {
                let body = self.query(src, query, routing, now);
                self.queries.send(src, msg.tid, body);
            }
            KrpcBody::Reply(reply) => {
                if let Some(request) = self.queries.complete(src, msg.tid, now) {
                    self.queries.stats.ok = self.queries.stats.ok.saturating_add(1);
                    self.reply(src, reply, request, routing, now);
                }
            }
            KrpcBody::Error(_, _) => {
                if let Some(Request::Lookup(hash, _)) = self.queries.complete(src, msg.tid, now) {
                    self.queries.drive(hash, src.is_ipv4(), now);
                }
            }
            KrpcBody::Query(_) => {
                self.rate_limit_drops = self.rate_limit_drops.saturating_add(1);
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
                self.fill_nodes(&mut reply, routing, target, want, src, now);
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
                    self.fill_nodes(&mut reply, routing, *info_hash.as_bytes(), want, src, now);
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

    fn fill_nodes(
        &self,
        reply: &mut KrpcReply,
        routing: &Routing,
        target: NodeId,
        want: KrpcWant,
        src: SocketAddr,
        now: i64,
    ) {
        let default = !want.v4 && !want.v6;
        let closest = |family| {
            routing
                .table(family)
                .closest(target, now, 8)
                .into_iter()
                .filter(|node| node.addr != src)
                .map(|node| KrpcNode {
                    id: node.id,
                    addr: compact_addr(node.addr),
                })
                .collect()
        };
        if self.enabled.v4 && (want.v4 || default && src.is_ipv4()) {
            reply.nodes = closest(IpFamily::V4);
        }
        if self.enabled.v6 && (want.v6 || default && src.is_ipv6()) {
            reply.nodes6 = closest(IpFamily::V6);
        }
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
        routing.heard(reply.id, src, now, true);
        if request == Request::Probe {
            self.request(src, Request::Find, None, now);
        }
        let nodes = reply.nodes.into_iter().chain(reply.nodes6);
        match request {
            Request::Find => {
                for node in nodes {
                    let addr = socket_addr(node.addr);
                    if !routing.knows(addr) {
                        self.request(addr, Request::Probe, None, now);
                    }
                }
            }
            Request::Lookup(hash, _) => {
                let candidates: Vec<_> = nodes
                    .map(|node| (node.id, socket_addr(node.addr)))
                    .filter(|(_, addr)| self.allows(*addr))
                    .collect();
                self.queries.add(hash, candidates);
                self.queries.drive(hash, true, now);
                self.queries.drive(hash, false, now);
                if let Some(token) = reply.token {
                    self.request(src, request, Some(token), now);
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
                if !peers.is_empty() {
                    let _ = self.peers.try_send(DhtEvent {
                        info_hash: hash,
                        peers,
                    });
                }
            }
            Request::Probe | Request::Publish => {}
        }
    }

    fn token(&self, addr: SocketAddr, period: i64) -> Vec<u8> {
        let mut digest = Sha1Hasher::new();
        digest.update(&self.secret);
        digest.update(&period.to_be_bytes());
        match addr.ip() {
            std::net::IpAddr::V4(ip) => digest.update(&ip.octets()),
            std::net::IpAddr::V6(ip) => digest.update(&ip.octets()),
        }
        digest.update(&addr.port().to_be_bytes());
        digest.finalize().into_iter().take(8).collect()
    }

    pub fn tick(&mut self, now: i64, routing: &mut Routing) {
        for addr in self.queries.tick(now) {
            routing.missed(addr);
        }
    }

    pub fn expire_peers(&mut self, now: i64) {
        self.storage.expire(now);
    }

    /// Cumulative, monotonic counters stamped with the live node count.
    pub fn snapshot(&self, routing: &Routing) -> DhtTelemetrySnapshot {
        let nodes: usize = [IpFamily::V4, IpFamily::V6]
            .into_iter()
            .map(|family| routing.table(family).node_count())
            .sum();
        let stats = self.queries.stats;
        DhtTelemetrySnapshot {
            nodes_now: u64::try_from(nodes).unwrap_or(u64::MAX),
            queries_sent: stats.sent,
            queries_ok: stats.ok,
            queries_timeout: stats.timeout,
            rate_limit_drops: self.rate_limit_drops,
            peers_found: self.peers_found,
        }
    }
}
