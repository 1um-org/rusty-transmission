//! Idle tracker connections, lent to one HTTP job at a time.
//!
//! Jobs run concurrently, so they cannot share one `KeepAlive`. Each takes the connection to its
//! tracker along, if there is one, and hands it back when it completes.

use tokio::time::{Duration, Instant};

use super::FetchJob;
use crate::net::bind::BindAddresses;
use crate::net::http_pool::{KeepAlive, PoolKey};
use crate::net::ssrf::AllowedUrl;

/// As many as there can be concurrent tracker requests.
const MAX_IDLE: usize = 8;
/// Shorter than the usual server-side keep-alive timeout.
const IDLE_TTL: Duration = Duration::from_secs(60);

/// What a connection was opened with, besides its origin. After a settings change, connections
/// with the old values no longer match. It can hold proxy credentials, so it is never printed.
#[derive(PartialEq, Eq)]
struct Route {
    proxy: Option<String>,
    bind: BindAddresses,
    ipv6: bool,
    policy: String,
}

pub(in crate::session::actor) struct IdleLease {
    origin: PoolKey,
    route: Route,
    since: Instant,
    pub(super) idle: KeepAlive,
}

#[derive(Default)]
pub(in crate::session::actor) struct IdlePool(Vec<IdleLease>);

impl IdlePool {
    /// Lends the idle connection that fits `job`, or an empty lease to fill.
    pub(super) fn checkout(&mut self, job: &FetchJob) -> Option<IdleLease> {
        let now = Instant::now();
        self.evict(now);
        let origin = PoolKey::of(&AllowedUrl::parse(&job.url).ok()?, false);
        let route = Route {
            proxy: job.raw_proxy.clone(),
            bind: job.bind,
            ipv6: job.ipv6,
            policy: format!("{:?}", job.policy),
        };
        let fits = |held: &IdleLease| held.origin == origin && held.route == route;
        Some(match self.0.iter().rposition(fits) {
            Some(at) => self.0.remove(at),
            None => IdleLease {
                origin,
                route,
                since: now,
                idle: KeepAlive::default(),
            },
        })
    }

    /// Keeps a returned connection to the tracker itself. One to a redirect target is closed:
    /// the next request starts at the tracker again and could not find it.
    pub(super) fn checkin(&mut self, lease: Option<IdleLease>) {
        let Some(mut lease) = lease.filter(|lease| lease.idle.holds(&lease.origin)) else {
            return;
        };
        lease.since = Instant::now();
        if self.0.len() >= MAX_IDLE {
            self.0.remove(0);
        }
        self.0.push(lease);
    }

    /// Closes connections that have been idle for too long.
    pub(in crate::session::actor) fn evict(&mut self, now: Instant) {
        self.0
            .retain(|held| now.saturating_duration_since(held.since) < IDLE_TTL);
    }
}

#[cfg(test)]
#[path = "actor_fetch_idle_tests.rs"]
mod tests;
