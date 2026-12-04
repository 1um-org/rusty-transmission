//! Single-owner torrent add/start/stop/remove, resume persistence, and shutdown order.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use tr_codec::InfoHash;
use tr_codec::metainfo::TorrentMetainfo;
use tr_codec::resume::{Style, encode, resume_filename};

use crate::disk::ConfinedDir;
use crate::disk::lock::write_state_atomic;
use crate::error::{EngineError, TorrentError};
use crate::torrent::queue::{
    QueueCandidate, QueueConfig, TorrentQueue, count_queue_free_slots, is_stalled_for_queue,
};
use crate::torrent::state::{
    Activity, TorrentEntry, VerifyState, is_complete, queue_direction, set_state,
};
use crate::torrent::verify::{VerifyQueue, VerifyRequest};
use crate::torrent::{Torrent, TorrentId, TorrentState};

mod resume_io;
mod slots;
pub use resume_io::read_resume_file;
type TResult<T> = Result<T, TorrentError>;
pub struct AddTorrentParams<'a> {
    pub info_hash: InfoHash,
    pub metainfo: Option<TorrentMetainfo>,
    pub resume_bytes: Option<&'a [u8]>,
    pub is_new_torrent: bool,
    pub ctor_paused: Option<bool>,
    pub download_dir: String,
    pub incomplete_dir: Option<String>,
    pub now_unix: i64,
    pub has_local_data_override: Option<bool>,
}
/// Single-owner registry managing all torrent lifecycles, queue order, and verify state.
#[derive(Debug, Default)]
pub struct TorrentLifecycle {
    next_id: u64,
    pub torrents: BTreeMap<TorrentId, TorrentEntry>,
    by_hash: BTreeMap<InfoHash, TorrentId>,
    pub queue: TorrentQueue,
    pub verify: VerifyQueue,
    pub queue_cfg: QueueConfig,
}
impl TorrentLifecycle {
    pub fn new(queue_cfg: QueueConfig) -> Self {
        Self {
            queue_cfg,
            ..Self::default()
        }
    }
    pub fn id_by_hash(&self, hash: &InfoHash) -> Option<TorrentId> {
        self.by_hash.get(hash).copied()
    }
    fn entry_mut(&mut self, id: TorrentId) -> TResult<&mut TorrentEntry> {
        self.torrents.get_mut(&id).ok_or(TorrentError::NotFound)
    }
    pub fn add(&mut self, p: AddTorrentParams<'_>) -> TResult<TorrentId> {
        if self.by_hash.contains_key(&p.info_hash) {
            return Err(TorrentError::Duplicate);
        }
        self.next_id = self.next_id.saturating_add(1);
        let id = TorrentId(self.next_id);
        let tor = match p.metainfo {
            Some(m) => Torrent::from_metainfo(id, m)?,
            None => Torrent::from_magnet(id, p.info_hash),
        };
        let mut e = TorrentEntry::new(tor, p.download_dir, p.incomplete_dir, p.now_unix);
        let mut has_data = p.has_local_data_override;
        if let Some(bytes) = p.resume_bytes {
            e.apply_resume_bytes(bytes, p.is_new_torrent)?;
            if has_data.is_none() && !e.resume.mtimes.is_empty() {
                has_data = Some(e.resume.mtimes.iter().any(|&t| t > 0));
            }
        }
        if e.resume.paused.is_none() {
            e.flags.start_when_stable = !p.ctor_paused.unwrap_or(true);
        }
        if is_complete(&e.torrent) && e.resume.done_date.unwrap_or(0) == 0 {
            e.resume.done_date = Some(p.now_unix);
        }
        let (has_meta, auto) = (e.torrent.has_metadata(), e.flags.start_when_stable);
        if !(auto || p.is_new_torrent && has_meta) {
            e.check_files_disappeared(has_data);
        }
        self.by_hash.insert(e.torrent.info_hash, id);
        self.torrents.insert(id, e);
        self.queue.add(id);
        if p.is_new_torrent && has_meta {
            let _ = self.request_verify(id, p.now_unix)?;
        } else if auto {
            self.start(id, !has_meta, has_data, p.now_unix, false)?;
        }
        Ok(id)
    }
    pub fn start(
        &mut self,
        id: TorrentId,
        bypass: bool,
        has_data: Option<bool>,
        now: i64,
        set_stable: bool,
    ) -> TResult<()> {
        let cfg = self.queue_cfg;
        let full = !bypass && self.start_would_queue(id, now)?;
        let e = self.entry_mut(id)?;
        if set_stable {
            e.flags.start_when_stable = true;
            e.flags.mark_dirty(&mut e.torrent);
        }
        match e.activity(&cfg) {
            Activity::Seed | Activity::Download | Activity::Check | Activity::CheckWait => {
                return Ok(());
            }
            Activity::SeedWait | Activity::DownloadWait if !bypass => return Ok(()),
            Activity::Stopped if full => {
                set_state(&mut e.torrent.state, TorrentState::Queued)?;
                e.flags.set_is_queued(&mut e.torrent, true);
                return Ok(());
            }
            _ => {}
        }
        if e.check_files_disappeared(has_data) {
            return Ok(());
        }
        set_state(&mut e.torrent.state, TorrentState::Running)?;
        e.mark_started(now);
        Ok(())
    }
    pub fn stop(&mut self, id: TorrentId, now: i64, clear: bool) -> TResult<()> {
        self.verify.abort_torrent(id);
        let e = self.entry_mut(id)?;
        if clear {
            e.flags.start_when_stable = false;
            e.flags.mark_dirty(&mut e.torrent);
        }
        e.stop_entry(now)?;
        self.promote_next_verify();
        Ok(())
    }
    pub fn request_verify(&mut self, id: TorrentId, now: i64) -> TResult<u64> {
        if !self.entry_mut(id)?.torrent.has_metadata() {
            return Err(TorrentError::InvalidState("missing metadata".into()));
        }
        self.stop(id, now, false)?;
        let e = self.entry_mut(id)?;
        let req = VerifyRequest {
            torrent_id: id,
            info_hash: e.torrent.info_hash,
            priority: e.resume.bandwidth_priority.unwrap_or(0),
            total_size: e.torrent.blocks.total_size(),
            verify_gen: 0,
        };
        let vgen = self.verify.enqueue(req);
        let active = self.promote_next_verify() == Some(id);
        let e = self.entry_mut(id)?;
        e.torrent.verify_generation = vgen;
        set_state(&mut e.torrent.state, TorrentState::Verifying)?;
        if !active {
            e.flags.verify_state = VerifyState::Queued;
        }
        Ok(vgen)
    }
    pub fn complete_verify(&mut self, id: TorrentId, vgen: u64, now: i64) -> TResult<bool> {
        if !self.verify.finish_if_current(id, vgen) {
            return Ok(false);
        }
        let (cands, cfg) = (self.queue_candidates(now), self.queue_cfg);
        if let Some(e) = self.torrents.get_mut(&id) {
            e.flags.verify_state = VerifyState::None;
            let next = if !e.flags.start_when_stable || e.flags.is_deleting {
                TorrentState::Stopped
            } else if queue_full(&e.torrent, &cfg, &cands) {
                e.flags.set_is_queued(&mut e.torrent, true);
                TorrentState::Queued
            } else {
                TorrentState::Running
            };
            set_state(&mut e.torrent.state, next)?;
            (e.torrent.state == TorrentState::Running).then(|| e.mark_started(now));
        }
        self.promote_next_verify();
        Ok(true)
    }
    fn promote_next_verify(&mut self) -> Option<TorrentId> {
        let next = self.verify.pop_next()?;
        if let Some(e) = self.torrents.get_mut(&next.torrent_id) {
            e.flags.verify_state = VerifyState::Active;
        }
        Some(next.torrent_id)
    }
    pub fn remove(&mut self, id: TorrentId, closing: bool, now: i64) -> TResult<TorrentEntry> {
        self.entry_mut(id)?.flags.is_deleting = true;
        let _ = self.stop(id, now, false);
        if !closing {
            self.queue.remove(id);
        }
        let entry = self.torrents.remove(&id).ok_or(TorrentError::NotFound)?;
        self.by_hash.remove(&entry.torrent.info_hash);
        Ok(entry)
    }
    pub fn save_if_dirty(
        &mut self,
        cfg: &ConfinedDir,
        res: &ConfinedDir,
        style: Style,
    ) -> TResult<usize> {
        let mut saved = 0usize;
        for e in self.torrents.values_mut() {
            saved += usize::from(save_entry(e, res, style)?);
        }
        self.save_queue(cfg)?;
        Ok(saved)
    }
    pub fn shutdown_stop_all(
        &mut self,
        cfg: &ConfinedDir,
        res: &ConfinedDir,
        style: Style,
        now: i64,
    ) -> TResult<Vec<TorrentId>> {
        self.verify.abort_all();
        self.save_queue(cfg)?;
        let mut ids: Vec<_> = self
            .torrents
            .iter()
            .map(|(&i, e)| (Reverse(e.resume.downloaded.unwrap_or(0)), i))
            .collect();
        ids.sort_unstable();
        let mut first_err: Option<TorrentError> = None;
        for &(_, id) in &ids {
            let _ = self.stop(id, now, false);
            let saved = self.entry_mut(id).and_then(|e| save_entry(e, res, style));
            if let Err(err) = saved {
                log::warn!("shutdown: failed to save a torrent: {err}");
                first_err.get_or_insert(err);
            }
        }
        first_err.map_or_else(|| Ok(ids.into_iter().map(|(_, id)| id).collect()), Err)
    }
    /// Demotes running torrents beyond the queue size limits back to `Queued`.
    pub fn demote_excess_queued(&mut self, now: i64) -> Vec<(TorrentId, InfoHash)> {
        let (c, mut out) = (self.queue_cfg, Vec::new());
        let (mut dl, mut sd) = (0usize, 0usize);
        for id in self.queue.ids().to_vec() {
            let Some(e) = self.torrents.get(&id) else {
                continue;
            };
            let (si, sm) = (c.queue_stalled_enabled, c.queue_stalled_minutes);
            if is_stalled_for_queue(e.to_candidate(&c, now).idle_secs, si, sm) {
                continue;
            }
            let (n, on, max) = match e.activity(&c) {
                Activity::Download => (&mut dl, c.download_queue_enabled, c.download_queue_size),
                Activity::Seed => (&mut sd, c.seed_queue_enabled, c.seed_queue_size),
                _ => continue,
            };
            *n += 1;
            if !on || *n <= max || self.stop(id, now, false).is_err() {
                continue;
            }
            if let Some(e) = self.torrents.get_mut(&id)
                && set_state(&mut e.torrent.state, TorrentState::Queued).is_ok()
            {
                e.flags.set_is_queued(&mut e.torrent, true);
                e.flags.start_when_stable = true;
                e.torrent.mark_changed(now);
                out.push((id, e.torrent.info_hash));
            }
        }
        out
    }
    pub fn queue_candidates(&self, now: i64) -> Vec<QueueCandidate> {
        let (t, c) = (&self.torrents, &self.queue_cfg);
        t.values().map(|e| e.to_candidate(c, now)).collect()
    }
    fn save_queue(&mut self, dir: &ConfinedDir) -> Result<bool, EngineError> {
        let names: BTreeMap<_, _> = self
            .torrents
            .iter()
            .map(|(&i, e)| (i, e.store_filename()))
            .collect();
        self.queue
            .save_to_dir(dir, |id| names.get(&id).map(String::as_str))
    }
}
fn queue_full(tor: &Torrent, cfg: &QueueConfig, cands: &[QueueCandidate]) -> bool {
    count_queue_free_slots(queue_direction(is_complete(tor)), cfg, cands) == 0
}
pub fn save_entry(e: &mut TorrentEntry, dir: &ConfinedDir, style: Style) -> TResult<bool> {
    if !e.torrent.dirty && !e.flags.dirty_resume {
        return Ok(false);
    }
    let payload = encode(&e.snapshot_resume(), style);
    write_state_atomic(dir, &resume_filename(&e.torrent.info_hash), &payload, false)?;
    e.flags.clear_dirty(&mut e.torrent);
    Ok(true)
}
