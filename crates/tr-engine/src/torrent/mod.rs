pub mod completion;
pub mod lifecycle;
pub mod limits;
pub mod magnet_dl;
pub mod peers_stats;
pub mod queue;
pub mod state;
pub mod storage_loc;
pub mod verify;

#[cfg(test)]
mod torrent_core_tests;
#[cfg(test)]
mod torrent_tests;

use tr_codec::InfoHash;
use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::TorrentMetainfo;

use crate::bandwidth::TorrentKey;
use crate::disk::MoveJournal;
use crate::error::TorrentError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TorrentId(pub u64);

impl From<TorrentId> for TorrentKey {
    fn from(id: TorrentId) -> Self {
        Self(id.0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TorrentState {
    #[default]
    Stopped,
    Queued,
    Verifying,
    Running,
    Relocating(MoveJournal),
}

/// Reactor-owned torrent state. File layout and bitfields are sized from metainfo.
#[derive(Debug)]
pub struct Torrent {
    pub id: TorrentId,
    pub info_hash: InfoHash,
    pub metainfo: Option<TorrentMetainfo>,
    pub state: TorrentState,
    pub blocks: BlockInfo,
    pub file_pieces: Option<FilePieceMap>,
    pub completed_blocks: Bitfield,
    pub checked_pieces: Bitfield,
    pub verify_generation: u64,
    pub dirty: bool,
    date_edited: i64,
    date_changed: i64,
}

impl Torrent {
    pub fn from_magnet(id: TorrentId, info_hash: InfoHash) -> Self {
        Self {
            id,
            info_hash,
            metainfo: None,
            state: TorrentState::Stopped,
            blocks: BlockInfo::default(),
            file_pieces: None,
            completed_blocks: Bitfield::default(),
            checked_pieces: Bitfield::default(),
            verify_generation: 0,
            dirty: true,
            date_edited: 0,
            date_changed: 0,
        }
    }

    pub fn from_metainfo(id: TorrentId, metainfo: TorrentMetainfo) -> Result<Self, TorrentError> {
        let info_hash = metainfo
            .info_hash
            .ok_or_else(|| TorrentError::InvalidMetadata("missing v1 info hash".into()))?;
        let mut torrent = Self::from_magnet(id, info_hash);
        torrent.apply_metainfo(metainfo)?;
        Ok(torrent)
    }

    /// Install verified metadata while preserving the torrent's identity and activity.
    pub fn apply_metainfo(&mut self, metainfo: TorrentMetainfo) -> Result<(), TorrentError> {
        if metainfo.info_hash != Some(self.info_hash) {
            return Err(TorrentError::InvalidMetadata("info hash mismatch".into()));
        }
        let invalid =
            |error: tr_codec::CodecError| TorrentError::InvalidMetadata(error.to_string());
        let blocks = BlockInfo::new(metainfo.total_size, metainfo.piece_size).map_err(invalid)?;
        let lengths: Vec<_> = metainfo.files.iter().map(|file| file.length).collect();
        let pieces = FilePieceMap::from_file_sizes(&blocks, &lengths).map_err(invalid)?;
        self.blocks = blocks;
        self.file_pieces = Some(pieces);
        self.completed_blocks = Bitfield::new(blocks.block_count() as usize);
        self.checked_pieces = Bitfield::new(blocks.piece_count() as usize);
        self.metainfo = Some(metainfo);
        self.dirty = true;
        Ok(())
    }

    pub const fn date_edited(&self) -> i64 {
        self.date_edited
    }

    pub const fn date_changed(&self) -> i64 {
        self.date_changed
    }

    pub fn mark_changed(&mut self, now: i64) {
        self.date_changed = self.date_changed.max(now);
    }

    pub fn has_metadata(&self) -> bool {
        self.metainfo.is_some()
    }

    /// Returns `(metainfo_bytes, buffer_bytes)` estimating live allocations for this torrent.
    pub fn memory_gauges(&self) -> (u64, u64) {
        let metainfo_bytes = self.metainfo.as_ref().map_or(0, |m| {
            let pieces = m.pieces.len().saturating_mul(20);
            let strings = m.name.len() + m.comment.len() + m.creator.len() + m.source.len();
            let files: usize = m
                .files
                .iter()
                .map(|f| std::mem::size_of::<tr_codec::metainfo::TorrentFile>() + f.path.len())
                .sum();
            let trackers: usize = m
                .announce_list
                .entries()
                .iter()
                .map(|a| {
                    std::mem::size_of::<tr_codec::metainfo::AnnounceEntry>()
                        + a.announce.len()
                        + a.scrape.as_ref().map_or(0, String::len)
                })
                .sum();
            let webseeds: usize = m
                .webseeds
                .iter()
                .map(|w| std::mem::size_of::<String>() + w.len())
                .sum();
            let file_map = self.file_pieces.as_ref().map_or(0, |fp| {
                fp.file_count().saturating_mul(
                    std::mem::size_of::<tr_codec::geometry::Span<u64>>()
                        + std::mem::size_of::<tr_codec::geometry::Span<u32>>(),
                )
            });
            u64::try_from(
                pieces
                    .saturating_add(strings)
                    .saturating_add(files)
                    .saturating_add(trackers)
                    .saturating_add(webseeds)
                    .saturating_add(file_map),
            )
            .unwrap_or(u64::MAX)
        });
        let bitsets = self
            .completed_blocks
            .raw_slice()
            .map_or(0, <[u8]>::len)
            .saturating_add(self.checked_pieces.raw_slice().map_or(0, <[u8]>::len));
        let relocate = match &self.state {
            TorrentState::Relocating(j) => {
                let files_mem: usize = j
                    .files
                    .iter()
                    .map(|f| {
                        std::mem::size_of::<crate::disk::MoveFileEntry>()
                            + f.source.as_os_str().len()
                            + f.destination.as_os_str().len()
                    })
                    .sum();
                j.source_root
                    .as_os_str()
                    .len()
                    .saturating_add(j.destination_root.as_os_str().len())
                    .saturating_add(files_mem)
            }
            _ => 0,
        };
        let buffer_bytes = u64::try_from(bitsets.saturating_add(relocate)).unwrap_or(u64::MAX);
        (metainfo_bytes, buffer_bytes)
    }
}

impl state::TorrentEntry {
    pub fn mark_edited(&mut self, now: i64) {
        self.torrent.date_edited = self.torrent.date_edited.max(now);
        self.torrent.mark_changed(now);
        self.flags.mark_dirty(&mut self.torrent);
    }

    pub fn limits(&self, defaults: limits::SessionLimitValues) -> limits::TorrentLimits {
        limits::TorrentLimits::from_resume(&self.resume, defaults)
    }

    pub fn update_limits(&mut self, limits: limits::TorrentLimits) -> bool {
        let changed = limits.update_resume(&mut self.resume);
        if changed {
            self.flags.mark_dirty(&mut self.torrent);
        }
        changed
    }

    pub fn seed_limit_state(
        &self,
        stopping: bool,
        done: bool,
        size_when_done: u64,
        now_unix: i64,
        now_mono_ms: Option<u64>,
    ) -> limits::SeedLimitState {
        let running = self.torrent.state == TorrentState::Running;
        let activity = match (running, done) {
            (true, true) => state::Activity::Seed,
            (true, false) => state::Activity::Download,
            (false, _) => state::Activity::Stopped,
        };
        let idle = queue::queue_idle_secs(
            activity,
            self.date_started,
            self.resume.activity_date.unwrap_or(0),
            now_unix,
            self.mono_anchor(now_mono_ms),
        );
        let idle_seconds = idle.and_then(|seconds| u64::try_from(seconds).ok());
        limits::SeedLimitState {
            running,
            stopping,
            done,
            uploaded_ever: self.resume.uploaded.unwrap_or(0),
            size_when_done,
            idle_seconds,
        }
    }

    pub fn restart_after_ratio_limit(
        &mut self,
        defaults: limits::SessionLimitValues,
        global_ratio: Option<f64>,
        state: limits::SeedLimitState,
    ) -> bool {
        let mut torrent_limits = self.limits(defaults);
        if !torrent_limits.allow_manual_restart(global_ratio, state) {
            return false;
        }
        self.update_limits(torrent_limits)
    }
}

impl lifecycle::TorrentLifecycle {
    pub fn promote_queued(&mut self, now: i64) -> Vec<(TorrentId, InfoHash)> {
        if !self
            .torrents
            .values()
            .any(|e| e.torrent.state == TorrentState::Queued)
        {
            return Vec::new();
        }
        let (cfg, mut active_down, mut active_up) = (self.queue_cfg, 0usize, 0usize);
        let (mut down_q, mut up_q) = (Vec::new(), Vec::new());
        for e in self.torrents.values() {
            if e.torrent.state == TorrentState::Running {
                let c = e.to_candidate(&cfg, now);
                if !queue::is_stalled_for_queue(
                    c.idle_secs,
                    cfg.queue_stalled_enabled,
                    cfg.queue_stalled_minutes,
                ) {
                    match c.activity {
                        state::Activity::Download => active_down += 1,
                        state::Activity::Seed => active_up += 1,
                        _ => {}
                    }
                }
            } else if e.torrent.state == TorrentState::Queued
                && e.flags.is_queued
                && e.flags.verify_state == state::VerifyState::None
            {
                let item = (self.queue.get_pos(e.torrent.id), e.torrent.id);
                if state::is_done(e) {
                    up_q.push(item);
                } else {
                    down_q.push(item);
                }
            }
        }
        if down_q.is_empty() && up_q.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (en, max, act, mut queued) in [
            (
                cfg.download_queue_enabled,
                cfg.download_queue_size,
                active_down,
                down_q,
            ),
            (cfg.seed_queue_enabled, cfg.seed_queue_size, active_up, up_q),
        ] {
            let wanted = if en {
                max.saturating_sub(act)
            } else {
                usize::MAX
            };
            if wanted == 0 || queued.is_empty() {
                continue;
            }
            queued.sort_unstable();
            for (_, id) in queued.into_iter().take(wanted) {
                if let Some(e) = self.torrents.get_mut(&id)
                    && e.torrent.state == TorrentState::Queued
                    && state::set_state(&mut e.torrent.state, TorrentState::Running).is_ok()
                {
                    e.mark_started(now);
                    e.torrent.mark_changed(now);
                    out.push((id, e.torrent.info_hash));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tr_codec::metainfo::{AnnounceList, TorrentFile};

    #[test]
    fn memory_gauges_reflect_metainfo_and_bitfield_allocations() -> Result<(), TorrentError> {
        let hash = InfoHash::from_bytes([0x11; 20]);
        let mut torrent = Torrent::from_magnet(TorrentId(1), hash);
        assert_eq!(torrent.memory_gauges(), (0, 0));

        let meta = TorrentMetainfo {
            info_hash: Some(hash),
            name: "sample".into(),
            piece_size: 32_768,
            piece_count: 16,
            pieces: vec![[0x22; 20]; 16],
            total_size: 16 * 32_768,
            files: vec![TorrentFile {
                path: "dir/file.bin".into(),
                length: 16 * 32_768,
                begin_piece: 0,
                end_piece: 16,
                is_pad: false,
            }],
            announce_list: AnnounceList::from_tiers(&[vec![
                "https://tracker.example/announce".into(),
            ]]),
            webseeds: vec!["https://seed.example/file.bin".into()],
            ..TorrentMetainfo::default()
        };
        torrent.apply_metainfo(meta)?;
        let (meta_bytes, buf_bytes) = torrent.memory_gauges();
        assert!(meta_bytes > 16 * 20);
        assert_eq!(buf_bytes, 0);

        // Partial bitfields allocate their backing byte slices.
        torrent.completed_blocks.set(0, true);
        torrent.checked_pieces.set(0, true);
        let (_, partial_buf) = torrent.memory_gauges();
        assert_eq!(
            partial_buf,
            u64::try_from(32usize.div_ceil(8) + 16usize.div_ceil(8)).unwrap_or(0)
        );

        // Converting to has-all frees bitfield buffers.
        torrent.completed_blocks.set_has_all();
        torrent.checked_pieces.set_has_all();
        assert_eq!(torrent.memory_gauges().1, 0);
        Ok(())
    }
}
