//! Bounded HTTP/1.1 keep-alive pool.
//!
//! The pool is owned by the caller (one per HTTP client configuration) and never shared, so
//! idle connections are driven only while a request is in flight and probed before reuse.

use std::fmt;
use std::future::Future;
use std::io::{self, ErrorKind};
use std::pin::Pin;
use std::time::Duration;

use bytes::Bytes;
use http::header::CONNECTION;
use http::{HeaderMap, Request, Response, Version};
use http_body_util::Empty;
use hyper::body::Incoming;
use hyper::client::conn::http1::{self, Connection, SendRequest};
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::time::Instant;
use tr_codec::BoundedBody;

use super::dns::{DnsLookupKind, DnsSource};
use super::http_body::{CHUNK_LIMIT, collect_response, invalid_data, is_redirect};
use super::http_caps::ResponseKind;
use super::http_client::{HttpClient, build_request};
use super::ssrf::AllowedUrl;
use super::telemetry::NetCounters;
use crate::error::EngineError;

pub(super) trait HttpIo: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> HttpIo for T {}
pub(super) type Transport = Box<dyn HttpIo>;
type Driver = Pin<Box<Connection<TokioIo<Transport>, Empty<Bytes>>>>;

/// At most this many idle sockets are kept; the oldest is closed when the pool is full.
pub const MAX_IDLE: usize = 4;
/// Idle HTTP connections expire after 60s, shorter than typical server-side timeouts.
pub const HTTP_IDLE_TTL: Duration = Duration::from_secs(60);
/// Idle HTTPS connections stay warm slightly longer (90s) to avoid repeated TLS handshakes.
pub const HTTPS_IDLE_TTL: Duration = Duration::from_secs(90);

/// One established HTTP/1.1 connection and the future that drives it.
pub(super) struct Live {
    sender: SendRequest<Empty<Bytes>>,
    driver: Driver,
}

async fn drive<T>(
    driver: &mut Driver,
    work: impl Future<Output = Result<T, EngineError>>,
) -> Result<T, EngineError> {
    tokio::pin!(work);
    tokio::select! {
        biased;
        result = &mut work => result,
        driven = &mut *driver => {
            driven.map_err(invalid_data)?;
            work.await
        }
    }
}

impl Live {
    pub(super) async fn open(stream: Transport) -> Result<Self, EngineError> {
        let (sender, connection) = http1::Builder::new()
            .max_buf_size(CHUNK_LIMIT)
            .handshake(TokioIo::new(stream))
            .await
            .map_err(invalid_data)?;
        Ok(Self {
            sender,
            driver: Box::pin(connection),
        })
    }

    pub(super) async fn request<B, F, Fut>(
        &mut self,
        request: Request<Empty<Bytes>>,
        consume: F,
    ) -> Result<Response<B>, EngineError>
    where
        F: FnOnce(Response<Incoming>) -> Fut,
        Fut: Future<Output = Result<Response<B>, EngineError>>,
    {
        let Self { sender, driver } = self;
        drive(driver, async {
            sender.ready().await.map_err(invalid_data)?;
            let response = sender.send_request(request).await.map_err(invalid_data)?;
            consume(response).await
        })
        .await
    }

    async fn is_ready(&mut self) -> bool {
        let Self { sender, driver } = self;
        drive(driver, async { sender.ready().await.map_err(invalid_data) })
            .await
            .is_ok()
    }

    fn reusable<B>(&self, response: &Response<B>) -> bool {
        response.version() >= Version::HTTP_11
            && !is_redirect(response.status())
            && !self.sender.is_closed()
            && !response
                .headers()
                .get_all(CONNECTION)
                .iter()
                .filter_map(|value| value.to_str().ok())
                .any(|value| {
                    value
                        .split(',')
                        .any(|t| t.trim().eq_ignore_ascii_case("close"))
                })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolKey {
    https: bool,
    host: String,
    port: u16,
    redirected: bool,
}

impl PoolKey {
    /// Redirect hops are keyed separately because their dial checks differ from the first hop.
    pub fn of(url: &AllowedUrl, redirected: bool) -> Self {
        let url = url.as_url();
        Self {
            https: url.scheme == "https",
            host: url.host_wo_brackets.to_ascii_lowercase(),
            port: url.port,
            redirected,
        }
    }

    pub fn is_https(&self) -> bool {
        self.https
    }

    pub fn idle_ttl(&self) -> Duration {
        if self.https {
            HTTPS_IDLE_TTL
        } else {
            HTTP_IDLE_TTL
        }
    }
}

struct IdleConn {
    key: PoolKey,
    live: Live,
    last_used: Instant,
}

#[derive(Default)]
pub struct KeepAlive {
    idle: Vec<IdleConn>,
    counters: NetCounters,
}

impl fmt::Debug for KeepAlive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KeepAlive")
            .field("idle", &self.idle.len())
            .finish()
    }
}

impl KeepAlive {
    pub fn idle_len(&self) -> usize {
        self.idle.len()
    }

    pub fn take_telemetry(&mut self) -> NetCounters {
        self.counters.take_telemetry()
    }

    pub fn set_degraded_window(&mut self, degraded: bool) {
        self.counters.set_degraded_window(degraded);
    }

    pub fn evict(&mut self, now: Instant) {
        self.idle
            .retain(|entry| now.saturating_duration_since(entry.last_used) < entry.key.idle_ttl());
    }

    pub(crate) fn holds(&self, key: &PoolKey) -> bool {
        self.idle.iter().any(|entry| &entry.key == key)
    }

    fn take(&mut self, key: &PoolKey, now: Instant) -> Option<(Live, Duration)> {
        self.evict(now);
        let index = self.idle.iter().rposition(|entry| &entry.key == key)?;
        let entry = self.idle.remove(index);
        Some((entry.live, now.saturating_duration_since(entry.last_used)))
    }

    fn store(&mut self, key: PoolKey, live: Live) {
        self.store_at(key, live, Instant::now());
    }

    pub(super) fn store_at(&mut self, key: PoolKey, live: Live, now: Instant) {
        self.evict(now);
        while self.idle.len() >= MAX_IDLE {
            self.idle.remove(0);
        }
        self.idle.push(IdleConn {
            key,
            live,
            last_used: now,
        });
    }

    #[cfg(test)]
    pub(crate) async fn store_duplex_for_test(
        &mut self,
        key: PoolKey,
        stream: tokio::io::DuplexStream,
        now: Instant,
    ) -> Result<(), EngineError> {
        self.store_at(key, Live::open(Box::new(stream)).await?, now);
        Ok(())
    }
}

impl HttpClient<'_> {
    /// Like `get_kind`, reusing an idle connection to the same origin when one is still usable.
    /// The pool must only be used with clients that share TLS, proxy, bind and policy settings.
    /// If a reused connection fails before any response, the server had closed it: the request is
    /// repeated once on a new connection, within the same timeout.
    pub async fn get_keepalive(
        &self,
        dns: &mut DnsSource<'_>,
        idle: &mut KeepAlive,
        url: &AllowedUrl,
        headers: HeaderMap,
        redirected: bool,
        kind: ResponseKind,
    ) -> Result<Response<BoundedBody>, EngineError> {
        let work = async {
            let (hits, mut answered) = (idle.counters.http_pool_hits, false);
            let first = self
                .pooled(
                    dns,
                    idle,
                    url,
                    headers.clone(),
                    (redirected, kind),
                    |response| {
                        answered = true;
                        collect_response(response, kind)
                    },
                )
                .await;
            if first.is_ok() || answered || idle.counters.http_pool_hits == hits {
                return first;
            }
            idle.counters.pool_stale();
            let key = PoolKey::of(url, redirected);
            idle.idle.retain(|entry| entry.key != key);
            let retry = self
                .pooled(dns, idle, url, headers, (redirected, kind), |response| {
                    collect_response(response, kind)
                })
                .await;
            if retry.is_ok() {
                idle.counters.pool_retry_ok();
            }
            retry
        };
        tokio::time::timeout(self.timeout, work)
            .await
            .map_err(|error| io::Error::new(ErrorKind::TimedOut, error))?
    }

    async fn pooled<B, F, Fut>(
        &self,
        dns: &mut DnsSource<'_>,
        idle: &mut KeepAlive,
        url: &AllowedUrl,
        headers: HeaderMap,
        (redirected, kind): (bool, ResponseKind),
        consume: F,
    ) -> Result<Response<B>, EngineError>
    where
        F: FnOnce(Response<Incoming>) -> Fut,
        Fut: Future<Output = Result<Response<B>, EngineError>>,
    {
        let key = PoolKey::of(url, redirected);
        let request = build_request(url, headers, redirected)?;
        let mut reused = None;
        if let Some((mut live, idle_age)) = idle.take(&key, Instant::now()) {
            idle.counters.pool_idle_age(idle_age);
            if live.is_ready().await {
                reused = Some(live);
            } else {
                idle.counters.pool_stale();
            }
        }
        idle.counters.pool_for(key.is_https(), reused.is_some());
        let mut live = match reused {
            Some(live) => live,
            None => {
                let stream = self
                    .connect_dns(
                        dns,
                        url,
                        redirected,
                        DnsLookupKind::from(kind),
                        &mut idle.counters,
                    )
                    .await?;
                Live::open(stream).await?
            }
        };
        let response = live.request(request, consume).await?;
        if live.reusable(&response) {
            idle.store(key, live);
        }
        Ok(response)
    }
}

#[cfg(test)]
#[path = "http_pool_retry_tests.rs"]
mod retry_tests;
