use std::io::{self, Seek};
use std::os::fd::{AsFd, AsRawFd};
use std::path::{Path, PathBuf};

use nix::fcntl::OFlag;

use super::{STRICT, TempDir, TestResult};
use crate::disk::inout::{read_at_all, write_at_all};
use crate::disk::open_files::{MAX_OPEN_FILES, OpenFileRequest, OpenFiles};
use crate::disk::prealloc::{Preallocation, disk_space};
use crate::disk::{ConfinedDir, FileOpenOptions};

#[test]
fn cache_upgrades_modes_evicts_lru_and_closes_by_key() -> TestResult {
    let temp = TempDir::new("lru")?;
    let root = ConfinedDir::open_root(temp.path(), STRICT)?;
    temp.write("data", b"four")?;
    let request = |writable| OpenFileRequest {
        root: &root,
        path: Path::new("data"),
        writable,
        expected_len: 4,
        preallocation: Preallocation::None,
        profile: STRICT,
    };
    let mut cache = OpenFiles::new();
    assert!(cache.get_cached(1, 0, false).is_none());
    let old = cache.get_or_open(1, 0, request(false))?;
    assert!(write_at_all(old.as_file(), b"X", 0).is_err());
    assert!(cache.get_cached(1, 0, true).is_none());
    let upgraded = cache.get_or_open(1, 0, request(true))?;
    let hit = cache
        .get_cached(1, 0, false)
        .ok_or("writable entry reusable")?;
    assert_ne!(old.as_fd().as_raw_fd(), upgraded.as_fd().as_raw_fd());
    assert_eq!(upgraded.as_fd().as_raw_fd(), hit.as_fd().as_raw_fd());
    drop((old, upgraded, hit));
    for index in 1..MAX_OPEN_FILES as u32 {
        drop(cache.get_or_open(1, index, request(false))?);
    }
    assert!(cache.get_cached(1, 0, false).is_some());
    drop(cache.get_or_open(2, 0, request(false))?);
    assert!(cache.get_cached(1, 1, false).is_none());
    assert!(cache.get_cached(1, 0, false).is_some());
    cache.close_file(1, 0);
    assert!(cache.get_cached(1, 0, false).is_none());
    cache.close_torrent(1);
    assert!(cache.get_cached(1, 2, false).is_none());
    assert!(cache.get_cached(2, 0, false).is_some());
    cache.close_all();
    assert!(cache.get_cached(2, 0, false).is_none());
    Ok(())
}

#[test]
fn positioned_io_preallocation_and_capacity() -> TestResult {
    let temp = TempDir::new("positioned")?;
    let root = ConfinedDir::open_root(temp.path(), STRICT)?;
    let opts = FileOpenOptions::new(OFlag::O_RDWR | OFlag::O_CREAT, 0o600);
    let (mut file, _) = root.open_file("file", opts, STRICT)?;
    write_at_all(&file, b"hello", 4)?;
    let mut buffer = [0; 5];
    read_at_all(&file, &mut buffer, 4)?;
    assert_eq!(&buffer, b"hello");
    assert_eq!(file.stream_position()?, 0);
    assert_eq!(
        read_at_all(&file, &mut buffer, 7).err().map(|e| e.kind()),
        Some(io::ErrorKind::UnexpectedEof)
    );

    let mut cache = OpenFiles::new();
    for (index, mode, size) in [
        (0, Preallocation::Sparse, 2 << 20),
        (1, Preallocation::Full, 4101),
    ] {
        let path = PathBuf::from(format!("new/{index}"));
        let request = OpenFileRequest {
            root: &root,
            path: &path,
            writable: true,
            expected_len: size,
            preallocation: mode,
            profile: STRICT,
        };
        let file = cache.get_or_open(5, index, request)?;
        assert_eq!(file.as_file().metadata()?.len(), size);
        let mut tail = [1; 1];
        read_at_all(file.as_file(), &mut tail, size - 1)?;
        assert_eq!(tail, [0]);
    }
    let space = disk_space(&root)?;
    assert!(space.total_bytes > 0);
    assert!(space.available_bytes <= space.total_bytes);
    Ok(())
}
