//! Chunked SHA-1 verifier (`1..=4 MiB` spans), generation barrier, and throttle helper.

use std::cmp::Ordering;
use std::collections::{BTreeSet, VecDeque};
use std::time::Duration;

use tr_codec::InfoHash;

use crate::disk::open_files::OpenFiles;
use crate::seams::ClockMode;
use crate::torrent::{Torrent, TorrentId};

mod cursor;
#[cfg(test)]
mod tests;

pub use cursor::{MAX_VERIFY_SPAN, VerifyCursor, VerifyRunOutcome, VerifyStep, VerifyTarget};

pub const VERIFY_CHUNK_SIZE: usize = 256 * 1024;
pub const VERIFY_SPAN_SIZE: usize = 1024 * 1024;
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
    pending: VecDeque<VerifyRequest>,
    queued: BTreeSet<TorrentId>,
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
        if !self.queued.insert(req.torrent_id) {
            self.pending
                .retain(|item| item.torrent_id != req.torrent_id);
        }
        let pos = self
            .pending
            .binary_search_by(|item| cmp_req(item, &req))
            .unwrap_or_else(|i| i);
        self.pending.insert(pos, req);
        verify_gen
    }

    pub fn pop_next(&mut self) -> Option<VerifyRequest> {
        if self.active.is_some() {
            return None;
        }
        let req = self.pending.pop_front()?;
        self.queued.remove(&req.torrent_id);
        self.active = Some((req.torrent_id, req.verify_gen));
        Some(req)
    }

    pub fn abort_torrent(&mut self, id: TorrentId) -> bool {
        let was_pending = self.queued.remove(&id);
        if was_pending {
            self.pending.retain(|item| item.torrent_id != id);
        }
        let active = self.active.is_some_and(|(aid, _)| aid == id);
        if active {
            self.active = None;
            self.bump_gen();
        }
        was_pending || active
    }

    pub fn abort_all(&mut self) {
        self.pending.clear();
        self.queued.clear();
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

/// Applies a verified piece result on the reactor thread (`UB-completion-001`).
///
/// A failed piece keeps straddling edge blocks already proven by a verified neighbour.
pub fn apply_piece_result(torrent: &mut Torrent, piece: u32, passed: bool) {
    let span = torrent.blocks.block_span_for_piece(piece);
    let (mut begin, mut end) = (span.begin as usize, span.end as usize);
    let len = end.saturating_sub(begin);
    let had = len > 0 && torrent.completed_blocks.count_range(begin, end) == len;
    if !passed && len > 0 {
        let bytes = torrent.blocks.byte_span_for_piece(piece);
        let first = torrent.blocks.block_loc(span.begin).byte;
        let last = span.end.saturating_sub(1);
        let last_end = torrent
            .blocks
            .block_loc(last)
            .byte
            .saturating_add(u64::from(torrent.blocks.block_size_at(last)));
        let prev_ok = piece
            .checked_sub(1)
            .is_some_and(|p| torrent.checked_pieces.test(p as usize));
        let next_ok = torrent
            .checked_pieces
            .test((piece as usize).saturating_add(1));
        if prev_ok && first < bytes.begin {
            begin = begin.saturating_add(1);
        }
        if next_ok && last_end > bytes.end && end > begin {
            end = end.saturating_sub(1);
        }
    }
    if !passed || !had {
        torrent.completed_blocks.set_span(begin, end, passed);
        torrent.dirty = true;
    }
    torrent.checked_pieces.set(piece as usize, passed);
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
