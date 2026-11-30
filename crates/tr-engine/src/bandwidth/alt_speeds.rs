use tr_codec::bitfield::Bitfield;
use tr_codec::tzif::LocalZone;

use crate::seams::{ClockMode, EnvMode, load_local_zone};

use super::{Direction, Limits};

const MINUTES_PER_DAY: usize = 1440;
const MINUTES_PER_WEEK: usize = MINUTES_PER_DAY * 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AltSpeedSettings {
    pub is_active: bool,
    pub scheduler_enabled: bool,
    pub minute_begin: i64,
    pub minute_end: i64,
    /// Sunday is bit 0, Saturday is bit 6.
    pub weekdays: u8,
    pub download_kbps: u64,
    pub upload_kbps: u64,
}

impl Default for AltSpeedSettings {
    fn default() -> Self {
        Self {
            is_active: false,
            scheduler_enabled: false,
            minute_begin: 540,
            minute_end: 1020,
            weekdays: 127,
            download_kbps: 50,
            upload_kbps: 50,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AltSpeedReason {
    User,
    Scheduler,
    LoadSettings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AltSpeedChange {
    pub is_active: bool,
    pub reason: AltSpeedReason,
    pub unix_time: i64,
}

#[derive(Clone, Debug)]
pub struct AltSpeeds {
    settings: AltSpeedSettings,
    zone: LocalZone,
    minutes: Bitfield,
    last_scheduled: Option<bool>,
}

impl AltSpeeds {
    pub fn new(zone: LocalZone) -> Self {
        let mut alt = Self {
            settings: AltSpeedSettings::default(),
            zone,
            minutes: Bitfield::new(MINUTES_PER_WEEK),
            last_scheduled: None,
        };
        alt.rebuild_minutes();
        alt
    }

    pub fn from_env(env: &EnvMode) -> Self {
        Self::new(load_local_zone(env))
    }

    pub fn settings(&self) -> AltSpeedSettings {
        self.settings
    }

    pub fn is_active(&self) -> bool {
        self.settings.is_active
    }

    /// Effective per-direction limit before the session layer interprets zero as unlimited.
    pub fn active_limit(&self, dir: Direction, ordinary: Limits) -> Option<u64> {
        if self.is_active() {
            let kbps = match dir {
                Direction::Download => self.settings.download_kbps,
                Direction::Upload => self.settings.upload_kbps,
            };
            Some(kbps.saturating_mul(1000))
        } else {
            ordinary.get(dir)
        }
    }

    pub fn load(&mut self, settings: AltSpeedSettings, clock: &ClockMode) -> Vec<AltSpeedChange> {
        self.settings = settings;
        let mut changes: Vec<_> = self.update_scheduler(clock).into_iter().collect();
        changes.push(self.change(AltSpeedReason::LoadSettings, clock));
        changes
    }

    pub fn set_active(&mut self, active: bool, clock: &ClockMode) -> Option<AltSpeedChange> {
        self.apply(active, AltSpeedReason::User, clock)
    }

    pub fn set_speed_limits(&mut self, download_kbps: u64, upload_kbps: u64) {
        self.settings.download_kbps = download_kbps;
        self.settings.upload_kbps = upload_kbps;
    }

    pub fn set_scheduler_enabled(
        &mut self,
        enabled: bool,
        clock: &ClockMode,
    ) -> Option<AltSpeedChange> {
        self.settings.scheduler_enabled = enabled;
        self.update_scheduler(clock)
    }

    pub fn set_start_minute(&mut self, minute: i64, clock: &ClockMode) -> Option<AltSpeedChange> {
        self.settings.minute_begin = minute;
        self.update_scheduler(clock)
    }

    pub fn set_end_minute(&mut self, minute: i64, clock: &ClockMode) -> Option<AltSpeedChange> {
        self.settings.minute_end = minute;
        self.update_scheduler(clock)
    }

    pub fn set_weekdays(&mut self, weekdays: u8, clock: &ClockMode) -> Option<AltSpeedChange> {
        self.settings.weekdays = weekdays;
        self.update_scheduler(clock)
    }

    pub fn check_scheduler(&mut self, clock: &ClockMode) -> Option<AltSpeedChange> {
        if !self.settings.scheduler_enabled {
            return None;
        }
        let active = self.is_active_minute(clock.now_unix());
        if self.last_scheduled == Some(active) {
            return None;
        }
        self.last_scheduled = Some(active);
        log::info!(
            "{}",
            if active {
                "Time to turn on turtle mode"
            } else {
                "Time to turn off turtle mode"
            }
        );
        self.apply(active, AltSpeedReason::Scheduler, clock)
    }

    pub fn is_active_minute(&self, unix_time: i64) -> bool {
        let local = self.zone.local_parts(unix_time);
        let minute = usize::from(local.weekday) * MINUTES_PER_DAY
            + usize::from(local.hour) * 60
            + usize::from(local.minute);
        self.minutes.test(minute.min(MINUTES_PER_WEEK - 1))
    }

    fn update_scheduler(&mut self, clock: &ClockMode) -> Option<AltSpeedChange> {
        self.rebuild_minutes();
        self.last_scheduled = None;
        self.check_scheduler(clock)
    }

    fn rebuild_minutes(&mut self) {
        self.settings.minute_begin = self.settings.minute_begin.clamp(0, MINUTES_PER_DAY as i64);
        self.settings.minute_end = self.settings.minute_end.clamp(0, MINUTES_PER_DAY as i64);
        let begin = self.settings.minute_begin as usize;
        let mut end = self.settings.minute_end as usize;
        if end <= begin {
            end += MINUTES_PER_DAY;
        }
        self.minutes.set_has_none();
        for day in 0..7 {
            if self.settings.weekdays & (1 << day) != 0 {
                for i in begin..end {
                    self.minutes
                        .set((i + day * MINUTES_PER_DAY) % MINUTES_PER_WEEK, true);
                }
            }
        }
    }

    fn apply(
        &mut self,
        active: bool,
        reason: AltSpeedReason,
        clock: &ClockMode,
    ) -> Option<AltSpeedChange> {
        if self.is_active() == active {
            return None;
        }
        self.settings.is_active = active;
        Some(self.change(reason, clock))
    }

    fn change(&self, reason: AltSpeedReason, clock: &ClockMode) -> AltSpeedChange {
        AltSpeedChange {
            is_active: self.is_active(),
            reason,
            unix_time: clock.now_unix(),
        }
    }
}
