#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::{Value, json};
use tr_codec::crypto::ssha1::hash_with_salt;

use common::{Daemon, RPC, SESSION_ID, TestResult};

const OLD: (&str, &str) = ("Authorization", "Basic dXNlcjpwYXNz"); // user:pass
const NEW: (&str, &str) = ("Authorization", "Basic dXNlcjpyb3RhdGVk"); // user:rotated
const DONE: &str = "Settings reload complete";

/// Authenticated `session_get` through the real socket; returns the HTTP status.
fn session_get(daemon: &Daemon, auth: (&str, &str)) -> TestResult<u16> {
    let probe = daemon
        .endpoint
        .request("POST", RPC, "localhost", &[auth], b"")?;
    if probe.status != 409 {
        return Ok(probe.status);
    }
    let token = probe
        .header(SESSION_ID)
        .ok_or_else(|| io::Error::other("missing CSRF session"))?;
    let body = serde_json::to_vec(&json!({
        "jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}
    }))?;
    let reply = daemon.endpoint.request(
        "POST",
        RPC,
        "localhost",
        &[auth, (SESSION_ID, token)],
        &body,
    )?;
    Ok(reply.status)
}

fn reload(daemon: &Daemon, password: &str, whitelist: &str, nth: usize) -> TestResult {
    let path = daemon.directory.join("settings.json");
    let mut settings: Value = serde_json::from_slice(&fs::read(&path)?)?;
    let object = settings
        .as_object_mut()
        .ok_or_else(|| io::Error::other("settings must be an object"))?;
    object.insert("rpc_password".into(), json!(hash_with_salt(password, "s")));
    object.insert("rpc_whitelist".into(), json!(whitelist));
    fs::write(path, settings.to_string())?;
    daemon.signal(Signal::SIGHUP)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let logged = fs::read_to_string(daemon.directory.join("daemon.log")).unwrap_or_default();
        if logged.matches(DONE).count() >= nth {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other(format!("reload timed out: {logged}")).into());
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

// Guards 8f625acc4: SIGHUP must re-apply rpc password and whitelist to the live gate.
#[test]
fn persona_rotated_password_and_tightened_whitelist_apply_on_sighup() -> TestResult {
    let mut daemon = Daemon::start(
        "persona-reload-auth",
        &json!({
            "rpc_authentication_required":true, "rpc_username":"user",
            "rpc_password":hash_with_salt("pass", "s"),
            "rpc_whitelist_enabled":true, "rpc_whitelist":"127.0.0.1,10.9.9.9"
        }),
        false,
    )?;
    assert_eq!(session_get(&daemon, OLD)?, 200);
    assert_eq!(session_get(&daemon, NEW)?, 401);

    reload(&daemon, "rotated", "127.0.0.1", 1)?;
    assert_eq!(
        session_get(&daemon, OLD)?,
        401,
        "revoked password still valid"
    );
    assert_eq!(session_get(&daemon, NEW)?, 200);

    reload(&daemon, "rotated", "10.9.9.9", 2)?;
    assert_eq!(
        session_get(&daemon, NEW)?,
        403,
        "dropped whitelist entry still passes"
    );
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}
