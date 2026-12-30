//! Piece hashing over buffered writes and stored bytes.

use std::io;

use bytes::Bytes;
use tr_codec::crypto::Sha1Hasher;
use tr_codec::geometry::{BlockInfo, Span};

use crate::disk::cache::BlockStorage;
use crate::error::EngineError;

pub(crate) type HashItem<'a> = (
    Span<u64>,
    Span<u32>,
    &'a [u8; 20],
    Option<(u64, Sha1Hasher)>,
);

pub(crate) fn hash_piece_counted(
    blocks: BlockInfo,
    item: HashItem<'_>,
    id: u64,
    writes: &[(u32, Bytes)],
    scratch: &mut Vec<u8>,
    store: &mut dyn BlockStorage,
    read_bytes: &mut u64,
) -> Result<bool, EngineError> {
    let (byte_span, block_span, expected, partial) = item;
    let (mut hasher, skip_until) = match partial {
        Some((n, h)) if n >= byte_span.begin && n <= byte_span.end => (h, n),
        _ => (Sha1Hasher::new(), byte_span.begin),
    };
    let mut run = None::<(u64, u64)>;
    for b in block_span.begin..block_span.end {
        let b_start = blocks.block_loc(b).byte;
        let b_end = b_start + u64::from(blocks.block_size_at(b));
        let (lo, hi) = (
            byte_span.begin.max(b_start).max(skip_until),
            byte_span.end.min(b_end),
        );
        if lo >= hi {
            continue;
        }
        let (off, end) = ((lo - b_start) as usize, (hi - b_start) as usize);
        if let Ok(idx) = writes.binary_search_by_key(&b, |(blk, _)| *blk)
            && let Some((_, buf)) = writes.get(idx)
            && let Some(slice) = buf.get(off..end)
        {
            flush_read(run.take(), id, scratch, store, &mut hasher, read_bytes)?;
            hasher.update(slice);
            continue;
        }
        if let Some((rlo, rhi)) = run
            && lo == rhi
            && hi - rlo <= 256 * 1024
        {
            run = Some((rlo, hi));
        } else {
            flush_read(run.take(), id, scratch, store, &mut hasher, read_bytes)?;
            run = Some((lo, hi));
        }
    }
    flush_read(run, id, scratch, store, &mut hasher, read_bytes)?;
    Ok(hasher.finalize() == *expected)
}

fn flush_read(
    run: Option<(u64, u64)>,
    id: u64,
    scratch: &mut Vec<u8>,
    store: &mut dyn BlockStorage,
    hasher: &mut Sha1Hasher,
    read_bytes: &mut u64,
) -> Result<(), EngineError> {
    let Some((lo, hi)) = run else { return Ok(()) };
    let len = usize::try_from(hi - lo).map_err(|_| io::Error::other("slice"))?;
    if scratch.len() < len {
        scratch.resize(len, 0);
    }
    let dst = scratch
        .get_mut(..len)
        .ok_or_else(|| io::Error::other("slice"))?;
    store.read_torrent_bytes(id, lo, dst)?;
    *read_bytes = read_bytes.saturating_add(len as u64);
    hasher.update(dst);
    Ok(())
}
