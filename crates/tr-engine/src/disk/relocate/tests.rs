use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::InfoHash;

use super::{
    MoveCtx, MoveFileEntry, MoveJournal, MovePhase, RelocateOutcome, RelocateRequest,
    recover_journal, relocate_files, run_cross_fs, write_journal,
};
use crate::disk::ConfinedDir;
use crate::disk::relocate::JournalRecovery;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Temp(PathBuf);

impl Temp {
    fn new() -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let tid = std::thread::current().id();
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-reloc-{}-{tid:?}-{nanos}", std::process::id()));
        fs::create_dir(&path)?;
        for sub in ["src", "dst", "cfg"] {
            fs::create_dir(path.join(sub))?;
        }
        Ok(Self(path))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn journal_failure_before_unlinking_source_cleans_destination() -> TestResult {
    fail_phase_cleans_destination(MovePhase::UnlinkingSource)
}

#[test]
fn journal_failure_at_verifying_cleans_destination() -> TestResult {
    fail_phase_cleans_destination(MovePhase::Verifying)
}

fn fail_phase_cleans_destination(fail_phase: MovePhase) -> TestResult {
    let temp = Temp::new()?;
    let profile = PrivacyProfile::UpstreamCompat;
    fs::create_dir(temp.0.join("src/d"))?;
    fs::write(temp.0.join("src/a"), b"hello")?;
    fs::write(temp.0.join("src/d/b"), b"world!")?;
    // Replaced during the commit phase; the failure after it must put these bytes back.
    fs::create_dir(temp.0.join("dst/d"))?;
    fs::write(temp.0.join("dst/d/b"), b"OLD-B")?;
    let open = |name: &str| ConfinedDir::open_root(temp.0.join(name), profile);
    let (src, dst, cfg) = (open("src")?, open("dst")?, open("cfg")?);
    let src_root = temp.0.join("src");
    let dst_root = temp.0.join("dst");
    let ctx = MoveCtx {
        src_root: &src_root,
        dst_root: &dst_root,
        src_dir: &src,
        dst_dir: &dst,
        cfg_dir: &cfg,
        profile,
    };
    let journal = MoveJournal {
        info_hash: InfoHash::from_hex(&"ab".repeat(20))?,
        source_root: src_root.clone(),
        destination_root: dst_root.clone(),
        files: vec![
            MoveFileEntry {
                source: "a".into(),
                destination: "a".into(),
                expected_len: 5,
            },
            MoveFileEntry {
                source: "d/b".into(),
                destination: "d/b".into(),
                expected_len: 6,
            },
        ],
        phase: MovePhase::Copying,
    };
    let mut saw_unlinking = false;
    let result = {
        let mut persist = |ctx: &MoveCtx<'_>, journal: &MoveJournal| {
            if journal.phase == fail_phase {
                saw_unlinking = true;
                let io = std::io::Error::other("injected journal failure");
                return Err(ctx.root_err(EngineError::Io(io)));
            }
            write_journal(ctx, journal)
        };
        run_cross_fs(&ctx, journal, &mut persist)
    };
    assert!(result.is_err());
    assert!(saw_unlinking);
    assert!(!temp.0.join("dst/a").exists());
    assert_eq!(fs::read(temp.0.join("dst/d/b"))?, b"OLD-B");
    assert_eq!(fs::read_dir(temp.0.join("dst/d"))?.count(), 1);
    assert_eq!(fs::read(temp.0.join("src/a"))?, b"hello");
    assert_eq!(fs::read(temp.0.join("src/d/b"))?, b"world!");
    assert_eq!(fs::read_dir(temp.0.join("cfg"))?.count(), 0);
    Ok(())
}

const PROFILE: PrivacyProfile = PrivacyProfile::UpstreamCompat;

fn entry(name: &str, expected_len: u64) -> MoveFileEntry {
    MoveFileEntry {
        source: name.into(),
        destination: name.into(),
        expected_len,
    }
}

fn journal(
    temp: &Temp,
    files: Vec<MoveFileEntry>,
    phase: MovePhase,
) -> Result<MoveJournal, Box<dyn std::error::Error>> {
    Ok(MoveJournal {
        info_hash: InfoHash::from_hex(&"cd".repeat(20))?,
        source_root: temp.0.join("src"),
        destination_root: temp.0.join("dst"),
        files,
        phase,
    })
}

fn cfg_count(temp: &Temp) -> std::io::Result<usize> {
    Ok(fs::read_dir(temp.0.join("cfg"))?.count())
}

#[test]
fn failed_move_keeps_preexisting_destination_files() -> TestResult {
    let temp = Temp::new()?;
    fs::write(temp.0.join("src/a.mkv"), b"hello")?;
    fs::write(temp.0.join("src/b.srt"), b"subs")?;
    fs::write(temp.0.join("dst/a.mkv"), b"OLD-A-BYTES")?;
    fs::write(temp.0.join("dst/b.srt"), b"OLD-B-BYTES")?;
    let open = |name: &str| ConfinedDir::open_root(temp.0.join(name), PROFILE);
    let (src, dst, cfg) = (open("src")?, open("dst")?, open("cfg")?);
    let (src_root, dst_root) = (temp.0.join("src"), temp.0.join("dst"));
    let ctx = MoveCtx {
        src_root: &src_root,
        dst_root: &dst_root,
        src_dir: &src,
        dst_dir: &dst,
        cfg_dir: &cfg,
        profile: PROFILE,
    };
    // a.mkv copy fails (length mismatch); b.srt is never reached.
    let files = vec![entry("a.mkv", 99), entry("b.srt", 4)];
    let j = journal(&temp, files, MovePhase::Copying)?;
    assert!(run_cross_fs(&ctx, j.clone(), &mut write_journal).is_err());
    let check = |temp: &Temp| -> TestResult {
        assert_eq!(fs::read(temp.0.join("dst/a.mkv"))?, b"OLD-A-BYTES");
        assert_eq!(fs::read(temp.0.join("dst/b.srt"))?, b"OLD-B-BYTES");
        assert_eq!(fs::read(temp.0.join("src/a.mkv"))?, b"hello");
        assert_eq!(fs::read(temp.0.join("src/b.srt"))?, b"subs");
        assert_eq!(fs::read_dir(temp.0.join("dst"))?.count(), 2);
        Ok(())
    };
    check(&temp)?;
    assert_eq!(cfg_count(&temp)?, 0);
    // Boot recovery from a journal left by the crashed run.
    write_journal(&ctx, &j)?;
    let rec = recover_journal(&j, &src, &dst, &cfg, PROFILE)?;
    assert_eq!(rec, JournalRecovery::RolledBack { files: 2 });
    check(&temp)?;
    assert_eq!(cfg_count(&temp)?, 0);
    Ok(())
}

#[test]
fn recovery_keeps_uncreated_destinations() -> TestResult {
    let temp = Temp::new()?;
    fs::write(temp.0.join("src/a.mkv"), b"hello")?;
    fs::write(temp.0.join("dst/a.mkv"), b"UNRELATED")?;
    let open = |name: &str| ConfinedDir::open_root(temp.0.join(name), PROFILE);
    let (src, dst, cfg) = (open("src")?, open("dst")?, open("cfg")?);
    for phase in [
        MovePhase::Copying,
        MovePhase::Verifying,
        MovePhase::UnlinkingSource,
    ] {
        let j = journal(&temp, vec![entry("a.mkv", 5)], phase)?;
        let ctx = MoveCtx {
            src_root: &j.source_root,
            dst_root: &j.destination_root,
            src_dir: &src,
            dst_dir: &dst,
            cfg_dir: &cfg,
            profile: PROFILE,
        };
        write_journal(&ctx, &j)?;
        let rec = recover_journal(&j, &src, &dst, &cfg, PROFILE)?;
        assert_eq!(rec, JournalRecovery::RolledBack { files: 1 });
        assert_eq!(fs::read(temp.0.join("dst/a.mkv"))?, b"UNRELATED");
        assert_eq!(fs::read(temp.0.join("src/a.mkv"))?, b"hello");
        assert_eq!(cfg_count(&temp)?, 0);
    }
    Ok(())
}

#[test]
fn same_fs_rename_and_copy_keep_unrelated_destination() -> TestResult {
    let temp = Temp::new()?;
    fs::write(temp.0.join("src/a.mkv"), b"hello")?;
    fs::write(temp.0.join("src/b.srt"), b"subs")?;
    fs::write(temp.0.join("dst/a.mkv"), b"UNRELATED")?;
    // A non-empty directory squats on b.srt, so the second rename fails and a.mkv rolls back.
    fs::create_dir(temp.0.join("dst/b.srt"))?;
    fs::write(temp.0.join("dst/b.srt/x"), b"x")?;
    let open = |name: &str| ConfinedDir::open_root(temp.0.join(name), PROFILE);
    let (src, dst, cfg) = (open("src")?, open("dst")?, open("cfg")?);
    let (src_root, dst_root) = (temp.0.join("src"), temp.0.join("dst"));
    let files = [PathBuf::from("a.mkv"), PathBuf::from("b.srt")];
    let req = RelocateRequest {
        info_hash: InfoHash::from_hex(&"cd".repeat(20))?,
        source_root_path: &src_root,
        destination_root_path: &dst_root,
        source_dir: &src,
        destination_dir: &dst,
        config_dir: &cfg,
        files: &files,
        profile: PROFILE,
    };
    assert!(relocate_files(&req).is_err());
    assert_eq!(fs::read(temp.0.join("dst/a.mkv"))?, b"UNRELATED");
    assert_eq!(fs::read(temp.0.join("src/a.mkv"))?, b"hello");
    assert_eq!(fs::read(temp.0.join("src/b.srt"))?, b"subs");
    assert_eq!(fs::read(temp.0.join("dst/b.srt/x"))?, b"x");
    assert_eq!(fs::read_dir(temp.0.join("dst"))?.count(), 2);
    // Success replaces the unrelated file and leaves no backup behind.
    fs::remove_dir_all(temp.0.join("dst/b.srt"))?;
    assert_eq!(
        relocate_files(&req)?,
        RelocateOutcome::Moved {
            files_moved: 2,
            cross_fs: false
        }
    );
    assert_eq!(fs::read(temp.0.join("dst/a.mkv"))?, b"hello");
    assert_eq!(fs::read_dir(temp.0.join("dst"))?.count(), 2);
    Ok(())
}

#[test]
fn leftover_backup_is_never_touched_by_a_retry() -> TestResult {
    // Crash window: the destination was stashed to `.tr-reloc.bak` but the process died
    // before the rename. The user's original bytes live only under the backup name.
    let temp = Temp::new()?;
    fs::write(temp.0.join("src/a.mkv"), b"hello")?;
    fs::write(temp.0.join("dst/a.mkv.tr-reloc.bak"), b"ORIGINAL-A")?;
    fs::write(temp.0.join("dst/a.mkv"), b"NEWER-A")?;
    let open = |name: &str| ConfinedDir::open_root(temp.0.join(name), PROFILE);
    let (src, dst, cfg) = (open("src")?, open("dst")?, open("cfg")?);
    let (src_root, dst_root) = (temp.0.join("src"), temp.0.join("dst"));
    let files = [PathBuf::from("a.mkv")];
    let req = RelocateRequest {
        info_hash: InfoHash::from_hex(&"cd".repeat(20))?,
        source_root_path: &src_root,
        destination_root_path: &dst_root,
        source_dir: &src,
        destination_dir: &dst,
        config_dir: &cfg,
        files: &files,
        profile: PROFILE,
    };
    // The retry stashes under a fresh per-run name, so the leftover is never touched.
    assert!(relocate_files(&req).is_ok());
    assert_eq!(
        fs::read(temp.0.join("dst/a.mkv.tr-reloc.bak"))?,
        b"ORIGINAL-A"
    );
    assert_eq!(fs::read(temp.0.join("dst/a.mkv"))?, b"hello");
    assert_eq!(fs::read_dir(temp.0.join("dst"))?.count(), 2);
    Ok(())
}
