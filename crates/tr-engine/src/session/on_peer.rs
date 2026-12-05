#![forbid(unsafe_code)]

//! Session-owned handoff from handshake and peer I/O tasks to torrent state.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use bytes::BytesMut;
use tr_codec::{PeerId, clients::identify_peer, wire::ltep::UtMetadata};

use crate::bandwidth::{BandwidthTree, PeerKey, TorrentBandwidth, TorrentKey};
use crate::discovery::blocklist::Blocklist;
use crate::disk::cache::BlockPool;
use crate::error::EngineError;
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome};
use crate::peer::io::{PeerIo, PeerTransport, account_io, grant_bandwidth};
use crate::peer::mgr::PeerManager;
use crate::peer::pex::PexPeerState;
use crate::peer::wire::{
    PeerWire, UploadCredit, WireEvent, WireOptions,
    inbound::{Inbound, InboundFrame},
    outbound::Outbound,
    piece_io::PieceIo,
    rates::PeerRates,
};
use crate::peer::{
    BlockRequest, PeerConnection, PeerConnectionId, PeerIoCommand, PeerIoEvent, PeerIoEventSender,
    PeerIoMailbox, peer_io_channels,
};
use crate::spawner::ReactorTasks;
use crate::torrent::{TorrentId, TorrentState, state::TorrentEntry};

use super::settings::peer_limit_per_torrent;
#[path = "on_peer_outbound.rs"]
mod on_peer_outbound;
#[path = "on_peer_tick.rs"]
mod on_peer_tick;
#[path = "on_peer_wire.rs"]
mod on_peer_wire;
pub(crate) use on_peer_wire::UPLOAD_QUEUE_CAP;
pub use on_peer_wire::{PeerAction, WireInput, WireStorage};

/// The one peer-limit resolution: the torrent's own override, else the session default.
pub fn effective_peer_limit(entry: &TorrentEntry, raw: &tr_codec::json::Value) -> usize {
    let default = || peer_limit_per_torrent(raw);
    entry.resume.max_peers.map_or_else(default, usize::from)
}

pub struct PeerControl<'a> {
    pub manager: &'a mut PeerManager,
    pub bandwidth: &'a mut BandwidthTree,
    pub pool: &'a mut BlockPool,
}

pub struct ActivePeer {
    pub connection: PeerConnection,
    pub peer_id: PeerId,
    pub client_name: String,
    pub encrypted: bool,
    pub wire: PeerWire,
    pub inbound: Inbound,
    pub pieces: PieceIo,
    input: BytesMut,
    outbound: Outbound,
    pub(crate) uploads: BTreeSet<BlockRequest>,
    pub(crate) rates: PeerRates,
    pub bytes_to_peer: u64,
    pub bytes_to_client: u64,
    pex: PexPeerState,
    mailbox: PeerIoMailbox,
    abort: Box<dyn FnOnce() + Send>,
}

/// Peer I/O tasks hold receivers. The actor keeps the one command sender for each peer.
#[derive(Default)]
pub struct PeerBook {
    peers: BTreeMap<PeerConnectionId, ActivePeer>,
    by_torrent: BTreeMap<TorrentId, Vec<PeerConnectionId>>,
    credit: UploadCredit,
}

impl PeerBook {
    pub fn upload_credit_available(&self) -> usize {
        self.credit.available()
    }

    pub fn get(&self, id: PeerConnectionId) -> Option<&ActivePeer> {
        self.peers.get(&id)
    }

    pub fn torrent_peers(&self, id: TorrentId) -> &[PeerConnectionId] {
        self.by_torrent.get(&id).map_or(&[], Vec::as_slice)
    }

    pub fn active_torrents(&self) -> impl Iterator<Item = TorrentId> + '_ {
        self.by_torrent.keys().copied()
    }

    pub fn mailbox(&self, id: PeerConnectionId) -> Option<&PeerIoMailbox> {
        self.peers.get(&id).map(|peer| &peer.mailbox)
    }

    pub fn stamp_connected(&mut self, id: PeerConnectionId, now_ms: u64) {
        if let Some(peer) = self.peers.get_mut(&id) {
            (peer.wire.last_received_ms, peer.wire.last_sent_ms) = (now_ms, now_ms);
        }
    }

    pub fn attach(
        &mut self,
        control: &mut PeerControl<'_>,
        entry: &TorrentEntry,
        handshake: HandshakeOutcome,
        transport: PeerTransport,
        blocklist: &Blocklist,
        tasks: (&mut ReactorTasks<()>, PeerIoEventSender),
    ) -> Result<PeerConnectionId, EngineError> {
        let torrent = &entry.torrent;
        let (t, hs) = (torrent, &handshake.torrent);
        if hs.torrent != t.id
            || hs.info_hash != t.info_hash
            || t.state != TorrentState::Running
            || entry.flags.is_deleting
        {
            return Err(io::Error::other("torrent is unavailable for this handshake").into());
        }
        let limit = entry.resume.max_peers.map(usize::from);
        control.manager.register_torrent(torrent.id, limit);
        let connection = control.manager.accept_connection(
            torrent.id,
            handshake.peer.socket_addr(),
            handshake.transport,
            handshake.direction,
            blocklist,
        )?;
        let (mailbox, channels) = peer_io_channels(tasks.1);
        let wire = PeerWire::new(private(entry), handshake.flags, 0);
        let peer_id = handshake.peer_id;
        let encrypted = matches!(handshake.crypto, HandshakeCrypto::Rc4(_));
        let start = PeerIo::new(connection, transport, handshake, channels)
            .and_then(|io| io.start(tasks.0));
        let abort = match start {
            Ok(abort) => abort,
            Err(error) => {
                control.manager.disconnect(connection.id);
                return Err(error.into());
            }
        };
        let torrent_key = TorrentKey::from(torrent.id);
        let bw = &mut *control.bandwidth;
        if bw.torrent(torrent_key).is_none() {
            bw.put_torrent(torrent_key, TorrentBandwidth::default());
        }
        bw.set_peer_torrent(PeerKey(connection.id.0), torrent_key);
        let _ = grant_bandwidth(bw, connection.id, &mailbox, 64 * 1024, 0);
        let has_meta = torrent.has_metadata();
        let piece_count = has_meta.then_some(torrent.blocks.piece_count() as usize);
        self.peers.insert(
            connection.id,
            ActivePeer {
                connection,
                peer_id,
                client_name: identify_peer(&peer_id.0),
                encrypted,
                wire,
                inbound: Inbound::new(piece_count),
                pieces: PieceIo::new(torrent.blocks),
                input: BytesMut::new(),
                outbound: Outbound::new(connection.id),
                pex: PexPeerState::new(),
                mailbox,
                uploads: BTreeSet::new(),
                rates: Default::default(),
                bytes_to_peer: 0,
                bytes_to_client: 0,
                abort: Box::new(move || abort.abort()),
            },
        );
        let list = self.by_torrent.entry(torrent.id).or_default();
        list.push(connection.id);
        Ok(connection.id)
    }

    pub fn disconnect(&mut self, control: &mut PeerControl<'_>, id: PeerConnectionId) -> bool {
        let Some(mut peer) = self.peers.remove(&id) else {
            return false;
        };
        if let Some(list) = self.by_torrent.get_mut(&peer.connection.torrent) {
            list.retain(|&pid| pid != id);
            if list.is_empty() {
                self.by_torrent.remove(&peer.connection.torrent);
            }
        }
        if peer.mailbox.try_send(PeerIoCommand::Close).is_err() {
            (peer.abort)();
        }
        peer.pieces.clear(control.pool);
        self.credit.release_peer(id);
        control.manager.disconnect(id);
        control.bandwidth.remove_peer(PeerKey(id.0));
        true
    }

    pub fn peer_upload_backlog(&self, id: PeerConnectionId) -> usize {
        self.credit.peer_used(id)
    }

    pub fn on_event(
        &mut self,
        control: &mut PeerControl<'_>,
        event: PeerIoEvent,
        options: WireOptions,
        now_ms: i64,
    ) -> Result<Vec<WireEvent>, EngineError> {
        account_io(control.bandwidth, &mut self.credit, &event, now_ms);
        let now = now_ms.max(0) as u64;
        let PeerIoEvent::Read { peer: id, bytes } = event else {
            if let PeerIoEvent::Closed { peer, .. } = event {
                self.disconnect(control, peer);
            } else {
                let peer = match event {
                    PeerIoEvent::Written {
                        peer,
                        bytes,
                        piece_bytes,
                        ..
                    } => {
                        if let Some(a) = self.peers.get_mut(&peer) {
                            a.bytes_to_peer = a.bytes_to_peer.saturating_add(bytes as u64);
                            a.rates.upload.record(piece_bytes as u64, now);
                        }
                        Some(peer)
                    }
                    PeerIoEvent::UploadReleased { peer, .. } => Some(peer),
                    _ => None,
                };
                if let Some(p) = peer
                    && self.peers.get(&p).is_some_and(|a| !a.outbound.is_empty())
                {
                    self.flush(control, p, options, now);
                }
            }
            return Ok(Vec::new());
        };
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(Vec::new());
        };
        peer.bytes_to_client = peer.bytes_to_client.saturating_add(bytes.len() as u64);
        peer.rates.download.record(bytes.len() as u64, now);
        if peer.input.is_empty() {
            match bytes.try_into_mut() {
                Ok(buf) => peer.input = buf,
                Err(b) => peer.input.extend_from_slice(&b),
            }
        } else {
            peer.input.extend_from_slice(&bytes);
        }
        let mut events = Vec::new();
        let res = (|| -> Result<(), EngineError> {
            loop {
                match peer
                    .inbound
                    .receive(&mut peer.wire, &mut peer.input, options, now)?
                {
                    InboundFrame::Incomplete => return Ok(()),
                    InboundFrame::Ignored => {}
                    InboundFrame::Event(event) => events.push(event),
                    InboundFrame::RejectMetadata(piece) => {
                        if let Some(r) = peer.wire.encode_metadata(UtMetadata::Reject { piece })? {
                            let out = &mut peer.outbound;
                            out.enqueue_extension(&peer.wire, &mut self.credit, options, &r)?;
                        }
                    }
                }
            }
        })();
        if let Err(error) = res {
            self.disconnect(control, id);
            return Err(error);
        }
        if peer.input.is_empty() {
            peer.input = BytesMut::new();
        } else if peer.input.len() <= 256 {
            peer.input = BytesMut::from(peer.input.as_ref());
        }
        if !peer.outbound.is_empty() {
            self.flush(control, id, options, now);
        }
        Ok(events)
    }
}

fn private(e: &TorrentEntry) -> bool {
    e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private)
}
