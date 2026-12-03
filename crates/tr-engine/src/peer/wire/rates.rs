#![forbid(unsafe_code)]
//! Sliding 20 s transfer rates per peer, consumed by the rechoke pass.

use std::collections::VecDeque;

pub const RATE_WINDOW_SECS: u64 = 20;

/// Bytes per whole second, kept for the last `RATE_WINDOW_SECS` seconds.
#[derive(Debug, Default, Clone)]
pub struct RateWindow {
    buckets: VecDeque<(u64, u64)>,
}

impl RateWindow {
    pub fn record(&mut self, now_ms: u64, bytes: usize) {
        let sec = now_ms / 1000;
        self.expire(sec);
        match self.buckets.back_mut() {
            Some((s, total)) if *s == sec => *total = total.saturating_add(bytes as u64),
            _ => self.buckets.push_back((sec, bytes as u64)),
        }
    }

    /// Average bytes per second over the window ending at `now_ms`.
    pub fn bytes_per_sec(&mut self, now_ms: u64) -> u64 {
        self.expire(now_ms / 1000);
        let total: u64 = self.buckets.iter().map(|&(_, b)| b).sum();
        total / RATE_WINDOW_SECS
    }

    fn expire(&mut self, sec: u64) {
        while self
            .buckets
            .front()
            .is_some_and(|&(s, _)| sec.saturating_sub(s) >= RATE_WINDOW_SECS)
        {
            self.buckets.pop_front();
        }
    }
}

/// Upload and download rates of one peer.
#[derive(Debug, Default, Clone)]
pub struct PeerRates {
    pub upload: RateWindow,
    pub download: RateWindow,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_averages_over_window_and_expires() {
        let mut rate = RateWindow::default();
        rate.record(1_000, 20_000);
        rate.record(1_500, 20_000);
        assert_eq!(rate.bytes_per_sec(2_000), 2_000);
        assert_eq!(rate.bytes_per_sec(21_000), 0);
    }
}
