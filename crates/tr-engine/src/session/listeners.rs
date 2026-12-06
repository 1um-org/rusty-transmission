//! Bound peer sockets and bounded queues on the session ingress path.

use std::collections::BTreeSet;
use std::future::pending;
use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::time::Instant;
use tr_codec::resume::{encode, resume_filename};

use crate::discovery::DhtEvent;
use crate::disk::lock::{
    SyncBatchReport, sync_files_and_dir, write_state_atomic, write_state_nosync,
};
use crate::error::EngineError;
use crate::net::IpFamily;
use crate::net::bind::{BindAddresses, SocketOptions, bind_tcp};
use crate::net::udp_mux::{DualUdpSockets, UdpMux, UdpProtocol, UdpTx};
use crate::peer::utp::{Mux, UtpCommand, UtpConnectionId, UtpMux, UtpStreamCmd};
use crate::seams::{EngineSeams, UdpMode};
use crate::session::init::{StartupState, save_bandwidth_groups};
use crate::session::settings;
use crate::spawner::ReactorTasks;
use crate::torrent::TorrentId;
use crate::torrent::queue::QUEUE_FILENAME;
use crate::torrent::state::TorrentEntry;

#[path = "listeners_mask.rs"]
mod listeners_mask;
pub(in crate::session) use listeners_mask::masked_resume;
#[path = "listeners_pending.rs"]
mod listeners_pending;
pub use listeners_pending::{
    HANDSHAKE_TIMEOUT, PENDING_HANDSHAKE_CAPACITY, PENDING_PER_IP, PendingHandshakes,
};

pub const INGRESS_CAPACITY: usize = 256;
const ACCEPT_BACKOFF: Duration = Duration::from_millis(50);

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
                    let accepted = tokio::select! {
                        result = self.accept() => result,
                        () = sender.closed() => return Ok(()),
                    };
                    let (stream, remote) = match accepted {
                        Ok(pair) => pair,
                        Err(error) => {
                            // EMFILE/ENFILE and other transient errors: back off, keep listening.
                            log::warn!("TCP accept failed: {error}");
                            tokio::select! {
                                () = tokio::time::sleep(ACCEPT_BACKOFF) => {}
                                () = sender.closed() => return Ok(()),
                            }
                            continue;
                        }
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
        bytes: Bytes,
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
            bytes: Bytes::copy_from_slice(bytes),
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

pub(super) type SnapshotOut = (bool, Result<SyncBatchReport, EngineError>);
pub(super) type SnapshotFn = Box<dyn FnOnce() -> SnapshotOut + Send>;
pub(super) type SnapshotBundle = (SnapshotFn, Vec<(TorrentId, u64)>, Option<u64>, Vec<String>);

pub(super) fn prepare_snapshot(
    state: &mut StartupState,
    seams: &EngineSeams,
    in_flight: &BTreeSet<TorrentId>,
) -> Result<SnapshotBundle, EngineError> {
    let config = state.dirs.config.try_clone()?;
    let resumes = state.dirs.resume.try_clone()?;
    let torrents = state.dirs.torrents.try_clone()?;
    let style = settings::save_style(&seams.env);
    let q = &state.torrents.queue;
    let queue_gen = q.is_dirty().then(|| q.generation());
    let queue = queue_gen
        .is_some()
        .then(|| {
            let map = &state.torrents.torrents;
            q.to_json_string(|id| map.get(&id).map(TorrentEntry::store_filename))
        })
        .transpose()?;
    state.bandwidth.prune_unused_groups();
    let groups = state.bandwidth.encode_groups().map_err(io::Error::other)?;
    let stats = state.stats.snapshot(&seams.clock).encode()?;
    let (mut resume, mut written) = (Vec::new(), Vec::new());
    for (&id, e) in &state.torrents.torrents {
        if (e.flags.dirty_resume || e.torrent.dirty)
            && !state.preserve_resume.contains(&e.torrent.info_hash)
        {
            let bytes = encode(&masked_resume(e, id, &state.cache, in_flight), style);
            written.push((id, digest(&bytes)));
            resume.push((resume_filename(&e.torrent.info_hash), bytes));
        }
    }
    let synced: Vec<String> = std::mem::take(&mut state.pending_sync_torrents)
        .into_iter()
        .collect();
    let job_sync = synced.clone();
    let backup_groups = state.backup_bandwidth_groups;
    let job = move || -> SnapshotOut {
        let mut groups_saved = false;
        let res = (|| -> Result<SyncBatchReport, EngineError> {
            if let Some(queue) = queue {
                write_state_atomic(&config, QUEUE_FILENAME, queue.as_bytes(), false)?;
            }
            save_bandwidth_groups(&config, groups.as_bytes(), backup_groups)?;
            groups_saved = true;
            write_state_atomic(&config, "stats.json", stats.as_bytes(), false)?;
            if !resume.is_empty() {
                for (name, bytes) in resume {
                    write_state_nosync(&resumes, &name, &bytes)?;
                }
                resumes.sync_dir()?;
            }
            Ok(sync_files_and_dir(&torrents, &job_sync))
        })();
        (groups_saved, res)
    };
    Ok((Box::new(job), written, queue_gen, synced))
}

fn digest(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

pub(super) fn resume_digest(resume: &tr_codec::resume::ResumeData, style: tr_codec::Style) -> u64 {
    digest(&encode(resume, style))
}

pub(super) enum UtpCmdErr {
    WouldBlock,
    Fail(UtpConnectionId),
}

pub(super) fn apply_utp_command(mux: &mut Mux, cmd: UtpCommand, now: u64) -> Result<(), UtpCmdErr> {
    let id = cmd.conn_id;
    if matches!(&cmd.command, UtpStreamCmd::ReadDrained) {
        mux.utp_read_drained(id);
        return Ok(());
    }
    mux.handle_command(cmd, now)
        .map_err(|(_, e)| match e.kind() {
            std::io::ErrorKind::WouldBlock => UtpCmdErr::WouldBlock,
            _ => UtpCmdErr::Fail(id),
        })
}

pub(super) fn close_conn(mux: &mut Mux, id: UtpConnectionId, now: u64) {
    let cmd = UtpCommand {
        conn_id: id,
        command: UtpStreamCmd::Close,
    };
    let _ = apply_utp_command(mux, cmd, now);
}
