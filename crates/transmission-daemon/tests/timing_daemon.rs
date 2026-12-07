//! Timing regressions: watchdir same-name replacement and stalled RPC peers.
//!
//! `TimeoutIo`'s 120 s absolute write cap is `pub(super)` and already unit-tested in
//! `rpc/server/timeout_io.rs`; here we only check what is fast and visible on the socket.
#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io::Write as _;
use std::net::TcpStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use common::{Daemon, TestResult};

fn torrent(name: &str, seed: u8) -> TestResult<Vec<u8>> {
    let data = [seed; 10];
    Ok(makemeta(&MakemetaInput {
        name,
        files: &[(name, 10)],
        piece_size: 16384,
        piece_hashes: &[sha1_digest(&data)],
        ..MakemetaInput::default()
    })?)
}

fn names(daemon: &Daemon, token: &str) -> TestResult<Vec<String>> {
    let body = json!({"jsonrpc":"2.0","id":1,"method":"torrent_get","params":{"fields":["name"]}});
    let reply = daemon.endpoint.call(token, &body)?.json()?;
    Ok(reply
        .pointer("/result/torrents")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row.get("name").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default())
}

fn wait_for(what: &str, secs: u64, mut done: impl FnMut() -> TestResult<bool>) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while !done()? {
        if Instant::now() >= deadline {
            return Err(format!("timed out: {what}").into());
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Ok(())
}

struct Cleanup(std::path::PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn watch_settings(watch: &Path) -> Value {
    json!({"watch_dir_enabled":true,"watch_dir":watch,"watch_dir_force_generic":true,
        "start_added_torrents":false,"trash_original_torrent_files":true})
}

fn wait_fast(what: &str, secs: u64, mut done: impl FnMut() -> TestResult<bool>) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while !done()? {
        if Instant::now() >= deadline {
            return Err(format!("timed out: {what}").into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}

/// Replaces `<watch>/same.torrent` while a scan is actively running; never trashed without ingest.
#[test]
fn same_name_replacement_is_never_trashed_without_ingest() -> TestResult {
    let watch = Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-tm-watch-{}", std::process::id()));
    let _ = fs::remove_dir_all(&watch);
    fs::create_dir(&watch)?;
    let _cleanup = Cleanup(watch.clone());
    let file = watch.join("same.torrent");
    let daemon = Daemon::start("tm-watch-replace", &watch_settings(&watch), false)?;
    let token = daemon.endpoint.session()?;
    let mut expected = Vec::new();
    for round in 0..6u8 {
        let (first, second) = (format!("first-{round}"), format!("second-{round}"));
        let pads: Vec<_> = (0..16u8)
            .map(|i| watch.join(format!("pad-{round}-{i:02}.magnet")))
            .collect();
        for (i, pad) in pads.iter().enumerate() {
            let hash = format!("{round:02x}{i:02x}{:036x}", 1u8);
            fs::write(pad, format!("magnet:?xt=urn:btih:{hash}\n"))?;
        }
        fs::write(&file, torrent(&first, round)?)?;
        // Wait until the watcher is actively mid-scan (a sibling pad was just consumed),
        // then replace `same.torrent` inside the live scan window.
        wait_fast("watcher mid-scan", 15, || {
            Ok(pads.iter().any(|p| !p.exists()))
        })?;
        let next_bytes = torrent(&second, round.wrapping_add(100))?;
        if round % 2 == 0 {
            fs::write(&file, next_bytes)?;
        } else {
            let tmp = watch.join(".same.torrent.tmp");
            fs::write(&tmp, next_bytes)?;
            fs::rename(&tmp, &file)?;
        }
        wait_for("file consumed", 15, || Ok(!file.exists()))?;
        wait_for("replacement ingested", 5, || {
            Ok(names(&daemon, &token)?.contains(&second))
        })?;
        expected.push(second);
    }
    let have = names(&daemon, &token)?;
    for name in &expected {
        assert!(have.contains(name), "{name} lost; have {have:?}");
    }
    Ok(())
}

/// Stalled half-open connections must not stop other RPC clients being served.
#[test]
fn stalled_rpc_peers_do_not_block_other_clients() -> TestResult {
    let daemon = Daemon::start("tm-rpc-stall", &json!({}), false)?;
    let token = daemon.endpoint.session()?;
    let common::Endpoint::Tcp(addr) = daemon.endpoint else {
        return Err("expected tcp endpoint".into());
    };
    let mut stalled = Vec::new();
    // The daemon allows 8 connections per IP: leave room for the probing client.
    for _ in 0..6 {
        let mut sock = TcpStream::connect(addr)?;
        // One byte of the request line, then silence (slow drain).
        sock.write_all(b"P")?;
        stalled.push(sock);
    }
    // A stalled body: full headers announcing 1 MiB, only one byte sent.
    let mut body_stall = TcpStream::connect(addr)?;
    write!(
        body_stall,
        "POST {} HTTP/1.1\r\nHost: localhost\r\nContent-Length: 1048576\r\n{}: {token}\r\n\r\n{{",
        common::RPC,
        common::SESSION_ID
    )?;
    let started = Instant::now();
    for _ in 0..5 {
        let body =
            json!({"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}});
        assert_eq!(daemon.endpoint.call(&token, &body)?.status, 200);
    }
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "RPC was starved"
    );
    drop(stalled);
    drop(body_stall);
    // The daemon still answers after the abrupt disconnects.
    let body =
        json!({"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["version"]}});
    assert_eq!(daemon.endpoint.call(&token, &body)?.status, 200);
    Ok(())
}
