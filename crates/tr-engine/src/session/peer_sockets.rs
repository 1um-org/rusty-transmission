//! Binds the peer port's TCP listeners and UDP sockets as one set.
//!
//! With `peer_port: 0` the OS picks the IPv4 TCP port, and the other sockets must
//! reuse that number. It is only known to be free for IPv4 TCP, so a later bind can
//! hit `AddrInUse`; then the whole set is dropped and bound again from a fresh
//! ephemeral port. A fixed port fails on `AddrInUse` as before. Without TCP, the listener
//! that picked the port is closed at once.

use std::io;

use tr_codec::Port;

use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions};
use crate::net::udp_mux::DualUdpSockets;
use crate::seams::UdpMode;
use crate::session::listeners::TcpPeerListeners;

/// How many ephemeral port sets `peer_port: 0` tries before giving up.
pub const EPHEMERAL_ATTEMPTS: u32 = 16;

/// What to bind for the peer port.
#[derive(Clone, Copy)]
pub struct PeerBindPlan {
    pub addresses: BindAddresses,
    /// The `peer_port` setting; `None` binds nothing.
    pub requested: Option<u16>,
    pub tcp: bool,
    /// UDP socket options and mode; `None` binds no UDP sockets.
    pub udp: Option<(SocketOptions, UdpMode)>,
}

pub struct PeerSockets {
    pub tcp: Option<TcpPeerListeners>,
    pub port: Option<Port>,
    pub udp: Option<DualUdpSockets>,
}

impl PeerBindPlan {
    pub fn bind(&self) -> Result<PeerSockets, EngineError> {
        let ephemeral = self.requested == Some(0);
        retry_ephemeral(ephemeral, |_| self.bind_on(self.requested))
    }

    /// Binds one set; `port` overrides the requested port.
    pub fn bind_on(&self, port: Option<u16>) -> Result<PeerSockets, EngineError> {
        let (tcp, port) = match port {
            Some(port) if self.tcp || (port == 0 && self.udp.is_some()) => {
                let bound = TcpPeerListeners::bind(self.addresses, port, SocketOptions::default())?;
                let actual = bound
                    .local_addr(IpFamily::V4)?
                    .or(bound.local_addr(IpFamily::V6)?)
                    .ok_or_else(|| io::Error::other("missing TCP listener"))?
                    .port();
                (self.tcp.then_some(bound), Some(Port::new(actual)?))
            }
            Some(port) => (None, Port::new(port).ok()),
            None => (None, None),
        };
        let udp = match (port, self.udp) {
            (Some(port), Some((options, mode))) => Some(DualUdpSockets::bind(
                self.addresses,
                port.get(),
                options,
                mode,
            )?),
            _ => None,
        };
        Ok(PeerSockets { tcp, port, udp })
    }
}

/// Calls `bind` with attempt numbers from 1 and retries `AddrInUse` while `ephemeral`.
pub fn retry_ephemeral<T>(
    ephemeral: bool,
    mut bind: impl FnMut(u32) -> Result<T, EngineError>,
) -> Result<T, EngineError> {
    let mut attempt = 1;
    loop {
        match bind(attempt) {
            Err(error) if ephemeral && attempt < EPHEMERAL_ATTEMPTS && addr_in_use(&error) => {
                log::debug!("peer port set {attempt} unusable ({error}); trying another");
                attempt += 1;
            }
            result => return result,
        }
    }
}

fn addr_in_use(error: &EngineError) -> bool {
    matches!(error, EngineError::Io(error) if error.kind() == io::ErrorKind::AddrInUse)
}

#[cfg(test)]
#[path = "peer_sockets_tests.rs"]
mod tests;
