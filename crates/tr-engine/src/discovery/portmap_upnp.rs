//! UPnP lease state for the port mapper.

use std::net::Ipv4Addr;

use tokio::time::Instant;

use super::{DISCOVERY_TIMEOUT, RETRY};
use crate::discovery::DiscoveryPolicy;
use crate::discovery::natpmp::Transport;
use crate::discovery::upnp::UpnpClient;

pub(super) struct UpnpLease {
    pub(super) client: Option<UpnpClient>,
    pub(super) tcp: bool,
    pub(super) udp: bool,
    pub(super) due: Instant,
}

impl UpnpLease {
    /// One result per attempted transport mapping (TCP, then UDP); a failed discovery is one error.
    pub(super) async fn pulse(
        &mut self,
        policy: DiscoveryPolicy,
        local: Ipv4Addr,
        port: u16,
    ) -> Vec<bool> {
        if Instant::now() < self.due {
            return Vec::new();
        }
        self.due = Instant::now() + RETRY;
        if self.client.is_none() {
            self.client = UpnpClient::discover(local, policy, DISCOVERY_TIMEOUT)
                .await
                .ok()
                .flatten();
        }
        let Some(client) = &self.client else {
            return vec![false];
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
        vec![tcp.is_ok(), udp.is_ok()]
    }

    pub(super) async fn unmap(&self, port: u16) -> bool {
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
