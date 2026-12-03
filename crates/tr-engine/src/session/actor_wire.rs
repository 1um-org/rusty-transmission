//! Apply wire ingress to checked torrent state and schedule uploads.

use std::io;
use std::net::SocketAddr;
use tr_codec::PeerId;

use crate::error::EngineError;
use crate::peer::wire::{WireEvent, WireOptions};
use crate::peer::{PeerConnectionId, PeerIoEvent};
use crate::session::on_peer::{PeerAction, PeerControl, WireInput, WireStorage};
use crate::torrent::TorrentId;
use crate::torrent::magnet_dl::MagnetDownload;

use super::{SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn apply_wire_event(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        event: WireEvent,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        if let WireEvent::MetadataData {
            piece,
            total_size,
            bytes,
        } = event
        {
            if self.try_stage_metadata(peer, torrent, piece, total_size, bytes)? {
                self.request_metadata(peer, torrent, options, now)?;
            }
            return Ok(());
        }
        let state = &mut self.inbox.state;
        let Some(entry) = state.torrents.torrents.get_mut(&torrent) else {
            return Ok(());
        };
        if !accepts_wire(entry) {
            return Ok(());
        }
        if let WireEvent::ExtensionHandshake(handshake) = &event
            && let Some(size) = handshake.metadata_size
            && let Some(magnet) = state.magnets.get(&entry.torrent.info_hash)
            && !self.network.metadata.contains_key(&torrent)
            && let Ok(download) = MagnetDownload::new(magnet.clone(), size)
            && let Ok(size) = u32::try_from(size)
        {
            self.network.metadata.insert(torrent, (size, download));
        }
        let storage = self
            .network
            .layouts
            .contains_key(&torrent)
            .then_some(WireStorage {
                cache: &mut state.cache,
            });
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let before_dl = entry.resume.downloaded.unwrap_or_default();
        let applied = self.network.book.apply_wire(
            &mut control,
            peer,
            event,
            WireInput {
                entry: &mut *entry,
                storage,
                metadata: None,
                blocklist: &state.blocklist,
                torrent_dir: &state.dirs.torrents,
            },
            options,
            now,
        );
        let delta_dl = entry
            .resume
            .downloaded
            .unwrap_or_default()
            .saturating_sub(before_dl);
        if delta_dl > 0 {
            state.stats.add_downloaded(delta_dl);
        }
        let applied = match applied {
            Ok(applied) => applied,
            Err(error) => {
                log::debug!("Peer wire work rejected: {error}");
                self.disconnect(peer);
                return Ok(());
            }
        };
        match applied {
            PeerAction::CheckPieces(pieces) => self.stage_pieces(torrent, pieces)?,
            PeerAction::RequestUpload(request) => self.read_upload(peer, torrent, request),
            PeerAction::Forward(WireEvent::DhtPort(port)) => {
                if let Some(dht) = &self.network.discovery.dht
                    && let Some(active) = self.network.book.get(peer)
                {
                    let mut addr = active.connection.addr.socket_addr();
                    addr.set_port(port.get());
                    dht.add_node(addr);
                }
            }
            PeerAction::Forward(WireEvent::ExtensionHandshake(_)) => {
                self.request_metadata(peer, torrent, options, now)?
            }
            PeerAction::Forward(WireEvent::MetadataRequest(piece)) => {
                self.serve_metadata(peer, torrent, piece, options, now)?
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn on_peer_batch(&mut self, first: PeerIoEvent) -> Result<(), EngineError> {
        let options = self.wire_options();
        let now = self.inbox.seams.clock.now_millis();
        self.on_peer_event(first, options, now)?;
        for _ in 0..15 {
            if self.work.closing {
                break;
            }
            let Ok(event) = self.network.peers.try_recv() else {
                break;
            };
            self.on_peer_event(event, options, now)?;
        }
        self.flush_wire_disk_if_needed(false);
        Ok(())
    }

    fn on_peer_event(
        &mut self,
        event: PeerIoEvent,
        o: WireOptions,
        now: i64,
    ) -> Result<(), EngineError> {
        let is_read = matches!(&event, PeerIoEvent::Read { .. });
        let (peer, drained, piece_bytes) = match &event {
            PeerIoEvent::Read { peer, .. } | PeerIoEvent::Closed { peer, .. } => (*peer, false, 0),
            PeerIoEvent::Written {
                peer, piece_bytes, ..
            } => (*peer, true, *piece_bytes as u64),
            PeerIoEvent::UploadReleased { peer, .. } => (*peer, true, 0),
        };
        let Some(&torrent) = self.network.peers_by_id.get(&peer) else {
            return Ok(());
        };
        let torrents = &self.inbox.state.torrents.torrents;
        if !torrents.get(&torrent).is_some_and(accepts_wire) {
            self.disconnect(peer);
            return Ok(());
        }
        let state = &mut self.inbox.state;
        let net = &mut self.network;
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let events = net.book.on_event(&mut control, event, o, now);
        if piece_bytes > 0 {
            state.stats.add_uploaded(piece_bytes);
            if let Some(entry) = state.torrents.torrents.get_mut(&torrent) {
                let prev = entry.resume.uploaded.unwrap_or_default();
                entry.resume.uploaded = Some(prev.saturating_add(piece_bytes));
                entry.flags.mark_dirty(&mut entry.torrent);
                entry.torrent.mark_changed(now / 1000);
            }
        }
        if self.network.book.get(peer).is_none() {
            self.disconnect(peer);
            return Ok(());
        }
        if let Ok(events) = events {
            let ms = now.max(0) as u64;
            for event in events {
                if let Err(error) = self.apply_wire_event(peer, torrent, event, o, ms) {
                    log::debug!("Peer work failed: {error}");
                    self.disconnect(peer);
                    break;
                }
            }
        }
        if is_read {
            self.refill_peer(peer, torrent, o, now.max(0) as u64);
        }
        if drained {
            self.pump_uploads();
        }
        Ok(())
    }

    pub(super) fn rechoke(&mut self) {
        use crate::peer::choke::{ChokePeerInput, RechokeConfig};
        use tr_codec::wire::bt_msg::BtMsg::{Choke, Unchoke};

        let n = &self.network;
        let peers: Vec<_> = n
            .peers_by_id
            .keys()
            .filter_map(|&id| {
                let p = n.book.get(id)?;
                Some(ChokePeerInput {
                    id,
                    rate: 0,
                    is_interested: p.wire.remote_interested,
                    was_choked: p.wire.local_choking,
                    is_upload_only: p.inbound.availability().percent() == 1.0,
                })
            })
            .collect();
        let (now, options) = (self.inbox.seams.clock.now_millis(), self.wire_options());
        let (network, state) = (&mut self.network, &mut self.inbox.state);
        let mut control = PeerControl {
            manager: &mut network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let decisions = network
            .choker
            .rechoke_uploads(&peers, RechokeConfig::default(), now);
        let (book, ms) = (&mut network.book, now.max(0) as u64);
        for d in decisions {
            let msg = if d.choke { Choke } else { Unchoke };
            let _ = book.queue(&mut control, d.peer, msg, options, ms);
        }
        self.prune_utp_orphans();
    }

    pub(super) fn prune_utp_orphans(&mut self) {
        if self.network.utp_ids.is_empty() {
            return;
        }
        let (utp_ids, book) = (&self.network.utp_ids, &self.network.book);
        let gone: Vec<_> = utp_ids
            .keys()
            .copied()
            .filter(|&p| book.get(p).is_none())
            .collect();
        if gone.is_empty() {
            return;
        }
        let now = self.now_utp();
        let net = &mut self.network;
        for peer in gone {
            net.peers_by_id.remove(&peer);
            net.dial.cursor.remove(&peer);
            if let Some(id) = net.utp_ids.remove(&peer) {
                super::close_conn(&mut net.utp, id, now);
            }
        }
        self.touch_view();
    }

    pub(super) fn retry_utp_tcp(&mut self, id: crate::peer::utp::UtpConnectionId) {
        let (_, tcp_ok, _) =
            crate::session::on_io::transport_prefs(&self.inbox.config.raw_settings);
        if let Some((hash, peer)) = self.network.dial.waiting.remove(&id)
            && !self.work.closing
            && tcp_ok
        {
            let _ = self.dial_tcp(peer, hash);
        }
    }
}

pub(super) fn port_result(
    family: Option<crate::net::IpFamily>,
    bytes: &[u8],
) -> tr_codec::json::Value {
    use crate::net::IpFamily::{V4, V6};

    let open = ("port_is_open", bytes.starts_with(b"1").into());
    let protocol = match family {
        Some(V4) => "ipv4",
        Some(V6) => "ipv6",
        None => return super::actor_commands::object([open]),
    };
    super::actor_commands::object([open, ("ip_protocol", protocol.into())])
}

pub(super) fn compact_addr(address: tr_codec::CompactAddr) -> SocketAddr {
    match address {
        tr_codec::CompactAddr::V4(addr) => SocketAddr::new(addr.ip.into(), addr.port),
        tr_codec::CompactAddr::V6(addr) => SocketAddr::new(addr.ip.into(), addr.port),
    }
}

pub(super) fn make_peer_id(rng: &mut crate::seams::RngMode) -> io::Result<PeerId> {
    let mut bytes = [0; 12];
    rng.fill_bytes(&mut bytes)?;
    Ok(PeerId::from_random_bytes(PeerId::TR4140_PREFIX, bytes))
}
