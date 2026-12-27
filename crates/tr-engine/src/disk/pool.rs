//! Single-owner `BlockPool` byte budget, `BytesMut` slab reuse, and `TorrentDiskIo`.

use std::{
    io,
    path::{Path, PathBuf},
    time::Duration,
};

use bytes::{Bytes, BytesMut};
use nix::errno::Errno;
use tr_codec::{
    geometry::{BlockInfo, FilePieceMap},
    metainfo::TorrentFile,
};

use super::{
    ConfinedDir,
    inout::{read_at_all, write_at_all},
    open_files::{OpenFileRequest, OpenFiles, SharedFd},
    prealloc::Preallocation,
};
use crate::{error::EngineError, seams::PrivacyProfile};

pub const BLOCK_SIZE: usize = BlockInfo::BLOCK_SIZE as usize;
pub const DEFAULT_CACHE_BYTES: usize = 4 * 1024 * 1024;
pub const POOL_CEILING_BYTES: usize = 64 * 1024 * 1024;
pub const POOL_WATERMARK_BYTES: usize = POOL_CEILING_BYTES * 9 / 10;
pub const POOL_WARM_FLOOR_BYTES: usize = 512 * 1024;
pub const POOL_IDLE_TRIM_AFTER: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("block pool ceiling reached ({used_bytes}/{ceiling_bytes} bytes)")]
pub struct PoolBackpressure {
    pub used_bytes: usize,
    pub ceiling_bytes: usize,
}

impl From<PoolBackpressure> for EngineError {
    fn from(error: PoolBackpressure) -> Self {
        Self::Io(io::Error::new(io::ErrorKind::WouldBlock, error))
    }
}

pub fn is_backpressure(error: &EngineError) -> bool {
    matches!(error, EngineError::Io(inner) if inner.kind() == io::ErrorKind::WouldBlock)
}

/// Single-owner byte budget and reusable `BytesMut` slab pool.
#[derive(Debug)]
pub struct BlockPool {
    used_bytes: usize,
    pub ceiling_bytes: usize,
    pub watermark_bytes: usize,
    spare: Vec<BytesMut>,
    max_spare: usize,
}

impl Default for BlockPool {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockPool {
    pub fn new() -> Self {
        Self::with_limits(POOL_CEILING_BYTES, POOL_WATERMARK_BYTES)
    }
    /// A pool whose ceiling leaves room for a write cache of `cache_bytes`.
    pub fn for_cache(cache_bytes: usize) -> Self {
        let mut pool = Self::new();
        pool.fit_cache(cache_bytes);
        pool
    }
    /// Raises or restores the ceiling so the watermark stays above the cache size.
    pub fn fit_cache(&mut self, cache_bytes: usize) {
        let wanted = cache_bytes.saturating_add(cache_bytes / 8 + 8 * 1024 * 1024);
        self.ceiling_bytes = wanted.max(POOL_CEILING_BYTES);
        self.watermark_bytes = self.ceiling_bytes / 10 * 9;
    }
    pub fn with_limits(ceiling_bytes: usize, watermark_bytes: usize) -> Self {
        Self {
            used_bytes: 0,
            ceiling_bytes,
            watermark_bytes: watermark_bytes.min(ceiling_bytes),
            spare: Vec::new(),
            max_spare: 128,
        }
    }
    pub const fn used_bytes(&self) -> usize {
        self.used_bytes
    }
    /// Total capacity in bytes held in reusable spare slab buffers.
    pub fn spare_bytes(&self) -> u64 {
        self.spare
            .iter()
            .fold(0u64, |acc, b| acc.saturating_add(b.capacity() as u64))
    }
    pub const fn at_watermark(&self) -> bool {
        self.used_bytes >= self.watermark_bytes
    }
    pub const fn at_ceiling(&self) -> bool {
        self.used_bytes >= self.ceiling_bytes
    }
    pub fn reserve_bytes(&mut self, len: usize) -> Result<(), PoolBackpressure> {
        if self.at_ceiling() || self.used_bytes.saturating_add(len) > self.ceiling_bytes {
            return Err(PoolBackpressure {
                used_bytes: self.used_bytes,
                ceiling_bytes: self.ceiling_bytes,
            });
        }
        self.used_bytes += len;
        Ok(())
    }
    pub fn release_bytes(&mut self, len: usize) {
        self.used_bytes = self.used_bytes.saturating_sub(len);
    }
    fn pop_spare(&mut self, len: usize) -> BytesMut {
        if len <= BLOCK_SIZE
            && let Some(mut cached) = self.spare.pop()
            && cached.capacity() >= len
        {
            cached.clear();
            return cached;
        }
        BytesMut::with_capacity(len.max(BLOCK_SIZE))
    }
    pub fn allocate(&mut self, len: usize) -> Result<BytesMut, PoolBackpressure> {
        self.reserve_bytes(len)?;
        let mut buf = self.pop_spare(len);
        buf.resize(len, 0);
        Ok(buf)
    }
    pub fn copy_owned(&mut self, src: &[u8]) -> Bytes {
        let mut buf = self.pop_spare(src.len());
        buf.extend_from_slice(src);
        buf.freeze()
    }
    pub fn reclaim(&mut self, buf: Bytes) {
        self.release_bytes(buf.len());
        self.recycle_buffer(buf);
    }
    pub(super) fn recycle_buffer(&mut self, buf: Bytes) {
        if let Ok(mut recycled) = buf.try_into_mut()
            && recycled.capacity() == BLOCK_SIZE
            && self.spare.len() < self.max_spare
        {
            recycled.clear();
            self.spare.push(recycled);
        }
    }
    /// Trims spare slabs to `POOL_WARM_FLOOR_BYTES` once `idle_for >= POOL_IDLE_TRIM_AFTER`.
    pub fn trim_idle(&mut self, idle_for: Duration) -> usize {
        if idle_for < POOL_IDLE_TRIM_AFTER {
            return 0;
        }
        self.trim_spare(POOL_WARM_FLOOR_BYTES as u64)
    }
    /// Drops excess spare slabs down to `max_bytes` by capacity and shrinks the spare vec.
    pub fn trim_spare(&mut self, max_bytes: u64) -> usize {
        let mut total = self.spare_bytes();
        let mut trimmed = 0;
        while total > max_bytes {
            let Some(buf) = self.spare.pop() else { break };
            total = total.saturating_sub(buf.capacity() as u64);
            trimmed += 1;
        }
        if trimmed > 0 {
            self.spare.shrink_to_fit();
        }
        trimmed
    }
}

type Res<T = ()> = Result<T, EngineError>;

pub trait BlockStorage {
    fn read_torrent_bytes(&mut self, id: u64, off: u64, dst: &mut [u8]) -> Res;
    fn write_torrent_bytes(&mut self, id: u64, off: u64, src: &[u8]) -> Res;
    fn close_torrent_files(&mut self, _id: u64) {}
}
pub struct TorrentFileLayout<'a> {
    pub root: &'a ConfinedDir,
    pub file_pieces: &'a FilePieceMap,
    pub paths: &'a [PathBuf],
    pub preallocation: Preallocation,
    pub profile: PrivacyProfile,
}
/// Returns `true` when a layout path entry represents a virtual BEP-47 pad file (no disk backing).
pub fn is_pad_path(path: &Path) -> bool {
    path.as_os_str().is_empty()
}
/// Maps metainfo files onto `TorrentFileLayout::paths`, replacing `TorrentFile::is_pad` entries
/// with empty sentinel paths so `TorrentDiskIo` zero-fills reads and ignores writes without I/O.
pub fn layout_paths_with_pads(
    files: &[TorrentFile],
    mut resolve: impl FnMut(usize, &TorrentFile) -> PathBuf,
) -> Vec<PathBuf> {
    files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            if f.is_pad {
                PathBuf::new()
            } else {
                resolve(i, f)
            }
        })
        .collect()
}
enum SliceTarget {
    File(SharedFd, u64, usize),
    Pad(usize),
}
/// Bridges `BlockCache` byte operations onto `OpenFiles` using `FilePieceMap`.
pub struct TorrentDiskIo<'a, F> {
    pub open_files: &'a mut OpenFiles,
    pub resolve: F,
}
impl<'a, F: FnMut(u64) -> Option<TorrentFileLayout<'a>>> TorrentDiskIo<'a, F> {
    fn open_slice(&mut self, id: u64, off: u64, rem: usize, writable: bool) -> Res<SliceTarget> {
        let lay = (self.resolve)(id).ok_or_else(einval)?;
        let (idx, foff) = lay.file_pieces.file_offset(off).ok_or_else(einval)?;
        let sp = lay.file_pieces.byte_span_for_file(idx).ok_or_else(einval)?;
        let expected_len = sp.end.saturating_sub(sp.begin);
        let take = expected_len.saturating_sub(foff).min(rem as u64) as usize;
        if take == 0 {
            return Err(einval());
        }
        let path = lay.paths.get(idx).ok_or_else(einval)?;
        if is_pad_path(path) {
            return Ok(SliceTarget::Pad(take));
        }
        let req = OpenFileRequest {
            root: lay.root,
            path,
            writable,
            expected_len,
            preallocation: lay.preallocation,
            profile: lay.profile,
        };
        let fd = self.open_files.get_or_open(id, idx as u32, req)?;
        Ok(SliceTarget::File(fd, foff, take))
    }
}
impl<'a, F: FnMut(u64) -> Option<TorrentFileLayout<'a>>> BlockStorage for TorrentDiskIo<'a, F> {
    fn read_torrent_bytes(&mut self, id: u64, mut off: u64, mut dst: &mut [u8]) -> Res {
        while !dst.is_empty() {
            let target = self.open_slice(id, off, dst.len(), false)?;
            let take = match &target {
                SliceTarget::File(_, _, t) | SliceTarget::Pad(t) => *t,
            };
            let (head, tail) = dst.split_at_mut(take);
            match target {
                SliceTarget::File(fd, foff, _) => read_at_all(fd.as_file(), head, foff)?,
                SliceTarget::Pad(_) => head.fill(0),
            }
            (dst, off) = (tail, off + take as u64);
        }
        Ok(())
    }
    fn write_torrent_bytes(&mut self, id: u64, mut off: u64, mut src: &[u8]) -> Res {
        while !src.is_empty() {
            let take = match self.open_slice(id, off, src.len(), true)? {
                SliceTarget::File(fd, foff, take) => {
                    write_at_all(fd.as_file(), src.get(..take).ok_or_else(einval)?, foff)?;
                    take
                }
                SliceTarget::Pad(take) => take,
            };
            src = src.get(take..).ok_or_else(einval)?;
            off += take as u64;
        }
        Ok(())
    }
    fn close_torrent_files(&mut self, id: u64) {
        self.open_files.close_torrent(id);
    }
}
pub(super) fn einval() -> EngineError {
    EngineError::Io(io::Error::from_raw_os_error(Errno::EINVAL as i32))
}

#[test]
fn review_idle_pool() -> Result<(), PoolBackpressure> {
    let (mut pool, floor) = (BlockPool::new(), POOL_WARM_FLOOR_BYTES as u64);
    let (wait, high) = (POOL_IDLE_TRIM_AFTER, 128 * BLOCK_SIZE as u64);
    let mut bufs = Vec::with_capacity(256);
    for _ in 0..256 {
        bufs.push(pool.allocate(BLOCK_SIZE)?.freeze());
    }
    bufs.into_iter().for_each(|b| pool.reclaim(b));
    assert_eq!((pool.used_bytes(), pool.spare_bytes()), (0, high));
    assert_eq!(pool.trim_idle(wait - Duration::from_secs(1)), 0);
    assert_eq!(pool.spare_bytes(), high);
    assert_eq!(pool.trim_idle(wait), 96);
    assert!(pool.spare_bytes() <= floor && pool.spare.capacity() <= 32);
    assert_eq!((pool.spare_bytes(), pool.spare.len()), (floor, 32));
    let next = pool.allocate(BLOCK_SIZE)?;
    assert_eq!(pool.spare.len(), 31);
    let big = pool.allocate(BLOCK_SIZE + 512)?;
    pool.reclaim(big.freeze());
    assert_eq!(pool.spare.len(), 31);
    pool.reclaim(next.freeze());
    assert_eq!((pool.spare.len(), pool.spare_bytes()), (32, floor));
    Ok(())
}

#[test]
fn ceiling_keeps_the_watermark_above_the_write_cache() {
    for cache_mib in [0, 4, 64, 512] {
        let cache = cache_mib * 1024 * 1024;
        let pool = BlockPool::for_cache(cache);
        assert!(pool.watermark_bytes > cache, "{cache_mib} MiB");
        assert!(pool.ceiling_bytes >= POOL_CEILING_BYTES);
    }
    assert_eq!(BlockPool::for_cache(0).ceiling_bytes, POOL_CEILING_BYTES);
}
