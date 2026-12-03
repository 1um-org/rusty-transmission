use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tr_engine::disk::ConfinedDir;
use tr_engine::disk::open_files::{LayoutCache, MAX_OPEN_FILES, OpenFileRequest, OpenFiles};
use tr_engine::disk::prealloc::Preallocation;
use tr_engine::seams::PrivacyProfile;

use super::common::TestResult;

const LAYOUT_FILES: usize = 100_000;
const OPENED: usize = 200;

struct Temp(PathBuf);

impl Temp {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-hscale-{}-{nanos}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn layout() -> Vec<PathBuf> {
    (0..LAYOUT_FILES)
        .map(|i| PathBuf::from(format!("f{i}")))
        .collect()
}

fn request<'a>(root: &'a ConfinedDir, path: &'a std::path::Path) -> OpenFileRequest<'a> {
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
fn hundred_thousand_file_layout_keeps_fds_bounded_and_evicts_idle() -> TestResult {
    let temp = Temp::new()?;
    let root = ConfinedDir::open_root(&temp.0, PrivacyProfile::UpstreamCompat)?;
    let files = layout();
    let mut open = OpenFiles::with_limit_and_idle(MAX_OPEN_FILES, Duration::from_millis(50));
    // Touch a spread of indices across the 100k layout.
    let stride = LAYOUT_FILES / OPENED;
    for n in 0..OPENED {
        let index = n * stride;
        let Some(path) = files.get(index) else {
            return Err("layout index out of range".into());
        };
        open.get_or_open(1, index as u32, request(&root, path))?;
        assert!(open.len() <= MAX_OPEN_FILES, "open fds: {}", open.len());
    }
    assert_eq!(open.len(), MAX_OPEN_FILES);
    // Most-recent files are cached; least-recent were evicted.
    assert!(
        open.get_cached(1, ((OPENED - 1) * stride) as u32, false)
            .is_some()
    );
    assert!(open.get_cached(1, 0, false).is_none());

    std::thread::sleep(Duration::from_millis(120));
    assert_eq!(open.prune(), MAX_OPEN_FILES);
    assert!(open.is_empty());

    // evict_idle with a zero-length age closes everything that is still open.
    for n in 0..8usize {
        let Some(path) = files.get(n) else {
            return Err("layout index out of range".into());
        };
        open.get_or_open(2, n as u32, request(&root, path))?;
    }
    assert_eq!(open.evict_idle(Duration::from_secs(3600)), 0);
    assert_eq!(open.len(), 8);
    open.close_torrent(2);
    assert!(open.is_empty());
    Ok(())
}

#[test]
fn layout_cache_hits_without_reresolving_and_invalidates_on_generation_bump() {
    let mut resolves = 0usize;
    let mut cache: LayoutCache<Vec<PathBuf>> = LayoutCache::new();
    assert!(cache.lookup(1, 1).is_none());
    cache.insert(1, 1, {
        resolves += 1;
        layout()
    });
    let first = cache.lookup(1, 1).map(|l| (l.as_ptr(), l.len()));
    for _ in 0..1_000 {
        let hit = cache.lookup(1, 1).map(|l| (l.as_ptr(), l.len()));
        if hit.is_none() {
            resolves += 1;
        }
        assert_eq!(hit, first, "cache hit must return the same allocation");
    }
    assert_eq!(resolves, 1);
    assert_eq!(first.map(|(_, len)| len), Some(LAYOUT_FILES));

    // Generation bump: old generation is dropped, new one resolves separately.
    assert!(cache.lookup(1, 2).is_none());
    cache.insert(1, 2, vec![PathBuf::from("only")]);
    assert!(cache.lookup(1, 1).is_none());
    assert_eq!(cache.lookup(1, 2).map(Vec::len), Some(1));
    assert_eq!(cache.len(), 1);

    cache.insert(2, 1, layout());
    cache.invalidate(1);
    assert!(cache.lookup(1, 2).is_none());
    assert_eq!(cache.len(), 1);
    assert!(cache.lookup(2, 1).is_some());
}
