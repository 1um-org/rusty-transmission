//! Plain (non-atomic) discovery counters owned by one discovery component and drained by the
//! session actor into `Telemetry`. Nothing here stores URLs, hostnames, or addresses.

use crate::error::EngineError;
use crate::net::telemetry::NetCounters;
use crate::stats::telemetry::{Telemetry, bump_bucket};

#[derive(Default, Clone)]
pub struct DiscoveryCounters {
    /// Network-privacy counters ride along so one drain covers both telemetry groups.
    pub net: NetCounters,
    tracker_http_ok: u64,
    tracker_http_err: u64,
    tracker_udp_ok: u64,
    tracker_udp_err: u64,
    tracker_latency: [u64; 6],
    dht_sent: u64,
    dht_ok: u64,
    dht_timeout: u64,
    dht_rate_drops: u64,
    dht_peers: u64,
    pex_peers: u64,
    lpd_peers: u64,
    webseed_ok: u64,
    webseed_err: u64,
    webseed_backoffs: u64,
    webseed_bytes: u64,
    upnp_ok: u64,
    upnp_err: u64,
    natpmp_ok: u64,
    natpmp_err: u64,
    blocklist_hits: u64,
    blocklist_reload_ok: u64,
    blocklist_reload_err: u64,
    dht_nodes: Option<u64>,
    blocklist_rules: Option<u64>,
}

fn add(slot: &mut u64, n: u64) {
    *slot = slot.saturating_add(n);
}

fn pick(ok: bool, good: &mut u64, bad: &mut u64) {
    add(if ok { good } else { bad }, 1);
}

impl DiscoveryCounters {
    /// Records one finished announce/scrape; latency is bucketed in milliseconds.
    pub fn tracker(&mut self, udp: bool, ok: bool, latency_ms: u64) {
        if udp {
            pick(ok, &mut self.tracker_udp_ok, &mut self.tracker_udp_err);
        } else {
            pick(ok, &mut self.tracker_http_ok, &mut self.tracker_http_err);
        }
        bump_bucket(&mut self.tracker_latency, latency_ms);
    }

    pub fn dht_query_sent(&mut self) {
        add(&mut self.dht_sent, 1);
    }

    pub fn dht_query_result(&mut self, ok: bool) {
        pick(ok, &mut self.dht_ok, &mut self.dht_timeout);
    }

    pub fn dht_rate_limit_drop(&mut self) {
        add(&mut self.dht_rate_drops, 1);
    }

    pub fn dht_peers_found(&mut self, n: usize) {
        add(&mut self.dht_peers, u64::try_from(n).unwrap_or(u64::MAX));
    }

    pub fn pex_peers(&mut self, n: usize) {
        add(&mut self.pex_peers, u64::try_from(n).unwrap_or(u64::MAX));
    }

    pub fn lpd_peers(&mut self, n: usize) {
        add(&mut self.lpd_peers, u64::try_from(n).unwrap_or(u64::MAX));
    }

    pub fn webseed(&mut self, ok: bool, bytes: u64) {
        pick(ok, &mut self.webseed_ok, &mut self.webseed_err);
        add(&mut self.webseed_bytes, bytes);
    }

    pub fn webseed_backoff(&mut self) {
        add(&mut self.webseed_backoffs, 1);
    }

    /// Folds one finished HTTP operation: SSRF blocks, plus webseed outcome and retry backoff.
    pub fn http_outcome(&mut self, webseed: bool, result: &Result<Vec<u8>, EngineError>) {
        if let Err(error) = result {
            self.net.ssrf_watch(error);
        }
        if webseed {
            self.webseed(
                result.is_ok(),
                result.as_ref().map_or(0, |b| b.len() as u64),
            );
            if result.is_err() {
                self.webseed_backoff();
            }
        }
    }

    pub fn portmap(&mut self, upnp: bool, ok: bool) {
        if upnp {
            pick(ok, &mut self.upnp_ok, &mut self.upnp_err);
        } else {
            pick(ok, &mut self.natpmp_ok, &mut self.natpmp_err);
        }
    }

    /// Bumped by callers of `Blocklist::is_blocked`, which itself stays counter-free.
    pub fn blocklist_hit(&mut self) {
        add(&mut self.blocklist_hits, 1);
    }

    pub fn blocklist_reload(&mut self, ok: bool) {
        pick(
            ok,
            &mut self.blocklist_reload_ok,
            &mut self.blocklist_reload_err,
        );
    }

    pub fn set_dht_nodes(&mut self, n: usize) {
        self.dht_nodes = Some(u64::try_from(n).unwrap_or(u64::MAX));
    }

    pub fn set_blocklist_rules(&mut self, n: usize) {
        self.blocklist_rules = Some(u64::try_from(n).unwrap_or(u64::MAX));
    }

    /// Adds the accumulated deltas into `out` and resets them.
    pub fn drain_telemetry(&mut self, out: &mut Telemetry) {
        let d = &mut out.discovery;
        let s = std::mem::take(self);
        let (n, p) = (&s.net, &mut out.network_privacy);
        add(&mut p.dns_hits, n.dns_hits);
        add(&mut p.dns_misses, n.dns_misses);
        add(&mut p.dns_err, n.dns_err);
        add(&mut p.http_pool_hits, n.http_pool_hits);
        add(&mut p.http_pool_misses, n.http_pool_misses);
        add(&mut p.http_pool_stale, n.http_pool_stale);
        add(&mut p.proxy_connect_ok, n.proxy_connect_ok);
        add(&mut p.proxy_connect_err, n.proxy_connect_err);
        add(
            &mut p.vpn_strict_rebind_rollbacks,
            n.vpn_strict_rebind_rollbacks,
        );
        add(&mut p.vpn_strict_setting_locks, n.vpn_strict_setting_locks);
        for (dst, src) in p
            .ssrf_blocks_by_reason
            .iter_mut()
            .zip(n.ssrf_blocks_by_reason)
        {
            add(dst, src);
        }
        d.dht_nodes_now = s.dht_nodes.unwrap_or(d.dht_nodes_now);
        d.blocklist_rules = s.blocklist_rules.unwrap_or(d.blocklist_rules);
        add(&mut d.tracker_http_ok, s.tracker_http_ok);
        add(&mut d.tracker_http_err, s.tracker_http_err);
        add(&mut d.tracker_udp_ok, s.tracker_udp_ok);
        add(&mut d.tracker_udp_err, s.tracker_udp_err);
        add(&mut d.dht_queries_sent, s.dht_sent);
        add(&mut d.dht_queries_ok, s.dht_ok);
        add(&mut d.dht_queries_timeout, s.dht_timeout);
        add(&mut d.dht_rate_limit_drops, s.dht_rate_drops);
        add(&mut d.dht_peers_found, s.dht_peers);
        add(&mut d.pex_peers, s.pex_peers);
        add(&mut d.lpd_peers, s.lpd_peers);
        add(&mut d.webseed_ok, s.webseed_ok);
        add(&mut d.webseed_err, s.webseed_err);
        add(&mut d.webseed_backoffs, s.webseed_backoffs);
        add(&mut d.webseed_bytes, s.webseed_bytes);
        add(&mut d.portmap_upnp_ok, s.upnp_ok);
        add(&mut d.portmap_upnp_err, s.upnp_err);
        add(&mut d.portmap_natpmp_ok, s.natpmp_ok);
        add(&mut d.portmap_natpmp_err, s.natpmp_err);
        add(&mut d.blocklist_hits, s.blocklist_hits);
        add(&mut d.blocklist_reload_ok, s.blocklist_reload_ok);
        add(&mut d.blocklist_reload_err, s.blocklist_reload_err);
        for (dst, src) in d
            .tracker_latency_ms_buckets
            .iter_mut()
            .zip(s.tracker_latency)
        {
            add(dst, src);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_drain_and_reset() {
        let mut c = DiscoveryCounters::default();
        c.tracker(false, true, 3);
        c.tracker(false, false, 900);
        c.tracker(true, true, 0);
        c.tracker(true, false, 40);
        c.dht_query_sent();
        c.dht_query_result(true);
        c.dht_query_result(false);
        c.dht_rate_limit_drop();
        c.dht_peers_found(5);
        c.pex_peers(2);
        c.lpd_peers(1);
        c.webseed(true, 100);
        c.webseed(false, 0);
        c.webseed_backoff();
        c.portmap(true, true);
        c.portmap(true, false);
        c.portmap(false, true);
        c.portmap(false, false);
        c.blocklist_hit();
        c.blocklist_reload(true);
        c.blocklist_reload(false);
        c.http_outcome(true, &Ok(vec![0; 4]));
        c.http_outcome(
            true,
            &Err(EngineError::PrivacyBlocked("private address".into())),
        );
        c.net.dns(true, true);
        c.set_dht_nodes(7);
        c.set_blocklist_rules(9);
        let mut t = Telemetry::default();
        c.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.tracker_http_ok, d.tracker_http_err), (1, 1));
        assert_eq!((d.tracker_udp_ok, d.tracker_udp_err), (1, 1));
        assert_eq!(d.tracker_latency_ms_buckets, [1, 1, 0, 1, 0, 1]);
        assert_eq!(
            (d.dht_queries_sent, d.dht_queries_ok, d.dht_queries_timeout),
            (1, 1, 1)
        );
        assert_eq!((d.dht_rate_limit_drops, d.dht_peers_found), (1, 5));
        assert_eq!((d.pex_peers, d.lpd_peers), (2, 1));
        assert_eq!((d.webseed_ok, d.webseed_err), (2, 2));
        assert_eq!((d.webseed_backoffs, d.webseed_bytes), (2, 104));
        assert_eq!(t.network_privacy.ssrf_blocks_by_reason[5], 1);
        assert_eq!(t.network_privacy.dns_hits, 1);
        assert_eq!((d.portmap_upnp_ok, d.portmap_upnp_err), (1, 1));
        assert_eq!((d.portmap_natpmp_ok, d.portmap_natpmp_err), (1, 1));
        assert_eq!((d.dht_nodes_now, d.blocklist_rules), (7, 9));
        assert_eq!(d.blocklist_hits, 1);
        assert_eq!((d.blocklist_reload_ok, d.blocklist_reload_err), (1, 1));
        c.drain_telemetry(&mut t);
        assert_eq!(t.discovery.tracker_http_ok, 1);
        assert_eq!(t.discovery.dht_nodes_now, 7);
    }
}
