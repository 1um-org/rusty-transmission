#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::Path;

use tr_codec::compat::rpc_keys::RPC_KEYS;
use tr_codec::json::Value;
use tr_codec::json::state_files::BandwidthGroup;
use tr_codec::rpc_types::{
    RPC_VERSION, RPC_VERSION_MIN, RPC_VERSION_SEMVER, SESSION_GET_KEYS, is_torrent_get_field,
    lookup_session_key,
};
use tr_codec::settings_schema::SettingsSchema;

use crate::seams::{ClockMode, VERSION};
use crate::stats::{SessionStats, StatsData};

use super::{object, strings};

/// Values that the actor collects before projecting a session snapshot.
pub struct SessionView<'a> {
    /// Prevalidated canonical session settings.
    pub settings: &'a Value,
    pub config_dir: &'a Path,
    pub download_dir_free_space: i64,
    pub blocklist_size: usize,
    pub session_id: &'a str,
    pub tcp_enabled: bool,
}

impl SessionView<'_> {
    pub fn session_get(&self, fields: Option<&[String]>) -> Value {
        let all = fields.is_none_or(|keys| !keys.iter().any(|key| known_key(key)));
        Value::Object(
            SESSION_GET_KEYS
                .iter()
                .filter(|spec| {
                    all || fields.is_some_and(|keys| keys.iter().any(|key| key == spec.name))
                })
                .map(|spec| (spec.name.to_owned(), self.field(spec.name)))
                .collect(),
        )
    }

    fn field(&self, key: &str) -> Value {
        match key {
            "blocklist_size" => self.blocklist_size.into(),
            "config_dir" => self.config_dir.to_string_lossy().as_ref().into(),
            "download_dir_free_space" => self.download_dir_free_space.into(),
            "rpc_version" => RPC_VERSION.into(),
            "rpc_version_minimum" => RPC_VERSION_MIN.into(),
            "rpc_version_semver" => RPC_VERSION_SEMVER.into(),
            "session_id" => self.session_id.into(),
            "tcp_enabled" => self.tcp_enabled.into(),
            "units" => units(),
            "version" => VERSION.into(),
            _ => {
                let schema_key = match key {
                    "seed_ratio_limit" => "ratio_limit",
                    "seed_ratio_limited" => "ratio_limit_enabled",
                    _ => key,
                };
                self.settings
                    .get(key)
                    .or_else(|| self.settings.get(schema_key))
                    .cloned()
                    .or_else(|| {
                        SettingsSchema::canonical()
                            .lookup(schema_key)?
                            .default
                            .to_json()
                    })
                    .unwrap_or_else(|| "".into())
            }
        }
    }
}

fn known_key(key: &str) -> bool {
    lookup_session_key(key).is_some()
        || is_torrent_get_field(key)
        || RPC_KEYS.iter().any(|&(canonical, _)| canonical == key)
        || SettingsSchema::canonical().lookup(key).is_some()
}

fn units() -> Value {
    object([
        ("memory_bytes", 1024.into()),
        ("memory_units", strings(["B", "KiB", "MiB", "GiB", "TiB"])),
        ("size_bytes", 1000.into()),
        ("size_units", strings(["B", "kB", "MB", "GB", "TB"])),
        ("speed_bytes", 1000.into()),
        (
            "speed_units",
            strings(["B/s", "kB/s", "MB/s", "GB/s", "TB/s"]),
        ),
    ])
}

pub struct SessionStatsView<'a> {
    pub stats: &'a SessionStats,
    pub clock: &'a ClockMode,
    pub torrent_count: usize,
    pub active_torrent_count: usize,
    pub download_bps: u64,
    pub upload_bps: u64,
}

impl SessionStatsView<'_> {
    pub fn session_stats(&self) -> Value {
        let active = self.active_torrent_count.min(self.torrent_count);
        object([
            ("active_torrent_count", active.into()),
            ("paused_torrent_count", (self.torrent_count - active).into()),
            ("download_speed", self.download_bps.into()),
            ("upload_speed", self.upload_bps.into()),
            ("torrent_count", self.torrent_count.into()),
            ("cumulative_stats", stats(self.stats.cumulative(self.clock))),
            ("current_stats", stats(self.stats.current(self.clock))),
        ])
    }
}

fn stats(data: StatsData) -> Value {
    object([
        ("downloaded_bytes", data.downloaded_bytes.into()),
        ("files_added", data.files_added.into()),
        ("seconds_active", data.seconds_active.into()),
        ("session_count", data.session_count.into()),
        ("uploaded_bytes", data.uploaded_bytes.into()),
    ])
}

pub fn group_get(groups: &BTreeMap<String, BandwidthGroup>, names: Option<&[String]>) -> Value {
    let group = groups
        .iter()
        .filter(|(name, _)| names.is_none_or(|names| names.is_empty() || names.contains(name)))
        .map(|(name, config)| {
            object([
                ("name", name.as_str().into()),
                ("honors_session_limits", config.honors_session_limits.into()),
                ("speed_limit_down", config.download_limit.into()),
                ("speed_limit_down_enabled", config.download_limited.into()),
                ("speed_limit_up", config.upload_limit.into()),
                ("speed_limit_up_enabled", config.upload_limited.into()),
            ])
        })
        .collect();
    object([("group", Value::Array(group))])
}
