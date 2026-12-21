#![forbid(unsafe_code)]

//! DHT KRPC maintenance, peer lookups, tokens, and telemetry snapshots.

use std::net::{IpAddr, SocketAddr};

use tr_codec::crypto::Sha1Hasher;
use tr_codec::wire::krpc::{KrpcNode, KrpcReply, KrpcWant};
use tr_codec::{InfoHash, Port};

use super::dht_krpc::Krpc;
use super::dht_persist::compact_addr;
use super::dht_search::Request;
use super::dht_table::{NodeId, Routing};
use super::dht_telemetry::DhtTelemetrySnapshot;
use crate::net::IpFamily;

impl Krpc {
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

    pub(super) fn request(
        &mut self,
        addr: SocketAddr,
        request: Request,
        token: Option<Vec<u8>>,
        now: i64,
    ) {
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

    pub(super) fn fill_nodes(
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

    pub(super) fn token(&self, addr: SocketAddr, period: i64) -> Vec<u8> {
        let mut digest = Sha1Hasher::new();
        digest.update(&self.secret);
        digest.update(&period.to_be_bytes());
        match addr.ip() {
            IpAddr::V4(ip) => digest.update(&ip.octets()),
            IpAddr::V6(ip) => digest.update(&ip.octets()),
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
