use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::os::fd::OwnedFd;

use nix::errno::Errno;
use nix::sys::socket::{
    AddressFamily, SockFlag, SockType, SockaddrIn, SockaddrIn6, bind, setsockopt, socket, sockopt,
};
use tokio::net::{TcpListener, TcpSocket, UdpSocket};

use crate::error::EngineError;
use crate::seams::PrivacyProfile;

use super::{FamilyPolicy, IpFamily};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindAddresses {
    /// Compat field (until H2): `UNSPECIFIED` when IPv4 is disabled; see `ipv4_enabled`.
    pub ipv4: Ipv4Addr,
    pub ipv4_enabled: bool,
    pub ipv6: Option<Ipv6Addr>,
    pub ipv4_explicit: bool,
    pub ipv6_explicit: bool,
}

impl BindAddresses {
    pub const fn effective_ipv4(self) -> Option<Ipv4Addr> {
        if self.ipv4_enabled {
            Some(self.ipv4)
        } else {
            None
        }
    }

    pub fn parse(ipv4: &str, ipv6: &str, profile: PrivacyProfile) -> Result<Self, EngineError> {
        let ipv4_explicit = !ipv4.is_empty();
        let ipv6_explicit = !ipv6.is_empty();
        let ipv4: Option<Ipv4Addr> = if ipv4_explicit {
            Some(
                ipv4.parse()
                    .map_err(|_| invalid_address(IpFamily::V4, ipv4))?,
            )
        } else if profile.is_strict() && ipv6_explicit {
            None
        } else {
            Some(Ipv4Addr::UNSPECIFIED)
        };
        let ipv6 = if ipv6_explicit {
            let address: Ipv6Addr = ipv6
                .parse()
                .map_err(|_| invalid_address(IpFamily::V6, ipv6))?;
            if address.to_ipv4_mapped().is_some() {
                return Err(invalid_address(IpFamily::V6, ipv6));
            }
            Some(address)
        } else {
            (!profile.is_strict()).then_some(Ipv6Addr::UNSPECIFIED)
        };
        Ok(Self {
            ipv4: ipv4.unwrap_or(Ipv4Addr::UNSPECIFIED),
            ipv4_enabled: ipv4.is_some(),
            ipv6,
            ipv4_explicit,
            ipv6_explicit,
        })
    }

    pub const fn family_policy(self) -> FamilyPolicy {
        match (self.ipv4_enabled, self.ipv6.is_some()) {
            (false, true) => FamilyPolicy::V6Only,
            (true, true) => FamilyPolicy::DualStack,
            _ => FamilyPolicy::V4Only,
        }
    }

    pub const fn addr(self, family: IpFamily, port: u16) -> Option<SocketAddr> {
        let ip = match family {
            IpFamily::V4 => match self.effective_ipv4() {
                Some(address) => IpAddr::V4(address),
                None => return None,
            },
            IpFamily::V6 => match self.ipv6 {
                Some(address) => IpAddr::V6(address),
                None => return None,
            },
        };
        Some(SocketAddr::new(ip, port))
    }

    pub fn has_explicit_interface(self) -> bool {
        (self.ipv4_explicit && self.ipv4_enabled && !self.ipv4.is_unspecified())
            || (self.ipv6_explicit && self.ipv6.is_some_and(|ip| !ip.is_unspecified()))
    }
}

/// An implicit (not user-configured) socket may fail with an unsupported-family error, e.g. under
/// `ipv6.disable=1`; that is tolerated when the peer family bound. Explicit binds always fail.
pub fn tolerate_unsupported_family<T>(
    result: Result<T, EngineError>,
    explicit: bool,
    peer_family_bound: bool,
) -> Result<Option<T>, EngineError> {
    match result {
        Ok(socket) => Ok(Some(socket)),
        Err(EngineError::Io(error))
            if !explicit
                && peer_family_bound
                && matches!(
                    error.raw_os_error(),
                    Some(code) if code == Errno::EAFNOSUPPORT as i32
                        || code == Errno::EPROTONOSUPPORT as i32
                ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn invalid_address(family: IpFamily, address: &str) -> EngineError {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("invalid {family:?} bind address {address:?}"),
    )
    .into()
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SocketOptions {
    pub recv_buffer: Option<usize>,
    pub send_buffer: Option<usize>,
    /// Full IP traffic-class byte, including the ECN bits.
    pub diffserv: Option<u8>,
}

impl SocketOptions {
    pub const fn peer_udp(utp: bool, diffserv: Option<u8>) -> Self {
        let (recv, send) = if utp {
            (4 * 1024 * 1024, 1024 * 1024)
        } else {
            (32 * 1024, 32 * 1024)
        };
        Self {
            recv_buffer: Some(recv),
            send_buffer: Some(send),
            diffserv,
        }
    }
}

pub fn bind_udp(addr: SocketAddr, options: SocketOptions) -> Result<UdpSocket, EngineError> {
    require_reactor()?;
    let socket = UdpSocket::from_std(bind_udp_std(addr, options)?)?;
    if let Some(tos) = options.diffserv {
        let result = if addr.is_ipv4() {
            socket.set_tos_v4(tos.into())
        } else {
            socket.set_tclass_v6(tos.into())
        };
        if let Err(error) = result {
            log::debug!("Couldn't set UDP traffic class: {error}");
        }
    }
    Ok(socket)
}

pub fn bind_tcp(
    addr: SocketAddr,
    options: SocketOptions,
    backlog: u32,
) -> Result<TcpListener, EngineError> {
    require_reactor()?;
    let fd = new_socket(addr, SockType::Stream, options)?;
    setsockopt(&fd, sockopt::ReuseAddr, &true).map_err(io_error)?;
    let stream = TcpStream::from(fd);
    stream.set_nonblocking(true)?;
    let socket = TcpSocket::from_std_stream(stream);
    if let Some(tos) = options.diffserv {
        let result = if addr.is_ipv4() {
            socket.set_tos_v4(tos.into())
        } else {
            socket.set_tclass_v6(tos.into())
        };
        if let Err(error) = result {
            log::debug!("Couldn't set TCP traffic class: {error}");
        }
    }
    socket.bind(addr)?;
    Ok(socket.listen(backlog)?)
}

pub async fn connect_tcp(
    target: SocketAddr,
    bind: Option<BindAddresses>,
) -> Result<tokio::net::TcpStream, EngineError> {
    if let Some(binds) = bind {
        let family = IpFamily::of(target.ip());
        let local = binds
            .addr(family, 0)
            .ok_or_else(|| FamilyPolicy::disabled(family))?;
        if !local.ip().is_unspecified() {
            let socket = match family {
                IpFamily::V4 => TcpSocket::new_v4()?,
                IpFamily::V6 => TcpSocket::new_v6()?,
            };
            socket
                .bind(local)
                .map_err(|err| io::Error::new(err.kind(), format!("BindFailed: {local}: {err}")))?;
            return Ok(socket.connect(target).await?);
        }
    }
    Ok(tokio::net::TcpStream::connect(target).await?)
}

/// An unregistered non-blocking socket used by the UDP mux and local route probes.
pub(super) fn bind_udp_std(
    addr: SocketAddr,
    options: SocketOptions,
) -> Result<std::net::UdpSocket, EngineError> {
    let fd = new_socket(addr, SockType::Datagram, options)?;
    match addr {
        SocketAddr::V4(addr) => bind(
            std::os::fd::AsRawFd::as_raw_fd(&fd),
            &SockaddrIn::from(addr),
        ),
        SocketAddr::V6(addr) => bind(
            std::os::fd::AsRawFd::as_raw_fd(&fd),
            &SockaddrIn6::from(addr),
        ),
    }
    .map_err(io_error)?;
    let socket = std::net::UdpSocket::from(fd);
    socket.set_nonblocking(true)?;
    Ok(socket)
}

fn new_socket(
    addr: SocketAddr,
    kind: SockType,
    options: SocketOptions,
) -> Result<OwnedFd, EngineError> {
    let family = if addr.is_ipv4() {
        AddressFamily::Inet
    } else {
        AddressFamily::Inet6
    };
    #[cfg(target_os = "linux")]
    let flags = SockFlag::SOCK_CLOEXEC | SockFlag::SOCK_NONBLOCK;
    #[cfg(not(target_os = "linux"))]
    let flags = SockFlag::empty();
    let fd = socket(family, kind, flags, None).map_err(io_error)?;
    #[cfg(not(target_os = "linux"))]
    {
        use nix::fcntl::{FcntlArg, FdFlag, fcntl};
        fcntl(&fd, FcntlArg::F_SETFD(FdFlag::FD_CLOEXEC)).map_err(io_error)?;
    }
    if addr.is_ipv6() {
        setsockopt(&fd, sockopt::Ipv6V6Only, &true).map_err(io_error)?;
    }
    if let Some(size) = options.recv_buffer
        && let Err(error) = setsockopt(&fd, sockopt::RcvBuf, &size)
    {
        log::debug!("Couldn't set socket receive buffer: {error}");
    }
    if let Some(size) = options.send_buffer
        && let Err(error) = setsockopt(&fd, sockopt::SndBuf, &size)
    {
        log::debug!("Couldn't set socket send buffer: {error}");
    }
    Ok(fd)
}

fn require_reactor() -> Result<(), EngineError> {
    tokio::runtime::Handle::try_current().map_err(io::Error::other)?;
    Ok(())
}

fn io_error(errno: Errno) -> io::Error {
    io::Error::from_raw_os_error(errno as i32)
}
