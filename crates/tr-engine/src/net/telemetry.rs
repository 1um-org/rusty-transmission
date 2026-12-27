//! Plain (non-atomic) network-privacy counters. `net` may not import `stats`, so the owner copies
//! these into `Telemetry` after `take_telemetry`. No URLs, hosts, or addresses are retained.

use std::time::Duration;

use crate::error::EngineError;

/// Closed set of SSRF block reasons; the discriminant is the counter index. Schema slot 7 is
/// reserved and never produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SsrfBlockReason {
    LocalRpc = 0,
    RestrictedProxyHost,
    RedirectLimit,
    HttpsDowngrade,
    Nat64Local,
    PrivateAddress,
    NonRoutable,
}

impl SsrfBlockReason {
    pub const COUNT: usize = 8;
    pub const ALL: [Self; 7] = [
        Self::LocalRpc,
        Self::RestrictedProxyHost,
        Self::RedirectLimit,
        Self::HttpsDowngrade,
        Self::Nat64Local,
        Self::PrivateAddress,
        Self::NonRoutable,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The canonical message; the only text `from_error` accepts.
    pub const fn message(self) -> &'static str {
        match self {
            Self::LocalRpc => "fetch targets the local RPC service",
            Self::RestrictedProxyHost => "proxy fetch targets a restricted host",
            Self::RedirectLimit => "redirect limit exceeded",
            Self::HttpsDowngrade => "HTTPS redirect would downgrade to HTTP",
            Self::Nat64Local => "fetch targets an unsupported local NAT64 prefix",
            Self::PrivateAddress => "fetch targets a private address",
            Self::NonRoutable => "fetch targets a non-routable local or multicast address",
        }
    }

    /// The error SSRF decision sites return for this reason.
    pub fn into_error(self) -> EngineError {
        EngineError::PrivacyBlocked(self.message().into())
    }

    /// Exact-match inverse of `into_error`; unrelated `PrivacyBlocked` errors yield `None`.
    pub fn from_error(error: &EngineError) -> Option<Self> {
        let EngineError::PrivacyBlocked(msg) = error else {
            return None;
        };
        Self::ALL.into_iter().find(|r| r.message() == msg)
    }
}

/// Maps an idle HTTP connection age in milliseconds to one of six buckets:
/// `<=1s`, `<=5s`, `<=15s`, `<=30s`, `<=60s`, `>60s`.
pub const fn idle_age_bucket_ms(ms: u64) -> usize {
    match ms {
        0..=1_000 => 0,
        1_001..=5_000 => 1,
        5_001..=15_000 => 2,
        15_001..=30_000 => 3,
        30_001..=60_000 => 4,
        _ => 5,
    }
}

#[derive(Default, Clone)]
pub struct NetCounters {
    pub dns_hits: u64,
    pub dns_misses: u64,
    pub dns_err: u64,
    pub dns_neg_hits: u64,
    pub dns_err_degraded: u64,
    pub http_pool_hits: u64,
    pub http_pool_misses: u64,
    pub http_pool_stale: u64,
    pub http_pool_retry_ok: u64,
    pub http_pool_https_hits: u64,
    pub http_pool_https_misses: u64,
    pub http_pool_idle_age_ms_buckets: [u64; 6],
    pub proxy_connect_ok: u64,
    pub proxy_connect_err: u64,
    pub vpn_strict_rebind_rollbacks: u64,
    pub vpn_strict_setting_locks: u64,
    pub ssrf_blocks_by_reason: [u64; SsrfBlockReason::COUNT],
    pub tracker_err_degraded: u64,
    pub degraded_window: bool,
    /// Payload of one webseed batch's completed blocks. Read per batch, so `merge` skips it.
    pub webseed_payload_bytes: u64,
}

fn bump(slot: &mut u64) {
    *slot = slot.saturating_add(1);
}

impl NetCounters {
    pub fn set_degraded_window(&mut self, degraded: bool) {
        self.degraded_window = degraded;
    }

    /// `cached` is a TTL-cache answer; otherwise the lookup went to the resolver.
    pub fn dns(&mut self, cached: bool, ok: bool) {
        match (ok, cached) {
            (false, _) => {
                bump(&mut self.dns_err);
                if self.degraded_window {
                    bump(&mut self.dns_err_degraded);
                }
            }
            (true, true) => bump(&mut self.dns_hits),
            (true, false) => bump(&mut self.dns_misses),
        }
    }

    pub fn dns_neg_hit(&mut self) {
        bump(&mut self.dns_neg_hits);
    }

    pub fn pool(&mut self, hit: bool) {
        self.pool_for(false, hit);
    }

    pub fn pool_for(&mut self, https: bool, hit: bool) {
        if hit {
            bump(&mut self.http_pool_hits);
            if https {
                bump(&mut self.http_pool_https_hits);
            }
        } else {
            bump(&mut self.http_pool_misses);
            if https {
                bump(&mut self.http_pool_https_misses);
            }
        }
    }

    pub fn pool_idle_age(&mut self, age: Duration) {
        let ms = u64::try_from(age.as_millis()).unwrap_or(u64::MAX);
        if let Some(slot) = self
            .http_pool_idle_age_ms_buckets
            .get_mut(idle_age_bucket_ms(ms))
        {
            bump(slot);
        }
    }

    pub fn pool_retry_ok(&mut self) {
        bump(&mut self.http_pool_retry_ok);
    }

    pub fn pool_stale(&mut self) {
        bump(&mut self.http_pool_stale);
    }

    pub fn tracker_err(&mut self) {
        if self.degraded_window {
            bump(&mut self.tracker_err_degraded);
        }
    }

    pub fn proxy(&mut self, ok: bool) {
        bump(if ok {
            &mut self.proxy_connect_ok
        } else {
            &mut self.proxy_connect_err
        });
    }

    pub fn ssrf_block(&mut self, reason: SsrfBlockReason) {
        if let Some(slot) = self.ssrf_blocks_by_reason.get_mut(reason.index()) {
            bump(slot);
        }
    }

    /// Counts `error` if it is an SSRF block.
    #[inline(never)]
    pub fn ssrf_watch(&mut self, error: &EngineError) {
        if let Some(reason) = SsrfBlockReason::from_error(error) {
            self.ssrf_block(reason);
        }
    }

    pub fn vpn_rollback(&mut self) {
        bump(&mut self.vpn_strict_rebind_rollbacks);
    }

    /// Counts `error` if it is a locked-setting refusal under `VpnStrict`.
    pub fn vpn_setting_watch(&mut self, error: &EngineError) {
        if matches!(error, EngineError::PrivacyBlocked(m) if m.ends_with("is locked")) {
            bump(&mut self.vpn_strict_setting_locks);
        }
    }

    pub fn take_telemetry(&mut self) -> Self {
        std::mem::take(self)
    }

    #[inline(never)]
    pub fn merge(&mut self, other: &Self) {
        let add = |a: &mut u64, b: u64| *a = a.saturating_add(b);
        add(&mut self.dns_hits, other.dns_hits);
        add(&mut self.dns_misses, other.dns_misses);
        add(&mut self.dns_err, other.dns_err);
        add(&mut self.dns_neg_hits, other.dns_neg_hits);
        add(&mut self.dns_err_degraded, other.dns_err_degraded);
        add(&mut self.http_pool_hits, other.http_pool_hits);
        add(&mut self.http_pool_misses, other.http_pool_misses);
        add(&mut self.http_pool_stale, other.http_pool_stale);
        add(&mut self.http_pool_retry_ok, other.http_pool_retry_ok);
        add(&mut self.http_pool_https_hits, other.http_pool_https_hits);
        add(
            &mut self.http_pool_https_misses,
            other.http_pool_https_misses,
        );
        for (dst, src) in self
            .http_pool_idle_age_ms_buckets
            .iter_mut()
            .zip(other.http_pool_idle_age_ms_buckets)
        {
            add(dst, src);
        }
        add(&mut self.proxy_connect_ok, other.proxy_connect_ok);
        add(&mut self.proxy_connect_err, other.proxy_connect_err);
        add(
            &mut self.vpn_strict_rebind_rollbacks,
            other.vpn_strict_rebind_rollbacks,
        );
        add(
            &mut self.vpn_strict_setting_locks,
            other.vpn_strict_setting_locks,
        );
        for (dst, src) in self
            .ssrf_blocks_by_reason
            .iter_mut()
            .zip(other.ssrf_blocks_by_reason)
        {
            add(dst, src);
        }
        add(&mut self.tracker_err_degraded, other.tracker_err_degraded);
        self.degraded_window |= other.degraded_window;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_error_round_trips_and_ignores_other_privacy_blocks() {
        let mut c = NetCounters::default();
        for reason in SsrfBlockReason::ALL {
            assert_eq!(
                SsrfBlockReason::from_error(&reason.into_error()),
                Some(reason)
            );
            c.ssrf_watch(&reason.into_error());
        }
        for msg in [
            "IPv6 is disabled",
            "port testing is disabled",
            "setting is locked",
        ] {
            c.ssrf_watch(&EngineError::PrivacyBlocked(msg.into()));
        }
        assert_eq!(c.ssrf_blocks_by_reason, [1, 1, 1, 1, 1, 1, 1, 0]);
        assert!(SsrfBlockReason::from_error(&EngineError::ConfigCorrupt).is_none());
    }

    #[test]
    fn counters_take_and_reset() {
        let mut c = NetCounters::default();
        c.dns(true, true);
        c.dns(false, true);
        c.dns(false, false);
        c.pool(true);
        c.pool(false);
        c.pool_stale();
        c.proxy(true);
        c.proxy(false);
        c.vpn_rollback();
        c.vpn_setting_watch(&EngineError::PrivacyBlocked(
            "session setting x is locked".into(),
        ));
        c.vpn_setting_watch(&EngineError::PrivacyBlocked("other".into()));
        let t = c.take_telemetry();
        assert_eq!((t.dns_hits, t.dns_misses, t.dns_err), (1, 1, 1));
        assert_eq!(
            (t.http_pool_hits, t.http_pool_misses, t.http_pool_stale),
            (1, 1, 1)
        );
        assert_eq!((t.proxy_connect_ok, t.proxy_connect_err), (1, 1));
        assert_eq!(
            (t.vpn_strict_rebind_rollbacks, t.vpn_strict_setting_locks),
            (1, 1)
        );
        assert_eq!(c.dns_hits, 0);
        assert!(!c.degraded_window);
    }

    #[test]
    fn new_counters_merge_take_and_respect_degraded_window() {
        let mut a = NetCounters::default();
        a.set_degraded_window(true);
        a.dns(false, false);
        a.dns_neg_hit();
        a.tracker_err();
        a.pool_for(true, true);
        a.pool_for(true, false);
        a.pool_retry_ok();
        for ms in [0, 1_500, 10_000, 20_000, 45_000, 75_000] {
            a.pool_idle_age(Duration::from_millis(ms));
        }

        let mut b = NetCounters::default();
        b.dns(false, false);
        b.tracker_err();
        assert_eq!((b.dns_err_degraded, b.tracker_err_degraded), (0, 0));

        b.merge(&a);
        assert!(b.degraded_window);
        assert_eq!(
            (
                b.dns_err,
                b.dns_neg_hits,
                b.dns_err_degraded,
                b.tracker_err_degraded
            ),
            (2, 1, 1, 1)
        );
        assert_eq!(
            (
                b.http_pool_hits,
                b.http_pool_misses,
                b.http_pool_https_hits,
                b.http_pool_https_misses,
                b.http_pool_retry_ok
            ),
            (1, 1, 1, 1, 1)
        );
        assert_eq!(b.http_pool_idle_age_ms_buckets, [1, 1, 1, 1, 1, 1]);

        let drained = b.take_telemetry();
        assert!(drained.degraded_window);
        assert_eq!(drained.http_pool_idle_age_ms_buckets, [1, 1, 1, 1, 1, 1]);
        assert!(!b.degraded_window);
        assert_eq!(b.dns_err_degraded, 0);
        assert_eq!(b.http_pool_idle_age_ms_buckets, [0; 6]);
    }
}
