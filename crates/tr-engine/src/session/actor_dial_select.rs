//! Piece selection for one peer: sequential order or tiered partial-first rarest-first.
//! Memory stays O(MAX_CANDIDATES): full piece-space scan with bounded top-k selection.

use std::collections::BinaryHeap;

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;

/// Most candidate pieces returned per refill.
pub(crate) const MAX_CANDIDATES: usize = 256;

pub(crate) struct SelectCtx<'a> {
    pub blocks: BlockInfo,
    pub avail: &'a Bitfield,
    pub wanted: &'a Bitfield,
    pub tiers: &'a [u8],
    pub checked: &'a Bitfield,
    pub completed: &'a Bitfield,
    /// Start (cursor) for the rotating window when not sequential.
    pub start: u32,
    /// `Some(from)` selects strict ascending order starting at `from`.
    pub sequential_from: Option<u32>,
    pub limit: usize,
}

fn eligible(ctx: &SelectCtx<'_>, p: u32) -> bool {
    let pu = p as usize;
    ctx.avail.test(pu) && ctx.wanted.test(pu) && !ctx.checked.test(pu)
}

/// Some but not all blocks of `p` are complete.
fn is_partial(ctx: &SelectCtx<'_>, p: u32) -> bool {
    if ctx.completed.has_none() || ctx.completed.has_all() {
        return false;
    }
    let span = ctx.blocks.block_span_for_piece(p);
    let (begin, end) = (span.begin as usize, span.end as usize);
    let done = ctx.completed.count_range(begin, end);
    done > 0 && done < end.saturating_sub(begin)
}

/// Ordered candidate pieces. `swarm_count(p)` is how many known peers have `p`.
pub(crate) fn select_pieces(ctx: &SelectCtx<'_>, swarm_count: impl Fn(usize) -> u32) -> Vec<u32> {
    let pieces = ctx.blocks.piece_count();
    let limit = ctx.limit.min(MAX_CANDIDATES);
    if pieces == 0
        || limit == 0
        || ctx.avail.has_none()
        || ctx.wanted.has_none()
        || ctx.checked.has_all()
    {
        return Vec::new();
    }
    if let Some(from) = ctx.sequential_from {
        return sequential(ctx, pieces, from % pieces, limit);
    }
    let start = ctx.start % pieces;
    let mut heap: BinaryHeap<((u8, bool, u32, u32), u32)> = BinaryHeap::with_capacity(limit);
    for n in 0..pieces {
        let p = ((u64::from(start) + u64::from(n)) % u64::from(pieces)) as u32;
        if !eligible(ctx, p) {
            continue;
        }
        let tier = ctx.tiers.get(p as usize).copied().unwrap_or(1);
        // Sort ascending: higher tier first, partial first, rarest first, then rotation.
        let rank = (2 - tier.min(2), !is_partial(ctx, p));
        if heap.len() == limit
            && let Some(&(worst, _)) = heap.peek()
            && rank > (worst.0, worst.1)
        {
            continue;
        }
        let key = (rank.0, rank.1, swarm_count(p as usize), n);
        if heap.len() < limit {
            heap.push((key, p));
        } else if let Some(mut top) = heap.peek_mut()
            && key < top.0
        {
            *top = (key, p);
        }
    }
    heap.into_sorted_vec().into_iter().map(|(_, p)| p).collect()
}

fn sequential(ctx: &SelectCtx<'_>, pieces: u32, from: u32, limit: usize) -> Vec<u32> {
    let no_partials = ctx.completed.has_none() || ctx.completed.has_all();
    let (mut partial, mut rest) = (Vec::new(), Vec::new());
    for n in 0..pieces {
        if partial.len() >= limit || (no_partials && rest.len() >= limit) {
            break;
        }
        let p = ((u64::from(from) + u64::from(n)) % u64::from(pieces)) as u32;
        if !eligible(ctx, p) {
            continue;
        }
        if !no_partials && is_partial(ctx, p) {
            partial.push(p);
        } else if rest.len() < limit {
            rest.push(p);
        }
    }
    partial.extend(rest);
    partial.truncate(limit);
    partial
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_priority_and_partial_pieces_past_4096_are_not_starved() -> Result<(), tr_codec::CodecError>
    {
        let piece_size = 32_768u32;
        let pieces = 5_000usize;
        let blocks = BlockInfo::new(pieces as u64 * u64::from(piece_size), piece_size)?;
        let (mut avail, mut wanted) = (Bitfield::new(pieces), Bitfield::new(pieces));
        avail.set_has_all();
        wanted.set_has_all();
        let checked = Bitfield::new(pieces);
        let mut completed = Bitfield::new(blocks.block_count() as usize);
        completed.set(4_600 * 2, true);
        let mut tiers = vec![1u8; pieces];
        if let Some(slot) = tiers.get_mut(4_500) {
            *slot = 2;
        }
        let ctx = SelectCtx {
            blocks,
            avail: &avail,
            wanted: &wanted,
            tiers: &tiers,
            checked: &checked,
            completed: &completed,
            start: 0,
            sequential_from: None,
            limit: 4,
        };
        let picked = select_pieces(&ctx, |p| if p == 10 { 1 } else { 5 });
        assert_eq!(picked, vec![4_500, 4_600, 10, 0]);

        let seq_ctx = SelectCtx {
            sequential_from: Some(0),
            ..ctx
        };
        let seq_picked = select_pieces(&seq_ctx, |_| 1);
        assert_eq!(seq_picked, vec![4_600, 0, 1, 2]);
        Ok(())
    }
}
