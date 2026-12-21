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

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};

    use tokio::sync::mpsc;
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply, KrpcWant};

    use crate::discovery::{dht_krpc::Krpc, dht_persist::compact_addr, dht_table::Routing};
    use crate::net::{IpFamily, udp_mux::UdpTx};

    const NOW: i64 = 9_000;

    fn addr(port: u16) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::LOCALHOST, port))
    }

    #[test]
    fn review_table_at_deployed_capacity() -> Result<(), Box<dyn std::error::Error>> {
        let mut routes = Routing::new([0; 20], 300);
        let (mut first, mut n) = ([0u8; 20], 0u16);
        for depth in 0..14usize {
            for i in 0..(128usize >> depth).max(8) {
                let mut nid = [0u8; 20];
                if let Some(slot) = nid.get_mut(depth / 8) {
                    *slot = 0x80 >> (depth % 8);
                }
                let [.., last] = &mut nid;
                *last = u8::try_from(i)?;
                if n == 0 {
                    first = nid;
                }
                routes.heard(nid, addr(7000 + n), NOW, true);
                n += 1;
                if n == 300 {
                    break;
                }
            }
            if n == 300 {
                break;
            }
        }
        assert!(
            routes.table(IpFamily::V4).node_count() == 300 && routes.table(IpFamily::V4).ready(NOW)
        );
        let ((udp, mut queue), (peers, _)) = (UdpTx::channel(), mpsc::channel(2));
        let want = KrpcWant {
            v4: true,
            v6: false,
        };
        let mut engine = Krpc::new([0; 20], udp, peers, want, [42; 32], NOW);
        engine.refresh(addr(7000), NOW);
        for _ in 0..2000 {
            let Ok(out) = queue.try_recv() else { break };
            let (msg, src) = (KrpcMessage::decode(&out.payload)?, out.destination.port());
            let sender = match src {
                7000 => first,
                8000 => [245; 20],
                _ => [247; 20],
            };
            let mut resp = KrpcReply {
                id: sender,
                ..Default::default()
            };
            if matches!(msg.body, KrpcBody::Query(KrpcQuery::FindNode { .. })) {
                let (p, o) = if src == 8000 {
                    (8001, [247; 20])
                } else {
                    (8000, [245; 20])
                };
                resp.nodes.push(KrpcNode {
                    id: o,
                    addr: compact_addr(addr(p)),
                });
            } else {
                assert!(matches!(msg.body, KrpcBody::Query(KrpcQuery::Ping(_))));
            }
            let wire = KrpcMessage {
                tid: msg.tid,
                body: KrpcBody::Reply(resp),
            }
            .encode()?;
            engine.packet(
                out.destination,
                KrpcMessage::decode(&wire)?,
                &mut routes,
                NOW,
            );
        }
        let stats = engine.snapshot(&routes);
        assert!(stats.nodes_now == 300 && !routes.knows(addr(8000)) && !routes.knows(addr(8001)));
        assert!(
            stats.queries_sent <= 4 && queue.is_empty(),
            "unbounded crawl on ready full table: sent={}",
            stats.queries_sent
        );
        Ok(())
    }
}
