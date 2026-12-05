#![forbid(unsafe_code)]

//! Synchronous torrent command updates on the session's owned state.

use std::collections::BTreeSet;
use std::io::{self, Read};
use std::path::Path;

use nix::fcntl::OFlag;
use tr_codec::json::Value;
use tr_codec::{CodecError, InfoHash};

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::prealloc::disk_space;
use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::{EngineError, TorrentError};
use crate::seams::EngineSeams;
use crate::session::init::StartupState;
use crate::session::mediators::DiscoveryMediator;
use crate::spawner::DnsProcPool;
use crate::torrent::{TorrentId, TorrentState};
use crate::view::{RECENTLY_ACTIVE_SECONDS, TorrentGetId, TorrentGetIds};

use super::{EngineConfig, EngineEvent, TorrentAction};

#[path = "cmd_torrent_add.rs"]
mod cmd_torrent_add;
#[path = "cmd_torrent_add_split.rs"]
mod cmd_torrent_add_split;
#[path = "cmd_torrent_move.rs"]
mod cmd_torrent_move;
#[path = "cmd_torrent_set.rs"]
pub(in crate::session) mod cmd_torrent_set;
#[path = "cmd_torrent_source.rs"]
mod cmd_torrent_source;
#[path = "cmd_torrent_storage.rs"]
pub(in crate::session) mod cmd_torrent_storage;
#[path = "cmd_torrent_storage_job.rs"]
mod cmd_torrent_storage_job;
#[path = "cmd_torrent_trackers.rs"]
mod cmd_torrent_trackers;

pub(super) use cmd_torrent_add::{AddPlan, PreparedAdd};
pub(super) use cmd_torrent_move::{
    CompleteMove, DiskWorker, MoveResult, MoveTicket, WireDiskItem, WireDiskJob,
};
pub(super) use cmd_torrent_source::{AddRequest, AddSource, prepare_add};
pub(super) use cmd_torrent_storage::{TorrentDiskCancel, TorrentDiskCommit, TorrentDiskPlan};

pub(super) struct TorrentCommands<'a> {
    pub state: &'a mut StartupState,
    pub config: &'a EngineConfig,
    pub seams: &'a EngineSeams,
    pub discovery: &'a mut DiscoveryMediator,
    pub dns: Option<&'a mut DnsProcPool>,
    pub torrent_jobs: &'a BTreeSet<TorrentId>,
}

pub(super) struct TorrentReply {
    pub result: Value,
    pub events: Vec<EngineEvent>,
    pub error: Option<EngineError>,
}

impl TorrentReply {
    fn with_error(mut self, error: Option<EngineError>) -> Self {
        self.error = error;
        self
    }

    fn changed(ids: Vec<TorrentId>) -> Self {
        let events = ids
            .into_iter()
            .filter_map(rpc_id)
            .map(EngineEvent::TorrentChanged)
            .collect();
        Self {
            result: object([]),
            error: None,
            events,
        }
    }
}

pub(super) fn free_space(config: &EngineConfig, path: &Path) -> Result<Value, EngineError> {
    validate_storage(config, path)?;
    let dir = ConfinedDir::open_root(path, config.profile)?;
    let space = disk_space(&dir)?;
    Ok(object([
        ("path", Value::from(path.to_string_lossy().into_owned())),
        ("size_bytes", Value::from(space.available_bytes)),
        ("total_size", Value::from(space.total_bytes)),
    ]))
}

impl TorrentCommands<'_> {
    pub fn action(
        &mut self,
        ids: &TorrentGetIds,
        action: TorrentAction,
    ) -> Result<TorrentReply, EngineError> {
        let now = self.seams.clock.now_unix();
        let selected = select_ids(self.state, ids, now);
        if action == TorrentAction::Verify {
            self.ensure_idle(&selected)?;
        }
        self.ensure_not_relocating(&selected)?;
        self.lift_ratio_limits(&selected, action, now);
        let queue = &mut self.state.torrents.queue;
        let moved = match action {
            TorrentAction::MoveTop => Some(queue.move_top(&selected)),
            TorrentAction::MoveUp => Some(queue.move_up(&selected)),
            TorrentAction::MoveDown => Some(queue.move_down(&selected)),
            TorrentAction::MoveBottom => Some(queue.move_bottom(&selected)),
            _ => None,
        };
        if let Some(changed) = moved {
            for id in &changed {
                if let Some(entry) = self.state.torrents.torrents.get_mut(id) {
                    entry.mark_edited(now);
                }
            }
            return Ok(TorrentReply::changed(changed));
        }

        let (mut changed, lifecycle) = (Vec::new(), &mut self.state.torrents);
        for id in selected {
            let Some(entry) = lifecycle.torrents.get(&id) else {
                continue;
            };
            let hash = entry.torrent.info_hash;
            let was_running = entry.torrent.state == TorrentState::Running;
            let idle_backed = matches!(
                entry.torrent.state,
                TorrentState::Stopped | TorrentState::Queued
            ) && entry.torrent.completed_blocks.count() > 0;
            match action {
                TorrentAction::Start | TorrentAction::StartNow => lifecycle
                    .start(id, action == TorrentAction::StartNow, None, now, true)
                    .map_err(command_error)?,
                TorrentAction::Stop => lifecycle.stop(id, now, true).map_err(command_error)?,
                TorrentAction::Verify if entry.torrent.has_metadata() => {
                    lifecycle.request_verify(id, now).map_err(command_error)?;
                }
                TorrentAction::Reannounce
                    if was_running && self.discovery.announcer.manual_announce(hash, now) => {}
                _ => continue,
            }
            if let Some(entry) = lifecycle.torrents.get_mut(&id) {
                entry.torrent.mark_changed(now);
                let running = entry.torrent.state == TorrentState::Running;
                if idle_backed && running {
                    entry.flags.needs_tamper_check = true;
                }
                let announce = match (was_running, running) {
                    (false, true) => Some(AnnounceEvent::Started),
                    (true, false) => Some(AnnounceEvent::Stopped),
                    _ => None,
                };
                if let Some(announce) = announce {
                    self.discovery.announcer.queue_event(hash, announce, now);
                }
            }
            changed.push(id);
        }
        for (qid, qhash) in lifecycle.promote_queued(now) {
            if let Some(e) = lifecycle.torrents.get_mut(&qid)
                && e.torrent.completed_blocks.count() > 0
            {
                e.flags.needs_tamper_check = true;
            }
            self.discovery
                .announcer
                .queue_event(qhash, AnnounceEvent::Started, now);
            changed.push(qid);
        }
        Ok(TorrentReply::changed(changed))
    }
}

pub(super) fn select_ids(
    state: &StartupState,
    selector: &TorrentGetIds,
    now: i64,
) -> Vec<TorrentId> {
    let lifecycle = &state.torrents;
    let cutoff = now.saturating_sub(RECENTLY_ACTIVE_SECONDS);
    let recent = || {
        lifecycle
            .torrents
            .iter()
            .filter(|(_, entry)| entry.torrent.date_changed() > cutoff)
            .map(|(id, _)| *id)
    };
    let mut selected = Vec::new();
    match selector {
        TorrentGetIds::All => selected.extend(lifecycle.torrents.keys().copied()),
        TorrentGetIds::RecentlyActive => selected.extend(recent()),
        TorrentGetIds::Selected(ids) => {
            for id in ids {
                match id {
                    TorrentGetId::RecentlyActive => selected.extend(recent()),
                    TorrentGetId::Id(id) => {
                        let id = TorrentId(u64::from(*id));
                        if lifecycle.torrents.contains_key(&id) {
                            selected.push(id);
                        }
                    }
                    TorrentGetId::Hash(hash) => selected.extend(lifecycle.id_by_hash(hash)),
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    selected.retain(|id| seen.insert(*id));
    selected
}

pub(super) fn parse_ids(value: Option<&Value>) -> TorrentGetIds {
    let Some(value) = value else {
        return TorrentGetIds::All;
    };
    if value.as_str() == Some("recently_active") {
        return TorrentGetIds::RecentlyActive;
    }
    let keys = value
        .as_array()
        .map_or_else(|| std::slice::from_ref(value), Vec::as_slice);
    TorrentGetIds::Selected(keys.iter().filter_map(parse_id).collect())
}

fn parse_id(value: &Value) -> Option<TorrentGetId> {
    if let Some(text) = value.as_str() {
        return if text == "recently_active" {
            Some(TorrentGetId::RecentlyActive)
        } else {
            InfoHash::from_hex(text).ok().map(TorrentGetId::Hash)
        };
    }
    u32::try_from(value.as_u64()?).ok().map(TorrentGetId::Id)
}

fn rpc_id(id: TorrentId) -> Option<u32> {
    u32::try_from(id.0).ok()
}

pub(super) fn command_error(error: TorrentError) -> EngineError {
    match error {
        TorrentError::Storage(error) => error,
        error => io::Error::new(io::ErrorKind::InvalidInput, error).into(),
    }
}

fn invalid(message: impl Into<String>) -> EngineError {
    command_error(TorrentError::InvalidArgument(message.into()))
}

fn validate_storage(config: &EngineConfig, path: &Path) -> Result<(), EngineError> {
    if config.profile.is_strict() {
        config.roots.validate(path)?;
    }
    if !path.is_absolute() {
        return Err(invalid("path is not absolute"));
    }
    Ok(())
}

pub(super) const MAX_METAINFO_BYTES: usize = tr_codec::wire::MAX_METADATA_SIZE;

pub(super) fn read_metainfo_path(
    config: &EngineConfig,
    path: &Path,
) -> Result<Vec<u8>, EngineError> {
    let (root, relative) = if config.profile.is_strict() {
        let validated = config.roots.validate(path)?;
        let root = validated.root().to_path_buf();
        let relative = path
            .strip_prefix(&root)
            .map_err(|_| EngineError::PathEscape(path.into()))?;
        (root, relative)
    } else {
        let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
            return Err(invalid("missing torrent file path"));
        };
        (parent.to_path_buf(), Path::new(name))
    };
    let dir = ConfinedDir::open_root(root, config.profile)?;
    let (file, _) = dir.open_file(
        relative,
        FileOpenOptions::new(OFlag::O_RDONLY, 0),
        config.profile,
    )?;
    let mut bytes = Vec::new();
    file.take(MAX_METAINFO_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_METAINFO_BYTES {
        return Err(CodecError::TooLarge {
            max: MAX_METAINFO_BYTES,
        }
        .into());
    }
    Ok(bytes)
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}
