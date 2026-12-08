//! Plain (non-atomic) network-privacy counters. `net` may not import `stats`, so the owner copies
//! these into `Telemetry` after `take_telemetry`. No URLs, hosts, or addresses are retained.

use crate::error::EngineError;

/// Closed set of SSRF / privacy block reasons; the discriminant is the counter index.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SsrfBlockReason {
    LocalRpc = 0,
    RestrictedProxyHost,
    RedirectLimit,
    HttpsDowngrade,
    Nat64Local,
    PrivateAddress,
    NonRoutable,
    Other,
}

impl SsrfBlockReason {
    pub const COUNT: usize = 8;

    pub const fn index(self) -> usize {
        self as usize
    }

    /// Maps a `PrivacyBlocked` error to its reason; other errors are not SSRF blocks.
    pub fn classify(error: &EngineError) -> Option<Self> {
        let EngineError::PrivacyBlocked(msg) = error else {
            return None;
        };
        Some(if msg.contains("local RPC") {
            Self::LocalRpc
        } else if msg.contains("restricted host") {
            Self::RestrictedProxyHost
        } else if msg.contains("redirect limit") {
            Self::RedirectLimit
        } else if msg.contains("downgrade") {
            Self::HttpsDowngrade
        } else if msg.contains("NAT64") {
            Self::Nat64Local
        } else if msg.contains("private address") {
            Self::PrivateAddress
        } else if msg.contains("non-routable") {
            Self::NonRoutable
        } else {
            Self::Other
        })
    }
}

#[derive(Default, Clone)]
pub struct NetCounters {
    pub dns_hits: u64,
    pub dns_misses: u64,
    pub dns_err: u64,
    pub http_pool_hits: u64,
    pub http_pool_misses: u64,
    pub http_pool_stale: u64,
    pub proxy_connect_ok: u64,
    pub proxy_connect_err: u64,
    pub vpn_strict_rebind_rollbacks: u64,
    pub vpn_strict_setting_locks: u64,
    pub ssrf_blocks_by_reason: [u64; SsrfBlockReason::COUNT],
}

fn bump(slot: &mut u64) {
    *slot = slot.saturating_add(1);
}

impl NetCounters {
    /// `cached` is a TTL-cache answer; otherwise the lookup went to the resolver.
    pub fn dns(&mut self, cached: bool, ok: bool) {
        bump(match (ok, cached) {
            (false, _) => &mut self.dns_err,
            (true, true) => &mut self.dns_hits,
            (true, false) => &mut self.dns_misses,
        });
    }

    pub fn pool(&mut self, hit: bool) {
        bump(if hit {
            &mut self.http_pool_hits
        } else {
            &mut self.http_pool_misses
        });
    }

    pub fn pool_stale(&mut self) {
        bump(&mut self.http_pool_stale);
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
    pub fn ssrf_watch(&mut self, error: &EngineError) {
        if let Some(reason) = SsrfBlockReason::classify(error) {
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

    pub fn merge(&mut self, other: &Self) {
        let add = |a: &mut u64, b: u64| *a = a.saturating_add(b);
        add(&mut self.dns_hits, other.dns_hits);
        add(&mut self.dns_misses, other.dns_misses);
        add(&mut self.dns_err, other.dns_err);
        add(&mut self.http_pool_hits, other.http_pool_hits);
        add(&mut self.http_pool_misses, other.http_pool_misses);
        add(&mut self.http_pool_stale, other.http_pool_stale);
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_covers_all_eight_indices() {
        let msgs = [
            "fetch targets the local RPC service",
            "proxy fetch targets a restricted host",
            "redirect limit exceeded",
            "HTTPS redirect would downgrade to HTTP",
            "fetch targets an unsupported local NAT64 prefix",
            "fetch targets a private address",
            "fetch targets a non-routable local or multicast address",
            "IPv6 is disabled",
        ];
        let mut c = NetCounters::default();
        for msg in msgs {
            c.ssrf_watch(&EngineError::PrivacyBlocked(msg.into()));
        }
        assert_eq!(c.ssrf_blocks_by_reason, [1; 8]);
        assert!(SsrfBlockReason::classify(&EngineError::ConfigCorrupt).is_none());
        assert_eq!(SsrfBlockReason::Other.index(), 7);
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
    }
}
