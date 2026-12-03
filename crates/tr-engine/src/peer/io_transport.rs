//! TCP, proxy and uTP stream adapters for handshakes and peer I/O.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

use crate::error::EngineError;
use crate::net::bind::{BindAddresses, connect_tcp};
use crate::net::dns;
use crate::net::proxy::{ProxyConfig, ProxyScheme};
use crate::net::tls::SharedTlsConfig;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::utp::UtpStream;
use crate::peer::{PeerAddr, TransportKind};
use crate::spawner::DnsProcPool;

#[path = "io_utp.rs"]
mod io_utp;
use io_utp::UtpIo;

pub(super) const IO_CHUNK: usize = 64 * 1024;

trait TcpIo: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> TcpIo for T {}

pub struct PeerTransport(Transport);

enum Transport {
    Tcp(TcpStream),
    Proxy(Box<dyn TcpIo>),
    Utp(UtpIo),
}

impl PeerTransport {
    pub fn tcp(
        stream: TcpStream,
        peer: PeerAddr,
        family: FamilyPolicy,
    ) -> Result<Self, EngineError> {
        peer.require_family(family)?;
        if stream.peer_addr()? != peer.socket_addr() {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "TCP stream endpoint differs").into(),
            );
        }
        Ok(Self(Transport::Tcp(stream)))
    }

    pub fn utp(
        stream: UtpStream,
        peer: PeerAddr,
        family: FamilyPolicy,
    ) -> Result<Self, EngineError> {
        peer.require_family(family)?;
        Ok(Self(Transport::Utp(UtpIo::new(stream))))
    }

    pub const fn kind(&self) -> TransportKind {
        match self.0 {
            Transport::Tcp(_) | Transport::Proxy(_) => TransportKind::Tcp,
            Transport::Utp(_) => TransportKind::Utp,
        }
    }

    pub(super) fn tcp_stream_mut(&mut self) -> Option<&mut TcpStream> {
        match &mut self.0 {
            Transport::Tcp(s) => Some(s),
            _ => None,
        }
    }

    fn tcp_stream(stream: impl TcpIo + 'static) -> Self {
        Self(Transport::Proxy(Box::new(stream)))
    }

    /// Resolve only the proxy when one is configured. Direct DNS results are family-filtered.
    pub async fn dial_tcp(
        dns_pool: &mut DnsProcPool,
        host: &str,
        port: u16,
        family: FamilyPolicy,
        proxy: Option<&ProxyConfig>,
        tls: Option<&SharedTlsConfig>,
        bind: Option<BindAddresses>,
    ) -> Result<Self, EngineError> {
        if port == 0 {
            return Err(
                io::Error::new(io::ErrorKind::InvalidInput, "peer port must be nonzero").into(),
            );
        }
        let host = host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host);
        if let Ok(ip) = host.parse::<IpAddr>() {
            PeerAddr::new(SocketAddr::new(ip, port))?.require_family(family)?;
        }
        let ipv6_enabled = family.allows(IpFamily::V6);
        if let Some(proxy) = proxy {
            let addrs = dns::resolve(dns_pool, proxy.host(), proxy.port(), ipv6_enabled).await?;
            let address = addrs.into_iter().next().ok_or_else(no_dial_target)?;
            let mut stream = proxy.connect_proxy(address, family, bind).await?;
            if proxy.scheme() == ProxyScheme::Https {
                let tls = tls.ok_or_else(|| {
                    EngineError::ProxyRejected("HTTPS proxy TLS is unavailable".into())
                })?;
                let mut stream = tls.connect(proxy.host(), stream).await?;
                proxy.handshake_tls(&mut stream, host, port).await?;
                return Ok(Self::tcp_stream(stream));
            }
            proxy.handshake(&mut stream, host, port).await?;
            return Ok(Self::tcp_stream(stream));
        }
        let addresses = dns::resolve(dns_pool, host, port, ipv6_enabled).await?;
        let mut error = no_dial_target();
        let allowed = |a| {
            PeerAddr::new(a)
                .and_then(|p| p.require_family(family))
                .is_ok()
        };
        for address in addresses.into_iter().filter(|&a| allowed(a)) {
            match connect_tcp(address, bind).await {
                Ok(stream) => return Ok(Self(Transport::Tcp(stream))),
                Err(EngineError::Io(failed)) => error = failed,
                Err(failed) => return Err(failed),
            }
        }
        Err(error.into())
    }

    pub(super) fn close(self) {
        if let Transport::Utp(stream) = self.0 {
            let _ = stream.stream.close();
        }
    }

    /// Zero-copy write of a shared buffer; uTP slices it, TCP writes the slice.
    pub(super) fn poll_write_bytes(
        &mut self,
        cx: &mut Context<'_>,
        bytes: &Bytes,
    ) -> Poll<io::Result<usize>> {
        match &mut self.0 {
            Transport::Tcp(s) => Pin::new(s).poll_write(cx, bytes),
            Transport::Proxy(s) => Pin::new(s).poll_write(cx, bytes),
            Transport::Utp(s) => s.poll_write_bytes(cx, bytes),
        }
    }

    pub(super) fn poll_drained(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut self.0 {
            Transport::Utp(io) => io.poll_drained(cx),
            Transport::Tcp(_) | Transport::Proxy(_) => Poll::Ready(Ok(())),
        }
    }
}

fn no_dial_target() -> io::Error {
    io::Error::new(io::ErrorKind::AddrNotAvailable, "no permitted peer address")
}

impl AsyncRead for PeerTransport {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match &mut self.0 {
            Transport::Tcp(s) => Pin::new(s).poll_read(cx, buf),
            Transport::Proxy(s) => Pin::new(s).poll_read(cx, buf),
            Transport::Utp(s) => s.poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for PeerTransport {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        match &mut self.0 {
            Transport::Tcp(s) => Pin::new(s).poll_write(cx, bytes),
            Transport::Proxy(s) => Pin::new(s).poll_write(cx, bytes),
            Transport::Utp(s) => s.poll_write(cx, bytes),
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut self.0 {
            Transport::Tcp(_) => Poll::Ready(Ok(())),
            Transport::Proxy(s) => Pin::new(s).poll_flush(cx),
            Transport::Utp(s) => s.poll_drained(cx),
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut self.0 {
            Transport::Tcp(s) => Pin::new(s).poll_shutdown(cx),
            Transport::Proxy(s) => Pin::new(s).poll_shutdown(cx),
            Transport::Utp(s) => {
                let result = s.stream.close();
                s.write_retry.poll_result(cx, result)
            }
        }
    }
}
