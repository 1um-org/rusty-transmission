//! Keep-alive request path on `HttpClient`.

use std::future::Future;
use std::io::{self, ErrorKind};

use http::{HeaderMap, Response};
use hyper::body::Incoming;
use tokio::time::Instant;
use tr_codec::BoundedBody;

use super::{KeepAlive, Live, PoolKey};
use crate::error::EngineError;
use crate::net::dns::{DnsLookupKind, DnsSource};
use crate::net::http_body::collect_response;
use crate::net::http_caps::ResponseKind;
use crate::net::http_client::{HttpClient, build_request};
use crate::net::ssrf::AllowedUrl;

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
