//! Piece-level wanted/have views used by the peer wire (no per-block scans).

use tr_codec::bitfield::Bitfield;

use crate::torrent::state::TorrentEntry;

/// Pieces that overlap at least one wanted (non-DND) file.
pub(crate) fn wanted_pieces(entry: &TorrentEntry) -> Bitfield {
    let torrent = &entry.torrent;
    let mut bits = Bitfield::new(torrent.blocks.piece_count() as usize);
    let Some(meta) = torrent.metainfo.as_ref() else {
        return bits;
    };
    if !entry.resume.dnd.iter().any(|&dnd| dnd) {
        bits.set_has_all();
        return bits;
    }
    for (index, file) in meta.files.iter().enumerate() {
        let skipped = entry.resume.dnd.get(index).copied().unwrap_or(false);
        if !skipped && file.length > 0 {
            bits.set_span(file.begin_piece as usize, file.end_piece as usize, true);
        }
    }
    bits
}

/// Whether any wanted piece is still unverified.
pub(crate) fn wants_more(wanted: &Bitfield, have: &Bitfield) -> bool {
    (0..wanted.size()).any(|piece| wanted.test(piece) && !have.test(piece))
}
