#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::error::Error;

use serde_json::{Value, json};
use tr_codec::compat::rpc_keys::{RPC_KEYS, lookup_rpc};
use tr_codec::compat::session_keys::{SESSION_KEYS, lookup_session};
use tr_codec::compat::{Style, convert_jsonrpc, guess_error_code};
use tr_codec::rpc_types::{RpcErrorCode, is_valid_id, lookup_method};
use tr_codec::settings_schema::SettingsSchema;

#[path = "compat/rpc_vectors.rs"]
mod rpc_vectors;

#[test]
fn rpc_dialect_fixtures() -> Result<(), Box<dyn Error>> {
    for (case, legacy, current) in rpc_vectors::PAIRS {
        let legacy: Value = serde_json::from_str(legacy)?;
        let current: Value = serde_json::from_str(current)?;
        for source in [&legacy, &current] {
            assert_eq!(
                convert_jsonrpc(source.clone(), Style::Tr4)?,
                legacy,
                "{case}"
            );
            assert_eq!(
                convert_jsonrpc(source.clone(), Style::Tr5)?,
                current,
                "{case}"
            );
        }
    }
    let legacy = json!({"method": "session-stats", "tag": "0"});
    assert_eq!(convert_jsonrpc(legacy.clone(), Style::Tr4)?, legacy);
    assert_eq!(
        convert_jsonrpc(legacy, Style::Tr5)?,
        json!({"jsonrpc": "2.0", "method": "session_stats"})
    );
    Ok(())
}

#[test]
fn predefined_key_aliases_are_retrievable() {
    for (table, lookup) in [
        (RPC_KEYS.as_slice(), lookup_rpc as fn(&str) -> _),
        (SESSION_KEYS.as_slice(), lookup_session),
    ] {
        for (modern, legacy) in table.iter().copied() {
            assert_eq!(lookup(modern), Some((modern, legacy)));
            assert_eq!(lookup(legacy), Some((modern, legacy)));
        }
        assert_eq!(lookup("new_unregistered_quark"), None);
    }
}

#[test]
fn settings_schema_accepts_canonical_keys_and_typed_env_overrides() -> Result<(), Box<dyn Error>> {
    let schema = SettingsSchema::canonical();
    assert_eq!(schema.specs().len(), 87);
    let mut canonical = BTreeSet::new();
    let mut legacy = BTreeSet::new();
    for setting in schema.specs() {
        assert!(canonical.insert(setting.key));
        assert!(legacy.insert(setting.legacy_key));
        assert_eq!(schema.lookup(setting.key), Some(setting));
        assert_eq!(schema.lookup(setting.legacy_key), Some(setting));
    }
    for (key, raw, canonical, expected) in [
        ("DHT-ENABLED", "false", "dht_enabled", json!(false)),
        ("PEER_PORT", "51413", "peer_port", json!(51413)),
        ("RATIO_LIMIT", "2.5", "ratio_limit", json!(2.5)),
        ("MESSAGE_LEVEL", "-1", "message_level", json!(-1)),
        ("UMASK", "027", "umask", json!("027")),
        ("PROXY_URL", "null", "proxy_url", Value::Null),
        (
            "PROXY_URL",
            "socks5h://proxy:1080",
            "proxy_url",
            json!("socks5h://proxy:1080"),
        ),
        (
            "PREFERRED_TRANSPORTS",
            r#"["utp","tcp"]"#,
            "preferred_transports",
            json!(["utp", "tcp"]),
        ),
    ] {
        assert_eq!(schema.validate_env(key, raw)?, (canonical, expected));
    }
    for (key, raw) in [
        ("not_a_setting", "0"),
        ("dht_enabled", "1"),
        ("peer_port", "-1"),
        ("peer_port", "1.5"),
        ("ratio_limit", r#""2.5""#),
        ("preferred_transports", r#""utp,tcp""#),
    ] {
        assert!(schema.validate_env(key, raw).is_err(), "{key}={raw}");
    }
    Ok(())
}

#[test]
fn rpc_ids_methods_and_legacy_error_codes() {
    for id in [Value::Null, json!("id"), json!(0), json!(-1.5)] {
        assert!(is_valid_id(&id));
    }
    for id in [json!(false), json!([]), json!({})] {
        assert!(!is_valid_id(&id));
    }
    assert!(lookup_method("session_stats").is_some_and(|method| !method.is_async));
    assert!(lookup_method("port_test").is_some_and(|method| method.is_async));
    assert!(lookup_method("no_such_method").is_none());
    assert_eq!(RpcErrorCode::message_for_code(-32700), "Parse error");
    assert_eq!(RpcErrorCode::message_for_code(-32600), "Invalid Request");
    for (message, code) in [
        ("success", 0),
        ("Path is NOT ABSOLUTE", 3),
        ("couldn't fetch blocklist: 404", 8),
        ("couldn't save file", 5),
        ("couldn't test port: unknown error", 8),
        ("file index out of range", 6),
        ("invalid ip protocol", -32602),
        ("invalid or corrupt torrent", 9),
        ("Invalid tracker list", 2),
        ("labels cannot contain comma", -32602),
        ("no filename or metainfo specified", -32602),
        ("no location", -32602),
        ("torrent-rename-path requires 1 torrent", -32602),
        ("unrecognized info", 4),
        ("no method name", -32601),
        ("unmapped error", 0),
    ] {
        assert_eq!(guess_error_code(message), code, "{message}");
    }
}
