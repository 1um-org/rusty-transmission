//! Live settings validation and guarded serialization.

use std::path::Path;

use tr_codec::CodecError;
use tr_codec::compat::{Style, convert_incoming, convert_outgoing};
use tr_codec::json::Value;
use tr_codec::json::state_files::encode_settings;
use tr_codec::settings_schema::{SettingType, SettingsSchema};

use crate::bandwidth::{AltSpeedSettings, Direction, Limits};
use crate::disk::lock::{ConfigLock, write_settings_atomic};
use crate::error::EngineError;
use crate::seams::{ClockMode, EnvMode};
use crate::session::{EngineConfig, init::StartupState};
use crate::torrent::queue::QueueConfig;

pub const WRITABLE_KEYS: [&str; 52] = [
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
    "preferred_transports",
    "queue_stalled_enabled",
    "queue_stalled_minutes",
    "rename_partial_files",
    "reqq",
    "seed_ratio_limit",
    "seed_ratio_limited",
    "seed_queue_enabled",
    "seed_queue_size",
    "sequential_download",
    "speed_limit_down",
    "speed_limit_down_enabled",
    "speed_limit_up",
    "speed_limit_up_enabled",
    "start_added_torrents",
    "trash_original_torrent_files",
    "utp_enabled",
    "script_torrent_added_enabled",
    "script_torrent_added_filename",
    "script_torrent_done_enabled",
    "script_torrent_done_filename",
    "script_torrent_done_seeding_enabled",
    "script_torrent_done_seeding_filename",
];

const LOCKED: [&str; 10] = [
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

pub struct SettingsChange {
    pub raw: Value,
    pub rebind: bool,
}

pub fn prepare(config: &EngineConfig, patch: &Value) -> Result<SettingsChange, EngineError> {
    let patch = patch
        .as_object()
        .ok_or_else(|| invalid("session_set arguments"))?;
    let mut raw = config.raw_settings.clone();
    let values = raw.as_object_mut().ok_or(EngineError::ConfigCorrupt)?;
    if config.profile.is_strict()
        && let Some(key) = LOCKED.into_iter().find(|key| patch.contains_key(*key))
    {
        return Err(EngineError::PrivacyBlocked(format!(
            "session setting {key} is locked"
        )));
    }
    let mut rebind = false;
    for (name, value) in patch {
        if !WRITABLE_KEYS.contains(&name.as_str()) {
            continue;
        }
        let key = match name.as_str() {
            "seed_ratio_limit" => "ratio_limit",
            "seed_ratio_limited" => "ratio_limit_enabled",
            key => key,
        };
        if !validate(key, value) {
            return Err(invalid(key));
        }
        if config.profile.is_strict() && matches!(key, "download_dir" | "incomplete_dir") {
            let path = Path::new(value.as_str().ok_or_else(|| invalid(key))?);
            config.roots.validate(path)?;
        }
        rebind |= key == "peer_port" && values.get(key) != Some(value);
        if key == "preferred_transports" && !patch.contains_key("utp_enabled") {
            let has_utp = value
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v.as_str() == Some("utp")));
            values.insert("utp_enabled".to_owned(), Value::Bool(has_utp));
        }
        values.insert(key.to_owned(), value.clone());
    }
    Ok(SettingsChange { raw, rebind })
}

fn validate(key: &str, value: &Value) -> bool {
    let Some(spec) = SettingsSchema::canonical().lookup(key) else {
        return false;
    };
    match key {
        "peer_port" => {
            return value
                .as_u64()
                .is_some_and(|port| (1..=65_535).contains(&port));
        }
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

fn invalid(key: &str) -> EngineError {
    CodecError::Invalid(format!("invalid value for {key}")).into()
}

pub fn normalize(raw: &mut Value) -> Result<(), EngineError> {
    if !raw.is_object() {
        return Err(EngineError::ConfigCorrupt);
    }
    convert_incoming(raw, Style::Tr5);
    Ok(())
}

pub fn save_style(env: &EnvMode) -> Style {
    if env.var("TR_SAVE_VERSION_FORMAT").as_deref() == Some("5") {
        Style::Tr5
    } else {
        Style::Tr4
    }
}

pub fn save(config: &EngineConfig, lock: &ConfigLock, env: &EnvMode) -> Result<(), EngineError> {
    let mut value = config.raw_settings.clone();
    let secret = ["rpc_password", "rpc-password", "proxy_url"]
        .iter()
        .any(|key| {
            value
                .get(key)
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        });
    convert_outgoing(&mut value, save_style(env));
    let encoded = encode_settings(value.as_object().ok_or(EngineError::ConfigCorrupt)?)?;
    write_settings_atomic(
        &config.config_dir,
        lock,
        config.profile,
        encoded.as_bytes(),
        secret,
    )
}

/// Commit after the caller has applied any fallible listener or cache changes.
pub fn apply(
    config: &mut EngineConfig,
    state: &mut StartupState,
    change: SettingsChange,
    clock: &ClockMode,
) {
    let raw = change.raw;
    state.settings_dirty |= raw != config.raw_settings;
    state.torrents.queue_cfg = queue_config(&raw);
    state
        .blocklist
        .set_enabled(flag(&raw, "blocklist_enabled", false));
    let previous = alt_settings(&config.raw_settings);
    let next = alt_settings(&raw);
    if previous != next {
        state.alt_speeds.load(next, clock);
    }
    let ordinary = speed_limits(&raw);
    state.bandwidth.session = Limits {
        download: state.alt_speeds.active_limit(Direction::Download, ordinary),
        upload: state.alt_speeds.active_limit(Direction::Upload, ordinary),
    };
    config.raw_settings = raw;
    sync_alt_speeds(config, state);
}

pub(crate) fn sync_alt_speeds(config: &mut EngineConfig, state: &mut StartupState) {
    let active = state.alt_speeds.is_active();
    if flag(&config.raw_settings, "alt_speed_enabled", false) != active
        && let Some(map) = config.raw_settings.as_object_mut()
    {
        map.insert("alt_speed_enabled".into(), Value::Bool(active));
        state.settings_dirty = true;
    }
}

pub fn queue_config(raw: &Value) -> QueueConfig {
    let defaults = QueueConfig::default();
    QueueConfig {
        download_queue_enabled: flag(
            raw,
            "download_queue_enabled",
            defaults.download_queue_enabled,
        ),
        download_queue_size: count(raw, "download_queue_size", defaults.download_queue_size),
        seed_queue_enabled: flag(raw, "seed_queue_enabled", defaults.seed_queue_enabled),
        seed_queue_size: count(raw, "seed_queue_size", defaults.seed_queue_size),
        queue_stalled_enabled: flag(raw, "queue_stalled_enabled", defaults.queue_stalled_enabled),
        queue_stalled_minutes: number(raw, "queue_stalled_minutes", defaults.queue_stalled_minutes),
    }
}

pub fn alt_settings(raw: &Value) -> AltSpeedSettings {
    let defaults = AltSpeedSettings::default();
    let minute = |key, default| raw.get(key).and_then(Value::as_i64).unwrap_or(default);
    AltSpeedSettings {
        is_active: flag(raw, "alt_speed_enabled", defaults.is_active),
        scheduler_enabled: flag(raw, "alt_speed_time_enabled", defaults.scheduler_enabled),
        minute_begin: minute("alt_speed_time_begin", defaults.minute_begin),
        minute_end: minute("alt_speed_time_end", defaults.minute_end),
        weekdays: (number(raw, "alt_speed_time_day", u64::from(defaults.weekdays)) & 127) as u8,
        download_kbps: number(raw, "alt_speed_down", defaults.download_kbps),
        upload_kbps: number(raw, "alt_speed_up", defaults.upload_kbps),
    }
}

pub fn speed_limits(raw: &Value) -> Limits {
    let limit =
        |value, key| flag(raw, key, false).then(|| number(raw, value, 100).saturating_mul(1000));
    Limits {
        download: limit("speed_limit_down", "speed_limit_down_enabled"),
        upload: limit("speed_limit_up", "speed_limit_up_enabled"),
    }
}

pub fn flag(raw: &Value, key: &str, default: bool) -> bool {
    raw.get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn number(raw: &Value, key: &str, default: u64) -> u64 {
    raw.get(key).and_then(Value::as_u64).unwrap_or(default)
}

fn count(raw: &Value, key: &str, default: usize) -> usize {
    raw.get(key)
        .and_then(Value::as_u64)
        .and_then(|v| usize::try_from(v).ok())
        .unwrap_or(default)
}
