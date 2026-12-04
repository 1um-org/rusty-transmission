//! Piece-level wanted/have views used by the peer wire (no per-block scans).

use std::collections::BTreeMap;

use tr_codec::bitfield::Bitfield;

use crate::torrent::TorrentId;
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

/// Cached per-torrent request plan, valid for one `(dnd_epoch, priority_epoch)`.
pub(crate) struct WantPlan {
    key: (u64, u64),
    pieces: usize,
    pub(crate) wanted: Bitfield,
    /// Per piece: 2 = High, 1 = Normal, 0 = Low (max over wanted overlapping files).
    pub(crate) tiers: Vec<u8>,
    pub(crate) wanted_blocks: u64,
}

const MAX_CACHED_PLANS: usize = 256;

fn build_plan(entry: &TorrentEntry, key: (u64, u64)) -> WantPlan {
    let torrent = &entry.torrent;
    let pieces = torrent.blocks.piece_count() as usize;
    let mut wanted = Bitfield::new(pieces);
    let mut tiers = vec![0u8; pieces];
    if let Some(meta) = torrent.metainfo.as_ref() {
        for (index, file) in meta.files.iter().enumerate() {
            if entry.resume.dnd.get(index).copied().unwrap_or(false) || file.length == 0 {
                continue;
            }
            let (begin, end) = (
                file.begin_piece as usize,
                (file.end_piece as usize).min(pieces),
            );
            wanted.set_span(begin, end, true);
            let tier = match entry
                .resume
                .file_priorities
                .get(index)
                .copied()
                .unwrap_or(0)
            {
                p if p > 0 => 2,
                p if p < 0 => 0,
                _ => 1,
            };
            for slot in tiers.iter_mut().take(end).skip(begin) {
                *slot = (*slot).max(tier);
            }
        }
    }
    let mut wanted_blocks = 0u64;
    for p in (0..pieces).filter(|&p| wanted.test(p)) {
        let span = torrent.blocks.block_span_for_piece(p as u32);
        wanted_blocks += u64::from(span.end.saturating_sub(span.begin));
    }
    WantPlan {
        key,
        pieces,
        wanted,
        tiers,
        wanted_blocks,
    }
}

/// Runs `f` over the cached plan, rebuilding only when a DND or priority epoch changed.
pub(crate) fn with_plan<R>(
    plans: &mut BTreeMap<TorrentId, WantPlan>,
    id: TorrentId,
    entry: &TorrentEntry,
    f: impl FnOnce(&WantPlan) -> R,
) -> R {
    let key = (entry.flags.dnd_epoch, entry.flags.priority_epoch);
    let pieces = entry.torrent.blocks.piece_count() as usize;
    if plans.len() > MAX_CACHED_PLANS && !plans.contains_key(&id) {
        plans.clear();
    }
    let stale = plans
        .get(&id)
        .is_none_or(|p| p.key != key || p.pieces != pieces);
    if stale {
        plans.insert(id, build_plan(entry, key));
    }
    match plans.get(&id) {
        Some(plan) => f(plan),
        None => f(&build_plan(entry, key)),
    }
}
