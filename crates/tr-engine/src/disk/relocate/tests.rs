use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::InfoHash;

use super::{MoveCtx, MoveFileEntry, MoveJournal, MovePhase, run_cross_fs, write_journal};
use crate::disk::ConfinedDir;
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
    assert!(!temp.0.join("dst/d/b").exists());
    assert_eq!(fs::read(temp.0.join("src/a"))?, b"hello");
    assert_eq!(fs::read(temp.0.join("src/d/b"))?, b"world!");
    assert_eq!(fs::read_dir(temp.0.join("cfg"))?.count(), 0);
    Ok(())
}
