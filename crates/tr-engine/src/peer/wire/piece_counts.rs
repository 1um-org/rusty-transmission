//! Per-connection block counters and adaptive request window state.

use tr_codec::geometry::BlockInfo;

use crate::error::EngineError;
use crate::peer::wire::piece_io::PieceStatus;
use crate::peer::wire::rates::RATE_WINDOW_SECS;

pub const INITIAL_REQUEST_WINDOW: usize = 6;
pub const MAX_REQUEST_WINDOW: usize = 128;
const PROBE_REQUEST_WINDOW: u16 = 2;
const BASE_REFILL_BACKOFF_MS: u64 = 2_000;
const MAX_BACKOFF_SHIFT: u32 = 3;
const PIPELINE_BDP_SECS: u64 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WindowPhase {
    Idle,
    Unproven,
    Proven,
}

/// Compact 16-byte per-peer adaptive pipeline window and timeout backoff tracker.
#[derive(Debug, Clone, Copy)]
pub struct AdaptiveWindow {
    backoff_until_ms: u64,
    started_sec: u32,
    window_cap: u16,
    timeout_streak: u8,
    phase: WindowPhase,
}

impl Default for AdaptiveWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl AdaptiveWindow {
    pub const fn new() -> Self {
        Self {
            backoff_until_ms: 0,
            started_sec: 0,
            window_cap: INITIAL_REQUEST_WINDOW as u16,
            timeout_streak: 0,
            phase: WindowPhase::Idle,
        }
    }

    pub const fn is_backed_off(&self, now_ms: u64) -> bool {
        now_ms < self.backoff_until_ms
    }

    /// Immediate `1..=2` block probe budget when this timed-out peer is the last usable peer.
    pub const fn probe_window(&self) -> usize {
        if self.timeout_streak <= 1 { 2 } else { 1 }
    }

    pub fn on_track(&mut self, now_ms: u64) {
        if matches!(self.phase, WindowPhase::Idle) {
            self.phase = WindowPhase::Unproven;
            self.started_sec = u32::try_from(now_ms / 1_000).unwrap_or(u32::MAX);
        }
    }

    pub fn on_delivery(&mut self) {
        self.phase = WindowPhase::Proven;
        self.backoff_until_ms = 0;
        self.timeout_streak = 0;
        self.window_cap = self
            .window_cap
            .saturating_add(2)
            .min(MAX_REQUEST_WINDOW as u16);
    }

    pub fn on_timeout(&mut self, now_ms: u64, all_expired: bool) {
        self.timeout_streak = self.timeout_streak.saturating_add(1);
        let shift = u32::from(self.timeout_streak.saturating_sub(1)).min(MAX_BACKOFF_SHIFT);
        self.backoff_until_ms = now_ms.saturating_add(BASE_REFILL_BACKOFF_MS << shift);
        if all_expired {
            self.phase = WindowPhase::Idle;
            self.window_cap = PROBE_REQUEST_WINDOW;
        } else {
            self.window_cap = (self.window_cap / 2).max(PROBE_REQUEST_WINDOW);
        }
    }

    pub fn target(&self, down_rate_bps: u64, now_ms: u64, ceiling: usize) -> usize {
        let cap = usize::from(self.window_cap).max(1);
        let desired = match self.phase {
            WindowPhase::Idle | WindowPhase::Unproven => cap.min(INITIAL_REQUEST_WINDOW),
            WindowPhase::Proven => {
                let elapsed = (now_ms / 1_000)
                    .saturating_sub(u64::from(self.started_sec))
                    .clamp(1, RATE_WINDOW_SECS);
                let eff_bps = down_rate_bps.saturating_mul(RATE_WINDOW_SECS) / elapsed;
                let raw =
                    eff_bps.saturating_mul(PIPELINE_BDP_SECS) / u64::from(BlockInfo::BLOCK_SIZE);
                usize::try_from(raw)
                    .unwrap_or(MAX_REQUEST_WINDOW)
                    .max(INITIAL_REQUEST_WINDOW)
                    .min(cap)
            }
        };
        desired.min(ceiling).min(MAX_REQUEST_WINDOW)
    }
}

/// Bytes received in requested blocks vs. duplicate completed or late unrequested blocks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PieceCounts {
    pub dup_block_bytes: u64,
    pub dup_completed_block_bytes: u64,
    pub late_unrequested_block_bytes: u64,
    pub block_bytes: u64,
}

impl PieceCounts {
    /// Stack-only delta for a block received after `completed_blocks` already has it.
    pub const fn completed_dup(len: usize) -> Self {
        let n = len as u64;
        Self {
            dup_block_bytes: n,
            dup_completed_block_bytes: n,
            late_unrequested_block_bytes: 0,
            block_bytes: 0,
        }
    }

    /// Stack-only delta for one received block against per-peer pending tracking.
    pub fn of(len: usize, result: &Result<PieceStatus, EngineError>) -> Self {
        let n = len as u64;
        match result {
            Ok(PieceStatus::Unrequested) => Self {
                dup_block_bytes: n,
                dup_completed_block_bytes: 0,
                late_unrequested_block_bytes: n,
                block_bytes: 0,
            },
            Ok(PieceStatus::Buffered | PieceStatus::Written(_)) => Self {
                dup_block_bytes: 0,
                dup_completed_block_bytes: 0,
                late_unrequested_block_bytes: 0,
                block_bytes: n,
            },
            Err(_) => Self::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_completed_dup_late_unrequested_and_accepted_blocks() {
        let done_dup = PieceCounts::completed_dup(16);
        let late = PieceCounts::of(10, &Ok(PieceStatus::Unrequested));
        let buffered = PieceCounts::of(20, &Ok(PieceStatus::Buffered));
        let written = PieceCounts::of(30, &Ok(PieceStatus::Written(1)));
        let err = PieceCounts::of(40, &Err(EngineError::PrivacyBlocked(String::new())));
        assert_eq!(
            (
                done_dup.dup_block_bytes,
                done_dup.dup_completed_block_bytes,
                done_dup.late_unrequested_block_bytes,
                done_dup.block_bytes
            ),
            (16, 16, 0, 0)
        );
        assert_eq!(
            (
                late.dup_block_bytes,
                late.dup_completed_block_bytes,
                late.late_unrequested_block_bytes,
                late.block_bytes
            ),
            (10, 0, 10, 0)
        );
        assert_eq!(buffered.block_bytes + written.block_bytes, 50);
        assert_eq!(buffered.dup_block_bytes + written.dup_block_bytes, 0);
        assert_eq!(err, PieceCounts::default());
    }

    #[test]
    fn piece_io_carries_no_counter_storage() {
        use crate::peer::wire::piece_io::PieceIo;
        use std::collections::BTreeMap;
        use std::mem::size_of;
        let base = size_of::<BlockInfo>() + 2 * size_of::<BTreeMap<u8, u8>>();
        assert!(size_of::<PieceIo>() <= base + size_of::<AdaptiveWindow>());
        assert!(size_of::<PieceIo>() < base + size_of::<PieceCounts>());
    }
}
