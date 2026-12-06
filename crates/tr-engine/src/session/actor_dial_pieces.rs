//! Piece-level wanted/have views used by the peer wire (no per-block scans).

use std::collections::{BTreeMap, BTreeSet};

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;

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
    pub(crate) uniform_tier: bool,
    pub(crate) partial: BTreeSet<u32>,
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
    let (mut wanted_blocks, mut first_tier, mut uniform_tier) = (0u64, None::<u8>, true);
    let mut partial = BTreeSet::new();
    let scan_partial = !torrent.completed_blocks.has_none() && !torrent.completed_blocks.has_all();
    for p in (0..pieces).filter(|&p| wanted.test(p)) {
        let tier = tiers.get(p).copied().unwrap_or(1);
        match first_tier {
            None => first_tier = Some(tier),
            Some(first) if first != tier => uniform_tier = false,
            _ => {}
        }
        let span = torrent.blocks.block_span_for_piece(p as u32);
        let len = span.end.saturating_sub(span.begin);
        wanted_blocks += u64::from(len);
        if scan_partial && !torrent.checked_pieces.test(p) {
            let done = torrent
                .completed_blocks
                .count_range(span.begin as usize, span.end as usize);
            if done > 0 && done < len as usize {
                partial.insert(p as u32);
            }
        }
    }
    WantPlan {
        key,
        pieces,
        wanted,
        tiers,
        uniform_tier,
        partial,
        wanted_blocks,
    }
}

pub(crate) fn note_block(
    plans: &mut BTreeMap<TorrentId, WantPlan>,
    id: TorrentId,
    blocks: BlockInfo,
    block: u32,
    completed: &[u32],
) {
    let Some(plan) = plans.get_mut(&id) else {
        return;
    };
    let first = blocks.block_loc(block).piece;
    let last = blocks.block_last_loc(block).piece;
    for p in first..=last {
        if completed.contains(&p) {
            plan.partial.remove(&p);
        } else {
            plan.partial.insert(p);
        }
    }
}

pub(crate) fn clear_partial(plans: &mut BTreeMap<TorrentId, WantPlan>, id: TorrentId, piece: u32) {
    if let Some(plan) = plans.get_mut(&id) {
        plan.partial.remove(&piece);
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
