//! Prepare allowlisted torrent hooks and submit them to the shared process pool.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use tokio::sync::oneshot;
use tr_codec::url::Url;

use crate::error::EngineError;
use crate::seams::{EngineSeams, HookInvocation, VERSION, load_local_zone};
use crate::session::EngineConfig;
use crate::spawner::DnsProcPool;
use crate::torrent::state::TorrentEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptEvent {
    Added,
    Done,
    DoneSeeding,
}

impl ScriptEvent {
    fn keys(self) -> (&'static str, &'static str) {
        match self {
            Self::Added => (
                "script_torrent_added_enabled",
                "script_torrent_added_filename",
            ),
            Self::Done => (
                "script_torrent_done_enabled",
                "script_torrent_done_filename",
            ),
            Self::DoneSeeding => (
                "script_torrent_done_seeding_enabled",
                "script_torrent_done_seeding_filename",
            ),
        }
    }
}

pub type HookResult = oneshot::Receiver<Result<Option<ExitStatus>, EngineError>>;
pub(crate) type HookRunOut = (
    Result<Option<ExitStatus>, EngineError>,
    crate::seams::HookOutcome,
);

pub(crate) fn prepare_hook_job(
    cfg: &EngineConfig,
    seams: &EngineSeams,
    event: ScriptEvent,
    entry: &TorrentEntry,
    dir: &Path,
) -> Result<Option<impl FnOnce() -> HookRunOut + Send + 'static>, EngineError> {
    let ((en, key), raw) = (event.keys(), &cfg.raw_settings);
    if !cfg.allow_scripts || raw.get(en).and_then(|v| v.as_bool()) != Some(true) {
        return Ok(None);
    }
    if cfg.profile.is_strict() && cfg.hook_root.is_none() {
        return Err(EngineError::PrivacyBlocked("hook root required".into()));
    }
    let Some(s) = raw
        .get(key)
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    let (script, root) = (PathBuf::from(s), cfg.hook_root.clone());
    let (env, mode, now) = (
        seams.env.clone(),
        seams.hooks.clone(),
        seams.clock.now_unix(),
    );
    let mut vars = torrent_env(entry, dir);
    Ok(Some(move || {
        let prog = match root {
            Some(r) => match r
                .canonicalize()
                .and_then(|r| Ok((r.clone(), r.join(&script).canonicalize()?)))
            {
                Ok((r, p)) if p.starts_with(&r) && p != r && p.is_file() => p,
                Ok((_, p)) => return (Err(EngineError::PathEscape(p)), Default::default()),
                Err(e) => return (Err(e.into()), Default::default()),
            },
            None => script,
        };
        let t = load_local_zone(&env).format_ctime(now);
        vars.insert(OsString::from("TR_TIME_LOCALTIME"), OsString::from(t));
        let (res, out) = mode.run_outcome(HookInvocation::new(prog, &env, &vars));
        (res.map_err(EngineError::from), out)
    }))
}

pub fn submit_hook(
    pool: &mut DnsProcPool,
    cfg: &EngineConfig,
    seams: &EngineSeams,
    event: ScriptEvent,
    entry: &TorrentEntry,
    dir: &Path,
) -> Result<Option<HookResult>, EngineError> {
    let Some(job) = prepare_hook_job(cfg, seams, event, entry, dir)? else {
        return Ok(None);
    };
    pool.try_submit(move || job().0)
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::WouldBlock, error).into())
}

pub(super) fn torrent_env(entry: &TorrentEntry, dir: &Path) -> BTreeMap<OsString, OsString> {
    let trackers = entry
        .torrent
        .metainfo
        .as_ref()
        .map_or_else(String::new, |m| {
            m.announce_list
                .entries()
                .iter()
                .filter_map(|t| Url::parse_tracker(&t.announce).ok())
                .map(|u| format!("{}:{},", u.host, u.port))
                .collect()
        });
    let ver = VERSION.split_whitespace().next().unwrap_or(VERSION);
    let dl = entry.resume.downloaded.unwrap_or(0).to_string();
    let dir = dir.as_os_str().to_owned();
    let prio = entry.resume.bandwidth_priority.unwrap_or(0).to_string();
    let name = entry.resume.name.as_deref().unwrap_or_default();
    let kv: [(&str, OsString); 9] = [
        ("TR_APP_VERSION", ver.into()),
        ("TR_TORRENT_BYTES_DOWNLOADED", dl.into()),
        ("TR_TORRENT_DIR", dir),
        ("TR_TORRENT_HASH", entry.torrent.info_hash.to_hex().into()),
        ("TR_TORRENT_ID", entry.torrent.id.0.to_string().into()),
        ("TR_TORRENT_LABELS", entry.resume.labels.join(",").into()),
        ("TR_TORRENT_NAME", name.into()),
        ("TR_TORRENT_PRIORITY", prio.into()),
        ("TR_TORRENT_TRACKERS", trackers.into()),
    ];
    kv.into_iter()
        .map(|(k, v)| (OsString::from(k), v))
        .collect()
}

#[path = "scripts_cache.rs"]
mod scripts_cache;
pub(crate) use scripts_cache::HashPrefixCache;

#[path = "scripts_check.rs"]
mod scripts_check;
pub(crate) use scripts_check::{CheckedPiece, PieceCheck};

pub(crate) use scripts_cache::absorb_piece_hashes;
