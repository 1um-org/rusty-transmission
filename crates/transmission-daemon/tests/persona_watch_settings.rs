#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io;
use std::net::TcpStream;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use common::{Daemon, TestResult};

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

// Guards 3f921767a: a string peer_port falls back to 51413 and the peer listener still binds.
// The matching warning is NOT asserted: it is dropped before the logger exists (see report).
#[test]
fn persona_string_peer_port_listens_on_default() -> TestResult {
    let _daemon = Daemon::start("persona-peer-port", &json!({"peer_port":"51413"}), false)?;
    poll("default peer port listening", || {
        Ok(TcpStream::connect(("127.0.0.1", 51413)).is_ok())
    })
}
