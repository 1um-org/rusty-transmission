#![forbid(unsafe_code)]

//! Session-owned handoff from handshake and peer I/O tasks to torrent state.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use bytes::BytesMut;
use tr_codec::PeerId;
use tr_codec::wire::ltep::UtMetadata;

use crate::bandwidth::{BandwidthTree, PeerKey, TorrentBandwidth, TorrentKey};
use crate::discovery::blocklist::Blocklist;
use crate::disk::cache::BlockPool;
use crate::error::EngineError;
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome};
use crate::peer::io::{PeerIo, PeerTransport, account_io};
use crate::peer::mgr::PeerManager;
use crate::peer::pex::PexPeerState;
use crate::peer::wire::inbound::{Inbound, InboundFrame};
use crate::peer::wire::outbound::Outbound;
use crate::peer::wire::piece_io::PieceIo;
use crate::peer::wire::{PeerWire, UploadCredit, WireEvent, WireOptions};
use crate::peer::{
    BlockRequest, PeerConnection, PeerConnectionId, PeerIoCommand, PeerIoEvent, PeerIoEventSender,
    PeerIoMailbox, PeerSource, peer_io_channels,
};
use crate::spawner::ReactorTasks;
use crate::torrent::peers_stats::{PeerSourceCounts, SwarmStats};
use crate::torrent::state::TorrentEntry;
use crate::torrent::{TorrentId, TorrentState};

#[path = "on_peer_outbound.rs"]
mod on_peer_outbound;
#[path = "on_peer_wire.rs"]
mod on_peer_wire;
pub use on_peer_wire::{PeerAction, WireInput, WireStorage};

pub struct PeerControl<'a> {
    pub manager: &'a mut PeerManager,
    pub bandwidth: &'a mut BandwidthTree,
    pub pool: &'a mut BlockPool,
}

pub struct ActivePeer {
    pub connection: PeerConnection,
    pub peer_id: PeerId,
    pub encrypted: bool,
    pub wire: PeerWire,
    pub inbound: Inbound,
    pub pieces: PieceIo,
    input: BytesMut,
    outbound: Outbound,
    pub(crate) uploads: BTreeSet<BlockRequest>,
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
    pub fn get(&self, id: PeerConnectionId) -> Option<&ActivePeer> {
        self.peers.get(&id)
    }

    pub fn torrent_peers(&self, id: TorrentId) -> &[PeerConnectionId] {
        self.by_torrent.get(&id).map_or(&[], Vec::as_slice)
    }

    pub fn mailbox(&self, id: PeerConnectionId) -> Option<&PeerIoMailbox> {
        self.peers.get(&id).map(|peer| &peer.mailbox)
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
        if handshake.torrent.torrent != torrent.id
            || handshake.torrent.info_hash != torrent.info_hash
            || torrent.state != TorrentState::Running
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
        if control.bandwidth.torrent(torrent_key).is_none() {
            control
                .bandwidth
                .put_torrent(torrent_key, TorrentBandwidth::default());
        }
        control
            .bandwidth
            .set_peer_torrent(PeerKey(connection.id.0), torrent_key);
        let piece_count = torrent
            .has_metadata()
            .then_some(torrent.blocks.piece_count() as usize);
        self.peers.insert(
            connection.id,
            ActivePeer {
                connection,
                peer_id,
                encrypted,
                wire,
                inbound: Inbound::new(piece_count),
                pieces: PieceIo::new(torrent.blocks),
                input: BytesMut::new(),
                outbound: Outbound::new(connection.id),
                pex: PexPeerState::new(),
                mailbox,
                uploads: BTreeSet::new(),
                abort: Box::new(move || abort.abort()),
            },
        );
        self.by_torrent
            .entry(torrent.id)
            .or_default()
            .push(connection.id);
        Ok(connection.id)
    }

    pub fn disconnect(&mut self, control: &mut PeerControl<'_>, id: PeerConnectionId) -> bool {
        if let Some(mut peer) = self.peers.remove(&id) {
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
        } else {
            return false;
        }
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
        let PeerIoEvent::Read { peer: id, bytes } = event else {
            if let PeerIoEvent::Closed { peer, .. } = event {
                self.disconnect(control, peer);
            }
            return Ok(Vec::new());
        };
        let now = now_ms.max(0) as u64;
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(Vec::new());
        };
        if peer.input.is_empty() {
            match bytes.try_into_mut() {
                Ok(buf) => peer.input = buf,
                Err(b) => peer.input.extend_from_slice(&b),
            }
        } else {
            peer.input.extend_from_slice(&bytes);
        }
        let mut events = Vec::new();
        loop {
            match peer
                .inbound
                .receive(&mut peer.wire, &mut peer.input, options, now)
            {
                Ok(InboundFrame::Incomplete) => break,
                Ok(InboundFrame::Ignored) => {}
                Ok(InboundFrame::Event(event)) => events.push(event),
                Ok(InboundFrame::RejectMetadata(piece)) => {
                    let result = match peer.wire.encode_metadata(UtMetadata::Reject { piece }) {
                        Ok(Some(reply)) => peer
                            .outbound
                            .enqueue_extension(&peer.wire, &mut self.credit, options, &reply)
                            .map(|_| ()),
                        Ok(None) => Ok(()),
                        Err(error) => Err(error),
                    };
                    if let Err(error) = result {
                        self.disconnect(control, id);
                        return Err(error.into());
                    }
                }
                Err(error) => {
                    self.disconnect(control, id);
                    return Err(error.into());
                }
            }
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

    pub fn swarm_stats(&self, manager: &PeerManager, id: TorrentId) -> SwarmStats {
        let Some(swarm) = manager.swarm(id) else {
            return SwarmStats::default();
        };
        let (mut peers_from, mut known_peers_from) = Default::default();
        for src in swarm.ever_from.values() {
            record_source(&mut peers_from, *src);
        }
        for cand in swarm.candidates.values() {
            record_source(&mut known_peers_from, cand.source);
        }
        let (mut sending, mut getting) = (0u16, 0u16);
        for pid in swarm.connected.keys() {
            if let Some(peer) = self.peers.get(pid) {
                if peer.pieces.pending() > 0 {
                    sending = sending.saturating_add(1);
                }
                if !peer.uploads.is_empty()
                    || (!peer.wire.local_choking && peer.wire.remote_interested)
                {
                    getting = getting.saturating_add(1);
                }
            }
        }
        SwarmStats {
            peers_connected: u16::try_from(swarm.connected.len()).unwrap_or(u16::MAX),
            peers_sending_to_us: sending,
            peers_getting_from_us: getting,
            webseeds_sending_to_us: 0,
            peers_from,
            known_peers_from,
        }
    }
}

fn record_source(counts: &mut PeerSourceCounts, source: PeerSource) {
    let slot = match source {
        PeerSource::Incoming => &mut counts.incoming,
        PeerSource::Lpd => &mut counts.lpd,
        PeerSource::Tracker => &mut counts.tracker,
        PeerSource::Dht => &mut counts.dht,
        PeerSource::Pex => &mut counts.pex,
        PeerSource::Resume => &mut counts.resume,
        PeerSource::Ltep => &mut counts.ltep,
    };
    *slot = slot.saturating_add(1);
}

fn private(e: &TorrentEntry) -> bool {
    e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private)
}
