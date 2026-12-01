use tr_codec::resume::{IdleLimitResume, RatioLimitResume, ResumeData, SpeedLimitResume};

use crate::bandwidth::{Direction, Limits, TorrentBandwidth};
use crate::error::TorrentError;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum LimitMode {
    #[default]
    Global = 0,
    Single = 1,
    Unlimited = 2,
}

impl LimitMode {
    fn from_resume(mode: Option<u8>) -> Self {
        match mode {
            Some(1) => Self::Single,
            Some(2) => Self::Unlimited,
            _ => Self::Global,
        }
    }

    fn select<T>(self, global: Option<T>, single: T) -> Option<T> {
        match self {
            Self::Global => global,
            Self::Single => Some(single),
            Self::Unlimited => None,
        }
    }
}

/// Values inherited when no per-torrent settings were stored.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SessionLimitValues {
    pub download_bps: u64,
    pub upload_bps: u64,
    pub seed_ratio: f64,
    pub seed_idle_minutes: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeedLimit {
    pub desired_bps: u64,
    pub enabled: bool,
    pub honors_session: bool,
}

impl SpeedLimit {
    fn load(data: Option<SpeedLimitResume>, default_bps: u64) -> Self {
        let saved = data.unwrap_or_default();
        Self {
            desired_bps: saved.speed_bps.unwrap_or(default_bps),
            enabled: saved.use_speed_limit.unwrap_or(false),
            honors_session: saved.use_global_speed_limit.unwrap_or(true),
        }
    }

    fn resume(self) -> SpeedLimitResume {
        SpeedLimitResume {
            speed_bps: Some(self.desired_bps),
            use_speed_limit: Some(self.enabled),
            use_global_speed_limit: Some(self.honors_session),
        }
    }

    fn active(self) -> Option<u64> {
        self.enabled.then_some(self.desired_bps)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TorrentLimits {
    pub download: SpeedLimit,
    pub upload: SpeedLimit,
    pub ratio_mode: LimitMode,
    ratio: f64,
    pub idle_mode: LimitMode,
    pub idle_minutes: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeedLimitState {
    pub running: bool,
    pub stopping: bool,
    pub done: bool,
    pub uploaded_ever: u64,
    pub size_when_done: u64,
    pub idle_seconds: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedLimitReason {
    Ratio,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedRatioProgress {
    pub goal: u64,
    pub left: u64,
}

impl TorrentLimits {
    pub fn from_resume(resume: &ResumeData, defaults: SessionLimitValues) -> Self {
        let ratio = resume.ratio_limit.unwrap_or_default();
        let idle = resume.idle_limit.unwrap_or_default();
        Self {
            download: SpeedLimit::load(resume.speed_limit_down, defaults.download_bps),
            upload: SpeedLimit::load(resume.speed_limit_up, defaults.upload_bps),
            ratio_mode: LimitMode::from_resume(ratio.ratio_mode),
            ratio: ratio
                .ratio_limit
                .filter(|value| valid_ratio(*value))
                .unwrap_or_else(|| {
                    if valid_ratio(defaults.seed_ratio) {
                        defaults.seed_ratio
                    } else {
                        0.0
                    }
                }),
            idle_mode: LimitMode::from_resume(idle.idle_mode),
            idle_minutes: idle.idle_limit.unwrap_or(defaults.seed_idle_minutes),
        }
    }

    pub fn update_resume(self, resume: &mut ResumeData) -> bool {
        let up = Some(self.upload.resume());
        let down = Some(self.download.resume());
        let ratio = Some(RatioLimitResume {
            ratio_limit: Some(self.ratio),
            ratio_mode: Some(self.ratio_mode as u8),
        });
        let idle = Some(IdleLimitResume {
            idle_limit: Some(self.idle_minutes),
            idle_mode: Some(self.idle_mode as u8),
        });
        let changed = (
            resume.speed_limit_up,
            resume.speed_limit_down,
            resume.ratio_limit,
            resume.idle_limit,
        ) != (up, down, ratio, idle);
        (
            resume.speed_limit_up,
            resume.speed_limit_down,
            resume.ratio_limit,
            resume.idle_limit,
        ) = (up, down, ratio, idle);
        changed
    }

    pub fn bandwidth(self, group: Option<String>) -> TorrentBandwidth {
        TorrentBandwidth {
            group,
            limits: Limits {
                download: self.download.active(),
                upload: self.upload.active(),
            },
            honors_session_limits: self.honors_session_limits(),
        }
    }

    /// The upstream shared toggle is reported from the upload direction.
    pub fn honors_session_limits(self) -> bool {
        self.upload.honors_session
    }

    pub fn set_honors_session_limits(&mut self, honors: bool) {
        self.upload.honors_session = honors;
        self.download.honors_session = honors;
    }

    pub fn seed_ratio(self) -> f64 {
        self.ratio
    }

    pub fn set_seed_ratio(&mut self, value: f64) -> Result<bool, TorrentError> {
        if !valid_ratio(value) {
            return Err(TorrentError::InvalidArgument(
                "seed ratio must be finite and nonnegative".into(),
            ));
        }
        let changed = (value * 100.0).trunc() != (self.ratio * 100.0).trunc();
        if changed {
            self.ratio = value;
        }
        Ok(changed)
    }

    pub fn effective_seed_ratio(self, global: Option<f64>) -> Option<f64> {
        self.ratio_mode
            .select(global, self.ratio)
            .filter(|value| valid_ratio(*value))
    }

    pub fn effective_idle_minutes(self, global: Option<u16>) -> Option<u16> {
        self.idle_mode.select(global, self.idle_minutes)
    }

    pub fn seed_ratio_progress(
        self,
        global: Option<f64>,
        state: SeedLimitState,
    ) -> Option<SeedRatioProgress> {
        let ratio = self.effective_seed_ratio(global).filter(|_| state.done)?;
        let goal = (state.size_when_done as f64 * ratio) as u64;
        Some(SeedRatioProgress {
            goal,
            left: goal.saturating_sub(state.uploaded_ever),
        })
    }

    pub fn idle_seconds_left(self, global: Option<u16>, idle: Option<u64>) -> Option<u64> {
        let limit = u64::from(self.effective_idle_minutes(global)?) * 60;
        Some(limit.saturating_sub(idle?))
    }

    pub fn stop_seed_reason(
        self,
        ratio: Option<f64>,
        idle: Option<u16>,
        state: SeedLimitState,
    ) -> Option<SeedLimitReason> {
        if !state.running || state.stopping || !state.done {
            return None;
        }
        if self
            .seed_ratio_progress(ratio, state)
            .is_some_and(|progress| progress.left == 0)
        {
            Some(SeedLimitReason::Ratio)
        } else if self.idle_seconds_left(idle, state.idle_seconds) == Some(0) {
            Some(SeedLimitReason::Idle)
        } else {
            None
        }
    }

    pub fn allow_manual_restart(&mut self, ratio: Option<f64>, state: SeedLimitState) -> bool {
        let ratio_reached = self
            .seed_ratio_progress(ratio, state)
            .is_some_and(|progress| progress.left == 0);
        if ratio_reached {
            self.ratio_mode = LimitMode::Unlimited;
        }
        ratio_reached
    }

    pub fn is_piece_transfer_allowed(self, dir: Direction, session: Limits) -> bool {
        let own = match dir {
            Direction::Download => self.download,
            Direction::Upload => self.upload,
        };
        own.active() != Some(0) && !(self.honors_session_limits() && session.get(dir) == Some(0))
    }
}

fn valid_ratio(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}
