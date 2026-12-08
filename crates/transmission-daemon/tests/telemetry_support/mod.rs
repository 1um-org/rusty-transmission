//! Shared helpers for the telemetry integration tests.

pub mod schema;

use std::collections::BTreeMap;
use std::process::{Command, Output};
use std::time::UNIX_EPOCH;
use std::{fs, path::Path};

use serde_json::{Value, json};
use tr_codec::crypto::ssha1::hash_with_salt;

use crate::common::{Daemon, Response, SESSION_ID, TestResult};

pub const PATH: &str = "/transmission/telemetry";
pub const PASS: &str = "pii-secret-pass-8b4d";
pub const BASIC: &str = "Basic dXNlcjpwaWktc2VjcmV0LXBhc3MtOGI0ZA==";

pub fn auth_settings(peer_port: u16) -> Value {
    json!({
        "rpc_authentication_required": true, "rpc_username": "user", "peer_port": peer_port,
        "rpc_password": hash_with_salt(PASS, "testSalt"),
    })
}

/// Overlays `extra` object keys onto `base`.
pub fn merged(mut base: Value, extra: Value) -> Value {
    if let (Some(map), Value::Object(more)) = (base.as_object_mut(), extra) {
        map.extend(more);
    }
    base
}

pub type Creds<'a> = (Option<&'a str>, Option<&'a str>);

pub fn send(d: &Daemon, m: &str, p: &str, host: &str, c: Creds, b: &[u8]) -> TestResult<Response> {
    let mut h = Vec::new();
    h.extend(c.0.map(|a| ("Authorization", a)));
    h.extend(c.1.map(|t| (SESSION_ID, t)));
    d.endpoint.request(m, p, host, &h, b)
}

pub fn get(d: &Daemon, host: &str, auth: Option<&str>, tok: Option<&str>) -> TestResult<Response> {
    send(d, "GET", PATH, host, (auth, tok), b"")
}

pub fn csrf(r: &Response) -> TestResult<String> {
    assert_eq!(r.status, 409);
    Ok(r.header(SESSION_ID).ok_or("missing session id")?.to_owned())
}

pub fn ok_json(r: &Response) -> TestResult<(String, Value)> {
    assert_eq!(r.status, 200);
    let ctype = r.header("content-type").unwrap_or_default();
    assert!(ctype.starts_with("application/json"), "{ctype}");
    assert_eq!(r.header("cache-control"), Some("no-store"));
    Ok((String::from_utf8(r.body.clone())?, r.json()?))
}

pub fn assert_no_store(r: &Response) {
    assert_eq!(
        r.header("cache-control"),
        Some("no-store"),
        "status {}",
        r.status
    );
}

pub fn telemetry(d: &Daemon, auth: Option<&str>) -> TestResult<(String, Value)> {
    let token = csrf(&get(d, "localhost", auth, None)?)?;
    ok_json(&get(d, "localhost", auth, Some(&token))?)
}

pub fn rpc(d: &Daemon, auth: Option<&str>, method: &str, params: &Value) -> TestResult<Value> {
    let post = |token, body: &[u8]| {
        send(
            d,
            "POST",
            crate::common::RPC,
            "localhost",
            (auth, token),
            body,
        )
    };
    let token = csrf(&post(None, b"")?)?;
    let body = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
    let r = post(Some(&token), &serde_json::to_vec(&body)?)?;
    assert_eq!(r.status, 200);
    let v = r.json()?;
    assert!(v.get("error").is_none(), "{method}: {v}");
    Ok(v)
}

/// Exact bytes plus size/mtime of every file under `dir`, excluding harness-owned logs.
pub type Snapshot = BTreeMap<String, (Vec<u8>, u64, Option<std::time::Duration>)>;

pub fn snapshot(dir: &Path) -> TestResult<Snapshot> {
    let (mut out, mut stack) = (Snapshot::new(), vec![dir.to_path_buf()]);
    while let Some(cur) = stack.pop() {
        for entry in fs::read_dir(&cur)? {
            let path = entry?.path();
            let rel = path.strip_prefix(dir)?.display().to_string();
            let meta = fs::symlink_metadata(&path)?;
            if meta.is_dir() {
                out.insert(rel, (Vec::new(), 0, None));
                stack.push(path);
            } else if !meta.is_file() {
                out.insert(rel, (Vec::new(), 0, None)); // socket/symlink: name only
            } else if !matches!(rel.as_str(), "daemon.log" | "stderr.log") {
                let mtime = meta.modified()?.duration_since(UNIX_EPOCH).ok();
                out.insert(rel, (fs::read(&path)?, meta.len(), mtime));
            }
        }
    }
    Ok(out)
}

pub fn n(v: &Value, ptr: &str) -> u64 {
    match v.pointer(ptr) {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_u64).sum(),
        other => other.and_then(Value::as_u64).unwrap_or(0),
    }
}

pub fn assert_no_pii(raw: &str, sentinels: &[&str]) {
    let hay = raw.to_ascii_lowercase();
    let leaked = sentinels
        .iter()
        .find(|s| hay.contains(&s.to_ascii_lowercase()));
    assert!(leaked.is_none(), "PII leaked: {leaked:?}");
}

pub fn cli_output(d: &Daemon, auth: bool) -> TestResult<Output> {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
    cmd.env_clear()
        .args(["--telemetry", "-g"])
        .arg(&d.directory);
    if auth {
        cmd.env("TR_AUTH", format!("user:{PASS}"));
    }
    Ok(cmd.output()?)
}

pub fn cli(d: &Daemon, auth: bool) -> TestResult<Value> {
    let out = cli_output(d, auth)?;
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    Ok(serde_json::from_slice(&out.stdout)?)
}
