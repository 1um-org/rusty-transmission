//! Outbound HTTP jobs return their DNS/process pool to the reactor.
use http::header::COOKIE;
use http::{HeaderMap, StatusCode};
use std::io;
use std::time::Duration;
use tr_codec::json::Value;

use crate::error::EngineError;
use crate::net::bind::BindAddresses;
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{CookieEntry, FetchOptions, fetch_kind};
use crate::net::ip_cache::IpQuery;
use crate::net::proxy::ProxyConfig;
use crate::net::ssrf::{AllowedUrl, SsrfPolicy};
use crate::net::tls::SharedTlsConfig;
use crate::net::{FamilyPolicy, IpFamily};
use crate::seams::{EnvMode, PrivacyProfile};
use crate::session::Reply;
use crate::session::cmd_torrent::AddRequest;
use crate::spawner::DnsProcPool;

use super::actor_commands::invalid;
use super::{SessionActor, busy};

#[path = "actor_fetch_pump.rs"]
mod actor_fetch_pump;
use crate::session::mediators::{WebseedTask, run_webseed_batch};

pub(super) struct HttpDone {
    category: actor_fetch_pump::Category,
    operation: Operation,
    result: Result<Vec<u8>, EngineError>,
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
                log::warn!("Tracker request failed");
                let message = error.to_string();
                return actor.tracker_failed_with_message(job, Some(&message));
            }
            Self::GlobalIp(port, query) => return actor.finish_ip(port, query, 0, &[]),
            Self::Webseed(task) => return actor.finish_webseed(task, Err(error)),
            Self::Metainfo(_, reply) | Self::Port(_, reply) | Self::Blocklist(reply) => reply,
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
    pub(super) kind: ResponseKind,
}
impl FetchJob {
    pub(super) async fn run_op(
        self,
        pool: &mut DnsProcPool,
        webseed: Option<&WebseedTask>,
    ) -> Result<Vec<u8>, EngineError> {
        self.run_op_tls(pool, None, ResponseKind::General, webseed)
            .await
    }

    pub(super) async fn run_op_tls(
        self,
        pool: &mut DnsProcPool,
        shared_tls: Option<&SharedTlsConfig>,
        kind: ResponseKind,
        webseed: Option<&WebseedTask>,
    ) -> Result<Vec<u8>, EngineError> {
        let proxy = ProxyConfig::from_settings(self.raw_proxy.as_deref(), &self.env)?;
        let url = AllowedUrl::parse(&self.url)?;
        let secure = url.as_url().scheme == "https"
            || proxy
                .as_ref()
                .is_some_and(|p| p.scheme() == crate::net::proxy::ProxyScheme::Https);
        let tls = match shared_tls {
            Some(tls) => Some(tls.clone()),
            None => secure
                .then(|| SharedTlsConfig::from_env(&self.env))
                .transpose()?,
        };
        let client = HttpClient {
            tls: tls.as_ref(),
            proxy: proxy.as_ref(),
            policy: &self.policy,
            bind: Some(self.bind),
            ipv6_enabled: self.ipv6,
            timeout: Duration::from_secs(if webseed.is_some() { 30 } else { 20 }),
        };
        if let Some(task) = webseed {
            let (c, p, n) = (&self.cookies, self.profile, self.now);
            return run_webseed_batch(&client, pool, task, c, p, n).await;
        }
        let response = fetch_kind(
            &client,
            pool,
            FetchOptions {
                url: &self.url,
                headers: self.headers,
                range: None,
                cookies: &self.cookies,
                profile: self.profile,
                now_unix: self.now,
            },
            kind,
        )
        .await?;
        if response.status() != StatusCode::OK {
            return Err(io::Error::other(response.status().to_string()).into());
        }
        Ok(response.into_body().into_vec())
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
    pub(super) fn next_webseed_work(&mut self) -> Option<HttpWork> {
        if self.inbox.state.blocks.used_bytes() >= self.wire_pool_ceiling() {
            return None;
        }
        let bandwidth = &self.inbox.state.bandwidth;
        let layouts = &self.network.layouts;
        let torrents = &self.inbox.state.torrents.torrents;
        self.work
            .webseeds
            .refresh(torrents, &mut self.network.active_webseeds);
        let task = self.work.webseeds.next_task(
            torrents,
            &self.network.active_webseeds,
            |id| {
                if !layouts.contains_key(&id) { return false; }
                let Some(limit) = bandwidth.torrent(crate::bandwidth::TorrentKey(id.0)) else { return true; };
                let group = limit.group.as_deref().and_then(|name| bandwidth.group(name));
                let group_limit = group.and_then(|g| g.limit(crate::bandwidth::Direction::Download));
                let session = (limit.honors_session_limits && group.is_none_or(|g| g.honors_session_limits(crate::bandwidth::Direction::Download))).then_some(bandwidth.session.download).flatten();
                [limit.limits.download, group_limit, session].into_iter().flatten().min().is_none_or(|rate| rate > 0)
            },
            std::time::Instant::now(),
        )?;
        match self.fetch_job(task.url.clone(), HeaderMap::new(), None) {
            Ok(job) => Some(HttpWork {
                operation: Operation::Webseed(task),
                job,
            }),
            Err(error) => {
                self.finish_webseed(task, Err(error));
                None
            }
        }
    }
    pub(super) fn update_blocklist(&mut self, reply: Reply<Value>) {
        let raw = &self.inbox.config.raw_settings;
        let url = raw
            .get("blocklist_url")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match self.network.discovery.blocklist_download_url(url) {
            Ok("") => _ = reply.send(Err(invalid("blocklist URL is empty"))),
            Ok(url) => self.http(
                Operation::Blocklist(reply),
                url.to_owned(),
                HeaderMap::new(),
                None,
            ),
            Err(error) => _ = reply.send(Err(error)),
        }
    }
    pub(super) fn port_test(&mut self, args: Value, reply: Reply<Value>) {
        if self.inbox.config.profile.is_strict() {
            return drop(reply.send(Err(EngineError::PrivacyBlocked(
                "port testing is disabled".into(),
            ))));
        }
        let disc = &self.network.discovery;
        let family = match args.get("ip_protocol").and_then(Value::as_str) {
            Some("ipv4") => Some(IpFamily::V4),
            Some("ipv6") if disc.policy.family_policy() == FamilyPolicy::DualStack => {
                Some(IpFamily::V6)
            }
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
        self.http(
            Operation::Port(family, reply),
            format!("https://portcheck.transmissionbt.com/{}", port.get()),
            HeaderMap::new(),
            family,
        );
    }
    pub(super) fn http(
        &mut self,
        operation: Operation,
        url: String,
        headers: HeaderMap,
        family: Option<IpFamily>,
    ) {
        let full =
            self.work.reserve().is_err() || self.work.http_queue.len() == super::WORK_CAPACITY;
        if full && let Operation::Tracker(job) = operation {
            return self.defer_tracker(job);
        }
        let mut job = match self
            .work
            .reserve()
            .and_then(|()| self.fetch_job(url, headers, family))
        {
            Ok(job) => job,
            Err(error) => return operation.reject(error, self),
        };
        job.kind = operation.response_kind();
        if matches!(operation, Operation::GlobalIp(..)) {
            job.cookies.clear();
        }
        if self.work.http_queue.len() == super::WORK_CAPACITY {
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
            J::Announce(j) => drop(ann.defer_announce(&j, now)),
            J::Scrape(j) => drop(ann.defer_scrape(&j, now)),
        }
    }

    fn apply_http_result(&mut self, operation: Operation, result: Result<Vec<u8>, EngineError>) {
        if let Operation::Webseed(task) = operation {
            return self.finish_webseed(task, result);
        }
        let bytes = match result {
            Ok(bytes) => bytes,
            Err(error) => return operation.reject(error, self),
        };
        match operation {
            Operation::Tracker(job) => self.tracker_http_result(job, bytes),
            Operation::GlobalIp(port, query) => self.finish_ip(port, query, 200, &bytes),
            Operation::Metainfo(request, reply) => {
                self.complete_add(request, reply, Some(Ok(bytes)))
            }
            Operation::Port(family, reply) => {
                let _ = reply.send(Ok(super::actor_view::port_result(family, &bytes)));
            }
            Operation::Blocklist(reply) => self.replace_blocklist(bytes, reply),
            Operation::Webseed(_) => {}
        }
    }
}
