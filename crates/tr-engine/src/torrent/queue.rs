//! Download/seed queue ordering, `queue.json` persistence, and stall thresholds.

use std::cmp::Reverse;

use tr_codec::json::state_files::{encode_queue_json, parse_queue_json};

use crate::disk::ConfinedDir;
use crate::disk::lock::write_state_atomic;
use crate::error::EngineError;
use crate::torrent::TorrentId;
use crate::torrent::state::{Activity, QueueDirection, queue_direction};

pub const MAX_QUEUE_POSITION: usize = usize::MAX;
pub const QUEUE_FILENAME: &str = "queue.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueConfig {
    pub download_queue_enabled: bool,
    pub download_queue_size: usize,
    pub seed_queue_enabled: bool,
    pub seed_queue_size: usize,
    pub queue_stalled_enabled: bool,
    pub queue_stalled_minutes: u64,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            download_queue_enabled: true,
            download_queue_size: 5,
            seed_queue_enabled: false,
            seed_queue_size: 10,
            queue_stalled_enabled: true,
            queue_stalled_minutes: 30,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueueCandidate {
    pub id: TorrentId,
    pub activity: Activity,
    pub is_queued: bool,
    pub is_done: bool,
    pub idle_secs: Option<i64>,
}

/// Reactor-owned ordered queue of torrent IDs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TorrentQueue {
    order: Vec<TorrentId>,
    dirty: bool,
}

impl TorrentQueue {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    pub fn ids(&self) -> &[TorrentId] {
        &self.order
    }

    pub fn add(&mut self, id: TorrentId) -> usize {
        if let Some(pos) = self.order.iter().position(|&x| x == id) {
            return pos;
        }
        let pos = self.order.len();
        self.order.push(id);
        self.dirty = true;
        pos
    }

    pub fn remove(&mut self, id: TorrentId) -> bool {
        let Some(pos) = self.order.iter().position(|&x| x == id) else {
            return false;
        };
        self.order.remove(pos);
        self.dirty = true;
        true
    }

    pub fn get_pos(&self, id: TorrentId) -> usize {
        self.order
            .iter()
            .position(|&x| x == id)
            .unwrap_or(MAX_QUEUE_POSITION)
    }

    pub fn set_pos(&mut self, id: TorrentId, new_pos: usize) -> Vec<TorrentId> {
        let Some(old) = self.order.iter().position(|&x| x == id) else {
            return Vec::new();
        };
        let new = new_pos.min(self.order.len().saturating_sub(1));
        if old == new {
            return Vec::new();
        }
        let Some(slice) = self.order.get_mut(old.min(new)..=old.max(new)) else {
            return Vec::new();
        };
        if old < new {
            slice.rotate_left(1);
        } else {
            slice.rotate_right(1);
        }
        self.dirty = true;
        slice.to_vec()
    }

    pub fn move_top(&mut self, ids: &[TorrentId]) -> Vec<TorrentId> {
        self.move_edge(ids, true)
    }
    pub fn move_bottom(&mut self, ids: &[TorrentId]) -> Vec<TorrentId> {
        self.move_edge(ids, false)
    }
    pub fn move_up(&mut self, ids: &[TorrentId]) -> Vec<TorrentId> {
        self.move_step(ids, true)
    }
    pub fn move_down(&mut self, ids: &[TorrentId]) -> Vec<TorrentId> {
        self.move_step(ids, false)
    }

    fn move_edge(&mut self, ids: &[TorrentId], to_top: bool) -> Vec<TorrentId> {
        let items = self.sorted_positions(ids, to_top);
        let target = if to_top { 0 } else { MAX_QUEUE_POSITION };
        let mut changed = Vec::new();
        for (_, id) in items {
            push_unique(&mut changed, self.set_pos(id, target));
        }
        changed
    }

    fn move_step(&mut self, ids: &[TorrentId], up: bool) -> Vec<TorrentId> {
        let Some(edge) = self.order.len().checked_sub(1) else {
            return Vec::new();
        };
        let items = self.sorted_positions(ids, !up);
        let (mut changed, mut blocked) = (Vec::new(), None);
        for (pos, id) in items {
            let at_edge = if up { pos == 0 } else { pos >= edge };
            let target = if up {
                pos.saturating_sub(1)
            } else {
                pos.saturating_add(1)
            };
            if at_edge || blocked == Some(target) {
                blocked = Some(pos);
            } else {
                push_unique(&mut changed, self.set_pos(id, target));
                blocked = Some(target);
            }
        }
        changed
    }

    pub fn to_json_string<'a>(
        &self,
        mut name_for: impl FnMut(TorrentId) -> Option<&'a str>,
    ) -> Result<String, EngineError> {
        let names: Vec<String> = self
            .order
            .iter()
            .filter_map(|&id| name_for(id).filter(|s| !s.is_empty()))
            .map(str::to_owned)
            .collect();
        Ok(encode_queue_json(&names)?)
    }

    pub fn save_to_dir<'a>(
        &mut self,
        dir: &ConfinedDir,
        name_for: impl FnMut(TorrentId) -> Option<&'a str>,
    ) -> Result<bool, EngineError> {
        if !self.dirty {
            return Ok(false);
        }
        let encoded = self.to_json_string(name_for)?;
        write_state_atomic(dir, QUEUE_FILENAME, encoded.as_bytes(), false)?;
        self.dirty = false;
        Ok(true)
    }

    pub fn from_json_bytes(bytes: &[u8]) -> Vec<String> {
        parse_queue_json(bytes).unwrap_or_default()
    }

    pub fn next_queued_torrents(
        &self,
        dir: QueueDirection,
        cfg: &QueueConfig,
        torrents: &[QueueCandidate],
    ) -> Vec<TorrentId> {
        let wanted = count_queue_free_slots(dir, cfg, torrents);
        if wanted == 0 {
            return Vec::new();
        }
        let mut queued: Vec<_> = torrents
            .iter()
            .filter(|t| {
                t.is_queued
                    && queue_direction(t.is_done) == dir
                    && !matches!(t.activity, Activity::Check | Activity::CheckWait)
            })
            .map(|t| (self.get_pos(t.id), t.id))
            .collect();
        queued.sort_unstable();
        queued.into_iter().take(wanted).map(|(_, id)| id).collect()
    }

    fn sorted_positions(&self, ids: &[TorrentId], desc: bool) -> Vec<(usize, TorrentId)> {
        let mut out = Vec::new();
        for &id in ids {
            let pos = self.get_pos(id);
            if pos != MAX_QUEUE_POSITION && !out.iter().any(|&(_, seen)| seen == id) {
                out.push((pos, id));
            }
        }
        if desc {
            out.sort_unstable_by_key(|&(p, _)| Reverse(p));
        } else {
            out.sort_unstable_by_key(|&(p, _)| p);
        }
        out
    }
}

fn push_unique(dst: &mut Vec<TorrentId>, items: Vec<TorrentId>) {
    for id in items {
        if !dst.contains(&id) {
            dst.push(id);
        }
    }
}

/// Queue slot counting uses `>=` (`session.cc:688-693`).
pub fn is_stalled_for_queue(idle_secs: Option<i64>, enabled: bool, minutes: u64) -> bool {
    let limit = minutes.saturating_mul(60);
    enabled && idle_secs.is_some_and(|s| s >= 0 && (s as u64) >= limit)
}

/// `tr_stat.isStalled` uses strict `>` (`torrent.cc:1279-1282`).
pub fn is_stalled_stat(idle_secs: Option<i64>, enabled: bool, minutes: u64) -> bool {
    let limit = minutes.saturating_mul(60);
    enabled && idle_secs.is_some_and(|s| s >= 0 && (s as u64) > limit)
}

pub fn idle_seconds(act: Activity, started: i64, active: i64, now: i64) -> Option<i64> {
    if !matches!(act, Activity::Download | Activity::Seed) {
        return None;
    }
    let last = started.max(active);
    (last > 0).then(|| now.saturating_sub(last).max(0))
}

pub fn count_queue_free_slots(
    dir: QueueDirection,
    cfg: &QueueConfig,
    torrents: &[QueueCandidate],
) -> usize {
    let (enabled, max_slots, target) = match dir {
        QueueDirection::Up => (cfg.seed_queue_enabled, cfg.seed_queue_size, Activity::Seed),
        QueueDirection::Down => (
            cfg.download_queue_enabled,
            cfg.download_queue_size,
            Activity::Download,
        ),
    };
    if !enabled {
        return usize::MAX;
    }
    let active = torrents
        .iter()
        .filter(|t| {
            t.activity == target
                && !is_stalled_for_queue(
                    t.idle_secs,
                    cfg.queue_stalled_enabled,
                    cfg.queue_stalled_minutes,
                )
        })
        .count();
    max_slots.saturating_sub(active)
}
