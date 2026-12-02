#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::{MetadataExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nix::fcntl::{FcntlArg, FdFlag, OFlag, fcntl};
use tr_engine::disk::inout::{read_at_all, write_at_all};
use tr_engine::disk::{ConfinedDir, FileOpenOptions};
use tr_engine::{
    EngineError, PrivacyProfile, acquire_config_lock, acquire_config_lock_with_timeout,
};

#[path = "disk_cross_open/relocate.rs"]
mod relocate;
#[path = "disk_cross_open/settings.rs"]
mod settings;

type TestResult = Result<(), Box<dyn Error>>;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> io::Result<Self> {
        Self::at(&std::env::temp_dir(), label)
    }

    fn at(base: &Path, label: &str) -> io::Result<Self> {
        Self::new_in(base, label)
    }

    fn new_in(base: &Path, label: &str) -> io::Result<Self> {
        let base = base.canonicalize()?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        for seq in 0..1024u128 {
            let name = format!(
                "tr-disk-cross-{label}-{}-{}",
                std::process::id(),
                stamp.as_nanos().saturating_add(seq)
            );
            let path = base.join(name);
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(err) if err.kind() == ErrorKind::AlreadyExists && seq + 1 < 1024 => continue,
                Err(err) => return Err(err),
            }
        }
        Err(io::Error::new(
            ErrorKind::AlreadyExists,
            "temp dir exhausted",
        ))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.path());
    }
}

#[test]
fn strict_walk_accepts_nested_directories_and_tracks_open_inode() -> TestResult {
    #[cfg(target_os = "linux")]
    let temp = TempDir::new_in(Path::new("/dev/shm"), "walk")?;
    #[cfg(not(target_os = "linux"))]
    let temp = TempDir::new("walk")?;
    let root = ConfinedDir::open_root(temp.path(), STRICT)?;
    let nested = root.create_subdir_all("one/two", STRICT)?;
    let directory = root.stat_entry("one", false)?;
    assert!(directory.st_nlink >= 2);

    let options = FileOpenOptions::new(OFlag::O_RDWR | OFlag::O_CREAT, 0o600);
    let (open, original) = nested.open_file("data", options, STRICT)?;
    write_at_all(&open, b"payload", 0)?;
    let flags = FdFlag::from_bits_truncate(fcntl(&open, FcntlArg::F_GETFD)?);
    assert!(flags.contains(FdFlag::FD_CLOEXEC));

    nested.rename_within("data", "renamed")?;
    let ro = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let (_, reopened) = root.open_file("one/two/renamed", ro, STRICT)?;
    let stat = fs::metadata(temp.path().join("one/two/renamed"))?;
    assert_eq!(original, reopened);
    assert_eq!(original.ino, stat.ino());
    assert_eq!(root.dev()?, original.dev);
    let mut buf = [0; 7];
    read_at_all(&open, &mut buf, 0)?;
    assert_eq!(&buf, b"payload");
    Ok(())
}

#[test]
fn profile_distinguishes_regular_links_and_path_errors() -> TestResult {
    let temp = TempDir::new("links")?;
    let root = ConfinedDir::open_root(temp.path(), STRICT)?;
    root.create_subdir_all("physical", STRICT)?;
    fs::write(temp.path().join("physical/data"), b"keep")?;
    symlink("physical", temp.path().join("directory-link"))?;
    symlink("physical/data", temp.path().join("file-link"))?;
    let read = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let (_, expected) = root.open_file("physical/data", read, STRICT)?;
    for path in ["directory-link/data", "file-link"] {
        assert_eq!(root.open_file(path, read, COMPAT)?.1, expected);
        assert!(matches!(
            root.open_file(path, read, STRICT),
            Err(EngineError::PathEscape(_))
        ));
    }
    let linked_root = temp.path().join("directory-link");
    assert!(ConfinedDir::open_root(&linked_root, COMPAT).is_ok());
    assert!(matches!(
        ConfinedDir::open_root(&linked_root, STRICT),
        Err(EngineError::PathEscape(_))
    ));

    fs::hard_link(
        temp.path().join("physical/data"),
        temp.path().join("hard-link"),
    )?;
    assert_eq!(root.open_file("hard-link", read, COMPAT)?.1, expected);
    let truncate = FileOpenOptions::new(OFlag::O_WRONLY | OFlag::O_TRUNC, 0);
    assert!(matches!(
        root.open_file("hard-link", truncate, STRICT),
        Err(EngineError::PathEscape(_))
    ));
    assert_eq!(fs::read(temp.path().join("physical/data"))?, b"keep");
    for path in ["", "../data", "/absolute", "with\0nul", "physical"] {
        assert!(
            matches!(
                root.open_file(path, read, STRICT),
                Err(EngineError::PathEscape(_))
            ),
            "{path:?}"
        );
    }
    Ok(())
}

#[test]
fn config_locks_contend_by_directory_and_release_on_drop() -> TestResult {
    let first = TempDir::new("first-lock")?;
    let second = TempDir::new("second-lock")?;
    let held = acquire_config_lock(first.path())?;
    let _other = acquire_config_lock(second.path())?;
    let timeout = Duration::from_millis(50);
    let attempt =
        || acquire_config_lock_with_timeout(first.path(), timeout, Duration::from_millis(10));
    let began = Instant::now();
    assert!(matches!(attempt(), Err(EngineError::ConfigLockContended)));
    assert!(began.elapsed() >= timeout);
    assert!(matches!(attempt(), Err(EngineError::ConfigLockContended)));
    drop(held);
    let _reacquired = attempt()?;

    let missing = first.path().join("missing-config");
    assert!(
        matches!(acquire_config_lock(&missing), Err(EngineError::Io(error)) if error.kind() == ErrorKind::NotFound)
    );
    assert!(!missing.try_exists()?);
    Ok(())
}
