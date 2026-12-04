//! Download/seed queue ordering, `queue.json` persistence, and stall thresholds.

use std::collections::{BTreeMap, BTreeSet};

use tr_codec::json::state_files::{encode_queue_json, parse_queue_json};

use crate::disk::ConfinedDir;
use crate::disk::lock::write_state_atomic;
use crate::error::EngineError;
use crate::torrent::TorrentId;
use crate::torrent::state::{Activity, QueueDirection, queue_direction};

mod stall;

pub use stall::{
    count_queue_free_slots, idle_seconds, idle_seconds_mono, is_stalled_for_queue, is_stalled_stat,
    queue_idle_secs,
};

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

/// Reactor-owned ordered queue of torrent IDs with an `O(log N)` position index.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TorrentQueue {
    order: Vec<TorrentId>,
    index: BTreeMap<TorrentId, usize>,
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
        if let Some(&pos) = self.index.get(&id) {
            return pos;
        }
        let pos = self.order.len();
        self.order.push(id);
        self.index.insert(id, pos);
        self.dirty = true;
        pos
    }

    pub fn remove(&mut self, id: TorrentId) -> bool {
        let Some(pos) = self.index.remove(&id) else {
            return false;
        };
        self.order.remove(pos);
        self.reindex(pos, self.order.len());
        self.dirty = true;
        true
    }

    pub fn get_pos(&self, id: TorrentId) -> usize {
        self.index.get(&id).copied().unwrap_or(MAX_QUEUE_POSITION)
    }

    fn reindex(&mut self, lo: usize, hi_excl: usize) {
        for i in lo..hi_excl {
            if let Some(&id) = self.order.get(i) {
                self.index.insert(id, i);
            }
        }
    }

    pub fn set_pos(&mut self, id: TorrentId, new_pos: usize) -> Vec<TorrentId> {
        let Some(&old) = self.index.get(&id) else {
            return Vec::new();
        };
        let new = new_pos.min(self.order.len().saturating_sub(1));
        if old == new {
            return Vec::new();
        }
        let (lo, hi) = (old.min(new), old.max(new));
        let Some(slice) = self.order.get_mut(lo..=hi) else {
            return Vec::new();
        };
        if old < new {
            slice.rotate_left(1);
        } else {
            slice.rotate_right(1);
        }
        let changed = slice.to_vec();
        self.reindex(lo, hi.saturating_add(1));
        self.dirty = true;
        changed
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

    /// Batch edge move in `O(N + K log K)`; picked ids keep their relative order.
    fn move_edge(&mut self, ids: &[TorrentId], to_top: bool) -> Vec<TorrentId> {
        let picked: Vec<TorrentId> = self
            .sorted_positions(ids, false)
            .map(|(_, id)| id)
            .collect();
        if picked.is_empty() {
            return Vec::new();
        }
        let set: BTreeSet<TorrentId> = picked.iter().copied().collect();
        let rest = self.order.iter().copied().filter(|id| !set.contains(id));
        let new: Vec<TorrentId> = if to_top {
            picked.iter().copied().chain(rest).collect()
        } else {
            rest.chain(picked.iter().copied()).collect()
        };
        let changed: Vec<TorrentId> = new
            .iter()
            .enumerate()
            .filter(|&(i, id)| self.index.get(id) != Some(&i))
            .map(|(_, &id)| id)
            .collect();
        if !changed.is_empty() {
            self.order = new;
            self.reindex(0, self.order.len());
            self.dirty = true;
        }
        changed
    }

    fn move_step(&mut self, ids: &[TorrentId], up: bool) -> Vec<TorrentId> {
        let Some(edge) = self.order.len().checked_sub(1) else {
            return Vec::new();
        };
        let items: Vec<_> = self.sorted_positions(ids, !up).collect();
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
                changed.extend(self.set_pos(id, target));
                blocked = Some(target);
            }
        }
        let mut seen = BTreeSet::new();
        changed.retain(|id| seen.insert(*id));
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

    /// `O(Q log N)` selection of the next queued torrents in queue order.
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

    /// Known ids by position (deduplicated), ascending or descending.
    fn sorted_positions(
        &self,
        ids: &[TorrentId],
        desc: bool,
    ) -> impl Iterator<Item = (usize, TorrentId)> {
        let by_pos: BTreeMap<usize, TorrentId> = ids
            .iter()
            .filter_map(|&id| Some((*self.index.get(&id)?, id)))
            .collect();
        let mut out: Vec<_> = by_pos.into_iter().collect();
        if desc {
            out.reverse();
        }
        out.into_iter()
    }
}

#[cfg(test)]
mod tests;
