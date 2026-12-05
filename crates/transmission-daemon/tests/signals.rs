#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::{Value, json};
use tr_codec::InfoHash;
use tr_codec::json::state_files::{parse_queue_json, parse_stats_json};
use tr_codec::resume::{decode, resume_filename};
use tr_engine::{EngineError, acquire_config_lock_with_timeout};

use common::{Daemon, TestResult};

const HASH: &str = "0123456789012345678901234567890123456789";

#[test]
fn sighup_reloads_settings_local_blocklist_and_rotates_log() -> TestResult {
    let mut daemon = Daemon::start_with_env(
        "signals-reload",
        &json!({"blocklist_enabled":true,"speed_limit_down":17}),
        false,
        &[("tr_setting_speed_limit_down", "999")],
    )?;
    let token = daemon.endpoint.session()?;
    assert_eq!(
        session_settings(&daemon, &token)?,
        json!({"speed_limit_down":17,"blocklist_size":0})
    );

    let settings = daemon.directory.join("settings.json");
    let mut next: Value = serde_json::from_slice(&fs::read(&settings)?)?;
    next.as_object_mut()
        .ok_or_else(|| io::Error::other("settings must be an object"))?
        .insert("speed_limit_down".into(), json!(73));
    fs::write(settings, next.to_string())?;
    fs::write(
        daemon.directory.join("blocklists/local.txt"),
        b"fixture:192.0.2.10-192.0.2.12\n",
    )?;
    let logfile = daemon.directory.join("daemon.log");
    let rotated = daemon.directory.join("daemon.log.1");
    fs::rename(&logfile, &rotated)?;
    daemon.signal(Signal::SIGHUP)?;

    let deadline = Instant::now() + Duration::from_secs(5);
    let expected = json!({"speed_limit_down":73,"blocklist_size":1});
    loop {
        let observed = session_settings(&daemon, &token)?;
        let logged = fs::read_to_string(&logfile).unwrap_or_default();
        if observed == expected
            && logged.contains("Settings reload complete")
            && logged.contains("Ignoring mixed-case setting environment name")
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other(format!("reload timed out: {observed} {logged}")).into());
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    assert!(!fs::read_to_string(rotated)?.contains("Settings reload complete"));
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}

fn session_settings(daemon: &Daemon, token: &str) -> TestResult<Value> {
    let response = daemon.endpoint.call(
        token,
        &json!({
            "method":"session_get", "id":1, "jsonrpc":"2.0",
            "params":{"fields":["speed_limit_down","blocklist_size"]}
        }),
    )?;
    assert_eq!(response.status, 200);
    let mut json = response.json()?;
    Ok(json
        .get_mut("result")
        .ok_or_else(|| io::Error::other("missing settings"))?
        .take())
}

#[test]
fn sigterm_saves_queue_stats_resume_then_releases_the_lock() -> TestResult {
    let mut daemon = Daemon::start("signals-stop", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let pidfile = daemon.directory.join("daemon.pid");
    assert!(fs::read_to_string(&pidfile)?.trim().parse::<u32>()? > 0);
    let response = daemon.endpoint.call(
        &token,
        &json!({
            "jsonrpc":"2.0","id":1,"method":"torrent_add",
            "params":{"filename":format!("magnet:?xt=urn:btih:{HASH}&dn=shutdown-fixture"),"paused":true}
        }),
    )?;
    assert_eq!(response.status, 200);
    let added = response.json()?;
    assert_eq!(
        added.pointer("/result/torrent_added/hash_string"),
        Some(&json!(HASH)),
        "{added}"
    );
    assert!(matches!(
        acquire_config_lock_with_timeout(&daemon.directory, Duration::ZERO, Duration::ZERO),
        Err(EngineError::ConfigLockContended)
    ));

    let deadline = Instant::now() + Duration::from_secs(8);
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(deadline)?;
    assert!(!pidfile.exists());
    let _lock =
        acquire_config_lock_with_timeout(&daemon.directory, Duration::ZERO, Duration::ZERO)?;

    let queue = parse_queue_json(&fs::read(daemon.directory.join("queue.json"))?)?;
    assert_eq!(queue, vec![format!("{HASH}.magnet")]);
    let stats = parse_stats_json(&fs::read(daemon.directory.join("stats.json"))?)?;
    assert_eq!(stats.files_added, 1);
    let name = resume_filename(&InfoHash::from_hex(HASH)?);
    let resume = decode(&fs::read(daemon.directory.join("resume").join(name))?, None)?;
    assert_eq!(resume.paused, Some(true));
    Ok(())
}

const PASS_A: (&str, &str) = ("Authorization", "Basic dXNlcjpwYXNz");
const PASS_B: (&str, &str) = ("Authorization", "Basic dXNlcjpwYXNzMg==");
const DONE: &str = "Settings reload complete";

fn rpc_status(daemon: &Daemon, auth: (&str, &str)) -> TestResult<u16> {
    let response = daemon
        .endpoint
        .request("POST", common::RPC, "localhost", &[auth], b"")?;
    Ok(response.status)
}

fn rewrite_and_hup(daemon: &Daemon, content: &[u8], marker: &str, count: usize) -> TestResult {
    fs::write(daemon.directory.join("settings.json"), content)?;
    daemon.signal(Signal::SIGHUP)?;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let logged = fs::read_to_string(daemon.directory.join("daemon.log")).unwrap_or_default();
        if logged.matches(marker).count() >= count {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other(format!("reload timed out: {logged}")).into());
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

fn auth_settings(daemon: &Daemon, password: &str, whitelist: &str) -> TestResult<Vec<u8>> {
    let mut settings: Value =
        serde_json::from_slice(&fs::read(daemon.directory.join("settings.json"))?)?;
    let object = settings
        .as_object_mut()
        .ok_or_else(|| io::Error::other("settings must be an object"))?;
    object.insert(
        "rpc_password".into(),
        json!(tr_codec::crypto::ssha1::hash_with_salt(
            password, "testSalt"
        )),
    );
    object.insert("rpc_whitelist".into(), json!(whitelist));
    Ok(serde_json::to_vec(&settings)?)
}

fn auth_daemon(case: &str) -> TestResult<Daemon> {
    Daemon::start(
        case,
        &json!({
            "rpc_authentication_required":true, "rpc_username":"user",
            "rpc_password":tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt"),
            "rpc_whitelist":"127.0.0.1"
        }),
        false,
    )
}

#[test]
fn sighup_reapplies_rpc_credentials_and_whitelist() -> TestResult {
    let mut daemon = auth_daemon("signals-auth")?;
    assert_eq!(rpc_status(&daemon, PASS_A)?, 409);
    let rotated = auth_settings(&daemon, "pass2", "127.0.0.1")?;
    rewrite_and_hup(&daemon, &rotated, DONE, 1)?;
    assert_eq!(rpc_status(&daemon, PASS_A)?, 401);
    assert_eq!(rpc_status(&daemon, PASS_B)?, 409);
    let narrowed = auth_settings(&daemon, "pass2", "10.9.9.9")?;
    rewrite_and_hup(&daemon, &narrowed, DONE, 2)?;
    assert_eq!(rpc_status(&daemon, PASS_B)?, 403);
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}

#[test]
fn malformed_sighup_keeps_previous_policy() -> TestResult {
    let mut daemon = auth_daemon("signals-bad")?;
    rewrite_and_hup(&daemon, b"{not json", "Settings reload failed", 1)?;
    assert_eq!(rpc_status(&daemon, PASS_A)?, 409);
    assert_eq!(rpc_status(&daemon, PASS_B)?, 401);
    daemon.signal(Signal::SIGTERM)?;
    daemon.wait(Instant::now() + Duration::from_secs(8))
}
