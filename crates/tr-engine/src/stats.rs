use tr_codec::CodecError;
use tr_codec::json::state_files::{encode_stats_json, parse_stats_benc, parse_stats_json};

use crate::seams::ClockMode;

pub use tr_codec::json::state_files::StatsData;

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
        let elapsed = clock.now_unix().saturating_sub(self.started_at);
        let seconds_active = u64::try_from(elapsed).map_or(0, |secs| secs);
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
