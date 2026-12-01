//! Bound peer sockets and bounded queues on the session ingress path.

use std::future::{Future, pending};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinError;
use tokio::time::{Instant, timeout_at};

use crate::discovery::DhtEvent;
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions, bind_tcp};
use crate::net::udp_mux::{DualUdpSockets, UdpMux, UdpProtocol, UdpTx};
use crate::seams::UdpMode;
use crate::spawner::ReactorTasks;

pub const PENDING_HANDSHAKE_CAPACITY: usize = 64;
pub const INGRESS_CAPACITY: usize = 256;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct TcpPeerListeners {
    v4: TcpListener,
    v6: Option<TcpListener>,
}

impl TcpPeerListeners {
    pub fn bind(
        addresses: BindAddresses,
        port: u16,
        options: SocketOptions,
    ) -> Result<Self, EngineError> {
        let v4 = bind_tcp(SocketAddr::new(addresses.ipv4.into(), port), options, 64)?;
        let port = v4.local_addr()?.port();
        let v6 = addresses
            .addr(IpFamily::V6, port)
            .map(|addr| bind_tcp(addr, options, 64))
            .transpose()?;
        Ok(Self { v4, v6 })
    }

    pub fn local_addr(&self, family: IpFamily) -> io::Result<Option<SocketAddr>> {
        match family {
            IpFamily::V4 => self.v4.local_addr().map(Some),
            IpFamily::V6 => self.v6.as_ref().map(TcpListener::local_addr).transpose(),
        }
    }

    /// Send accepted sockets to the actor without letting it poll a listener.
    pub fn start(
        self,
        tasks: &mut ReactorTasks<Result<(), EngineError>>,
    ) -> Result<mpsc::Receiver<AcceptedPeer>, EngineError> {
        let (sender, receiver) = mpsc::channel(PENDING_HANDSHAKE_CAPACITY);
        tasks
            .spawn(async move {
                loop {
                    let (stream, remote) = tokio::select! {
                        result = self.accept() => result?,
                        () = sender.closed() => return Ok(()),
                    };
                    let peer = AcceptedPeer {
                        stream,
                        remote,
                        expires: Instant::now() + HANDSHAKE_TIMEOUT,
                    };
                    let _ = sender.try_send(peer);
                }
            })
            .map_err(io::Error::other)?;
        Ok(receiver)
    }

    pub async fn accept(&self) -> io::Result<(TcpStream, SocketAddr)> {
        let accept_v6 = async {
            match &self.v6 {
                Some(listener) => listener.accept().await,
                None => pending().await,
            }
        };
        tokio::select! {
            result = self.v4.accept() => result,
            result = accept_v6 => result,
        }
    }
}

pub struct AcceptedPeer {
    pub stream: TcpStream,
    pub remote: SocketAddr,
    pub expires: Instant,
}

#[derive(Debug)]
pub enum UdpIngress {
    Datagram {
        protocol: UdpProtocol,
        source: SocketAddr,
        bytes: Vec<u8>,
    },
    DeferredAcks,
}

pub struct UdpIngressReceiver {
    pub tx: UdpTx,
    pub packets: mpsc::Receiver<UdpIngress>,
}

pub fn start_udp(
    addresses: BindAddresses,
    port: u16,
    options: SocketOptions,
    mode: UdpMode,
    tasks: &mut ReactorTasks<Result<(), EngineError>>,
) -> Result<UdpIngressReceiver, EngineError> {
    let sockets = DualUdpSockets::bind(addresses, port, options, mode)?;
    let (sender, packets) = mpsc::channel(INGRESS_CAPACITY);
    let tx = sockets.start(Ingress(sender), tasks)?;
    Ok(UdpIngressReceiver { tx, packets })
}

pub fn dht_event_channel() -> (mpsc::Sender<DhtEvent>, mpsc::Receiver<DhtEvent>) {
    mpsc::channel(INGRESS_CAPACITY)
}

struct Ingress(mpsc::Sender<UdpIngress>);

impl Ingress {
    fn packet(&self, protocol: UdpProtocol, source: SocketAddr, bytes: &[u8]) -> bool {
        let Ok(permit) = self.0.try_reserve() else {
            return false;
        };
        permit.send(UdpIngress::Datagram {
            protocol,
            source,
            bytes: bytes.to_vec(),
        });
        true
    }
}

impl UdpMux for Ingress {
    fn dht_packet(&mut self, source: SocketAddr, packet: &[u8]) {
        self.packet(UdpProtocol::Dht, source, packet);
    }

    fn tracker_packet(&mut self, source: SocketAddr, packet: &[u8]) {
        self.packet(UdpProtocol::Tracker, source, packet);
    }

    fn utp_packet(&mut self, source: SocketAddr, packet: &[u8]) -> bool {
        self.packet(UdpProtocol::Utp, source, packet)
    }

    fn issue_deferred_acks(&mut self) {
        let _ = self.0.try_send(UdpIngress::DeferredAcks);
    }
}

pub struct PendingHandshakes<T> {
    tasks: ReactorTasks<Result<T, EngineError>>,
    count: usize,
}

impl<T: Send + 'static> Default for PendingHandshakes<T> {
    fn default() -> Self {
        Self {
            tasks: ReactorTasks::default(),
            count: 0,
        }
    }
}

impl<T: Send + 'static> PendingHandshakes<T> {
    pub fn is_full(&self) -> bool {
        self.count >= PENDING_HANDSHAKE_CAPACITY
    }

    pub fn try_start(
        &mut self,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        self.try_start_until(Instant::now() + HANDSHAKE_TIMEOUT, handshake)
    }

    pub fn try_start_until(
        &mut self,
        expires: Instant,
        handshake: impl Future<Output = Result<T, EngineError>> + Send + 'static,
    ) -> Result<bool, EngineError> {
        if self.is_full() || Instant::now() >= expires {
            return Ok(false);
        }
        self.tasks
            .spawn(async move {
                timeout_at(expires, handshake)
                    .await
                    .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?
            })
            .map_err(io::Error::other)?;
        self.count += 1;
        Ok(true)
    }

    pub async fn join_next(&mut self) -> Option<Result<Result<T, EngineError>, JoinError>> {
        let result = self.tasks.join_next().await?;
        self.count -= 1;
        Some(result)
    }

    pub async fn shutdown(&mut self) {
        self.tasks.shutdown().await;
        self.count = 0;
    }
}
