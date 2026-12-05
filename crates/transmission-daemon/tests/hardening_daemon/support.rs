//! Shared helpers: a restartable daemon process, RPC calls, and fixtures.

use std::fs;
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use crate::common::{Endpoint, TestResult};

pub struct Proc {
    child: Child,
    pub dir: PathBuf,
    pub endpoint: Endpoint,
}

impl Drop for Proc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub fn fresh_dir(label: &str) -> TestResult<PathBuf> {
    let dir = Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-hd-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir(&dir)?;
    Ok(dir)
}

/// Starts the daemon in an existing (possibly pre-populated) config directory.
pub fn launch(dir: &Path, overrides: &Value, v6: bool) -> TestResult<Proc> {
    launch_profile(dir, overrides, v6, false)
}

/// Starts the daemon in an existing config directory, optionally in `vpn-strict` mode.
pub fn launch_profile(dir: &Path, overrides: &Value, v6: bool, strict: bool) -> TestResult<Proc> {
    let host = if v6 { "[::1]:0" } else { "127.0.0.1:0" };
    let listener = TcpListener::bind(host)?;
    let addr = listener.local_addr()?;
    drop(listener);
    let mut settings = json!({
        "rpc_bind_address": addr.ip().to_string(), "rpc_port": addr.port(),
        "download_dir": dir, "peer_port": 0,
        "bind_address_ipv4": "127.0.0.1", "bind_address_ipv6": "::1",
        "dht_enabled": false, "lpd_enabled": false, "port_forwarding_enabled": false,
        "watch_dir_enabled": false
    });
    if let (Some(map), Some(extra)) = (settings.as_object_mut(), overrides.as_object()) {
        map.extend(extra.clone());
    }
    fs::write(dir.join("settings.json"), settings.to_string())?;
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
    cmd.env_clear()
        .args(["-f", "-g"])
        .arg(dir)
        .arg("-x")
        .arg(dir.join("daemon.pid"))
        .arg("--logfile")
        .arg(dir.join("daemon.log"))
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if strict {
        cmd.env("TR_PRIVACY_PROFILE", "vpn-strict");
    }
    let child = cmd.spawn()?;
    let proc = Proc {
        child,
        dir: dir.into(),
        endpoint: Endpoint::Tcp(addr),
    };
    wait_listening(addr)?;
    Ok(proc)
}

fn wait_listening(addr: SocketAddr) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(8);
    while TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_err() {
        if Instant::now() >= deadline {
            return Err(io::Error::other("RPC did not listen").into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}

pub fn wait_until(what: &str, secs: u64, mut done: impl FnMut() -> TestResult<bool>) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(secs);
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

pub fn rpc(endpoint: &Endpoint, token: &str, method: &str, params: Value) -> TestResult<Value> {
    let body = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
    let response = endpoint.call(token, &body)?;
    assert_eq!(response.status, 200);
    response.json()
}

pub fn torrent_count(endpoint: &Endpoint, token: &str) -> TestResult<usize> {
    let reply = rpc(endpoint, token, "torrent_get", json!({"fields":["id"]}))?;
    Ok(reply
        .pointer("/result/torrents")
        .and_then(Value::as_array)
        .map_or(0, Vec::len))
}

pub fn magnet(hash: &str) -> String {
    format!("magnet:?xt=urn:btih:{hash}&dn=hardening")
}

pub fn torrent_bytes() -> TestResult<Vec<u8>> {
    let data = [7u8; 10];
    Ok(makemeta(&MakemetaInput {
        name: "hardening-file",
        files: &[("hardening-file", 10)],
        piece_size: 16384,
        piece_hashes: &[sha1_digest(&data)],
        ..MakemetaInput::default()
    })?)
}

pub fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let word = chunk
            .iter()
            .zip([16u32, 8, 0])
            .fold(0u32, |acc, (byte, shift)| acc | (u32::from(*byte) << shift));
        for index in 0..4usize {
            if index <= chunk.len() {
                let bits = (word >> (18 - 6 * index as u32)) & 63;
                out.push(TABLE.get(bits as usize).copied().map_or('=', char::from));
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub fn copy_dir(from: &Path, to: &Path) -> TestResult {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        fs::copy(entry.path(), to.join(entry.file_name()))?;
    }
    Ok(())
}
