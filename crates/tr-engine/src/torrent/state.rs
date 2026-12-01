//! Per-torrent typestate transitions, activity derivation, dirty flags, and resume state.

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;
use tr_codec::resume::{ResumeData, ResumeShape, decode};

use crate::disk::MoveJournal;
use crate::error::{EngineError, TorrentError};
use crate::torrent::queue::{QueueCandidate, QueueConfig, idle_seconds};
use crate::torrent::{Torrent, TorrentState};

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
}

impl TorrentFlags {
    pub fn set_is_queued(&mut self, tor: &mut Torrent, queued: bool) {
        if self.is_queued != queued {
            self.is_queued = queued;
            self.mark_dirty(tor);
        }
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
}

impl TorrentEntry {
    pub fn new(torrent: Torrent, dl: String, inc: Option<String>, now: i64) -> Self {
        let mut r = ResumeData {
            added_date: Some(now),
            incomplete_dir: inc,
            ..Default::default()
        };
        r.download_dir = (!dl.is_empty()).then_some(dl);
        r.name = torrent.metainfo.as_ref().map(|m| m.name.clone());
        Self {
            torrent,
            flags: TorrentFlags::default(),
            resume: r,
            date_started: 0,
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

    pub fn activity(&self, cfg: &QueueConfig) -> Activity {
        let done = is_complete(&self.torrent);
        let (dl, sd) = (cfg.download_queue_enabled, cfg.seed_queue_enabled);
        derive_activity(&self.torrent.state, &self.flags, done, dl, sd)
    }

    pub fn snapshot_resume(&self) -> ResumeData {
        let (mut out, t) = (self.resume.clone(), &self.torrent);
        out.paused = Some(!self.flags.start_when_stable);
        out.pieces = (!t.checked_pieces.is_empty()).then(|| t.checked_pieces.clone());
        out.blocks = (!t.completed_blocks.is_empty()).then(|| t.completed_blocks.clone());
        out
    }

    pub fn apply_resume_bytes(&mut self, bytes: &[u8], is_new: bool) -> Result<(), EngineError> {
        let t = &self.torrent;
        let sz: Vec<_> = t
            .metainfo
            .as_ref()
            .map_or(Vec::new(), |m| m.files.iter().map(|f| f.length).collect());
        let shape = t.has_metadata().then_some(ResumeShape {
            file_sizes: &sz,
            piece_count: t.blocks.piece_count(),
            block_count: t.blocks.block_count(),
        });
        let mut src = decode(bytes, shape)?;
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
        let r = &mut self.resume;
        src.added_date = src.added_date.or(r.added_date);
        src.download_dir = src.download_dir.or_else(|| r.download_dir.take());
        src.incomplete_dir = src.incomplete_dir.or_else(|| r.incomplete_dir.take());
        src.name = src.name.or_else(|| r.name.take());
        *r = src;
        (t.dirty, self.flags.dirty_resume) = (is_new, is_new);
        Ok(())
    }

    pub fn mark_started(&mut self, now: i64) {
        self.flags.set_is_queued(&mut self.torrent, false);
        self.date_started = now;
        self.flags.local_error = None;
        self.flags.mark_dirty(&mut self.torrent);
    }

    pub fn stop_entry(&mut self, now: i64) -> Result<(), TorrentError> {
        if matches!(self.torrent.state, TorrentState::Running) && self.date_started > 0 {
            let secs = now.saturating_sub(self.date_started).max(0) as u64;
            let dst = match is_complete(&self.torrent) {
                true => &mut self.resume.seconds_seeding,
                false => &mut self.resume.seconds_downloading,
            };
            *dst = Some(dst.unwrap_or(0).saturating_add(secs));
            self.date_started = 0;
            self.flags.mark_dirty(&mut self.torrent);
        }
        self.flags.verify_state = VerifyState::None;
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

    pub fn to_candidate(&self, cfg: &QueueConfig, now: i64) -> QueueCandidate {
        let (is_done, activity) = (is_complete(&self.torrent), self.activity(cfg));
        let act_dt = self.resume.activity_date.unwrap_or(0);
        let idle_secs = idle_seconds(activity, self.date_started, act_dt, now);
        QueueCandidate {
            id: self.torrent.id,
            activity,
            is_queued: self.flags.is_queued,
            is_done,
            idle_secs,
        }
    }
}

pub fn set_state(s: &mut TorrentState, next: TorrentState) -> Result<(), TorrentError> {
    use TorrentState::{Queued, Relocating, Running, Stopped, Verifying};
    let ok = matches!(
        (&*s, &next),
        (Stopped | Queued, Running | Verifying | Relocating(_))
            | (Stopped, Queued)
            | (Queued, Stopped)
            | (Verifying, Stopped | Queued | Running)
            | (Running, Stopped | Verifying | Relocating(_))
            | (Relocating(_), Stopped)
    );
    if !ok {
        return Err(bad_transition("transition", s));
    }
    *s = next;
    Ok(())
}

pub fn finish_relocate(s: &mut TorrentState, resume: bool) -> Result<MoveJournal, TorrentError> {
    let prev = std::mem::replace(s, TorrentState::Stopped);
    if let TorrentState::Relocating(j) = prev {
        if resume {
            *s = TorrentState::Running;
        }
        Ok(j)
    } else {
        *s = prev;
        Err(bad_transition("finish_relocate", s))
    }
}

fn bad_transition(act: &str, s: &TorrentState) -> TorrentError {
    let name = match s {
        TorrentState::Stopped => "Stopped",
        TorrentState::Queued => "Queued",
        TorrentState::Verifying => "Verifying",
        TorrentState::Running => "Running",
        TorrentState::Relocating(_) => "Relocating",
    };
    TorrentError::InvalidState(format!("cannot {act} from {name}"))
}

pub fn derive_activity(
    s: &TorrentState,
    f: &TorrentFlags,
    d: bool,
    dl: bool,
    sd: bool,
) -> Activity {
    if f.verify_state == VerifyState::Active {
        return Activity::Check;
    }
    if f.verify_state == VerifyState::Queued {
        return Activity::CheckWait;
    }
    if matches!(s, TorrentState::Verifying) {
        return Activity::Check;
    }
    let (act, wait) = match d {
        true => (Activity::Seed, Activity::SeedWait),
        false => (Activity::Download, Activity::DownloadWait),
    };
    if matches!(s, TorrentState::Running) {
        return act;
    }
    if (f.is_queued || matches!(s, TorrentState::Queued)) && ((d && sd) || (!d && dl)) {
        return wait;
    }
    Activity::Stopped
}

pub const fn queue_direction(is_done: bool) -> QueueDirection {
    match is_done {
        true => QueueDirection::Up,
        false => QueueDirection::Down,
    }
}

pub fn is_complete(t: &Torrent) -> bool {
    t.has_metadata() && (t.blocks.block_count() == 0 || t.completed_blocks.has_all())
}

pub fn has_total_bytes(t: &Torrent) -> u64 {
    let (n, b) = (t.blocks.block_count(), &t.completed_blocks);
    if !t.blocks.is_initialized() || n == 0 || b.has_none() {
        return 0;
    }
    if b.has_all() {
        return t.blocks.total_size();
    }
    let last = n.saturating_sub(1);
    let has_last = b.test(last as usize);
    let full = b.count().saturating_sub(usize::from(has_last)) as u64;
    let tail = u64::from(has_last) * u64::from(t.blocks.block_size_at(last));
    full.saturating_mul(u64::from(BlockInfo::BLOCK_SIZE))
        .saturating_add(tail)
}
