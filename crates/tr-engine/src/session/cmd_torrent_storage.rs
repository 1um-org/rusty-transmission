#![forbid(unsafe_code)]

use tr_codec::json::Value;

use crate::error::{EngineError, TorrentError};
use crate::session::{EngineHandleError, settings};
use crate::torrent::limits::{SeedLimitState, SessionLimitValues};
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::torrent::{TorrentId, TorrentState};

use super::{
    EngineEvent, TorrentAction, TorrentCommands, TorrentReply, command_error, invalid, object,
    parse_ids, rpc_id, select_ids, validate_storage,
};

use super::cmd_torrent_storage_job::{RemovalDirs, RemovalWork, rename_data, snapshot};

pub(in crate::session) fn seed_limit_args(
    raw: &Value,
) -> (SessionLimitValues, Option<f64>, Option<u16>) {
    let seed_ratio = raw.get("ratio_limit").and_then(Value::as_f64);
    let defaults = SessionLimitValues {
        download_bps: 0,
        upload_bps: 0,
        seed_ratio: seed_ratio.unwrap_or(2.0),
        seed_idle_minutes: u16::try_from(settings::number(raw, "idle_seeding_limit", 30))
            .unwrap_or(u16::MAX),
    };
    let ratio = settings::flag(raw, "ratio_limit_enabled", false).then_some(defaults.seed_ratio);
    let idle = settings::flag(raw, "idle_seeding_limit_enabled", false)
        .then_some(defaults.seed_idle_minutes);
    (defaults, ratio, idle)
}

/// Upstream `torrent.cc:653-658`: a manual start of a limit-finished torrent lifts the ratio limit.
pub(in crate::session) fn allow_manual_ratio_restart(
    entry: &mut TorrentEntry,
    defaults: SessionLimitValues,
    ratio: Option<f64>,
    state: SeedLimitState,
) -> bool {
    let restarted = entry.restart_after_ratio_limit(defaults, ratio, state);
    entry.flags.finished_by_limit = false;
    restarted
}

pub(in crate::session) type TorrentDiskCommit =
    Box<dyn FnOnce(&mut TorrentCommands<'_>) -> Result<TorrentReply, EngineError> + Send>;
pub(in crate::session) type TorrentDiskCancel = Box<dyn FnOnce(&mut TorrentCommands<'_>) + Send>;
type TorrentDiskJob = Box<dyn FnOnce() -> TorrentDiskCommit + Send>;

pub(in crate::session) struct TorrentDiskPlan {
    pub ids: Vec<TorrentId>,
    pub job: TorrentDiskJob,
    pub cancel: Option<TorrentDiskCancel>,
    /// Running torrents whose Stopped announce the actor sends before the commit drops their tiers.
    pub stopping: Vec<tr_codec::InfoHash>,
}

fn busy() -> EngineError {
    std::io::Error::new(std::io::ErrorKind::WouldBlock, EngineHandleError::Busy).into()
}

impl TorrentCommands<'_> {
    pub(super) fn lift_ratio_limits(&mut self, ids: &[TorrentId], action: TorrentAction, now: i64) {
        let (defaults, ratio, _) = seed_limit_args(&self.config.raw_settings);
        for id in ids
            .iter()
            .filter(|_| matches!(action, TorrentAction::Start | TorrentAction::StartNow))
        {
            if let Some(e) = self.state.torrents.torrents.get_mut(id)
                && is_complete(&e.torrent)
            {
                let state =
                    e.seed_limit_state(false, true, e.torrent.blocks.total_size(), now, None);
                allow_manual_ratio_restart(e, defaults, ratio, state);
            }
        }
    }

    pub(super) fn ensure_idle(&self, ids: &[TorrentId]) -> Result<(), EngineError> {
        let jobs = ids.iter().any(|id| self.torrent_jobs.contains(id));
        if jobs {
            Err(busy())
        } else {
            self.ensure_not_relocating(ids)
        }
    }

    pub(super) fn ensure_not_relocating(&self, ids: &[TorrentId]) -> Result<(), EngineError> {
        let relocating = ids.iter().any(|id| {
            self.state
                .torrents
                .torrents
                .get(id)
                .is_some_and(|entry| matches!(entry.torrent.state, TorrentState::Relocating(_)))
        });
        if relocating { Err(busy()) } else { Ok(()) }
    }

    pub(in crate::session) fn prepare_location(
        &self,
        args: &Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let target = super::cmd_torrent_move::location(args)?.to_owned();
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_idle(&ids)?;
        let selected = ids.clone();
        let config = self.config.clone();
        let job = Box::new(move || -> TorrentDiskCommit {
            let validated = validate_storage(&config, &target);
            Box::new(move |commands| {
                validated?;
                let path = target.to_str().ok_or_else(|| invalid("invalid location"))?;
                for id in &selected {
                    if let Some(entry) = commands.state.torrents.torrents.get_mut(id) {
                        entry.resume.download_dir = Some(path.to_owned());
                        entry.resume.incomplete_dir = None;
                        entry.resume.done_date = None;
                        entry.resume.mtimes.clear();
                        entry.torrent.checked_pieces.set_has_none();
                        entry.torrent.completed_blocks.set_has_none();
                        entry.mark_edited(now);
                    }
                    // Re-verify against the new path instead of seeding zeroes.
                    let _ = commands.state.torrents.request_verify(*id, now);
                }
                Ok(TorrentReply::changed(selected))
            })
        });
        Ok(TorrentDiskPlan {
            ids,
            job,
            cancel: None,
            stopping: Vec::new(),
        })
    }

    pub(in crate::session) fn prepare_rename(
        &mut self,
        args: &Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_idle(&ids)?;
        let [id] = ids.as_slice() else {
            return Err(invalid("torrent_rename_path requires one torrent"));
        };
        let id = *id;
        let old = args
            .get("path")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("missing path"))?
            .to_owned();
        let new = args
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("missing name"))?
            .to_owned();
        let entry = self
            .state
            .torrents
            .torrents
            .get(&id)
            .ok_or_else(|| command_error(TorrentError::NotFound))?;
        let mut entry = snapshot(entry);
        let config = self.config.clone();
        let job = Box::new(move || -> TorrentDiskCommit {
            let result = rename_data(&mut entry, &config, &old, &new, now);
            Box::new(move |commands| {
                let active = commands
                    .state
                    .torrents
                    .torrents
                    .get_mut(&id)
                    .ok_or_else(|| command_error(TorrentError::NotFound))?;
                active.torrent.mark_changed(now);
                if let Err(error) = result {
                    return Ok(TorrentReply::changed(vec![id]).with_error(Some(error)));
                }
                active.resume.filenames = entry.resume.filenames;
                active.resume.name = entry.resume.name;
                active.mark_edited(now);
                let mut reply = TorrentReply::changed(vec![id]);
                reply.result = object([
                    ("id", rpc_id(id).map_or(Value::Null, Value::from)),
                    ("path", Value::from(old)),
                    ("name", Value::from(new)),
                ]);
                Ok(reply)
            })
        });
        Ok(TorrentDiskPlan {
            ids,
            job,
            cancel: None,
            stopping: Vec::new(),
        })
    }

    pub(in crate::session) fn prepare_remove(
        &mut self,
        args: &Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_idle(&ids)?;
        let delete = args
            .get("delete_local_data")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let config = self.config.clone();
        let dirs = RemovalDirs {
            torrents: self.state.dirs.torrents.try_clone()?,
            resume: self.state.dirs.resume.try_clone()?,
        };
        let mut work = Vec::with_capacity(ids.len());
        for id in &ids {
            let Some(entry) = self.state.torrents.torrents.get(id) else {
                continue;
            };
            work.push(RemovalWork {
                snapshot: snapshot(entry),
                blocks: Vec::new(),
            });
        }
        let stopping = ids
            .iter()
            .filter_map(|id| self.state.torrents.torrents.get(id))
            .filter(|e| e.torrent.state == TorrentState::Running)
            .map(|e| e.torrent.info_hash)
            .collect();
        let mut restore = Vec::new();
        for item in &mut work {
            let id = item.snapshot.torrent.id.0;
            item.blocks = self.state.cache.take_torrent_blocks(id);
            if !item.blocks.is_empty() {
                restore.push((id, item.blocks.clone()));
            }
        }
        let cancel = Box::new(move |commands: &mut TorrentCommands<'_>| {
            for (id, blocks) in restore {
                commands
                    .state
                    .cache
                    .restore_torrent_blocks(id, blocks, &mut commands.state.blocks);
            }
        });
        let job = Box::new(move || -> TorrentDiskCommit {
            let completed: Vec<_> = work
                .into_iter()
                .map(|item| {
                    let result = item.run(&config, &dirs, delete);
                    (item.snapshot.torrent.id, result, item.blocks)
                })
                .collect();
            Box::new(move |commands| {
                let mut events = Vec::new();
                let mut first_error = None;
                for (id, result, blocks) in completed {
                    if let Err(error) = result {
                        commands.state.cache.restore_torrent_blocks(
                            id.0,
                            blocks,
                            &mut commands.state.blocks,
                        );
                        first_error.get_or_insert(error);
                        continue;
                    }
                    for (_, block) in blocks {
                        commands.state.blocks.reclaim(block);
                    }
                    let entry = commands
                        .state
                        .torrents
                        .remove(id, false, now)
                        .map_err(command_error)?;
                    let hash = entry.torrent.info_hash;
                    commands.state.magnets.remove(&hash);
                    commands.state.bandwidth.remove_torrent(id.into());
                    commands.discovery.announcer.remove(hash);
                    if let Some(id) = rpc_id(id) {
                        events.push(EngineEvent::TorrentRemoved(id));
                    }
                }
                Ok(TorrentReply {
                    result: object([]),
                    events,
                    error: first_error,
                })
            })
        });
        Ok(TorrentDiskPlan {
            ids,
            job,
            cancel: Some(cancel),
            stopping,
        })
    }
}
