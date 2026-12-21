//! Piece-level wanted/have views used by the peer wire (no per-block scans).

use std::collections::{BTreeMap, BTreeSet};

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;

use crate::torrent::TorrentId;
use crate::torrent::state::TorrentEntry;

/// Pieces that overlap at least one wanted (non-DND) file.
pub fn wanted_pieces(entry: &TorrentEntry) -> Bitfield {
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
pub fn wants_more(wanted: &Bitfield, have: &Bitfield) -> bool {
    (0..wanted.size()).any(|piece| wanted.test(piece) && !have.test(piece))
}

/// Duplicate requests / endgame cancel scans trigger once remaining wanted blocks reach this cap.
pub const ENDGAME_BLOCKS: u64 = 512;
/// Maximum simultaneous pending copies of one block across peers in endgame.
pub const ENDGAME_MAX_COPIES: usize = 2;

/// Cached per-torrent request plan, valid for one `(dnd_epoch, priority_epoch)`.
#[derive(Debug)]
pub struct WantPlan {
    key: (u64, u64),
    pieces: usize,
    total_completed: usize,
    pub wanted: Bitfield,
    /// Per piece: 2 = High, 1 = Normal, 0 = Low (max over wanted overlapping files).
    pub tiers: Vec<u8>,
    pub uniform_tier: bool,
    pub partial: BTreeSet<u32>,
    pub wanted_blocks: u64,
    pub wanted_completed: u64,
}

impl WantPlan {
    pub const fn is_endgame(&self) -> bool {
        self.wanted_blocks.saturating_sub(self.wanted_completed) <= ENDGAME_BLOCKS
    }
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
    let (wanted_blocks, wanted_completed) =
        crate::session::on_peer::wanted_block_counts(torrent, &wanted);
    let (mut first_tier, mut uniform_tier) = (None::<u8>, true);
    let mut partial = BTreeSet::new();
    let scan_partial = !torrent.completed_blocks.has_none() && !torrent.completed_blocks.has_all();
    for p in (0..pieces).filter(|&p| wanted.test(p)) {
        let tier = tiers.get(p).copied().unwrap_or(1);
        match first_tier {
            None => first_tier = Some(tier),
            Some(first) if first != tier => uniform_tier = false,
            Some(_) => {}
        }
        if scan_partial && !torrent.checked_pieces.test(p) {
            let span = torrent.blocks.block_span_for_piece(p as u32);
            let len = span.end.saturating_sub(span.begin);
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
        total_completed: torrent.completed_blocks.count(),
        wanted,
        tiers,
        uniform_tier,
        partial,
        wanted_blocks,
        wanted_completed,
    }
}

pub fn note_block(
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
    let mut touches_wanted = false;
    for p in first..=last {
        touches_wanted |= plan.wanted.test(p as usize);
        if completed.contains(&p) {
            plan.partial.remove(&p);
        } else {
            plan.partial.insert(p);
        }
    }
    if touches_wanted {
        plan.wanted_completed = plan
            .wanted_completed
            .saturating_add(1)
            .min(plan.wanted_blocks);
    }
    plan.total_completed = plan.total_completed.saturating_add(1);
}

pub fn clear_partial(plans: &mut BTreeMap<TorrentId, WantPlan>, id: TorrentId, piece: u32) {
    if let Some(plan) = plans.get_mut(&id) {
        plan.partial.remove(&piece);
    }
}

/// Runs `f` over the cached plan, rebuilding on epoch, piece-count, or completed-count changes.
pub fn with_plan<R>(
    plans: &mut BTreeMap<TorrentId, WantPlan>,
    id: TorrentId,
    entry: &TorrentEntry,
    f: impl FnOnce(&WantPlan) -> R,
) -> R {
    let key = (entry.flags.dnd_epoch, entry.flags.priority_epoch);
    let pieces = entry.torrent.blocks.piece_count() as usize;
    let completed = entry.torrent.completed_blocks.count();
    if plans.len() > MAX_CACHED_PLANS && !plans.contains_key(&id) {
        plans.clear();
    }
    let stale = plans
        .get(&id)
        .is_none_or(|p| p.key != key || p.pieces != pieces || p.total_completed != completed);
    if stale {
        plans.insert(id, build_plan(entry, key));
    }
    match plans.get(&id) {
        Some(plan) => f(plan),
        None => f(&build_plan(entry, key)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::torrent::Torrent;
    use tr_codec::InfoHash;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    #[test]
    fn want_plan_tracks_wanted_completed_in_o1_and_rebuilds_on_drift()
    -> Result<(), Box<dyn std::error::Error>> {
        let (ps, count) = (16_384u32, 600u32);
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([7; 20])),
            name: "endgame".into(),
            piece_size: ps,
            piece_count: count,
            pieces: vec![[7; 20]; count as usize],
            total_size: u64::from(count) * u64::from(ps),
            files: vec![
                TorrentFile {
                    path: "f0".into(),
                    length: 50 * u64::from(ps),
                    begin_piece: 0,
                    end_piece: 50,
                    is_pad: false,
                },
                TorrentFile {
                    path: "f1".into(),
                    length: 550 * u64::from(ps),
                    begin_piece: 50,
                    end_piece: 600,
                    is_pad: false,
                },
            ],
            ..TorrentMetainfo::default()
        };
        let tid = TorrentId(1);
        let tor = Torrent::from_metainfo(tid, meta)?;
        let mut entry = TorrentEntry::new(tor, String::new(), None, 0);
        entry.resume.dnd = vec![true, false];
        let mut plans = BTreeMap::new();
        assert!(!with_plan(&mut plans, tid, &entry, WantPlan::is_endgame));
        assert_eq!(
            plans
                .get(&tid)
                .map(|p| (p.wanted_blocks, p.wanted_completed)),
            Some((550, 0))
        );
        // Completing a DND block does NOT count toward wanted_completed.
        entry.torrent.completed_blocks.set(0, true);
        note_block(&mut plans, tid, entry.torrent.blocks, 0, &[0]);
        assert_eq!(plans.get(&tid).map(|p| p.wanted_completed), Some(0));
        // Completing 38 wanted blocks drops remaining from 550 -> 512 (enters endgame in O(1)).
        for b in 50..88u32 {
            entry.torrent.completed_blocks.set(b as usize, true);
            note_block(&mut plans, tid, entry.torrent.blocks, b, &[b]);
        }
        assert!(with_plan(&mut plans, tid, &entry, WantPlan::is_endgame));
        assert_eq!(plans.get(&tid).map(|p| p.wanted_completed), Some(38));
        // Clearing a block (e.g. failed piece hash) triggers rebuild via total_completed drift.
        entry.torrent.completed_blocks.set(50, false);
        assert!(!with_plan(&mut plans, tid, &entry, WantPlan::is_endgame));
        assert_eq!(plans.get(&tid).map(|p| p.wanted_completed), Some(37));
        Ok(())
    }
}
