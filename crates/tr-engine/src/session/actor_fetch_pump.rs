//! Concurrent HTTP pump: per-category quotas, shared TLS config, cooperative cancel.

use super::{FetchJob, HttpDone, HttpWork, Operation, SessionActor};
use crate::net::{http_caps::ResponseKind, tls::LazyTls};
use crate::session::{
    actor::Completion, actor::actor_network::HttpInFlight, mediators::WebseedTask,
};

#[path = "actor_fetch_tls.rs"]
mod actor_fetch_tls;

const MAX_TOTAL: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Category {
    Tracker,
    Webseed,
    Metainfo,
    Other,
}

impl Operation {
    pub(super) fn category(&self) -> Category {
        match self {
            Self::Tracker(_) => Category::Tracker,
            Self::Webseed(_) => Category::Webseed,
            Self::Metainfo(..) => Category::Metainfo,
            Self::GlobalIp(..) | Self::Port(..) | Self::Blocklist(_) => Category::Other,
        }
    }
}

impl HttpInFlight {
    fn slot(&mut self, category: Category) -> (&mut usize, usize) {
        match category {
            Category::Tracker => (&mut self.tracker, 8),
            Category::Webseed => (&mut self.webseed, 8),
            Category::Metainfo => (&mut self.metainfo, 4),
            Category::Other => (&mut self.other, 4),
        }
    }

    fn has_room(&mut self, category: Category) -> bool {
        let total = self.total < MAX_TOTAL;
        let (count, cap) = self.slot(category);
        total && *count < cap
    }

    fn enter(&mut self, category: Category) {
        self.total += 1;
        *self.slot(category).0 += 1;
    }

    fn leave(&mut self, category: Category) {
        self.total = self.total.saturating_sub(1);
        let count = self.slot(category).0;
        *count = count.saturating_sub(1);
    }
}

impl SessionActor {
    fn take_http_work(&mut self) -> Option<HttpWork> {
        let flight = &mut self.network.http_in_flight;
        let queued = self
            .work
            .http_queue
            .iter()
            .position(|w| flight.has_room(w.operation.category()));
        if let Some(work) = queued.and_then(|at| self.work.http_queue.remove(at)) {
            return Some(work);
        }
        flight
            .has_room(Category::Webseed)
            .then(|| self.next_webseed_work())
            .flatten()
    }

    pub(in crate::session::actor) fn pump_http(&mut self) {
        if self.work.closing {
            let _ = self.network.http_cancel.send(true);
            return;
        }
        let mut attempts = 0;
        while self.work.reserve().is_ok()
            && self.network.http_in_flight.total < MAX_TOTAL
            && attempts < MAX_TOTAL
        {
            let Some(HttpWork { operation, job }) = self.take_http_work() else {
                return;
            };
            attempts += 1;
            if !self.spawn_http(operation, job) {
                break;
            }
        }
    }

    pub(super) fn spawn_http(&mut self, mut operation: Operation, job: FetchJob) -> bool {
        let tls = match self.tls_state(&job) {
            Ok(state) => state,
            Err(error) => {
                operation.reject(error, self);
                return false;
            }
        };
        let handle = match self.work.reserve_handle() {
            Ok(handle) => handle,
            Err(error) => {
                operation.reject(error, self);
                return false;
            }
        };
        if let Operation::Tracker(tracker) = &mut operation {
            tracker.mark_sent();
        }
        let category = operation.category();
        let mut lease = (category == Category::Tracker)
            .then(|| self.network.http_in_flight.idle.checkout(&job))
            .flatten();
        let mut cancel = self.network.http_cancel.subscribe();
        let cooldown = self.network.http_in_flight.tls_cooldown.clone();
        let dns = self.network.dns.clone();
        let degraded = dns.is_degraded()
            || self
                .network
                .http_in_flight
                .idle
                .is_degraded(tokio::time::Instant::now());
        self.work.spawn_reserved(&handle, async move {
            let mut transferred = 0;
            let mut net = crate::net::telemetry::NetCounters::default();
            net.set_degraded_window(degraded);
            if let Some(lease) = &mut lease {
                lease.idle.set_degraded_window(degraded);
            }
            let mut lazy_tls = LazyTls {
                config: None,
                cooldown: Some(cooldown),
            };
            let webseed = match &operation {
                Operation::Webseed(task) => Some(task),
                Operation::Tracker(_)
                | Operation::GlobalIp(..)
                | Operation::Metainfo(..)
                | Operation::Port(..)
                | Operation::Blocklist(_) => None,
            };
            let kind = match &operation {
                Operation::Tracker(_) => ResponseKind::Announce,
                Operation::Blocklist(_) => ResponseKind::Blocklist,
                Operation::GlobalIp(..)
                | Operation::Metainfo(..)
                | Operation::Port(..)
                | Operation::Webseed(_) => ResponseKind::General,
            };
            let result = tokio::select! {
                biased;
                _ = cancel.wait_for(|stop| *stop) => {
                    transferred = webseed.map_or(0, WebseedTask::requested_bytes);
                    Err(crate::session::EngineHandleError::Closed.into())
                },
                result = job.run_op_lazy_dns(
                    &dns,
                    tls.as_ref(),
                    kind,
                    webseed,
                    &mut transferred,
                    (&mut lazy_tls, &mut net, lease.as_mut().map(|l| &mut l.idle)),
                ) => result,
            };
            if let Some(lease) = &mut lease {
                net.merge(&lease.idle.take_telemetry());
            }
            if let Operation::Webseed(task) = &mut operation {
                task.transferred = transferred;
            }
            Completion::Http(Box::new(HttpDone {
                category,
                operation,
                result,
                lazy_tls,
                lease,
                net,
            }))
        });
        self.network.http_in_flight.enter(category);
        true
    }

    pub(in crate::session::actor) fn next_webseed_work(&mut self) -> Option<HttpWork> {
        if self.inbox.state.blocks.used_bytes() >= self.wire_pool_ceiling() {
            return None;
        }
        let bandwidth = &self.inbox.state.bandwidth;
        let layouts = &self.network.layouts;
        let torrents = &self.inbox.state.torrents.torrents;
        self.work
            .webseeds
            .refresh(torrents, &mut self.network.active_webseeds);
        let mut task = self.work.webseeds.next_task(
            torrents,
            &self.network.active_webseeds,
            |id| {
                use crate::bandwidth::{Direction::Download, TorrentKey};
                let key = TorrentKey(id.0);
                let Some(entry) = layouts
                    .contains_key(&id)
                    .then(|| torrents.get(&id))
                    .flatten()
                else {
                    return false;
                };
                if entry.torrent.blocks.block_count() == 0 {
                    return false;
                }
                let block = u64::from(entry.torrent.blocks.block_size_at(0));
                if block == 0 || bandwidth.webseed_capacity(key, block, block) < block {
                    return false;
                }
                let Some(limit) = bandwidth.torrent(key) else {
                    return false;
                };
                let group = limit
                    .honors_session_limits
                    .then_some(limit.group.as_deref())
                    .flatten()
                    .and_then(|n| bandwidth.group(n));
                let g_lim = group.and_then(|g| g.limit(Download));
                let s_lim = (limit.honors_session_limits
                    && group.is_none_or(|g| g.honors_session_limits(Download)))
                .then_some(bandwidth.session.download)
                .flatten();
                [limit.limits.download, g_lim, s_lim]
                    .into_iter()
                    .flatten()
                    .min()
                    .is_none_or(|r| r > 0)
            },
            std::time::Instant::now(),
        )?;
        let key = crate::bandwidth::TorrentKey(task.torrent.0);
        let requested = task.blocks.iter().fold(0u64, |n, (_, block)| {
            n.saturating_add(u64::from(block.length))
        });
        let burst = task
            .blocks
            .iter()
            .map(|(_, block)| u64::from(block.length))
            .max()
            .unwrap_or(0);
        let capacity = self
            .inbox
            .state
            .bandwidth
            .webseed_capacity(key, requested, burst);
        if capacity == 0 {
            self.cancel_webseed(task);
            return None;
        }
        let allowed = self.work.webseeds.trim_task(&mut task, capacity);
        if allowed == 0 {
            self.cancel_webseed(task);
            return None;
        }
        let reservation = self
            .inbox
            .state
            .bandwidth
            .reserve_webseed_limited(key, allowed, burst);
        let reserved = reservation.bytes();
        self.work.webseeds.reserve_task(&task, reservation);
        if reserved < allowed {
            self.work.webseeds.trim_task(&mut task, reserved);
        }
        if task.blocks.is_empty() {
            self.cancel_webseed(task);
            return None;
        }
        match self.fetch_job(task.url.clone(), http::HeaderMap::new(), None) {
            Ok(job) => Some(HttpWork {
                operation: Operation::Webseed(task),
                job,
            }),
            Err(_error) => {
                self.cancel_webseed(task);
                None
            }
        }
    }

    pub(in crate::session::actor) fn finish_http(&mut self, done: HttpDone) {
        self.network.http_in_flight.leave(done.category);
        self.network.http_in_flight.idle.checkin(done.lease);
        let non_closed_err = matches!(
            &done.result,
            Err(error)
                if crate::session::EngineHandleError::from_engine_error(error)
                    != Some(crate::session::EngineHandleError::Closed)
        );
        let now = tokio::time::Instant::now();
        self.network
            .http_in_flight
            .idle
            .note_http_result(done.result.is_ok(), non_closed_err, now);
        let prev_degraded = self
            .network
            .discovery
            .announcer
            .net_counters()
            .degraded_window;
        self.network
            .discovery
            .announcer
            .net_counters()
            .merge(&done.net);
        let live_degraded =
            self.network.dns.is_degraded() || self.network.http_in_flight.idle.is_degraded(now);
        self.network
            .discovery
            .announcer
            .net_counters()
            .set_degraded_window(prev_degraded || live_degraded);
        let payload = done.net.webseed_payload_bytes;
        self.network.discovery.announcer.note_webseed_bytes(payload);
        self.record_lazy_tls(done.lazy_tls);
        self.apply_http_result(done.operation, done.result);
        self.pump_http();
    }
}
