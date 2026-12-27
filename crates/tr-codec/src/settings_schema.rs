use serde_json::{Value, json};

use crate::CodecError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingType {
    Bool,
    Uint,
    Int,
    Double,
    Str,
    StrOrNull,
    Array,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SettingDefault {
    Bool(bool),
    Uint(u64),
    Int(i64),
    Double(f64),
    Str(&'static str),
    Null,
    StrArray(&'static [&'static str]),
    RuntimeXdgDownloads,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingSource {
    Session,
    RpcServer,
    AltSpeeds,
    Daemon,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettingSpec {
    pub key: &'static str,
    pub legacy_key: &'static str,
    pub ty: SettingType,
    pub default: SettingDefault,
    pub source: SettingSource,
    pub daemon_default: Option<SettingDefault>,
}

impl SettingDefault {
    pub fn to_json(self) -> Option<Value> {
        match self {
            Self::Bool(b) => Some(json!(b)),
            Self::Uint(u) => Some(json!(u)),
            Self::Int(i) => Some(json!(i)),
            Self::Double(d) => Some(json!(d)),
            Self::Str(s) => Some(json!(s)),
            Self::Null => Some(Value::Null),
            Self::StrArray(arr) => Some(json!(arr)),
            Self::RuntimeXdgDownloads => None,
        }
    }
}

impl SettingSpec {
    pub const fn effective_default(&self, is_daemon: bool) -> SettingDefault {
        match (is_daemon, self.daemon_default) {
            (true, Some(d)) => d,
            _ => self.default,
        }
    }
}

pub struct SettingsSchema {
    specs: &'static [SettingSpec; 87],
}

static CANONICAL: SettingsSchema = SettingsSchema { specs: &SPECS };

impl SettingsSchema {
    pub fn canonical() -> &'static Self {
        &CANONICAL
    }

    pub fn specs(&self) -> &'static [SettingSpec] {
        self.specs
    }

    pub fn lookup(&self, key: &str) -> Option<&'static SettingSpec> {
        self.specs
            .iter()
            .find(|s| s.key == key || s.legacy_key == key)
    }

    pub fn validate_env(&self, key: &str, raw: &str) -> Result<(&'static str, Value), CodecError> {
        let lower = key.to_ascii_lowercase();
        let spec = self
            .lookup(&lower)
            .ok_or_else(|| CodecError::Invalid(format!("unknown setting key: {key}")))?;
        let val = match spec.ty {
            T::Str => Value::String(raw.to_owned()),
            T::StrOrNull if raw == "null" => Value::Null,
            T::StrOrNull => Value::String(raw.to_owned()),
            ty => parse_typed_json(spec.key, ty, raw)?,
        };
        Ok((spec.key, val))
    }
}

fn parse_prealloc(s: &str) -> Option<i64> {
    match s.trim().to_ascii_lowercase().as_str() {
        "off" | "none" => Some(0),
        "fast" | "sparse" => Some(1),
        "full" => Some(2),
        _ => None,
    }
}

fn parse_msg_level(s: &str) -> Option<i64> {
    match s.trim().to_ascii_lowercase().as_str() {
        "off" | "none" => Some(0),
        "critical" => Some(1),
        "error" => Some(2),
        "warn" | "warning" => Some(3),
        "info" => Some(4),
        "debug" => Some(5),
        "trace" => Some(6),
        _ => None,
    }
}

/// Coerces valid Transmission 3.x / 4.1.4 dual-type `settings.json` values to canonical schema types.
pub fn normalize_setting_value(key: &str, value: &mut Value) {
    let Some(spec) = SettingsSchema::canonical().lookup(key) else {
        return;
    };
    let (iv, uv) = (value.as_i64(), value.as_u64());
    let next = match spec.key {
        "umask" => uv
            .filter(|&n| n <= 0o777)
            .map(|n| Value::String(format!("{n:03o}"))),
        "rpc_socket_mode" => uv
            .filter(|&n| n <= 0o7777)
            .map(|n| Value::String(format!("{n:04o}"))),
        "preallocation" => value.as_str().and_then(parse_prealloc).map(Value::from),
        "message_level" => value.as_str().and_then(parse_msg_level).map(Value::from),
        "torrent_added_verify_mode" => match iv {
            Some(0) => Some(Value::String("fast".into())),
            Some(1) => Some(Value::String("full".into())),
            _ => None,
        },
        "peer_socket_diffserv" => uv
            .filter(|&n| n <= 255)
            .map(|n| Value::String(n.to_string())),
        "preferred_transports" => value
            .as_str()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|t| matches!(t.as_str(), "utp" | "tcp"))
            .or_else(|| match iv {
                Some(0) => Some("utp".into()),
                Some(1) => Some("tcp".into()),
                _ => None,
            })
            .map(|t| Value::Array(vec![Value::String(t)])),
        _ => None,
    };
    if let Some(v) = next {
        *value = v;
    }
}

fn parse_typed_json(key: &'static str, ty: SettingType, raw: &str) -> Result<Value, CodecError> {
    let mut val = match serde_json::from_slice::<Value>(raw.as_bytes()) {
        Ok(v) => v,
        Err(_) => Value::String(raw.to_owned()),
    };
    normalize_setting_value(key, &mut val);
    let ok = match (&val, ty) {
        (Value::Bool(_), T::Bool) | (Value::Array(_), T::Array) | (Value::Number(_), T::Double) => {
            true
        }
        (Value::Number(n), T::Uint) => n.is_u64(),
        (Value::Number(n), T::Int) => n.is_i64() || n.is_u64(),
        _ => false,
    };
    if ok {
        Ok(val)
    } else {
        Err(CodecError::Invalid(format!("wrong type for {key}: {raw}")))
    }
}

use SettingDefault as D;
use SettingSource as S;
use SettingType as T;

macro_rules! specs {
    ($(($k:expr, $l:expr, $t:expr, $d:expr, $s:expr, $dd:expr)),* $(,)?) => {
        [$(SettingSpec { key: $k, legacy_key: $l, ty: $t, default: $d, source: $s, daemon_default: $dd }),*]
    };
}

static SPECS: [SettingSpec; 87] = specs! {
    ("announce_ip", "announce-ip", T::Str, D::Str(""), S::Session, None),
    ("announce_ip_enabled", "announce-ip-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("bind_address_ipv4", "bind-address-ipv4", T::Str, D::Str(""), S::Session, None),
    ("bind_address_ipv6", "bind-address-ipv6", T::Str, D::Str(""), S::Session, None),
    ("blocklist_enabled", "blocklist-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("blocklist_url", "blocklist-url", T::Str, D::Str("http://www.example.com/blocklist"), S::Session, None),
    ("cache_size_mib", "cache-size-mb", T::Uint, D::Uint(4), S::Session, None),
    ("default_trackers", "default-trackers", T::Str, D::Str(""), S::Session, None),
    ("dht_enabled", "dht-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("download_dir", "download-dir", T::Str, D::RuntimeXdgDownloads, S::Session, None),
    ("download_queue_enabled", "download-queue-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("download_queue_size", "download-queue-size", T::Uint, D::Uint(50), S::Session, None),
    ("encryption", "encryption", T::Str, D::Str("preferred"), S::Session, None),
    ("idle_seeding_limit", "idle-seeding-limit", T::Uint, D::Uint(30), S::Session, None),
    ("idle_seeding_limit_enabled", "idle-seeding-limit-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("incomplete_dir", "incomplete-dir", T::Str, D::RuntimeXdgDownloads, S::Session, None),
    ("incomplete_dir_enabled", "incomplete-dir-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("lpd_enabled", "lpd-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("message_level", "message-level", T::Int, D::Int(4), S::Session, None),
    ("peer_congestion_algorithm", "peer-congestion-algorithm", T::Str, D::Str(""), S::Session, None),
    ("peer_limit_global", "peer-limit-global", T::Uint, D::Uint(2000), S::Session, None),
    ("peer_limit_per_torrent", "peer-limit-per-torrent", T::Uint, D::Uint(100), S::Session, None),
    ("peer_port", "peer-port", T::Uint, D::Uint(51413), S::Session, None),
    ("peer_port_random_high", "peer-port-random-high", T::Uint, D::Uint(65535), S::Session, None),
    ("peer_port_random_low", "peer-port-random-low", T::Uint, D::Uint(49152), S::Session, None),
    ("peer_port_random_on_start", "peer-port-random-on-start", T::Bool, D::Bool(false), S::Session, None),
    ("peer_socket_diffserv", "peer-socket-tos", T::Str, D::Str("le"), S::Session, None),
    ("pex_enabled", "pex-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("port_forwarding_enabled", "port-forwarding-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("preallocation", "preallocation", T::Int, D::Int(1), S::Session, None),
    ("preferred_transports", "preferred_transports", T::Array, D::StrArray(&["utp", "tcp"]), S::Session, None),
    ("proxy_url", "proxy_url", T::StrOrNull, D::Null, S::Session, None),
    ("queue_stalled_enabled", "queue-stalled-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("queue_stalled_minutes", "queue-stalled-minutes", T::Uint, D::Uint(30), S::Session, None),
    ("ratio_limit", "ratio-limit", T::Double, D::Double(2.0), S::Session, None),
    ("ratio_limit_enabled", "ratio-limit-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("rename_partial_files", "rename-partial-files", T::Bool, D::Bool(true), S::Session, None),
    ("reqq", "reqq", T::Uint, D::Uint(2000), S::Session, None),
    ("scrape_paused_torrents_enabled", "scrape-paused-torrents-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("script_torrent_added_enabled", "script-torrent-added-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("script_torrent_added_filename", "script-torrent-added-filename", T::Str, D::Str(""), S::Session, None),
    ("script_torrent_done_enabled", "script-torrent-done-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("script_torrent_done_filename", "script-torrent-done-filename", T::Str, D::Str(""), S::Session, None),
    ("script_torrent_done_seeding_enabled", "script-torrent-done-seeding-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("script_torrent_done_seeding_filename", "script-torrent-done-seeding-filename", T::Str, D::Str(""), S::Session, None),
    ("seed_queue_enabled", "seed-queue-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("seed_queue_size", "seed-queue-size", T::Uint, D::Uint(10), S::Session, None),
    ("sequential_download", "sequential_download", T::Bool, D::Bool(false), S::Session, None),
    ("sleep_per_seconds_during_verify", "sleep-per-seconds-during-verify", T::Int, D::Int(100), S::Session, None),
    ("speed_limit_down", "speed-limit-down", T::Uint, D::Uint(100), S::Session, None),
    ("speed_limit_down_enabled", "speed-limit-down-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("speed_limit_up", "speed-limit-up", T::Uint, D::Uint(100), S::Session, None),
    ("speed_limit_up_enabled", "speed-limit-up-enabled", T::Bool, D::Bool(false), S::Session, None),
    ("start_added_torrents", "start-added-torrents", T::Bool, D::Bool(true), S::Session, None),
    ("tcp_enabled", "tcp-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("torrent_added_verify_mode", "torrent-added-verify-mode", T::Str, D::Str("fast"), S::Session, None),
    ("torrent_complete_verify_enabled", "torrent_complete_verify_enabled", T::Bool, D::Bool(false), S::Session, None),
    ("trash_original_torrent_files", "trash-original-torrent-files", T::Bool, D::Bool(false), S::Session, None),
    ("umask", "umask", T::Str, D::Str("022"), S::Session, None),
    ("upload_slots_per_torrent", "upload-slots-per-torrent", T::Uint, D::Uint(8), S::Session, None),
    ("utp_enabled", "utp-enabled", T::Bool, D::Bool(true), S::Session, None),
    ("anti_brute_force_enabled", "anti-brute-force-enabled", T::Bool, D::Bool(false), S::RpcServer, None),
    ("anti_brute_force_threshold", "anti-brute-force-threshold", T::Uint, D::Uint(100), S::RpcServer, None),
    ("rpc_authentication_required", "rpc-authentication-required", T::Bool, D::Bool(false), S::RpcServer, None),
    ("rpc_bind_address", "rpc-bind-address", T::Str, D::Str("0.0.0.0"), S::RpcServer, None),
    ("rpc_enabled", "rpc-enabled", T::Bool, D::Bool(false), S::RpcServer, Some(D::Bool(true))),
    ("rpc_host_whitelist", "rpc-host-whitelist", T::Str, D::Str(""), S::RpcServer, None),
    ("rpc_host_whitelist_enabled", "rpc-host-whitelist-enabled", T::Bool, D::Bool(true), S::RpcServer, None),
    ("rpc_port", "rpc-port", T::Uint, D::Uint(9091), S::RpcServer, None),
    ("rpc_password", "rpc-password", T::Str, D::Str(""), S::RpcServer, None),
    ("rpc_socket_mode", "rpc-socket-mode", T::Str, D::Str("0750"), S::RpcServer, None),
    ("rpc_url", "rpc-url", T::Str, D::Str("/transmission/"), S::RpcServer, None),
    ("rpc_username", "rpc-username", T::Str, D::Str(""), S::RpcServer, None),
    ("rpc_whitelist", "rpc-whitelist", T::Str, D::Str("127.0.0.1,::1"), S::RpcServer, None),
    ("rpc_whitelist_enabled", "rpc-whitelist-enabled", T::Bool, D::Bool(true), S::RpcServer, None),
    ("alt_speed_enabled", "alt-speed-enabled", T::Bool, D::Bool(false), S::AltSpeeds, None),
    ("alt_speed_up", "alt-speed-up", T::Uint, D::Uint(50), S::AltSpeeds, None),
    ("alt_speed_down", "alt-speed-down", T::Uint, D::Uint(50), S::AltSpeeds, None),
    ("alt_speed_time_enabled", "alt-speed-time-enabled", T::Bool, D::Bool(false), S::AltSpeeds, None),
    ("alt_speed_time_day", "alt-speed-time-day", T::Uint, D::Uint(127), S::AltSpeeds, None),
    ("alt_speed_time_begin", "alt-speed-time-begin", T::Uint, D::Uint(540), S::AltSpeeds, None),
    ("alt_speed_time_end", "alt-speed-time-end", T::Uint, D::Uint(1020), S::AltSpeeds, None),
    ("watch_dir", "watch-dir", T::Str, D::Str(""), S::Daemon, None),
    ("watch_dir_enabled", "watch-dir-enabled", T::Bool, D::Bool(false), S::Daemon, None),
    ("watch_dir_force_generic", "watch-dir-force-generic", T::Bool, D::Bool(false), S::Daemon, None),
    ("start_paused", "start_paused", T::Bool, D::Bool(false), S::Daemon, None),
    ("pidfile", "pidfile", T::Str, D::Str(""), S::Daemon, None),
};
