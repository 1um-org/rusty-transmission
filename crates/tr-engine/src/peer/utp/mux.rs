//! Synchronous uTP demultiplexer owned by the session reactor.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use crate::net::FamilyPolicy;
use crate::net::udp_mux::UdpTx;
use crate::peer::utp::conn::{Connection, Outcome};
use crate::peer::utp::pkt::{Header, Packet, PacketKind};
use crate::peer::utp::{
    MAX_UTP_CONNECTIONS, UTP_IN_FLIGHT_LIMIT, UtpCommand, UtpCommandRx, UtpCommandTx,
    UtpConnectionId, UtpEvent, UtpMux as _, UtpStream, command_channel,
};
use crate::seams::RngMode;

mod helper;
mod mux_trait;
#[cfg(test)]
mod tests;
const MAX_HALF_OPEN_UTP: usize = 64;
use helper::{ResetLimiter, endpoint_valid};
use mux_trait::same_ip;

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
    dirty: BTreeSet<UtpConnectionId>,
    resets: ResetLimiter,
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
            dirty: BTreeSet::new(),
            resets: ResetLimiter::default(),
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
        self.handle_packet_bytes(source, Bytes::copy_from_slice(bytes), now)
    }

    pub fn handle_packet_bytes(&mut self, source: SocketAddr, bytes: Bytes, now: u64) -> bool {
        if !self.valid(source) {
            return false;
        }
        let Ok(packet) = Packet::decode(&bytes) else {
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
                let outcome = self.apply(id, |conn, udp, now, room| {
                    let outcome = conn.on_packet_bytes(bytes.clone(), now, room);
                    if outcome == Outcome::Active {
                        conn.pump(udp, now, room);
                    }
                    outcome
                });
                self.report(id, outcome.unwrap_or(Outcome::Closed));
                return true;
            }
        }
        match packet.header.kind {
            PacketKind::Syn
                if self.enabled && self.routes_free(source, cid) && self.half_open_free(source) =>
            {
                if let Ok(seq) = self.rng.next_u64()
                    && let Ok(id) = self.insert(source, cid, seq as u16, Some(packet.header))
                {
                    self.apply(id, Connection::issue_ack);
                }
            }
            PacketKind::Syn | PacketKind::Reset => {}
            _ if self.enabled && self.resets.allow(self.now) => {
                self.udp
                    .try_send_vec(source, Packet::reset_for(packet.header, self.now));
            }
            _ => {}
        }
        true
    }
    pub fn issue_deferred_acks(&mut self) {
        let room = UTP_IN_FLIGHT_LIMIT.saturating_sub(self.buffered);
        for id in std::mem::take(&mut self.dirty) {
            let Some(slot) = self.connections.get_mut(&id) else {
                continue;
            };
            slot.connection.issue_ack(&self.udp, self.now, room);
            if slot.connection.ack_wanted() {
                self.dirty.insert(id);
            }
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
            .apply(id, |conn, udp, now, room| {
                conn.command(&command.command, udp, now, room)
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
        self.family.allows_addr(remote) && endpoint_valid(remote)
    }

    fn half_open_free(&self, source: SocketAddr) -> bool {
        let mut total = 0;
        let mut per_ip = 0;
        for slot in self.connections.values().filter(|slot| slot.incoming && slot.stream.is_some()) {
            total += 1;
            per_ip += usize::from(same_ip(slot.connection.remote.ip(), source.ip()));
        }
        total < MAX_HALF_OPEN_UTP && per_ip < 4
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
            UTP_IN_FLIGHT_LIMIT.saturating_sub(self.buffered),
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
                let _ = slot.connection.deliver();
                if slot.connection.ack_wanted() {
                    self.dirty.insert(id);
                }
            }
        } else if let Some(slot) = self.connections.remove(&id) {
            let conn = slot.connection;
            self.routes.remove(&(conn.remote, conn.recv_cid));
            self.routes.remove(&(conn.remote, conn.send_cid));
            self.buffered -= conn.buffered();
            self.dirty.remove(&id);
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
