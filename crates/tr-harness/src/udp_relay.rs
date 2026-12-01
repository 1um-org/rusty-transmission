//! A bounded, seeded UDP relay for isolated fixtures.

use std::collections::{BTreeMap, BTreeSet};
use std::future::{Future, pending};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio::time::Instant;
use tr_codec::crypto::Xoshiro256;
use tr_engine::net::udp_mux::{decode_relay_frame, encode_relay_frame};

const PACKET_LIMIT: usize = 256;
const BYTE_LIMIT: usize = 1024 * 1024;
const MAX_DATAGRAM: usize = 65_535;
const PER_MILLE: u64 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Faults {
    pub drop_per_mille: u16,
    pub reorder_per_mille: u16,
    pub reorder_delay_ms: u32,
    pub jitter_ms: u32,
}

impl Default for Faults {
    fn default() -> Self {
        Self {
            drop_per_mille: 0,
            reorder_per_mille: 0,
            reorder_delay_ms: 20,
            jitter_ms: 0,
        }
    }
}

impl Faults {
    pub fn validate(self) -> io::Result<Self> {
        if u64::from(self.drop_per_mille) > PER_MILLE
            || u64::from(self.reorder_per_mille) > PER_MILLE
            || (self.reorder_per_mille != 0 && self.reorder_delay_ms == 0)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid relay fault settings",
            ));
        }
        Ok(self)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Datagram {
    pub destination: SocketAddr,
    pub payload: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    Scheduled(Duration),
    Dropped,
    Full,
}

/// Replay uses relative input times and arrival order, so fault selection needs no wall clock.
pub struct RelayQueue {
    faults: Faults,
    rng: Xoshiro256,
    packets: BTreeMap<(Duration, u64), Datagram>,
    queued_bytes: usize,
    sequence: u64,
}

impl RelayQueue {
    pub fn new(faults: Faults, seed: u64) -> io::Result<Self> {
        Ok(Self {
            faults: faults.validate()?,
            rng: Xoshiro256::from_seed(seed),
            packets: BTreeMap::new(),
            queued_bytes: 0,
            sequence: 0,
        })
    }

    pub fn enqueue(&mut self, received: Duration, packet: Datagram) -> Disposition {
        let drop = self.rng.next_u64() % PER_MILLE;
        let reorder = self.rng.next_u64() % PER_MILLE;
        let jitter = self.rng.next_u64() % (u64::from(self.faults.jitter_ms) + 1);
        if drop < u64::from(self.faults.drop_per_mille) {
            return Disposition::Dropped;
        }
        let size = self.queued_bytes.saturating_add(packet.payload.len());
        if self.packets.len() >= PACKET_LIMIT || size > BYTE_LIMIT {
            return Disposition::Full;
        }
        let extra = if reorder < u64::from(self.faults.reorder_per_mille) {
            u64::from(self.faults.reorder_delay_ms)
        } else {
            0
        };
        let due = received.saturating_add(Duration::from_millis(jitter + extra));
        self.packets.insert((due, self.sequence), packet);
        self.sequence = self.sequence.wrapping_add(1);
        self.queued_bytes = size;
        Disposition::Scheduled(due)
    }

    pub fn next_due(&self) -> Option<Duration> {
        self.packets.first_key_value().map(|(&(due, _), _)| due)
    }

    pub fn pop_due(&mut self, now: Duration) -> Option<Datagram> {
        if self.next_due()? > now {
            return None;
        }
        let (_, packet) = self.packets.pop_first()?;
        self.queued_bytes -= packet.payload.len();
        Some(packet)
    }
}

pub struct UdpRelay {
    socket: UdpSocket,
    queue: RelayQueue,
}

impl UdpRelay {
    pub async fn bind(listen: SocketAddr, faults: Faults, seed: u64) -> io::Result<Self> {
        if !listen.ip().is_loopback() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "relay must bind to loopback",
            ));
        }
        Ok(Self {
            queue: RelayQueue::new(faults, seed)?,
            socket: UdpSocket::bind(listen).await?,
        })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// Forward frames for one engine and raw datagrams for the registered fixture peers.
    pub async fn run(
        mut self,
        engine: SocketAddr,
        peers: impl IntoIterator<Item = SocketAddr>,
        stop: impl Future<Output = ()>,
    ) -> io::Result<()> {
        let local = self.local_addr()?;
        let peers: BTreeSet<_> = peers.into_iter().collect();
        let valid = |addr: SocketAddr| {
            addr != local
                && addr.port() != 0
                && addr.ip().is_loopback()
                && addr.is_ipv4() == local.is_ipv4()
        };
        if !valid(engine)
            || peers.is_empty()
            || peers.iter().any(|&peer| peer == engine || !valid(peer))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid relay engine or peer endpoints",
            ));
        }
        let routes = Routes { engine, peers };
        let started = Instant::now();
        let mut buffer = vec![0; MAX_DATAGRAM];
        tokio::pin!(stop);
        loop {
            if let Some(packet) = self.queue.pop_due(started.elapsed()) {
                tokio::select! {
                    biased;
                    () = &mut stop => return Ok(()),
                    sent = self.socket.send_to(&packet.payload, packet.destination) => { sent?; }
                }
                continue;
            }
            let wait = self
                .queue
                .next_due()
                .map(|due| due.saturating_sub(started.elapsed()));
            tokio::select! {
                biased;
                () = &mut stop => return Ok(()),
                () = wake(wait) => {}
                input = self.socket.recv_from(&mut buffer) => {
                    let (read, source) = input?;
                    if let Some(packet) = buffer.get(..read).and_then(|data| routes.forward(source, data)) {
                        self.queue.enqueue(started.elapsed(), packet);
                    }
                }
            }
        }
    }
}

struct Routes {
    engine: SocketAddr,
    peers: BTreeSet<SocketAddr>,
}

impl Routes {
    fn forward(&self, source: SocketAddr, bytes: &[u8]) -> Option<Datagram> {
        let (destination, payload) = if source == self.engine {
            let (destination, payload) = decode_relay_frame(bytes).ok()?;
            if !self.peers.contains(&destination) {
                return None;
            }
            (destination, payload.to_vec())
        } else if self.peers.contains(&source) {
            (self.engine, encode_relay_frame(source, bytes).ok()?)
        } else {
            return None;
        };
        let maximum = if destination.is_ipv4() {
            65_507
        } else {
            65_527
        };
        (payload.len() <= maximum).then_some(Datagram {
            destination,
            payload,
        })
    }
}

async fn wake(delay: Option<Duration>) {
    match delay {
        Some(delay) => tokio::time::sleep(delay).await,
        None => pending().await,
    }
}
