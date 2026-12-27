#![forbid(unsafe_code)]

//! Dual-stack TCP peer listeners with implicit unsupported-family tolerance.

use std::future::pending;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions, bind_tcp, tolerate_unsupported_family};
use crate::spawner::ReactorTasks;

use super::{HANDSHAKE_TIMEOUT, PENDING_HANDSHAKE_CAPACITY};

const ACCEPT_BACKOFF: Duration = Duration::from_millis(50);

pub struct TcpPeerListeners {
    v4: Option<TcpListener>,
    v6: Option<TcpListener>,
}

impl TcpPeerListeners {
    pub fn bind(
        addresses: BindAddresses,
        port: u16,
        options: SocketOptions,
    ) -> Result<Self, EngineError> {
        let (v4, v6) = bind_pair(
            addresses,
            port,
            |addr| bind_tcp(addr, options, 1024),
            |listener| listener.local_addr().map(|addr| addr.port()),
        )?;
        Ok(Self { v4, v6 })
    }

    pub fn local_addr(&self, family: IpFamily) -> io::Result<Option<SocketAddr>> {
        match family {
            IpFamily::V4 => self.v4.as_ref().map(TcpListener::local_addr).transpose(),
            IpFamily::V6 => self.v6.as_ref().map(TcpListener::local_addr).transpose(),
        }
    }

    /// Send accepted sockets to the actor without letting it poll a listener.
    pub fn start(
        self,
        tasks: &mut ReactorTasks<Result<(), EngineError>>,
    ) -> Result<mpsc::Receiver<AcceptedPeer>, EngineError> {
        let (sender, receiver) = mpsc::channel(PENDING_HANDSHAKE_CAPACITY);
        tasks
            .spawn(async move {
                loop {
                    let accepted = tokio::select! {
                        result = self.accept() => result,
                        () = sender.closed() => return Ok(()),
                    };
                    let (stream, remote) = match accepted {
                        Ok(pair) => pair,
                        Err(error) => {
                            // EMFILE/ENFILE and other transient errors: back off, keep listening.
                            log::warn!("TCP accept failed: {error}");
                            tokio::select! {
                                () = tokio::time::sleep(ACCEPT_BACKOFF) => {}
                                () = sender.closed() => return Ok(()),
                            }
                            continue;
                        }
                    };
                    let peer = AcceptedPeer {
                        stream,
                        remote,
                        expires: Instant::now() + HANDSHAKE_TIMEOUT,
                    };
                    let _ = sender.try_send(peer);
                }
            })
            .map_err(io::Error::other)?;
        Ok(receiver)
    }

    pub async fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        tokio::select! {
            result = accept_on(&self.v4) => result,
            result = accept_on(&self.v6) => result,
        }
    }
}

fn bind_pair<T, F>(
    addresses: BindAddresses,
    port: u16,
    mut bind_one: F,
    local_port: impl Fn(&T) -> io::Result<u16>,
) -> Result<(Option<T>, Option<T>), EngineError>
where
    F: FnMut(SocketAddr) -> Result<T, EngineError>,
{
    let v4 = match addresses.addr(IpFamily::V4, port).map(&mut bind_one) {
        Some(Ok(listener)) => Some(listener),
        Some(Err(err)) => {
            let has_v6 = addresses.addr(IpFamily::V6, port).is_some();
            tolerate_unsupported_family::<T>(Err(err), addresses.ipv4_explicit, has_v6)?
        }
        None => None,
    };
    let bound_port = match &v4 {
        Some(listener) => local_port(listener)?,
        None => port,
    };
    let v6 = match addresses.addr(IpFamily::V6, bound_port) {
        Some(addr) => {
            tolerate_unsupported_family(bind_one(addr), addresses.ipv6_explicit, v4.is_some())?
        }
        None => None,
    };
    Ok((v4, v6))
}

async fn accept_on(listener: &Option<TcpListener>) -> io::Result<(TcpStream, SocketAddr)> {
    match listener {
        Some(listener) => listener.accept().await,
        None => pending().await,
    }
}

pub struct AcceptedPeer {
    pub stream: TcpStream,
    pub remote: SocketAddr,
    pub expires: Instant,
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::net::SocketAddr;

    use nix::errno::Errno;

    use crate::error::EngineError;
    use crate::net::bind::BindAddresses;
    use crate::seams::PrivacyProfile;

    use super::bind_pair;

    fn err(errno: Errno) -> EngineError {
        io::Error::from_raw_os_error(errno as i32).into()
    }

    #[test]
    fn tcp_bind_tolerates_implicit_unsupported_family_and_rejects_explicit()
    -> Result<(), Box<dyn std::error::Error>> {
        let compat = BindAddresses::parse("", "", PrivacyProfile::UpstreamCompat)?;
        for errno in [Errno::EAFNOSUPPORT, Errno::EPROTONOSUPPORT] {
            let (v4, v6) = bind_pair(
                compat,
                0,
                |addr: SocketAddr| {
                    if addr.is_ipv4() {
                        Ok(SocketAddr::new(addr.ip(), 41_234))
                    } else {
                        assert_eq!(addr.port(), 41_234);
                        Err(err(errno))
                    }
                },
                |addr| Ok(addr.port()),
            )?;
            assert!(v4.is_some() && v6.is_none());

            // Reverse direction: IPv6-only host tolerates implicit IPv4 EAFNOSUPPORT.
            let (v4, v6) = bind_pair(
                compat,
                51_413,
                |addr: SocketAddr| {
                    if addr.is_ipv4() {
                        Err(err(errno))
                    } else {
                        Ok(addr)
                    }
                },
                |addr| Ok(addr.port()),
            )?;
            assert!(v4.is_none() && v6.is_some());

            // Both families failing must still fail closed.
            assert!(
                bind_pair::<SocketAddr, _>(compat, 51_413, |_| Err(err(errno)), |a| Ok(a.port()))
                    .is_err()
            );
        }

        // Explicit IPv6 bind must fail closed even when IPv4 succeeded.
        let explicit_v6 = BindAddresses::parse("127.0.0.1", "::1", PrivacyProfile::UpstreamCompat)?;
        let res = bind_pair(
            explicit_v6,
            51_413,
            |addr: SocketAddr| {
                if addr.is_ipv4() {
                    Ok(addr)
                } else {
                    Err(err(Errno::EAFNOSUPPORT))
                }
            },
            |addr| Ok(addr.port()),
        );
        assert!(res.is_err());

        // Non-family errors like EADDRINUSE are never tolerated on implicit sockets.
        let busy = bind_pair(
            compat,
            51_413,
            |addr: SocketAddr| {
                if addr.is_ipv4() {
                    Ok(addr)
                } else {
                    Err(err(Errno::EADDRINUSE))
                }
            },
            |addr| Ok(addr.port()),
        );
        assert!(busy.is_err());

        // Strict V6Only binds only IPv6 and never attempts IPv4.
        let v6_only = BindAddresses::parse("", "::1", PrivacyProfile::VpnStrict)?;
        let mut seen = Vec::new();
        let (v4, v6) = bind_pair(
            v6_only,
            51_413,
            |addr: SocketAddr| {
                seen.push(addr);
                Ok(addr)
            },
            |addr| Ok(addr.port()),
        )?;
        assert!(v4.is_none() && v6.is_some());
        assert_eq!(seen, vec!["[::1]:51413".parse::<SocketAddr>()?]);
        Ok(())
    }
}
