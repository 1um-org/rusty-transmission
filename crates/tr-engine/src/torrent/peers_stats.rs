use tr_codec::bitfield::Bitfield;

use crate::seams::ClockMode;

use super::limits::SeedRatioProgress;
use super::state::Activity;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PeerSourceCounts {
    pub incoming: u16,
    pub lpd: u16,
    pub tracker: u16,
    pub dht: u16,
    pub pex: u16,
    pub resume: u16,
    pub ltep: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwarmStats {
    pub peers_connected: u16,
    pub peers_sending_to_us: u16,
    pub peers_getting_from_us: u16,
    pub webseeds_sending_to_us: u16,
    pub peers_from: PeerSourceCounts,
    pub known_peers_from: PeerSourceCounts,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WebseedStats {
    pub url: String,
    pub is_downloading: bool,
    pub download_bytes_per_second: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum TrackerState {
    #[default]
    Inactive = 0,
    Waiting = 1,
    Queued = 2,
    Active = 3,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackerOperationStats {
    pub state: TrackerState,
    pub next_at: Option<i64>,
    pub last: Option<TrackerAttempt>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackerAttempt {
    pub started_at: i64,
    pub finished_at: i64,
    pub result: String,
    pub succeeded: bool,
    pub timed_out: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrackerTierStats {
    pub id: u32,
    pub tier: usize,
    pub announce_url: String,
    pub scrape_url: String,
    pub host_and_port: String,
    pub sitename: String,
    pub backup: bool,
    pub announce: TrackerOperationStats,
    pub scrape: TrackerOperationStats,
    pub peers_in_last_announce: Option<u32>,
    pub downloads: Option<u32>,
    pub downloaders: Option<u32>,
    pub leechers: Option<u32>,
    pub seeders: Option<u32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum RatioValue {
    #[default]
    NotAvailable,
    Infinite,
    Finite(f64),
}

impl RatioValue {
    pub fn from_bytes(uploaded: u64, baseline: u64) -> Self {
        match (uploaded, baseline) {
            (0, 0) => Self::NotAvailable,
            (_, 0) => Self::Infinite,
            (_, denominator) => Self::Finite(uploaded as f64 / denominator as f64),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EtaValue {
    #[default]
    NotAvailable,
    Unknown,
    Seconds(u64),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EtaEstimate {
    pub eta: EtaValue,
    pub eta_idle: EtaValue,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EtaInput {
    pub download_bps: u64,
    pub upload_bps: u64,
    pub left_until_done: u64,
    pub desired_available: u64,
    pub webseed_count: usize,
    pub seed_ratio: Option<SeedRatioProgress>,
    pub idle_seconds_left: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EtaSmoother {
    updated_at: i64,
    bytes_per_second: u64,
}

impl EtaSmoother {
    pub fn update(&mut self, clock: &ClockMode, speed: u64) -> u64 {
        let now_ms = clock.now_millis();
        let elapsed = now_ms.saturating_sub(self.updated_at);
        if elapsed >= 4000 {
            self.bytes_per_second = speed;
            self.updated_at = now_ms;
        } else if elapsed >= 800 {
            self.bytes_per_second =
                ((u128::from(self.bytes_per_second) * 4 + u128::from(speed)) / 5) as u64;
            self.updated_at = now_ms;
        }
        self.bytes_per_second
    }

    pub fn estimate(
        &mut self,
        activity: Activity,
        input: EtaInput,
        clock: &ClockMode,
    ) -> EtaEstimate {
        let mut estimate = EtaEstimate::default();
        match activity {
            Activity::Download => {
                let speed = self.update(clock, input.download_bps);
                estimate.eta = if speed == 0 {
                    EtaValue::Unknown
                } else if input.left_until_done <= input.desired_available
                    || input.webseed_count != 0
                {
                    EtaValue::Seconds(input.left_until_done / speed)
                } else {
                    EtaValue::NotAvailable
                };
            }
            Activity::Seed => {
                let speed = self.update(clock, input.upload_bps);
                if let Some(progress) = input.seed_ratio {
                    estimate.eta = progress
                        .left
                        .checked_div(speed)
                        .map_or(EtaValue::Unknown, EtaValue::Seconds);
                }
                if speed == 0
                    && let Some(idle) = input.idle_seconds_left
                {
                    estimate.eta_idle = EtaValue::Seconds(idle);
                }
            }
            _ => {}
        }
        estimate
    }
}

/// Missing wanted bytes available from the swarm's combined piece bitfield.
pub fn desired_available(
    downloading: bool,
    stopping: bool,
    peer_pieces: Option<&Bitfield>,
    left_until_done: u64,
    missing_wanted: impl IntoIterator<Item = (usize, u64)>,
) -> u64 {
    let Some(pieces) = peer_pieces.filter(|_| downloading && !stopping) else {
        return 0;
    };
    if pieces.has_all() {
        return left_until_done;
    }
    missing_wanted
        .into_iter()
        .filter(|&(piece, _)| pieces.test(piece))
        .fold(0u64, |total, (_, missing)| total.saturating_add(missing))
        .min(left_until_done)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeedProgressStats {
    pub finished: bool,
    pub ratio_percent_done: f32,
}

impl SeedProgressStats {
    pub fn new(ratio: Option<SeedRatioProgress>, have_valid: u64, finished_by_idle: bool) -> Self {
        let finished = finished_by_idle
            || (have_valid != 0 && ratio.is_some_and(|progress| progress.left == 0));
        let ratio_percent_done = match ratio {
            _ if finished => 1.0,
            None => 1.0,
            Some(progress) if progress.goal == 0 => 0.0,
            Some(progress) => {
                progress.goal.saturating_sub(progress.left) as f32 / progress.goal as f32
            }
        };
        Self {
            finished,
            ratio_percent_done,
        }
    }
}
