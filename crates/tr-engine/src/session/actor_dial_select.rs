//! Piece selection for one peer: sequential order or tiered partial-first rarest-first.
//! Memory stays O(pieces): no per-block sets, and large torrents are sampled.

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;

/// Pieces sampled per refill when the torrent has more pieces than this.
const SAMPLE_PIECES: u32 = 4096;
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
    let span = ctx.blocks.block_span_for_piece(p);
    let (begin, end) = (span.begin as usize, span.end as usize);
    let done = ctx.completed.count_range(begin, end);
    done > 0 && done < end.saturating_sub(begin)
}

/// Ordered candidate pieces. `swarm_count(p)` is how many known peers have `p`.
pub(crate) fn select_pieces(ctx: &SelectCtx<'_>, swarm_count: impl Fn(usize) -> u32) -> Vec<u32> {
    let pieces = ctx.blocks.piece_count().max(1);
    let limit = ctx.limit.min(MAX_CANDIDATES);
    if let Some(from) = ctx.sequential_from {
        return sequential(ctx, pieces, from % pieces, limit);
    }
    let window = pieces.min(SAMPLE_PIECES);
    let mut keyed: Vec<((u8, bool, u32, u32), u32)> = Vec::new();
    for n in 0..window {
        let p = ctx.start.wrapping_add(n) % pieces;
        if !eligible(ctx, p) {
            continue;
        }
        let tier = ctx.tiers.get(p as usize).copied().unwrap_or(1);
        // Sort ascending: higher tier first, partial first, rarest first, then rotation.
        let key = (
            2 - tier.min(2),
            !is_partial(ctx, p),
            swarm_count(p as usize),
            n,
        );
        keyed.push((key, p));
    }
    keyed.sort_unstable();
    keyed.into_iter().take(limit).map(|(_, p)| p).collect()
}

fn sequential(ctx: &SelectCtx<'_>, pieces: u32, from: u32, limit: usize) -> Vec<u32> {
    let (mut partial, mut rest) = (Vec::new(), Vec::new());
    for n in 0..pieces {
        if partial.len() >= limit {
            break;
        }
        let p = from.wrapping_add(n) % pieces;
        if !eligible(ctx, p) {
            continue;
        }
        if is_partial(ctx, p) {
            partial.push(p);
        } else if rest.len() < limit {
            rest.push(p);
        }
        if rest.len() >= limit && n >= SAMPLE_PIECES {
            break;
        }
    }
    partial.extend(rest);
    partial.truncate(limit);
    partial
}
