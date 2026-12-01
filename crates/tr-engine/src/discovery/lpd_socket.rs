use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};
use std::os::fd::AsRawFd;

use nix::fcntl::{FcntlArg, FdFlag, fcntl};
use nix::ifaddrs::getifaddrs;
use nix::net::if_::if_nametoindex;
use nix::sys::socket::{self, AddressFamily, SockFlag, SockType, SockaddrIn, SockaddrIn6, sockopt};
use tokio::net::UdpSocket;

use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{SocketOptions, bind_udp};

const PORT: u16 = 6771;
const V4: Ipv4Addr = Ipv4Addr::new(239, 192, 152, 143);
const V6: Ipv6Addr = Ipv6Addr::new(0xff15, 0, 0, 0, 0, 0, 0xefc0, 0x988f);

pub(super) struct Channel {
    pub(super) rx: UdpSocket,
    pub(super) tx: UdpSocket,
    pub(super) group: SocketAddr,
}

impl Channel {
    pub(super) fn bind(ip: IpAddr) -> Result<Self, EngineError> {
        let family = IpFamily::of(ip);
        let iface = (!ip.is_unspecified())
            .then(|| interface_for(ip))
            .transpose()?;
        let index = iface.as_ref().map_or(0, |(_, index)| *index);
        let group = multicast_addr(family, index);
        let rx = listener(family)?;
        #[cfg(target_os = "linux")]
        if let Some((name, _)) = &iface {
            rx.bind_device(Some(name.as_bytes()))?;
        }
        let src = match ip {
            IpAddr::V4(ip) => {
                rx.join_multicast_v4(V4, ip)?;
                SocketAddrV4::new(ip, 0).into()
            }
            IpAddr::V6(ip) => {
                rx.join_multicast_v6(&V6, index)?;
                SocketAddrV6::new(ip, 0, 0, index).into()
            }
        };
        let tx = bind_udp(src, SocketOptions::default())?;
        #[cfg(target_os = "linux")]
        if let Some((name, _)) = iface {
            tx.bind_device(Some(name.as_bytes()))?;
        }
        if ip.is_ipv4() {
            tx.set_multicast_ttl_v4(1)?;
            tx.set_multicast_loop_v4(true)?;
        } else {
            socket::setsockopt(&tx, sockopt::Ipv6MulticastHops, &1).map_err(errno)?;
            tx.set_multicast_loop_v6(true)?;
        }
        Ok(Self { rx, tx, group })
    }
}

pub(super) fn multicast_addr(family: IpFamily, index: u32) -> SocketAddr {
    match family {
        IpFamily::V4 => SocketAddrV4::new(V4, PORT).into(),
        IpFamily::V6 => SocketAddrV6::new(V6, PORT, 0, index).into(),
    }
}

fn interface_for(ip: IpAddr) -> io::Result<(String, u32)> {
    for interface in getifaddrs().map_err(errno)? {
        let address = interface.address.and_then(|addr| {
            addr.as_sockaddr_in()
                .map(|v4| IpAddr::V4(v4.ip()))
                .or_else(|| addr.as_sockaddr_in6().map(|v6| IpAddr::V6(v6.ip())))
        });
        if address == Some(ip) {
            let index = if_nametoindex(interface.interface_name.as_str()).map_err(errno)?;
            return Ok((interface.interface_name, index));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AddrNotAvailable,
        "LPD interface is unavailable",
    ))
}

fn listener(family: IpFamily) -> io::Result<UdpSocket> {
    let domain = match family {
        IpFamily::V4 => AddressFamily::Inet,
        IpFamily::V6 => AddressFamily::Inet6,
    };
    let fd = socket::socket(domain, SockType::Datagram, SockFlag::empty(), None).map_err(errno)?;
    fcntl(&fd, FcntlArg::F_SETFD(FdFlag::FD_CLOEXEC)).map_err(errno)?;
    socket::setsockopt(&fd, sockopt::ReuseAddr, &true).map_err(errno)?;
    socket::setsockopt(&fd, sockopt::ReusePort, &true).map_err(errno)?;
    match family {
        IpFamily::V4 => socket::bind(
            fd.as_raw_fd(),
            &SockaddrIn::from(SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, PORT)),
        ),
        IpFamily::V6 => {
            socket::setsockopt(&fd, sockopt::Ipv6V6Only, &true).map_err(errno)?;
            socket::bind(
                fd.as_raw_fd(),
                &SockaddrIn6::from(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, PORT, 0, 0)),
            )
        }
    }
    .map_err(errno)?;
    let socket = std::net::UdpSocket::from(fd);
    socket.set_nonblocking(true)?;
    UdpSocket::from_std(socket)
}

fn errno(err: nix::errno::Errno) -> io::Error {
    io::Error::from_raw_os_error(err as i32)
}
