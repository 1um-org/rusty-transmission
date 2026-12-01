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

pub fn submit_hook(
    pool: &mut DnsProcPool,
    config: &EngineConfig,
    seams: &EngineSeams,
    event: ScriptEvent,
    entry: &TorrentEntry,
    current_dir: &Path,
) -> Result<Option<HookResult>, EngineError> {
    let (enabled, filename) = event.keys();
    if !config.allow_scripts
        || config.raw_settings.get(enabled).and_then(|v| v.as_bool()) != Some(true)
    {
        return Ok(None);
    }
    if config.profile.is_strict() && config.hook_root.is_none() {
        return Err(EngineError::PrivacyBlocked(
            "torrent hooks require a configured hook root".into(),
        ));
    }
    let Some(script) = config
        .raw_settings
        .get(filename)
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    let script = PathBuf::from(script);
    let root = config.hook_root.clone();
    let env = seams.env.clone();
    let mode = seams.hooks.clone();
    let mut vars = torrent_env(entry, current_dir);
    let now = seams.clock.now_unix();
    pool.try_submit(move || {
        let program = if let Some(root) = root {
            let root = root.canonicalize()?;
            let program = root.join(&script).canonicalize()?;
            if !program.starts_with(&root) || program == root || !program.is_file() {
                return Err(EngineError::PathEscape(program));
            }
            program
        } else {
            script
        };
        let time = load_local_zone(&env).format_ctime(now);
        vars.insert(OsString::from("TR_TIME_LOCALTIME"), OsString::from(time));
        let invocation = HookInvocation::new(program, &env, &vars);
        mode.run(invocation).map_err(EngineError::from)
    })
    .map(Some)
    .map_err(|error| io::Error::new(io::ErrorKind::WouldBlock, error).into())
}

fn torrent_env(entry: &TorrentEntry, current_dir: &Path) -> BTreeMap<OsString, OsString> {
    let trackers = entry
        .torrent
        .metainfo
        .as_ref()
        .map_or_else(String::new, |meta| {
            meta.announce_list
                .entries()
                .iter()
                .filter_map(|tracker| Url::parse_tracker(&tracker.announce).ok())
                .map(|url| format!("{}:{},", url.host, url.port))
                .collect()
        });
    [
        (
            "TR_APP_VERSION",
            VERSION.split_whitespace().next().unwrap_or(VERSION).into(),
        ),
        (
            "TR_TORRENT_BYTES_DOWNLOADED",
            entry.resume.downloaded.unwrap_or(0).to_string().into(),
        ),
        ("TR_TORRENT_DIR", current_dir.as_os_str().to_owned()),
        ("TR_TORRENT_HASH", entry.torrent.info_hash.to_hex().into()),
        ("TR_TORRENT_ID", entry.torrent.id.0.to_string().into()),
        ("TR_TORRENT_LABELS", entry.resume.labels.join(",").into()),
        (
            "TR_TORRENT_NAME",
            entry.resume.name.as_deref().unwrap_or_default().into(),
        ),
        (
            "TR_TORRENT_PRIORITY",
            entry
                .resume
                .bandwidth_priority
                .unwrap_or(0)
                .to_string()
                .into(),
        ),
        ("TR_TORRENT_TRACKERS", trackers.into()),
    ]
    .into_iter()
    .map(|(name, value)| (OsString::from(name), value))
    .collect()
}
