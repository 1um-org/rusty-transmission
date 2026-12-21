//! Delay-based congestion window, RTT estimation, and path MTU search.

use std::collections::VecDeque;

const TARGET_US: i64 = 100_000;
const MAX_GAIN: i64 = 3000;
const MIN_WINDOW: usize = 10;
const RECEIVE_LIMIT: usize = 256 * 1024;
const INITIAL_RTO: u64 = 3000;
const MIN_RTO: u64 = 1000;
const MAX_RTO: u64 = 60_000;
const MTU_FLOOR: usize = 576;
const MTU_GAP: usize = 16;
const MTU_RECHECK_MS: u64 = 30 * 60 * 1000;
const WG_MTU_CEILING: usize = 1392;

#[derive(Debug, Clone)]
pub struct Congestion {
    window: usize,
    threshold: usize,
    slow_start: bool,
    last_full: u64,
    last_loss: Option<u64>,
    base: VecDeque<(u64, i64)>,
    recent: VecDeque<i64>,
    latest_delay: Option<(u32, i64)>,
    rtt: Option<u64>,
    variance: u64,
    rto: u64,
}

impl Congestion {
    pub fn new(segment: usize, now: u64) -> Self {
        Self {
            window: segment.max(MIN_WINDOW),
            threshold: RECEIVE_LIMIT,
            slow_start: true,
            last_full: now,
            last_loss: None,
            base: VecDeque::new(),
            recent: VecDeque::new(),
            latest_delay: None,
            rtt: None,
            variance: 800,
            rto: INITIAL_RTO,
        }
    }

    pub const fn window(&self) -> usize {
        self.window
    }
    pub const fn rto(&self) -> u64 {
        self.rto
    }

    pub fn full(&mut self, now: u64) {
        self.last_full = now;
    }

    pub fn acknowledge(
        &mut self,
        bytes: usize,
        delay: u32,
        sample_ms: Option<u64>,
        segment: usize,
        now: u64,
    ) {
        if let Some(sample) = sample_ms {
            if let Some(rtt) = self.rtt {
                self.variance = self
                    .variance
                    .saturating_mul(3)
                    .saturating_add(rtt.abs_diff(sample))
                    / 4;
                self.rtt = Some(rtt.saturating_mul(7).saturating_add(sample) / 8);
            } else {
                self.rtt = Some(sample);
                self.variance = sample / 2;
            }
            self.rto = self
                .rtt
                .unwrap_or(INITIAL_RTO)
                .saturating_add(self.variance.saturating_mul(4))
                .clamp(MIN_RTO, MAX_RTO);
        }
        if bytes == 0 || delay == 0 {
            return;
        }
        let queued = self.queue_delay(delay, now);
        let cwnd = i64::try_from(self.window).unwrap_or(i64::MAX);
        let acked = i64::try_from(bytes).unwrap_or(i64::MAX);
        let window_factor = cwnd.min(acked);
        let denominator = cwnd.max(acked);
        let off_target = TARGET_US - queued.clamp(0, 1_000_000);
        let gain = MAX_GAIN * window_factor * off_target / denominator / TARGET_US;
        let can_grow = now.saturating_sub(self.last_full) <= 1000;
        let gain = if gain > 0 && !can_grow { 0 } else { gain };
        let ledbat = usize::try_from((cwnd + gain).max(MIN_WINDOW as i64)).unwrap_or(RECEIVE_LIMIT);
        if self.slow_start && (queued > 90_000 || self.window >= self.threshold) {
            self.slow_start = false;
        }
        self.window = if self.slow_start && can_grow {
            ledbat.max(
                self.window
                    + segment.saturating_mul(bytes.min(self.window)) / bytes.max(self.window),
            )
        } else {
            ledbat
        }
        .min(RECEIVE_LIMIT);
    }

    fn queue_delay(&mut self, raw: u32, now: u64) -> i64 {
        let sample = self
            .latest_delay
            .map_or(i64::from(raw), |(previous, unfolded)| {
                unfolded + i64::from(raw.wrapping_sub(previous) as i32)
            });
        self.latest_delay = Some((raw, sample));
        let minute = now / 60_000;
        if self.base.back().is_none_or(|(bucket, _)| *bucket != minute) {
            self.base.push_back((minute, sample));
        } else if let Some((_, minimum)) = self.base.back_mut() {
            *minimum = (*minimum).min(sample);
        }
        self.base
            .retain(|(bucket, _)| minute.saturating_sub(*bucket) < 13);
        self.recent.push_back(sample);
        if self.recent.len() > 3 {
            self.recent.pop_front();
        }
        let base = self
            .base
            .iter()
            .map(|(_, sample)| *sample)
            .min()
            .unwrap_or(sample);
        self.recent
            .iter()
            .copied()
            .min()
            .unwrap_or(sample)
            .saturating_sub(base)
    }

    pub fn loss(&mut self, now: u64) {
        if self
            .last_loss
            .is_none_or(|when| now.saturating_sub(when) >= 100)
        {
            self.window = (self.window / 2).max(MIN_WINDOW);
            self.threshold = self.window;
            self.slow_start = false;
            self.last_loss = Some(now);
        }
    }

    pub fn timeout(&mut self, segment: usize, now: u64) {
        self.loss(now);
        self.window = segment.clamp(MIN_WINDOW, RECEIVE_LIMIT);
        self.slow_start = true;
        self.rto = self.rto.saturating_mul(2).min(MAX_RTO);
    }
}

pub struct MtuSearch {
    maximum: usize,
    floor: usize,
    ceiling: usize,
    recheck: u64,
}

impl MtuSearch {
    pub fn new(maximum: usize, now: u64) -> Self {
        let cap = maximum.min(WG_MTU_CEILING);
        Self {
            maximum: cap,
            floor: MTU_FLOOR.min(cap),
            ceiling: cap,
            recheck: now.saturating_add(MTU_RECHECK_MS),
        }
    }

    pub const fn floor(&self) -> usize {
        self.floor
    }

    pub const fn candidate(&self) -> usize {
        if self.ceiling - self.floor <= MTU_GAP {
            self.floor
        } else {
            self.floor + (self.ceiling - self.floor) / 2
        }
    }

    pub fn acknowledged(&mut self, size: usize) {
        self.floor = self.floor.max(size.min(self.ceiling));
    }

    pub fn failed(&mut self, size: usize) {
        self.ceiling = self.ceiling.min(size.saturating_sub(1)).max(self.floor);
    }

    pub fn tick(&mut self, now: u64) {
        if now >= self.recheck {
            self.floor = MTU_FLOOR.min(self.maximum);
            self.ceiling = self.maximum;
            self.recheck = now.saturating_add(MTU_RECHECK_MS);
        }
    }
}
