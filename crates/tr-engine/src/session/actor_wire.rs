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

#[path = "actor_wire_choke.rs"]
mod actor_wire_choke;

use super::{SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn apply_wire_event(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        event: WireEvent,
        options: WireOptions,
        now: u64,
        now_unix: i64,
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
        let blamed = match &event {
            WireEvent::Piece { piece, offset, .. } => Some((*piece, *offset)),
            _ => None,
        };
        let block_info = blamed.map(|(p, off)| {
            let g = entry.torrent.blocks;
            (g, g.piece_loc(p, off, 0).block)
        });
        let before_dl = entry.resume.downloaded.unwrap_or_default();
        let applied = self.network.book.apply_wire(
            &mut control,
            peer,
            event,
            WireInput {
                entry: &mut *entry,
                storage,
                blocklist: &state.blocklist,
                torrent_dir: &state.dirs.torrents,
                now_unix,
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
            Err(crate::error::TorrentError::Storage(error))
                if crate::disk::cache::is_backpressure(&error) =>
            {
                self.work.pool_throttled = true;
                self.flush_wire_disk_if_needed(true);
                return Ok(());
            }
            Err(error) => {
                log::debug!("Peer wire work rejected: {error}");
                self.strike_peer(peer);
                self.disconnect(peer);
                return Ok(());
            }
        };
        if delta_dl > 0 {
            if let Some((piece, _)) = blamed {
                self.work.record_piece_peer(torrent, piece, peer);
            }
            if let Some((g, blk)) = block_info {
                let done = match &applied {
                    PeerAction::CheckPieces(pieces) => pieces.as_slice(),
                    _ => &[],
                };
                super::actor_dial::note_block(
                    &mut self.network.dial.want_plans,
                    torrent,
                    g,
                    blk,
                    done,
                );
            }
        }
        match applied {
            PeerAction::AvailabilityChanged => self.sync_peer_interest(peer, torrent, options, now),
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
        let now = i64::try_from(self.now_utp()).unwrap_or(i64::MAX);
        let now_unix = self.inbox.seams.clock.now_unix();
        if let Err(error) = self.on_peer_event(first, options, now, now_unix) {
            log::debug!("Peer event dropped: {error}");
        }
        for _ in 0..31 {
            if self.work.closing {
                break;
            }
            let Ok(event) = self.network.peers.try_recv() else {
                break;
            };
            if let Err(error) = self.on_peer_event(event, options, now, now_unix) {
                log::debug!("Peer event dropped: {error}");
            }
        }
        self.flush_wire_disk_if_needed(false);
        Ok(())
    }

    fn on_peer_event(
        &mut self,
        event: PeerIoEvent,
        o: WireOptions,
        now: i64,
        now_unix: i64,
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
        let ip = net
            .book
            .get(peer)
            .map(|a| a.connection.addr.socket_addr().ip());
        let events = net.book.on_event(&mut control, event, o, now);
        if let (Err(error), Some(ip)) = (&events, ip) {
            log::debug!("Peer protocol error: {error}");
            self.strike_ip(ip);
        }
        let state = &mut self.inbox.state;
        if piece_bytes > 0 {
            state.stats.add_uploaded(piece_bytes);
            if let Some(entry) = state.torrents.torrents.get_mut(&torrent) {
                let prev = entry.resume.uploaded.unwrap_or_default();
                entry.resume.uploaded = Some(prev.saturating_add(piece_bytes));
                entry.resume.activity_date = Some(now_unix);
                entry.flags.touch_activity_mono(now.max(0) as u64);
                entry.flags.mark_dirty(&mut entry.torrent);
                entry.torrent.mark_changed(now_unix);
            }
        }
        if self.network.book.get(peer).is_none() {
            self.disconnect(peer);
            return Ok(());
        }
        let mut need_refill = false;
        if let Ok(events) = events {
            let ms = now.max(0) as u64;
            for event in events {
                need_refill |= matches!(
                    event,
                    WireEvent::Piece { .. }
                        | WireEvent::Choke(false)
                        | WireEvent::Have(_)
                        | WireEvent::HaveAll
                        | WireEvent::Bitfield(_)
                        | WireEvent::Reject(_)
                        | WireEvent::KeepAlive
                );
                if let Err(error) = self.apply_wire_event(peer, torrent, event, o, ms, now_unix) {
                    if crate::disk::cache::is_backpressure(&error) {
                        self.work.pool_throttled = true;
                        self.flush_wire_disk_if_needed(true);
                        break;
                    }
                    log::debug!("Peer work failed: {error}");
                    self.strike_peer(peer);
                    self.disconnect(peer);
                    break;
                }
            }
        }
        if is_read && need_refill {
            self.refill_peer(peer, torrent, o, now.max(0) as u64);
        }
        if drained {
            self.pump_uploads();
        }
        Ok(())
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
