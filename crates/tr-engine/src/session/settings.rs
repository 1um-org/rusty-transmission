//! Live settings validation and guarded serialization.

use std::path::Path;

use tr_codec::InfoHash;
use tr_codec::compat::{Style, convert_incoming, convert_outgoing};
use tr_codec::json::Value;
use tr_codec::json::state_files::encode_settings;
use tr_codec::metainfo::AnnounceList;
use tr_codec::rpc_types::lookup_session_key;

use crate::bandwidth::{AltSpeedSettings, Direction, Limits};
use crate::disk::lock::{ConfigLock, write_settings_atomic};
use crate::error::EngineError;
use crate::seams::{ClockMode, EnvMode};
use crate::session::{EngineConfig, init::StartupState};
use crate::torrent::TorrentId;
use crate::torrent::queue::QueueConfig;

use settings_validate::{LOCKED, invalid, validate};

#[path = "settings_validate.rs"]
mod settings_validate;

pub struct SettingsChange {
    pub raw: Value,
    pub rebind: bool,
    pub network_flags_changed: bool,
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
    let (mut rebind, mut network) = (false, false);
    for (name, value) in patch {
        if !is_writable(name) {
            continue;
        }
        let key = match name.as_str() {
            "seed_ratio_limit" => "ratio_limit",
            "seed_ratio_limited" => "ratio_limit_enabled",
            key => key,
        };
        // Transmission 4.1.5's web UI calls "allowed" by its old name.
        let alias = (key == "encryption" && value.as_str() == Some("tolerated"))
            .then(|| Value::from("allowed"));
        let value = alias.as_ref().unwrap_or(value);
        if !validate(key, value) {
            return Err(invalid(key));
        }
        if config.profile.is_strict() && matches!(key, "download_dir" | "incomplete_dir") {
            let path = Path::new(value.as_str().ok_or_else(|| invalid(key))?);
            config.roots.validate(path)?;
        }
        rebind |= key == "peer_port" && values.get(key) != Some(value);
        network |= NETWORK_KEYS.contains(&key) && values.get(key) != Some(value);
        if key == "preferred_transports" && !patch.contains_key("utp_enabled") {
            let has_utp = value
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v.as_str() == Some("utp")));
            values.insert("utp_enabled".to_owned(), Value::Bool(has_utp));
        }
        if key == "utp_enabled"
            && !patch.contains_key("preferred_transports")
            && let Some(enable) = value.as_bool()
        {
            let mut list = values
                .get("preferred_transports")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_else(|| vec!["utp".into(), "tcp".into()]);
            if enable {
                if list.iter().all(|v| v.as_str() != Some("utp")) {
                    list.insert(0, "utp".into());
                }
            } else {
                list.retain(|v| v.as_str() != Some("utp"));
            }
            values.insert("preferred_transports".into(), Value::Array(list));
        }
        values.insert(key.to_owned(), value.clone());
    }
    Ok(SettingsChange {
        raw,
        rebind,
        network_flags_changed: network,
    })
}

/// Single writability source: the RPC session key table in `tr-codec`.
fn is_writable(name: &str) -> bool {
    lookup_session_key(name).is_some_and(|k| k.writable)
}

const NETWORK_KEYS: [&str; 6] = [
    "dht_enabled",
    "lpd_enabled",
    "port_forwarding_enabled",
    "peer_limit_global",
    "peer_limit_per_torrent",
    "upload_slots_per_torrent",
];

pub fn has_network_changes(prev: &Value, next: &Value) -> bool {
    NETWORK_KEYS.iter().any(|k| prev.get(k) != next.get(k))
}

/// Largest write cache honored from `cache_size_mib`.
pub const MAX_CACHE_SIZE_MIB: u64 = 512;

pub fn cache_size_mib(raw: &Value) -> u64 {
    number(raw, "cache_size_mib", 4).min(MAX_CACHE_SIZE_MIB)
}

pub fn peer_limit_per_torrent(raw: &Value) -> usize {
    count(raw, "peer_limit_per_torrent", 100)
}

pub fn upload_slots_per_torrent(raw: &Value) -> usize {
    count(raw, "upload_slots_per_torrent", 8)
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
) -> Vec<(TorrentId, InfoHash)> {
    let raw = change.raw;
    state.settings_dirty |= raw != config.raw_settings;
    let (old_cfg, new_cfg) = (state.torrents.queue_cfg, queue_config(&raw));
    state.torrents.queue_cfg = new_cfg;
    state
        .blocklist
        .set_enabled(flag(&raw, "blocklist_enabled", false));
    let previous = alt_settings(&config.raw_settings);
    let next = alt_settings(&raw);
    if previous != next {
        let only_active = AltSpeedSettings {
            is_active: previous.is_active,
            ..next
        } == previous;
        if only_active {
            state.alt_speeds.set_active(next.is_active, clock);
        } else {
            state.alt_speeds.load(next, clock);
        }
    }
    let ordinary = speed_limits(&raw);
    state.bandwidth.session = Limits {
        download: state.alt_speeds.active_limit(Direction::Download, ordinary),
        upload: state.alt_speeds.active_limit(Direction::Upload, ordinary),
    };
    config.raw_settings = raw;
    sync_alt_speeds(config, state);
    let tightened = |on: bool, was: bool, n: usize, o: usize| on && (!was || n < o);
    if tightened(
        new_cfg.download_queue_enabled,
        old_cfg.download_queue_enabled,
        new_cfg.download_queue_size,
        old_cfg.download_queue_size,
    ) || tightened(
        new_cfg.seed_queue_enabled,
        old_cfg.seed_queue_enabled,
        new_cfg.seed_queue_size,
        old_cfg.seed_queue_size,
    ) {
        return state.torrents.demote_excess_queued(clock.now_unix());
    }
    Vec::new()
}

pub(crate) fn merge_default_trackers(raw: &Value, list: &mut AnnounceList, is_private: bool) {
    if is_private {
        return;
    }
    let Some(text) = raw.get("default_trackers").and_then(Value::as_str) else {
        return;
    };
    for url in text
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(str::trim)
        .filter(|url| !url.is_empty())
    {
        list.add(url, list.next_tier());
    }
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

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
