#![forbid(unsafe_code)]

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep, timeout};
use tr_engine::EngineError;
use tr_engine::net::bind::{BindAddresses, SocketOptions};
use tr_engine::net::udp_mux::{DualUdpSockets, UdpMux, decode_relay_frame, encode_relay_frame};
use tr_engine::net::{FamilyPolicy, IpFamily};
use tr_engine::peer::utp::pkt::{IPV4_MTU, Packet, PacketKind};
use tr_engine::peer::utp::{
    Mux, UTP_MAX_TICK, UTP_MIN_TICK, UtpCommandRx, UtpEvent, UtpMux, UtpStream, UtpStreamCmd,
};
use tr_engine::seams::{PrivacyProfile, RngMode, UdpMode};
use tr_engine::spawner::ReactorTasks;

use super::{NETWORK_TIMEOUT, TestResult};

type Datagram = (SocketAddr, Vec<u8>);
struct Capture(mpsc::Sender<Datagram>);

impl UdpMux for Capture {
    fn dht_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn tracker_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn utp_packet(&mut self, source: SocketAddr, bytes: &[u8]) -> bool {
        self.0.try_send((source, bytes.to_vec())).is_ok()
    }
    fn issue_deferred_acks(&mut self) {}
}

pub(super) struct Side {
    pub address: SocketAddr,
    pub mux: Mux,
    pub commands: UtpCommandRx,
    received: mpsc::Receiver<Datagram>,
    next_tick: u64,
    pub read_drains: usize,
    pub window: Option<u32>,
    pub reopened: bool,
}

impl Side {
    fn bind(
        mode: UdpMode,
        seed: u64,
        tasks: &mut ReactorTasks<Result<(), EngineError>>,
    ) -> TestResult<Self> {
        let binds = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::VpnStrict)?;
        let sockets = DualUdpSockets::bind(binds, 0, SocketOptions::default(), mode)?;
        let address = sockets
            .local_addr(IpFamily::V4)?
            .ok_or_else(|| io::Error::other("missing UDP address"))?;
        let (inbound, received) = mpsc::channel(256);
        let udp = sockets.start(Capture(inbound), tasks)?;
        let (mux, commands) = Mux::new(udp, FamilyPolicy::V4Only, RngMode::Seeded(seed));
        Ok(Self {
            address,
            mux,
            commands,
            received,
            next_tick: 0,
            read_drains: 0,
            window: None,
            reopened: false,
        })
    }

    fn progress(&mut self, now: u64) -> TestResult {
        while let Ok(command) = self.commands.try_recv() {
            let drained = matches!(command.command, UtpStreamCmd::ReadDrained);
            self.mux
                .handle_command(command, now)
                .map_err(|(_, error)| error)?;
            self.read_drains += usize::from(drained);
        }
        while let Ok((source, bytes)) = self.received.try_recv() {
            let header = Packet::decode(&bytes)?.header;
            if header.kind == PacketKind::State {
                self.reopened |= self.window == Some(0) && header.window != 0;
                self.window = Some(header.window);
            }
            assert!(self.mux.handle_packet(source, &bytes, now));
        }
        self.mux.issue_deferred_acks();
        if now >= self.next_tick {
            let delay = self.mux.tick_delay()?;
            assert!((UTP_MIN_TICK..=UTP_MAX_TICK).contains(&delay));
            self.mux.tick(now);
            self.next_tick = now + delay.as_millis() as u64;
        }
        Ok(())
    }

    fn connected(&mut self, other: SocketAddr, is_incoming: bool) -> TestResult<Option<UtpStream>> {
        for message in self.mux.drain_events() {
            if let UtpEvent::Connected {
                stream,
                remote,
                incoming,
            } = message
            {
                assert_eq!(remote, other);
                assert_eq!(incoming, is_incoming);
                return Ok(Some(stream));
            }
            if !matches!(message, UtpEvent::Readable(_)) {
                return Err(io::Error::other(format!("uTP connect failed: {message:?}")).into());
            }
        }
        Ok(None)
    }
}

pub(super) struct Relay {
    socket: UdpSocket,
    pub armed: bool,
    pub dropped: Option<u16>,
    pub saw_retransmission: bool,
    pub extended_sack: bool,
}

impl Relay {
    async fn new() -> io::Result<Self> {
        Ok(Self {
            socket: UdpSocket::bind("127.0.0.1:0").await?,
            armed: false,
            dropped: None,
            saw_retransmission: false,
            extended_sack: false,
        })
    }

    async fn forward(&mut self, left: SocketAddr, right: SocketAddr) -> TestResult {
        let mut buffer = [0; 2048];
        loop {
            let (len, source) = match self.socket.try_recv_from(&mut buffer) {
                Ok(datagram) => datagram,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                Err(error) => return Err(error.into()),
            };
            let frame = buffer
                .get(..len)
                .ok_or_else(|| io::Error::other("invalid relay frame size"))?;
            let (destination, payload) = decode_relay_frame(frame)?;
            assert!(
                (source == left && destination == right)
                    || (source == right && destination == left)
            );
            let packet = Packet::decode(payload)?;
            if source == left && packet.header.kind == PacketKind::Data {
                if self.armed && self.dropped.is_none() {
                    self.dropped = Some(packet.header.seq);
                    continue;
                }
                self.saw_retransmission |= self.dropped == Some(packet.header.seq);
            }
            let modified;
            let payload = if source == right && packet.sack.iter().any(|&byte| byte != 0) {
                let mut mask = packet.sack.to_vec();
                mask.resize(7, 0);
                modified = Packet {
                    sack: &mask,
                    ..packet
                }
                .encode(IPV4_MTU)?;
                self.extended_sack = true;
                &modified
            } else {
                payload
            };
            self.socket
                .send_to(&encode_relay_frame(source, payload)?, destination)
                .await?;
        }
    }
}

pub(super) struct Network {
    pub left: Side,
    pub right: Side,
    pub relay: Option<Relay>,
    tasks: ReactorTasks<Result<(), EngineError>>,
    epoch: Instant,
}

impl Network {
    pub async fn start(use_relay: bool) -> TestResult<Self> {
        let mut tasks = ReactorTasks::default();
        let relay = if use_relay {
            Some(Relay::new().await?)
        } else {
            None
        };
        let mode = match &relay {
            Some(relay) => UdpMode::Relay(relay.socket.local_addr()?),
            None => UdpMode::Kernel,
        };
        Ok(Self {
            left: Side::bind(mode, 31, &mut tasks)?,
            right: Side::bind(mode, 35, &mut tasks)?,
            relay,
            tasks,
            epoch: Instant::now(),
        })
    }

    pub fn now(&self) -> u64 {
        self.epoch.elapsed().as_millis() as u64
    }

    pub async fn until<T>(
        &mut self,
        mut condition: impl FnMut(&mut Self) -> TestResult<Option<T>>,
    ) -> TestResult<T> {
        timeout(NETWORK_TIMEOUT, async {
            loop {
                let now = self.now();
                if let Some(exit) = self.tasks.try_join_next() {
                    return Err(
                        io::Error::other(format!("UDP socket task stopped: {exit:?}")).into(),
                    );
                }
                self.left.progress(now)?;
                self.right.progress(now)?;
                if let Some(relay) = &mut self.relay {
                    relay.forward(self.left.address, self.right.address).await?;
                }
                if let Some(result) = condition(self)? {
                    return Ok(result);
                }
                sleep(Duration::from_millis(2)).await;
            }
        })
        .await?
    }

    pub async fn connect(&mut self) -> TestResult<(UtpStream, UtpStream)> {
        let handle = self.left.mux.connect(self.right.address, self.now())?;
        let (mut left, mut right, mut probed) = (None, None, false);
        let (left, mut right) = self
            .until(|network| {
                if left.is_none() {
                    left = network.left.connected(network.right.address, false)?;
                }
                if let Some(stream) = &left
                    && !probed
                {
                    // The server leaves SynReceived only on the client's first packet.
                    stream.try_write(Bytes::from_static(b"\0"))?;
                    probed = true;
                }
                if right.is_none() {
                    right = network.right.connected(network.left.address, true)?;
                }
                if probed && left.is_some() && right.is_some() {
                    Ok(left.take().zip(right.take()))
                } else {
                    Ok(None)
                }
            })
            .await?;
        assert_eq!(left.id(), handle);
        // Swallow the probe so callers observe a clean stream and counters.
        self.until(|_| {
            if right.try_recv().is_ok() {
                right.read_drained()?;
                return Ok(Some(()));
            }
            Ok(None)
        })
        .await?;
        self.until(|network| {
            let idle = network.right.mux.buffered() == 0 && network.left.mux.buffered() == 0;
            Ok(idle.then_some(()))
        })
        .await?;
        self.right.read_drains = 0;
        self.left.window = None;
        self.left.reopened = false;
        Ok((left, right))
    }

    pub async fn shutdown(&mut self) {
        self.tasks.shutdown().await;
    }
}
