//! Bound peer sockets and bounded queues on the session ingress path.

use std::collections::BTreeMap;
use std::future::{Future, pending};
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::task::JoinError;
use tokio::time::{Instant, timeout_at};
use tr_codec::resume::{encode, resume_filename};

use crate::discovery::DhtEvent;
use crate::disk::lock::{write_state_atomic, write_state_nosync};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions, bind_tcp};
use crate::net::udp_mux::{DualUdpSockets, UdpMux, UdpProtocol, UdpTx};
use crate::peer::utp::{Mux, UtpCommand, UtpConnectionId, UtpMux, UtpStreamCmd};
use crate::seams::{EngineSeams, UdpMode};
use crate::session::init::StartupState;
use crate::session::settings;
use crate::spawner::ReactorTasks;
use crate::torrent::queue::QUEUE_FILENAME;

pub const PENDING_HANDSHAKE_CAPACITY: usize = 64;
pub const INGRESS_CAPACITY: usize = 256;
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(30);

pub struct TcpPeerListeners {
    v4: Option<TcpListener>,
    v6: Option<TcpListener>,
}

impl TcpPeerListeners {
    pub fn bind(
        addresses: BindAddresses,
        port: u16,
        options: SocketOptions,
    ) -> Result<Self, EngineError> {
        let v4 = addresses
            .addr(IpFamily::V4, port)
            .map(|addr| bind_tcp(addr, options, 64))
            .transpose()?;
        let port = match &v4 {
            Some(listener) => listener.local_addr()?.port(),
            None => port,
        };
        let v6 = addresses
            .addr(IpFamily::V6, port)
            .map(|addr| bind_tcp(addr, options, 64))
            .transpose()?;
        Ok(Self { v4, v6 })
    }

    pub fn local_addr(&self, family: IpFamily) -> io::Result<Option<SocketAddr>> {
        match family {
            IpFamily::V4 => self.v4.as_ref().map(TcpListener::local_addr).transpose(),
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
        tokio::select! {
            result = accept_on(&self.v4) => result,
            result = accept_on(&self.v6) => result,
        }
    }
}

async fn accept_on(listener: &Option<TcpListener>) -> io::Result<(TcpStream, SocketAddr)> {
    match listener {
        Some(listener) => listener.accept().await,
        None => pending().await,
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

pub(super) fn prepare_snapshot(
    state: &StartupState,
    seams: &EngineSeams,
) -> Result<impl FnOnce() -> Result<(), EngineError> + Send + 'static, EngineError> {
    let (config, resumes) = (
        state.dirs.config.try_clone()?,
        state.dirs.resume.try_clone()?,
    );
    let style = settings::save_style(&seams.env);
    let names: BTreeMap<_, _> = state
        .torrents
        .torrents
        .iter()
        .map(|(&id, e)| (id, e.store_filename()))
        .collect();
    let queue = state
        .torrents
        .queue
        .to_json_string(|id| names.get(&id).map(String::as_str))?;
    let groups = state.bandwidth.encode_groups().map_err(io::Error::other)?;
    let stats = state.stats.snapshot(&seams.clock).encode()?;
    let resume: Vec<_> = state
        .torrents
        .torrents
        .values()
        .filter(|e| e.flags.dirty_resume || e.torrent.dirty)
        .map(|e| {
            (
                resume_filename(&e.torrent.info_hash),
                encode(&e.snapshot_resume(), style),
            )
        })
        .collect();
    Ok(move || -> Result<(), EngineError> {
        write_state_atomic(&config, QUEUE_FILENAME, queue.as_bytes(), false)?;
        write_state_atomic(&config, "bandwidth-groups.json", groups.as_bytes(), false)?;
        write_state_atomic(&config, "stats.json", stats.as_bytes(), false)?;
        if !resume.is_empty() {
            for (name, bytes) in resume {
                write_state_nosync(&resumes, &name, &bytes)?;
            }
            resumes.sync_dir()?;
        }
        Ok(())
    })
}

pub(super) fn apply_utp_command(
    mux: &mut Mux,
    cmd: UtpCommand,
    now: u64,
) -> Result<(), UtpConnectionId> {
    let id = cmd.conn_id;
    if matches!(&cmd.command, UtpStreamCmd::ReadDrained) {
        mux.utp_read_drained(id);
        return Ok(());
    }
    mux.handle_command(cmd, now).map_err(|_| id)
}

pub(super) fn close_conn(mux: &mut Mux, id: UtpConnectionId, now: u64) {
    let cmd = UtpCommand {
        conn_id: id,
        command: UtpStreamCmd::Close,
    };
    let _ = apply_utp_command(mux, cmd, now);
}
