//! Writable setting keys and per-key value validation.

use std::path::Path;

use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::settings_schema::{SettingType, SettingsSchema};

use crate::error::EngineError;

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

#[cfg(test)]
mod tests {
    use tr_codec::json::Value;
    use tr_codec::rpc_types::SESSION_GET_KEYS;
    use tr_codec::settings_schema::SettingsSchema;

    use super::validate;
    use crate::session::settings::is_writable;

    /// `prepare` renames these wire keys before validating them.
    fn stored_key(name: &str) -> &str {
        match name {
            "seed_ratio_limit" => "ratio_limit",
            "seed_ratio_limited" => "ratio_limit_enabled",
            key => key,
        }
    }

    #[test]
    fn settings_every_writable_key_has_schema_and_rejects_object_values() {
        for spec in SESSION_GET_KEYS.iter().filter(|s| s.writable) {
            let key = stored_key(spec.name);
            assert!(
                SettingsSchema::canonical().lookup(key).is_some(),
                "writable key {} has no schema entry, so validate would reject it silently",
                spec.name
            );
            assert!(
                !validate(key, &Value::Object(Default::default())),
                "writable key {} accepted an object value",
                spec.name
            );
        }
    }

    #[test]
    fn settings_writability_comes_from_session_key_table() {
        assert!(is_writable("alt_speed_down"));
        assert!(is_writable("seed_ratio_limit"));
        assert!(!is_writable("blocklist_size"));
        assert!(!is_writable("rpc_version"));
        assert!(!is_writable("not_a_session_key"));
    }
}
