use std::future::Future;
use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use tokio::time::{Instant, timeout_at};
use tr_codec::Port;

use super::DiscoveryPolicy;
use super::natpmp::{Gateway, NatMapping, NatPmpClient, Transport};
use super::telemetry::DiscoveryCounters;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::seams::RngMode;
use crate::stats::telemetry::Telemetry;

pub const UNMAP_TIMEOUT: Duration = Duration::from_secs(2);
const DISCOVERY_TIMEOUT: Duration = Duration::from_secs(2);
const NAT_TIMEOUT: Duration = Duration::from_secs(8);
const RETRY: Duration = Duration::from_secs(60);
const NAT_LEASE: u32 = 3600;

#[path = "portmap_upnp.rs"]
mod portmap_upnp;
use portmap_upnp::UpnpLease;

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
        self.record(&[tcp, udp].concat(), &upnp);
    }

    /// Folds per-request outcomes: `nat` for NAT-PMP/PCP, `upnp` for each UPnP transport mapping.
    fn record(&mut self, nat: &[bool], upnp: &[bool]) {
        for &ok in nat {
            self.counters.portmap(false, ok);
        }
        for &ok in upnp {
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

    /// One result per request actually sent; a failed NAT-PMP request that falls back to PCP
    /// yields `[false, pcp_ok]`, and PCP outcomes count under the NAT-PMP schema slot.
    async fn pulse(
        &mut self,
        gateway: Option<&Gateway>,
        policy: DiscoveryPolicy,
        local: Ipv4Addr,
        port: u16,
    ) -> Vec<bool> {
        let now = Instant::now();
        if gateway != self.target.as_ref() {
            let _ = shutdown_within(now + UNMAP_TIMEOUT, self.unmap(port)).await;
            self.client = None;
            self.mapping = None;
            self.target = gateway.cloned();
            self.pcp = false;
        } else if now < self.due {
            return Vec::new();
        }
        self.due = now + RETRY;
        let Some(gateway) = gateway else {
            return Vec::new();
        };
        if self.client.is_none() {
            self.client = NatPmpClient::connect(gateway, local, policy, NAT_TIMEOUT)
                .await
                .ok();
        }
        self.map_once(port, now).await
    }

    async fn map_once(&mut self, port: u16, now: Instant) -> Vec<bool> {
        let Some(client) = &self.client else {
            return vec![false];
        };
        let external = self.external(now).unwrap_or(port);
        let mut outcomes = Vec::new();
        let mapping = if self.pcp {
            client
                .map_pcp(self.transport, port, external, NAT_LEASE, self.nonce)
                .await
        } else {
            match client.map(self.transport, port, external, NAT_LEASE).await {
                Ok(mapping) => Ok(mapping),
                Err(_) if self.mapping.is_none() => {
                    outcomes.push(false);
                    let mapped = client
                        .map_pcp(self.transport, port, external, NAT_LEASE, self.nonce)
                        .await;
                    self.pcp = mapped.is_ok();
                    mapped
                }
                Err(error) => Err(error),
            }
        };
        outcomes.push(mapping.is_ok());
        if let Ok(mapping) = mapping {
            let now = Instant::now();
            self.expires = now + Duration::from_secs(u64::from(mapping.lifetime));
            self.due = now + Duration::from_secs(u64::from((mapping.lifetime / 2).max(1)));
            self.mapping = Some(mapping);
        }
        outcomes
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

#[cfg(test)]
#[path = "portmap_outcome_tests.rs"]
mod outcome_tests;
