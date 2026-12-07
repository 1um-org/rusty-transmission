//! Decode fixture traffic captured in the daemon's Linux network namespace.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use serde::{Deserialize, Serialize};
use tr_codec::InfoHash;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery};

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
            (header >= 20)
                .then(|| rest.get(header.checked_sub(4)?..))
                .flatten()?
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
    #[serde(default)]
    pub public_dht: u64,
    pub private_dht: u64,
    pub ipv6: u64,
    pub http: u64,
    pub ip_probe: u64,
    pub cross_leg_http: u64,
    pub physical: u64,
}

impl Traffic {
    pub fn observe(&mut self, role: Interface, frame: &Frame<'_>) {
        self.observe_packet(role, frame, daemon_address(frame.src.ip()));
    }

    pub fn observe_packet(&mut self, role: Interface, frame: &Frame<'_>, outgoing: bool) {
        if frame.udp && frame.data == PROBE {
            self.probe += 1;
        }
        if !outgoing || (role == Interface::Loopback && frame.dst.port() != 53) {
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
                    .any(|name| frame.data.windows(name.len()).any(|w| w == name)),
        );
        if frame.udp {
            self.lpd += u64::from(frame.dst.port() == 6771);
            self.ssdp += u64::from(frame.dst.port() == 1900);
            self.natpmp += u64::from(frame.dst.port() == 5351);
            self.dht += u64::from(is_dht(frame.data));
        }
    }

    pub fn observe_dht(
        &mut self,
        frame: &Frame<'_>,
        outgoing: bool,
        private_hash: Option<&InfoHash>,
    ) {
        if !(frame.udp && outgoing && is_dht(frame.data)) {
            return;
        }
        let body = KrpcMessage::decode(frame.data).ok().map(|msg| msg.body);
        if let Some(KrpcBody::Query(
            KrpcQuery::GetPeers { info_hash, .. } | KrpcQuery::AnnouncePeer { info_hash, .. },
        )) = body
        {
            if private_hash == Some(&info_hash) {
                self.private_dht += 1;
            } else {
                self.public_dht += 1;
            }
            return;
        }
        if private_hash.is_some_and(|h| frame.data.windows(20).any(|b| b == h.as_bytes())) {
            self.private_dht += 1;
        }
    }

    pub fn missing_control(&self) -> Option<&'static str> {
        [
            (self.probe, "harness probe"),
            (self.dns, "DNS"),
            (self.proxy, "proxy"),
            (self.lpd, "LPD"),
            (self.ssdp, "SSDP"),
            (self.natpmp, "NAT-PMP"),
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
            5 => (self.http | self.ip_probe) != 0,
            6 => (self.dns | self.ipv6) != 0,
            7 => (self.physical | self.dns | self.ipv6 | self.lpd | self.ssdp | self.natpmp) != 0,
            8 => (self.physical | self.http | self.ip_probe) != 0,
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
            let [a, b, c, d, e, f, g, h] = addr.segments();
            let ula = a == 0xfd00
                && b == 0x200
                && matches!(c, 1 | 2 | 0x11 | 0x12 | 0x21 | 0x22)
                && (d | e | f | g) == 0
                && h == 0x20;
            ula || addr.is_loopback() || (a & 0xffc0) == 0xfe80
        }
    }
}

fn is_dht(bytes: &[u8]) -> bool {
    bytes.starts_with(b"d")
        && [b"1:y1:q", b"1:y1:r", b"1:y1:e"]
            .into_iter()
            .any(|kind| bytes.windows(kind.len()).any(|w| w == kind))
}

#[cfg(target_os = "linux")]
pub fn capture(
    duration: std::time::Duration,
    private_hash: Option<&InfoHash>,
    ready: impl FnOnce() -> std::io::Result<()>,
) -> std::io::Result<Traffic> {
    use nix::net::if_::if_nametoindex;
    use nix::sys::socket::{
        AddressFamily, LinkAddr, SockFlag, SockProtocol, SockType, recvfrom, socket,
    };
    use std::{collections::BTreeMap, os::fd::AsRawFd as _, time::Instant};

    const PACKET_OUTGOING: u8 = 4;
    let mut roles = BTreeMap::new();
    for entry in nix::ifaddrs::getifaddrs()? {
        let addr = entry.address.and_then(|a| {
            a.as_sockaddr_in()
                .map(|v| IpAddr::V4(v.ip()))
                .or_else(|| a.as_sockaddr_in6().map(|v| IpAddr::V6(v.ip())))
        });
        if let Some(role) = addr.and_then(interface) {
            let idx = if_nametoindex(entry.interface_name.as_str())? as usize;
            roles.insert(idx, role);
        }
    }
    let flags = SockFlag::SOCK_CLOEXEC | SockFlag::SOCK_NONBLOCK;
    let proto = Some(SockProtocol::EthAll);
    let sock = socket(AddressFamily::Packet, SockType::Raw, flags, proto)?;
    let (mut buf, mut result) = (vec![0; 65_536], Traffic::default());
    ready()?;
    let start = Instant::now();
    while start.elapsed() < duration {
        match recvfrom::<LinkAddr>(sock.as_raw_fd(), &mut buf) {
            Ok((size, Some(link))) => {
                if let Some(&role) = roles.get(&link.ifindex())
                    && let Some(frame) = buf.get(..size).and_then(decode)
                {
                    let outgoing = link.pkttype() == PACKET_OUTGOING;
                    result.observe_packet(role, &frame, outgoing);
                    result.observe_dht(&frame, outgoing, private_hash);
                }
            }
            Ok((_, None)) => {}
            Err(nix::errno::Errno::EAGAIN | nix::errno::Errno::EINTR) => {
                std::thread::sleep(std::time::Duration::from_millis(5))
            }
            Err(error) => return Err(error.into()),
        }
    }
    Ok(result)
}
