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
        self.tracker_at(udp, ok, Some(latency_ms));
    }

    /// Like `tracker`; `None` records the outcome only (no network round trip happened).
    pub fn tracker_at(&mut self, udp: bool, ok: bool, latency_ms: Option<u64>) {
        if udp {
            pick(ok, &mut self.tracker_udp_ok, &mut self.tracker_udp_err);
        } else {
            pick(ok, &mut self.tracker_http_ok, &mut self.tracker_http_err);
        }
        if let Some(ms) = latency_ms {
            bump_bucket(&mut self.tracker_latency, ms);
        }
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

    /// Payload bytes actually transferred by a webseed batch (no framing).
    pub fn webseed_payload(&mut self, bytes: u64) {
        add(&mut self.webseed_bytes, bytes);
    }

    pub fn webseed_backoff(&mut self) {
        add(&mut self.webseed_backoffs, 1);
    }

    /// Folds one finished HTTP operation: SSRF blocks (counted here exactly once) and the webseed
    /// outcome. Payload bytes and backoffs are recorded by the scheduler, not guessed here.
    pub fn http_outcome(&mut self, webseed: bool, result: &Result<Vec<u8>, EngineError>) {
        if let Err(error) = result {
            self.net.ssrf_watch(error);
        }
        if webseed {
            self.webseed(result.is_ok(), 0);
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

    pub fn set_blocklist_rules(&mut self, n: usize) {
        self.blocklist_rules = Some(u64::try_from(n).unwrap_or(u64::MAX));
    }

    /// Adds the accumulated deltas into `out` and resets them.
    #[inline(never)]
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
        d.blocklist_rules = s.blocklist_rules.unwrap_or(d.blocklist_rules);
        add(&mut d.tracker_http_ok, s.tracker_http_ok);
        add(&mut d.tracker_http_err, s.tracker_http_err);
        add(&mut d.tracker_udp_ok, s.tracker_udp_ok);
        add(&mut d.tracker_udp_err, s.tracker_udp_err);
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
        let blocked = crate::net::telemetry::SsrfBlockReason::PrivateAddress.into_error();
        c.http_outcome(true, &Err(blocked));
        c.http_outcome(
            false,
            &Err(EngineError::PrivacyBlocked("IPv6 is disabled".into())),
        );
        c.net.dns(true, true);
        c.set_blocklist_rules(9);
        let mut t = Telemetry::default();
        c.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.tracker_http_ok, d.tracker_http_err), (1, 1));
        assert_eq!((d.tracker_udp_ok, d.tracker_udp_err), (1, 1));
        assert_eq!(d.tracker_latency_ms_buckets, [1, 1, 0, 1, 0, 1]);
        assert_eq!((d.pex_peers, d.lpd_peers), (2, 1));
        assert_eq!((d.webseed_ok, d.webseed_err), (2, 2));
        assert_eq!((d.webseed_backoffs, d.webseed_bytes), (1, 100));
        assert_eq!(t.network_privacy.ssrf_blocks_by_reason.get(5), Some(&1));
        assert_eq!(t.network_privacy.dns_hits, 1);
        assert_eq!((d.portmap_upnp_ok, d.portmap_upnp_err), (1, 1));
        assert_eq!((d.portmap_natpmp_ok, d.portmap_natpmp_err), (1, 1));
        assert_eq!(d.blocklist_rules, 9);
        assert_eq!(d.blocklist_hits, 1);
        assert_eq!((d.blocklist_reload_ok, d.blocklist_reload_err), (1, 1));
        c.drain_telemetry(&mut t);
        assert_eq!(t.discovery.tracker_http_ok, 1);
    }

    #[test]
    fn webseed_outcome_never_guesses_bytes_or_backoffs() {
        let mut c = DiscoveryCounters::default();
        // A framed batch (8-byte header + 16-byte block) must not be counted as payload.
        c.http_outcome(true, &Ok(vec![0; 24]));
        c.http_outcome(true, &Err(EngineError::PrivacyBlocked("x".into())));
        c.webseed_payload(16);
        c.webseed_payload(u64::MAX);
        let mut t = Telemetry::default();
        c.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.webseed_ok, d.webseed_err), (1, 1));
        assert_eq!((d.webseed_bytes, d.webseed_backoffs), (u64::MAX, 0));
        c.webseed_backoff();
        c.drain_telemetry(&mut t);
        assert_eq!(t.discovery.webseed_backoffs, 1);
    }
}
