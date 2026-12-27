#![forbid(unsafe_code)]

//! Peer-wire event application to torrent blocks, uploads, PEX, and piece counters.

use tr_codec::json::Value;
use tr_codec::wire::bt_msg::BLOCK_SIZE;
use tr_codec::wire::ltep::CLIENT_REQQ_DEFAULT;

use crate::bandwidth::{Direction, PeerKey};
use crate::discovery::blocklist::Blocklist;
use crate::disk::{ConfinedDir, cache::BlockCache};
use crate::error::TorrentError;
use crate::peer::pex::extract_pex_peers_with_utp_counted;
use crate::peer::wire::piece_io::{PieceCounts, PieceStatus};
use crate::peer::wire::{WireEvent, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::session::on_io::on_block_received;
use crate::torrent::state::TorrentEntry;

use super::{PeerBook, PeerControl, private};

#[path = "on_peer_wire_pex.rs"]
mod on_peer_wire_pex;
#[cfg(test)]
#[path = "on_peer_wire_tests.rs"]
mod tests;

fn is_private(entry: &TorrentEntry) -> bool {
    private(entry)
}

/// Duplicate-request cancel scans only run this close to completion.
const ENDGAME_BLOCKS: usize = 512;
/// Maximum queued uploads per peer.
/// Largest inbound request queue a peer may be offered; the smallest is `MIN_REQQ`.
pub const UPLOAD_QUEUE_CAP: usize = 512;
const MIN_REQQ: usize = 16;

/// The `reqq` we advertise, and so the number of uploads each peer may queue.
pub(crate) fn advertised_reqq(raw: &Value) -> usize {
    let wanted = crate::session::settings::number(raw, "reqq", u64::from(CLIENT_REQQ_DEFAULT));
    usize::try_from(wanted)
        .unwrap_or(UPLOAD_QUEUE_CAP)
        .clamp(MIN_REQQ, UPLOAD_QUEUE_CAP)
}

pub struct WireStorage<'a> {
    pub cache: &'a mut BlockCache,
}

pub struct WireInput<'a> {
    pub entry: &'a mut TorrentEntry,
    pub storage: Option<WireStorage<'a>>,
    pub blocklist: &'a Blocklist,
    pub torrent_dir: &'a ConfinedDir,
    pub now_unix: i64,
}

#[derive(Debug)]
pub enum PeerAction {
    Ignored,
    AvailabilityChanged,
    CheckPieces(Vec<u32>),
    RequestUpload(BlockRequest),
    Forward(WireEvent),
}

impl PeerBook {
    pub fn apply_wire(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        event: WireEvent,
        input: WireInput<'_>,
        options: WireOptions,
        now_ms: u64,
    ) -> Result<PeerAction, TorrentError> {
        self.apply_wire_with_endgame(control, id, event, input, options, (now_ms, None))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "wire events share one ordered peer and torrent state transition"
    )]
    pub(in crate::session) fn apply_wire_with_endgame(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        event: WireEvent,
        input: WireInput<'_>,
        options: WireOptions,
        (now_ms, endgame): (u64, Option<bool>),
    ) -> Result<PeerAction, TorrentError> {
        let Some(peer) = self
            .peers
            .get_mut(&id)
            .filter(|p| p.connection.torrent == input.entry.torrent.id)
        else {
            return Ok(PeerAction::Ignored);
        };
        let private = private(input.entry);
        peer.wire.set_private(private);
        match event {
            WireEvent::Piece {
                piece,
                offset,
                bytes,
            } => {
                let Some(storage) = input.storage else {
                    return Ok(PeerAction::Ignored);
                };
                let torrent = &input.entry.torrent;
                let block = torrent.blocks.piece_loc(piece, offset, 0).block;
                if torrent.completed_blocks.test(block as usize) {
                    let dup = PieceCounts::completed_dup(bytes.len());
                    control.manager.telemetry_mut().absorb_pieces(dup);
                    if let Ok(length) = u32::try_from(bytes.len()) {
                        peer.pieces.cancel(BlockRequest {
                            piece,
                            offset,
                            length,
                        });
                    }
                    return Ok(PeerAction::Ignored);
                }
                let len = bytes.len() as u64;
                let (received, mut pc) = peer.pieces.receive_cached_counted(
                    storage.cache,
                    control.pool,
                    torrent.id,
                    piece,
                    offset,
                    bytes,
                );
                pc.block_bytes = 0;
                control.manager.telemetry_mut().absorb_pieces(pc);
                let PieceStatus::Written(block) = received? else {
                    return Ok(PeerAction::Ignored);
                };
                control.bandwidth.consume(
                    PeerKey(id.0),
                    Direction::Download,
                    len,
                    true,
                    now_ms as i64,
                );
                input.entry.resume.activity_date = Some(input.now_unix);
                let completed = on_block_received(input.entry, block)?;
                input.entry.flags.touch_activity_mono(now_ms);
                input.entry.torrent.mark_changed(input.now_unix);
                if endgame.unwrap_or_else(|| is_endgame(input.entry)) {
                    self.cancel_download_block(
                        control,
                        input.entry.torrent.id,
                        block,
                        options,
                        now_ms,
                    )?;
                }
                Ok(if completed.is_empty() {
                    PeerAction::Ignored
                } else {
                    PeerAction::CheckPieces(completed)
                })
            }
            WireEvent::MetadataRequest(_) | WireEvent::MetadataReject(_) if private => {
                Ok(PeerAction::Ignored)
            }
            WireEvent::MetadataRequest(piece) => {
                peer.wire.pop_metadata_request();
                Ok(PeerAction::Forward(WireEvent::MetadataRequest(piece)))
            }
            WireEvent::PeerExchange(pex) => {
                if !private && options.pex_enabled {
                    let mut added = 0u64;
                    let policy = control.manager.family_policy;
                    let (found, blocked) =
                        extract_pex_peers_with_utp_counted(&pex, policy, input.blocklist);
                    control.manager.telemetry_mut().note_blocklist_hits(blocked);
                    for c in found {
                        let new = control.manager.add_candidate(
                            peer.connection.torrent,
                            c.addr.socket_addr(),
                            PeerSource::Pex,
                            input.blocklist,
                        );
                        if let Some(supports_utp) = c.supports_utp {
                            control.manager.set_candidate_utp_capable(
                                peer.connection.torrent,
                                c.addr.socket_addr(),
                                supports_utp,
                            );
                        }
                        added = added.saturating_add(u64::from(matches!(new, Ok(true))));
                    }
                    self.pex_peers = self.pex_peers.saturating_add(added);
                }
                Ok(PeerAction::Ignored)
            }
            WireEvent::DhtPort(_) if !peer.wire.allows_dht(options.dht_enabled) => {
                Ok(PeerAction::Ignored)
            }
            WireEvent::Choke(true) => {
                let _ = peer.pieces.on_remote_choke(&peer.wire);
                Ok(PeerAction::Forward(WireEvent::Choke(true)))
            }
            WireEvent::Have(_)
            | WireEvent::Bitfield(_)
            | WireEvent::HaveAll
            | WireEvent::HaveNone => Ok(PeerAction::AvailabilityChanged),
            WireEvent::Reject(request) => {
                peer.pieces.cancel(request);
                Ok(PeerAction::Ignored)
            }
            WireEvent::Request(request) => {
                let (t, g) = (&input.entry.torrent, input.entry.torrent.blocks);
                let span = g.block_span_for_piece(request.piece);
                let can_serve = t.checked_pieces.test(request.piece as usize)
                    && span.begin < span.end
                    && t.completed_blocks
                        .count_range(span.begin as usize, span.end as usize)
                        == (span.end - span.begin) as usize;
                let valid = request.length != 0
                    && request.length as usize <= BLOCK_SIZE
                    && request
                        .offset
                        .checked_add(request.length)
                        .is_some_and(|end| end <= g.piece_size_at(request.piece));
                if !peer.wire.local_choking && valid && can_serve && peer.uploads.len() < peer.reqq
                {
                    if peer.uploads.insert(request) {
                        return Ok(PeerAction::RequestUpload(request));
                    }
                } else {
                    self.reject(control, id, request, options, now_ms)?;
                }
                Ok(PeerAction::Ignored)
            }
            WireEvent::Cancel(request) => {
                if peer.uploads.remove(&request) {
                    self.reject(control, id, request, options, now_ms)?;
                }
                Ok(PeerAction::Ignored)
            }
            ev @ (WireEvent::KeepAlive
            | WireEvent::Choke(false)
            | WireEvent::Interested(_)
            | WireEvent::Suggest(_)
            | WireEvent::AllowedFast(_)
            | WireEvent::DhtPort(_)
            | WireEvent::ExtensionHandshake(_)
            | WireEvent::MetadataData { .. }
            | WireEvent::MetadataReject(_)) => Ok(PeerAction::Forward(ev)),
        }
    }
}

pub fn wanted_block_counts(
    t: &crate::torrent::Torrent,
    wanted: &tr_codec::bitfield::Bitfield,
) -> (u64, u64) {
    let (mut total, mut done, mut next_b) = (0u64, 0u64, 0u32);
    for p in (0..t.blocks.piece_count()).filter(|&p| wanted.test(p as usize)) {
        let bs = t.blocks.block_span_for_piece(p);
        let begin = bs.begin.max(next_b);
        if begin < bs.end {
            total += u64::from(bs.end - begin);
            done += t
                .completed_blocks
                .count_range(begin as usize, bs.end as usize) as u64;
            next_b = bs.end;
        }
    }
    (total, done)
}

fn is_endgame(entry: &TorrentEntry) -> bool {
    let t = &entry.torrent;
    if !entry.resume.dnd.iter().any(|&dnd| dnd) {
        return (t.blocks.block_count() as usize).saturating_sub(t.completed_blocks.count())
            <= ENDGAME_BLOCKS;
    }
    let Some(meta) = t.metainfo.as_ref() else {
        return false;
    };
    let mut wanted = tr_codec::bitfield::Bitfield::new(t.blocks.piece_count() as usize);
    for (idx, file) in meta.files.iter().enumerate() {
        if !entry.resume.dnd.get(idx).copied().unwrap_or(false) && file.length > 0 {
            wanted.set_span(file.begin_piece as usize, file.end_piece as usize, true);
        }
    }
    let (total, done) = wanted_block_counts(t, &wanted);
    total.saturating_sub(done) <= ENDGAME_BLOCKS as u64
}
