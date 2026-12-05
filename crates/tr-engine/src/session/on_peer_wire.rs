#![forbid(unsafe_code)]

use tr_codec::wire::bt_msg::BLOCK_SIZE;

use crate::bandwidth::{Direction, PeerKey};
use crate::discovery::blocklist::Blocklist;
use crate::disk::{ConfinedDir, cache::BlockCache};
use crate::error::TorrentError;
use crate::peer::pex::extract_pex_peers;
use crate::peer::wire::ltep_state::CLIENT_REQUEST_LIMIT;
use crate::peer::wire::piece_io::{PieceIo, PieceStatus};
use crate::peer::wire::{WireEvent, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId, PeerSource};
use crate::session::on_io::on_block_received;
use crate::torrent::state::TorrentEntry;

use super::{PeerBook, PeerControl, private};

/// Duplicate-request cancel scans only run this close to completion.
const ENDGAME_BLOCKS: usize = 512;
/// Maximum queued uploads per peer.
pub(crate) const UPLOAD_QUEUE_CAP: usize = 64;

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
        mut input: WireInput<'_>,
        options: WireOptions,
        now_ms: u64,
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
                    return Ok(PeerAction::Ignored);
                }
                let len = bytes.len() as u64;
                let status = peer.pieces.receive_cached(
                    storage.cache,
                    control.pool,
                    torrent.id,
                    piece,
                    offset,
                    bytes,
                )?;
                let PieceStatus::Written(block) = status else {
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
                if is_endgame(input.entry) {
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
                    for c in extract_pex_peers(&pex, control.manager.family_policy, input.blocklist)
                    {
                        let _ = control.manager.add_candidate(
                            peer.connection.torrent,
                            c.addr.socket_addr(),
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
                if !peer.wire.local_choking
                    && valid
                    && can_serve
                    && peer.uploads.len() < UPLOAD_QUEUE_CAP.min(CLIENT_REQUEST_LIMIT)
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

    pub fn broadcast_pex(
        &mut self,
        control: &mut PeerControl<'_>,
        torrents: &std::collections::BTreeMap<crate::torrent::TorrentId, TorrentEntry>,
        options: WireOptions,
        now_ms: i64,
    ) {
        use crate::peer::{PeerDirection, TransportKind, pex::pex_info};
        if !options.pex_enabled {
            return;
        }
        let mut targets = Vec::new();
        for (&id, p) in &self.peers {
            let tid = p.connection.torrent;
            let tor_len = self.by_torrent.get(&tid).map_or(0, Vec::len);
            if p.pex.is_due(now_ms)
                && p.wire.allows_pex()
                && p.wire.remote_extensions.ut_pex.is_some()
                && (tor_len > 1 || !p.pex.is_due(i64::MIN))
                && torrents.get(&tid).is_some_and(|e| !private(e))
            {
                targets.push((id, tid, tor_len > 1));
            }
        }
        if targets.is_empty() {
            return;
        }
        let mut by_tor: std::collections::BTreeMap<_, Vec<_>> = std::collections::BTreeMap::new();
        for &(_, tid, need_others) in &targets {
            if !need_others || by_tor.contains_key(&tid) {
                continue;
            }
            let list = self
                .by_torrent
                .get(&tid)
                .into_iter()
                .flatten()
                .filter_map(|&pid| {
                    let (p, c) = (self.peers.get(&pid)?, &self.peers.get(&pid)?.connection);
                    pex_info(
                        c.addr.socket_addr(),
                        c.direction == PeerDirection::Inbound,
                        c.transport == TransportKind::Utp,
                        p.encrypted,
                        p.wire.remote_listen_port,
                    )
                    .map(|info| (pid, info))
                });
            by_tor.insert(tid, list.collect());
        }
        for (id, tid, need_others) in targets {
            let others: Vec<_> = if !need_others {
                Vec::new()
            } else {
                by_tor.get(&tid).map_or(Vec::new(), |list| {
                    list.iter()
                        .filter(|&&(oid, _)| oid != id)
                        .map(|&(_, i)| i)
                        .collect()
                })
            };
            let _ = self.send_pex(control, id, &others, options, now_ms);
        }
    }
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
    let (pieces, mut left, mut next_p, mut next_b) = (t.blocks.piece_count(), 0usize, 0u32, 0u32);
    for (idx, file) in meta.files.iter().enumerate() {
        if entry.resume.dnd.get(idx).copied().unwrap_or(false) || file.length == 0 {
            continue;
        }
        let span = t
            .file_pieces
            .as_ref()
            .and_then(|fp| fp.piece_span_for_file(idx));
        let (bp, ep) = (
            span.map_or(file.begin_piece, |s| s.begin).max(next_p),
            span.map_or(file.end_piece, |s| s.end).min(pieces),
        );
        if bp >= ep {
            continue;
        }
        next_p = ep;
        for p in bp..ep {
            let bs = t.blocks.block_span_for_piece(p);
            if t.checked_pieces.test(p as usize) {
                next_b = next_b.max(bs.end);
                continue;
            }
            let begin = bs.begin.max(next_b);
            if begin < bs.end {
                let done = t
                    .completed_blocks
                    .count_range(begin as usize, bs.end as usize);
                left += ((bs.end - begin) as usize).saturating_sub(done);
                next_b = bs.end;
                if left > ENDGAME_BLOCKS {
                    return false;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::peer::wire::{
        PeerWire, inbound::Inbound, outbound::Outbound, peer_io_channels, peer_io_event_channel,
    };
    use crate::peer::{
        PeerAddr, PeerConnection, PeerDirection, PeerIoChannels, TransportKind, mgr::PeerManager,
    };
    use crate::session::on_peer::{ActivePeer, on_peer_tick::PeerRates};
    use crate::torrent::{Torrent, TorrentId};
    use crate::{
        bandwidth::BandwidthTree, disk::cache::BlockPool, net::FamilyPolicy, seams::PrivacyProfile,
    };
    use bytes::{Bytes, BytesMut};
    use std::collections::{BTreeMap, BTreeSet};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
    use tr_codec::{InfoHash, PeerId, wire::handshake_frame::BtHandshakeFlags};

    fn add_peer(
        book: &mut PeerBook,
        tid: TorrentId,
        pid: u64,
        n: usize,
        b: tr_codec::geometry::BlockInfo,
    ) -> Result<PeerIoChannels, Box<dyn std::error::Error>> {
        let (tx, _rx) = peer_io_event_channel();
        let (mailbox, ch) = peer_io_channels(tx);
        let id = PeerConnectionId(pid);
        let addr = PeerAddr::new(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::new(198, 51, 100, pid as u8)),
            6881,
        ))?;
        let mut wire = PeerWire::new(
            false,
            BtHandshakeFlags {
                ltep: true,
                ..Default::default()
            },
            0,
        );
        wire.remote_extensions.ut_pex = Some(1);
        book.peers.insert(
            id,
            ActivePeer {
                connection: PeerConnection {
                    id,
                    torrent: tid,
                    addr,
                    transport: TransportKind::Tcp,
                    direction: PeerDirection::Outbound,
                },
                peer_id: PeerId([pid as u8; 20]),
                encrypted: false,
                wire,
                inbound: Inbound::new(Some(n)),
                pieces: PieceIo::new(b),
                input: BytesMut::new(),
                outbound: Outbound::new(id),
                uploads: BTreeSet::new(),
                rates: PeerRates::default(),
                pex: crate::peer::pex::PexPeerState::new(),
                mailbox,
                abort: Box::new(|| {}),
            },
        );
        book.by_torrent.entry(tid).or_default().push(id);
        Ok(ch)
    }

    fn make_entry(
        tid: TorrentId,
        f0: u64,
        f1: u64,
        dnd0: bool,
    ) -> Result<TorrentEntry, Box<dyn std::error::Error>> {
        let (ps, count) = (16_384u32, (f0 + f1) / 16_384);
        let file = |i, len| TorrentFile {
            path: format!("f{i}"),
            length: len,
            begin_piece: 0,
            end_piece: 0,
        };
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([1; 20])),
            name: "t".into(),
            piece_size: ps,
            piece_count: count as u32,
            pieces: vec![[1; 20]; count as usize],
            total_size: f0 + f1,
            files: vec![file(0, f0), file(1, f1)],
            ..TorrentMetainfo::default()
        };
        let mut entry =
            TorrentEntry::new(Torrent::from_metainfo(tid, meta)?, String::new(), None, 0);
        entry.resume.dnd = vec![dnd0, false];
        Ok(entry)
    }

    #[test]
    fn dnd_endgame_cancels_and_empty_pex_diff_preserves_last_sent()
    -> Result<(), Box<dyn std::error::Error>> {
        let (tid, opts) = (
            TorrentId(1),
            WireOptions {
                dht_enabled: false,
                pex_enabled: true,
            },
        );
        let (mut mgr, mut bw, mut pool) = (
            PeerManager::new(10, FamilyPolicy::V4Only),
            BandwidthTree::default(),
            BlockPool::new(),
        );
        let mut ctrl = PeerControl {
            manager: &mut mgr,
            bandwidth: &mut bw,
            pool: &mut pool,
        };
        assert!(!is_endgame(&make_entry(
            tid,
            600 * 16_384,
            2 * 16_384,
            false
        )?));
        let (mut book, mut entry) = (
            PeerBook::default(),
            make_entry(tid, 600 * 16_384, 2 * 16_384, true)?,
        );
        let (b, n) = (
            entry.torrent.blocks,
            entry.torrent.blocks.piece_count() as usize,
        );
        let (ch1, mut ch2) = (
            add_peer(&mut book, tid, 1, n, b)?,
            add_peer(&mut book, tid, 2, n, b)?,
        );
        let req = BlockRequest {
            piece: 600,
            offset: 0,
            length: 16_384,
        };
        for id in [PeerConnectionId(1), PeerConnectionId(2)] {
            if let Some(p) = book.peers.get_mut(&id) {
                assert!(p.pieces.track(&p.wire, req, 0)?);
            }
        }
        let (mut cache, bl, dir) = (
            BlockCache::new(1 << 20),
            Blocklist::new(false),
            ConfinedDir::open_root(std::env::temp_dir(), PrivacyProfile::UpstreamCompat)?,
        );
        let input = WireInput {
            entry: &mut entry,
            storage: Some(WireStorage { cache: &mut cache }),
            blocklist: &bl,
            torrent_dir: &dir,
            now_unix: 1,
        };
        let act = book.apply_wire(
            &mut ctrl,
            PeerConnectionId(1),
            WireEvent::Piece {
                piece: 600,
                offset: 0,
                bytes: Bytes::from(vec![0u8; 16_384]),
            },
            input,
            opts,
            100,
        )?;
        assert!(
            matches!(act, PeerAction::CheckPieces(_))
                && book
                    .peers
                    .get(&PeerConnectionId(2))
                    .is_some_and(|p| p.pieces.pending() == 0)
                && ch2.commands.try_recv().is_ok()
        );

        let (mut pex_book, pex_entry) =
            (PeerBook::default(), make_entry(tid, 16_384, 16_384, false)?);
        let (pb, pn) = (
            pex_entry.torrent.blocks,
            pex_entry.torrent.blocks.piece_count() as usize,
        );
        let (mut c1, torrents) = (
            add_peer(&mut pex_book, tid, 1, pn, pb)?,
            BTreeMap::from([(tid, pex_entry)]),
        );
        pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 0);
        assert!(
            c1.commands.try_recv().is_err()
                && pex_book
                    .peers
                    .get(&PeerConnectionId(1))
                    .is_some_and(|p| p.pex.is_due(0))
        );
        let c2 = add_peer(&mut pex_book, tid, 2, pn, pb)?;
        pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 1_000);
        assert!(c1.commands.try_recv().is_ok());
        pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 91_000);
        assert!(
            c1.commands.try_recv().is_err()
                && pex_book
                    .peers
                    .get(&PeerConnectionId(1))
                    .is_some_and(|p| p.pex.is_due(91_000))
        );
        let c3 = add_peer(&mut pex_book, tid, 3, pn, pb)?;
        pex_book.broadcast_pex(&mut ctrl, &torrents, opts, 92_000);
        assert!(c1.commands.try_recv().is_ok());
        drop((ch1, c2, c3));
        Ok(())
    }
}
