//! Raw BEP 15 datagrams and optional outbound fixture delay/drop.

use std::io;
use std::net::SocketAddr;
use std::path::Path;

use serde::Deserialize;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::time::Instant;
use tr_codec::InfoHash;
use tr_codec::wire::tracker_dht::{
    UDP_ACTION_ANNOUNCE, UDP_ACTION_CONNECT, UDP_ACTION_SCRAPE, UDP_CONNECT_MAGIC,
};

use crate::udp_relay::{Datagram, Disposition, Faults, RelayQueue};

use super::HttpEvent;
use super::tracker::{Announce, Event, INTERVAL, MAX_RETURNED, Tracker, compact_v4};

const CONNECTION_ID: u64 = 0x531e_6239_4fc7_2041;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Profile {
    seed: u64,
    drop_per_mille: Option<u16>,
    reorder_per_mille: Option<u16>,
    reorder_delay_ms: Option<u32>,
    jitter_ms: Option<u32>,
}

impl Profile {
    fn load(root: &Path) -> io::Result<RelayQueue> {
        let profile: Self = match std::fs::read(root.join("tracker-faults")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(error) => return Err(error),
        };
        let defaults = Faults::default();
        RelayQueue::new(
            Faults {
                drop_per_mille: profile.drop_per_mille.unwrap_or(defaults.drop_per_mille),
                reorder_per_mille: profile
                    .reorder_per_mille
                    .unwrap_or(defaults.reorder_per_mille),
                reorder_delay_ms: profile
                    .reorder_delay_ms
                    .unwrap_or(defaults.reorder_delay_ms),
                jitter_ms: profile.jitter_ms.unwrap_or(defaults.jitter_ms),
            },
            profile.seed,
        )
    }
}

pub(super) async fn run(
    socket: UdpSocket,
    mut http: mpsc::Receiver<HttpEvent>,
    mut tracker: Tracker,
    root: &Path,
) -> io::Result<()> {
    let mut relay = Profile::load(root)?;
    let started = Instant::now();
    let mut bytes = [0; 4096];
    loop {
        while let Some(packet) = relay.pop_due(started.elapsed()) {
            socket.send_to(&packet.payload, packet.destination).await?;
        }
        let deadline = relay.next_due().map(|due| started + due);
        tokio::select! {
            event = http.recv() => {
                let event = event.ok_or_else(|| io::Error::other("tracker HTTP listener stopped"))?;
                let reply = tracker.http(&event);
                let _ = event.reply.send(reply);
            }
            read = socket.recv_from(&mut bytes) => {
                let (len, destination) = read?;
                if let Some(bytes) = bytes.get(..len)
                    && let Some(payload) = answer(&mut tracker, bytes, destination)
                {
                    let now = started.elapsed();
                    let packet = Datagram { destination, payload };
                    match relay.enqueue(now, packet) {
                        Disposition::Dropped | Disposition::Full => tracker.record("udp_dropped"),
                        Disposition::Scheduled(due) if due > now => tracker.record("udp_delayed"),
                        Disposition::Scheduled(_) => {}
                    }
                }
            }
            _ = wait_until(deadline) => {}
        }
    }
}

async fn wait_until(deadline: Option<Instant>) {
    if let Some(deadline) = deadline {
        tokio::time::sleep_until(deadline).await;
    } else {
        std::future::pending().await
    }
}

fn answer(tracker: &mut Tracker, packet: &[u8], source: SocketAddr) -> Option<Vec<u8>> {
    let connection = u64::from_be_bytes(at(packet, 0)?);
    let action = u32::from_be_bytes(at(packet, 8)?);
    let transaction: [u8; 4] = at(packet, 12)?;
    let mut reply = Vec::new();
    reply.extend(action.to_be_bytes());
    reply.extend(transaction);
    match action {
        UDP_ACTION_CONNECT if connection == UDP_CONNECT_MAGIC && packet.len() == 16 => {
            reply.extend(CONNECTION_ID.to_be_bytes());
        }
        UDP_ACTION_ANNOUNCE if connection == CONNECTION_ID => {
            let request = announce(packet, source)?;
            let peers = tracker.announce(&request, "udp_announce");
            let [seeders, _, leechers] = tracker.totals(request.hash);
            reply.extend(INTERVAL.to_be_bytes());
            reply.extend(leechers.to_be_bytes());
            reply.extend(seeders.to_be_bytes());
            if source.is_ipv4() {
                reply.extend(compact_v4(peers.iter().filter_map(
                    |(addr, _)| match addr {
                        SocketAddr::V4(addr) => Some(*addr),
                        SocketAddr::V6(_) => None,
                    },
                )));
            } else {
                for (addr, _) in peers {
                    if let SocketAddr::V6(addr) = addr {
                        reply.extend(addr.ip().octets());
                        reply.extend(addr.port().to_be_bytes());
                    }
                }
            }
        }
        UDP_ACTION_SCRAPE if connection == CONNECTION_ID => {
            let (hashes, rest) = packet.get(16..)?.as_chunks::<20>();
            if hashes.is_empty() || !rest.is_empty() || hashes.len() > MAX_RETURNED {
                return None;
            }
            tracker.record("udp_scrape");
            for hash in hashes {
                for n in tracker.totals(InfoHash::from_bytes(*hash)) {
                    reply.extend(n.to_be_bytes());
                }
            }
        }
        _ => return None,
    }
    Some(reply)
}

fn announce(packet: &[u8], source: SocketAddr) -> Option<Announce> {
    let port = u16::from_be_bytes(at(packet, 96)?);
    if port == 0 {
        return None;
    }
    let event = match u32::from_be_bytes(at(packet, 80)?) {
        0 => Event::Regular,
        1 => Event::Completed,
        2 => Event::Started,
        3 => Event::Stopped,
        _ => return None,
    };
    let wanted = i32::from_be_bytes(at(packet, 92)?);
    Some(Announce {
        hash: InfoHash::from_bytes(at(packet, 16)?),
        source: SocketAddr::new(source.ip(), port),
        identity: at(packet, 36)?,
        left: u64::from_be_bytes(at(packet, 64)?),
        event,
        num_want: usize::try_from(wanted).unwrap_or(MAX_RETURNED),
    })
}

fn at<const N: usize>(packet: &[u8], start: usize) -> Option<[u8; N]> {
    packet.get(start..start.checked_add(N)?)?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tr_codec::PeerId;
    use tr_codec::wire::tracker_dht::{
        UdpAnnounceReq, UdpEvent, UdpFamily, UdpResponse, encode_udp_connect,
    };

    use super::*;

    #[test]
    fn raw_udp_connect_and_announce_keep_transaction_ids_and_peer_ports()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut tracker = Tracker::new(PathBuf::from("unused-tracker-routes.json"));
        let addr: SocketAddr = "127.0.0.1:6000".parse()?;
        let setup = answer(&mut tracker, &encode_udp_connect(5), addr).ok_or("no connect reply")?;
        assert_eq!(
            UdpResponse::decode(&setup, UdpFamily::V4)?,
            UdpResponse::Connect {
                tid: 5,
                conn_id: CONNECTION_ID
            }
        );
        let make = |port, left| UdpAnnounceReq {
            conn_id: CONNECTION_ID,
            tid: 42,
            info_hash: InfoHash::from_bytes([7; 20]),
            peer_id: PeerId::from_bytes([1; 20]),
            down: 0,
            left,
            up: 0,
            event: UdpEvent::Started,
            ip_v4: 0,
            key: 0,
            num_want: 20,
            port,
        };
        let seed = make(6881, 0);
        let leech = make(6882, 12);
        answer(&mut tracker, &seed.encode(), addr).ok_or("no seed reply")?;
        let got = answer(&mut tracker, &leech.encode(), addr).ok_or("no leech reply")?;
        assert!(matches!(UdpResponse::decode(&got, UdpFamily::V4)?,
            UdpResponse::Announce { tid: 42, seeders: 1, leechers: 1, peers, .. }
            if peers.len() == 1));
        Ok(())
    }
}
