//! Moves and recoveries that meet a file which is not theirs to delete.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tr_codec::InfoHash;

use crate::disk::relocate::{
    JournalRecovery, RelocateError, RelocateOutcome, RelocateRequest, encode_journal,
    recover_journal, relocate_cross_fs, relocate_files,
};
use crate::disk::{ConfinedDir, MoveFileEntry, MoveJournal, MovePhase};
use crate::seams::PrivacyProfile;

type TestResult = Result<(), Box<dyn std::error::Error>>;
type Relocate = fn(&RelocateRequest<'_>) -> Result<RelocateOutcome, RelocateError>;

const PROFILE: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const HASH: InfoHash = InfoHash([0xAC; 20]);

struct Temp(PathBuf);
impl Temp {
    fn new() -> std::io::Result<Self> {
        let path = crate::seams::temp_root::unique_temp_root("tr-guard");
        for sub in ["src", "dst", "cfg"] {
            fs::create_dir_all(path.join(sub))?;
        }
        Ok(Self(path))
    }
    /// Creates `rel` with its own path as content, so a mixed-up file is visible.
    fn put(&self, rel: &str) -> std::io::Result<()> {
        let path = self.0.join(rel);
        path.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::write(path, rel)
    }
    fn intact(&self, rel: &str) -> bool {
        fs::read(self.0.join(rel)).is_ok_and(|bytes| bytes == rel.as_bytes())
    }
    fn relocate(
        &self,
        (from, to): (&str, &str),
        files: &[&str],
        run: Relocate,
    ) -> Result<RelocateOutcome, Box<dyn std::error::Error>> {
        let (src, dst) = (self.0.join(from), self.0.join(to));
        let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        Ok(run(&RelocateRequest {
            info_hash: HASH,
            source_root_path: &src,
            destination_root_path: &dst,
            source_dir: &ConfinedDir::open_root(&src, PROFILE)?,
            destination_dir: &ConfinedDir::open_root(&dst, PROFILE)?,
            config_dir: &ConfinedDir::open_root(self.0.join("cfg"), PROFILE)?,
            files: &files,
            profile: PROFILE,
        })?)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn nested_move_onto_its_own_sources_is_refused_intact() -> TestResult {
    for run in [relocate_files as Relocate, relocate_cross_fs] {
        // Into a subfolder: "first" moves before the collision and must come back.
        let temp = Temp::new()?;
        let files = ["src/first", "src/top/a", "src/top/top/a"];
        files.iter().try_for_each(|f| temp.put(f))?;
        let res = temp.relocate(("src", "src/top"), &["first", "top/a", "top/top/a"], run);
        assert!(files.iter().all(|f| temp.intact(f)), "sources damaged");
        let err = res.err().ok_or("expected a refusal")?;
        assert!(err.to_string().contains("also a source"), "{err}");
        assert!(!temp.0.join("src/top/first").exists());
        assert_eq!(fs::read_dir(temp.0.join("cfg"))?.count(), 0);

        // Into the parent folder.
        let temp = Temp::new()?;
        let files = ["src/top/top/a", "src/top/a"];
        files.iter().try_for_each(|f| temp.put(f))?;
        let res = temp.relocate(("src/top", "src"), &["top/a", "a"], run);
        assert!(files.iter().all(|f| temp.intact(f)), "sources damaged");
        assert!(res.is_err());

        // The second file is missing: the first one, moved to its name, must not move again.
        let temp = Temp::new()?;
        temp.put("src/top/a")?;
        temp.relocate(("src", "src/top"), &["top/a", "top/top/a"], run)?;
        assert_eq!(fs::read(temp.0.join("src/top/top/a"))?, b"src/top/a");
        assert!(!temp.0.join("src/top/top/top/a").exists());
    }
    Ok(())
}

#[test]
fn move_never_replaces_a_file_it_just_moved() -> TestResult {
    for run in [relocate_files as Relocate, relocate_cross_fs] {
        let temp = Temp::new()?;
        let files = ["src/x/f", "src/y/f", "dst/y/f"];
        files.iter().try_for_each(|f| temp.put(f))?;
        symlink("y", temp.0.join("dst/x"))?;
        let res = temp.relocate(("src", "dst"), &["x/f", "y/f"], run);
        assert!(files.iter().all(|f| temp.intact(f)), "files damaged");
        assert!(res.is_err());
        assert_eq!(fs::read_dir(temp.0.join("dst/y"))?.count(), 1);
    }
    Ok(())
}

#[test]
fn unrelated_destinations_are_still_replaced() -> TestResult {
    for run in [relocate_files as Relocate, relocate_cross_fs] {
        let temp = Temp::new()?;
        ["src/a", "src/d/b", "dst/a", "dst/d/b"]
            .iter()
            .try_for_each(|f| temp.put(f))?;
        let out = temp.relocate(("src", "dst"), &["a", "d/b"], run)?;
        assert!(matches!(out, RelocateOutcome::Moved { files_moved: 2, .. }));
        assert_eq!(fs::read(temp.0.join("dst/a"))?, b"src/a");
        assert_eq!(fs::read(temp.0.join("dst/d/b"))?, b"src/d/b");
        assert_eq!(fs::read_dir(temp.0.join("dst"))?.count(), 2);
        assert_eq!(fs::read_dir(temp.0.join("dst/d"))?.count(), 1);
    }
    Ok(())
}

/// Recovers a cleanup that stopped at `b`, after `reuse` put something new at `a`.
fn recover_with(temp: &Temp, reuse: impl FnOnce(&Path) -> std::io::Result<()>) -> TestResult {
    let root = |name: &str| temp.0.join(name);
    for path in ["dst/a", "dst/b", "src/b"] {
        fs::write(root(path), b"moved")?;
    }
    let entry = |name: &str| MoveFileEntry {
        source: name.into(),
        destination: name.into(),
        expected_len: 5,
    };
    let journal = MoveJournal {
        info_hash: HASH,
        source_root: root("src"),
        destination_root: root("dst"),
        files: vec![entry("a"), entry("b")],
        phase: MovePhase::UnlinkingSource,
    };
    std::thread::sleep(Duration::from_millis(30));
    let journal_path = root("cfg").join(journal.file_name());
    fs::write(&journal_path, encode_journal(&journal)?)?;
    // Longer than a kernel timestamp tick, so the new file's ctime is really later.
    std::thread::sleep(Duration::from_millis(30));
    reuse(&root("src/a"))?;
    let open = |name: &str| ConfinedDir::open_root(root(name), PROFILE);
    let (src, dst, cfg) = (open("src")?, open("dst")?, open("cfg")?);
    assert_eq!(
        recover_journal(&journal, &src, &dst, &cfg, PROFILE)?,
        JournalRecovery::RolledForward { files: 2 }
    );
    assert!(!root("src/b").exists(), "untouched leftover is removed");
    assert!(!journal_path.exists(), "journal is settled");
    Ok(())
}

/// The old folders now link to the new ones, `d` to `target`, so a "source" is a moved file.
fn recover_linked(temp: &Temp, target: &str) -> TestResult {
    let root = |name: &str| temp.0.join(name);
    let mut files = Vec::new();
    for name in ["d", "e"] {
        fs::create_dir(root("dst").join(name))?;
        let path = Path::new(name).join("a");
        fs::write(root("dst").join(&path), b"moved")?;
        files.push(MoveFileEntry {
            source: path.clone(),
            destination: path,
            expected_len: 5,
        });
    }
    symlink(root("dst").join(target), root("src/d"))?;
    std::thread::sleep(Duration::from_millis(30));
    let journal = MoveJournal {
        info_hash: HASH,
        source_root: root("src"),
        destination_root: root("dst"),
        files,
        phase: MovePhase::UnlinkingSource,
    };
    fs::write(
        root("cfg").join(journal.file_name()),
        encode_journal(&journal)?,
    )?;
    let open = |name: &str| ConfinedDir::open_root(root(name), PROFILE);
    recover_journal(
        &journal,
        &open("src")?,
        &open("dst")?,
        &open("cfg")?,
        PROFILE,
    )?;
    Ok(())
}

#[test]
fn recovery_keeps_new_files_at_reused_source_names() -> TestResult {
    for new in [b"fresh".as_slice(), b"another length"] {
        let temp = Temp::new()?;
        recover_with(&temp, |a| fs::write(a, new))?;
        assert_eq!(fs::read(temp.0.join("src/a"))?, new);
    }
    let temp = Temp::new()?;
    recover_with(&temp, |a| symlink("../dst/a", a))?;
    assert!(temp.0.join("src/a").is_symlink());
    // The destination now links back to the source, which holds the only copy.
    let temp = Temp::new()?;
    fs::write(temp.0.join("src/a"), b"moved")?;
    recover_with(&temp, |a| {
        let dst = temp.0.join("dst/a");
        fs::remove_file(&dst).and_then(|()| symlink(a, dst))
    })?;
    assert_eq!(fs::read(temp.0.join("src/a"))?, b"moved");
    for target in ["d", "e"] {
        let temp = Temp::new()?;
        recover_linked(&temp, target)?;
        assert_eq!(fs::read(temp.0.join("dst/d/a"))?, b"moved");
        assert_eq!(fs::read(temp.0.join("dst/e/a"))?, b"moved");
    }
    let temp = Temp::new()?;
    recover_with(&temp, |a| fs::create_dir(a))?;
    assert!(temp.0.join("src/a").is_dir());
    Ok(())
}
