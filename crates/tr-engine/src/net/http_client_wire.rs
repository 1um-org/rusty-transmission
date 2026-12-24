//! Request construction, multi-address connect, and a single exchange over a fresh stream.

use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use http::header::{ACCEPT, HOST, USER_AGENT};
use http::{HeaderMap, HeaderValue, Request, Response};
use http_body_util::Empty;
use tr_codec::BoundedBody;

use super::{Transport, USER_AGENT_VALUE};
use crate::error::EngineError;
use crate::net::bind::{BindAddresses, connect_tcp};
use crate::net::http_body::{collect_response, invalid_data};
use crate::net::http_caps::ResponseKind;
use crate::net::http_pool::Live;
use crate::net::ssrf::{AllowedUrl, sanitize_fetch_headers};
use crate::net::telemetry::NetCounters;

/// Tries each address in resolver order; the last error is returned only if all fail.
/// Every address but the last is limited to a 1-5 s share of `budget`, so a silent one yields.
pub(in crate::net) async fn connect_any(
    addresses: Vec<SocketAddr>,
    bind: Option<BindAddresses>,
    budget: Duration,
) -> Result<tokio::net::TcpStream, EngineError> {
    first_connected(&addresses, budget, |address| connect_tcp(address, bind)).await
}

async fn first_connected<T, F: Future<Output = Result<T, EngineError>>>(
    addresses: &[SocketAddr],
    budget: Duration,
    connect: impl Fn(SocketAddr) -> F,
) -> Result<T, EngineError> {
    let Some((&last, earlier)) = addresses.split_last() else {
        return Err(io::Error::new(ErrorKind::NotFound, "no HTTP address").into());
    };
    let limit = attempt_limit(addresses.len(), budget);
    for &address in earlier {
        if let Ok(stream) = connect_limited(Some(limit), connect(address)).await {
            return Ok(stream);
        }
    }
    connect(last).await
}

/// Dials the proxy addresses that pass `check`, in resolver order, counting each dial in `net`.
/// `dial` gets a limit while more usable addresses remain; the last error is returned.
pub(super) async fn first_proxied<T, F: Future<Output = Result<T, EngineError>>>(
    addresses: &[SocketAddr],
    check: impl Fn(SocketAddr) -> Result<(), EngineError>,
    budget: Duration,
    net: &mut NetCounters,
    dial: impl Fn(SocketAddr, Option<Duration>) -> F,
) -> Result<T, EngineError> {
    let mut usable = addresses.iter().filter(|&&a| check(a).is_ok()).count();
    let limit = attempt_limit(usable, budget);
    let mut last = None;
    for &address in addresses {
        if let Err(error) = check(address) {
            last = Some(error);
            continue;
        }
        usable = usable.saturating_sub(1);
        let attempt = dial(address, (usable > 0).then_some(limit)).await;
        net.proxy(attempt.is_ok());
        match attempt {
            Ok(stream) => return Ok(stream),
            Err(error) => last = Some(error),
        }
    }
    Err(last.unwrap_or_else(|| EngineError::ProxyRejected("no proxy address".into())))
}

/// The 1-5 s share of `budget` that one of `count` addresses may use to connect.
fn attempt_limit(count: usize, budget: Duration) -> Duration {
    let shares = u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1);
    (budget / shares).clamp(Duration::from_secs(1), Duration::from_secs(5))
}

/// Awaits `connect`, giving a `TimedOut` I/O error once `limit` passes.
pub(in crate::net) async fn connect_limited<T>(
    limit: Option<Duration>,
    connect: impl Future<Output = Result<T, EngineError>>,
) -> Result<T, EngineError> {
    let Some(limit) = limit else {
        return connect.await;
    };
    tokio::time::timeout(limit, connect)
        .await
        .map_err(|error| io::Error::new(ErrorKind::TimedOut, error))?
}

pub(in crate::net) fn build_request(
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
    if !headers.contains_key(USER_AGENT) {
        headers.insert(USER_AGENT, HeaderValue::from_static(USER_AGENT_VALUE));
    }
    if !headers.contains_key(ACCEPT) {
        headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    }
    let mut request = Request::get(resource)
        .body(Empty::new())
        .map_err(invalid_data)?;
    *request.headers_mut() = headers;
    Ok(request)
}

pub(in crate::net) async fn exchange(
    stream: Transport,
    request: Request<Empty<Bytes>>,
    kind: ResponseKind,
) -> Result<Response<BoundedBody>, EngineError> {
    Live::open(stream)
        .await?
        .request(request, |response| collect_response(response, kind))
        .await
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use tokio::time::{Instant, timeout};

    use super::*;
    use crate::net::{FamilyPolicy, IpFamily};

    const BUDGET: Duration = Duration::from_secs(12);

    #[tokio::test(start_paused = true)]
    async fn silent_address_yields_to_the_next_but_the_last_has_no_limit()
    -> Result<(), Box<dyn Error>> {
        let silent = SocketAddr::from(([192, 0, 2, 1], 80));
        let live = SocketAddr::from(([192, 0, 2, 2], 80));
        let connect = |address| async move {
            if address == silent {
                std::future::pending::<()>().await;
            }
            Ok(address)
        };

        let (both, one) = ([silent, live], [silent]);
        let start = Instant::now();
        let attempt = first_connected(&both, BUDGET, connect);
        assert_eq!(timeout(BUDGET, attempt).await??, live);
        assert_eq!(start.elapsed(), Duration::from_secs(4));

        let only = first_connected(&one, BUDGET, connect);
        assert!(timeout(BUDGET, only).await.is_err());
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn silent_proxy_yields_to_the_last_usable_one_which_has_no_limit()
    -> Result<(), Box<dyn Error>> {
        let silent = SocketAddr::from(([192, 0, 2, 1], 80));
        let live = SocketAddr::from(([192, 0, 2, 2], 80));
        let denied = SocketAddr::from(([0x2001, 0xdb8, 0, 0, 0, 0, 0, 1], 80));
        let check = |address: SocketAddr| {
            let family = IpFamily::of(address.ip());
            FamilyPolicy::V4Only.require(family)
        };
        let dial = |address, limit| {
            connect_limited(limit, async move {
                if address == silent {
                    std::future::pending::<()>().await;
                }
                Ok((address, limit))
            })
        };

        let (addresses, mut net) = ([silent, live, denied], NetCounters::default());
        let start = Instant::now();
        let attempt = first_proxied(&addresses, check, BUDGET, &mut net, dial);
        assert_eq!(timeout(BUDGET, attempt).await??, (live, None));
        assert_eq!(start.elapsed(), Duration::from_secs(4));
        assert_eq!((net.proxy_connect_err, net.proxy_connect_ok), (1, 1));
        Ok(())
    }
}
