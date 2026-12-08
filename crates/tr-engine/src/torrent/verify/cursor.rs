//! Incremental SHA-1 verify cursor reading `1..=4 MiB` spans through a reusable FD cache.

use std::collections::BTreeSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nix::fcntl::OFlag;
use tr_codec::crypto::Sha1Hasher;
use tr_codec::geometry::{BlockInfo, FilePieceMap};

use super::{VERIFY_SPAN_SIZE, VerifyThrottle};
use crate::disk::cache::is_pad_path;
use crate::disk::inout::read_at_all;
use crate::disk::open_files::{OpenFileRequest, OpenFiles};
use crate::disk::prealloc::Preallocation;
use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::seams::{ClockMode, PrivacyProfile};
use crate::torrent::TorrentId;

/// Largest single read span (`4 MiB`).
pub const MAX_VERIFY_SPAN: usize = 4 * 1024 * 1024;

#[derive(Debug)]
pub struct VerifyTarget {
    pub torrent_id: TorrentId,
    pub verify_gen: u64,
    pub root: ConfinedDir,
    pub profile: PrivacyProfile,
    pub file_paths: Vec<PathBuf>,
    pub blocks: BlockInfo,
    pub file_pieces: FilePieceMap,
    pub piece_hashes: Vec<[u8; 20]>,
}

impl VerifyTarget {
    /// True when every wanted zero-byte file already exists on disk.
    pub fn all_wanted_empty_exist(&self, wanted: impl Fn(usize) -> bool) -> bool {
        self.file_paths
            .iter()
            .enumerate()
            .all(|(idx, path)| !self.is_missing_wanted_empty(idx, path, false, &wanted))
    }

    pub fn missing_wanted_empty_pieces(&self, wanted: impl Fn(usize) -> bool) -> BTreeSet<u32> {
        self.missing_wanted_empty_pieces_inner(false, &wanted)
    }

    /// Like `missing_wanted_empty_pieces`, skipping physical disk opens when `skip_physical`.
    pub fn missing_wanted_empty_pieces_checked(
        &self,
        skip_physical: bool,
        wanted: impl Fn(usize) -> bool,
    ) -> BTreeSet<u32> {
        self.missing_wanted_empty_pieces_inner(skip_physical, &wanted)
    }

    fn missing_wanted_empty_pieces_inner(
        &self,
        skip_physical: bool,
        wanted: &dyn Fn(usize) -> bool,
    ) -> BTreeSet<u32> {
        let mut bad = BTreeSet::new();
        for (idx, path) in self.file_paths.iter().enumerate() {
            if self.is_missing_wanted_empty(idx, path, skip_physical, wanted)
                && let Some(span) = self.file_pieces.piece_span_for_file(idx)
            {
                bad.extend(span.begin..span.end);
            }
        }
        bad
    }

    fn is_missing_wanted_empty(
        &self,
        idx: usize,
        path: &Path,
        skip_physical: bool,
        wanted: &dyn Fn(usize) -> bool,
    ) -> bool {
        if is_pad_path(path) || !wanted(idx) {
            return false;
        }
        let empty = self
            .file_pieces
            .byte_span_for_file(idx)
            .is_some_and(|s| s.begin == s.end);
        let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
        empty
            && (skip_physical
                || !matches!(
                    self.root.open_file(path, opts, self.profile),
                    Ok((file, _)) if file.metadata().ok().map(|m| m.len()) == Some(0)
                ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyStep {
    Chunk(u32),
    Piece(u32, bool, bool),
    Finished,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifyRunOutcome {
    pub pieces_checked: u32,
    pub pieces_passed: u32,
    pub aborted: bool,
}

#[derive(Clone, Default)]
pub struct VerifyCursor {
    piece: u32,
    piece_pos: u32,
    global_offset: u64,
    piece_bad: bool,
    skip_physical: bool,
    missing_empty_pieces: BTreeSet<u32>,
    hasher: Sha1Hasher,
}

impl VerifyCursor {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_bad_pieces(missing_empty_pieces: BTreeSet<u32>) -> Self {
        Self {
            missing_empty_pieces,
            ..Self::default()
        }
    }
    pub fn with_skip_physical(mut self, skip: bool) -> Self {
        self.skip_physical = skip;
        self
    }

    pub fn progress(&self, tgt: &VerifyTarget) -> f64 {
        let total = tgt.blocks.total_size();
        if self.piece >= tgt.blocks.piece_count() {
            1.0
        } else if total > 0 {
            (self.global_offset as f64 / total as f64).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Advances up to `VERIFY_SPAN_SIZE` (`1 MiB`) across file boundaries while preserving
    /// per-chunk `fstat` checks and stopping at any piece boundary.
    pub fn step_span(
        &mut self,
        tgt: &VerifyTarget,
        open: &mut OpenFiles,
        buf: &mut [u8],
    ) -> VerifyStep {
        let budget = buf.len().min(VERIFY_SPAN_SIZE) as u64;
        let start = self.global_offset;
        loop {
            let before = self.global_offset;
            let step = self.step_chunk(tgt, open, buf);
            match step {
                VerifyStep::Chunk(_)
                    if self.global_offset.saturating_sub(start) < budget
                        && self.global_offset > before => {}
                other => return other,
            }
        }
    }

    pub fn step_chunk(
        &mut self,
        tgt: &VerifyTarget,
        open: &mut OpenFiles,
        buf: &mut [u8],
    ) -> VerifyStep {
        let count = tgt.blocks.piece_count();
        if self.piece >= count {
            return VerifyStep::Finished;
        }
        let plen = tgt.blocks.piece_size_at(self.piece);
        let left = plen.saturating_sub(self.piece_pos);
        if left > 0 {
            self.hash_slice(tgt, open, buf, left);
        }
        if self.piece_pos < plen {
            return VerifyStep::Chunk(self.piece);
        }
        let digest = std::mem::take(&mut self.hasher).finalize();
        let passed = !self.piece_bad
            && !self.missing_empty_pieces.contains(&self.piece)
            && tgt.piece_hashes.get(self.piece as usize) == Some(&digest);
        self.piece_bad = false;
        let checked = self.piece;
        self.piece = self.piece.saturating_add(1);
        self.piece_pos = 0;
        VerifyStep::Piece(checked, passed, self.piece >= count)
    }

    fn hash_slice(&mut self, tgt: &VerifyTarget, open: &mut OpenFiles, buf: &mut [u8], left: u32) {
        let skip = |me: &mut Self| me.piece_pos = me.piece_pos.saturating_add(left);
        let Some((idx, off)) = tgt.file_pieces.file_offset(self.global_offset) else {
            return skip(self);
        };
        let Some(span) = tgt.file_pieces.byte_span_for_file(idx) else {
            return skip(self);
        };
        let cap = buf.len().min(MAX_VERIFY_SPAN) as u64;
        let to_read = span
            .end
            .saturating_sub(self.global_offset)
            .min(u64::from(left))
            .min(cap) as usize;
        if to_read == 0 {
            return skip(self);
        }
        if let Some(path) = tgt.file_paths.get(idx)
            && let Ok(fidx) = u32::try_from(idx)
            && let Some(slice) = buf.get_mut(..to_read)
        {
            if is_pad_path(path) {
                slice.fill(0);
                self.hasher.update(slice);
            } else if self.skip_physical {
                self.piece_bad = true;
            } else {
                let expected = span.end.saturating_sub(span.begin);
                // `expected_len = u64::MAX` keeps read-only verify from ever truncating.
                let request = OpenFileRequest {
                    root: &tgt.root,
                    path,
                    writable: false,
                    expected_len: u64::MAX,
                    preallocation: Preallocation::None,
                    profile: tgt.profile,
                };
                match open.get_or_open(tgt.torrent_id.0, fidx, request) {
                    Ok(fd)
                        if fd.as_file().metadata().ok().is_some_and(|m| {
                            m.nlink() > 0
                                && m.len() <= expected
                                && m.len() >= off.saturating_add(to_read as u64)
                        }) && read_at_all(fd.as_file(), slice, off).is_ok() =>
                    {
                        self.hasher.update(slice);
                    }
                    _ => self.piece_bad = true,
                }
            }
        } else {
            self.piece_bad = true;
        }
        self.global_offset = self.global_offset.saturating_add(to_read as u64);
        self.piece_pos = self.piece_pos.saturating_add(to_read as u32);
    }
}

pub fn verify_all_sync(
    tgt: &VerifyTarget,
    open: &mut OpenFiles,
    clock: &ClockMode,
    sleep_ms: u64,
    mut should_abort: impl FnMut() -> bool,
    mut on_piece: impl FnMut(u32, bool),
    mut on_sleep: impl FnMut(Duration),
) -> VerifyRunOutcome {
    let (mut cursor, mut throttle) = (VerifyCursor::new(), VerifyThrottle::new(sleep_ms, clock));
    let mut buf = vec![0u8; VERIFY_SPAN_SIZE];
    let (mut pieces_checked, mut pieces_passed, mut aborted) = (0u32, 0u32, false);
    loop {
        if should_abort() {
            aborted = true;
            break;
        }
        match cursor.step_chunk(tgt, open, &mut buf) {
            VerifyStep::Chunk(_) => {}
            VerifyStep::Piece(piece, passed, done) => {
                pieces_checked = pieces_checked.saturating_add(1);
                pieces_passed = pieces_passed.saturating_add(u32::from(passed));
                on_piece(piece, passed);
                if let Some(delay) = throttle.on_piece_end(clock) {
                    on_sleep(delay);
                }
                if done {
                    break;
                }
            }
            VerifyStep::Finished => break,
        }
    }
    VerifyRunOutcome {
        pieces_checked,
        pieces_passed,
        aborted,
    }
}
