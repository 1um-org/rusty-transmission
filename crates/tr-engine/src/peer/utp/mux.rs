//! Synchronous uTP demultiplexer owned by the session reactor.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use crate::net::FamilyPolicy;
use crate::net::udp_mux::UdpTx;
use crate::peer::utp::conn::{Connection, Outcome};
use crate::peer::utp::pkt::{Header, Packet, PacketKind};
use crate::peer::utp::{
    MAX_UTP_CONNECTIONS, UTP_IN_FLIGHT_LIMIT, UtpCommand, UtpCommandRx, UtpCommandTx,
    UtpConnectionId, UtpEvent, UtpMux, UtpStream, command_channel,
};
use crate::seams::RngMode;

struct Slot {
    connection: Connection,
    stream: Option<UtpStream>,
    incoming: bool,
}

pub struct Mux {
    udp: UdpTx,
    commands: UtpCommandTx,
    family: FamilyPolicy,
    rng: RngMode,
    enabled: bool,
    connections: BTreeMap<UtpConnectionId, Slot>,
    routes: BTreeMap<(SocketAddr, u16), UtpConnectionId>,
    events: Vec<UtpEvent>,
    readable: BTreeSet<UtpConnectionId>,
    next_id: u64,
    buffered: usize,
    now: u64,
}

impl Mux {
    pub fn new(udp: UdpTx, family: FamilyPolicy, rng: RngMode) -> (Self, UtpCommandRx) {
        let (commands, rx) = command_channel();
        let mux = Self {
            udp,
            commands,
            family,
            rng,
            enabled: true,
            connections: BTreeMap::new(),
            routes: BTreeMap::new(),
            events: Vec::new(),
            readable: BTreeSet::new(),
            next_id: 0,
            buffered: 0,
            now: 0,
        };
        (mux, rx)
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn tick_delay(&mut self) -> io::Result<Duration> {
        if self.enabled {
            Self::next_tick_delay(&mut self.rng)
        } else {
            Ok(Duration::from_millis(2000 + self.rng.next_u64()? % 1001))
        }
    }

    pub fn connect(&mut self, remote: SocketAddr, now: u64) -> io::Result<UtpConnectionId> {
        if !self.enabled || !self.valid(remote) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "uTP endpoint is disabled",
            ));
        }
        self.now = self.now.max(now);
        let random = self.rng.next_u64()?;
        let cid = (0..=u16::MAX)
            .map(|offset| (random as u16).wrapping_add(offset))
            .find(|&cid| self.routes_free(remote, cid))
            .ok_or_else(|| io::Error::other("uTP connection IDs exhausted"))?;
        let id = self.insert(remote, cid, (random >> 16) as u16, None)?;
        self.tick_connection(id);
        Ok(id)
    }

    pub fn handle_packet(&mut self, source: SocketAddr, bytes: &[u8], now: u64) -> bool {
        if !self.valid(source) {
            return false;
        }
        let Ok(packet) = Packet::decode(bytes) else {
            return false;
        };
        self.now = self.now.max(now);
        let cid = packet.header.connection_id;
        if let Some(&id) = self.routes.get(&(source, cid)) {
            let accepts = self
                .connections
                .get(&id)
                .is_some_and(|slot| match packet.header.kind {
                    PacketKind::Reset => true,
                    PacketKind::Syn => slot.incoming && slot.connection.send_cid == cid,
                    _ => slot.connection.recv_cid == cid,
                });
            if accepts {
                let outcome =
                    self.apply(id, |conn, _, now, room| conn.on_packet(packet, now, room));
                self.report(id, outcome.unwrap_or(Outcome::Closed));
                return true;
            }
        }
        match packet.header.kind {
            PacketKind::Syn if self.enabled && self.routes_free(source, cid) => {
                if let Ok(seq) = self.rng.next_u64()
                    && let Ok(id) = self.insert(source, cid, seq as u16, Some(packet.header))
                {
                    self.report(id, Outcome::Connected);
                    self.apply(id, Connection::issue_ack);
                }
            }
            PacketKind::Syn | PacketKind::Reset => {}
            _ if self.enabled => {
                self.udp
                    .try_send(source, &Packet::reset_for(packet.header, self.now));
            }
            _ => {}
        }
        true
    }

    pub fn issue_deferred_acks(&mut self) {
        let room = UTP_IN_FLIGHT_LIMIT - self.buffered;
        for slot in self.connections.values_mut() {
            slot.connection.issue_ack(&self.udp, self.now, room);
        }
    }

    pub fn handle_command(
        &mut self,
        command: UtpCommand,
        now: u64,
    ) -> Result<(), (UtpCommand, io::Error)> {
        self.now = self.now.max(now);
        let id = command.conn_id;
        let result = self
            .apply(id, |conn, _, now, room| {
                conn.command(&command.command, now, room)
            })
            .unwrap_or_else(|| Err(io::ErrorKind::NotConnected.into()));
        if let Err(error) = result {
            return Err((command, error));
        }
        self.report(id, Outcome::Active);
        self.apply(id, Connection::issue_ack);
        Ok(())
    }

    pub const fn buffered(&self) -> usize {
        self.buffered
    }

    pub fn connection_count(&self) -> usize {
        self.connections.len()
    }

    fn valid(&self, remote: SocketAddr) -> bool {
        self.family.allows_addr(remote)
            && remote.port() != 0
            && !remote.ip().is_unspecified()
            && !remote.ip().is_multicast()
            && !matches!(remote, SocketAddr::V6(addr) if addr.ip().to_ipv4_mapped().is_some())
            && !matches!(remote, SocketAddr::V4(addr) if addr.ip().is_broadcast())
    }

    fn routes_free(&self, remote: SocketAddr, cid: u16) -> bool {
        [cid, cid.wrapping_add(1)]
            .iter()
            .all(|&id| !self.routes.contains_key(&(remote, id)))
    }

    fn insert(
        &mut self,
        remote: SocketAddr,
        cid: u16,
        seq: u16,
        incoming: Option<Header>,
    ) -> io::Result<UtpConnectionId> {
        if self.connections.len() >= MAX_UTP_CONNECTIONS || self.events.len() >= MAX_UTP_CONNECTIONS
        {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "uTP connection limit reached",
            ));
        }
        let id = UtpConnectionId(self.next_id);
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| io::Error::other("uTP handle IDs exhausted"))?;
        let (stream, feed) = UtpStream::channel(id, self.commands.clone());
        let connection = Connection::new(remote, cid, seq, incoming, feed, self.now);
        self.routes.insert((remote, connection.recv_cid), id);
        self.routes.insert((remote, connection.send_cid), id);
        self.connections.insert(
            id,
            Slot {
                connection,
                stream: Some(stream),
                incoming: incoming.is_some(),
            },
        );
        Ok(id)
    }

    fn apply<T>(
        &mut self,
        id: UtpConnectionId,
        step: impl FnOnce(&mut Connection, &UdpTx, u64, usize) -> T,
    ) -> Option<T> {
        let conn = &mut self.connections.get_mut(&id)?.connection;
        let before = conn.buffered();
        let result = step(
            conn,
            &self.udp,
            self.now,
            UTP_IN_FLIGHT_LIMIT - self.buffered,
        );
        self.buffered = self.buffered - before + conn.buffered();
        Some(result)
    }

    fn report(&mut self, id: UtpConnectionId, outcome: Outcome) {
        if matches!(outcome, Outcome::Active | Outcome::Connected) {
            if let Some(slot) = self.connections.get_mut(&id) {
                if outcome == Outcome::Connected
                    && let Some(stream) = slot.stream.take()
                {
                    self.events.push(UtpEvent::Connected {
                        stream,
                        remote: slot.connection.remote,
                        incoming: slot.incoming,
                    });
                }
                if slot.connection.deliver() {
                    self.readable.insert(id);
                }
            }
            return;
        }
        if let Some(slot) = self.connections.remove(&id) {
            let conn = slot.connection;
            self.routes.remove(&(conn.remote, conn.recv_cid));
            self.routes.remove(&(conn.remote, conn.send_cid));
            self.buffered -= conn.buffered();
            self.readable.remove(&id);
            self.events.push(match outcome {
                Outcome::Reset => UtpEvent::Reset(id),
                Outcome::TimedOut => UtpEvent::TimedOut(id),
                _ => UtpEvent::Closed(id),
            });
        }
    }

    fn tick_connection(&mut self, id: UtpConnectionId) {
        if let Some(outcome) = self.apply(id, Connection::tick) {
            self.report(id, outcome);
        }
    }
}

impl UtpMux for Mux {
    fn tick(&mut self, now_ms: u64) {
        self.now = self.now.max(now_ms);
        let ids: Vec<_> = self.connections.keys().copied().collect();
        for id in ids {
            self.tick_connection(id);
        }
    }

    fn drain_events(&mut self) -> Vec<UtpEvent> {
        let mut events = std::mem::take(&mut self.events);
        events.extend(
            std::mem::take(&mut self.readable)
                .into_iter()
                .map(UtpEvent::Readable),
        );
        events
    }

    fn utp_read_drained(&mut self, conn_id: UtpConnectionId) {
        self.apply(conn_id, |conn, _, _, _| conn.read_drained());
        self.report(conn_id, Outcome::Active);
        self.apply(conn_id, Connection::issue_ack);
    }
}
