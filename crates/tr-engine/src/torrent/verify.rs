//! Chunked (`<=256 KiB`) SHA-1 verifier, generation barrier, and throttle helper.

use std::cmp::Ordering;
use std::path::PathBuf;
use std::time::Duration;

use nix::fcntl::OFlag;
use tr_codec::InfoHash;
use tr_codec::crypto::Sha1Hasher;
use tr_codec::geometry::{BlockInfo, FilePieceMap};

use crate::disk::inout::read_at_all;
use crate::disk::open_files::OpenFiles;
use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::seams::{ClockMode, PrivacyProfile};
use crate::torrent::{Torrent, TorrentId};

pub const VERIFY_CHUNK_SIZE: usize = 256 * 1024;
pub const DEFAULT_VERIFY_SLEEP_MS: u64 = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyRequest {
    pub torrent_id: TorrentId,
    pub info_hash: InfoHash,
    pub priority: i8,
    pub total_size: u64,
    pub verify_gen: u64,
}

fn cmp_req(a: &VerifyRequest, b: &VerifyRequest) -> Ordering {
    b.priority
        .cmp(&a.priority)
        .then_with(|| a.total_size.cmp(&b.total_size))
        .then_with(|| a.info_hash.as_bytes().cmp(b.info_hash.as_bytes()))
}

/// Reactor-owned verification scheduler with monotonic `verify_gen` cancellation.
#[derive(Debug, Default)]
pub struct VerifyQueue {
    active: Option<(TorrentId, u64)>,
    pending: Vec<VerifyRequest>,
    next_gen: u64,
}

impl VerifyQueue {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn current_gen(&self) -> u64 {
        self.next_gen
    }
    pub fn active(&self) -> Option<(TorrentId, u64)> {
        self.active
    }
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn enqueue(&mut self, mut req: VerifyRequest) -> u64 {
        let verify_gen = self.bump_gen();
        req.verify_gen = verify_gen;
        self.pending
            .retain(|item| item.torrent_id != req.torrent_id);
        let pos = self
            .pending
            .binary_search_by(|item| cmp_req(item, &req))
            .unwrap_or_else(|i| i);
        self.pending.insert(pos, req);
        verify_gen
    }

    pub fn pop_next(&mut self) -> Option<VerifyRequest> {
        if self.active.is_some() || self.pending.is_empty() {
            return None;
        }
        let req = self.pending.remove(0);
        self.active = Some((req.torrent_id, req.verify_gen));
        Some(req)
    }

    pub fn abort_torrent(&mut self, id: TorrentId) -> bool {
        let before = self.pending.len();
        self.pending.retain(|item| item.torrent_id != id);
        let active = self.active.is_some_and(|(aid, _)| aid == id);
        if active {
            self.active = None;
            self.bump_gen();
        }
        self.pending.len() != before || active
    }

    pub fn abort_all(&mut self) {
        self.pending.clear();
        self.active = None;
        self.bump_gen();
    }

    pub fn is_current(&self, id: TorrentId, verify_gen: u64) -> bool {
        self.active == Some((id, verify_gen))
    }
    pub fn finish_if_current(&mut self, id: TorrentId, verify_gen: u64) -> bool {
        self.is_current(id, verify_gen)
            .then(|| self.active = None)
            .is_some()
    }
    fn bump_gen(&mut self) -> u64 {
        self.next_gen = self.next_gen.saturating_add(1);
        self.next_gen
    }
}

/// Pure whole-second verify throttle (`verify.cc:49,93-102`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifyThrottle {
    sleep_ms: u64,
    last_slept_sec: i64,
}

impl VerifyThrottle {
    pub fn new(sleep_ms: u64, clock: &ClockMode) -> Self {
        Self {
            sleep_ms,
            last_slept_sec: clock.now_unix(),
        }
    }

    pub fn on_piece_end(&mut self, clock: &ClockMode) -> Option<Duration> {
        let now = clock.now_unix();
        (self.sleep_ms > 0 && now != self.last_slept_sec).then(|| {
            self.last_slept_sec = now;
            Duration::from_millis(self.sleep_ms)
        })
    }
}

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
    hasher: Sha1Hasher,
}

impl VerifyCursor {
    pub fn new() -> Self {
        Self::default()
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
        let passed = tgt.piece_hashes.get(self.piece as usize) == Some(&digest);
        let checked = self.piece;
        self.piece = self.piece.saturating_add(1);
        self.piece_pos = 0;
        VerifyStep::Piece(checked, passed, self.piece >= count)
    }

    fn hash_slice(&mut self, tgt: &VerifyTarget, open: &mut OpenFiles, buf: &mut [u8], left: u32) {
        let Some((idx, off)) = tgt.file_pieces.file_offset(self.global_offset) else {
            self.piece_pos = self.piece_pos.saturating_add(left);
            return;
        };
        let Some(span) = tgt.file_pieces.byte_span_for_file(idx) else {
            self.piece_pos = self.piece_pos.saturating_add(left);
            return;
        };
        let cap = buf.len().min(VERIFY_CHUNK_SIZE) as u64;
        let to_read = span
            .end
            .saturating_sub(self.global_offset)
            .min(u64::from(left))
            .min(cap) as usize;
        if to_read == 0 {
            self.piece_pos = self.piece_pos.saturating_add(left);
            return;
        }
        if let Some(path) = tgt.file_paths.get(idx)
            && let Ok(fidx) = u32::try_from(idx)
            && let Some(slice) = buf.get_mut(..to_read)
        {
            if let Some(fd) = open.get_cached(tgt.torrent_id.0, fidx, false) {
                if read_at_all(fd.as_file(), slice, off).is_ok() {
                    self.hasher.update(slice);
                }
            } else {
                let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
                if let Ok((file, _)) = tgt.root.open_file(path, opts, tgt.profile)
                    && read_at_all(&file, slice, off).is_ok()
                {
                    self.hasher.update(slice);
                }
            }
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
    let mut buf = vec![0u8; VERIFY_CHUNK_SIZE];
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

/// Applies a verified piece result on the reactor thread (`UB-completion-001`).
pub fn apply_piece_result(torrent: &mut Torrent, piece: u32, passed: bool) {
    let span = torrent.blocks.block_span_for_piece(piece);
    let (begin, end) = (span.begin as usize, span.end as usize);
    let len = end.saturating_sub(begin);
    let had = len > 0 && torrent.completed_blocks.count_range(begin, end) == len;
    if !passed || !had {
        torrent.completed_blocks.set_span(begin, end, passed);
        torrent.dirty = true;
    }
    torrent.checked_pieces.set(piece as usize, passed);
}
