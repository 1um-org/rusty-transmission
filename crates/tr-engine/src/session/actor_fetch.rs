//! Outbound HTTP jobs return their DNS/process pool to the reactor.

use std::io;
use std::time::Duration;

use http::header::COOKIE;
use http::{HeaderMap, StatusCode};
use tokio::sync::oneshot;
use tr_codec::json::Value;

use crate::error::EngineError;
use crate::net::bind::BindAddresses;
use crate::net::http_client::HttpClient;
use crate::net::http_fetch::{CookieEntry, FetchOptions, fetch};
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
use super::actor_view::IpRouteDone;
use super::{Completion, SessionActor, busy};

pub(super) struct HttpDone {
    pub(super) pool: DnsProcPool,
    operation: Operation,
    result: Result<Vec<u8>, EngineError>,
}

pub(super) struct HttpWork {
    operation: Operation,
    job: FetchJob,
}

pub(super) enum Operation {
    Tracker(super::actor_discovery::TrackerJob),
    GlobalIp(tr_codec::Port, IpQuery),
    Metainfo(AddRequest, Reply<Value>),
    Port(Option<IpFamily>, Reply<Value>),
    Blocklist(Reply<Value>),
}

impl Operation {
    fn reject(self, error: EngineError, actor: &mut SessionActor) {
        let reply = match self {
            Self::Tracker(job) => {
                log::warn!("Tracker request failed: {error}");
                return actor.tracker_failed(job);
            }
            Self::GlobalIp(port, query) => return actor.finish_ip(port, query, 0, &[]),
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
}

impl FetchJob {
    pub(super) async fn run(self, pool: &mut DnsProcPool) -> Result<Vec<u8>, EngineError> {
        let proxy = ProxyConfig::from_settings(self.raw_proxy.as_deref(), &self.env)?;
        let url = AllowedUrl::parse(&self.url)?;
        let secure = url.as_url().scheme == "https"
            || proxy
                .as_ref()
                .is_some_and(|p| p.scheme() == crate::net::proxy::ProxyScheme::Https);
        let tls = secure
            .then(|| SharedTlsConfig::from_env(&self.env))
            .transpose()?;
        let client = HttpClient {
            tls: tls.as_ref(),
            proxy: proxy.as_ref(),
            policy: &self.policy,
            bind: Some(self.bind),
            ipv6_enabled: self.ipv6,
            timeout: Duration::from_secs(20),
        };
        let response = fetch(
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
            match cookies.parse() {
                Ok(value) => {
                    headers.insert(COOKIE, value);
                }
                Err(_) => {
                    let _ = reply.send(Err(invalid("invalid cookie header")));
                    return;
                }
            }
        }
        self.http(Operation::Metainfo(request, reply), url, headers, None);
    }

    pub(super) fn update_blocklist(&mut self, reply: Reply<Value>) {
        let raw = &self.inbox.config.raw_settings;
        let url = raw
            .get("blocklist_url")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match self.network.discovery.blocklist_download_url(url) {
            Ok("") => {
                let _ = reply.send(Err(invalid("blocklist URL is empty")));
            }
            Ok(url) => self.http(
                Operation::Blocklist(reply),
                url.to_owned(),
                HeaderMap::new(),
                None,
            ),
            Err(error) => {
                let _ = reply.send(Err(error));
            }
        }
    }

    pub(super) fn port_test(&mut self, args: Value, reply: Reply<Value>) {
        if self.inbox.config.profile.is_strict() {
            let _ = reply.send(Err(EngineError::PrivacyBlocked(
                "port testing is disabled".into(),
            )));
            return;
        }
        let family = match args.get("ip_protocol").and_then(Value::as_str) {
            Some("ipv4") => Some(IpFamily::V4),
            Some("ipv6")
                if self.network.discovery.policy.family_policy() == FamilyPolicy::DualStack =>
            {
                Some(IpFamily::V6)
            }
            None if args.get("ip_protocol").is_none() => None,
            _ => {
                let _ = reply.send(Err(invalid("invalid or disabled IP protocol")));
                return;
            }
        };
        let Some(port) = self
            .network
            .discovery
            .portmap
            .as_ref()
            .and_then(|map| map.advertised_port())
            .or(self.network.port)
        else {
            let _ = reply.send(Err(invalid("peer listener is disabled")));
            return;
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
        let queued = self
            .work
            .reserve()
            .and_then(|()| self.fetch_job(url, headers, family));
        let mut job = match queued {
            Ok(job) => job,
            Err(error) => return operation.reject(error, self),
        };
        if matches!(operation, Operation::GlobalIp(..)) {
            job.cookies.clear();
        }
        if self.work.http_queue.len() == super::WORK_CAPACITY {
            return operation.reject(busy("HTTP work queue is full"), self);
        }
        self.work.http_queue.push_back(HttpWork { operation, job });
        self.pump_http();
    }

    pub(super) fn pump_http(&mut self) {
        if self.work.closing
            || !self.work.pending_adds.is_empty()
            || self.work.reserve().is_err()
            || self.work.dns.is_none()
        {
            return;
        }
        let Some(HttpWork { operation, job }) = self.work.http_queue.pop_front() else {
            return;
        };
        let Some(mut pool) = self.work.dns.take() else {
            return;
        };
        let (abort, aborted) = oneshot::channel();
        self.work.http_abort = Some(abort);
        if let Err(error) = self.work.spawn(async move {
            let result = tokio::select! {
                biased;
                _ = aborted => Err(crate::session::EngineHandleError::Closed.into()),
                result = job.run(&mut pool) => result,
            };
            Completion::Http(Box::new(HttpDone {
                pool,
                operation,
                result,
            }))
        }) {
            log::warn!("HTTP work could not start: {error}");
        }
    }

    pub(super) fn finish_http(&mut self, done: HttpDone) {
        self.work.dns = Some(done.pool);
        self.work.http_abort = None;
        self.apply_http_result(done.operation, done.result);
        self.pump_http();
    }

    fn apply_http_result(&mut self, operation: Operation, result: Result<Vec<u8>, EngineError>) {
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
        }
    }
}

impl SessionActor {
    pub(super) fn finish_ip_route(&mut self, done: IpRouteDone) {
        if self.network.port != Some(done.port) {
            return;
        }
        self.network.discovery.ip_cache = done.cache;
        for query in done.queries {
            self.http(
                super::actor_fetch::Operation::GlobalIp(done.port, query),
                query.url.into(),
                http::HeaderMap::new(),
                Some(query.family),
            );
        }
    }
}
