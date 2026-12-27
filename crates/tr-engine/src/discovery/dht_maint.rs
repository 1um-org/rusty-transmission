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

    /// True when every family with routes holds a search for `hash`.
    pub fn start_lookup_gen(
        &mut self,
        hash: InfoHash,
        port: Port,
        g: u64,
        r: &Routing,
        now: i64,
    ) -> bool {
        if !self.is_eligible(hash, g) {
            return false;
        }
        let (mut routed, mut refused) = (false, false);
        for (f, v4) in [(IpFamily::V4, true), (IpFamily::V6, false)] {
            let nodes = r.table(f).closest(*hash.as_bytes(), now, 14);
            if !nodes.is_empty() {
                routed = true;
                refused |= !self.queries.start(hash, port, g, v4, now);
                self.queries
                    .add(hash, nodes.into_iter().map(|n| (n.id, n.addr)));
                self.queries.drive(hash, v4, now);
            }
        }
        routed && !refused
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
mod tests;
