//! One HTTP/1.1 exchange over a checked, pinned connection.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::header::HOST;
use http::{HeaderMap, Request, Response};
use http_body_util::Empty;
use tr_codec::BoundedBody;

use super::FamilyPolicy;
use super::bind::{BindAddresses, connect_tcp};
use super::dns::{check_socket_addr, resolve};
#[cfg(test)]
pub(super) use super::http_body::append_body;
pub(super) use super::http_body::is_redirect;
use super::http_body::{collect_response, invalid_data};
use super::http_caps::ResponseKind;
use super::http_pool::Live;
pub(super) use super::http_pool::Transport;
use super::proxy::{ProxyConfig, ProxyScheme};
use super::ssrf::{AllowedUrl, SsrfPolicy, sanitize_fetch_headers};
use super::tls::SharedTlsConfig;
use crate::error::EngineError;
use crate::spawner::DnsProcPool;

pub struct HttpClient<'a> {
    pub tls: Option<&'a SharedTlsConfig>,
    pub proxy: Option<&'a ProxyConfig>,
    pub policy: &'a SsrfPolicy,
    pub bind: Option<BindAddresses>,
    pub ipv6_enabled: bool,
    pub timeout: Duration,
}

impl HttpClient<'_> {
    pub async fn get(
        &self,
        pool: &mut DnsProcPool,
        url: &AllowedUrl,
        headers: HeaderMap,
        redirected: bool,
    ) -> Result<Response<BoundedBody>, EngineError> {
        self.get_kind(pool, url, headers, redirected, ResponseKind::General)
            .await
    }

    /// Like `get`, with the body capped for the kind of response expected.
    pub async fn get_kind(
        &self,
        pool: &mut DnsProcPool,
        url: &AllowedUrl,
        headers: HeaderMap,
        redirected: bool,
        kind: ResponseKind,
    ) -> Result<Response<BoundedBody>, EngineError> {
        tokio::time::timeout(self.timeout, async {
            let request = build_request(url, headers, redirected)?;
            let stream = self.connect(pool, url, redirected).await?;
            exchange(stream, request, kind).await
        })
        .await
        .map_err(|error| io::Error::new(ErrorKind::TimedOut, error))?
    }

    pub(super) async fn connect(
        &self,
        pool: &mut DnsProcPool,
        url: &AllowedUrl,
        redirected: bool,
    ) -> Result<Transport, EngineError> {
        if let Some(address) = url.literal_socket_addr() {
            check_socket_addr(address, self.ipv6_enabled)?;
        }
        let target = url.as_url();
        if target.scheme == "https"
            || self
                .proxy
                .is_some_and(|proxy| proxy.scheme() == ProxyScheme::Https)
        {
            self.tls()?;
        }
        let stream = if let Some(proxy) = self.proxy {
            self.connect_via_proxy(pool, proxy, &target.host_wo_brackets, target.port)
                .await?
        } else {
            let address = self.direct_address(pool, url, redirected).await?;
            Box::new(connect_tcp(address, self.bind).await?) as Transport
        };
        if target.scheme == "https" {
            Ok(Box::new(
                self.tls()?
                    .connect(&target.host_wo_brackets, stream)
                    .await?,
            ))
        } else {
            Ok(stream)
        }
    }

    async fn direct_address(
        &self,
        pool: &mut DnsProcPool,
        url: &AllowedUrl,
        redirected: bool,
    ) -> Result<SocketAddr, EngineError> {
        let addresses = match url.literal_socket_addr() {
            Some(address) => vec![address],
            None => {
                resolve(
                    pool,
                    &url.as_url().host_wo_brackets,
                    url.as_url().port,
                    self.ipv6_enabled,
                )
                .await?
            }
        };
        let mut denied = None;
        for address in addresses {
            let check = if redirected {
                self.policy.check_redirect_target(url, address)
            } else {
                self.policy.check_target(address)
            };
            match check {
                Ok(()) => return Ok(address),
                Err(error) => denied = Some(error),
            }
        }
        Err(denied.unwrap_or_else(|| {
            io::Error::new(ErrorKind::NotFound, "no permitted HTTP address").into()
        }))
    }

    async fn connect_via_proxy(
        &self,
        pool: &mut DnsProcPool,
        proxy: &ProxyConfig,
        host: &str,
        port: u16,
    ) -> Result<Transport, EngineError> {
        let family = if self.ipv6_enabled {
            FamilyPolicy::DualStack
        } else {
            FamilyPolicy::V4Only
        };
        let first = resolve(pool, proxy.host(), proxy.port(), self.ipv6_enabled)
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| EngineError::ProxyRejected("no proxy address".into()))?;
        self.policy.check_target(first)?;
        let mut stream = proxy.connect_proxy(first, family, self.bind).await?;
        if proxy.scheme() == ProxyScheme::Https {
            let mut stream = self.tls()?.connect(proxy.host(), stream).await?;
            proxy.handshake_tls(&mut stream, host, port).await?;
            Ok(Box::new(stream))
        } else {
            proxy.handshake(&mut stream, host, port).await?;
            Ok(Box::new(stream))
        }
    }

    fn tls(&self) -> Result<&SharedTlsConfig, EngineError> {
        self.tls.ok_or_else(|| {
            io::Error::new(ErrorKind::InvalidInput, "TLS configuration is required").into()
        })
    }
}

pub(super) fn build_request(
    url: &AllowedUrl,
    mut headers: HeaderMap,
    redirected: bool,
) -> Result<Request<Empty<Bytes>>, EngineError> {
    let url = url.as_url();
    let mut resource = if url.path.is_empty() {
        "/".to_owned()
    } else {
        url.path.clone()
    };
    if !url.query.is_empty() {
        resource.push('?');
        resource.push_str(&url.query);
    }
    sanitize_fetch_headers(&mut headers, redirected);
    headers.insert(HOST, url.authority.parse().map_err(invalid_data)?);
    let mut request = Request::get(resource)
        .body(Empty::new())
        .map_err(invalid_data)?;
    *request.headers_mut() = headers;
    Ok(request)
}

async fn exchange(
    stream: Transport,
    request: Request<Empty<Bytes>>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    Live::open(stream)
        .await?
        .request(request, |response| collect_response(response, kind))
        .await
}
