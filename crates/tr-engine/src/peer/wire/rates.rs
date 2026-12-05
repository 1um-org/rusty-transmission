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
    pub fn record(&mut self, bytes: u64, now_ms: u64) {
        let sec = now_ms / 1000;
        match self.buckets.back_mut() {
            Some((s, total)) if *s == sec => {
                *total = total.saturating_add(bytes);
                return;
            }
            Some((s, _)) if sec < *s => self.buckets.clear(),
            Some(_) => self.expire(sec),
            None => {}
        }
        self.buckets.push_back((sec, bytes));
    }

    /// Average bytes per second over the window ending at `now_ms`, without mutating `self`.
    pub fn rate(&self, now_ms: u64) -> u64 {
        let sec = now_ms / 1000;
        let total = self
            .buckets
            .iter()
            .filter(|&&(s, _)| s <= sec && sec - s < RATE_WINDOW_SECS)
            .fold(0u64, |acc, &(_, b)| acc.saturating_add(b));
        total / RATE_WINDOW_SECS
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
        rate.record(20_000, 1_000);
        rate.record(20_000, 1_500);
        assert_eq!(rate.rate(2_000), 2_000);
        assert_eq!(rate.rate(20_999), 2_000);
        assert_eq!(rate.rate(21_000), 0);
        assert_eq!(rate.bytes_per_sec(2_000), 2_000);
        assert_eq!(rate.bytes_per_sec(21_000), 0);
    }

    #[test]
    fn rate_resets_on_backward_clock_and_ignores_future_buckets() {
        let mut rate = RateWindow::default();
        rate.record(20_000, 10_000);
        assert_eq!(rate.rate(5_000), 0);
        rate.record(10_000, 5_000);
        assert_eq!(rate.rate(5_000), 500);
        assert_eq!(rate.rate(24_000), 500);
        assert_eq!(rate.rate(25_000), 0);
    }
}
