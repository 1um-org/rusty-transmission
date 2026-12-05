//! Monotonic seed-limit enforcement (ratio / idle) in bounded maintenance slices.

use std::ops::Bound::{Excluded, Unbounded};

use super::SessionActor;
use crate::discovery::announcer::AnnounceEvent;
use crate::session::scripts::{self, ScriptEvent};
use crate::session::settings;
use crate::torrent::limits::{SeedLimitState, SessionLimitValues};
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::torrent::{TorrentId, TorrentState};

const SEED_SCAN_PER_CALL: usize = 256;

/// Upstream `torrent.cc:653-658`: a manual start of a limit-finished torrent lifts the ratio limit.
/// Also meant for `cmd_torrent` Start/StartNow so a start right after a restart sticks.
pub(super) fn allow_manual_ratio_restart(
    entry: &mut TorrentEntry,
    defaults: SessionLimitValues,
    ratio: Option<f64>,
    state: SeedLimitState,
) -> bool {
    let restarted = entry.restart_after_ratio_limit(defaults, ratio, state);
    entry.flags.finished_by_limit = false;
    restarted
}

impl SessionActor {
    /// Stops at most one slice of seeding torrents that reached their ratio or idle limit.
    pub(super) fn enforce_seed_limits(&mut self, now_unix: i64) {
        self.announce_dht_page();
        let raw = &self.inbox.config.raw_settings;
        let defaults = SessionLimitValues {
            download_bps: 0,
            upload_bps: 0,
            seed_ratio: raw
                .get("ratio_limit")
                .and_then(tr_codec::json::Value::as_f64)
                .unwrap_or(2.0),
            seed_idle_minutes: u16::try_from(settings::number(raw, "idle_seeding_limit", 30))
                .unwrap_or(u16::MAX),
        };
        let ratio =
            settings::flag(raw, "ratio_limit_enabled", false).then_some(defaults.seed_ratio);
        let idle = settings::flag(raw, "idle_seeding_limit_enabled", false)
            .then_some(defaults.seed_idle_minutes);
        let lower = self.network.local.seed_cursor.map_or(Unbounded, Excluded);
        let slice: Vec<TorrentId> = self
            .inbox
            .state
            .torrents
            .torrents
            .range((lower, Unbounded))
            .take(SEED_SCAN_PER_CALL)
            .map(|(&id, _)| id)
            .collect();
        self.network.local.seed_cursor = (slice.len() == SEED_SCAN_PER_CALL)
            .then(|| slice.last().copied())
            .flatten();
        let mono = self.now_utp();
        for id in slice {
            let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
                continue;
            };
            if !is_complete(&entry.torrent) {
                continue;
            }
            let size = entry.torrent.blocks.total_size();
            let state = entry.seed_limit_state(false, true, size, now_unix, Some(mono));
            if entry.torrent.state != TorrentState::Running {
                let reached = entry.limits(defaults).seed_ratio_progress(ratio, state);
                // Runtime-only marker, re-derived after a restart (stopped at/over the limit).
                entry.flags.finished_by_limit |= reached.is_some_and(|p| p.left == 0);
                continue;
            }
            if entry.flags.finished_by_limit
                && allow_manual_ratio_restart(entry, defaults, ratio, state)
            {
                continue;
            }
            if entry
                .limits(defaults)
                .stop_seed_reason(ratio, idle, state)
                .is_none()
            {
                continue;
            }
            let hash = entry.torrent.info_hash;
            if self.inbox.state.torrents.stop(id, now_unix, true).is_err() {
                continue;
            }
            if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                entry.flags.finished_by_limit = true;
                entry.torrent.mark_changed(now_unix);
            }
            if let Some(entry) = self.inbox.state.torrents.torrents.get(&id)
                && let Some(dns) = &mut self.work.dns
            {
                let (cfg, seams) = (&self.inbox.config, &self.inbox.seams);
                let r = &entry.resume;
                let dir = r.incomplete_dir.as_deref().filter(|d| !d.is_empty());
                let dir = dir.or(r.download_dir.as_deref().filter(|d| !d.is_empty()));
                let dir = dir.map_or(cfg.config_dir.as_path(), std::path::Path::new);
                let ev = ScriptEvent::DoneSeeding;
                if let Err(e) = scripts::submit_hook(dns, cfg, seams, ev, entry, dir) {
                    log::warn!("done-seeding hook: {e}");
                }
            }
            self.network
                .discovery
                .announcer
                .queue_event(hash, AnnounceEvent::Stopped, now_unix);
            self.touch_view();
        }
    }
}
