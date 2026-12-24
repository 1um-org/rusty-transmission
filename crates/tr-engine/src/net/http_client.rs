//! One HTTP/1.1 exchange over a checked, pinned connection.

use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use http::{HeaderMap, Response};
use tr_codec::BoundedBody;

use super::bind::BindAddresses;
use super::dns::DnsSource;
#[cfg(test)]
pub(super) use super::http_body::append_body;
pub(super) use super::http_body::is_redirect;
use super::http_caps::ResponseKind;
pub(super) use super::http_pool::Transport;
use super::proxy::{ProxyConfig, ProxyScheme};
use super::ssrf::{AllowedUrl, SsrfPolicy};
use super::telemetry::NetCounters;
use super::tls::SharedTlsConfig;
use super::{FamilyPolicy, IpFamily};
use crate::error::EngineError;
use crate::spawner::DnsProcPool;

#[path = "http_client_wire.rs"]
mod http_client_wire;
use http_client_wire::exchange;
pub(super) use http_client_wire::{build_request, connect_any};

pub const USER_AGENT_VALUE: &str = "Transmission/4.1.4";

pub struct HttpClient<'a> {
    pub tls: Option<&'a SharedTlsConfig>,
    pub proxy: Option<&'a ProxyConfig>,
    pub policy: &'a SsrfPolicy,
    pub bind: Option<BindAddresses>,
    pub ipv6_enabled: bool,
    pub timeout: Duration,
}

impl HttpClient<'_> {
    pub fn with_family(mut self, family: FamilyPolicy) -> Self {
        let (allow_v4, allow_v6) = (family.allows(IpFamily::V4), family.allows(IpFamily::V6));
        self.ipv6_enabled = allow_v6;
        self.bind = if self.bind.is_some() || !allow_v4 {
            let binds = self.bind.unwrap_or(BindAddresses {
                ipv4: Ipv4Addr::UNSPECIFIED,
                ipv4_enabled: true,
                ipv6: None,
                ipv4_explicit: false,
                ipv6_explicit: false,
            });
            Some(BindAddresses {
                ipv4: if allow_v4 {
                    binds.ipv4
                } else {
                    Ipv4Addr::UNSPECIFIED
                },
                ipv4_enabled: allow_v4,
                ipv6: allow_v6.then_some(binds.ipv6.unwrap_or(Ipv6Addr::UNSPECIFIED)),
                ipv4_explicit: allow_v4 && binds.ipv4_explicit,
                ipv6_explicit: allow_v6 && binds.ipv6_explicit,
            })
        } else {
            None
        };
        self
    }

    fn allows_family(&self, family: IpFamily) -> bool {
        match family {
            IpFamily::V4 => self.bind.is_none_or(|b| b.ipv4_enabled),
            IpFamily::V6 => self.ipv6_enabled && self.bind.is_none_or(|b| b.ipv6.is_some()),
        }
    }

    fn family_policy(&self) -> FamilyPolicy {
        match (
            self.allows_family(IpFamily::V4),
            self.allows_family(IpFamily::V6),
        ) {
            (true, true) => FamilyPolicy::DualStack,
            (false, true) => FamilyPolicy::V6Only,
            _ => FamilyPolicy::V4Only,
        }
    }

    fn require_addr_family(&self, addr: SocketAddr) -> Result<(), EngineError> {
        let family = IpFamily::of(addr.ip().to_canonical());
        self.allows_family(family)
            .then_some(())
            .ok_or_else(|| FamilyPolicy::disabled(family))
    }

    fn check_policy(
        &self,
        url: &AllowedUrl,
        addr: SocketAddr,
        redirected: bool,
    ) -> Result<(), EngineError> {
        if redirected {
            self.policy.check_redirect_target(url, addr)
        } else {
            self.policy.check_target(addr)
        }
    }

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
        let net = &mut NetCounters::default();
        self.get_kind_counted(pool, url, headers, (redirected, kind), net)
            .await
    }

    /// Like `get_kind`, recording DNS and proxy-connect outcomes into `net`.
    pub async fn get_kind_counted(
        &self,
        pool: &mut DnsProcPool,
        url: &AllowedUrl,
        headers: HeaderMap,
        mode: (bool, ResponseKind),
        net: &mut NetCounters,
    ) -> Result<Response<BoundedBody>, EngineError> {
        let mut dns = DnsSource::Pool(pool);
        self.get_kind_counted_dns(&mut dns, url, headers, mode, net)
            .await
    }

    /// Like `get_kind_counted`, accepting either a shared `DnsHandle` or a legacy `DnsProcPool`.
    pub async fn get_kind_counted_dns(
        &self,
        dns: &mut DnsSource<'_>,
        url: &AllowedUrl,
        headers: HeaderMap,
        (redirected, kind): (bool, ResponseKind),
        net: &mut NetCounters,
    ) -> Result<Response<BoundedBody>, EngineError> {
        tokio::time::timeout(self.timeout, async {
            let request = build_request(url, headers, redirected)?;
            let stream = self.connect_dns(dns, url, redirected, net).await?;
            exchange(stream, request, kind).await
        })
        .await
        .map_err(|_| io::Error::new(ErrorKind::TimedOut, "HTTP request timed out"))?
    }

    pub(super) async fn connect(
        &self,
        pool: &mut DnsProcPool,
        url: &AllowedUrl,
        redirected: bool,
        net: &mut NetCounters,
    ) -> Result<Transport, EngineError> {
        self.connect_dns(&mut DnsSource::Pool(pool), url, redirected, net)
            .await
    }

    pub(super) async fn connect_dns(
        &self,
        dns: &mut DnsSource<'_>,
        url: &AllowedUrl,
        redirected: bool,
        net: &mut NetCounters,
    ) -> Result<Transport, EngineError> {
        let target = url.as_url();
        let literal = url.literal_socket_addr();
        if let Some(address) = literal {
            self.require_addr_family(address)?;
            if self.proxy.is_some() {
                self.check_policy(url, address, redirected)?;
            }
        } else if self.proxy.is_some() {
            self.policy
                .check_proxy_host(&target.host_wo_brackets, target.port)?;
        }
        let https = target.scheme == "https";
        if https || self.proxy.is_some_and(|p| p.scheme() == ProxyScheme::Https) {
            self.tls()?;
        }
        let canonical_host = literal.map(|address| address.ip().to_string());
        let host = canonical_host
            .as_deref()
            .unwrap_or(&target.host_wo_brackets);
        let stream = if let Some(proxy) = self.proxy {
            self.connect_via_proxy(dns, proxy, (host, target.port), net)
                .await?
        } else {
            let addresses = self.direct_addresses(dns, url, redirected, net).await?;
            Box::new(connect_any(addresses, self.bind, self.timeout).await?) as Transport
        };
        if https {
            Ok(Box::new(
                self.tls()?.connect(host, stream).await.map_err(tag_tls)?,
            ))
        } else {
            Ok(stream)
        }
    }

    async fn direct_addresses(
        &self,
        dns: &mut DnsSource<'_>,
        url: &AllowedUrl,
        redirected: bool,
        net: &mut NetCounters,
    ) -> Result<Vec<SocketAddr>, EngineError> {
        let v6 = self.allows_family(IpFamily::V6);
        let addresses = match url.literal_socket_addr() {
            Some(address) => vec![address],
            None => {
                let (host, port) = (&url.as_url().host_wo_brackets, url.as_url().port);
                dns.resolve_counted(host, port, v6, net).await?
            }
        };
        let (mut denied, mut permitted) = (None, Vec::new());
        for address in addresses {
            let check = self
                .require_addr_family(address)
                .and_then(|()| self.check_policy(url, address, redirected));
            match check {
                Ok(()) => permitted.push(address),
                Err(error) => denied = Some(error),
            }
        }
        if permitted.is_empty() {
            return Err(denied.unwrap_or_else(|| {
                io::Error::new(ErrorKind::NotFound, "no permitted HTTP address").into()
            }));
        }
        Ok(permitted)
    }

    async fn connect_via_proxy(
        &self,
        dns: &mut DnsSource<'_>,
        proxy: &ProxyConfig,
        (host, port): (&str, u16),
        net: &mut NetCounters,
    ) -> Result<Transport, EngineError> {
        let (family, v6) = (self.family_policy(), self.allows_family(IpFamily::V6));
        // The configured proxy is operator-chosen: no SSRF check on its own address.
        let addresses = dns
            .resolve_counted(proxy.host(), proxy.port(), v6, net)
            .await?;
        let mut last = None;
        for address in addresses {
            if let Err(error) = self.require_addr_family(address) {
                last = Some(error);
                continue;
            }
            let attempt = proxy
                .connect_and_handshake(address, family, self.bind, self.tls, host, port)
                .await;
            net.proxy(attempt.is_ok());
            match attempt {
                Ok(stream) => return Ok(Box::new(stream)),
                Err(error) => last = Some(error),
            }
        }
        Err(last.unwrap_or_else(|| EngineError::ProxyRejected("no proxy address".into())))
    }

    fn tls(&self) -> Result<&SharedTlsConfig, EngineError> {
        self.tls.ok_or_else(|| {
            io::Error::new(ErrorKind::InvalidInput, "TLS configuration is required").into()
        })
    }
}

fn tag_tls(error: EngineError) -> EngineError {
    let EngineError::Io(err) = error else {
        return error;
    };
    io::Error::new(err.kind(), format!("TLS handshake failed: {err}")).into()
}

#[cfg(test)]
#[path = "http_client_counters_tests.rs"]
mod counters_tests;
