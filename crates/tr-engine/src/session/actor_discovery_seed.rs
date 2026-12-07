//! Monotonic seed-limit enforcement (ratio / idle) in bounded maintenance slices.

use std::ops::Bound::{Excluded, Unbounded};

use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
use tr_codec::url::Url;

use super::SessionActor;
use crate::discovery::announcer::{AnnounceEvent, TrackerRunState};
use crate::session::cmd_torrent::cmd_torrent_storage::{
    allow_manual_ratio_restart, seed_limit_args,
};
use crate::session::scripts::{self, ScriptEvent};
use crate::torrent::state::{TorrentEntry, has_total_bytes, is_done};
use crate::torrent::{TorrentId, TorrentState};

const SEED_SCAN_PER_CALL: usize = 256;

impl SessionActor {
    /// Stops at most one slice of seeding torrents that reached their ratio or idle limit.
    pub(in crate::session) fn enforce_seed_limits(&mut self, now_unix: i64) {
        self.announce_dht_page();
        let (defaults, ratio, idle) = seed_limit_args(&self.inbox.config.raw_settings);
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
            if !is_done(entry) {
                continue;
            }
            let size = if entry.resume.dnd.iter().any(|&d| d) {
                has_total_bytes(&entry.torrent)
            } else {
                entry.torrent.blocks.total_size()
            };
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

    /// Dynamically overlays `default_trackers` onto public torrents with metadata.
    pub(in crate::session) fn sync_default_trackers(&mut self, now_unix: i64) {
        let raw = &self.inbox.config.raw_settings;
        let state = &self.inbox.state;
        let ann = &mut self.network.discovery.announcer;
        for entry in state.torrents.torrents.values() {
            if entry.flags.is_deleting {
                continue;
            }
            let hash = entry.torrent.info_hash;
            let desired = effective_trackers(entry, state.magnets.get(&hash), raw);
            let mut valid: Vec<(usize, &str)> = desired
                .entries()
                .iter()
                .filter(|e| Url::parse_tracker(&e.announce).is_ok())
                .map(|e| (e.tier as usize, e.announce.as_str()))
                .collect();
            let stats = ann.tracker_stats(hash);
            let mut current: Vec<(usize, &str)> = stats
                .iter()
                .map(|s| (s.tier, s.announce_url.as_str()))
                .collect();
            valid.sort_unstable();
            current.sort_unstable();
            if valid == current {
                continue;
            }
            let active_entry = entry.torrent.state == TorrentState::Running;
            if !active_entry
                && stats
                    .iter()
                    .any(|s| matches!(s.state, TrackerRunState::Active | TrackerRunState::Queued))
            {
                continue;
            }
            let running = ann.is_running(hash) || active_entry;
            ann.register(hash, &desired, now_unix);
            if running {
                ann.queue_event(hash, AnnounceEvent::Started, now_unix);
            }
        }
    }
}

/// Effective tracker list for `entry`: torrent trackers plus `default_trackers` ONLY when
/// metadata is present and `is_private == false` (never for magnets or private torrents).
pub(in crate::session) fn effective_trackers(
    entry: &TorrentEntry,
    magnet: Option<&MagnetMetainfo>,
    raw: &Value,
) -> AnnounceList {
    let mut list = entry
        .torrent
        .metainfo
        .as_ref()
        .map(|m| &m.announce_list)
        .or_else(|| magnet.map(|m| &m.announce_list))
        .cloned()
        .unwrap_or_default();
    if entry
        .torrent
        .metainfo
        .as_ref()
        .is_some_and(|m| !m.is_private)
    {
        crate::session::settings::merge_default_trackers(raw, &mut list, false);
    }
    list
}
