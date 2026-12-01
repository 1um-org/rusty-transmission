//! One HTTP/1.1 exchange over a checked, pinned connection.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::header::{CONNECTION, CONTENT_LENGTH, HOST};
use http::{HeaderMap, Request, Response, StatusCode};
use http_body_util::{BodyExt, Empty};
use hyper::body::Incoming;
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use tokio::io::{AsyncRead, AsyncWrite};
use tr_codec::{BoundedBody, CodecError};

use super::FamilyPolicy;
use super::bind::{BindAddresses, connect_tcp};
use super::dns::{check_socket_addr, resolve};
use super::proxy::{ProxyConfig, ProxyScheme};
use super::ssrf::{AllowedUrl, SsrfPolicy, sanitize_fetch_headers};
use super::tls::SharedTlsConfig;
use crate::error::EngineError;
use crate::spawner::DnsProcPool;

const CHUNK_LIMIT: usize = 4 * 1024 * 1024;
trait HttpIo: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> HttpIo for T {}
type Transport = Box<dyn HttpIo>;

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
        tokio::time::timeout(self.timeout, async {
            let request = build_request(url, headers, redirected)?;
            let stream = self.connect(pool, url, redirected).await?;
            exchange(stream, request).await
        })
        .await
        .map_err(|error| io::Error::new(ErrorKind::TimedOut, error))?
    }

    async fn connect(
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

fn build_request(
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
    headers.insert(CONNECTION, http::HeaderValue::from_static("close"));
    let mut request = Request::get(resource)
        .body(Empty::new())
        .map_err(invalid_data)?;
    *request.headers_mut() = headers;
    Ok(request)
}

async fn exchange(
    stream: Transport,
    request: Request<Empty<Bytes>>,
) -> Result<Response<BoundedBody>, EngineError> {
    let (mut sender, connection) = http1::Builder::new()
        .max_buf_size(CHUNK_LIMIT)
        .handshake(TokioIo::new(stream))
        .await
        .map_err(invalid_data)?;
    let receive = async {
        let response = sender.send_request(request).await.map_err(invalid_data)?;
        collect_response(response).await
    };
    tokio::pin!(receive);
    tokio::select! {
        biased;
        result = &mut receive => result,
        driven = connection => {
            driven.map_err(invalid_data)?;
            receive.await
        }
    }
}

async fn collect_response(
    response: Response<Incoming>,
) -> Result<Response<BoundedBody>, EngineError> {
    let (parts, mut body) = response.into_parts();
    let mut data = Vec::new();
    if !is_redirect(parts.status) {
        if parts
            .headers
            .get(CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok())
            .is_some_and(|len| len > BoundedBody::MAX_HTTP_BODY as u64)
        {
            return Err(too_large().into());
        }
        while let Some(frame) = body.frame().await {
            if let Ok(bytes) = frame.map_err(invalid_data)?.into_data() {
                for chunk in bytes.chunks(CHUNK_LIMIT) {
                    append_body(&mut data, chunk)?;
                }
            }
        }
    }
    Ok(Response::from_parts(parts, BoundedBody::http(data)?))
}

pub(super) fn append_body(data: &mut Vec<u8>, bytes: &[u8]) -> Result<(), CodecError> {
    if bytes.len() > BoundedBody::MAX_HTTP_BODY.saturating_sub(data.len()) {
        return Err(too_large());
    }
    let size = data.len() + bytes.len();
    if size > data.capacity() {
        let capacity = size
            .max(data.capacity().saturating_mul(2))
            .min(BoundedBody::MAX_HTTP_BODY);
        data.try_reserve_exact(capacity - data.len())
            .map_err(|_| too_large())?;
    }
    data.extend_from_slice(bytes);
    Ok(())
}

fn too_large() -> CodecError {
    CodecError::TooLarge {
        max: BoundedBody::MAX_HTTP_BODY,
    }
}

pub(super) fn is_redirect(status: StatusCode) -> bool {
    matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308)
}

fn invalid_data(error: impl ToString) -> EngineError {
    io::Error::new(ErrorKind::InvalidData, error.to_string()).into()
}
