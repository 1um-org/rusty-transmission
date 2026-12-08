//! Outbound HTTP jobs return their DNS/process pool to the reactor.
use http::{HeaderMap, StatusCode, header::COOKIE};
use std::{io, time::Duration};
use tr_codec::json::Value;

use crate::error::EngineError;
use crate::net::http_fetch::{CookieEntry, FetchOptions, fetch_kind_lazy};
use crate::net::tls::{LazyTls, SharedTlsConfig};
use crate::net::{
    IpFamily, bind::BindAddresses, http_caps::ResponseKind, http_client::HttpClient,
    ip_cache::IpQuery, proxy::ProxyConfig, ssrf::SsrfPolicy,
};
use crate::seams::{EnvMode, PrivacyProfile};
use crate::session::mediators::{WebseedTask, run_webseed_batch_lazy};
use crate::session::{Reply, cmd_torrent::AddRequest};
use crate::spawner::DnsProcPool;

use super::{SessionActor, actor_commands::invalid, busy};

#[path = "actor_fetch_pump.rs"]
mod actor_fetch_pump;

pub(super) struct HttpDone {
    category: actor_fetch_pump::Category,
    operation: Operation,
    result: Result<Vec<u8>, EngineError>,
    lazy_tls: LazyTls,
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
        actor
            .network
            .discovery
            .announcer
            .net_counters()
            .ssrf_watch(&error);
        let reply = match self {
            Self::Tracker(job) => {
                log::warn!("Tracker request failed");
                let message = error.to_string();
                return actor.tracker_failed_with_message(job, Some(&message));
            }
            Self::GlobalIp(port, query) => return actor.finish_ip(port, query, 0, &[]),
            Self::Webseed(task) => return actor.fail_webseed(task),
            Self::Blocklist(reply) => {
                actor.work.blocklist_updates = actor.work.blocklist_updates.saturating_sub(1);
                reply
            }
            Self::Metainfo(_, reply) | Self::Port(_, reply) => reply,
        };
        let _ = reply.send(Err(error));
    }
}

pub(super) struct FetchJob {
    pub(super) url: String,
    pub(super) headers: HeaderMap,
    pub(super) cookies: Vec<CookieEntry>,
    pub(super) raw_proxy: Option<String>,
    pub(super) env: EnvMode,
    pub(super) policy: SsrfPolicy,
    pub(super) profile: PrivacyProfile,
    pub(super) bind: BindAddresses,
    pub(super) ipv6: bool,
    pub(super) now: i64,
}
impl FetchJob {
    #[cfg(test)]
    pub(super) async fn run_op(
        self,
        pool: &mut DnsProcPool,
        webseed: Option<&WebseedTask>,
    ) -> Result<Vec<u8>, EngineError> {
        let mut transferred = 0;
        self.run_op_tls(pool, None, ResponseKind::General, webseed, &mut transferred)
            .await
    }

    pub(super) async fn run_op_tls(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
    ) -> Result<Vec<u8>, EngineError> {
        let mut lazy_tls = LazyTls::default();
        let mut net = crate::net::telemetry::NetCounters::default();
        self.run_op_lazy(
            pool,
            shared_tls,
            kind,
            webseed,
            transferred,
            (&mut lazy_tls, &mut net),
        )
        .await
    }

    pub(super) async fn run_op_lazy(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
        transferred: &mut u64,
        (lazy_tls, net): (&mut LazyTls, &mut crate::net::telemetry::NetCounters),
    ) -> Result<Vec<u8>, EngineError> {
        let proxy = ProxyConfig::from_settings(self.raw_proxy.as_deref(), &self.env)?;
        let proxied = proxy.is_some();
        let client = HttpClient {
            tls: shared_tls,
            proxy: proxy.as_ref(),
            policy: &self.policy,
            bind: Some(self.bind),
            ipv6_enabled: self.ipv6,
            timeout: Duration::from_secs(if webseed.is_some() { 30 } else { 20 }),
        };
        let out = if let Some(task) = webseed {
            let ctx = (self.cookies.as_slice(), self.profile, self.now);
            let lazy = (&self.env, lazy_tls);
            run_webseed_batch_lazy(&client, pool, task, ctx, lazy, (transferred, net))
                .await
                .map(|(b, c)| {
                    *transferred = c;
                    b
                })
                .map_err(|e| {
                    *transferred = e.transferred;
                    e.error
                })
        } else {
            let opts = FetchOptions {
                url: &self.url,
                headers: self.headers,
                range: None,
                cookies: &self.cookies,
                profile: self.profile,
                now_unix: self.now,
            };
            match fetch_kind_lazy(&client, pool, opts, kind, &self.env, lazy_tls).await {
                Ok(r) if r.status() == StatusCode::OK => Ok(r.into_body().into_vec()),
                Ok(r) => Err(io::Error::other(r.status().to_string()).into()),
                Err(error) => Err(error),
            }
        };
        if proxied {
            net.proxy(out.is_ok());
        }
        out
    }
}

impl SessionActor {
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
            Err(error) => return operation.reject(error, self),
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

    pub(super) fn defer_tracker(&mut self, job: super::actor_discovery::TrackerJob) {
        use super::actor_discovery::TrackerJob as J;
        let now = self.inbox.seams.clock.now_unix();
        let ann = &mut self.network.discovery.announcer;
        match job {
            J::Announce(j, _) => drop(ann.defer_announce(&j, now)),
            J::Scrape(j, _) => drop(ann.defer_scrape(&j, now)),
        }
    }

    pub(in crate::session::actor) fn apply_http_result(
        &mut self,
        op: Operation,
        res: Result<Vec<u8>, EngineError>,
    ) {
        let ann = &mut self.network.discovery.announcer;
        ann.note_http(matches!(op, Operation::Webseed(_)), &res);
        if let Operation::Webseed(mut task) = op {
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
