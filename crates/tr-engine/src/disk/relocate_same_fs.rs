//! Same-filesystem torrent relocation with O(1) open directory descriptors and rollback.

use std::ffi::OsStr;
use std::path::Path;

use nix::errno::Errno;

use super::confined_fs::ConfinedDir;
use super::relocate::relocate_cross_fs;
use super::relocate_fs::{
    MoveCtx, RelocateError, RelocateOutcome, RelocateRequest, is_errno, open_parent,
    prune_empty_dirs, settle_backup, split_rel_path, stash_existing,
};
use super::relocate_guard::SourceGuard;
use super::relocate_journal::{Renamed, rollback_renames, sync_dst_parents};
use crate::error::EngineError;

pub(super) fn relocate_same_fs(
    ctx: &MoveCtx<'_>,
    req: &RelocateRequest<'_>,
) -> Result<RelocateOutcome, RelocateError> {
    let mut moved = 0usize;
    let mut renamed: Vec<Renamed<'_>> = Vec::new();
    let guard = SourceGuard::new(ctx, req.files)?;
    for (idx, rel) in req.files.iter().enumerate() {
        if guard.was_missing(idx) {
            continue;
        }
        let (src_parent, dst_parent, leaf) = match ctx.prepare_pair(rel) {
            Ok(Some((src_parent, dst_parent, leaf, _))) => (src_parent, dst_parent, leaf),
            Ok(None) => continue,
            Err(err) => {
                rollback_renames(ctx, renamed);
                return Err(err);
            }
        };
        if let Err(err) = guard.check(ctx, rel, (&dst_parent, leaf)) {
            rollback_renames(ctx, renamed);
            return Err(err);
        }
        let backup = match stash_existing(&dst_parent, leaf) {
            Ok(backup) => backup,
            Err(err) => {
                drop(src_parent);
                drop(dst_parent);
                rollback_renames(ctx, renamed);
                return Err(ctx.err(rel, err));
            }
        };
        match src_parent.rename_to(leaf, &dst_parent, leaf) {
            Ok(()) => {
                moved += 1;
                renamed.push((rel.as_path(), backup));
            }
            Err(err) if is_errno(&err, Errno::EXDEV) => {
                settle_backup(&dst_parent, leaf, backup.as_ref(), true);
                drop(src_parent);
                drop(dst_parent);
                return finish_exdev(ctx, req, idx, moved, renamed, &mut relocate_cross_fs);
            }
            Err(err) => {
                settle_backup(&dst_parent, leaf, backup.as_ref(), true);
                drop(src_parent);
                drop(dst_parent);
                rollback_renames(ctx, renamed);
                return Err(ctx.err(rel, err));
            }
        }
    }
    if let Err(err) = sync_dst_parents(ctx, renamed.iter().map(|(path, _)| *path)) {
        rollback_renames(ctx, renamed);
        return Err(err);
    }
    drop_backups(ctx, &renamed);
    prune_empty_dirs(ctx.src_dir, req.files, ctx.profile);
    Ok(RelocateOutcome::Moved {
        files_moved: moved,
        cross_fs: false,
    })
}

fn finish_exdev<'a>(
    ctx: &MoveCtx<'_>,
    req: &RelocateRequest<'_>,
    idx: usize,
    moved: usize,
    renamed: Vec<Renamed<'a>>,
    cross_fs: &mut dyn FnMut(&RelocateRequest<'_>) -> Result<RelocateOutcome, RelocateError>,
) -> Result<RelocateOutcome, RelocateError> {
    if let Err(sync_err) = sync_dst_parents(ctx, renamed.iter().map(|(p, _)| *p)) {
        rollback_renames(ctx, renamed);
        return Err(sync_err);
    }
    let tail = RelocateRequest {
        files: req.files.get(idx..).unwrap_or_default(),
        ..*req
    };
    match cross_fs(&tail) {
        Ok(RelocateOutcome::Moved { files_moved, .. }) => {
            drop_backups(ctx, &renamed);
            prune_empty_dirs(
                ctx.src_dir,
                req.files.get(..idx).unwrap_or_default(),
                ctx.profile,
            );
            Ok(RelocateOutcome::Moved {
                files_moved: moved + files_moved,
                cross_fs: true,
            })
        }
        Ok(RelocateOutcome::SameParent) => {
            drop_backups(ctx, &renamed);
            prune_empty_dirs(
                ctx.src_dir,
                req.files.get(..idx).unwrap_or_default(),
                ctx.profile,
            );
            Ok(RelocateOutcome::Moved {
                files_moved: moved,
                cross_fs: false,
            })
        }
        Err(err) => {
            rollback_renames(ctx, renamed);
            Err(err)
        }
    }
}

fn drop_backups(ctx: &MoveCtx<'_>, renamed: &[Renamed<'_>]) {
    for (rel, backup) in renamed {
        if let Some(backup) = backup.as_ref() {
            let _ = with_parent(ctx, rel, |dir, leaf| {
                Ok(settle_backup(dir, leaf, Some(backup), false))
            });
        }
    }
}

pub(super) fn with_dst_parent<T>(
    ctx: &MoveCtx<'_>,
    rel: &Path,
    op: impl FnOnce(&ConfinedDir, &OsStr) -> Result<T, EngineError>,
) -> Result<T, RelocateError> {
    let (parents, leaf) = split_rel_path(rel).map_err(|e| ctx.err(rel, e))?;
    let dir = open_parent(ctx.dst_dir, &parents, ctx.profile, false)
        .map_err(|e| ctx.err(rel, e))?
        .ok_or_else(|| ctx.errno(rel, Errno::ENOENT))?;
    op(&dir, leaf).map_err(|e| ctx.err(rel, e))
}

/// Logging wrapper for undo steps: `false` when the step did not complete.
pub(super) fn with_parent(
    ctx: &MoveCtx<'_>,
    rel: &Path,
    op: impl FnOnce(&ConfinedDir, &OsStr) -> Result<bool, EngineError>,
) -> bool {
    with_dst_parent(ctx, rel, op).unwrap_or_else(|err| {
        log::warn!("Relocate cleanup step failed: {err}");
        false
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};

    use nix::errno::Errno;

    use super::{MoveCtx, RelocateOutcome, RelocateRequest, finish_exdev};
    use crate::disk::ConfinedDir;
    use crate::seams::PrivacyProfile;
    use tr_codec::InfoHash;

    struct TempDir(PathBuf);
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn exdev_syncs_prefix_before_tail_and_rolls_back_on_error()
    -> Result<(), Box<dyn std::error::Error>> {
        let base = crate::seams::temp_root::unique_temp_root("tr-mixed-sync");
        let (src, dst, cfg) = (base.join("src"), base.join("dst"), base.join("cfg"));
        fs::create_dir(&base)?;
        let _guard = TempDir(base);
        for d in [&src, &dst, &cfg] {
            fs::create_dir(d)?;
        }
        let profile = PrivacyProfile::VpnStrict;
        let (src_dir, dst_dir, cfg_dir) = (
            ConfinedDir::open_root(&src, profile)?,
            ConfinedDir::open_root(&dst, profile)?,
            ConfinedDir::open_root(&cfg, profile)?,
        );
        let files = vec![
            PathBuf::from("a.bin"),
            PathBuf::from("missing/b.bin"),
            PathBuf::from("tail.bin"),
        ];
        let req = RelocateRequest {
            info_hash: InfoHash::from_bytes([1; 20]),
            source_root_path: &src,
            destination_root_path: &dst,
            source_dir: &src_dir,
            destination_dir: &dst_dir,
            config_dir: &cfg_dir,
            files: &files,
            profile,
        };
        let ctx = MoveCtx::from_req(&req);
        let bak = "a.bin.tr-reloc.1.0.bak";
        let mk_renamed = || {
            vec![
                (Path::new("a.bin"), Some(OsString::from(bak))),
                (Path::new("missing/b.bin"), None),
            ]
        };

        // 1. Prefix parent sync fails: cross_fs tail is NEVER called, prefix rolled back & backup restored.
        fs::write(dst.join("a.bin"), b"NEW")?;
        fs::write(dst.join(bak), b"OLD")?;
        let mut tail_called = false;
        let err = finish_exdev(&ctx, &req, 2, 2, mk_renamed(), &mut |_| {
            tail_called = true;
            Ok(RelocateOutcome::Moved {
                files_moved: 1,
                cross_fs: true,
            })
        })
        .err()
        .ok_or("expected sync_dst_parents ENOENT")?;
        assert_eq!(err.errno, Some(Errno::ENOENT as i32));
        assert!(!tail_called);
        assert_eq!(fs::read(src.join("a.bin"))?, b"NEW");
        assert_eq!(fs::read(dst.join("a.bin"))?, b"OLD");
        assert!(!dst.join(bak).exists());

        // 2. Prefix parent sync succeeds, cross_fs tail fails: prefix rolled back & backup restored.
        fs::create_dir(src.join("missing"))?;
        fs::create_dir(dst.join("missing"))?;
        fs::remove_file(src.join("a.bin"))?;
        fs::write(dst.join("a.bin"), b"NEW")?;
        fs::write(dst.join(bak), b"OLD")?;
        fs::write(dst.join("missing/b.bin"), b"B")?;
        let err = finish_exdev(&ctx, &req, 2, 2, mk_renamed(), &mut |_| {
            Err(ctx.errno(Path::new("tail.bin"), Errno::EIO))
        })
        .err()
        .ok_or("expected tail EIO")?;
        assert_eq!(err.errno, Some(Errno::EIO as i32));
        assert_eq!(fs::read(src.join("a.bin"))?, b"NEW");
        assert_eq!(fs::read(dst.join("a.bin"))?, b"OLD");
        assert_eq!(fs::read(src.join("missing/b.bin"))?, b"B");
        assert!(!dst.join(bak).exists());

        // 3. Both succeed: backups dropped, empty src prefix subdirs pruned, counts combined.
        fs::remove_file(src.join("a.bin"))?;
        fs::remove_file(src.join("missing/b.bin"))?;
        fs::write(dst.join("a.bin"), b"NEW")?;
        fs::write(dst.join(bak), b"OLD")?;
        fs::write(dst.join("missing/b.bin"), b"B")?;
        let out = finish_exdev(&ctx, &req, 2, 2, mk_renamed(), &mut |tail| {
            assert_eq!(tail.files, &[PathBuf::from("tail.bin")]);
            Ok(RelocateOutcome::Moved {
                files_moved: 1,
                cross_fs: true,
            })
        })?;
        assert_eq!(
            out,
            RelocateOutcome::Moved {
                files_moved: 3,
                cross_fs: true
            }
        );
        assert!(!dst.join(bak).exists() && !src.join("missing").exists());
        Ok(())
    }
}
