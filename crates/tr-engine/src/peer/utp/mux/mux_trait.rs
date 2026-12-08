//! `UtpMux` trait implementation for the synchronous demultiplexer.

use std::net::{IpAddr, SocketAddr};

use super::Mux;
use crate::peer::utp::conn::{Connection, Outcome};
use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::{UtpConnectionId, UtpEvent, UtpMux};
use bytes::Bytes;

pub(super) fn handle_packet(mux: &mut Mux, source: SocketAddr, bytes: &[u8], now: u64) -> bool {
    if !mux.valid(source) {
        return false;
    }
    let Ok(packet) = Packet::decode(bytes) else {
        return false;
    };
    let backing = (!packet.payload.is_empty()).then(|| Bytes::copy_from_slice(bytes));
    handle_decoded(mux, source, packet, backing, now)
}

pub(super) fn handle_packet_bytes(
    mux: &mut Mux,
    source: SocketAddr,
    bytes: Bytes,
    now: u64,
) -> bool {
    let Ok(packet) = Packet::decode(&bytes) else {
        return false;
    };
    handle_decoded(mux, source, packet, Some(bytes.clone()), now)
}

fn handle_decoded(
    mux: &mut Mux,
    source: SocketAddr,
    packet: Packet<'_>,
    bytes: Option<Bytes>,
    now: u64,
) -> bool {
    if !mux.valid(source) {
        return false;
    }
    mux.now = mux.now.max(now);
    let cid = packet.header.connection_id;
    if let Some(&id) = mux.routes.get(&(source, cid)) {
        let accepts = mux
            .connections
            .get(&id)
            .is_some_and(|slot| match packet.header.kind {
                PacketKind::Reset => true,
                PacketKind::Syn => slot.incoming && slot.connection.send_cid == cid,
                _ => slot.connection.recv_cid == cid,
            });
        if accepts {
            let outcome = mux.apply(id, |conn, udp, tel, now, room| {
                let outcome = if let Some(bytes) = bytes {
                    conn.on_packet_bytes(bytes, tel, now, room)
                } else {
                    conn.on_packet(packet, tel, now, room)
                };
                if outcome == Outcome::Active {
                    conn.pump(udp, tel, now, room);
                }
                outcome
            });
            mux.report(id, outcome.unwrap_or(Outcome::Closed));
            return true;
        }
    }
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
        self.apply(conn_id, |conn, _, _, _, _| conn.read_drained());
        self.report(conn_id, Outcome::Active);
        self.apply(conn_id, Connection::issue_ack);
    }
}
