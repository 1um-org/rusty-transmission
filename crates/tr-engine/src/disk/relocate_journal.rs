//! Durable `<hash>.move.pending` journal serialization, verification, and recovery.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};

use nix::errno::Errno;
use nix::fcntl::OFlag;
use nix::sys::stat::SFlag;
use tr_codec::json::Value;
use tr_codec::json::state_files::{encode_pretty, parse_object};
use tr_codec::{CodecError, InfoHash};

use super::confined_fs::{ConfinedDir, FileOpenOptions};
use super::lock::write_state_atomic;
use super::relocate_fs::{
    MoveCtx, RelocateError, is_errno, open_parent, prune_empty_dirs, split_rel_path, stat_opt,
    stat_regular,
};
use super::{MoveFileEntry, MoveJournal, MovePhase};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalRecovery {
    RolledForward { files: usize },
    RolledBack { files: usize },
}

pub fn recover_journal(
    journal: &MoveJournal,
    source_dir: &ConfinedDir,
    destination_dir: &ConfinedDir,
    config_dir: &ConfinedDir,
    profile: PrivacyProfile,
) -> Result<JournalRecovery, RelocateError> {
    let ctx = MoveCtx {
        src_root: &journal.source_root,
        dst_root: &journal.destination_root,
        src_dir: source_dir,
        dst_dir: destination_dir,
        cfg_dir: config_dir,
        profile,
    };
    if journal.phase == MovePhase::UnlinkingSource
        && verify_destinations(&ctx, &journal.files).is_ok()
    {
        cleanup_side(&ctx, source_dir, journal, true)?;
        Ok(JournalRecovery::RolledForward {
            files: journal.files.len(),
        })
    } else {
        // Legacy journals carry no created flag: treat every destination as pre-existing.
        rollback_destinations(&ctx, journal, &[])?;
        Ok(JournalRecovery::RolledBack {
            files: journal.files.len(),
        })
    }
}

pub fn encode_journal(journal: &MoveJournal) -> Result<String, EngineError> {
    let files = journal
        .files
        .iter()
        .map(|e| {
            Ok(json_obj([
                (
                    "destination",
                    Value::String(path_str(&e.destination)?.to_owned()),
                ),
                ("expected_len", Value::from(e.expected_len)),
                ("source", Value::String(path_str(&e.source)?.to_owned())),
            ]))
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let phase = match journal.phase {
        MovePhase::Copying => "copying",
        MovePhase::Verifying => "verifying",
        MovePhase::UnlinkingSource => "unlinking_source",
    };
    let root = json_obj([
        (
            "destination_root",
            Value::String(path_str(&journal.destination_root)?.to_owned()),
        ),
        ("files", Value::Array(files)),
        ("info_hash", Value::String(journal.info_hash.to_hex())),
        ("phase", Value::String(phase.to_owned())),
        (
            "source_root",
            Value::String(path_str(&journal.source_root)?.to_owned()),
        ),
    ]);
    Ok(encode_pretty(&root)?)
}

pub fn parse_journal(bytes: &[u8]) -> Result<MoveJournal, EngineError> {
    let map = parse_object(bytes)?;
    let phase = match json_str(map.get("phase"), "phase")? {
        "copying" => MovePhase::Copying,
        "verifying" => MovePhase::Verifying,
        "unlinking_source" => MovePhase::UnlinkingSource,
        _ => return Err(CodecError::Invalid("invalid move journal phase".into()).into()),
    };
    let Value::Array(raw) = map
        .get("files")
        .ok_or_else(|| CodecError::Invalid("missing files".into()))?
    else {
        return Err(CodecError::Invalid("files must be array".into()).into());
    };
    let mut files = Vec::with_capacity(raw.len());
    for item in raw {
        let Value::Object(e) = item else {
            return Err(CodecError::Invalid("file entry must be object".into()).into());
        };
        let expected_len = e
            .get("expected_len")
            .and_then(Value::as_u64)
            .ok_or_else(|| CodecError::Invalid("missing expected_len".into()))?;
        files.push(MoveFileEntry {
            source: PathBuf::from(json_str(e.get("source"), "source")?),
            destination: PathBuf::from(json_str(e.get("destination"), "destination")?),
            expected_len,
        });
    }
    Ok(MoveJournal {
        info_hash: InfoHash::from_hex(json_str(map.get("info_hash"), "info_hash")?)?,
        source_root: PathBuf::from(json_str(map.get("source_root"), "source_root")?),
        destination_root: PathBuf::from(json_str(map.get("destination_root"), "destination_root")?),
        files,
        phase,
    })
}

pub fn read_journal_file(
    dir: &ConfinedDir,
    name: &str,
    profile: PrivacyProfile,
) -> Result<MoveJournal, EngineError> {
    let (mut file, _) = dir.open_file(name, FileOpenOptions::new(OFlag::O_RDONLY, 0), profile)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    parse_journal(&bytes)
}

pub(super) fn verify_destinations(
    ctx: &MoveCtx<'_>,
    files: &[MoveFileEntry],
) -> Result<(), RelocateError> {
    for entry in files {
        let rel = &entry.destination;
        let (parents, leaf) = split_rel_path(rel).map_err(|e| ctx.err(rel, e))?;
        let parent = open_parent(ctx.dst_dir, &parents, ctx.profile, false)
            .map_err(|e| ctx.err(rel, e))?
            .ok_or_else(|| ctx.errno(rel, Errno::ENOENT))?;
        let (_, len) = stat_regular(&parent, leaf, rel, ctx.profile)
            .map_err(|e| ctx.err(rel, e))?
            .ok_or_else(|| ctx.errno(rel, Errno::ENOENT))?;
        if len != entry.expected_len {
            return Err(ctx.errno(rel, Errno::EIO));
        }
    }
    Ok(())
}

pub(super) fn cleanup_side(
    ctx: &MoveCtx<'_>,
    root: &ConfinedDir,
    journal: &MoveJournal,
    unlink_src: bool,
) -> Result<(), RelocateError> {
    let paths: Vec<PathBuf> = journal
        .files
        .iter()
        .map(|f| {
            if unlink_src {
                &f.source
            } else {
                &f.destination
            }
            .clone()
        })
        .collect();
    for rel in &paths {
        let (parents, leaf) = split_rel_path(rel).map_err(|e| ctx.err(rel, e))?;
        if let Some(parent) =
            open_parent(root, &parents, ctx.profile, false).map_err(|e| ctx.err(rel, e))?
        {
            match parent.unlink(leaf) {
                Ok(()) => {}
                Err(err) if is_errno(&err, Errno::ENOENT) => {}
                Err(err) => return Err(ctx.err(rel, err)),
            }
        }
    }
    prune_empty_dirs(root, &paths, ctx.profile);
    if unlink_src {
        root.sync_dir().map_err(|e| ctx.root_err(e))?;
    }
    match ctx.cfg_dir.unlink(journal.file_name()) {
        Ok(()) => ctx.cfg_dir.sync_dir().map_err(|e| ctx.root_err(e)),
        Err(err) if is_errno(&err, Errno::ENOENT) => Ok(()),
        Err(err) => Err(ctx.root_err(err)),
    }
}

/// `name` with `suffix` appended to its final component (sibling staging/backup name).
pub(super) fn sibling(name: &Path, suffix: &str) -> PathBuf {
    let mut leaf: OsString = name.file_name().unwrap_or_default().to_owned();
    leaf.push(suffix);
    name.with_file_name(leaf)
}

pub(super) const STAGE_SUFFIX: &str = ".tr-reloc.tmp";
const BACKUP_SUFFIX: &str = ".tr-reloc.bak";

/// Undoes a failed copy: unlinks staging files, then only destinations this run `created`.
pub(super) fn rollback_destinations(
    ctx: &MoveCtx<'_>,
    journal: &MoveJournal,
    created: &[PathBuf],
) -> Result<(), RelocateError> {
    for entry in &journal.files {
        let rel = sibling(&entry.destination, STAGE_SUFFIX);
        let (parents, leaf) = split_rel_path(&rel).map_err(|e| ctx.err(&rel, e))?;
        if let Some(parent) =
            open_parent(ctx.dst_dir, &parents, ctx.profile, false).map_err(|e| ctx.err(&rel, e))?
        {
            match parent.unlink(leaf) {
                Ok(()) => {}
                Err(err) if is_errno(&err, Errno::ENOENT) => {}
                Err(err) => return Err(ctx.err(&rel, err)),
            }
        }
    }
    let mut owned = journal.clone();
    owned.files.retain(|f| created.contains(&f.destination));
    cleanup_side(ctx, ctx.dst_dir, &owned, false)
}

/// Moves an unrelated regular file at `leaf` aside so a rename cannot destroy it.
pub(super) fn stash_existing(
    dir: &ConfinedDir,
    leaf: &OsStr,
    profile: PrivacyProfile,
) -> Result<Option<OsString>, EngineError> {
    let Some(stat) = stat_opt(dir, leaf, profile)? else {
        return Ok(None);
    };
    if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG {
        return Ok(None);
    }
    let backup = sibling(Path::new(leaf), BACKUP_SUFFIX).into_os_string();
    if stat_opt(dir, &backup, profile)?.is_some() {
        // A leftover backup holds earlier user bytes; never overwrite it.
        return Err(EngineError::Io(Errno::EEXIST.into()));
    }
    dir.rename_to(leaf, dir, &backup)?;
    Ok(Some(backup))
}

/// Puts a stashed file back at `leaf` (`restore`) or drops it after a successful move.
pub(super) fn settle_backup(
    dir: &ConfinedDir,
    leaf: &OsStr,
    backup: Option<&OsString>,
    restore: bool,
) {
    let Some(backup) = backup else { return };
    let res = if restore {
        dir.rename_to(backup, dir, leaf)
    } else {
        dir.unlink(backup)
    };
    if let Err(err) = res {
        log::warn!("Settling backup of replaced destination failed: {err}");
    }
}

pub(super) fn write_journal(ctx: &MoveCtx<'_>, journal: &MoveJournal) -> Result<(), RelocateError> {
    let json = encode_journal(journal).map_err(|e| ctx.root_err(e))?;
    write_state_atomic(ctx.cfg_dir, &journal.file_name(), json.as_bytes(), true)
        .map_err(|e| ctx.root_err(e))
}

fn json_obj<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn path_str(path: &Path) -> Result<&str, EngineError> {
    path.to_str()
        .ok_or_else(|| EngineError::PathEscape(path.to_path_buf()))
}

fn json_str<'a>(val: Option<&'a Value>, key: &str) -> Result<&'a str, EngineError> {
    val.and_then(Value::as_str)
        .ok_or_else(|| CodecError::Invalid(format!("missing {key}")).into())
}
