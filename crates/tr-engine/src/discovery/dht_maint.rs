#![forbid(unsafe_code)]

//! DHT KRPC maintenance, peer lookups, cancellation, tokens, and telemetry snapshots.

use std::net::{IpAddr, SocketAddr};

use tr_codec::crypto::Sha1Hasher;
use tr_codec::{InfoHash, Port};

use super::dht_krpc::Krpc;
use super::dht_search::{InFlightKey, QueryKind, Request};
use super::dht_table::Routing;
use super::dht_telemetry::{DhtTelemetryDetail, DhtTelemetrySnapshot};
use crate::net::IpFamily;

impl Krpc {
    pub fn allows(&self, addr: SocketAddr) -> bool {
        addr.port() != 0
            && !addr.ip().is_unspecified()
            && !addr.ip().is_multicast()
            && match addr {
                SocketAddr::V4(a) => self.enabled.v4 && !a.ip().is_broadcast(),
                SocketAddr::V6(a) => self.enabled.v6 && a.ip().to_ipv4_mapped().is_none(),
            }
    }

    #[cfg(test)]
    pub fn probe(&mut self, addr: SocketAddr, now: i64) {
        self.probe_table(addr, false, false, now);
    }

    pub fn probe_for(&mut self, addr: SocketAddr, routing: &Routing, seed: bool, now: i64) {
        self.probe_table(addr, routing.family_ready(addr, now), seed, now);
    }

    fn probe_table(&mut self, addr: SocketAddr, ready: bool, seed: bool, now: i64) {
        if self.allows(addr)
            && !self.queries.has_in_flight(addr, InFlightKey::Probe)
            && self.maint.admit_probe(addr, now, seed)
            && self.maint.take_budget(addr, ready, now)
        {
            let kind = if seed || !ready {
                QueryKind::Bootstrap
            } else {
                QueryKind::Maint
            };
            self.queries.request(addr, Request::Probe(kind), None, now);
        }
    }

    #[cfg(test)]
    pub fn refresh(&mut self, addr: SocketAddr, now: i64) {
        self.refresh_table(addr, true, now);
    }

    pub fn refresh_for(&mut self, addr: SocketAddr, routing: &Routing, now: i64) {
        self.refresh_table(addr, routing.family_ready(addr, now), now);
    }

    fn refresh_table(&mut self, addr: SocketAddr, ready: bool, now: i64) {
        if self.allows(addr)
            && !self.queries.has_in_flight(addr, InFlightKey::Find)
            && self.maint.take_budget(addr, ready, now)
        {
            let kind = if ready {
                QueryKind::Maint
            } else {
                QueryKind::Bootstrap
            };
            self.queries.request(addr, Request::Find(kind), None, now);
        }
    }

    pub(super) fn request(&mut self, a: SocketAddr, req: Request, tok: Option<Vec<u8>>, now: i64) {
        if self.allows(a) {
            self.queries.request(a, req, tok, now);
        }
    }

    #[cfg(test)]
    pub fn start_lookup(&mut self, hash: InfoHash, port: Port, routing: &Routing, now: i64) {
        self.start_lookup_gen(hash, port, 0, routing, now);
    }

    pub fn start_lookup_gen(&mut self, hash: InfoHash, port: Port, g: u64, r: &Routing, now: i64) {
        if !self.is_eligible(hash, g) {
            return;
        }
        for (f, v4) in [(IpFamily::V4, true), (IpFamily::V6, false)] {
            let nodes = r.table(f).closest(*hash.as_bytes(), now, 14);
            if !nodes.is_empty() {
                self.queries.start(hash, port, g, v4, now);
                self.queries
                    .add(hash, nodes.into_iter().map(|n| (n.id, n.addr)));
                self.queries.drive(hash, v4, now);
            }
        }
    }

    pub fn cancel(&mut self, hash: InfoHash, max_gen: Option<u64>) {
        self.queries.cancel(hash, max_gen);
        self.storage.remove(hash);
    }

    pub fn suspend(&mut self) {
        self.queries.suspend();
    }

    pub fn purge_ineligible(&mut self) {
        let Some(ctrl) = self.ctrl.as_ref().map(|rx| rx.borrow().clone()) else {
            return;
        };
        for (h, g) in self
            .queries
            .searches
            .iter()
            .filter_map(|(&(h, _), s)| {
                (!ctrl.is_eligible(h, s.generation)).then_some((h, s.generation))
            })
            .collect::<Vec<_>>()
        {
            self.cancel(h, Some(g));
        }
    }

    pub(super) fn token(&self, addr: SocketAddr, period: i64) -> Vec<u8> {
        let mut d = Sha1Hasher::new();
        d.update(&self.secret);
        d.update(&period.to_be_bytes());
        match addr.ip() {
            IpAddr::V4(ip) => d.update(&ip.octets()),
            IpAddr::V6(ip) => d.update(&ip.octets()),
        }
        d.update(&addr.port().to_be_bytes());
        d.finalize().into_iter().take(8).collect()
    }

    pub fn tick(&mut self, now: i64, routing: &mut Routing) {
        self.purge_ineligible();
        for addr in self.queries.tick(now) {
            routing.missed(addr);
        }
    }

    pub fn expire_peers(&mut self, now: i64) {
        self.storage.expire(now);
        self.maint.expire(now);
    }

    pub fn snapshot(&self, r: &Routing) -> DhtTelemetrySnapshot {
        let nodes = r.table(IpFamily::V4).node_count() + r.table(IpFamily::V6).node_count();
        let s = self.queries.stats;
        DhtTelemetrySnapshot {
            nodes_now: u64::try_from(nodes).unwrap_or(u64::MAX),
            queries_sent: s.sent,
            queries_ok: s.ok,
            queries_timeout: s.timeout,
            rate_limit_drops: self.rate_limit_drops,
            peers_found: self.peers_found,
        }
    }

    pub fn detail_snapshot(&self, active: bool) -> DhtTelemetryDetail {
        let s = self.queries.stats;
        DhtTelemetryDetail {
            effective_running: active,
            stored_peers: u64::try_from(self.storage.len()).unwrap_or(u64::MAX),
            queries_by_kind: s.by_kind,
            krpc_errors: s.krpc_errors,
            send_drops: s.send_drops,
            inbound_queries: self.inbound_queries,
            inbound_rate_limit_drops: self.rate_limit_drops,
            outbound_queries: s.sent,
            outbound_timeouts: s.timeout,
            outbound_rate_limit_drops: s.outbound_rate_limit_drops,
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
    fn addr(p: u16) -> SocketAddr {
        SocketAddr::from((Ipv4Addr::LOCALHOST, p))
    }
    fn reply_msg(tid: Vec<u8>, id: [u8; 20], nodes: Vec<KrpcNode>) -> KrpcMessage {
        KrpcMessage {
            tid,
            body: KrpcBody::Reply(KrpcReply {
                id,
                nodes,
                ..Default::default()
            }),
        }
    }

    #[test]
    fn review_table_at_deployed_capacity() -> Result<(), Box<dyn std::error::Error>> {
        let (mut routes, mut first, mut n) = (Routing::new([0; 20], 300), [0u8; 20], 0u16);
        'fill: for depth in 0..14usize {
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
                    break 'fill;
                }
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
            let nodes = if matches!(msg.body, KrpcBody::Query(KrpcQuery::FindNode { .. })) {
                let (p, o) = if src == 8000 {
                    (8001, [247; 20])
                } else {
                    (8000, [245; 20])
                };
                vec![KrpcNode {
                    id: o,
                    addr: compact_addr(addr(p)),
                }]
            } else {
                assert!(matches!(msg.body, KrpcBody::Query(KrpcQuery::Ping(_))));
                Vec::new()
            };
            let wire = reply_msg(msg.tid, sender, nodes).encode()?;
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
            "sent={}",
            stats.queries_sent
        );
        for _ in 0..3 {
            routes.missed(addr(7001));
        }
        let mut cand = first;
        let [.., last] = &mut cand;
        *last = 250;
        engine.refresh_for(addr(7000), &routes, NOW + 1);
        let q = KrpcMessage::decode(&queue.try_recv()?.payload)?;
        let nodes = vec![KrpcNode {
            id: cand,
            addr: compact_addr(addr(8002)),
        }];
        engine.packet(
            addr(7000),
            reply_msg(q.tid, first, nodes),
            &mut routes,
            NOW + 1,
        );
        let p = KrpcMessage::decode(&queue.try_recv()?.payload)?;
        assert!(matches!(p.body, KrpcBody::Query(KrpcQuery::Ping(_))) && queue.is_empty());
        engine.packet(
            addr(8002),
            reply_msg(p.tid, cand, Vec::new()),
            &mut routes,
            NOW + 1,
        );
        assert!(routes.knows(addr(8002)) && queue.is_empty());
        Ok(())
    }
}
