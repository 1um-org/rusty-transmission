use std::future::poll_fn;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::task::{Context, Poll};

use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tr_codec::CodecError;

use crate::error::EngineError;
use crate::seams::UdpMode;
use crate::spawner::ReactorTasks;

use super::bind::{BindAddresses, SocketOptions, bind_udp};
use super::udp_errors::{is_transient, unsupported_family};
use super::{FamilyPolicy, IpFamily};

pub const UDP_TX_CAPACITY: usize = 2048;
const MAX_DATAGRAM: usize = 65_535;
const MAX_BATCH: usize = 64;

#[derive(Debug)]
pub struct UdpOutPacket {
    pub destination: SocketAddr,
    pub payload: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct UdpTx(mpsc::Sender<UdpOutPacket>);

impl UdpTx {
    pub fn channel() -> (Self, mpsc::Receiver<UdpOutPacket>) {
        let (tx, rx) = mpsc::channel(UDP_TX_CAPACITY);
        (Self(tx), rx)
    }

    pub fn try_send(&self, destination: SocketAddr, payload: &[u8]) -> bool {
        if payload.len() > MAX_DATAGRAM {
            return false;
        }
        let Ok(permit) = self.0.try_reserve() else {
            return false;
        };
        permit.send(UdpOutPacket {
            destination,
            payload: payload.to_vec(),
        });
        true
    }

    pub(crate) fn try_send_vec(&self, destination: SocketAddr, payload: Vec<u8>) -> bool {
        if payload.len() > MAX_DATAGRAM {
            return false;
        }
        let Ok(permit) = self.0.try_reserve() else {
            return false;
        };
        permit.send(UdpOutPacket { destination, payload });
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UdpProtocol {
    Dht,
    Tracker,
    Utp,
}

pub fn classify(packet: &[u8]) -> UdpProtocol {
    match packet {
        [b'd', ..] => UdpProtocol::Dht,
        [0, 0, 0, 0..=3, _, _, _, _, ..] => UdpProtocol::Tracker,
        _ => UdpProtocol::Utp,
    }
}

pub trait UdpMux {
    fn dht_packet(&mut self, source: SocketAddr, packet: &[u8]);
    fn tracker_packet(&mut self, source: SocketAddr, packet: &[u8]);
    fn utp_packet(&mut self, source: SocketAddr, packet: &[u8]) -> bool;
    fn issue_deferred_acks(&mut self);
}

pub struct DualUdpSockets {
    ipv4: Option<UdpSocket>,
    ipv6: Option<UdpSocket>,
    family: FamilyPolicy,
    mode: UdpMode,
}

impl DualUdpSockets {
    pub fn new(
        ipv4: Option<UdpSocket>,
        ipv6: Option<UdpSocket>,
        family: FamilyPolicy,
        mode: UdpMode,
    ) -> Self {
        Self {
            ipv4,
            ipv6: ipv6.filter(|_| family == FamilyPolicy::DualStack),
            family,
            mode,
        }
    }

    pub fn bind(
        addresses: BindAddresses,
        port: u16,
        options: SocketOptions,
        mode: UdpMode,
    ) -> Result<Self, EngineError> {
        let ipv4 = addresses
            .addr(IpFamily::V4, port)
            .map(|addr| bind_udp(addr, options))
            .transpose()?;
        let port = if port == 0 {
            ipv4.as_ref()
                .map(UdpSocket::local_addr)
                .transpose()?
                .map_or(port, |addr| addr.port())
        } else {
            port
        };
        let ipv6 = match addresses
            .addr(IpFamily::V6, port)
            .map(|addr| bind_udp(addr, options))
            .transpose()
        {
            Err(EngineError::Io(error))
                if !addresses.ipv6_explicit && unsupported_family(&error) =>
            {
                None
            }
            result => result?,
        };
        Ok(Self::new(ipv4, ipv6, addresses.family_policy(), mode))
    }

    pub fn start(
        self,
        mut hooks: impl UdpMux + Send + 'static,
        tasks: &mut ReactorTasks<Result<(), EngineError>>,
    ) -> Result<UdpTx, EngineError> {
        let (tx, mut rx) = UdpTx::channel();
        let mut buffer = vec![0; MAX_DATAGRAM];
        tasks
            .spawn(poll_fn(move |cx| {
                let mut utp = false;
                for socket in [self.ipv4.as_ref(), self.ipv6.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    utp |= self.receive(cx, socket, &mut hooks, &mut buffer)?;
                }
                if utp {
                    hooks.issue_deferred_acks();
                }
                for _ in 0..MAX_BATCH {
                    match rx.poll_recv(cx) {
                        Poll::Ready(Some(packet)) => self.send(packet),
                        Poll::Ready(None) => return Poll::Ready(Ok(())),
                        Poll::Pending => return Poll::Pending,
                    }
                }
                cx.waker().wake_by_ref();
                Poll::Pending
            }))
            .map_err(io::Error::other)?;
        Ok(tx)
    }

    pub fn local_addr(&self, family: IpFamily) -> io::Result<Option<SocketAddr>> {
        self.socket(family).map(UdpSocket::local_addr).transpose()
    }

    fn socket(&self, family: IpFamily) -> Option<&UdpSocket> {
        match family {
            IpFamily::V4 => self.ipv4.as_ref(),
            IpFamily::V6 => self.ipv6.as_ref(),
        }
    }

    fn send(&self, packet: UdpOutPacket) {
        if !self.family.allows_addr(packet.destination) {
            return;
        }
        let (dst, payload) = match self.mode {
            UdpMode::Kernel => (packet.destination, packet.payload),
            UdpMode::Relay(relay) if self.family.allows_addr(relay) => {
                let Ok(frame) = encode_relay_frame(packet.destination, &packet.payload) else {
                    return;
                };
                (relay, frame)
            }
            UdpMode::Relay(_) => return,
        };
        if let Some(socket) = self.socket(IpFamily::of(dst.ip()))
            && let Err(error) = socket.try_send_to(&payload, dst)
            && error.kind() != io::ErrorKind::WouldBlock
        {
            log::debug!("UDP send to {dst} failed: {error}");
        }
    }

    fn receive(
        &self,
        cx: &mut Context<'_>,
        socket: &UdpSocket,
        hooks: &mut impl UdpMux,
        buf: &mut [u8],
    ) -> io::Result<bool> {
        let mut utp = false;
        for _ in 0..MAX_BATCH {
            match socket.poll_recv_ready(cx) {
                Poll::Ready(Ok(())) => {}
                Poll::Ready(Err(error)) if is_transient(&error) => {
                    log::debug!("UDP readiness error: {error}");
                    break;
                }
                Poll::Ready(Err(error)) => return Err(error),
                Poll::Pending => return Ok(utp),
            }
            let (len, source) = match socket.try_recv_from(buf) {
                Ok(packet) => packet,
                Err(error) if is_transient(&error) => {
                    log::debug!("UDP recv error: {error}");
                    continue;
                }
                Err(error) => return Err(error),
            };
            if let Some(packet) = buf
                .get(..len)
                .and_then(|bytes| self.decode_inbound(source, bytes))
            {
                let (source, payload) = packet;
                match classify(payload) {
                    UdpProtocol::Dht => hooks.dht_packet(source, payload),
                    UdpProtocol::Tracker => hooks.tracker_packet(source, payload),
                    UdpProtocol::Utp => utp |= hooks.utp_packet(source, payload),
                }
            }
        }
        cx.waker().wake_by_ref();
        Ok(utp)
    }

    fn decode_inbound<'a>(
        &self,
        source: SocketAddr,
        bytes: &'a [u8],
    ) -> Option<(SocketAddr, &'a [u8])> {
        let (source, payload) = match self.mode {
            UdpMode::Kernel => (source, bytes),
            UdpMode::Relay(relay) if relay == source => decode_relay_frame(bytes).ok()?,
            UdpMode::Relay(_) => return None,
        };
        (self.family.allows_addr(source) && !payload.is_empty()).then_some((source, payload))
    }
}

/// Encodes the original destination (or source on receive), followed by the raw datagram.
pub fn encode_relay_frame(addr: SocketAddr, payload: &[u8]) -> Result<Vec<u8>, CodecError> {
    let header_len = if addr.is_ipv4() { 10 } else { 22 };
    if payload.len() > MAX_DATAGRAM - header_len {
        return Err(CodecError::TooLarge {
            max: MAX_DATAGRAM - header_len,
        });
    }
    let mut out = Vec::with_capacity(header_len + payload.len());
    out.extend_from_slice(b"TR\x01");
    match addr.ip() {
        IpAddr::V4(ip) => {
            out.push(4);
            out.extend_from_slice(&ip.octets());
        }
        IpAddr::V6(ip) => {
            out.push(6);
            out.extend_from_slice(&ip.octets());
        }
    }
    out.extend_from_slice(&addr.port().to_be_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

pub fn decode_relay_frame(bytes: &[u8]) -> Result<(SocketAddr, &[u8]), CodecError> {
    let [b'T', b'R', 1, family, tail @ ..] = bytes else {
        return Err(CodecError::Invalid("invalid UDP relay header".into()));
    };
    let (ip, tail) = match family {
        4 => tail
            .split_first_chunk::<4>()
            .map(|(&ip, tail)| (Ipv4Addr::from(ip).into(), tail)),
        6 => tail
            .split_first_chunk::<16>()
            .map(|(&ip, tail)| (Ipv6Addr::from(ip).into(), tail)),
        _ => {
            return Err(CodecError::Invalid(
                "invalid UDP relay address family".into(),
            ));
        }
    }
    .ok_or(CodecError::Truncated("UDP relay address"))?;
    let (&port, payload) = tail
        .split_first_chunk::<2>()
        .ok_or(CodecError::Truncated("UDP relay port"))?;
    Ok((SocketAddr::new(ip, u16::from_be_bytes(port)), payload))
}
