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
use super::relocate_journal::{Renamed, rollback_renames, sync_dst_parents};
use crate::error::EngineError;

pub(super) fn relocate_same_fs(
    ctx: &MoveCtx<'_>,
    req: &RelocateRequest<'_>,
) -> Result<RelocateOutcome, RelocateError> {
    let mut moved = 0usize;
    let mut renamed: Vec<Renamed<'_>> = Vec::new();
    for (idx, rel) in req.files.iter().enumerate() {
        let (src_parent, dst_parent, leaf) = match ctx.prepare_pair(rel) {
            Ok(Some((src_parent, dst_parent, leaf, _))) => (src_parent, dst_parent, leaf),
            Ok(None) => continue,
            Err(err) => {
                rollback_renames(ctx, renamed);
                return Err(err);
            }
        };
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
                let tail = RelocateRequest {
                    files: req.files.get(idx..).unwrap_or_default(),
                    ..*req
                };
                return match relocate_cross_fs(&tail) {
                    Ok(RelocateOutcome::Moved { files_moved, .. }) => {
                        if let Err(sync_err) =
                            sync_dst_parents(ctx, renamed.iter().map(|(path, _)| *path))
                        {
                            log::warn!("Syncing same-fs destination parents failed: {sync_err}");
                        }
                        drop_backups(ctx, &renamed);
                        Ok(RelocateOutcome::Moved {
                            files_moved: moved + files_moved,
                            cross_fs: true,
                        })
                    }
                    Ok(RelocateOutcome::SameParent) => {
                        if let Err(sync_err) =
                            sync_dst_parents(ctx, renamed.iter().map(|(path, _)| *path))
                        {
                            rollback_renames(ctx, renamed);
                            return Err(sync_err);
                        }
                        drop_backups(ctx, &renamed);
                        Ok(RelocateOutcome::Moved {
                            files_moved: moved,
                            cross_fs: false,
                        })
                    }
                    Err(err) => {
                        rollback_renames(ctx, renamed);
                        Err(err)
                    }
                };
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
