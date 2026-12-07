//! Bounded local tracker and uTP peer fixtures for the relay transport.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};

use tokio::net::UdpSocket;
use tokio::sync::watch;
use tr_codec::wire::bt_msg::{self, BtMsg};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::wire::tracker_dht::{
    UDP_ACTION_ANNOUNCE, UDP_ACTION_CONNECT, UDP_ACTION_SCRAPE, UDP_CONNECT_MAGIC,
};
use tr_codec::{CompactAddr, InfoHash, PeerId, SocketAddr4};
use tr_engine::net::udp_mux::{decode_relay_frame, encode_relay_frame};
use tr_engine::peer::utp::pkt::{Header, Packet, PacketKind};

use crate::HarnessError;
use crate::bench::error;
use crate::udp_relay::{Datagram, Faults, RelayQueue};

pub(super) const TRACKER: SocketAddr =
    SocketAddr::V4(std::net::SocketAddrV4::new(Ipv4Addr::LOCALHOST, 6969));
const TRACKER_CONNECTION: u64 = 20_261_115;
const FIRST_PORT: u16 = 6200;
const PEER_SEQ: u16 = 123;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct RelayStats {
    pub(super) announces: u64,
    pub(super) decode_errors: u64,
}

fn peer_ip(offset: usize) -> [u8; 4] {
    [127, 0, 1 + (offset / 254) as u8, 1 + (offset % 254) as u8]
}

pub(super) async fn relay_traffic(
    socket: UdpSocket,
    peers: usize,
    mut phases: watch::Receiver<u64>,
    stats: watch::Sender<RelayStats>,
) -> Result<(), HarnessError> {
    let started = tokio::time::Instant::now();
    let mut queue = RelayQueue::new(Faults::default(), 20_261_115)?;
    let mut bytes = [0; 4096];
    let mut phase = 0;
    let mut routes = BTreeMap::new();
    let mut counts = RelayStats::default();
    loop {
        while let Some(packet) = queue.pop_due(started.elapsed()) {
            socket.send_to(&packet.payload, packet.destination).await?;
        }
        let next = queue.next_due().map(|due| started + due);
        tokio::select! {
            change = phases.changed() => {
                change.map_err(error)?;
                phase = *phases.borrow_and_update();
                queue = RelayQueue::new(Faults {drop_per_mille:25,reorder_per_mille:80,jitter_ms:17,..Faults::default()},20_261_115 + phase)?;
            }
            receive = socket.recv_from(&mut bytes) => {
                let (length, engine) = receive?;
                let Some(raw) = bytes.get(..length) else { continue };
                let prev = counts;
                let Ok((remote, wire)) = decode_relay_frame(raw) else {
                    counts.decode_errors += 1;
                    stats.send_replace(counts);
                    continue;
                };
                let reply = relay_reply(remote, wire, peers, phase, &mut routes, &mut counts);
                if counts != prev {
                    stats.send_replace(counts);
                }
                let Some(reply) = reply else { continue };
                queue.enqueue(started.elapsed(), Datagram { destination:engine, payload:encode_relay_frame(remote, &reply).map_err(error)? });
            }
            _ = async { if let Some(next) = next { tokio::time::sleep_until(next).await } else { std::future::pending().await } } => {}
        }
    }
}

fn relay_reply(
    remote: SocketAddr,
    wire: &[u8],
    peers: usize,
    phase: u64,
    routes: &mut BTreeMap<InfoHash, usize>,
    counts: &mut RelayStats,
) -> Option<Vec<u8>> {
    if remote == TRACKER {
        return if phase % 4 == 1 {
            None
        } else {
            tracker_reply(wire, peers, routes, counts)
        };
    }
    let offset = usize::from(remote.port().checked_sub(FIRST_PORT)?);
    if offset >= peers || remote.ip() != Ipv4Addr::from(peer_ip(offset)) {
        return None;
    }
    match Packet::decode(wire) {
        Ok(packet) => peer_reply(remote, packet),
        Err(_) => {
            counts.decode_errors += 1;
            None
        }
    }
}

fn tracker_reply(
    wire: &[u8],
    peers: usize,
    routes: &mut BTreeMap<InfoHash, usize>,
    counts: &mut RelayStats,
) -> Option<Vec<u8>> {
    let connection = u64::from_be_bytes(wire.get(..8)?.try_into().ok()?);
    let action = u32::from_be_bytes(wire.get(8..12)?.try_into().ok()?);
    let tx = wire.get(12..16)?;
    let mut reply = [action.to_be_bytes().as_slice(), tx].concat();
    match action {
        UDP_ACTION_CONNECT if connection == UDP_CONNECT_MAGIC => {
            reply.extend(TRACKER_CONNECTION.to_be_bytes());
        }
        UDP_ACTION_ANNOUNCE if connection == TRACKER_CONNECTION && wire.len() >= 98 => {
            let hash = InfoHash::from_bytes(wire.get(16..36)?.try_into().ok()?);
            let slot = routes.len() * 2;
            let slot = if let Some(slot) = routes.get(&hash) {
                *slot
            } else {
                if slot + 1 >= peers {
                    return None;
                }
                routes.insert(hash, slot);
                slot
            };
            counts.announces += 1;
            let addresses = [slot, slot + 1].map(|offset| SocketAddr4 {
                ip: peer_ip(offset),
                port: FIRST_PORT + offset as u16,
            });
            for value in [20_u32, 1, 0] {
                reply.extend(value.to_be_bytes());
            }
            reply.extend(CompactAddr::encode_v4(&addresses));
        }
        UDP_ACTION_SCRAPE if connection == TRACKER_CONNECTION => {
            let (hashes, tail) = wire.get(16..)?.as_chunks::<20>();
            if !tail.is_empty() || hashes.len() > 100 {
                return None;
            }
            for _ in hashes {
                for value in [0_u32, 0, 1] {
                    reply.extend(value.to_be_bytes());
                }
            }
        }
        _ => return None,
    }
    Some(reply)
}

fn peer_reply(remote: SocketAddr, packet: Packet<'_>) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    let (kind, connection_id) = match packet.header.kind {
        PacketKind::Syn => (PacketKind::State, packet.header.connection_id),
        PacketKind::Data | PacketKind::Fin => {
            let cid = packet.header.connection_id.wrapping_sub(1);
            if let Ok(bt) = decode_bt_handshake(packet.payload) {
                let id = PeerId::from_bytes([remote.port() as u8; 20]);
                data.extend(encode_bt_handshake(
                    BtHandshakeFlags::default(),
                    &bt.info_hash,
                    &id,
                ));
                bt_msg::encode(&BtMsg::Interested, &mut data).ok()?;
            }
            let kind = if data.is_empty() {
                PacketKind::State
            } else {
                PacketKind::Data
            };
            (kind, cid)
        }
        PacketKind::State | PacketKind::Reset => return None,
    };
    Packet {
        header: Header {
            kind,
            connection_id,
            seq: PEER_SEQ,
            ack: packet.header.seq,
            window: 16_384,
            ..packet.header
        },
        sack: &[],
        payload: &data,
    }
    .encode(1402)
    .ok()
}

#[cfg(test)]
mod tests {
    use tr_codec::wire::tracker_dht::{UdpAnnounceReq, UdpEvent, UdpFamily, UdpResponse};

    use super::*;

    #[test]
    fn soak_relay_assigns_two_distinct_peers_per_torrent() -> Result<(), HarnessError> {
        let mut routes = BTreeMap::new();
        let mut counts = RelayStats::default();
        let mut endpoints = Vec::new();
        let mut ips = Vec::new();
        for tag in 0..100_u8 {
            let request = UdpAnnounceReq {
                conn_id: TRACKER_CONNECTION,
                tid: u32::from(tag),
                info_hash: InfoHash::from_bytes([tag; 20]),
                peer_id: PeerId::from_bytes([77; 20]),
                down: 0,
                left: 16_384,
                up: 0,
                event: UdpEvent::Started,
                ip_v4: 0,
                key: 0,
                num_want: 2,
                port: 6881,
            };
            let request = request.encode();
            let reply = tracker_reply(&request, 200, &mut routes, &mut counts)
                .ok_or_else(|| error("missing soak tracker reply"))?;
            assert_eq!(
                tracker_reply(&request, 200, &mut routes, &mut counts),
                Some(reply.clone())
            );
            let UdpResponse::Announce { tid, peers, .. } =
                UdpResponse::decode(&reply, UdpFamily::V4).map_err(error)?
            else {
                return Err(error("unexpected soak tracker response"));
            };
            assert_eq!(tid, u32::from(tag));
            let [CompactAddr::V4(first), CompactAddr::V4(second)] = peers.as_slice() else {
                return Err(error("expected 2 soak IPv4 peers"));
            };
            assert_ne!(first.ip, second.ip);
            ips.extend([first.ip, second.ip]);
            endpoints.extend(peers);
        }
        assert_eq!(counts.announces, 200);
        assert_eq!(counts.decode_errors, 0);
        ips.sort_unstable();
        ips.dedup();
        assert_eq!(ips.len(), 200);
        endpoints.sort_unstable();
        endpoints.dedup();
        assert_eq!(endpoints.len(), 200);
        let peer1 = SocketAddr::new(Ipv4Addr::new(127, 0, 1, 2).into(), FIRST_PORT + 1);
        assert!(relay_reply(peer1, b"bad", 200, 0, &mut routes, &mut counts).is_none());
        assert_eq!(counts.decode_errors, 1);
        Ok(())
    }
}
