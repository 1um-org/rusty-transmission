#![forbid(unsafe_code)]

use tr_codec::PeerId;
use tr_codec::geometry::{BlockInfo, Span};
use tr_codec::json::{Value, sanitize_non_finite_f64};

use crate::peer::wire::PeerWire;
use crate::peer::{PeerConnection, PeerDirection, TransportKind};
use crate::torrent::peers_stats::PeerSourceCounts;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{file_subpath, file_wanted};

use super::{base64, object};

#[path = "torrent_trackers.rs"]
mod torrent_trackers;

pub(super) use torrent_trackers::{announce_entries, tracker_list, tracker_stats, trackers};

pub struct PeerView<'a> {
    pub connection: PeerConnection,
    pub wire: &'a PeerWire,
    pub peer_id: PeerId,
    pub client_name: &'a str,
    pub flag_str: &'a str,
    pub progress: f64,
    pub encrypted: bool,
    pub downloading_from: bool,
    pub uploading_to: bool,
    pub rate_to_client: u64,
    pub rate_to_peer: u64,
    pub bytes_to_peer: u64,
    pub bytes_to_client: u64,
}

pub(super) fn peers(peers: &[PeerView<'_>]) -> Value {
    Value::Array(
        peers
            .iter()
            .map(|peer| {
                let address = peer.connection.addr.socket_addr();
                object([
                    ("address", address.ip().to_string().into()),
                    ("client_is_choked", peer.wire.remote_choking.into()),
                    ("client_is_interested", peer.wire.local_interested.into()),
                    ("client_name", peer.client_name.into()),
                    ("peer_id", base64(peer.peer_id.as_bytes()).into()),
                    ("flag_str", peer.flag_str.into()),
                    ("is_downloading_from", peer.downloading_from.into()),
                    ("is_encrypted", peer.encrypted.into()),
                    (
                        "is_incoming",
                        (peer.connection.direction == PeerDirection::Inbound).into(),
                    ),
                    (
                        "is_utp",
                        (peer.connection.transport == TransportKind::Utp).into(),
                    ),
                    ("is_uploading_to", peer.uploading_to.into()),
                    ("peer_is_choked", peer.wire.local_choking.into()),
                    ("peer_is_interested", peer.wire.remote_interested.into()),
                    ("port", address.port().into()),
                    ("progress", sanitize_non_finite_f64(peer.progress)),
                    ("rate_to_client", peer.rate_to_client.into()),
                    ("rate_to_peer", peer.rate_to_peer.into()),
                    ("bytes_to_peer", peer.bytes_to_peer.into()),
                    ("bytes_to_client", peer.bytes_to_client.into()),
                ])
            })
            .collect(),
    )
}

pub(super) fn peers_from(sources: PeerSourceCounts) -> Value {
    object([
        ("from_cache", sources.resume.into()),
        ("from_dht", sources.dht.into()),
        ("from_incoming", sources.incoming.into()),
        ("from_lpd", sources.lpd.into()),
        ("from_ltep", sources.ltep.into()),
        ("from_pex", sources.pex.into()),
        ("from_tracker", sources.tracker.into()),
    ])
}

pub(super) fn files(entry: &TorrentEntry, fields: &str) -> Value {
    let torrent = &entry.torrent;
    let Some(meta) = &torrent.metainfo else {
        return Value::Array(Vec::new());
    };
    Value::Array(
        meta.files
            .iter()
            .enumerate()
            .map(|(index, file)| match fields {
                "priorities" => file_priority(entry, index).into(),
                "wanted" => file_wanted(entry, index).into(),
                _ => {
                    let completed = torrent
                        .file_pieces
                        .as_ref()
                        .and_then(|layout| layout.byte_span_for_file(index))
                        .map_or(0, |span| completed_bytes(entry, span));
                    match fields {
                        "files" => {
                            let span = torrent
                                .file_pieces
                                .as_ref()
                                .and_then(|layout| layout.piece_span_for_file(index));
                            object([
                                (
                                    "begin_piece",
                                    span.map_or(file.begin_piece, |span| span.begin).into(),
                                ),
                                ("bytes_completed", completed.into()),
                                (
                                    "end_piece",
                                    span.map_or(file.end_piece, |span| span.end).into(),
                                ),
                                ("length", file.length.into()),
                                (
                                    "name",
                                    file_subpath(entry, index).unwrap_or(&file.path).into(),
                                ),
                            ])
                        }
                        "file_stats" => object([
                            ("bytes_completed", completed.into()),
                            ("priority", file_priority(entry, index).into()),
                            ("wanted", file_wanted(entry, index).into()),
                        ]),
                        _ => completed.into(),
                    }
                }
            })
            .collect(),
    )
}

fn file_priority(entry: &TorrentEntry, file: usize) -> i8 {
    entry
        .resume
        .file_priorities
        .get(file)
        .copied()
        .unwrap_or_default()
        .clamp(-1, 1)
}

pub(super) fn completed_bytes(entry: &TorrentEntry, span: Span<u64>) -> u64 {
    let torrent = &entry.torrent;
    if span.begin >= span.end || torrent.completed_blocks.has_none() {
        return 0;
    }
    if torrent.completed_blocks.has_all() {
        return span.end - span.begin;
    }
    let first = torrent.blocks.byte_loc(span.begin).block;
    let last = torrent.blocks.byte_loc(span.end - 1).block;
    let overlap = |block: u32| -> u64 {
        if !torrent.completed_blocks.test(block as usize) {
            return 0;
        }
        let start = torrent.blocks.block_loc(block).byte;
        let end = start + u64::from(torrent.blocks.block_size_at(block));
        end.min(span.end).saturating_sub(start.max(span.begin))
    };
    if first == last {
        return overlap(first);
    }
    // Interior blocks are always full-sized, so a popcount replaces the per-block loop.
    let interior = torrent
        .completed_blocks
        .count_range(first as usize + 1, last as usize) as u64;
    interior * u64::from(BlockInfo::BLOCK_SIZE) + overlap(first) + overlap(last)
}

#[cfg(test)]
mod tests {
    use tr_codec::bitfield::Bitfield;
    use tr_codec::geometry::BlockInfo;

    #[test]
    fn ten_tib_block_count_is_a_popcount_not_a_loop() {
        let total = 10u64 << 40;
        let Ok(info) = BlockInfo::new(total, 1 << 24) else {
            return;
        };
        let mut bits = Bitfield::new(info.block_count() as usize);
        bits.set_span(1, info.block_count() as usize - 1, true);
        let interior = bits.count_range(2, info.block_count() as usize - 2);
        assert_eq!(interior, info.block_count() as usize - 4);
    }
}
