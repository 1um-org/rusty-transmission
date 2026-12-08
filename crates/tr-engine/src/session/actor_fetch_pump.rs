//! Concurrent HTTP pump: per-category quotas, shared TLS config, cooperative cancel.

use crate::net::{http_caps::ResponseKind, tls::LazyTls};
use crate::session::actor::actor_network::HttpInFlight;
use crate::session::mediators::WebseedTask;
use crate::spawner::DnsProcPool;

use super::{FetchJob, HttpDone, HttpWork, Operation, SessionActor};
use crate::session::actor::Completion;

#[path = "actor_fetch_tls.rs"]
mod actor_fetch_tls;

const MAX_TOTAL: usize = 16;
const MAX_TRACKER: usize = 8;
const MAX_WEBSEED: usize = 8;
const MAX_METAINFO: usize = 4;
const MAX_OTHER: usize = 4;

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
            _ => Category::Other,
        }
    }
}

impl HttpInFlight {
    fn slot(&mut self, category: Category) -> (&mut usize, usize) {
        match category {
            Category::Tracker => (&mut self.tracker, MAX_TRACKER),
            Category::Webseed => (&mut self.webseed, MAX_WEBSEED),
            Category::Metainfo => (&mut self.metainfo, MAX_METAINFO),
            Category::Other => (&mut self.other, MAX_OTHER),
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

    fn spawn_http(&mut self, mut operation: Operation, job: FetchJob) -> bool {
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
        let category = operation.category();
        let mut cancel = self.network.http_cancel.subscribe();
        let cooldown = self.network.http_in_flight.tls_cooldown.clone();
        self.work.spawn_reserved(&handle, async move {
            let mut pool = DnsProcPool::new(2);
            let mut transferred = 0;
            let mut lazy_tls = LazyTls {
                config: None,
                cooldown: Some(cooldown),
            };
            let webseed = match &operation {
                Operation::Webseed(task) => Some(task),
                _ => None,
            };
            let kind = match &operation {
                Operation::Tracker(_) => ResponseKind::Announce,
                Operation::Blocklist(_) => ResponseKind::Blocklist,
                _ => ResponseKind::General,
            };
            let result = tokio::select! {
                biased;
                _ = cancel.wait_for(|stop| *stop) => {
                    transferred = webseed.map_or(0, WebseedTask::requested_bytes);
                    Err(crate::session::EngineHandleError::Closed.into())
                },
                result = job.run_op_lazy(
                    &mut pool,
                    tls.as_ref(),
                    kind,
                    webseed,
                    &mut transferred,
                    &mut lazy_tls,
                ) => result,
            };
            if let Operation::Webseed(task) = &mut operation {
                task.transferred = transferred;
            }
            Completion::Http(Box::new(HttpDone {
                category,
                operation,
                result,
                lazy_tls,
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
                if !layouts.contains_key(&id) {
                    return false;
                }
                let Some(entry) = torrents.get(&id) else {
                    return false;
                };
                if entry.torrent.blocks.block_count() == 0 {
                    return false;
                }
                let block = u64::from(entry.torrent.blocks.block_size_at(0));
                if block == 0
                    || bandwidth.webseed_capacity(crate::bandwidth::TorrentKey(id.0), block, block)
                        < block
                {
                    return false;
                }
                let Some(limit) = bandwidth.torrent(crate::bandwidth::TorrentKey(id.0)) else {
                    return false;
                };
                let group = limit
                    .honors_session_limits
                    .then_some(limit.group.as_deref())
                    .flatten()
                    .and_then(|name| bandwidth.group(name));
                let group_limit =
                    group.and_then(|g| g.limit(crate::bandwidth::Direction::Download));
                let session = (limit.honors_session_limits
                    && group.is_none_or(|g| {
                        g.honors_session_limits(crate::bandwidth::Direction::Download)
                    }))
                .then_some(bandwidth.session.download)
                .flatten();
                [limit.limits.download, group_limit, session]
                    .into_iter()
                    .flatten()
                    .min()
                    .is_none_or(|rate| rate > 0)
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

    pub(in crate::session::actor) fn fail_webseed(&mut self, task: WebseedTask) {
        let ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let bw = &mut self.inbox.state.bandwidth;
        self.work.webseeds.finish_reserved_task(
            &task,
            false,
            Some(0),
            bw,
            ms,
            std::time::Instant::now(),
        );
    }

    pub(super) fn cancel_webseed(&mut self, task: WebseedTask) {
        let ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let bw = &mut self.inbox.state.bandwidth;
        self.work
            .webseeds
            .cancel_task(&task, bw, ms, std::time::Instant::now());
    }

    pub(in crate::session::actor) fn finish_http(&mut self, done: HttpDone) {
        self.network.http_in_flight.leave(done.category);
        self.record_lazy_tls(done.lazy_tls);
        self.apply_http_result(done.operation, done.result);
        self.pump_http();
    }
}
