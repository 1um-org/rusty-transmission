//! Per-torrent typestate transitions, activity derivation, dirty flags, and resume state.

use std::time::Instant;

use tr_codec::bitfield::Bitfield;
use tr_codec::resume::{ResumeData, ResumeShape, decode};

use crate::error::{EngineError, TorrentError};
use crate::torrent::queue::{QueueCandidate, QueueConfig, is_stalled_stat, queue_idle_secs};
use crate::torrent::{Torrent, TorrentState};

mod resume;
#[path = "tamper.rs"]
mod tamper;
mod transitions;

use resume::{elapsed_ms, normalize_resume_defaults, restored_stall_secs, snapshot_entry_resume};

pub use tamper::{
    FileStamp, apply_file_stamps, check_tampered_files, file_backing, record_file_stamp,
    stamp_dir_files,
};
pub use transitions::{
    active_secs, derive_activity, finish_relocate, has_total_bytes, is_complete, is_done,
    queue_direction, set_state,
};

const NO_DATA_MSG: &str = "No data found! Ensure your drives are connected or use \"Set Location\". \
To re-download, use \"Verify Local Data\" and start the torrent afterwards.";

/// Upstream `tr_torrent_activity` enum values (`transmission.h:1434-1442`).
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Stopped = 0,
    CheckWait = 1,
    Check = 2,
    DownloadWait = 3,
    Download = 4,
    SeedWait = 5,
    Seed = 6,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VerifyState {
    #[default]
    None,
    Queued,
    Active,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueDirection {
    Up,
    Down,
}

/// Tri-state privacy classification derived from torrent metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Privacy {
    Unknown,
    Public,
    Private,
}

/// File wanted/priority indices queued for a magnet before metadata arrives.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PendingFileOptions {
    pub wanted: Vec<usize>,
    pub unwanted: Vec<usize>,
    pub priority_low: Vec<usize>,
    pub priority_normal: Vec<usize>,
    pub priority_high: Vec<usize>,
}

/// Control flags paired with a reactor-owned `Torrent` aggregate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TorrentFlags {
    pub start_when_stable: bool,
    pub is_queued: bool,
    pub verify_state: VerifyState,
    pub is_deleting: bool,
    pub dirty_resume: bool,
    pub dirty_metadata: bool,
    pub local_error: Option<String>,
    pub last_active_mono_ms: Option<u64>,
    pub last_active_instant: Option<Instant>,
    pub dnd_epoch: u64,
    pub priority_epoch: u64,
    pub finished_by_limit: bool,
    pub pending_seq_from: Option<u32>,
    pub pending_file_options: Option<PendingFileOptions>,
    pub metadata_failures: u8,
    pub needs_tamper_check: bool,
    pub needs_verify_on_start: bool,
}

impl TorrentFlags {
    pub fn touch_activity_mono(&mut self, now_ms: u64) {
        let refresh = self.last_active_instant.is_none()
            || self
                .last_active_mono_ms
                .is_none_or(|prev| now_ms.saturating_sub(prev) >= 1_000);
        if refresh {
            self.last_active_mono_ms = Some(now_ms);
            self.last_active_instant = Some(Instant::now());
        }
    }
    pub fn bump_dnd(&mut self) {
        self.dnd_epoch = self.dnd_epoch.wrapping_add(1);
    }
    pub fn bump_priority(&mut self) {
        self.priority_epoch = self.priority_epoch.wrapping_add(1);
    }
    /// Queue membership is runtime-only, so toggling it never dirties persisted state.
    pub fn set_is_queued(&mut self, _tor: &mut Torrent, queued: bool) {
        self.is_queued = queued;
    }
    pub fn mark_dirty(&mut self, tor: &mut Torrent) {
        (self.dirty_resume, tor.dirty) = (true, true);
    }
    pub fn clear_dirty(&mut self, tor: &mut Torrent) {
        (self.dirty_resume, self.dirty_metadata, tor.dirty) = (false, false, false);
    }
}

/// Single-owner torrent aggregate combined with control flags and resume metadata.
#[derive(Debug)]
pub struct TorrentEntry {
    pub torrent: Torrent,
    pub flags: TorrentFlags,
    pub resume: ResumeData,
    pub date_started: i64,
    pub file_stamps: Vec<Option<FileStamp>>,
    started_mono: Option<Instant>,
}

impl TorrentEntry {
    pub fn new(torrent: Torrent, dl: String, inc: Option<String>, now: i64) -> Self {
        let r = ResumeData {
            added_date: Some(now),
            incomplete_dir: inc.filter(|p| !p.is_empty()),
            download_dir: (!dl.is_empty()).then_some(dl),
            name: torrent.metainfo.as_ref().map(|m| m.name.clone()),
            ..Default::default()
        };
        Self {
            torrent,
            flags: TorrentFlags::default(),
            resume: r,
            date_started: 0,
            file_stamps: Vec::new(),
            started_mono: None,
        }
    }

    pub fn store_filename(&self) -> String {
        let ext = if self.torrent.has_metadata() {
            "torrent"
        } else {
            "magnet"
        };
        format!("{}.{ext}", self.torrent.info_hash.to_hex())
    }

    pub fn privacy(&self) -> Privacy {
        match self.torrent.metainfo.as_ref() {
            None => Privacy::Unknown,
            Some(m) if m.is_private => Privacy::Private,
            Some(_) => Privacy::Public,
        }
    }

    pub fn activity(&self, cfg: &QueueConfig) -> Activity {
        let done = is_done(self);
        let (dl, sd) = (cfg.download_queue_enabled, cfg.seed_queue_enabled);
        derive_activity(&self.torrent.state, &self.flags, done, dl, sd)
    }

    pub fn snapshot_resume(&self) -> ResumeData {
        snapshot_entry_resume(self)
    }

    pub fn apply_resume_bytes(&mut self, bytes: &[u8], is_new: bool) -> Result<(), EngineError> {
        let t = &self.torrent;
        let files = t.metainfo.as_ref().map_or(&[][..], |m| &m.files);
        let sz: Vec<_> = files.iter().map(|f| f.length).collect();
        let shape = t.has_metadata().then_some(ResumeShape {
            file_sizes: &sz,
            piece_count: t.blocks.piece_count(),
            block_count: t.blocks.block_count(),
        });
        self.apply_resume_data(decode(bytes, shape)?, is_new);
        Ok(())
    }

    pub fn apply_resume_data(&mut self, mut src: ResumeData, is_new: bool) {
        if let Some(paused) = src.paused {
            self.flags.start_when_stable = !paused;
        }
        let t = &mut self.torrent;
        if let Some(blocks) = src.blocks.take() {
            t.completed_blocks = blocks;
            if let Some(pieces) = src.pieces.take() {
                t.checked_pieces = pieces;
            }
        } else {
            t.completed_blocks = Bitfield::new(t.blocks.block_count() as usize);
            t.checked_pieces = Bitfield::new(t.blocks.piece_count() as usize);
        }
        normalize_resume_defaults(&mut src);
        let r = &mut self.resume;
        src.added_date = src.added_date.or(r.added_date);
        src.download_dir = src.download_dir.or_else(|| r.download_dir.take());
        src.incomplete_dir = src.incomplete_dir.filter(|p| !p.is_empty());
        src.name = src.name.or_else(|| r.name.take());
        *r = src;
        (t.dirty, self.flags.dirty_resume) = (is_new, is_new);
    }

    /// `(last_active_ms, now_ms)` on the monotonic clock; anchored on start when never touched.
    pub fn mono_anchor(&self, now_mono_ms: Option<u64>) -> Option<(u64, u64)> {
        let now = now_mono_ms?;
        let last = (self.flags.last_active_mono_ms)
            .or_else(|| self.started_mono.map(|i| now.saturating_sub(elapsed_ms(i))))?;
        Some((last, now))
    }

    pub fn mark_started(&mut self, now: i64) {
        self.flags.set_is_queued(&mut self.torrent, false);
        (self.date_started, self.started_mono) = (now, Some(Instant::now()));
        (
            self.flags.last_active_mono_ms,
            self.flags.last_active_instant,
        ) = (None, None);
        self.flags.local_error = None;
        self.flags.mark_dirty(&mut self.torrent);
    }

    pub fn stop_entry(&mut self, now: i64) -> Result<(), TorrentError> {
        if matches!(self.torrent.state, TorrentState::Running) && self.date_started > 0 {
            let secs = active_secs(now.saturating_sub(self.date_started), self.started_mono);
            let dst = match is_done(self) {
                true => &mut self.resume.seconds_seeding,
                false => &mut self.resume.seconds_downloading,
            };
            *dst = Some(dst.unwrap_or(0).saturating_add(secs));
            self.date_started = 0;
            self.flags.mark_dirty(&mut self.torrent);
        }
        self.started_mono = None;
        self.flags.verify_state = VerifyState::None;
        self.flags.needs_tamper_check = false;
        self.flags.set_is_queued(&mut self.torrent, false);
        if !matches!(self.torrent.state, TorrentState::Stopped) {
            set_state(&mut self.torrent.state, TorrentState::Stopped)?;
        }
        Ok(())
    }

    pub fn check_files_disappeared(&mut self, has_data: Option<bool>) -> bool {
        let gone = has_total_bytes(&self.torrent) > 0 && has_data == Some(false);
        if gone {
            self.flags.local_error = Some(NO_DATA_MSG.into());
        }
        gone
    }

    /// `tr_stat.isStalled`, on the same idle clock as the queue.
    pub fn is_stalled(&self, cfg: &QueueConfig, now: i64) -> bool {
        is_stalled_stat(
            self.to_candidate(cfg, now).idle_secs,
            cfg.queue_stalled_enabled,
            cfg.queue_stalled_minutes,
        )
    }

    pub fn to_candidate(&self, cfg: &QueueConfig, now: i64) -> QueueCandidate {
        let (done, activity) = (is_done(self), self.activity(cfg));
        let act_dt = self.resume.activity_date.unwrap_or(0);
        // Without a recorded rx/tx touch, a started entry idles monotonically from its start.
        let mono = self
            .flags
            .last_active_instant
            .or(self.started_mono)
            .map(|i| (0, elapsed_ms(i)));
        let idle_secs = restored_stall_secs(self, activity, cfg)
            .or_else(|| queue_idle_secs(activity, self.date_started, act_dt, now, mono));
        let (id, is_queued) = (self.torrent.id, self.flags.is_queued);
        QueueCandidate {
            id,
            activity,
            is_queued,
            is_done: done,
            idle_secs,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::TorrentFlags;

    #[test]
    fn touch_activity_mono_refreshes_instant_under_subsecond_activity() {
        let mut flags = TorrentFlags::default();
        flags.touch_activity_mono(1_000);
        let first = flags.last_active_instant;
        assert_eq!(flags.last_active_mono_ms, Some(1_000));
        assert!(first.is_some());
        // Rapid sub-second touches must not advance the anchor and starve refreshes.
        flags.touch_activity_mono(1_400);
        flags.touch_activity_mono(1_800);
        assert_eq!(flags.last_active_mono_ms, Some(1_000));
        assert_eq!(flags.last_active_instant, first);
        std::thread::sleep(Duration::from_millis(2));
        flags.touch_activity_mono(2_200);
        assert_eq!(flags.last_active_mono_ms, Some(2_200));
        assert!(flags.last_active_instant > first);
    }
}
