use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use super::{IDLE_EVICT, LayoutCache, MAX_OPEN_FILES, OpenFileRequest, OpenFiles};
use crate::disk::ConfinedDir;
use crate::disk::prealloc::Preallocation;
use crate::seams::PrivacyProfile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Temp(PathBuf);

impl Temp {
    fn new() -> std::io::Result<Self> {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-openfiles-{}-{n}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn request<'a>(root: &'a ConfinedDir, path: &'a Path) -> OpenFileRequest<'a> {
    OpenFileRequest {
        root,
        path,
        writable: true,
        expected_len: 1,
        preallocation: Preallocation::None,
        profile: PrivacyProfile::UpstreamCompat,
    }
}

#[test]
fn fd_count_stays_within_limit() -> TestResult {
    let temp = Temp::new()?;
    let root = ConfinedDir::open_root(&temp.0, PrivacyProfile::UpstreamCompat)?;
    let mut files = OpenFiles::new();
    for index in 0..(MAX_OPEN_FILES as u32 + 8) {
        let name = PathBuf::from(format!("f{index}"));
        files.get_or_open(1, index, request(&root, &name))?;
        assert!(files.len() <= MAX_OPEN_FILES);
    }
    assert_eq!(files.len(), MAX_OPEN_FILES);
    Ok(())
}

#[test]
fn idle_eviction_closes_unused_files() -> TestResult {
    let temp = Temp::new()?;
    let root = ConfinedDir::open_root(&temp.0, PrivacyProfile::UpstreamCompat)?;
    let mut files = OpenFiles::new();
    let name = PathBuf::from("a");
    files.get_or_open(1, 0, request(&root, &name))?;
    assert_eq!(files.evict_idle(IDLE_EVICT), 0);
    assert_eq!(files.prune(), 0);
    assert_eq!(files.len(), 1);
    assert_eq!(files.evict_idle(Duration::ZERO), 1);
    assert!(files.is_empty());
    Ok(())
}

#[test]
fn open_wires_idle_eviction() -> TestResult {
    let temp = Temp::new()?;
    let root = ConfinedDir::open_root(&temp.0, PrivacyProfile::UpstreamCompat)?;
    let mut files = OpenFiles::with_limit_and_idle(MAX_OPEN_FILES, Duration::ZERO);
    for index in 0..4u32 {
        let name = PathBuf::from(format!("g{index}"));
        files.get_or_open(1, index, request(&root, &name))?;
        assert_eq!(files.len(), 1);
    }
    Ok(())
}

#[test]
fn layout_cache_keyed_by_generation() {
    let mut cache = LayoutCache::new();
    assert!(cache.lookup(1, 1).is_none());
    cache.insert(1, 1, "one");
    cache.insert(2, 1, "two");
    assert_eq!(cache.lookup(1, 1), Some(&"one"));
    cache.insert(1, 2, "one-b");
    assert!(cache.lookup(1, 1).is_none());
    assert_eq!(cache.lookup(1, 2), Some(&"one-b"));
    cache.invalidate(1);
    assert!(cache.lookup(1, 2).is_none());
    assert_eq!(cache.len(), 1);
    cache.invalidate(2);
    assert!(cache.is_empty());
}

#[test]
fn read_only_open_does_not_truncate_overlong_file() -> TestResult {
    let temp = Temp::new()?;
    fs::write(temp.0.join("long.bin"), vec![7u8; 10])?;
    let root = ConfinedDir::open_root(&temp.0, PrivacyProfile::UpstreamCompat)?;
    let (file, writable) = super::open_file(OpenFileRequest {
        root: &root,
        path: Path::new("long.bin"),
        writable: false,
        expected_len: 4,
        preallocation: Preallocation::None,
        profile: PrivacyProfile::UpstreamCompat,
    })?;
    assert!(!writable);
    assert_eq!(file.metadata()?.len(), 10);
    assert_eq!(fs::metadata(temp.0.join("long.bin"))?.len(), 10);
    Ok(())
}
