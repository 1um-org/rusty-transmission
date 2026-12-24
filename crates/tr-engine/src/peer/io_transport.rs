//! TCP, proxy and uTP stream adapters for handshakes and peer I/O.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::{BufMut as _, Bytes, BytesMut};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;

use crate::error::EngineError;
use crate::net::bind::{BindAddresses, connect_tcp};
use crate::net::dns;
use crate::net::proxy::{ProxyConfig, ProxyIo};
use crate::net::tls::SharedTlsConfig;
use crate::net::{FamilyPolicy, IpFamily};
use crate::peer::utp::UtpStream;
use crate::peer::{PeerAddr, TransportKind};
use crate::spawner::DnsProcPool;

#[path = "io_utp.rs"]
mod io_utp;
use io_utp::UtpIo;

pub(super) const IO_CHUNK: usize = 64 * 1024;
pub(crate) const READ_CHUNK: usize = 32 * 1024;
pub(super) const READ_SLAB: usize = 38 * 1024;
pub(super) const READ_LOW_WATER: usize = 17 * 1024;

/// Prefix length of complete BitTorrent wire frames ready to dispatch from `buf`.
/// Oversized (`> READ_CHUNK`) and allowance-capped frames stream while `frame_rem` keeps alignment.
pub(crate) fn framed_ready_len(buf: &[u8], read_allowance: usize, frame_rem: &mut usize) -> usize {
    let cap = buf.len().min(read_allowance);
    if cap == 0 {
        return 0;
    }
    let mut pos = 0usize;
    if *frame_rem > 0 {
        let take = (*frame_rem).min(cap);
        pos += take;
        *frame_rem -= take;
        if *frame_rem > 0 {
            return pos;
        }
    }
    while pos + 4 <= cap {
        let Some((head, _)) = buf.get(pos..cap).and_then(<[u8]>::split_first_chunk::<4>) else {
            break;
        };
        let len = u32::from_be_bytes(*head) as usize;
        let Some(total) = len.checked_add(4) else {
            return cap;
        };
        if total <= cap - pos {
            pos += total;
        } else if total > READ_CHUNK || (pos == 0 && cap >= read_allowance) {
            *frame_rem = total - (cap - pos);
            return cap;
        } else {
            break;
        }
    }
    pos
}

pub(super) fn poll_tcp_burst(
    stream: &mut TcpStream,
    cx: &mut Context<'_>,
    limit: usize,
    buf: &mut BytesMut,
    framed: bool,
) -> Poll<io::Result<bool>> {
    loop {
        std::task::ready!(stream.poll_read_ready(cx))?;
        let before = buf.len();
        if framed {
            if buf.capacity() - before < READ_LOW_WATER {
                buf.reserve(READ_SLAB.saturating_sub(before).max(READ_LOW_WATER));
            }
        } else {
            buf.reserve(limit);
        }
        let cap = if framed {
            (buf.capacity() - before).min(limit)
        } else {
            limit
        };
        let target = before + cap;
        let mut eof = false;
        while buf.len() < target {
            let rem = target - buf.len();
            let mut dst = (&mut *buf).limit(rem);
            match stream.try_read_buf(&mut dst) {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(_) => {}
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Poll::Ready(Err(e)),
            }
        }
        if buf.len() > before {
            return Poll::Ready(Ok(true));
        }
        if !framed {
            *buf = BytesMut::new();
        }
        if eof {
            return Poll::Ready(Ok(false));
        }
    }
}

pub struct PeerTransport(Transport);

enum Transport {
    Tcp(TcpStream),
    Proxy(Box<dyn ProxyIo>),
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

    fn tcp_stream(stream: Box<dyn ProxyIo>) -> Self {
        Self(Transport::Proxy(stream))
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
            let mut last = None;
            for address in addrs {
                match proxy
                    .connect_and_handshake(address, family, bind, tls, (host, port), None)
                    .await
                {
                    Ok(stream) => return Ok(Self::tcp_stream(stream)),
                    Err(error) => last = Some(error),
                }
            }
            return Err(match last {
                Some(error) => error,
                None => no_dial_target().into(),
            });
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
