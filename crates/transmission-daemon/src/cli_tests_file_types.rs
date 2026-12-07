use std::path::Path;

use serde_json::{Map, Value, json};

use super::{TestResult, settings};
use crate::cli::{Cli, CliError};

type Merged = (Map<String, Value>, Vec<String>);

fn with_file(key: &str, value: Value) -> Result<Merged, CliError> {
    Cli::default().merged_settings(
        Map::from_iter([(key.to_owned(), value)]),
        [],
        Path::new("/home/test/Downloads"),
    )
}

#[test]
fn wrong_typed_file_value_warns_and_defaults() -> TestResult {
    for (bad, kind) in [
        (json!("51413"), "string"),
        (json!(true), "boolean"),
        (json!(null), "null"),
    ] {
        let (merged, warnings) = with_file("peer-port", bad)?;
        assert_eq!(merged.get("peer_port"), Some(&json!(51413)));
        assert_eq!(
            warnings,
            [format!(
                "Ignoring wrong-typed value for peer-port in settings.json: expected number, got {kind}; using default"
            )]
        );
    }
    let (merged, warnings) = with_file("peer-port", json!(70000))?;
    assert_eq!(merged.get("peer_port"), Some(&json!(70000)));
    assert!(warnings.is_empty());
    let (merged, warnings) = with_file("x-unknown", json!("keep"))?;
    assert_eq!(merged.get("x-unknown"), Some(&json!("keep")));
    assert!(warnings.is_empty());
    Ok(())
}

#[test]
fn numeric_and_integral_file_values_still_load() -> TestResult {
    for good in [json!(51413), json!(51413.0)] {
        let merged = settings(&[], Map::from_iter([("peer-port".to_owned(), good)]), &[])?;
        assert_eq!(
            merged.get("peer_port").and_then(Value::as_f64),
            Some(51413.0)
        );
    }
    Ok(())
}

#[test]
fn wrong_typed_warnings_never_contain_values() -> TestResult {
    const MARKER: &str = "SYNTHETIC_SECRET_MARKER";
    for (key, bad) in [
        ("rpc-password", json!([MARKER])),
        ("rpc-password", json!({"k": MARKER})),
        ("peer-port", json!(MARKER)),
        ("rpc-username", json!([MARKER])),
    ] {
        let (merged, warnings) = with_file(key, bad)?;
        assert_eq!(warnings.len(), 1);
        let text = warnings.join("\n");
        assert!(!text.contains(MARKER), "value leaked: {text}");
        assert!(
            text.contains(key) && text.ends_with("using default"),
            "{text}"
        );
        assert!(!format!("{merged:?}").contains(MARKER));
    }
    let (merged, _) = with_file("rpc-password", json!([MARKER]))?;
    assert_eq!(merged.get("rpc_password"), Some(&json!("")));
    Ok(())
}

#[test]
fn dual_type_settings_and_rpc_socket_mode() -> TestResult {
    let raw = r#"{"umask":18,"rpc-socket-mode":488,"preallocation":"fast","message-level":"warn",
        "torrent-added-verify-mode":1,"peer-socket-tos":32,"preferred_transports":"utp"}"#;
    let dual = tr_codec::json::state_files::parse_settings(raw.as_bytes())?;
    let (merged, warnings) =
        Cli::default().merged_settings(dual, [], Path::new("/home/test/Downloads"))?;
    assert!(warnings.is_empty(), "{warnings:?}");
    for (k, v) in [
        ("umask", json!("022")),
        ("rpc_socket_mode", json!("0750")),
        ("preallocation", json!(1)),
        ("message_level", json!(3)),
        ("torrent_added_verify_mode", json!("full")),
        ("peer_socket_diffserv", json!("32")),
        ("preferred_transports", json!(["utp"])),
    ] {
        assert_eq!(merged.get(k), Some(&v), "{k}");
    }
    let rpc_num = crate::rpc::RpcSettings::from_settings(
        &Map::from_iter([("rpc_socket_mode".into(), json!(0o750))]),
        tr_engine::PrivacyProfile::UpstreamCompat,
    )?;
    assert_eq!(rpc_num.socket_mode, 0o750);
    Ok(())
}
