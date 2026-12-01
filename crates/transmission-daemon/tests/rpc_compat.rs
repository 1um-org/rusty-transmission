#![forbid(unsafe_code)]

pub mod common;

use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::{Value, json};

use common::{Daemon, RPC, SESSION_ID, TestResult};

#[test]
fn tr4_and_tr5_project_the_same_rpc_version() -> TestResult {
    let mut daemon = Daemon::start("rpc-compat", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let modern = daemon.endpoint.call(
        &token,
        &json!({
            "jsonrpc":"2.0", "id":"modern", "method":"session_get",
            "params":{"fields":["rpc_version", "version", "session_id"]}
        }),
    )?;
    assert_eq!(modern.status, 200);
    let modern = modern.json()?;
    assert_eq!(modern.get("id"), Some(&json!("modern")));
    assert_eq!(modern.get("jsonrpc"), Some(&json!("2.0")));
    assert_eq!(modern.pointer("/result/session_id"), Some(&json!(token)));

    let legacy = daemon.endpoint.call(
        &token,
        &json!({"method":"session-get","tag":45,"arguments":{"fields":["rpc-version","version"]}}),
    )?;
    assert_eq!(legacy.status, 200);
    let legacy = legacy.json()?;
    assert_eq!(legacy.get("result"), Some(&json!("success")));
    assert_eq!(legacy.get("tag"), Some(&json!(45)));
    assert_eq!(
        legacy.pointer("/arguments/rpc-version"),
        modern.pointer("/result/rpc_version")
    );
    assert_eq!(
        legacy.pointer("/arguments/version"),
        modern.pointer("/result/version")
    );
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}

#[test]
fn batch_limits_notifications_and_gzip() -> TestResult {
    let daemon = Daemon::start("rpc-batch", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let notification = daemon
        .endpoint
        .call(&token, &json!({"jsonrpc":"2.0","method":"session_get"}))?;
    assert_eq!(notification.status, 204);
    assert!(notification.body.is_empty());

    let batch: Vec<_> = (0..256)
        .map(|id| json!({"jsonrpc":"2.0","id":id,"method":"session_get","params":{"fields":["version"]}}))
        .collect();
    let reply = daemon.endpoint.request(
        "POST",
        RPC,
        "localhost",
        &[(SESSION_ID, &token), ("Accept-Encoding", "gzip")],
        &serde_json::to_vec(&batch)?,
    )?;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.header("content-encoding"), Some("gzip"));
    assert_eq!(reply.header("vary"), Some("Accept-Encoding"));
    let decoded = tr_codec::gzip::decode_capped(&reply.body, 1024 * 1024)?;
    let replies: Vec<Value> = serde_json::from_slice(&decoded)?;
    assert_eq!(replies.len(), 256);
    assert!(replies.iter().zip(0..256).all(|(value, id)| {
        value.get("id") == Some(&json!(id)) && value.pointer("/result/version").is_some()
    }));

    let mut batch = batch;
    batch.push(json!({"jsonrpc":"2.0","id":256,"method":"session_get"}));
    for invalid in [json!([]), json!(batch)] {
        let reply = daemon.endpoint.call(&token, &invalid)?;
        assert_eq!(reply.status, 200);
        let reply = reply.json()?;
        assert_eq!(reply.pointer("/error/code"), Some(&json!(-32600)));
        assert_eq!(reply.get("id"), Some(&Value::Null));
    }
    Ok(())
}

#[test]
fn torrent_get_preserves_http_success_for_rpc_errors_and_formats() -> TestResult {
    let daemon = Daemon::start("rpc-torrents", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    for (params, expected) in [
        (json!({"fields":["id","name"]}), json!([])),
        (
            json!({"fields":["id","name"],"format":"table"}),
            json!([["id", "name"]]),
        ),
    ] {
        let reply = daemon.endpoint.call(
            &token,
            &json!({"jsonrpc":"2.0", "method":"torrent_get", "id":1, "params":params}),
        )?;
        assert_eq!(reply.status, 200);
        assert_eq!(reply.json()?.pointer("/result/torrents"), Some(&expected));
    }
    let reply = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0", "method":"torrent_get", "id":2, "params":{"fields":[]}}),
    )?;
    assert_eq!(reply.status, 200);
    assert_eq!(reply.json()?.pointer("/error/code"), Some(&json!(-32602)));
    Ok(())
}

#[test]
fn vpn_strict_locks_session_settings_and_storage_roots() -> TestResult {
    let mut daemon = Daemon::start_with_env(
        "rpc-strict",
        &json!({}),
        false,
        &[("TR_PRIVACY_PROFILE", "vpn-strict")],
    )?;
    let token = daemon.endpoint.session()?;
    let initial = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":0,"method":"session_get","params":{"fields":["download_dir"]}}),
    )?;
    assert_eq!(initial.status, 200);
    let download_dir = initial.json()?.pointer("/result/download_dir").cloned();
    assert!(download_dir.is_some());

    for (id, (key, value)) in [
        ("dht_enabled", json!(true)),
        ("lpd_enabled", json!(true)),
        ("port_forwarding_enabled", json!(true)),
        ("blocklist_url", json!("https://example.test/list")),
        ("script_torrent_added_enabled", json!(true)),
        ("script_torrent_done_filename", json!("/tmp/done.sh")),
    ]
    .into_iter()
    .enumerate()
    {
        let reply = daemon.endpoint.call(
            &token,
            &json!({"jsonrpc":"2.0","id":id,"method":"session_set","params":{key:value}}),
        )?;
        assert_eq!(reply.status, 200);
        let body = reply.json()?;
        assert_eq!(body.pointer("/error/code"), Some(&json!(-32602)), "{body}");
        assert!(
            body.pointer("/error/data/error_string")
                .and_then(Value::as_str)
                .is_some_and(|text| text.contains("locked")),
            "{key}: {body}"
        );
    }

    let sibling = daemon.directory.with_file_name("outside-storage-root");
    for (id, (key, path)) in [
        ("download_dir", sibling.to_string_lossy().into_owned()),
        ("download_dir", "/etc".to_owned()),
        ("incomplete_dir", "/etc".to_owned()),
    ]
    .into_iter()
    .enumerate()
    {
        let reply = daemon.endpoint.call(
            &token,
            &json!({"jsonrpc":"2.0","id":id,"method":"session_set","params":{key:path}}),
        )?;
        assert_eq!(reply.status, 200);
        assert_eq!(reply.json()?.pointer("/error/code"), Some(&json!(-32602)));
    }

    let writable = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":99,"method":"session_set","params":{"speed_limit_down":42}}),
    )?;
    assert_eq!(writable.status, 200);
    assert!(writable.json()?.get("error").is_none());

    let after = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":100,"method":"session_get","params":{"fields":["download_dir","speed_limit_down"]}}),
    )?;
    assert_eq!(after.status, 200);
    let after = after.json()?;
    assert_eq!(after.pointer("/result/download_dir"), download_dir.as_ref());
    assert_eq!(after.pointer("/result/speed_limit_down"), Some(&json!(42)));
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}
