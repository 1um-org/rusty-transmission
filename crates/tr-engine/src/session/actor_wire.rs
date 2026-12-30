//! Apply wire ingress to checked torrent state and schedule uploads.

use std::net::SocketAddr;

use crate::error::EngineError;
use crate::peer::wire::{WireEvent, WireOptions};
use crate::peer::{PeerConnectionId, PeerIoEvent};
use crate::session::on_peer::{PeerAction, PeerControl, WireInput, WireStorage};
use crate::session::peer_strikes::StrikeReason;
use crate::session::timers::{PieceSource, record_block};
use crate::stats::telemetry::DisconnectReason;
use crate::torrent::TorrentId;

#[path = "actor_wire_choke.rs"]
mod actor_wire_choke;
#[path = "actor_wire_followup.rs"]
mod actor_wire_followup;
use actor_wire_followup::Followups;
pub(super) use actor_wire_followup::micros;

/// Reactor state for peer work that spans events.
#[derive(Default)]
pub(super) struct PeerWork {
    pub(super) serve: super::actor_verify::serve::MetadataServe,
    followups: Followups,
}

use super::actor_dial::{WantPlan, note_block, with_plan};
use super::{SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn accepts_handshake(&self, entry: &crate::torrent::state::TorrentEntry) -> bool {
        accepts_wire(entry) && !self.inbox.restored.contains(&entry.torrent.id)
    }

    pub(super) fn apply_wire_event(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        event: WireEvent,
        options: WireOptions,
        now: u64,
        now_unix: i64,
    ) -> Result<bool, EngineError> {
        if let WireEvent::MetadataData {
            piece,
            total_size,
            bytes,
        } = event
        {
            if self.try_stage_metadata(peer, torrent, piece, total_size, bytes)? {
                self.request_metadata(peer, torrent, options, now)?;
            }
            return Ok(false);
        }
        if matches!(&event, WireEvent::ExtensionHandshake(_)) {
            self.seed_metadata_from_peer(peer, torrent, now);
        }
        if let WireEvent::Cancel(req) = &event
            && self
                .network
                .book
                .get(peer)
                .is_some_and(|a| a.uploads.contains(req))
        {
            self.work.remove_upload_req(peer, *req);
        }
        let state = &mut self.inbox.state;
        let Some(entry) = state
            .torrents
            .torrents
            .get_mut(&torrent)
            .filter(|e| accepts_wire(e))
        else {
            return Ok(false);
        };
        let blamed = match &event {
            WireEvent::Piece { piece, offset, .. } => Some((*piece, *offset)),
            _ => None,
        };
        let plans = &mut self.network.dial.want_plans;
        let endgame = blamed.map(|_| with_plan(plans, torrent, entry, WantPlan::is_endgame));
        let has_layout = self.network.layouts.contains_key(&torrent);
        let storage = has_layout.then_some(WireStorage {
            cache: &mut state.cache,
        });
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let block_info = blamed.map(|(p, off)| {
            let g = entry.torrent.blocks;
            (g, g.piece_loc(p, off, 0).block)
        });
        let before_dl = entry.resume.downloaded.unwrap_or_default();
        let applied = self.network.book.apply_wire_with_endgame(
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
            (now, endgame),
        );
        let after_dl = entry.resume.downloaded.unwrap_or_default();
        let delta_dl = after_dl.saturating_sub(before_dl);
        if delta_dl > 0 {
            state.stats.add_downloaded(delta_dl);
            self.network
                .discovery
                .announcer
                .download(entry.torrent.info_hash, delta_dl);
            let tele = self.network.manager.telemetry_mut();
            tele.note_block(delta_dl, endgame == Some(true));
        }
        let applied = match applied {
            Ok(applied) => applied,
            Err(crate::error::TorrentError::Storage(error))
                if crate::disk::cache::is_backpressure(&error) =>
            {
                self.set_pool_throttled(true);
                self.flush_wire_disk_if_needed(true);
                return Ok(false);
            }
            Err(error) => {
                log::debug!("Peer wire work rejected: {error}");
                self.strike_peer(peer, StrikeReason::Wire);
                self.disconnect_with(peer, DisconnectReason::ProtocolError);
                return Ok(false);
            }
        };
        if delta_dl > 0
            && let Some((g, blk)) = block_info
        {
            let active = self.network.book.get(peer);
            let source = active.map(|a| PieceSource::Peer(a.connection.addr.socket_addr().ip()));
            record_block(&mut self.work.piece_blame, &entry.torrent, blk, source);
            let done = match &applied {
                PeerAction::CheckPieces(pieces) => pieces.as_slice(),
                _ => &[],
            };
            note_block(&mut self.network.dial.want_plans, torrent, g, blk, done);
        }
        match applied {
            PeerAction::AvailabilityChanged => return Ok(true),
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
        Ok(false)
    }

    fn on_peer_event(
        &mut self,
        event: PeerIoEvent,
        o: WireOptions,
        now: u64,
        now_unix: i64,
        after: &mut Followups,
    ) -> Result<bool, EngineError> {
        let is_read = matches!(&event, PeerIoEvent::Read { .. });
        let (peer, drained, piece_bytes) = match &event {
            PeerIoEvent::Read { peer, .. } | PeerIoEvent::Closed { peer, .. } => (*peer, false, 0),
            PeerIoEvent::Written {
                peer, piece_bytes, ..
            } => (*peer, true, *piece_bytes as u64),
        };
        let Some(&torrent) = self.network.peers_by_id.get(&peer) else {
            return Ok(false);
        };
        let torrents = &self.inbox.state.torrents.torrents;
        if !torrents.get(&torrent).is_some_and(accepts_wire) {
            self.disconnect_with(peer, DisconnectReason::StopOrShutdown);
            return Ok(true);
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
        let events = net.book.on_event(
            &mut control,
            event,
            o,
            i64::try_from(now).unwrap_or(i64::MAX),
        );
        if let (Err(error), Some(ip)) = (&events, ip) {
            log::debug!("Peer protocol error: {error}");
            self.strike_ip(ip, StrikeReason::Wire);
            // No-op when the strike banned (and already disconnected) the peer.
            self.disconnect_with(peer, DisconnectReason::ProtocolError);
        }
        let state = &mut self.inbox.state;
        if piece_bytes > 0 {
            state.stats.add_uploaded(piece_bytes);
            self.network
                .manager
                .telemetry_mut()
                .note_uploaded(piece_bytes);
            if let Some(entry) = state.torrents.torrents.get_mut(&torrent) {
                self.network
                    .discovery
                    .announcer
                    .upload(entry.torrent.info_hash, piece_bytes);
                let prev = entry.resume.uploaded.unwrap_or_default();
                entry.resume.uploaded = Some(prev.saturating_add(piece_bytes));
                entry.resume.activity_date = Some(now_unix);
                entry.flags.touch_activity_mono(now);
                entry.flags.mark_dirty(&mut entry.torrent);
                entry.torrent.mark_changed(now_unix);
            }
        }
        if self.network.book.get(peer).is_none() {
            self.disconnect_with(peer, DisconnectReason::StopOrShutdown);
            return Ok(true);
        }
        let (mut need_refill, mut avail_changed) = (false, false);
        if let Ok(events) = events {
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
                match self.apply_wire_event(peer, torrent, event, o, now, now_unix) {
                    Ok(changed) => avail_changed |= changed,
                    Err(error) if crate::disk::cache::is_backpressure(&error) => {
                        self.set_pool_throttled(true);
                        self.flush_wire_disk_if_needed(true);
                        break;
                    }
                    Err(error) => {
                        log::debug!("Peer work failed: {error}");
                        self.strike_peer(peer, StrikeReason::Wire);
                        self.disconnect_with(peer, DisconnectReason::ProtocolError);
                        break;
                    }
                }
            }
        }
        after.note(peer, torrent, avail_changed, is_read && need_refill);
        if drained && !self.work.upload_queue.is_empty() {
            self.pump_uploads();
        }
        Ok(true)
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
