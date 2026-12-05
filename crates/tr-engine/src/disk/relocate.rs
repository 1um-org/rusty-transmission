#![allow(clippy::disallowed_methods)]
//! Confined same-filesystem rename and journaled cross-filesystem relocation.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind, Read, Write};
use std::path::PathBuf;

use nix::errno::Errno;
use nix::fcntl::OFlag;

use super::cache::{BlockCache, BlockPool, BlockStorage};
use super::confined_fs::{ConfinedDir, FileOpenOptions};
use super::relocate_fs::{
    MoveCtx, is_errno, open_parent, prune_empty_dirs, reloc_err, split_rel_path, stat_opt,
};
use super::relocate_journal::{
    STAGE_SUFFIX, cleanup_side, rollback_destinations, settle_backup, sibling, stash_existing,
    verify_destinations, write_journal,
};
use super::{MoveFileEntry, MoveJournal, MovePhase};

pub use super::relocate_fs::{RelocateError, RelocateOutcome, RelocateRequest};
pub use super::relocate_journal::{
    JournalRecovery, encode_journal, parse_journal, read_journal_file, recover_journal,
};

const COPY_BUF_SIZE: usize = 1024 * 1024;

/// Flushes cached blocks, evicts open file descriptors, and relocates torrent files.
pub fn relocate_torrent(
    torrent_id: u64,
    cache: &mut BlockCache,
    pool: &mut BlockPool,
    storage: &mut dyn BlockStorage,
    req: &RelocateRequest<'_>,
) -> Result<RelocateOutcome, RelocateError> {
    cache
        .flush_torrent(pool, torrent_id, storage)
        .map_err(|e| reloc_err(req.source_root_path, req.destination_root_path, e))?;
    storage.close_torrent_files(torrent_id);
    relocate_files(req)
}

pub fn relocate_files(req: &RelocateRequest<'_>) -> Result<RelocateOutcome, RelocateError> {
    let ctx = MoveCtx::from_req(req);
    if ctx.same_dir()? {
        return Ok(RelocateOutcome::SameParent);
    }
    let src_dev = ctx.src_dir.dev().map_err(|e| ctx.root_err(e))?;
    let dst_dev = ctx.dst_dir.dev().map_err(|e| ctx.root_err(e))?;
    if src_dev != dst_dev {
        return relocate_cross_fs(req);
    }

    let mut moved = 0usize;
    let mut renamed = Vec::new();
    for (idx, rel) in req.files.iter().enumerate() {
        let Some((src_parent, dst_parent, leaf, _)) = ctx.prepare_pair(rel)? else {
            continue;
        };
        let backup = match stash_existing(&dst_parent, leaf, ctx.profile) {
            Ok(backup) => backup,
            Err(err) => {
                rollback_renames(renamed);
                return Err(ctx.err(rel, err));
            }
        };
        match src_parent.rename_to(leaf, &dst_parent, leaf) {
            Ok(()) => {
                moved += 1;
                renamed.push((src_parent, dst_parent, leaf, backup));
            }
            Err(err) if is_errno(&err, Errno::EXDEV) => {
                settle_backup(&dst_parent, leaf, backup.as_ref(), true);
                let tail = RelocateRequest {
                    files: req.files.get(idx..).unwrap_or_default(),
                    ..*req
                };
                return match relocate_cross_fs(&tail)? {
                    RelocateOutcome::SameParent => Ok(RelocateOutcome::Moved {
                        files_moved: moved,
                        cross_fs: false,
                    }),
                    RelocateOutcome::Moved { files_moved, .. } => {
                        drop_backups(&renamed);
                        Ok(RelocateOutcome::Moved {
                            files_moved: moved + files_moved,
                            cross_fs: true,
                        })
                    }
                };
            }
            Err(err) => {
                settle_backup(&dst_parent, leaf, backup.as_ref(), true);
                rollback_renames(renamed);
                return Err(ctx.err(rel, err));
            }
        }
    }
    drop_backups(&renamed);
    prune_empty_dirs(ctx.src_dir, req.files, ctx.profile);
    Ok(RelocateOutcome::Moved {
        files_moved: moved,
        cross_fs: false,
    })
}

pub fn relocate_cross_fs(req: &RelocateRequest<'_>) -> Result<RelocateOutcome, RelocateError> {
    let ctx = MoveCtx::from_req(req);
    if ctx.same_dir()? {
        return Ok(RelocateOutcome::SameParent);
    }
    let mut entries = Vec::new();
    for rel in req.files {
        if let Some((_, _, _, expected_len)) = ctx.prepare_pair(rel)? {
            entries.push(MoveFileEntry {
                source: rel.clone(),
                destination: rel.clone(),
                expected_len,
            });
        }
    }
    if entries.is_empty() {
        prune_empty_dirs(ctx.src_dir, req.files, ctx.profile);
        return Ok(RelocateOutcome::Moved {
            files_moved: 0,
            cross_fs: true,
        });
    }
    let journal = MoveJournal {
        info_hash: req.info_hash,
        source_root: req.source_root_path.to_path_buf(),
        destination_root: req.destination_root_path.to_path_buf(),
        files: entries,
        phase: MovePhase::Copying,
    };
    run_cross_fs(&ctx, journal, &mut write_journal)
}

type Persist<'a> = dyn FnMut(&MoveCtx<'_>, &MoveJournal) -> Result<(), RelocateError> + 'a;

/// Drives the copy/verify/unlink phases, persisting the journal through `persist`.
fn run_cross_fs(
    ctx: &MoveCtx<'_>,
    mut journal: MoveJournal,
    persist: &mut Persist<'_>,
) -> Result<RelocateOutcome, RelocateError> {
    persist(ctx, &journal)?;

    let mut buf = vec![0u8; COPY_BUF_SIZE];
    let mut created: Vec<PathBuf> = Vec::new();
    for entry in &journal.files {
        match copy_entry(ctx, entry, &mut buf) {
            Ok(true) => created.push(entry.destination.clone()),
            Ok(false) => {}
            Err(err) => {
                let _ = rollback_destinations(ctx, &journal, &created);
                return Err(err);
            }
        }
    }
    if let Err(err) = sync_dst_parents(ctx, &journal.files) {
        let _ = rollback_destinations(ctx, &journal, &created);
        return Err(err);
    }
    journal.phase = MovePhase::Verifying;
    if let Err(err) = persist(ctx, &journal) {
        let _ = rollback_destinations(ctx, &journal, &created);
        return Err(err);
    }
    if let Err(err) = verify_destinations(ctx, &journal.files) {
        let _ = rollback_destinations(ctx, &journal, &created);
        return Err(err);
    }
    journal.phase = MovePhase::UnlinkingSource;
    if let Err(err) = persist(ctx, &journal) {
        let _ = rollback_destinations(ctx, &journal, &created);
        return Err(err);
    }
    if let Err(err) = cleanup_side(ctx, ctx.src_dir, &journal, true) {
        // Data is already complete and verified at the destination; a failed source unlink
        // leaves a leftover copy but must not fail the move.
        log::warn!("Relocated files verified; source cleanup failed: {err}");
    }
    Ok(RelocateOutcome::Moved {
        files_moved: journal.files.len(),
        cross_fs: true,
    })
}

type Renamed<'a> = (ConfinedDir, ConfinedDir, &'a OsStr, Option<OsString>);

fn drop_backups(renamed: &[Renamed<'_>]) {
    for (_, dst_parent, leaf, backup) in renamed {
        settle_backup(dst_parent, leaf, backup.as_ref(), false);
    }
}

/// Best-effort: moves renamed entries back to source (newest first) and restores replaced files.
fn rollback_renames(renamed: Vec<Renamed<'_>>) {
    for (src_parent, dst_parent, leaf, backup) in renamed.into_iter().rev() {
        if let Err(err) = dst_parent.rename_to(leaf, &src_parent, leaf) {
            log::warn!("Rollback of relocated file failed: {err}");
        }
        settle_backup(&dst_parent, leaf, backup.as_ref(), true);
    }
}

/// Fsyncs each unique destination parent directory once, after all files are copied.
fn sync_dst_parents(ctx: &MoveCtx<'_>, files: &[MoveFileEntry]) -> Result<(), RelocateError> {
    let mut unique = BTreeMap::new();
    for entry in files {
        let rel = &entry.destination;
        let (parents, _) = split_rel_path(rel).map_err(|e| ctx.err(rel, e))?;
        unique.entry(parents).or_insert(rel);
    }
    for (parents, rel) in unique {
        let dir = open_parent(ctx.dst_dir, &parents, ctx.profile, false)
            .map_err(|e| ctx.err(rel, e))?
            .ok_or_else(|| ctx.errno(rel, Errno::ENOENT))?;
        dir.sync_dir().map_err(|e| ctx.err(rel, e))?;
    }
    Ok(())
}

fn copy_entry(
    ctx: &MoveCtx<'_>,
    entry: &MoveFileEntry,
    buf: &mut [u8],
) -> Result<bool, RelocateError> {
    let rel = &entry.source;
    let (mut src_file, _) = ctx
        .src_dir
        .open_file(
            &entry.source,
            FileOpenOptions::new(OFlag::O_RDONLY, 0),
            ctx.profile,
        )
        .map_err(|e| ctx.err(rel, e))?;
    let (parents, leaf) = split_rel_path(&entry.destination).map_err(|e| ctx.err(rel, e))?;
    let dst_parent = open_parent(ctx.dst_dir, &parents, ctx.profile, true)
        .map_err(|e| ctx.err(rel, e))?
        .ok_or_else(|| ctx.errno(rel, Errno::ENOENT))?;
    // Stage beside the destination so a failed copy never touches a pre-existing file.
    let stage = sibling(&entry.destination, STAGE_SUFFIX);
    let stage_leaf = stage.file_name().unwrap_or_default();
    match dst_parent.unlink(stage_leaf) {
        Ok(()) => {}
        Err(err) if is_errno(&err, Errno::ENOENT) => {}
        Err(err) => return Err(ctx.err(rel, err)),
    }
    let dst_opts = FileOpenOptions::new(OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL, 0o666);
    let (mut dst_file, _) = ctx
        .dst_dir
        .open_file(&stage, dst_opts, ctx.profile)
        .map_err(|e| ctx.err(rel, e))?;

    let mut copied = 0u64;
    loop {
        let count = match src_file.read(buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(ctx.err(rel, e.into())),
        };
        let mut slice = buf
            .get(..count)
            .ok_or_else(|| ctx.errno(rel, Errno::EINVAL))?;
        while !slice.is_empty() {
            match dst_file.write(slice) {
                Ok(0) => return Err(ctx.err(rel, io::Error::from(ErrorKind::WriteZero).into())),
                Ok(n) => {
                    slice = slice
                        .get(n..)
                        .ok_or_else(|| ctx.errno(rel, Errno::EINVAL))?
                }
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => return Err(ctx.err(rel, e.into())),
            }
        }
        copied += count as u64;
    }
    if copied != entry.expected_len {
        return Err(ctx.errno(rel, Errno::EIO));
    }
    dst_file.sync_all().map_err(|e| ctx.err(rel, e.into()))?;
    let created = stat_opt(&dst_parent, leaf, ctx.profile)
        .map_err(|e| ctx.err(rel, e))?
        .is_none();
    dst_parent
        .rename_to(stage_leaf, &dst_parent, leaf)
        .map_err(|e| ctx.err(rel, e))?;
    Ok(created)
}

#[cfg(test)]
mod tests;
