//! Plain (non-atomic) discovery counters owned by one discovery component and drained by the
//! session actor into `Telemetry`. Nothing here stores URLs, hostnames, or addresses.

use crate::error::EngineError;
use crate::net::telemetry::NetCounters;
use crate::stats::telemetry::{Telemetry, bump_bucket};

/// Closed set of tracker outcome reasons; the discriminant is the telemetry array index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum TrackerOutcomeReason {
    Ok = 0,
    Dns = 1,
    Tcp = 2,
    Tls = 3,
    Timeout = 4,
    Http4xx = 5,
    Http5xx = 6,
    Reject = 7,
    Malformed = 8,
    Privacy = 9,
    Local = 10,
    UdpSend = 11,
}

impl TrackerOutcomeReason {
    pub const COUNT: usize = 12;

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn is_ok(self) -> bool {
        matches!(self, Self::Ok)
    }
}

/// Subdivides tracker latencies above 500 ms: `500ms_1s`, `1_3s`, `3_10s`, `gt10s`.
pub const fn gt500_bucket(ms: u64) -> Option<usize> {
    match ms {
        0..=500 => None,
        501..=1_000 => Some(0),
        1_001..=3_000 => Some(1),
        3_001..=10_000 => Some(2),
        _ => Some(3),
    }
}

#[derive(Default, Clone)]
pub struct DiscoveryCounters {
    /// Network-privacy counters ride along so one drain covers both telemetry groups.
    pub net: NetCounters,
    tracker_http_ok: u64,
    tracker_http_err: u64,
    tracker_udp_ok: u64,
    tracker_udp_err: u64,
    tracker_latency: [u64; 6],
    pub tracker_latency_ok_ms_buckets: [u64; 6],
    pub tracker_latency_timeout_ms_buckets: [u64; 6],
    pub udp_connect_coalesced: u64,
    tracker_outcomes_by_reason: [u64; TrackerOutcomeReason::COUNT],
    tracker_udp_outcomes_by_reason: [u64; TrackerOutcomeReason::COUNT],
    tracker_latency_gt500: [u64; 4],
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

fn add_slice(dst: &mut [u64], src: &[u64]) {
    for (d, s) in dst.iter_mut().zip(src) {
        add(d, *s);
    }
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
        use TrackerOutcomeReason as R;
        self.tracker_outcome(udp, if ok { R::Ok } else { R::Local }, latency_ms);
    }

    /// Records one finished announce/scrape with its bounded outcome reason and optional latency.
    pub fn tracker_outcome(
        &mut self,
        udp: bool,
        reason: TrackerOutcomeReason,
        latency_ms: Option<u64>,
    ) {
        let (good, bad) = if udp {
            (&mut self.tracker_udp_ok, &mut self.tracker_udp_err)
        } else {
            (&mut self.tracker_http_ok, &mut self.tracker_http_err)
        };
        pick(reason.is_ok(), good, bad);
        if let Some(slot) = self.tracker_outcomes_by_reason.get_mut(reason.index()) {
            add(slot, 1);
        }
        if udp && let Some(slot) = self.tracker_udp_outcomes_by_reason.get_mut(reason.index()) {
            add(slot, 1);
        }
        if let Some(ms) = latency_ms {
            bump_bucket(&mut self.tracker_latency, ms);
            match reason {
                TrackerOutcomeReason::Ok => {
                    bump_bucket(&mut self.tracker_latency_ok_ms_buckets, ms);
                }
                TrackerOutcomeReason::Timeout => {
                    bump_bucket(&mut self.tracker_latency_timeout_ms_buckets, ms);
                }
                _ => {}
            }
            if let Some(slot) = gt500_bucket(ms).and_then(|i| self.tracker_latency_gt500.get_mut(i))
            {
                add(slot, 1);
            }
        }
    }

    pub fn note_udp_connect_coalesced(&mut self, count: u64) {
        add(&mut self.udp_connect_coalesced, count);
    }

    pub const fn tracker_latency_ok_ms_buckets(&self) -> &[u64; 6] {
        &self.tracker_latency_ok_ms_buckets
    }

    pub const fn tracker_latency_timeout_ms_buckets(&self) -> &[u64; 6] {
        &self.tracker_latency_timeout_ms_buckets
    }

    pub const fn udp_connect_coalesced(&self) -> u64 {
        self.udp_connect_coalesced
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
        let s = std::mem::take(self);
        let (n, p, d) = (&s.net, &mut out.network_privacy, &mut out.discovery);
        let vpn = &mut p.vpn_strict_rebind_rollbacks;
        for (dst, val) in [
            (&mut p.dns_hits, n.dns_hits),
            (&mut p.dns_misses, n.dns_misses),
            (&mut p.dns_err, n.dns_err),
            (&mut p.dns_neg_hits, n.dns_neg_hits),
            (&mut p.dns_err_degraded, n.dns_err_degraded),
            (&mut p.tracker_err_degraded, n.tracker_err_degraded),
            (&mut p.http_pool_hits, n.http_pool_hits),
            (&mut p.http_pool_misses, n.http_pool_misses),
            (&mut p.http_pool_stale, n.http_pool_stale),
            (&mut p.http_pool_retry_ok, n.http_pool_retry_ok),
            (&mut p.http_pool_https_hits, n.http_pool_https_hits),
            (&mut p.http_pool_https_misses, n.http_pool_https_misses),
            (&mut p.proxy_connect_ok, n.proxy_connect_ok),
            (&mut p.proxy_connect_err, n.proxy_connect_err),
            (vpn, n.vpn_strict_rebind_rollbacks),
            (&mut p.vpn_strict_setting_locks, n.vpn_strict_setting_locks),
            (&mut d.tracker_http_ok, s.tracker_http_ok),
            (&mut d.tracker_http_err, s.tracker_http_err),
            (&mut d.tracker_udp_ok, s.tracker_udp_ok),
            (&mut d.tracker_udp_err, s.tracker_udp_err),
            (
                &mut d.tracker_udp_connect_coalesced,
                s.udp_connect_coalesced,
            ),
            (&mut d.pex_peers, s.pex_peers),
            (&mut d.lpd_peers, s.lpd_peers),
            (&mut d.webseed_ok, s.webseed_ok),
            (&mut d.webseed_err, s.webseed_err),
            (&mut d.webseed_backoffs, s.webseed_backoffs),
            (&mut d.webseed_bytes, s.webseed_bytes),
            (&mut d.portmap_upnp_ok, s.upnp_ok),
            (&mut d.portmap_upnp_err, s.upnp_err),
            (&mut d.portmap_natpmp_ok, s.natpmp_ok),
            (&mut d.portmap_natpmp_err, s.natpmp_err),
            (&mut d.blocklist_hits, s.blocklist_hits),
            (&mut d.blocklist_reload_ok, s.blocklist_reload_ok),
            (&mut d.blocklist_reload_err, s.blocklist_reload_err),
        ] {
            add(dst, val);
        }
        d.blocklist_rules = s.blocklist_rules.unwrap_or(d.blocklist_rules);
        add_slice(&mut p.ssrf_blocks_by_reason, &n.ssrf_blocks_by_reason);
        add_slice(
            &mut p.http_pool_idle_age_ms_buckets,
            &n.http_pool_idle_age_ms_buckets,
        );
        add_slice(&mut d.tracker_latency_ms_buckets, &s.tracker_latency);
        add_slice(
            &mut d.tracker_latency_ok_ms_buckets,
            &s.tracker_latency_ok_ms_buckets,
        );
        add_slice(
            &mut d.tracker_latency_timeout_ms_buckets,
            &s.tracker_latency_timeout_ms_buckets,
        );
        let out_reasons = &mut d.tracker_outcomes_by_reason;
        add_slice(out_reasons, &s.tracker_outcomes_by_reason);
        add_slice(
            &mut d.tracker_udp_outcomes_by_reason,
            &s.tracker_udp_outcomes_by_reason,
        );
        let out_gt = &mut d.tracker_latency_gt500_buckets;
        add_slice(out_gt, &s.tracker_latency_gt500);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_drain_and_reset() {
        let mut c = DiscoveryCounters::default();
        for (u, ok, ms) in [(false, true, 3), (false, false, 900)] {
            c.tracker(u, ok, ms);
        }
        for (u, ok, ms) in [(true, true, 0), (true, false, 40)] {
            c.tracker(u, ok, ms);
        }
        c.pex_peers(2);
        c.lpd_peers(1);
        c.webseed(true, 100);
        c.webseed(false, 0);
        c.webseed_backoff();
        for (u, ok) in [(true, true), (true, false), (false, true), (false, false)] {
            c.portmap(u, ok);
        }
        c.blocklist_hit();
        c.blocklist_reload(true);
        c.blocklist_reload(false);
        c.http_outcome(true, &Ok(vec![0; 4]));
        let blocked = crate::net::telemetry::SsrfBlockReason::PrivateAddress.into_error();
        c.http_outcome(true, &Err(blocked));
        let v6_off = EngineError::PrivacyBlocked("IPv6 is disabled".into());
        c.http_outcome(false, &Err(v6_off));
        c.net.dns(true, true);
        c.net.set_degraded_window(true);
        c.net.dns_neg_hit();
        c.net.dns(false, false);
        c.net.tracker_err();
        c.net.pool_for(true, true);
        c.net.pool_for(true, false);
        c.net.pool_retry_ok();
        c.net.pool_idle_age(std::time::Duration::from_millis(2_000));
        c.set_blocklist_rules(9);
        c.tracker_outcome(true, TrackerOutcomeReason::Ok, Some(15));
        c.tracker_outcome(true, TrackerOutcomeReason::Timeout, Some(3_500));
        c.tracker_outcome(false, TrackerOutcomeReason::Http5xx, Some(200));
        c.note_udp_connect_coalesced(4);
        assert_eq!(c.tracker_latency_ok_ms_buckets(), &[1, 1, 1, 0, 0, 0]);
        assert_eq!(c.tracker_latency_timeout_ms_buckets(), &[0, 0, 0, 0, 0, 1]);
        assert_eq!(c.udp_connect_coalesced(), 4);
        let mut t = Telemetry::default();
        c.drain_telemetry(&mut t);
        let d = &t.discovery;
        assert_eq!((d.tracker_http_ok, d.tracker_http_err), (1, 2));
        assert_eq!((d.tracker_udp_ok, d.tracker_udp_err), (2, 2));
        assert_eq!(d.tracker_udp_connect_coalesced, 4);
        assert_eq!(d.tracker_latency_ms_buckets, [1, 1, 1, 1, 1, 2]);
        assert_eq!(d.tracker_latency_ok_ms_buckets, [1, 1, 1, 0, 0, 0]);
        assert_eq!(d.tracker_latency_timeout_ms_buckets, [0, 0, 0, 0, 0, 1]);
        assert_eq!(
            d.tracker_outcomes_by_reason,
            [3, 0, 0, 0, 1, 0, 1, 0, 0, 0, 2, 0]
        );
        assert_eq!(d.tracker_latency_gt500_buckets, [1, 0, 1, 0]);
        assert_eq!((d.pex_peers, d.lpd_peers), (2, 1));
        assert_eq!((d.webseed_ok, d.webseed_err), (2, 2));
        assert_eq!((d.webseed_backoffs, d.webseed_bytes), (1, 100));
        assert_eq!(t.network_privacy.ssrf_blocks_by_reason.get(5), Some(&1));
        assert_eq!(t.network_privacy.dns_hits, 1);
        assert_eq!(
            (
                t.network_privacy.dns_neg_hits,
                t.network_privacy.dns_err_degraded,
                t.network_privacy.tracker_err_degraded,
                t.network_privacy.http_pool_retry_ok,
                t.network_privacy.http_pool_https_hits,
                t.network_privacy.http_pool_https_misses,
            ),
            (1, 1, 1, 1, 1, 1)
        );
        assert_eq!(
            t.network_privacy.http_pool_idle_age_ms_buckets,
            [0, 1, 0, 0, 0, 0]
        );
        assert_eq!((d.portmap_upnp_ok, d.portmap_upnp_err), (1, 1));
        assert_eq!((d.portmap_natpmp_ok, d.portmap_natpmp_err), (1, 1));
        assert_eq!((d.blocklist_rules, d.blocklist_hits), (9, 1));
        assert_eq!((d.blocklist_reload_ok, d.blocklist_reload_err), (1, 1));
        c.drain_telemetry(&mut t);
        assert_eq!(t.discovery.tracker_http_ok, 1);
    }
}
