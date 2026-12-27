//! Writable setting keys and per-key value validation.

use std::path::Path;

use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::settings_schema::{SettingType, SettingsSchema};

use crate::error::EngineError;

pub const WRITABLE_KEYS: [&str; 55] = [
    "alt_speed_down",
    "alt_speed_enabled",
    "alt_speed_time_begin",
    "alt_speed_time_day",
    "alt_speed_time_enabled",
    "alt_speed_time_end",
    "alt_speed_up",
    "anti_brute_force_enabled",
    "anti_brute_force_threshold",
    "blocklist_enabled",
    "blocklist_url",
    "cache_size_mib",
    "default_trackers",
    "dht_enabled",
    "download_dir",
    "download_queue_enabled",
    "download_queue_size",
    "encryption",
    "idle_seeding_limit",
    "idle_seeding_limit_enabled",
    "incomplete_dir",
    "incomplete_dir_enabled",
    "lpd_enabled",
    "peer_limit_global",
    "peer_limit_per_torrent",
    "peer_port",
    "peer_port_random_on_start",
    "pex_enabled",
    "port_forwarding_enabled",
    "preallocation",
    "preferred_transports",
    "queue_stalled_enabled",
    "queue_stalled_minutes",
    "rename_partial_files",
    "reqq",
    "seed_ratio_limit",
    "seed_ratio_limited",
    "seed_queue_enabled",
    "seed_queue_size",
    "scrape_paused_torrents_enabled",
    "sequential_download",
    "speed_limit_down",
    "speed_limit_down_enabled",
    "speed_limit_up",
    "speed_limit_up_enabled",
    "start_added_torrents",
    "trash_original_torrent_files",
    "upload_slots_per_torrent",
    "utp_enabled",
    "script_torrent_added_enabled",
    "script_torrent_added_filename",
    "script_torrent_done_enabled",
    "script_torrent_done_filename",
    "script_torrent_done_seeding_enabled",
    "script_torrent_done_seeding_filename",
];

pub(super) const LOCKED: [&str; 10] = [
    "dht_enabled",
    "lpd_enabled",
    "port_forwarding_enabled",
    "blocklist_url",
    "script_torrent_added_enabled",
    "script_torrent_added_filename",
    "script_torrent_done_enabled",
    "script_torrent_done_filename",
    "script_torrent_done_seeding_enabled",
    "script_torrent_done_seeding_filename",
];

pub(super) fn validate(key: &str, value: &Value) -> bool {
    let Some(spec) = SettingsSchema::canonical().lookup(key) else {
        return false;
    };
    match key {
        "peer_port" => {
            return value
                .as_u64()
                .is_some_and(|port| (1..=65_535).contains(&port));
        }
        "download_dir" | "incomplete_dir" => {
            return value.as_str().is_some_and(|s| {
                !s.trim().is_empty() && !s.contains('\0') && Path::new(s).is_absolute()
            });
        }
        "preallocation" => return value.as_u64().is_some_and(|mode| mode <= 2),
        "encryption" => {
            return matches!(value.as_str(), Some("allowed" | "preferred" | "required"));
        }
        "preferred_transports" => {
            return value.as_array().is_some_and(|items| {
                items
                    .iter()
                    .all(|value| matches!(value.as_str(), Some("tcp" | "utp")))
            });
        }
        _ => {}
    }
    match spec.ty {
        SettingType::Bool => value.is_boolean(),
        SettingType::Uint => value.as_u64().is_some(),
        SettingType::Int => value.as_i64().is_some(),
        SettingType::Double => value.as_f64().is_some_and(f64::is_finite),
        SettingType::Str => value.is_string(),
        SettingType::StrOrNull => value.is_string() || value.is_null(),
        SettingType::Array => value.is_array(),
    }
}

pub(super) fn invalid(key: &str) -> EngineError {
    CodecError::Invalid(format!("invalid value for {key}")).into()
}
