#![forbid(unsafe_code)]

use tr_codec::json::Value;

use crate::torrent::limits::{SeedLimitState, SessionLimitValues};
use crate::torrent::state::{TorrentEntry, VerifyState, is_done};
use crate::torrent::{TorrentId, TorrentState};
use crate::{
    error::EngineError,
    session::{EngineHandleError, settings},
};

use super::cmd_torrent_move::location as move_location;
use super::cmd_torrent_storage_job::{RemovalDirs, RemovalWork, rename_data, snapshot};
use super::{
    EngineEvent, TorrentAction, TorrentCommands, TorrentReply, command_error, invalid, object,
    parse_ids, rpc_id, select_ids, validate_storage,
};

#[path = "cmd_torrent_location.rs"]
mod location;

use location::{RemoveBackup, clear_progress, restore_removed_entry};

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
    pub drain_pending: bool,
    pub disconnect: bool,
}

fn busy() -> EngineError {
    std::io::Error::new(std::io::ErrorKind::WouldBlock, EngineHandleError::Busy).into()
}

fn plain_plan(ids: Vec<TorrentId>, job: TorrentDiskJob) -> Result<TorrentDiskPlan, EngineError> {
    Ok(TorrentDiskPlan {
        ids,
        job,
        cancel: None,
        stopping: Vec::new(),
        drain_pending: false,
        disconnect: false,
    })
}

impl TorrentCommands<'_> {
    pub(super) fn lift_ratio_limits(&mut self, ids: &[TorrentId], action: TorrentAction, now: i64) {
        if !matches!(action, TorrentAction::Start | TorrentAction::StartNow) {
            return;
        }
        let (defaults, ratio, _) = seed_limit_args(&self.config.raw_settings);
        for id in ids {
            if let Some(e) = self.state.torrents.torrents.get_mut(id)
                && is_done(e)
            {
                let state =
                    e.seed_limit_state(false, true, e.torrent.blocks.total_size(), now, None);
                allow_manual_ratio_restart(e, defaults, ratio, state);
            }
        }
    }

    pub(super) fn ensure_idle(&self, ids: &[TorrentId]) -> Result<(), EngineError> {
        self.ensure_not_busy(ids)?;
        let verifying = ids.iter().any(|id| {
            self.state.torrents.torrents.get(id).is_some_and(|e| {
                e.torrent.state == TorrentState::Verifying
                    || e.flags.verify_state != VerifyState::None
            })
        });
        if verifying { Err(busy()) } else { Ok(()) }
    }

    pub(super) fn ensure_not_busy(&self, ids: &[TorrentId]) -> Result<(), EngineError> {
        if ids.iter().any(|id| self.torrent_jobs.contains(id)) {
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

    pub(super) fn filter_action_targets(
        &self,
        ids: &crate::view::TorrentGetIds,
        selected: &mut Vec<TorrentId>,
        action: TorrentAction,
    ) -> Result<(), EngineError> {
        if action == TorrentAction::Verify {
            self.ensure_idle(selected)?;
        }
        let skip_reloc = matches!(
            action,
            TorrentAction::Start
                | TorrentAction::StartNow
                | TorrentAction::Stop
                | TorrentAction::Reannounce
        ) && (selected.len() > 1
            || !matches!(ids, crate::view::TorrentGetIds::Selected(_)));
        if skip_reloc {
            selected.retain(|id| {
                !self
                    .state
                    .torrents
                    .torrents
                    .get(id)
                    .is_some_and(|e| matches!(e.torrent.state, TorrentState::Relocating(_)))
            });
            Ok(())
        } else {
            self.ensure_not_relocating(selected)
        }
    }

    pub(in crate::session) fn prepare_remove(
        &mut self,
        args: &Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_not_busy(&ids)?;
        let delete = args
            .get("delete_local_data")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let config = self.config.clone();
        let dirs = RemovalDirs {
            torrents: self.state.dirs.torrents.try_clone()?,
            resume: self.state.dirs.resume.try_clone()?,
        };
        let (mut work, mut stopping, mut restore) =
            (Vec::with_capacity(ids.len()), Vec::new(), Vec::new());
        for &id in &ids {
            let Some(entry) = self.state.torrents.torrents.get(&id) else {
                continue;
            };
            let hash = entry.torrent.info_hash;
            let prev_state = entry.torrent.state.clone();
            let prev_stable = entry.flags.start_when_stable;
            if prev_state == TorrentState::Running {
                stopping.push(hash);
            }
            let snap = snapshot(entry);
            let blocks = self.state.cache.take_torrent_blocks(id.0);
            let was_preserved = !self.state.preserve_resume.insert(hash);
            if let Some(entry) = self.state.torrents.torrents.get_mut(&id) {
                entry.flags.is_deleting = true;
            }
            let _ = self.state.torrents.stop(id, now, false);
            let backup = RemoveBackup {
                id,
                hash,
                prev_state,
                prev_stable,
                was_preserved,
            };
            restore.push((backup.clone(), blocks.clone()));
            work.push((
                backup,
                RemovalWork {
                    snapshot: snap,
                    blocks,
                },
            ));
        }
        let cancel = Box::new(move |c: &mut TorrentCommands<'_>| {
            for (backup, blocks) in restore {
                restore_removed_entry(c, &backup, blocks, now);
            }
        });
        let job = Box::new(move || -> TorrentDiskCommit {
            let completed: Vec<_> = work
                .into_iter()
                .map(|(backup, item)| {
                    let result = item.run(&config, &dirs, delete);
                    (backup, result, item.blocks)
                })
                .collect();
            Box::new(move |commands| {
                let mut events = Vec::new();
                let mut first_error = None;
                for (backup, result, blocks) in completed {
                    if let Err(error) = result {
                        if delete {
                            fail_deleted_entry(commands, &backup, blocks, &error, now);
                        } else {
                            restore_removed_entry(commands, &backup, blocks, now);
                        }
                        if let Some(id) = rpc_id(backup.id) {
                            events.push(EngineEvent::TorrentChanged(id));
                        }
                        first_error.get_or_insert(error);
                        continue;
                    }
                    let st = &mut commands.state;
                    for (_, block) in blocks {
                        st.blocks.reclaim(block);
                    }
                    let entry = st
                        .torrents
                        .remove(backup.id, false, now)
                        .map_err(command_error)?;
                    let hash = entry.torrent.info_hash;
                    st.preserve_resume.remove(&hash);
                    st.magnets.remove(&hash);
                    st.bandwidth.remove_torrent(backup.id.into());
                    commands.discovery.announcer.remove(hash);
                    if let Some(id) = rpc_id(backup.id) {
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
            drain_pending: true,
            disconnect: true,
        })
    }
}

fn fail_deleted_entry(
    commands: &mut TorrentCommands<'_>,
    backup: &RemoveBackup,
    blocks: Vec<(u32, bytes::Bytes)>,
    error: &EngineError,
    now: i64,
) {
    let st = &mut commands.state;
    for (_, block) in blocks {
        st.blocks.reclaim(block);
    }
    if !backup.was_preserved {
        st.preserve_resume.remove(&backup.hash);
    }
    if let Some(entry) = st.torrents.torrents.get_mut(&backup.id) {
        (entry.flags.is_deleting, entry.flags.local_error) = (false, Some(error.to_string()));
        clear_progress(entry, now);
    }
}
