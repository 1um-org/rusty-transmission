//! Durable `<hash>.move.pending` journal serialization, verification, and recovery.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};

use nix::errno::Errno;
use nix::fcntl::OFlag;
use tr_codec::json::Value;
use tr_codec::json::state_files::{encode_pretty, parse_object};
use tr_codec::{CodecError, InfoHash};

use super::confined_fs::{ConfinedDir, FileOpenOptions, optional};
use super::lock::write_state_atomic;
use super::relocate_fs::{
    MoveCtx, RelocateError, is_errno, open_parent, prune_empty_dirs, settle_backup, split_rel_path,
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
        roll_forward(&ctx, journal)?;
        Ok(JournalRecovery::RolledForward {
            files: journal.files.len(),
        })
    } else {
        // The journal cannot tell which files this move created or which per-run stage and
        // backup names it used, so rollback unlinks nothing (legacy journals included): a
        // crash-orphaned stage or backup is left for the user rather than risk their data.
        settle_journal(&ctx, journal, true)?;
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

/// Finishes a verified move: unlinks the sources, then the journal.
pub(super) fn roll_forward(ctx: &MoveCtx<'_>, journal: &MoveJournal) -> Result<(), RelocateError> {
    let sources: Vec<PathBuf> = journal.files.iter().map(|f| f.source.clone()).collect();
    for rel in &sources {
        let (parents, leaf) = split_rel_path(rel).map_err(|e| ctx.err(rel, e))?;
        if let Some(parent) =
            open_parent(ctx.src_dir, &parents, ctx.profile, false).map_err(|e| ctx.err(rel, e))?
        {
            optional(parent.unlink(leaf)).map_err(|e| ctx.err(rel, e))?;
        }
    }
    prune_empty_dirs(ctx.src_dir, &sources, ctx.profile);
    ctx.src_dir.sync_dir().map_err(|e| ctx.root_err(e))?;
    settle_journal(ctx, journal, true)
}

/// Fsyncs each unique destination parent directory once.
pub(super) fn sync_dst_parents(
    ctx: &MoveCtx<'_>,
    files: &[MoveFileEntry],
) -> Result<(), RelocateError> {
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

/// Removes the journal once every step worked; otherwise keeps it for the next boot.
pub(super) fn settle_journal(
    ctx: &MoveCtx<'_>,
    journal: &MoveJournal,
    clean: bool,
) -> Result<(), RelocateError> {
    if !clean {
        return Err(ctx.root_err(EngineError::Io(Errno::EIO.into())));
    }
    match ctx.cfg_dir.unlink(journal.file_name()) {
        Ok(()) => ctx.cfg_dir.sync_dir().map_err(|e| ctx.root_err(e)),
        Err(err) if is_errno(&err, Errno::ENOENT) => Ok(()),
        Err(err) => Err(ctx.root_err(err)),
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

pub(super) type Renamed<'a> = (ConfinedDir, ConfinedDir, &'a OsStr, Option<OsString>);

pub(super) fn drop_backups(renamed: &[Renamed<'_>]) {
    for (_, dst_parent, leaf, backup) in renamed {
        settle_backup(dst_parent, leaf, backup.as_ref(), false);
    }
}

/// Best-effort: moves renamed entries back to source (newest first) and restores replaced files.
pub(super) fn rollback_renames(renamed: Vec<Renamed<'_>>) {
    for (src_parent, dst_parent, leaf, backup) in renamed.into_iter().rev() {
        if let Err(err) = dst_parent.rename_to(leaf, &src_parent, leaf) {
            log::warn!("Rollback of relocated file failed: {err}");
        }
        settle_backup(&dst_parent, leaf, backup.as_ref(), true);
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
