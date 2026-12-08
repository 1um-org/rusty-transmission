use std::time::Instant;

use tr_codec::CodecError;
use tr_codec::json::state_files::{encode_stats_json, parse_stats_benc, parse_stats_json};

use crate::seams::{ClockMode, PrivacyProfile};

pub mod json;
pub mod proc;
pub mod telemetry;

pub use tr_codec::json::state_files::StatsData;

/// Samples `/proc/self` into a fresh `Telemetry` and renders the schema-v1 JSON document.
pub fn empty_telemetry_json(
    profile: PrivacyProfile,
    uptime_s: u64,
    clock: &ClockMode,
    rpc: &telemetry::RpcTelemetrySnapshot,
) -> String {
    let now = u64::try_from(clock.now_unix()).unwrap_or(0);
    let mut t = telemetry::Telemetry::default();
    t.record_proc_sample(proc::sample_proc_self(), now);
    let meta = telemetry::MetaSnapshot {
        privacy_profile: profile,
        uptime_s,
        captured_unix_s: now,
        ..telemetry::MetaSnapshot::default()
    };
    json::to_json(&t, &meta, rpc)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatsSnapshot {
    pub data: StatsData,
    revision: u64,
}

impl StatsSnapshot {
    pub fn encode(&self) -> Result<String, CodecError> {
        encode_stats_json(&self.data)
    }
}

/// Session-owned counters. The caller schedules persistence and acknowledges the saved revision.
#[derive(Debug)]
pub struct SessionStats {
    past: StatsData,
    current: StatsData,
    started_at: i64,
    started_mono: Instant,
    revision: u64,
    saved_revision: u64,
}

impl SessionStats {
    pub fn new(past: StatsData, clock: &ClockMode) -> Self {
        Self {
            past,
            current: StatsData {
                session_count: 1,
                ..StatsData::default()
            },
            started_at: clock.now_unix(),
            started_mono: Instant::now(),
            revision: 1,
            saved_revision: 0,
        }
    }

    pub fn load(
        json: Option<&[u8]>,
        legacy_bencode: Option<&[u8]>,
        clock: &ClockMode,
    ) -> Result<Self, CodecError> {
        let past = match (json, legacy_bencode) {
            (Some(json), _) => parse_stats_json(json)?,
            (None, Some(bencode)) => parse_stats_benc(bencode)?,
            (None, None) => StatsData::default(),
        };
        Ok(Self::new(past, clock))
    }

    pub fn add_downloaded(&mut self, bytes: u64) {
        self.current.downloaded_bytes = self.current.downloaded_bytes.saturating_add(bytes);
        self.changed();
    }

    pub fn add_uploaded(&mut self, bytes: u64) {
        self.current.uploaded_bytes = self.current.uploaded_bytes.saturating_add(bytes);
        self.changed();
    }

    pub fn add_file_created(&mut self) {
        self.current.files_added = self.current.files_added.saturating_add(1);
        self.changed();
    }

    pub fn current(&self, clock: &ClockMode) -> StatsData {
        self.current_at(clock, Instant::now())
    }

    fn current_at(&self, clock: &ClockMode, now: Instant) -> StatsData {
        let seconds_active = match clock {
            ClockMode::System => now.saturating_duration_since(self.started_mono).as_secs(),
            ClockMode::Manual(_) => {
                let elapsed = clock.now_unix().saturating_sub(self.started_at);
                u64::try_from(elapsed).unwrap_or(0)
            }
        };
        StatsData {
            seconds_active,
            ..self.current
        }
    }

    pub fn cumulative(&self, clock: &ClockMode) -> StatsData {
        let now = self.current(clock);
        StatsData {
            downloaded_bytes: self
                .past
                .downloaded_bytes
                .saturating_add(now.downloaded_bytes),
            files_added: self.past.files_added.saturating_add(now.files_added),
            seconds_active: self.past.seconds_active.saturating_add(now.seconds_active),
            session_count: self.past.session_count.saturating_add(now.session_count),
            uploaded_bytes: self.past.uploaded_bytes.saturating_add(now.uploaded_bytes),
        }
    }

    pub fn clear(&mut self, clock: &ClockMode) {
        self.past = StatsData::default();
        self.current = StatsData::default();
        self.started_at = clock.now_unix();
        self.started_mono = Instant::now();
        self.changed();
    }

    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    pub fn snapshot(&self, clock: &ClockMode) -> StatsSnapshot {
        StatsSnapshot {
            data: self.cumulative(clock),
            revision: self.revision,
        }
    }

    pub fn mark_saved(&mut self, snapshot: StatsSnapshot) {
        if snapshot.revision == self.revision {
            self.saved_revision = snapshot.revision;
        }
    }

    fn changed(&mut self) {
        self.revision = self.revision.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::seams::{ClockMode, ManualClock};
    use crate::stats::{SessionStats, StatsData};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn system_clock_tracks_seconds_active_monotonically_and_resets_on_clear() -> TestResult {
        let past = StatsData {
            seconds_active: 10,
            ..StatsData::default()
        };
        let mut stats = SessionStats::new(past, &ClockMode::System);
        // Simulate a massive backward wall-clock jump: monotonic anchor must remain unaffected.
        stats.started_at = i64::MAX;
        let later = stats
            .started_mono
            .checked_add(Duration::from_secs(42))
            .ok_or("instant overflow")?;
        assert_eq!(
            stats.current_at(&ClockMode::System, later).seconds_active,
            42
        );
        assert_eq!(
            stats
                .current_at(&ClockMode::System, stats.started_mono)
                .seconds_active,
            0
        );

        stats.clear(&ClockMode::System);
        let after_clear = stats
            .started_mono
            .checked_add(Duration::from_secs(5))
            .ok_or("instant overflow")?;
        assert_eq!(
            stats
                .current_at(&ClockMode::System, after_clear)
                .seconds_active,
            5
        );
        assert!(stats.cumulative(&ClockMode::System).seconds_active <= 1);
        Ok(())
    }

    #[test]
    fn manual_clock_preserves_deterministic_elapsed_and_clamps_backward_steps() {
        let clock = ManualClock::new(100_000);
        let mode = ClockMode::Manual(clock.clone());
        let mut stats = SessionStats::new(
            StatsData {
                seconds_active: 9,
                ..StatsData::default()
            },
            &mode,
        );
        clock.advance(Duration::from_secs(12));
        assert_eq!(stats.current(&mode).seconds_active, 12);
        assert_eq!(stats.cumulative(&mode).seconds_active, 21);

        clock.set_millis(50_000);
        assert_eq!(stats.current(&mode).seconds_active, 0);

        clock.set_millis(200_000);
        stats.clear(&mode);
        assert_eq!(stats.current(&mode).seconds_active, 0);
        clock.advance(Duration::from_secs(3));
        assert_eq!(stats.current(&mode).seconds_active, 3);
        assert_eq!(stats.cumulative(&mode).seconds_active, 3);
    }
}
