use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use tokio::time::{Instant, timeout_at};
use tr_codec::Port;

use super::DiscoveryPolicy;
use super::natpmp::{Gateway, NatMapping, NatPmpClient, Transport};
use super::telemetry::DiscoveryCounters;
use super::upnp::UpnpClient;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::seams::RngMode;
use crate::stats::telemetry::Telemetry;

pub const UNMAP_TIMEOUT: Duration = Duration::from_secs(2);
const DISCOVERY_TIMEOUT: Duration = Duration::from_secs(2);
const NAT_TIMEOUT: Duration = Duration::from_secs(8);
const RETRY: Duration = Duration::from_secs(60);
const NAT_LEASE: u32 = 3600;

pub struct Portmap {
    policy: DiscoveryPolicy,
    local: Ipv4Addr,
    port: Port,
    tcp: NatLease,
    udp: NatLease,
    upnp: UpnpLease,
    counters: DiscoveryCounters,
}

impl Portmap {
    pub fn new(
        policy: DiscoveryPolicy,
        port: Port,
        rng: &mut RngMode,
    ) -> Result<Self, EngineError> {
        if !policy.allows_portmap(IpFamily::V4) {
            return Err(EngineError::PrivacyBlocked(
                "port mapping requires an enabled IPv4 bind".into(),
            ));
        }
        let Some(IpAddr::V4(local)) = policy.bind_address(IpFamily::V4) else {
            return Err(EngineError::PrivacyBlocked(
                "port mapping IPv4 bind is unavailable".into(),
            ));
        };
        Ok(Self {
            policy,
            local,
            port,
            tcp: NatLease::new(Transport::Tcp, rng)?,
            udp: NatLease::new(Transport::Udp, rng)?,
            upnp: UpnpLease {
                client: None,
                tcp: false,
                udp: false,
                due: Instant::now(),
            },
            counters: DiscoveryCounters::default(),
        })
    }

    /// Pulses due leases. Pass only the current gateway returned by the route guard.
    pub async fn pulse(&mut self, gateway: Option<&Gateway>) {
        let port = self.port.get();
        let (tcp, udp, upnp) = tokio::join!(
            self.tcp.pulse(gateway, self.policy, self.local, port),
            self.udp.pulse(gateway, self.policy, self.local, port),
            self.upnp.pulse(self.policy, self.local, port),
        );
        for ok in [tcp, udp].into_iter().flatten() {
            self.counters.portmap(false, ok);
        }
        if let Some(ok) = upnp {
            self.counters.portmap(true, ok);
        }
    }

    pub fn drain_telemetry(&mut self, out: &mut Telemetry) {
        self.counters.drain_telemetry(out);
    }

    pub fn next_pulse(&self) -> Instant {
        self.tcp.due.min(self.udp.due).min(self.upnp.due)
    }

    pub fn advertised_port(&self) -> Option<Port> {
        self.tcp
            .external(Instant::now())
            .and_then(|port| Port::new(port).ok())
            .or_else(|| self.upnp.tcp.then_some(self.port))
    }

    pub async fn shutdown(self, deadline: Instant) -> bool {
        let port = self.port.get();
        shutdown_within(deadline, async {
            let (tcp, udp, upnp) = tokio::join!(
                self.tcp.unmap(port),
                self.udp.unmap(port),
                self.upnp.unmap(port)
            );
            tcp && udp && upnp
        })
        .await
    }

    #[cfg(test)]
    pub(crate) async fn with_test_tcp_lease(
        policy: DiscoveryPolicy,
        port: Port,
        target: std::net::SocketAddrV4,
    ) -> Result<Self, EngineError> {
        let bind = std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0);
        let sock = tokio::net::UdpSocket::bind(bind).await?;
        sock.connect(target).await?;
        let mut pm = Self::new(policy, port, &mut RngMode::Seeded(1))?;
        pm.tcp.client = Some(NatPmpClient {
            socket: sock,
            timeout: Duration::from_secs(1),
        });
        pm.tcp.mapping = Some(NatMapping {
            external_port: port.get(),
            lifetime: NAT_LEASE,
        });
        pm.tcp.expires = Instant::now() + Duration::from_secs(u64::from(NAT_LEASE));
        Ok(pm)
    }
}

pub(super) async fn shutdown_within(deadline: Instant, unmap: impl Future<Output = bool>) -> bool {
    timeout_at(deadline.min(Instant::now() + UNMAP_TIMEOUT), unmap)
        .await
        .unwrap_or(false)
}

struct NatLease {
    client: Option<NatPmpClient>,
    target: Option<Gateway>,
    mapping: Option<NatMapping>,
    due: Instant,
    expires: Instant,
    transport: Transport,
    nonce: [u8; 12],
    pcp: bool,
}

impl NatLease {
    fn new(transport: Transport, rng: &mut RngMode) -> Result<Self, EngineError> {
        let mut nonce = [0; 12];
        rng.fill_bytes(&mut nonce)?;
        let now = Instant::now();
        Ok(Self {
            client: None,
            target: None,
            mapping: None,
            due: now,
            expires: now,
            transport,
            nonce,
            pcp: false,
        })
    }

    fn external(&self, now: Instant) -> Option<u16> {
        self.mapping
            .as_ref()
            .filter(|_| now < self.expires)
            .map(|mapping| mapping.external_port)
    }

    async fn pulse(
        &mut self,
        gateway: Option<&Gateway>,
        policy: DiscoveryPolicy,
        local: Ipv4Addr,
        port: u16,
    ) -> Option<bool> {
        let now = Instant::now();
        if gateway != self.target.as_ref() {
            let _ = shutdown_within(now + UNMAP_TIMEOUT, self.unmap(port)).await;
            self.client = None;
            self.mapping = None;
            self.target = gateway.cloned();
            self.pcp = false;
        } else if now < self.due {
            return None;
        }
        self.due = now + RETRY;
        let gateway = gateway?;
        if self.client.is_none() {
            self.client = NatPmpClient::connect(gateway, local, policy, NAT_TIMEOUT)
                .await
                .ok();
        }
        let Some(client) = &self.client else {
            return Some(false);
        };
        let external = self.external(now).unwrap_or(port);
        let mapping = if self.pcp {
            client
                .map_pcp(self.transport, port, external, NAT_LEASE, self.nonce)
                .await
        } else {
            match client.map(self.transport, port, external, NAT_LEASE).await {
                Ok(mapping) => Ok(mapping),
                Err(_) if self.mapping.is_none() => {
                    let mapped = client
                        .map_pcp(self.transport, port, external, NAT_LEASE, self.nonce)
                        .await;
                    self.pcp = mapped.is_ok();
                    mapped
                }
                Err(error) => Err(error),
            }
        };
        let ok = mapping.is_ok();
        if let Ok(mapping) = mapping {
            let now = Instant::now();
            self.expires = now + Duration::from_secs(u64::from(mapping.lifetime));
            self.due = now + Duration::from_secs(u64::from((mapping.lifetime / 2).max(1)));
            self.mapping = Some(mapping);
        }
        Some(ok)
    }

    async fn unmap(&self, port: u16) -> bool {
        let (Some(client), Some(mapping)) = (&self.client, &self.mapping) else {
            return true;
        };
        if self.pcp {
            client
                .map_pcp(self.transport, port, mapping.external_port, 0, self.nonce)
                .await
                .is_ok()
        } else {
            client
                .unmap(self.transport, port, mapping.external_port)
                .await
                .is_ok()
        }
    }
}

struct UpnpLease {
    client: Option<UpnpClient>,
    tcp: bool,
    udp: bool,
    due: Instant,
}

impl UpnpLease {
    async fn pulse(&mut self, policy: DiscoveryPolicy, local: Ipv4Addr, port: u16) -> Option<bool> {
        if Instant::now() < self.due {
            return None;
        }
        self.due = Instant::now() + RETRY;
        if self.client.is_none() {
            self.client = UpnpClient::discover(local, policy, DISCOVERY_TIMEOUT)
                .await
                .ok()
                .flatten();
        }
        let Some(client) = &self.client else {
            return Some(false);
        };
        let (tcp, udp) = tokio::join!(
            client.map(Transport::Tcp, port, port, 0),
            client.map(Transport::Udp, port, port, 0),
        );
        if !self.tcp && !self.udp && tcp.is_err() && udp.is_err() {
            self.client = None;
        }
        self.tcp |= tcp.is_ok();
        self.udp |= udp.is_ok();
        Some(tcp.is_ok() || udp.is_ok())
    }

    async fn unmap(&self, port: u16) -> bool {
        let Some(client) = &self.client else {
            return true;
        };
        let (tcp, udp) = tokio::join!(
            async { !self.tcp || client.unmap(Transport::Tcp, port).await.is_ok() },
            async { !self.udp || client.unmap(Transport::Udp, port).await.is_ok() },
        );
        tcp && udp
    }
}
