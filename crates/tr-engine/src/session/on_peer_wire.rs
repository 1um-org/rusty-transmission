#![forbid(unsafe_code)]

use tr_codec::wire::bt_msg::BLOCK_SIZE;

use crate::discovery::blocklist::Blocklist;
use crate::disk::ConfinedDir;
use crate::disk::cache::{BlockCache, BlockStorage};
use crate::error::TorrentError;
use crate::peer::pex::extract_pex_peers;
use crate::peer::wire::ltep_state::CLIENT_REQUEST_LIMIT;
use crate::peer::wire::piece_io::{PieceIo, PieceStatus, PieceStorage};
use crate::peer::wire::{WireEvent, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::session::on_io::on_block_received;
use crate::torrent::magnet_dl::MagnetDownload;
use crate::torrent::state::TorrentEntry;

use super::{PeerBook, PeerControl, private};

pub struct WireStorage<'a> {
    pub cache: &'a mut BlockCache,
    pub files: &'a mut dyn BlockStorage,
}

pub struct WireInput<'a> {
    pub entry: &'a mut TorrentEntry,
    pub storage: Option<WireStorage<'a>>,
    pub metadata: Option<(&'a mut MagnetDownload, u32)>,
    pub blocklist: &'a Blocklist,
    pub torrent_dir: &'a ConfinedDir,
}

#[derive(Debug)]
pub enum PeerAction {
    Ignored,
    AvailabilityChanged,
    CheckPieces(Vec<u32>),
    RequestUpload(BlockRequest),
    MetadataReady,
    Forward(WireEvent),
}

impl PeerBook {
    pub fn apply_wire(
        &mut self,
        control: &mut PeerControl<'_>,
        id: PeerConnectionId,
        event: WireEvent,
        mut input: WireInput<'_>,
        options: WireOptions,
        now_ms: u64,
    ) -> Result<PeerAction, TorrentError> {
        let Some(peer) = self.peers.get_mut(&id) else {
            return Ok(PeerAction::Ignored);
        };
        if peer.connection.torrent != input.entry.torrent.id {
            return Ok(PeerAction::Ignored);
        }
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
                    return Ok(PeerAction::Ignored);
                }
                let mut storage = PieceStorage {
                    torrent: torrent.id,
                    cache: storage.cache,
                    pool: control.pool,
                    files: storage.files,
                };
                let status = peer.pieces.receive(&mut storage, piece, offset, bytes)?;
                match status {
                    PieceStatus::Written(block) => {
                        let completed = on_block_received(input.entry, block)?;
                        input.entry.torrent.mark_changed((now_ms / 1000) as i64);
                        self.cancel_download_block(
                            control,
                            input.entry.torrent.id,
                            block,
                            options,
                            now_ms,
                        )?;
                        Ok(PeerAction::CheckPieces(completed))
                    }
                    PieceStatus::Unrequested | PieceStatus::Buffered => Ok(PeerAction::Ignored),
                }
            }
            WireEvent::MetadataData {
                piece,
                total_size,
                bytes,
            } if !private && !input.entry.torrent.has_metadata() => {
                let Some((download, expected_size)) = input.metadata.take() else {
                    return Ok(PeerAction::Ignored);
                };
                if expected_size != total_size || !download.accept_piece(piece as usize, &bytes)? {
                    return Ok(PeerAction::Ignored);
                }
                download.finish(input.entry, input.torrent_dir)?;
                input.entry.mark_edited((now_ms / 1000) as i64);
                self.refresh_metadata(control, input.entry);
                Ok(PeerAction::MetadataReady)
            }
            WireEvent::MetadataData { .. } => Ok(PeerAction::Ignored),
            WireEvent::MetadataRequest(_) | WireEvent::MetadataReject(_) if private => {
                Ok(PeerAction::Ignored)
            }

            WireEvent::PeerExchange(pex) => {
                if !private && options.pex_enabled {
                    for candidate in
                        extract_pex_peers(&pex, control.manager.family_policy, input.blocklist)
                    {
                        let _ = control.manager.add_candidate(
                            peer.connection.torrent,
                            candidate.addr.socket_addr(),
                            PeerSource::Pex,
                            input.blocklist,
                        );
                    }
                }
                Ok(PeerAction::Ignored)
            }
            WireEvent::DhtPort(_) if !peer.wire.allows_dht(options.dht_enabled) => {
                Ok(PeerAction::Ignored)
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
                let torrent = &input.entry.torrent;
                let geometry = torrent.blocks;
                let span = geometry.block_span_for_piece(request.piece);
                let can_serve = torrent.checked_pieces.test(request.piece as usize)
                    && span.begin < span.end
                    && torrent
                        .completed_blocks
                        .count_range(span.begin as usize, span.end as usize)
                        == (span.end - span.begin) as usize;
                let valid = request.length != 0
                    && request.length as usize <= BLOCK_SIZE
                    && request
                        .offset
                        .checked_add(request.length)
                        .is_some_and(|end| end <= geometry.piece_size_at(request.piece));
                if !peer.wire.local_choking
                    && valid
                    && can_serve
                    && peer.uploads.len() < CLIENT_REQUEST_LIMIT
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
            event => Ok(PeerAction::Forward(event)),
        }
    }

    fn refresh_metadata(&mut self, control: &mut PeerControl<'_>, entry: &TorrentEntry) {
        let mut rejected = Vec::new();
        for peer in self
            .peers
            .values_mut()
            .filter(|peer| peer.connection.torrent == entry.torrent.id)
        {
            peer.wire.set_private(private(entry));
            peer.pieces.clear(control.pool);
            peer.pieces = PieceIo::new(entry.torrent.blocks);
            if peer
                .inbound
                .set_piece_count(entry.torrent.blocks.piece_count() as usize)
                .is_err()
            {
                rejected.push(peer.connection.id);
            }
        }
        for id in rejected {
            self.disconnect(control, id);
        }
    }
}
