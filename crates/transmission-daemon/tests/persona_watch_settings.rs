#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use common::{Daemon, TestResult};

const MARKER: &str = "SYNTHETIC_SECRET_MARKER";

fn poll(what: &str, mut done: impl FnMut() -> TestResult<bool>) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if done()? {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other(format!("timed out: {what}")).into());
        }
        std::thread::sleep(Duration::from_millis(40));
    }
}

fn torrent_bytes(name: &str) -> TestResult<Vec<u8>> {
    Ok(makemeta(&MakemetaInput {
        name,
        files: &[(name, 10)],
        piece_size: 16384,
        piece_hashes: &[sha1_digest(&[7u8; 10])],
        ..MakemetaInput::default()
    })?)
}

fn torrent_count(daemon: &Daemon) -> TestResult<usize> {
    let token = daemon.endpoint.session()?;
    let reply = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":1,"method":"torrent_get","params":{"fields":["id"]}}),
    )?;
    Ok(reply
        .json()?
        .pointer("/result/torrents")
        .and_then(Value::as_array)
        .map_or(0, Vec::len))
}

/// Owns a pre-created storage root (the harness cannot pre-populate its own directory).
struct Root(PathBuf);

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Boots with `<root>/watch` holding `link.torrent` -> a real file outside the watch dir.
/// The root is also the download dir so VpnStrict accepts the watch path as confined.
fn start(case: &str, strict: bool) -> TestResult<(Daemon, Root, PathBuf)> {
    let root = Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-{case}-root-{}", std::process::id()));
    fs::create_dir(&root)?;
    let root = Root(root);
    let watch = root.0.join("watch");
    fs::create_dir(&watch)?;
    let real = root.0.join("outside.torrent");
    fs::write(&real, torrent_bytes("linked")?)?;
    symlink(&real, watch.join("link.torrent"))?;
    let env: &[(&str, &str)] = if strict {
        &[("TR_PRIVACY_PROFILE", "vpn-strict")]
    } else {
        &[]
    };
    let settings = json!({"watch_dir_enabled":true,"watch_dir":watch,"download_dir":root.0,
        "watch_dir_force_generic":true,"start_added_torrents":false});
    let daemon = Daemon::start_with_env(case, &settings, false, env)?;
    Ok((daemon, root, watch))
}

// Guards 3d6fd938a: the default (compat) profile follows symlinked inputs.
#[test]
fn persona_symlinked_torrent_is_ingested_in_default_profile() -> TestResult {
    let (daemon, _root, _watch) = start("persona-link-compat", false)?;
    poll("symlinked torrent ingested", || {
        Ok(torrent_count(&daemon)? == 1)
    })
}

// Guards 3d6fd938a: VpnStrict still skips symlinks (no regression from following them).
#[test]
fn persona_symlinked_torrent_is_skipped_in_vpn_strict() -> TestResult {
    let (daemon, _root, watch) = start("persona-link-strict", true)?;
    // A regular file placed after the link is the sync point: once it is ingested the link
    // has been scanned (names are visited in one pass) and must have been ignored.
    fs::write(watch.join("zreal.torrent"), torrent_bytes("real")?)?;
    poll("regular torrent ingested", || {
        Ok(watch.join("zreal.torrent.added").exists())
    })?;
    assert_eq!(torrent_count(&daemon)?, 1);
    assert!(!watch.join("link.torrent.added").exists());
    Ok(())
}

// Guards 3f921767a: a string-typed download_queue_size falls back to its default (50, read back
// over RPC) and the daemon log says so, naming the key as written in settings.json and the
// types only, never the supplied value (a wrong-typed secret must not reach the log). A key with no fixed listen port keeps the test independent of the host's
// ports; the peer-port variant is covered by the cli unit tests.
#[test]
fn persona_wrong_typed_setting_warns_in_log_and_uses_default() -> TestResult {
    let daemon = Daemon::start(
        "persona-wrong-type",
        &json!({"download_queue_size": MARKER}),
        false,
    )?;
    let token = daemon.endpoint.session()?;
    let reply = daemon.endpoint.call(
        &token,
        &json!({"jsonrpc":"2.0","id":1,"method":"session_get",
            "params":{"fields":["download_queue_size"]}}),
    )?;
    assert_eq!(
        reply.json()?.pointer("/result/download_queue_size"),
        Some(&json!(50))
    );
    let log = daemon.directory.join("daemon.log");
    poll("wrong-typed warning in the daemon log", || {
        let text = fs::read_to_string(&log).unwrap_or_default();
        Ok(text.lines().any(|line| {
            line.contains("download-queue-size")
                && line.contains("expected number, got string; using default")
        }))
    })?;
    let text = fs::read_to_string(&log)?;
    assert!(!text.contains(MARKER), "supplied value leaked into the log");
    Ok(())
}

// A wrong-typed rpc-password never reaches the log (boot or SIGHUP reload) and never weakens
// auth (the logger redacts the whole warning line for password keys): it falls back to the
// empty default, which no login can match, so auth stays enforced.
#[test]
fn persona_wrong_typed_password_is_not_logged_and_auth_stays_enforced() -> TestResult {
    let bad = json!({"rpc-authentication-required": true, "rpc-username": "user",
        "rpc-password": [MARKER]});
    let daemon = Daemon::start("persona-wrong-pass", &bad, false)?;
    let status = |auth: &[(&str, &str)]| -> TestResult<u16> {
        Ok(daemon
            .endpoint
            .request("POST", common::RPC, "localhost", auth, b"")?
            .status)
    };
    for auth in [
        &[][..],
        &[("Authorization", "Basic dXNlcjo=")][..],
        &[("Authorization", "Basic dXNlcjpwYXNz")][..],
    ] {
        assert_eq!(status(auth)?, 401, "auth must stay enforced");
    }
    fs::write(daemon.directory.join("settings.json"), bad.to_string())?;
    daemon.signal(nix::sys::signal::Signal::SIGHUP)?;
    let log = daemon.directory.join("daemon.log");
    poll("reload warning in the daemon log", || {
        let text = fs::read_to_string(&log).unwrap_or_default();
        Ok(text.matches("Settings reload complete").count() >= 1
            && text
                .matches("WARN transmission_daemon::run: [redacted]")
                .count()
                >= 2)
    })?;
    assert!(!fs::read_to_string(&log)?.contains(MARKER), "secret leaked");
    Ok(())
}
