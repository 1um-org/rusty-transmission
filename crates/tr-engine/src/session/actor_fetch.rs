//! Outbound HTTP jobs return their DNS/process pool to the reactor.
use http::{HeaderMap, header::COOKIE};
use tr_codec::json::Value;

use crate::error::EngineError;
use crate::net::tls::LazyTls;
use crate::net::{IpFamily, ip_cache::IpQuery};
use crate::session::mediators::WebseedTask;
use crate::session::{Reply, cmd_torrent::AddRequest};

use super::{SessionActor, actor_commands::invalid, busy};

#[path = "actor_fetch_idle.rs"]
mod actor_fetch_idle;
#[path = "actor_fetch_job.rs"]
mod actor_fetch_job;
#[path = "actor_fetch_pump.rs"]
mod actor_fetch_pump;
pub(super) use actor_fetch_idle::IdlePool;
pub(super) use actor_fetch_job::FetchJob;

pub(super) struct HttpDone {
    category: actor_fetch_pump::Category,
    operation: Operation,
    result: Result<Vec<u8>, EngineError>,
    lazy_tls: LazyTls,
    lease: Option<actor_fetch_idle::IdleLease>,
    net: crate::net::telemetry::NetCounters,
}

pub(super) struct HttpWork {
    pub(super) operation: Operation,
    pub(super) job: FetchJob,
}

pub(super) enum Operation {
    Tracker(super::actor_discovery::TrackerJob),
    GlobalIp(tr_codec::Port, IpQuery),
    Metainfo(AddRequest, Reply<Value>),
    Port(Option<IpFamily>, Reply<Value>),
    Blocklist(Reply<Value>),
    Webseed(WebseedTask),
}

impl Operation {
    fn reject(self, error: EngineError, actor: &mut SessionActor) {
        let reply = match self {
            Self::Tracker(job) => {
                if crate::session::EngineHandleError::from_engine_error(&error)
                    == Some(crate::session::EngineHandleError::Closed)
                {
                    // Only close cancels a request; `prepare_stopped` then releases the tier.
                    return;
                }
                if actor.is_degraded_window() {
                    let net = actor.network.discovery.announcer.net_counters();
                    net.set_degraded_window(true);
                    net.tracker_err();
                }
                let status = actor_fetch_job::status_code(&error);
                return actor.tracker_failed_http(job, &error, status);
            }
            Self::GlobalIp(port, query) => return actor.finish_ip(port, query, 0, &[]),
            Self::Webseed(task) => {
                let ann = &mut actor.network.discovery.announcer;
                ann.note_http(true, &Err(error));
                actor.note_webseed_backoff(&task);
                return actor.fail_webseed(task);
            }
            Self::Blocklist(reply) => {
                actor.work.blocklist_updates = actor.work.blocklist_updates.saturating_sub(1);
                reply
            }
            Self::Metainfo(_, reply) | Self::Port(_, reply) => reply,
        };
        let _ = reply.send(Err(error));
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn is_degraded_window(&mut self) -> bool {
        let now = tokio::time::Instant::now();
        self.network.dns.is_degraded()
            || self.network.http_in_flight.idle.is_degraded(now)
            || self
                .network
                .discovery
                .announcer
                .net_counters()
                .degraded_window
    }

    #[cfg(test)]
    pub(in crate::session::actor) fn set_degraded_window(&mut self, degraded: bool) {
        let now = tokio::time::Instant::now();
        self.network.dns.set_degraded(degraded);
        self.network.http_in_flight.idle.set_degraded(degraded, now);
        self.network
            .discovery
            .announcer
            .net_counters()
            .set_degraded_window(degraded);
    }

    pub(super) fn add_from_url(
        &mut self,
        request: AddRequest,
        url: String,
        cookies: Option<String>,
        reply: Reply<Value>,
    ) {
        let mut headers = HeaderMap::new();
        if let Some(cookies) = cookies.filter(|_| !self.inbox.config.profile.is_strict()) {
            let Ok(value) = cookies.parse() else {
                let _ = reply.send(Err(invalid("invalid cookie header")));
                return;
            };
            headers.insert(COOKIE, value);
        }
        self.http(Operation::Metainfo(request, reply), url, headers, None);
    }
    pub(super) fn update_blocklist(&mut self, reply: Reply<Value>) {
        if self.work.reloading_blocklist || self.work.blocklist_updates != 0 {
            let _ = reply.send(Err(busy("blocklist update is pending")));
            return;
        }
        let raw = &self.inbox.config.raw_settings;
        let url = raw
            .get("blocklist_url")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match self.network.discovery.blocklist_download_url(url) {
            Ok("") => _ = reply.send(Err(invalid("blocklist URL is empty"))),
            Ok(url) => {
                self.work.blocklist_updates += 1;
                self.http(
                    Operation::Blocklist(reply),
                    url.to_owned(),
                    HeaderMap::new(),
                    None,
                );
            }
            Err(error) => _ = reply.send(Err(error)),
        }
    }
    pub(super) fn port_test(&mut self, args: Value, reply: Reply<Value>) {
        if self.inbox.config.profile.is_strict() {
            let err = EngineError::PrivacyBlocked("port testing is disabled".into());
            return drop(reply.send(Err(err)));
        }
        let disc = &self.network.discovery;
        let family = match args.get("ip_protocol").and_then(Value::as_str) {
            Some("ipv4") if disc.policy.family_policy().allows(IpFamily::V4) => Some(IpFamily::V4),
            Some("ipv6") if disc.policy.family_policy().allows(IpFamily::V6) => Some(IpFamily::V6),
            None if args.get("ip_protocol").is_none() => None,
            _ => return drop(reply.send(Err(invalid("invalid or disabled IP protocol")))),
        };
        let Some(port) = disc
            .portmap
            .as_ref()
            .and_then(|m| m.advertised_port())
            .or(self.network.port)
        else {
            return drop(reply.send(Err(invalid("peer listener is disabled"))));
        };
        let url = format!("https://portcheck.transmissionbt.com/{}", port.get());
        let op = Operation::Port(family, reply);
        self.http(op, url, HeaderMap::new(), family);
    }
    pub(super) fn http(
        &mut self,
        operation: Operation,
        url: String,
        headers: HeaderMap,
        family: Option<IpFamily>,
    ) {
        let reserved = self.work.reserve();
        let queue_full = self.work.http_queue.len() == super::WORK_CAPACITY;
        let full = reserved.is_err() || queue_full;
        if full && let Operation::Tracker(job) = operation {
            return self.defer_tracker(job);
        }
        let mut job = match reserved.and_then(|()| self.fetch_job(url, headers, family)) {
            Ok(job) => job,
            Err(error) => {
                let ann = &mut self.network.discovery.announcer;
                ann.net_counters().ssrf_watch(&error);
                return operation.reject(error, self);
            }
        };
        if matches!(operation, Operation::GlobalIp(..)) {
            job.cookies.clear();
        }
        if queue_full {
            return operation.reject(busy("HTTP work queue is full"), self);
        }
        self.work.http_queue.push_back(HttpWork { operation, job });
        self.pump_http();
    }

    pub(in crate::session::actor) fn fail_webseed(&mut self, task: WebseedTask) {
        let (ms, now) = (
            i64::try_from(self.now_utp()).unwrap_or(i64::MAX),
            std::time::Instant::now(),
        );
        self.work.webseeds.finish_reserved_task(
            &task,
            false,
            Some(0),
            &mut self.inbox.state.bandwidth,
            ms,
            now,
        );
    }

    pub(super) fn cancel_webseed(&mut self, task: WebseedTask) {
        let ms = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let bw = &mut self.inbox.state.bandwidth;
        self.work
            .webseeds
            .cancel_task(&task, bw, ms, std::time::Instant::now());
    }

    pub(super) fn defer_tracker(&mut self, job: super::actor_discovery::TrackerJob) {
        use super::actor_discovery::TrackerJob as J;
        let now = self.inbox.seams.clock.now_unix();
        let ann = &mut self.network.discovery.announcer;
        match job {
            J::Announce(j, _) => drop(ann.defer_announce(&j, now)),
            J::Scrape(j, _) => drop(ann.defer_scrape(&j, now)),
        }
    }

    /// Counts a webseed backoff only when the scheduler will actually apply one.
    pub(super) fn note_webseed_backoff_if(&mut self, task: &WebseedTask, failed: bool) {
        if failed && self.work.webseeds.backoff_pending(task) {
            self.network.discovery.announcer.note_webseed_backoff();
        }
    }

    pub(super) fn note_webseed_backoff(&mut self, task: &WebseedTask) {
        self.note_webseed_backoff_if(task, true);
    }

    pub(in crate::session::actor) fn apply_http_result(
        &mut self,
        op: Operation,
        res: Result<Vec<u8>, EngineError>,
    ) {
        let ann = &mut self.network.discovery.announcer;
        ann.note_http(matches!(op, Operation::Webseed(_)), &res);
        if let Operation::Webseed(mut task) = op {
            self.note_webseed_backoff_if(&task, res.is_err());
            task.now_unix = Some(self.inbox.seams.clock.now_unix());
            return self.finish_webseed(task, res);
        }
        let bytes = match res {
            Ok(bytes) => bytes,
            Err(error) => return op.reject(error, self),
        };
        match op {
            Operation::Tracker(job) => self.tracker_http_result(job, bytes),
            Operation::GlobalIp(port, query) => self.finish_ip(port, query, 200, &bytes),
            Operation::Metainfo(req, reply) => self.complete_add(req, reply, Some(Ok(bytes))),
            Operation::Port(fam, reply) => {
                let _ = reply.send(Ok(super::actor_view::port_result(fam, &bytes)));
            }
            Operation::Blocklist(reply) => self.replace_blocklist(bytes, reply),
            Operation::Webseed(_) => {}
        }
    }
}

#[cfg(test)]
#[path = "actor_fetch_tests.rs"]
mod tests;
