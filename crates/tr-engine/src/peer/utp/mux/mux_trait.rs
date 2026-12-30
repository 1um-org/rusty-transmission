//! `UtpMux` trait implementation for the synchronous demultiplexer.

use std::net::{IpAddr, SocketAddr};

use super::Mux;
use crate::peer::utp::conn::{Connection, Outcome};
use crate::peer::utp::pkt::{Header, Packet, PacketKind};
use crate::peer::utp::{UtpConnectionId, UtpEvent, UtpMux};
use bytes::Bytes;

pub(super) fn handle_packet_bytes(
    mux: &mut Mux,
    source: SocketAddr,
    bytes: Bytes,
    now: u64,
) -> bool {
    if !mux.valid(source) {
        return false;
    }
    // A bad extension chain still names a connection, which is then closed.
    let (header, packet) = match Packet::decode(&bytes) {
        Ok(packet) => (packet.header, Some(packet)),
        Err(_) => match Header::decode(&bytes) {
            Ok((header, ..)) => (header, None),
            Err(_) => return false,
        },
    };
    let cid = header.connection_id;
    if let Some(&id) = mux.routes.get(&(source, cid)) {
        let accepts = mux
            .connections
            .get(&id)
            .is_some_and(|slot| match header.kind {
                PacketKind::Reset => true,
                PacketKind::Syn => slot.incoming && slot.connection.send_cid == cid,
                _ => slot.connection.recv_cid == cid,
            });
        if accepts {
            mux.now = mux.now.max(now);
            let outcome = if let Some(packet) = packet {
                mux.apply(id, |conn, udp, tel, now, room| {
                    let outcome = conn.on_packet(packet, &bytes, tel, now, room);
                    if outcome == Outcome::Active {
                        conn.pump(udp, tel, now, room);
                    }
                    outcome
                })
            } else {
                mux.telemetry.malformed_closes = mux.telemetry.malformed_closes.saturating_add(1);
                Some(Outcome::Closed)
            };
            mux.report(id, outcome.unwrap_or(Outcome::Closed));
            return true;
        }
    }
    let Some(packet) = packet else {
        return false;
    };
    mux.now = mux.now.max(now);
    match packet.header.kind {
        PacketKind::Syn
            if mux.enabled && mux.routes_free(source, cid) && mux.half_open_free(source) =>
        {
            if let Ok(seq) = mux.rng.next_u64()
                && let Ok(id) = mux.insert(source, cid, seq as u16, Some(packet.header))
            {
                mux.apply(id, Connection::issue_ack);
            }
        }
        PacketKind::Syn | PacketKind::Reset => {}
        _ if mux.enabled && mux.resets.allow(mux.now) => {
            mux.udp
                .try_send_vec(source, Packet::reset_for(packet.header, mux.now));
        }
        _ => {}
    }
    true
}

pub(super) fn same_ip(left: IpAddr, right: IpAddr) -> bool {
    left == right
        || match (left, right) {
            (IpAddr::V4(v4), IpAddr::V6(v6)) | (IpAddr::V6(v6), IpAddr::V4(v4)) => {
                v6.to_ipv4() == Some(v4)
            }
            _ => false,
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
        std::mem::take(&mut self.events)
    }

    fn utp_read_drained(&mut self, conn_id: UtpConnectionId) {
        self.apply(conn_id, |conn, _, _, _, _| conn.read_drained_quiet());
        self.report(conn_id, Outcome::Active);
        self.apply(conn_id, Connection::issue_ack);
    }
}
