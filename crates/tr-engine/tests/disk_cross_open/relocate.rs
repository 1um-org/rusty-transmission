use std::fs;
use std::path::{Path, PathBuf};

use tr_codec::InfoHash;
use tr_engine::disk::relocate::{
    JournalRecovery, RelocateOutcome, RelocateRequest, encode_journal, read_journal_file,
    recover_journal, relocate_cross_fs, relocate_files,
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
        // A crash mid-copy leaves a staging temp; recovery must remove it.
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
            // Recovery never unlinks a destination: its exact bytes survive; only the temp goes.
            assert_eq!(fs::read(new)?, destination_bytes);
            assert!(!stage.try_exists()?);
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

#[test]
fn stale_stage_file_is_removed_by_recovery_and_does_not_wedge_retry() -> TestResult {
    let (source, destination, config) = (
        TempDir::new("stale-source")?,
        TempDir::new("stale-destination")?,
        TempDir::new("stale-config")?,
    );
    let name = PathBuf::from("a.mkv");
    let stage = destination.path().join("a.mkv.tr-reloc.tmp");
    fs::write(source.path().join(&name), b"hello")?;
    fs::write(destination.path().join(&name), b"OLD")?;
    fs::write(&stage, b"he")?;
    let source_dir = ConfinedDir::open_root(source.path(), STRICT)?;
    let destination_dir = ConfinedDir::open_root(destination.path(), STRICT)?;
    let config_dir = ConfinedDir::open_root(config.path(), STRICT)?;
    let journal = MoveJournal {
        info_hash: InfoHash::from_bytes([0x5e; 20]),
        source_root: source.path().to_path_buf(),
        destination_root: destination.path().to_path_buf(),
        files: vec![MoveFileEntry {
            source: name.clone(),
            destination: name.clone(),
            expected_len: 5,
        }],
        phase: MovePhase::Copying,
    };
    let recovery = recover_journal(&journal, &source_dir, &destination_dir, &config_dir, STRICT)?;
    assert_eq!(recovery, JournalRecovery::RolledBack { files: 1 });
    assert!(!stage.try_exists()?);
    assert_eq!(fs::read(destination.path().join(&name))?, b"OLD");
    // A stale stage left without recovery must not wedge the retry (O_EXCL).
    fs::write(&stage, b"he")?;
    let files = [name.clone()];
    let request = RelocateRequest {
        info_hash: journal.info_hash,
        source_root_path: source.path(),
        destination_root_path: destination.path(),
        source_dir: &source_dir,
        destination_dir: &destination_dir,
        config_dir: &config_dir,
        files: &files,
        profile: STRICT,
    };
    assert_eq!(
        relocate_cross_fs(&request)?,
        RelocateOutcome::Moved {
            files_moved: 1,
            cross_fs: true
        }
    );
    assert_eq!(fs::read(destination.path().join(&name))?, b"hello");
    assert!(!source.path().join(&name).try_exists()?);
    assert_eq!(fs::read_dir(destination.path())?.count(), 1);
    assert_eq!(fs::read_dir(config.path())?.count(), 0);
    Ok(())
}
