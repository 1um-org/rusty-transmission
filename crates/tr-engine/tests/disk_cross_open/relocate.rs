use std::fs;
use std::path::{Path, PathBuf};

use tr_codec::InfoHash;
use tr_engine::disk::relocate::{
    JournalRecovery, RelocateError, RelocateOutcome, RelocateRequest, encode_journal,
    read_journal_file, recover_journal, relocate_cross_fs, relocate_files,
};
use tr_engine::disk::{ConfinedDir, MoveFileEntry, MoveJournal, MovePhase};

use super::{STRICT, TempDir, TestResult};

fn check_move(source: &Path, destination: &Path, config: &Path, force_copy: bool) -> TestResult {
    let original = PathBuf::from("album/track.part");
    let data: Vec<_> = (0..1_048_831).map(|index| (index % 251) as u8).collect();
    fs::create_dir(source.join("album"))?;
    fs::write(source.join(&original), &data)?;
    let source_dir = ConfinedDir::open_root(source, STRICT)?;
    let destination_dir = ConfinedDir::open_root(destination, STRICT)?;
    let config_dir = ConfinedDir::open_root(config, STRICT)?;
    if !force_copy {
        assert_ne!(
            source_dir.dev()?,
            destination_dir.dev()?,
            "Linux cross-filesystem roots must have distinct st_dev"
        );
    }
    let hash = InfoHash::from_bytes([0x19; 20]);
    let paths = [original.clone(), PathBuf::from("missing")];
    let request = RelocateRequest {
        info_hash: hash,
        source_root_path: source,
        destination_root_path: destination,
        source_dir: &source_dir,
        destination_dir: &destination_dir,
        config_dir: &config_dir,
        files: &paths,
        profile: STRICT,
    };
    let result = if force_copy {
        relocate_cross_fs(&request)?
    } else {
        relocate_files(&request)?
    };
    assert_eq!(
        result,
        RelocateOutcome::Moved {
            files_moved: 1,
            cross_fs: true
        }
    );
    assert_eq!(fs::read(destination.join(&original))?, data);
    assert!(!source.join("album").try_exists()?);
    assert!(!destination.join("missing").try_exists()?);
    assert!(
        !config
            .join(format!("{}.move.pending", hash.to_hex()))
            .try_exists()?
    );
    assert_eq!(fs::read_dir(config)?.count(), 0);
    Ok(())
}

#[test]
fn portable_cross_filesystem_copy_path_cleans_journal_and_source() -> TestResult {
    let source = TempDir::new("portable-source")?;
    let destination = TempDir::new("portable-destination")?;
    let config = TempDir::new("portable-config")?;
    check_move(source.path(), destination.path(), config.path(), true)
}

#[cfg(target_os = "linux")]
#[test]
fn linux_cross_filesystem_move_selects_journaled_copy() -> TestResult {
    let source = TempDir::at(Path::new("/tmp"), "linux-source")?;
    let destination = TempDir::at(Path::new("/dev/shm"), "linux-destination")?;
    let config = TempDir::new("linux-config")?;
    check_move(source.path(), destination.path(), config.path(), false)
}

#[test]
fn pending_move_recovery_preserves_the_complete_copy() -> TestResult {
    for (phase, destination_bytes, forward) in [
        (MovePhase::Copying, b"complete".as_slice(), false),
        (MovePhase::Verifying, b"complete".as_slice(), false),
        (MovePhase::UnlinkingSource, b"short".as_slice(), false),
        (MovePhase::UnlinkingSource, b"complete".as_slice(), true),
    ] {
        let source = TempDir::new("recover-source")?;
        let destination = TempDir::new("recover-destination")?;
        let config = TempDir::new("recover-config")?;
        let original = PathBuf::from("source.bin");
        let copy = PathBuf::from("target.bin");
        fs::write(source.path().join(&original), b"complete")?;
        fs::write(destination.path().join(&copy), destination_bytes)?;
        // A file named like an old-style stage may be the user's: recovery must keep it.
        let stage = destination.path().join("target.bin.tr-reloc.tmp");
        fs::write(&stage, b"half-copied")?;
        let source_dir = ConfinedDir::open_root(source.path(), STRICT)?;
        let destination_dir = ConfinedDir::open_root(destination.path(), STRICT)?;
        let config_dir = ConfinedDir::open_root(config.path(), STRICT)?;
        let journal = MoveJournal {
            info_hash: InfoHash::from_bytes([0xad; 20]),
            source_root: source.path().to_path_buf(),
            destination_root: destination.path().to_path_buf(),
            files: vec![MoveFileEntry {
                source: original.clone(),
                destination: copy.clone(),
                expected_len: 8,
            }],
            phase,
        };
        let name = journal.file_name();
        fs::write(config.path().join(&name), encode_journal(&journal)?)?;
        let from_disk = read_journal_file(&config_dir, &name, STRICT)?;
        assert_eq!(from_disk, journal);
        let recovery = recover_journal(
            &from_disk,
            &source_dir,
            &destination_dir,
            &config_dir,
            STRICT,
        )?;
        let old = source.path().join(original);
        let new = destination.path().join(copy);
        if forward {
            assert_eq!(recovery, JournalRecovery::RolledForward { files: 1 });
            assert_eq!(fs::read(new)?, b"complete");
            assert!(!old.try_exists()?);
        } else {
            assert_eq!(recovery, JournalRecovery::RolledBack { files: 1 });
            assert_eq!(fs::read(old)?, b"complete");
            // Recovery never unlinks a destination or a guessed stage name.
            assert_eq!(fs::read(new)?, destination_bytes);
            assert_eq!(fs::read(&stage)?, b"half-copied");
        }
        assert!(!config.path().join(name).try_exists()?);
    }
    Ok(())
}

#[test]
fn same_filesystem_move_keeps_the_original_inode() -> TestResult {
    use nix::fcntl::OFlag;
    use tr_engine::disk::FileOpenOptions;

    let temp = TempDir::new("same-device")?;
    let source = temp.path().join("source");
    let destination = temp.path().join("destination");
    let config = temp.path().join("config");
    for path in [&source, &destination, &config] {
        fs::create_dir(path)?;
    }
    fs::write(source.join("payload"), b"same inode")?;
    let source_dir = ConfinedDir::open_root(&source, STRICT)?;
    let destination_dir = ConfinedDir::open_root(&destination, STRICT)?;
    let config_dir = ConfinedDir::open_root(&config, STRICT)?;
    let options = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let (pin, before) = source_dir.open_file("payload", options, STRICT)?;
    let request = RelocateRequest {
        info_hash: InfoHash::from_bytes([0x3d; 20]),
        source_root_path: &source,
        destination_root_path: &destination,
        source_dir: &source_dir,
        destination_dir: &destination_dir,
        config_dir: &config_dir,
        files: &[PathBuf::from("payload")],
        profile: STRICT,
    };
    let outcome = relocate_files(&request)?;
    assert_eq!(
        outcome,
        RelocateOutcome::Moved {
            files_moved: 1,
            cross_fs: false
        }
    );
    let (_, after) = destination_dir.open_file("payload", options, STRICT)?;
    assert_eq!(before, after);
    assert_eq!(pin.metadata()?.len(), 10);
    assert!(!source.join("payload").try_exists()?);
    assert_eq!(fs::read_dir(config)?.count(), 0);
    Ok(())
}

struct Roots {
    source: TempDir,
    destination: TempDir,
    config: TempDir,
}

impl Roots {
    /// Sources `a.mkv` ("hello"), `b.srt` ("subs"); `copy_move` forces the cross-fs copy path.
    fn new() -> std::io::Result<Self> {
        let roots = Self {
            source: TempDir::new("guard-source")?,
            destination: TempDir::new("guard-destination")?,
            config: TempDir::new("guard-config")?,
        };
        fs::write(roots.source.path().join("a.mkv"), b"hello")?;
        fs::write(roots.source.path().join("b.srt"), b"subs")?;
        Ok(roots)
    }

    fn copy_move(&self, files: &[&str]) -> std::io::Result<Result<RelocateOutcome, RelocateError>> {
        let open = |dir: &TempDir| {
            ConfinedDir::open_root(dir.path(), STRICT).map_err(std::io::Error::other)
        };
        let (src, dst, cfg) = (
            open(&self.source)?,
            open(&self.destination)?,
            open(&self.config)?,
        );
        let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        Ok(relocate_cross_fs(&RelocateRequest {
            info_hash: InfoHash::from_bytes([0x5e; 20]),
            source_root_path: self.source.path(),
            destination_root_path: self.destination.path(),
            source_dir: &src,
            destination_dir: &dst,
            config_dir: &cfg,
            files: &files,
            profile: STRICT,
        }))
    }

    fn dst(&self, name: &str) -> std::io::Result<Vec<u8>> {
        fs::read(self.destination.path().join(name))
    }

    fn sources_intact(&self) -> std::io::Result<bool> {
        let read = |name: &str| fs::read(self.source.path().join(name));
        Ok(read("a.mkv")? == b"hello" && read("b.srt")? == b"subs")
    }
}

#[test]
fn failed_copy_on_a_later_file_restores_the_replaced_destination() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let roots = Roots::new()?;
    fs::write(roots.destination.path().join("a.mkv"), b"OLD-A-BYTES")?;
    fs::write(roots.destination.path().join("b.srt"), b"OLD-B-BYTES")?;
    // The second source cannot be opened, so the copy fails after a.mkv was staged.
    let unreadable = roots.source.path().join("b.srt");
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000))?;
    let result = roots.copy_move(&["a.mkv", "b.srt"])?;
    fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o644))?;
    assert!(result.is_err(), "move must fail: {result:?}");
    assert_eq!(roots.dst("a.mkv")?, b"OLD-A-BYTES");
    assert_eq!(roots.dst("b.srt")?, b"OLD-B-BYTES");
    assert!(roots.sources_intact()?);
    assert_eq!(fs::read_dir(roots.destination.path())?.count(), 2);
    assert_eq!(fs::read_dir(roots.config.path())?.count(), 0);
    Ok(())
}

#[test]
fn unrelated_stage_named_files_are_never_touched() -> TestResult {
    let roots = Roots::new()?;
    fs::write(roots.destination.path().join("a.mkv"), b"OLD-A")?;
    let squat = [
        "a.mkv.tr-reloc.tmp",
        "b.srt.tr-reloc.tmp",
        "a.mkv.tr-reloc.bak",
    ];
    for name in squat {
        fs::write(roots.destination.path().join(name), name)?;
    }
    let moved = roots.copy_move(&["a.mkv", "b.srt"])??;
    assert_eq!(
        format!("{moved:?}"),
        "Moved { files_moved: 2, cross_fs: true }"
    );
    assert_eq!(roots.dst("a.mkv")?, b"hello");
    assert_eq!(roots.dst("b.srt")?, b"subs");
    for name in squat {
        assert_eq!(roots.dst(name)?, name.as_bytes());
    }
    assert_eq!(fs::read_dir(roots.destination.path())?.count(), 5);
    assert_eq!(fs::read_dir(roots.source.path())?.count(), 0);
    assert_eq!(fs::read_dir(roots.config.path())?.count(), 0);
    Ok(())
}

#[test]
fn second_final_rename_failing_restores_the_first_replaced_destination() -> TestResult {
    let roots = Roots::new()?;
    fs::write(roots.destination.path().join("a.mkv"), b"OLD-A-BYTES")?;
    // Both copies stage; b.srt's final rename onto a full folder fails after a.mkv's succeeded.
    fs::create_dir(roots.destination.path().join("b.srt"))?;
    fs::write(roots.destination.path().join("b.srt/keep"), b"keep")?;
    let result = roots.copy_move(&["a.mkv", "b.srt"])?;
    assert!(result.is_err(), "move must fail: {result:?}");
    assert_eq!(roots.dst("a.mkv")?, b"OLD-A-BYTES");
    assert_eq!(roots.dst("b.srt/keep")?, b"keep");
    assert!(roots.sources_intact()?);
    assert_eq!(fs::read_dir(roots.destination.path())?.count(), 2);
    assert_eq!(fs::read_dir(roots.config.path())?.count(), 0);
    Ok(())
}
