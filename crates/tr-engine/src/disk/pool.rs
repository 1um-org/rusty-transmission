//! Single-owner `BlockPool` byte budget, `BytesMut` slab reuse, and `TorrentDiskIo`.

use std::io;
use std::path::{Path, PathBuf};

use bytes::{Bytes, BytesMut};
use nix::errno::Errno;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentFile;

use super::ConfinedDir;
use super::inout::{read_at_all, write_at_all};
use super::open_files::{OpenFileRequest, OpenFiles, SharedFd};
use super::prealloc::Preallocation;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

pub const BLOCK_SIZE: usize = BlockInfo::BLOCK_SIZE as usize;
pub const DEFAULT_CACHE_BYTES: usize = 4 * 1024 * 1024;
pub const POOL_CEILING_BYTES: usize = 64 * 1024 * 1024;
pub const POOL_WATERMARK_BYTES: usize = POOL_CEILING_BYTES * 9 / 10;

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

    pub fn allocate(&mut self, len: usize) -> Result<BytesMut, PoolBackpressure> {
        self.reserve_bytes(len)?;
        let mut buf = match self.spare.pop() {
            Some(mut cached) if cached.capacity() >= len => {
                cached.clear();
                cached
            }
            _ => BytesMut::with_capacity(len.max(BLOCK_SIZE)),
        };
        buf.resize(len, 0);
        Ok(buf)
    }

    pub fn copy_owned(&mut self, src: &[u8]) -> Bytes {
        let mut buf = match self.spare.pop() {
            Some(mut cached) if cached.capacity() >= src.len() => {
                cached.clear();
                cached
            }
            _ => BytesMut::with_capacity(src.len().max(BLOCK_SIZE)),
        };
        buf.extend_from_slice(src);
        buf.freeze()
    }

    pub fn reclaim(&mut self, buf: Bytes) {
        self.release_bytes(buf.len());
        self.recycle_buffer(buf);
    }

    pub(super) fn recycle_buffer(&mut self, buf: Bytes) {
        if let Ok(mut recycled) = buf.try_into_mut()
            && recycled.capacity() >= BLOCK_SIZE
            && self.spare.len() < self.max_spare
        {
            recycled.clear();
            self.spare.push(recycled);
        }
    }
}

pub trait BlockStorage {
    fn read_torrent_bytes(&mut self, id: u64, off: u64, dst: &mut [u8]) -> Result<(), EngineError>;
    fn write_torrent_bytes(&mut self, id: u64, off: u64, src: &[u8]) -> Result<(), EngineError>;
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
        .map(|(idx, file)| {
            if file.is_pad {
                PathBuf::new()
            } else {
                resolve(idx, file)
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
    fn open_slice(
        &mut self,
        id: u64,
        off: u64,
        rem: usize,
        writable: bool,
    ) -> Result<SliceTarget, EngineError> {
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
        Ok(SliceTarget::File(
            self.open_files.get_or_open(id, idx as u32, req)?,
            foff,
            take,
        ))
    }
}

impl<'a, F: FnMut(u64) -> Option<TorrentFileLayout<'a>>> BlockStorage for TorrentDiskIo<'a, F> {
    fn read_torrent_bytes(
        &mut self,
        id: u64,
        mut off: u64,
        mut dst: &mut [u8],
    ) -> Result<(), EngineError> {
        while !dst.is_empty() {
            match self.open_slice(id, off, dst.len(), false)? {
                SliceTarget::File(fd, foff, take) => {
                    let (head, tail) = dst.split_at_mut(take);
                    read_at_all(fd.as_file(), head, foff)?;
                    dst = tail;
                    off += take as u64;
                }
                SliceTarget::Pad(take) => {
                    let (head, tail) = dst.split_at_mut(take);
                    head.fill(0);
                    dst = tail;
                    off += take as u64;
                }
            }
        }
        Ok(())
    }

    fn write_torrent_bytes(
        &mut self,
        id: u64,
        mut off: u64,
        mut src: &[u8],
    ) -> Result<(), EngineError> {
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
