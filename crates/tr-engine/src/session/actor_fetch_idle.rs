//! Idle tracker connections, lent to one HTTP job at a time.
//!
//! Jobs run concurrently, so they cannot share one `KeepAlive`. Each takes the connection to its
//! tracker along, if there is one, and hands it back when it completes.

use tokio::time::{Duration, Instant};

use super::FetchJob;
use crate::net::bind::BindAddresses;
#[cfg(test)]
use crate::net::http_pool::HTTP_IDLE_TTL;
use crate::net::http_pool::{KeepAlive, PoolKey};
use crate::net::ssrf::AllowedUrl;

/// As many as there can be concurrent tracker requests.
const MAX_IDLE: usize = 8;
const ERROR_WINDOW: Duration = Duration::from_secs(30);
const DEGRADED_TTL: Duration = Duration::from_secs(30);
#[cfg(test)]
const IDLE_TTL: Duration = HTTP_IDLE_TTL;

#[derive(Default)]
struct DegradedWindow {
    window_start: Option<Instant>,
    ok_count: u32,
    err_count: u32,
    consecutive_err: u32,
    degraded_until: Option<Instant>,
}

impl DegradedWindow {
    fn is_degraded(&self, now: Instant) -> bool {
        self.degraded_until.is_some_and(|until| now < until)
    }

    #[cfg(test)]
    fn set_degraded(&mut self, degraded: bool, now: Instant) {
        if degraded {
            self.degraded_until = Some(now + DEGRADED_TTL);
        } else {
            *self = Self::default();
        }
    }

    fn note_http_result(&mut self, ok: bool, non_closed_err: bool, now: Instant) {
        if self
            .window_start
            .is_none_or(|start| now.saturating_duration_since(start) >= ERROR_WINDOW)
        {
            self.window_start = Some(now);
            self.ok_count = 0;
            self.err_count = 0;
        }
        if ok {
            self.ok_count = self.ok_count.saturating_add(1);
            self.consecutive_err = 0;
        } else if non_closed_err {
            self.err_count = self.err_count.saturating_add(1);
            self.consecutive_err = self.consecutive_err.saturating_add(1);
            let total = self.ok_count.saturating_add(self.err_count);
            if self.consecutive_err >= 3
                || (self.err_count >= 4 && self.err_count.saturating_mul(2) >= total)
            {
                self.degraded_until = Some(now + DEGRADED_TTL);
            }
        }
    }
}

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
pub(in crate::session::actor) struct IdlePool {
    pub(super) leases: Vec<IdleLease>,
    degraded: DegradedWindow,
}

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
        Some(match self.leases.iter().rposition(fits) {
            Some(at) => self.leases.remove(at),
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
        let now = Instant::now();
        self.evict(now);
        let Some(mut lease) = lease else {
            return;
        };
        lease.idle.evict(now);
        if !lease.idle.holds(&lease.origin) {
            return;
        }
        lease.since = now;
        if self.leases.len() >= MAX_IDLE {
            self.leases.remove(0);
        }
        self.leases.push(lease);
    }

    /// Closes connections that have been idle for too long (60s HTTP, 90s HTTPS).
    pub(in crate::session::actor) fn evict(&mut self, now: Instant) {
        self.leases.retain_mut(|held| {
            held.idle.evict(now);
            now.saturating_duration_since(held.since) < held.origin.idle_ttl()
                && held.idle.holds(&held.origin)
        });
    }

    pub(in crate::session::actor) fn note_http_result(
        &mut self,
        ok: bool,
        non_closed_err: bool,
        now: Instant,
    ) {
        self.degraded.note_http_result(ok, non_closed_err, now);
    }

    pub(in crate::session::actor) fn is_degraded(&self, now: Instant) -> bool {
        self.degraded.is_degraded(now)
    }

    #[cfg(test)]
    pub(in crate::session::actor) fn set_degraded(&mut self, degraded: bool, now: Instant) {
        self.degraded.set_degraded(degraded, now);
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.leases.len()
    }

    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.leases.is_empty()
    }
}

#[cfg(test)]
#[path = "actor_fetch_idle_tests.rs"]
mod tests;
