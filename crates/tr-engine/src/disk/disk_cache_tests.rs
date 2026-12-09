use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use nix::errno::Errno;
use nix::fcntl::OFlag;
use tr_codec::geometry::{BlockInfo, FilePieceMap};

use super::cache::{
    BLOCK_SIZE, BlockCache, BlockPool, BlockStorage, DEFAULT_CACHE_BYTES, POOL_CEILING_BYTES,
    POOL_WATERMARK_BYTES, TorrentDiskIo, is_backpressure,
};
use super::inout::{read_at_all, write_at_all};
use super::open_files::OpenFiles;
use super::prealloc::disk_space;
use super::{ConfinedDir, FileOpenOptions};
use crate::seams::PrivacyProfile;

#[path = "disk_relocate_tests.rs"]
mod relocate;

type TestResult = Result<(), Box<dyn Error>>;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

struct TempDir(PathBuf);
impl TempDir {
    fn new(label: &str) -> io::Result<Self> {
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-cache-{label}-{}-{ns}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Default)]
struct MockStorage {
    writes: Vec<(u64, u64, Vec<u8>)>,
    data: BTreeMap<(u64, u64), Vec<u8>>,
    fail_after_writes: Option<usize>,
}
impl BlockStorage for MockStorage {
    fn read_torrent_bytes(
        &mut self,
        id: u64,
        off: u64,
        dst: &mut [u8],
    ) -> Result<(), crate::error::EngineError> {
        let blk_off = (off / BLOCK_SIZE as u64) * BLOCK_SIZE as u64;
        let intra = (off - blk_off) as usize;
        let stored = self
            .data
            .get(&(id, blk_off))
            .ok_or_else(|| io::Error::from_raw_os_error(Errno::ENOENT as i32))?;
        let slice = stored
            .get(intra..intra + dst.len())
            .ok_or_else(|| io::Error::from_raw_os_error(Errno::EINVAL as i32))?;
        dst.copy_from_slice(slice);
        Ok(())
    }
    fn write_torrent_bytes(
        &mut self,
        id: u64,
        off: u64,
        src: &[u8],
    ) -> Result<(), crate::error::EngineError> {
        if self
            .fail_after_writes
            .is_some_and(|n| self.writes.len() >= n)
        {
            return Err(io::Error::from_raw_os_error(Errno::EIO as i32).into());
        }
        self.writes.push((id, off, src.to_vec()));
        self.data.insert((id, off), src.to_vec());
        Ok(())
    }
}

fn blk(byte: u8) -> Bytes {
    Bytes::from(vec![byte; BLOCK_SIZE])
}

#[test]
fn flush_file_inverted_span_is_noop() -> TestResult {
    let mut pool = BlockPool::new();
    let mut cache = BlockCache::new(3 * BLOCK_SIZE);
    let mut store = MockStorage::default();
    cache.write_block(&mut pool, 1, 5, blk(1), &mut store)?;
    for span in [(9, 2), (4, 4)] {
        let span = tr_codec::geometry::Span {
            begin: span.0,
            end: span.1,
        };
        cache.flush_file(&mut pool, 1, span, &mut store)?;
    }
    assert_eq!(cache.cached_blocks(), 1);
    assert!(store.writes.is_empty());
    Ok(())
}

#[test]
fn cache_trim_tie_rule_replace_and_bounds() -> TestResult {
    let mut pool = BlockPool::new();
    let mut cache = BlockCache::new(3 * BLOCK_SIZE);
    let mut store = MockStorage::default();
    for (id, b, val) in [(1, 10, 1), (1, 11, 2), (2, 0, 3), (2, 1, 4)] {
        cache.write_block(&mut pool, id, b, blk(val), &mut store)?;
    }
    assert_eq!(cache.cached_blocks(), 2);
    let flushed: Vec<_> = store
        .writes
        .iter()
        .map(|w| (w.0, w.1 / BLOCK_SIZE as u64))
        .collect();
    assert_eq!(flushed, [(1, 10), (1, 11)]);

    let before = pool.used_bytes();
    cache.write_block(&mut pool, 2, 0, blk(99), &mut store)?;
    assert_eq!((cache.cached_blocks(), pool.used_bytes()), (2, before));
    let mut out = [0u8; 4];
    cache.read_block(2, 0, 128, &mut out, &mut store)?;
    assert_eq!(out, [99; 4]);
    assert!(
        cache
            .read_block(2, 0, BLOCK_SIZE as u32 - 2, &mut out, &mut store)
            .is_err()
    );

    cache.set_limit(&mut pool, 4 * BLOCK_SIZE, &mut store)?;
    let w_before = store.writes.len();
    for b in [5, 6, 7] {
        cache.write_block(&mut pool, 3, b, blk(7), &mut store)?;
    }
    let later: Vec<_> = store
        .writes
        .get(w_before..)
        .unwrap_or_default()
        .iter()
        .map(|w| w.1 / BLOCK_SIZE as u64)
        .collect();
    assert_eq!(later, [5, 6, 7]);
    Ok(())
}

#[test]
fn cache_zero_bypass_set_limit_and_error_retention() -> TestResult {
    let mut pool = BlockPool::new();
    let mut store = MockStorage::default();
    let mut bypass = BlockCache::new(0);
    bypass.write_block(&mut pool, 1, 3, blk(42), &mut store)?;
    assert_eq!((bypass.cached_blocks(), store.writes.len()), (0, 1));

    let mut cache = BlockCache::new(DEFAULT_CACHE_BYTES);
    cache.write_block(&mut pool, 1, 0, blk(11), &mut store)?;
    cache.write_block(&mut pool, 1, 1, blk(12), &mut store)?;
    cache.set_limit(&mut pool, 0, &mut store)?;
    assert_eq!((cache.cached_blocks(), pool.used_bytes()), (0, 0));

    cache.set_limit(&mut pool, DEFAULT_CACHE_BYTES, &mut store)?;
    cache.write_block(&mut pool, 9, 4, blk(55), &mut store)?;
    store.fail_after_writes = Some(store.writes.len());
    assert!(cache.flush_torrent(&mut pool, 9, &mut store).is_err());
    assert_eq!(cache.cached_blocks(), 1);
    let mut check = [0u8; 2];
    cache.read_block(9, 4, 0, &mut check, &mut store)?;
    assert_eq!(check, [55, 55]);

    let mut open_files = OpenFiles::new();
    let mut missing = TorrentDiskIo {
        open_files: &mut open_files,
        resolve: |_| None,
    };
    let err = missing
        .write_torrent_bytes(99, 0, b"abc")
        .err()
        .ok_or("expected EINVAL")?;
    assert!(
        matches!(err, crate::error::EngineError::Io(e) if e.raw_os_error() == Some(Errno::EINVAL as i32))
    );
    let _ = FilePieceMap::from_file_sizes(&BlockInfo::new(0, 0)?, &[])?;
    Ok(())
}

#[test]
fn block_pool_watermark_and_backpressure() -> TestResult {
    let mut pool = BlockPool::new();
    let mut cache = BlockCache::new(DEFAULT_CACHE_BYTES);
    let mut store = MockStorage::default();
    pool.reserve_bytes(POOL_WATERMARK_BYTES - BLOCK_SIZE)?;
    cache.write_block(&mut pool, 1, 0, blk(8), &mut store)?;
    assert_eq!((cache.cached_blocks(), store.writes.len()), (0, 1));
    assert!(pool.used_bytes() < POOL_WATERMARK_BYTES);

    let rem = POOL_CEILING_BYTES - pool.used_bytes();
    pool.reserve_bytes(rem)?;
    let err = cache
        .write_block(&mut pool, 1, 1, blk(9), &mut store)
        .err()
        .ok_or("expected backpressure")?;
    assert!(is_backpressure(&err));
    assert!(pool.allocate(1).is_err());
    pool.release_bytes(POOL_CEILING_BYTES);
    let buf = pool.allocate(BLOCK_SIZE)?;
    pool.reclaim(buf.freeze());
    assert_eq!(pool.used_bytes(), 0);
    Ok(())
}

#[test]
fn file_ext_short_io_and_quota_fallback() -> TestResult {
    let temp = TempDir::new("io")?;
    let root = ConfinedDir::open_root(&temp.0, STRICT)?;
    let (file, _) = root.open_file(
        "x.bin",
        FileOpenOptions::new(OFlag::O_RDWR | OFlag::O_CREAT, 0o600),
        STRICT,
    )?;
    write_at_all(&file, b"abcd", 2)?;
    let mut buf = [0u8; 4];
    read_at_all(&file, &mut buf, 2)?;
    assert_eq!(&buf, b"abcd");
    assert_eq!(
        read_at_all(&file, &mut buf, 4).err().map(|e| e.kind()),
        Some(ErrorKind::UnexpectedEof)
    );
    assert_eq!(
        write_at_all(&file, b"x", i64::MAX as u64)
            .err()
            .map(|e| e.kind()),
        Some(ErrorKind::InvalidInput)
    );
    let space = disk_space(&root)?;
    assert!(space.total_bytes > 0 && space.available_bytes <= space.total_bytes);
    Ok(())
}

#[test]
fn block_cache_and_pool_telemetry_accuracy() -> TestResult {
    let mut pool = BlockPool::new();
    let mut cache = BlockCache::new(2 * BLOCK_SIZE);
    let mut store = MockStorage::default();
    let bs = BLOCK_SIZE as u64;

    cache.write_block(&mut pool, 1, 0, blk(1), &mut store)?;
    cache.write_block(&mut pool, 1, 1, blk(2), &mut store)?;
    assert_eq!(cache.stats().bytes_now, 2 * bs);
    assert_eq!(cache.stats().bytes_peak, 2 * bs);

    // Hit on cached block, miss on uncached block backed by store.
    let mut out = [0u8; 4];
    cache.read_block(1, 0, 0, &mut out, &mut store)?;
    assert_eq!(out, [1; 4]);
    store.write_torrent_bytes(1, 9 * bs, &vec![7u8; BLOCK_SIZE])?;
    cache.read_block(1, 9, 0, &mut out, &mut store)?;
    assert_eq!(out, [7; 4]);

    // Writing a 3rd block triggers cache_trim eviction of the 2-block span (1, 0..=1).
    cache.write_block(&mut pool, 2, 0, blk(3), &mut store)?;
    let d1 = cache.take_telemetry_deltas();
    assert_eq!((d1.hits, d1.misses, d1.evictions), (1, 1, 2));
    assert_eq!((d1.bytes_now, d1.bytes_peak), (bs, 3 * bs));
    // Reclaimed buffers populate BlockPool spare slabs; allocating pops one back.
    assert!(pool.spare_bytes() >= 2 * bs);
    let before_spare = pool.spare_bytes();
    let reused = pool.allocate(BLOCK_SIZE)?;
    assert!(pool.spare_bytes() < before_spare);
    pool.reclaim(reused.freeze());

    // Async eviction via take_evictable also increments evictions & updates bytes_now.
    let evicted = cache.take_evictable(|_| false).ok_or("evictable")?;
    assert_eq!(evicted.1.len(), 1);
    let d2 = cache.take_telemetry_deltas();
    assert_eq!((d2.hits, d2.misses, d2.evictions), (0, 0, 1));
    assert_eq!((d2.bytes_now, d2.bytes_peak), (0, 3 * bs));
    for (_, b) in evicted.1 {
        pool.reclaim(b);
    }
    Ok(())
}
