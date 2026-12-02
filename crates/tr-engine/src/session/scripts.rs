//! Prepare allowlisted torrent hooks and submit them to the shared process pool.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::time::Instant;

use bytes::Bytes;
use tokio::sync::oneshot;
use tr_codec::geometry::BlockInfo;
use tr_codec::url::Url;

use crate::disk::cache::BlockStorage;
use crate::error::EngineError;
use crate::peer::mgr::PeerManager;
use crate::peer::wire::WireOptions;
use crate::seams::{EngineSeams, HookInvocation, VERSION, load_local_zone};
use crate::session::EngineConfig;
use crate::session::init::StartupState;
use crate::session::on_io::on_block_received;
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::session::timers::WebseedState;
use crate::spawner::DnsProcPool;
use crate::torrent::state::TorrentEntry;
use crate::torrent::{TorrentId, TorrentState};

use super::mediators::{WebseedTask, decode_webseed_batch};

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

struct WebseedWrites(Vec<(TorrentId, u32, Bytes)>);

impl BlockStorage for WebseedWrites {
    fn read_torrent_bytes(&mut self, _: u64, _: u64, _: &mut [u8]) -> Result<(), EngineError> {
        Err(io::Error::other("read unsupported").into())
    }

    fn write_torrent_bytes(&mut self, id: u64, off: u64, src: &[u8]) -> Result<(), EngineError> {
        let block =
            u32::try_from(off / u64::from(BlockInfo::BLOCK_SIZE)).map_err(io::Error::other)?;
        self.0
            .push((TorrentId(id), block, Bytes::copy_from_slice(src)));
        Ok(())
    }
}

pub(crate) type WebseedStaged = (TorrentId, Vec<u32>, Vec<(TorrentId, u32, Bytes)>);

pub(crate) fn apply_webseed_blocks(
    task: WebseedTask,
    result: Result<Vec<u8>, EngineError>,
    webseeds: &mut WebseedState,
    book: &mut PeerBook,
    net: (&mut PeerManager, &mut StartupState, bool),
    timing: (WireOptions, i64),
) -> Option<WebseedStaged> {
    let (manager, state, has_layout) = net;
    let (options, now_ms) = timing;
    webseeds.finish_task(&task, result.is_ok(), Instant::now());
    let raw = result.ok()?;
    let blocks = decode_webseed_batch(&raw).ok()?;
    let entry = state.torrents.torrents.get_mut(&task.torrent)?;
    if entry.torrent.state != TorrentState::Running || entry.flags.is_deleting || !has_layout {
        return None;
    }
    let (mut files, mut pieces, mut cancel) = (WebseedWrites(Vec::new()), Vec::new(), Vec::new());
    let before = entry.resume.downloaded.unwrap_or_default();
    for (idx, data) in blocks {
        if entry.torrent.completed_blocks.test(idx as usize) {
            continue;
        }
        if state
            .cache
            .write_block(&mut state.blocks, task.torrent.0, idx, data, &mut files)
            .is_err()
        {
            break;
        }
        if let Ok(ready) = on_block_received(entry, idx) {
            pieces.extend(ready);
            cancel.push(idx);
        }
    }
    let delta = entry
        .resume
        .downloaded
        .unwrap_or_default()
        .saturating_sub(before);
    if delta > 0 {
        entry.torrent.mark_changed(now_ms / 1000);
        state.stats.add_downloaded(delta);
    }
    let mut control = PeerControl {
        manager,
        bandwidth: &mut state.bandwidth,
        pool: &mut state.blocks,
    };
    let now_u64 = now_ms.max(0) as u64;
    for idx in cancel {
        let _ = book.cancel_download_block(&mut control, task.torrent, idx, options, now_u64);
    }
    Some((task.torrent, pieces, files.0))
}
