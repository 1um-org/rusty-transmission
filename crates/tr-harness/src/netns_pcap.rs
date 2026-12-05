//! Decode fixture traffic captured in the daemon's Linux network namespace.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::{Deserialize, Serialize};

pub const PROBE: &[u8] = b"transmission-netns-positive-control";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Interface {
    Vpn,
    Physical,
    Loopback,
}

pub fn interface(address: IpAddr) -> Option<Interface> {
    match address {
        IpAddr::V4(addr) if addr.is_loopback() => Some(Interface::Loopback),
        IpAddr::V6(addr) if addr.is_loopback() => Some(Interface::Loopback),
        IpAddr::V4(addr) => match addr.octets() {
            [10, 200, 1 | 11 | 21, _] => Some(Interface::Vpn),
            [10, 200, 2 | 12 | 22, _] => Some(Interface::Physical),
            _ => None,
        },
        IpAddr::V6(addr) => match addr.segments() {
            [0xfd00, 0x200, 1 | 0x11 | 0x21, 0, ..] => Some(Interface::Vpn),
            [0xfd00, 0x200, 2 | 0x12 | 0x22, 0, ..] => Some(Interface::Physical),
            _ => None,
        },
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub src: SocketAddr,
    pub dst: SocketAddr,
    pub udp: bool,
    pub data: &'a [u8],
}

pub fn decode(ethernet: &[u8]) -> Option<Frame<'_>> {
    let [_, _, _, _, _, _, _, _, _, _, _, _, high, low, ip @ ..] = ethernet else {
        return None;
    };
    let (src, dst, protocol, data) = match u16::from_be_bytes([*high, *low]) {
        0x0800 => ipv4(ip)?,
        0x86dd => ipv6(ip)?,
        _ => return None,
    };
    let (src_port, data) = data.split_first_chunk::<2>()?;
    let (dst_port, rest) = data.split_first_chunk::<2>()?;
    let payload = match protocol {
        6 => {
            let header = usize::from(*rest.get(8)? >> 4) * 4;
            if header < 20 {
                return None;
            }
            rest.get(header.checked_sub(4)?..)?
        }
        17 => {
            let (len, body) = rest.split_first_chunk::<2>()?;
            let len = usize::from(u16::from_be_bytes(*len)).checked_sub(8)?;
            body.get(2..2usize.checked_add(len)?)?
        }
        _ => return None,
    };
    Some(Frame {
        src: SocketAddr::new(src, u16::from_be_bytes(*src_port)),
        dst: SocketAddr::new(dst, u16::from_be_bytes(*dst_port)),
        udp: protocol == 17,
        data: payload,
    })
}

type IpPacket<'a> = (IpAddr, IpAddr, u8, &'a [u8]);

fn ipv4(ip: &[u8]) -> Option<IpPacket<'_>> {
    let [hdr, _, a, b, _, _, fh, fl, _, protocol, _, _, ..] = ip else {
        return None;
    };
    let hlen = usize::from(hdr & 15) * 4;
    if hdr >> 4 != 4 || hlen < 20 || u16::from_be_bytes([*fh, *fl]) & 0x3fff != 0 {
        return None;
    }
    let len = usize::from(u16::from_be_bytes([*a, *b]));
    let src = Ipv4Addr::from(*ip.get(12..16)?.first_chunk::<4>()?);
    let dst = Ipv4Addr::from(*ip.get(16..20)?.first_chunk::<4>()?);
    Some((src.into(), dst.into(), *protocol, ip.get(hlen..len)?))
}

fn ipv6(ip: &[u8]) -> Option<IpPacket<'_>> {
    let [version, _, _, _, a, b, protocol, _, ..] = ip else {
        return None;
    };
    if version >> 4 != 6 {
        return None;
    }
    let src = Ipv6Addr::from(*ip.get(8..24)?.first_chunk::<16>()?);
    let dst = Ipv6Addr::from(*ip.get(24..40)?.first_chunk::<16>()?);
    let len = usize::from(u16::from_be_bytes([*a, *b]));
    let mut data = ip.get(40..40 + len)?;
    let mut protocol = *protocol;
    while matches!(protocol, 0 | 43 | 60) {
        let [next, len, ..] = data else { return None };
        protocol = *next;
        data = data.get((usize::from(*len) + 1) * 8..)?;
    }
    Some((src.into(), dst.into(), protocol, data))
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Traffic {
    pub probe: u64,
    pub dns: u64,
    pub proxy: u64,
    pub lpd: u64,
    pub ssdp: u64,
    pub natpmp: u64,
    pub dht: u64,
    pub private_dht: u64,
    pub ipv6: u64,
    pub http: u64,
    pub ip_probe: u64,
    pub cross_leg_http: u64,
    pub physical: u64,
}

impl Traffic {
    pub fn observe(&mut self, role: Interface, frame: &Frame<'_>) {
        if frame.udp && frame.data == PROBE {
            self.probe += 1;
        }
        if !daemon_address(frame.src.ip()) || role == Interface::Loopback && frame.dst.port() != 53
        {
            return;
        }
        self.physical += u64::from(role == Interface::Physical);
        self.ipv6 += u64::from(frame.src.is_ipv6());
        self.dns += u64::from(frame.dst.port() == 53);
        self.proxy += u64::from(!frame.udp && frame.dst.port() == 1080);
        let http = !frame.udp && frame.dst.port() == 8080;
        self.http += u64::from(http);
        self.cross_leg_http += u64::from(http && role == Interface::Physical);
        self.ip_probe += u64::from(
            frame.dst.port() == 53
                && [b"ip4".as_slice(), b"ip6", b"portcheck"]
                    .into_iter()
                    .any(|name| frame.data.windows(name.len()).any(|window| window == name)),
        );
        if frame.udp {
            self.lpd += u64::from(frame.dst.port() == 6771);
            self.ssdp += u64::from(frame.dst.port() == 1900);
            self.natpmp += u64::from(frame.dst.port() == 5351);
            self.dht += u64::from(is_dht(frame.data));
        }
    }

    pub fn missing_control(&self) -> Option<&'static str> {
        [
            (self.probe, "harness probe"),
            (self.dns, "DNS"),
            (self.proxy, "proxy"),
            (self.lpd, "LPD"),
            (self.ssdp, "SSDP"),
            (self.dht, "DHT"),
            (self.ipv6, "IPv6"),
        ]
        .into_iter()
        .find_map(|(count, class)| (count == 0).then_some(class))
    }

    pub fn leak(&self, vector: u8) -> bool {
        match vector {
            1 => self.lpd != 0,
            2 => self.ssdp != 0,
            3 => self.natpmp != 0,
            4 => self.dht != 0,
            5 => self.http != 0 || self.ip_probe != 0,
            6 => self.dns != 0 || self.ipv6 != 0,
            7 => {
                self.physical != 0
                    || self.dns != 0
                    || self.ipv6 != 0
                    || self.lpd != 0
                    || self.ssdp != 0
            }
            8 => self.physical != 0 || self.http != 0 || self.ip_probe != 0,
            _ => false,
        }
    }
}

fn daemon_address(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(addr) => {
            matches!(addr.octets(), [10, 200, 1 | 2 | 11 | 12 | 21 | 22, 20]) || addr.is_loopback()
        }
        IpAddr::V6(addr) => {
            matches!(
                addr.segments(),
                [
                    0xfd00,
                    0x200,
                    1 | 2 | 0x11 | 0x12 | 0x21 | 0x22,
                    0,
                    0,
                    0,
                    0,
                    0x20
                ]
            ) || addr.is_loopback()
        }
    }
}

fn is_dht(bytes: &[u8]) -> bool {
    bytes.starts_with(b"d")
        && [b"1:y1:q", b"1:y1:r", b"1:y1:e"]
            .into_iter()
            .any(|kind| bytes.windows(kind.len()).any(|window| window == kind))
}

#[cfg(target_os = "linux")]
pub fn capture(
    duration: std::time::Duration,
    private_hash: Option<&tr_codec::InfoHash>,
    ready: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<Traffic> {
    use nix::net::if_::if_nametoindex;
    use nix::sys::socket::{
        AddressFamily, LinkAddr, SockFlag, SockProtocol, SockType, recvfrom, socket,
    };
    use std::{collections::BTreeMap, os::fd::AsRawFd as _, time::Instant};

    let mut roles = BTreeMap::new();
    for entry in nix::ifaddrs::getifaddrs()? {
        let addr = entry.address.and_then(|a| {
            a.as_sockaddr_in()
                .map(|v| IpAddr::V4(v.ip()))
                .or_else(|| a.as_sockaddr_in6().map(|v| IpAddr::V6(v.ip())))
        });
        if let Some(role) = addr.and_then(interface) {
            roles.insert(
                if_nametoindex(entry.interface_name.as_str())? as usize,
                role,
            );
        }
    }
    let sock = socket(
        AddressFamily::Packet,
        SockType::Raw,
        SockFlag::SOCK_CLOEXEC | SockFlag::SOCK_NONBLOCK,
        Some(SockProtocol::EthAll),
    )?;
    let (mut buf, mut result) = (vec![0; 65_536], Traffic::default());
    ready()?;
    let start = Instant::now();
    while start.elapsed() < duration {
        match recvfrom::<LinkAddr>(sock.as_raw_fd(), &mut buf) {
            Ok((size, source)) => {
                if let Some(role) = source.and_then(|a| roles.get(&a.ifindex()))
                    && let Some(frame) = buf.get(..size).and_then(decode)
                {
                    result.observe(*role, &frame);
                    let match_hash =
                        |h: &tr_codec::InfoHash| frame.data.windows(20).any(|b| b == h.as_bytes());
                    if frame.udp
                        && daemon_address(frame.src.ip())
                        && is_dht(frame.data)
                        && private_hash.is_some_and(match_hash)
                    {
                        result.private_dht += 1;
                    }
                }
            }
            Err(nix::errno::Errno::EAGAIN | nix::errno::Errno::EINTR) => {
                std::thread::sleep(std::time::Duration::from_millis(5))
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(result)
}
