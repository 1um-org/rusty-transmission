//! NAT-PMP and PCP mappings through the selected IPv4 gateway.

use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use tokio::net::UdpSocket;
use tr_codec::ip::{IpAddr as CodecIp, IpCidr};

use super::DiscoveryPolicy;
use crate::error::EngineError;
use crate::net::IpFamily;

pub const GATEWAY_PORT: u16 = 5351;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gateway {
    interface: String,
    address: Ipv4Addr,
}

impl Gateway {
    pub fn interface(&self) -> &str {
        &self.interface
    }
    pub const fn address(&self) -> Ipv4Addr {
        self.address
    }
}

pub fn parse_proc_net_route(table: &str) -> Option<Gateway> {
    let (interface, gateway, _) = table
        .lines()
        .filter_map(default_route)
        .min_by_key(|row| row.2)?;
    let address = Ipv4Addr::from(gateway.to_le_bytes());
    let cgnat = IpCidr {
        addr: CodecIp::V4([100, 64, 0, 0]),
        prefix_len: 10,
    };
    if ["tun", "wg", "ppp"]
        .iter()
        .any(|p| interface.starts_with(p))
        || address.is_unspecified()
        || address.is_multicast()
        || address.is_broadcast()
        || cgnat.contains(CodecIp::V4(address.octets()))
    {
        return None;
    }
    Some(Gateway {
        interface: interface.into(),
        address,
    })
}

fn default_route(line: &str) -> Option<(&str, u32, u32)> {
    let mut fields = line.split_whitespace();
    let interface = fields.next()?;
    let destination = fields.next()?;
    let gateway = u32::from_str_radix(fields.next()?, 16).ok()?;
    let flags = u16::from_str_radix(fields.next()?, 16).ok()?;
    let metric = fields.nth(2)?.parse().ok()?;
    let mask = fields.next()?;
    (destination == "00000000" && mask == "00000000" && flags & 1 != 0 && flags & 0x200 == 0)
        .then_some((interface, if flags & 2 != 0 { gateway } else { 0 }, metric))
}

#[cfg(target_os = "linux")]
pub fn discover_gateway() -> Result<Option<Gateway>, EngineError> {
    Ok(parse_proc_net_route(&std::fs::read_to_string(
        "/proc/net/route",
    )?))
}

#[cfg(not(target_os = "linux"))]
pub fn discover_gateway() -> Result<Option<Gateway>, EngineError> {
    Ok(None)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transport {
    Tcp,
    Udp,
}
impl Transport {
    // NAT-PMP opcode and the IP protocol number used by PCP.
    const fn codes(self) -> (u8, u8) {
        match self {
            Self::Tcp => (2, 6),
            Self::Udp => (1, 17),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NatMapping {
    pub external_port: u16,
    pub lifetime: u32,
}

pub struct NatPmpClient {
    pub(super) socket: UdpSocket,
    pub(super) timeout: Duration,
}

impl NatPmpClient {
    pub async fn connect(
        gateway: &Gateway,
        local: Ipv4Addr,
        policy: DiscoveryPolicy,
        timeout: Duration,
    ) -> Result<Self, EngineError> {
        if !policy.allows_portmap(IpFamily::V4)
            || policy.bind_address(IpFamily::V4) != Some(IpAddr::V4(local))
        {
            return Err(EngineError::PrivacyBlocked(
                "NAT-PMP bind is disabled or does not match the policy".into(),
            ));
        }
        let socket = UdpSocket::bind(SocketAddrV4::new(local, 0)).await?;
        #[cfg(target_os = "linux")]
        socket.bind_device(Some(gateway.interface().as_bytes()))?;
        socket
            .connect(SocketAddrV4::new(gateway.address, GATEWAY_PORT))
            .await?;
        Ok(Self { socket, timeout })
    }

    pub async fn map(
        &self,
        transport: Transport,
        internal: u16,
        external: u16,
        lifetime: u32,
    ) -> Result<NatMapping, EngineError> {
        let message = encode_natpmp_map(transport, internal, external, lifetime);
        self.exchange(&message, internal, lifetime, |bytes| {
            decode_natpmp_map(bytes, transport, internal)
        })
        .await
    }

    pub async fn map_pcp(
        &self,
        transport: Transport,
        internal: u16,
        external: u16,
        lifetime: u32,
        nonce: [u8; 12],
    ) -> Result<NatMapping, EngineError> {
        let IpAddr::V4(local) = self.socket.local_addr()?.ip() else {
            return Err(protocol_error("expected an IPv4 PCP socket"));
        };
        let message = encode_pcp_map(transport, internal, external, lifetime, local, nonce);
        self.exchange(&message, internal, lifetime, |bytes| {
            decode_pcp_map(bytes, transport, internal, nonce)
        })
        .await
    }

    pub async fn unmap(
        &self,
        transport: Transport,
        internal: u16,
        external: u16,
    ) -> Result<(), EngineError> {
        self.map(transport, internal, external, 0).await.map(drop)
    }

    async fn exchange(
        &self,
        request: &[u8],
        internal: u16,
        lifetime: u32,
        decode: impl Fn(&[u8]) -> Result<NatMapping, EngineError>,
    ) -> Result<NatMapping, EngineError> {
        if internal == 0 {
            return Err(protocol_error("internal port must be nonzero"));
        }
        tokio::time::timeout(self.timeout, async {
            let mut delay = Duration::from_millis(250);
            let mut response = [0; 1100];
            loop {
                self.socket.send(request).await?;
                if let Ok(result) =
                    tokio::time::timeout(delay, self.socket.recv(&mut response)).await
                {
                    let bytes = response
                        .get(..result?)
                        .ok_or_else(|| protocol_error("invalid gateway reply length"))?;
                    let mapping = decode(bytes)?;
                    if (lifetime == 0) != (mapping.lifetime == 0) {
                        return Err(protocol_error(
                            "gateway reply has an unexpected mapping lifetime",
                        ));
                    }
                    return Ok(mapping);
                }
                delay = delay.saturating_mul(2);
            }
        })
        .await
        .map_err(|error| io::Error::new(ErrorKind::TimedOut, error))?
    }
}

pub fn encode_natpmp_map(
    transport: Transport,
    internal: u16,
    external: u16,
    lifetime: u32,
) -> [u8; 12] {
    packet(
        [0, transport.codes().0, 0, 0]
            .into_iter()
            .chain(internal.to_be_bytes())
            .chain(external.to_be_bytes())
            .chain(lifetime.to_be_bytes()),
    )
}

pub fn decode_natpmp_map(
    bytes: &[u8],
    transport: Transport,
    internal: u16,
) -> Result<NatMapping, EngineError> {
    let &[0, opcode, 0, 0, _, _, _, _, i0, i1, e0, e1, a, b, c, d] = bytes else {
        return Err(protocol_error("invalid NAT-PMP mapping response"));
    };
    if opcode != transport.codes().0 | 0x80 || internal != u16::from_be_bytes([i0, i1]) {
        return Err(protocol_error("unexpected NAT-PMP mapping response"));
    }
    let (external_port, lifetime) = (
        u16::from_be_bytes([e0, e1]),
        u32::from_be_bytes([a, b, c, d]),
    );
    Ok(NatMapping {
        external_port,
        lifetime,
    })
}

pub fn encode_pcp_map(
    transport: Transport,
    internal: u16,
    external: u16,
    lifetime: u32,
    local: Ipv4Addr,
    nonce: [u8; 12],
) -> [u8; 60] {
    packet(
        [2, 1, 0, 0]
            .into_iter()
            .chain(lifetime.to_be_bytes())
            .chain(local.to_ipv6_mapped().octets())
            .chain(nonce)
            .chain([transport.codes().1, 0, 0, 0])
            .chain(internal.to_be_bytes())
            .chain(external.to_be_bytes()),
    )
}

fn packet<const N: usize>(payload: impl IntoIterator<Item = u8>) -> [u8; N] {
    let mut packet = [0; N];
    packet.iter_mut().zip(payload).for_each(|(s, b)| *s = b);
    packet
}

pub fn decode_pcp_map(
    bytes: &[u8],
    transport: Transport,
    internal: u16,
    nonce: [u8; 12],
) -> Result<NatMapping, EngineError> {
    if bytes.len() < 60
        || !bytes.len().is_multiple_of(4)
        || bytes.get(..4) != Some(&[2, 0x81, 0, 0])
        || bytes.get(24..36) != Some(nonce.as_slice())
        || bytes.get(36) != Some(&transport.codes().1)
        || bytes.get(40..42) != Some(internal.to_be_bytes().as_slice())
    {
        return Err(protocol_error("invalid or refused PCP mapping response"));
    }
    let life = bytes.get(4..8).and_then(|v| <[u8; 4]>::try_from(v).ok());
    let ext = bytes.get(42..44).and_then(|v| <[u8; 2]>::try_from(v).ok());
    let (Some(life), Some(ext)) = (life, ext) else {
        return Err(protocol_error("missing PCP lifetime or external port"));
    };
    let (external_port, lifetime) = (u16::from_be_bytes(ext), u32::from_be_bytes(life));
    Ok(NatMapping {
        external_port,
        lifetime,
    })
}

fn protocol_error(message: &str) -> EngineError {
    io::Error::new(ErrorKind::InvalidData, message).into()
}
