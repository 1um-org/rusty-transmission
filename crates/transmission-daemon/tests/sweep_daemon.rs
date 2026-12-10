#![forbid(unsafe_code)]
//! Sweep regressions for P1-01..06, P1-09 code 3, and P1-12..14 daemon fixes.

pub mod common;

use std::fs::{self, File};
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;
use serde_json::{Value, json};
use tr_codec::crypto::ssha1::hash_with_salt;

use common::{Daemon, Endpoint, RPC, Response, SESSION_ID, TestResult};

const AUTH: &str = "Basic dXNlcjpwYXNz";
const WRONG: &str = "Basic ZmFrZTp3cm9uZw==";
const PASS2: &str = "Basic dXNlcjpwYXNzMg==";
const H1: &str = "1111111111111111111111111111111111111111";
const H2: &str = "2222222222222222222222222222222222222222";

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(case: &str) -> TestResult<Dir> {
    let p = Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-swd-{case}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir(&p)?;
    Ok(Dir(p))
}
fn nap(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
fn wait_until(what: &str, secs: u64, mut f: impl FnMut() -> TestResult<bool>) -> TestResult {
    let end = Instant::now() + Duration::from_secs(secs);
    while !f()? {
        assert!(Instant::now() < end, "timed out: {what}");
        nap(30);
    }
    Ok(())
}
fn rpc(d: &Daemon, tok: &str, auth: Option<&str>, m: &str, p: Value) -> TestResult<Response> {
    let mut h = Vec::new();
    if let Some(a) = auth {
        h.push(("Authorization", a));
    }
    if !tok.is_empty() {
        h.push((SESSION_ID, tok));
    }
    let body = serde_json::to_vec(&json!({"jsonrpc":"2.0","id":1,"method":m,"params":p}))?;
    d.endpoint.request("POST", RPC, "localhost", &h, &body)
}
fn st(d: &Daemon, t: &str, a: &str, m: &str, p: Value) -> TestResult<u16> {
    Ok(rpc(d, t, Some(a), m, p)?.status)
}
fn session_auth(d: &Daemon, auth: &str) -> TestResult<String> {
    let r = d
        .endpoint
        .request("POST", RPC, "localhost", &[("Authorization", auth)], b"")?;
    assert_eq!(r.status, 409);
    Ok(r.header(SESSION_ID)
        .ok_or_else(|| io::Error::other("missing CSRF"))?
        .to_owned())
}
fn read_hc(l: &TcpListener) -> TestResult<String> {
    let end = Instant::now() + Duration::from_secs(5);
    let s = loop {
        match l.accept() {
            Ok((s, _)) => break s,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock && Instant::now() < end => nap(10),
            Err(e) => return Err(e.into()),
        }
    };
    s.set_nonblocking(false)?;
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut r = BufReader::new(s);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") && r.read_line(&mut head)? > 0 {}
    let head = head.to_ascii_lowercase();
    let len = head
        .lines()
        .find_map(|l| l.strip_prefix("content-length:"))
        .and_then(|v| v.trim().parse::<usize>().ok())
        .unwrap_or(0);
    r.read_exact(&mut vec![0u8; len])?;
    let ok = r#"{"arguments":{},"result":"success"}"#;
    write!(
        r.get_mut(),
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{ok}",
        ok.len()
    )?;
    r.get_mut().flush()?;
    Ok(head)
}

#[test]
fn p1_01_healthcheck_honors_env_cli_and_wrong_type_fallback() -> TestResult {
    let d = dir("hc")?;
    for (case, cli) in [("env", false), ("cli", true)] {
        let l = common::bind_test_listener(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        l.set_nonblocking(true)?;
        let port = l.local_addr()?.port();
        fs::write(
            d.0.join("settings.json"),
            r#"{"rpc_bind_address":"127.0.0.1","rpc-port":"bad"}"#,
        )?;
        let env_p = if cli {
            "65500".into()
        } else {
            port.to_string()
        };
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
        cmd.env_clear()
            .args(["--healthcheck", "-g"])
            .arg(&d.0)
            .env("TR_AUTH", "user:pass")
            .env("TR_SETTING_RPC_URL", "/probe")
            .env("TR_SETTING_RPC_PORT", env_p);
        if cli {
            cmd.args(["-r", "127.0.0.1", "-p", &port.to_string()]);
        }
        let child = cmd
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;
        let head = read_hc(&l)?;
        assert!(
            head.starts_with("post /probe/rpc/ http/1.1")
                && head.contains("authorization: basic dxnlcjpwyxnz"),
            "{case}: {head}"
        );
        let out = child.wait_with_output()?;
        assert_eq!(
            out.status.code(),
            Some(0),
            "{case}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(())
}

#[test]
fn p1_02_05_06_cli_and_settings_validation() -> TestResult {
    let d = dir("cfg")?;
    let path = d.0.join("settings.json");
    let run = |args: &[&str]| -> TestResult<std::process::Output> {
        Ok(Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
            .env_clear()
            .arg("-g")
            .arg(&d.0)
            .args(args)
            .output()?)
    };
    for (desc, payload, args) in [
        ("log", None, ["--log-level=bogus"].as_slice()),
        ("neg", Some(br#"{"peer-port":-1}"#.as_slice()), &["-f"]),
        ("empty", Some(b"".as_slice()), &["-f"]),
    ] {
        if let Some(b) = payload {
            fs::write(&path, b)?;
        }
        let out = run(args)?;
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            !out.status.success() && !err.contains("panicked"),
            "{desc}: {err}"
        );
    }
    File::create(&path)?.set_len(33 * 1024 * 1024)?;
    let big = run(&["--dump-settings"])?;
    assert!(!big.status.success() && !String::from_utf8_lossy(&big.stderr).contains("panicked"));
    fs::write(&path, br#"{"preferred_transports":["tcp"]}"#)?;
    for (flag, want, tr) in [
        ("--utp", true, json!(["utp", "tcp"])),
        ("--no-utp", false, json!(["tcp"])),
    ] {
        let out = run(&["-d", flag])?;
        let v: Value = serde_json::from_slice(&out.stdout)?;
        assert!(out.status.success() && v.get("utp_enabled") == Some(&json!(want)));
        assert_eq!(v.get("preferred_transports"), Some(&tr));
    }
    Ok(())
}

#[test]
fn p1_03_09_13_14_sighup_relative_code_3_accept_and_abf_reset() -> TestResult {
    let cfg = json!({"rpc_authentication_required":true,"rpc_username":"user","rpc_password":hash_with_salt("pass","testSalt"),"speed_limit_down":11,"anti_brute_force_enabled":false,"anti_brute_force_threshold":1});
    let mut d = Daemon::start("sw-hup", &cfg, false)?;
    if let Endpoint::Tcp(addr) = d.endpoint {
        drop(TcpStream::connect(addr)?);
    }
    let tok = session_auth(&d, AUTH)?;
    for key in ["download_dir", "incomplete_dir"] {
        let r = rpc(&d, &tok, Some(AUTH), "session_set", json!({key:"rel/dir"}))?;
        assert_eq!(
            (r.status, r.json()?.pointer("/error/code")),
            (200, Some(&json!(3)))
        );
    }
    let gv = |a| st(&d, &tok, a, "session_get", json!({}));
    let sp = d.directory.join("settings.json");
    let orig: Value = serde_json::from_slice(&fs::read(&sp)?)?;
    let write_s = |edits: &[(&str, Value)]| -> TestResult {
        let mut next = orig.clone();
        if let Some(m) = next.as_object_mut() {
            for (k, v) in edits {
                m.insert((*k).into(), v.clone());
            }
        }
        Ok(fs::write(&sp, next.to_string())?)
    };
    write_s(&[
        ("peer_port", json!(-1)),
        ("rpc_password", json!(hash_with_salt("pass2", "s"))),
    ])?;
    d.signal(Signal::SIGHUP)?;
    let lp = d.directory.join("daemon.log");
    let matches = |pat: &str| {
        fs::read_to_string(&lp)
            .unwrap_or_default()
            .matches(pat)
            .count()
    };
    wait_until("fail 1", 5, || Ok(matches("Settings reload failed") >= 1))?;
    assert_eq!((gv(AUTH)?, gv(PASS2)?), (200, 401));
    fs::remove_file(&sp)?;
    d.signal(Signal::SIGHUP)?;
    wait_until("fail 2", 5, || Ok(matches("Settings reload failed") >= 2))?;
    let pre_coal = matches("Settings reload complete");
    for speed in [22, 33] {
        write_s(&[("speed_limit_down", json!(speed))])?;
        d.signal(Signal::SIGHUP)?;
    }
    wait_until("coalesced 33", 8, || {
        let r = rpc(&d, &tok, Some(AUTH), "session_get", json!({}))?.json()?;
        let done = matches("Settings reload complete");
        let failed = matches("Settings reload failed");
        let started = matches("Reloading settings");
        Ok(r.pointer("/result/speed_limit_down") == Some(&json!(33))
            && done > pre_coal
            && started == done + failed)
    })?;
    let mut n = matches("Settings reload complete");
    for en in [true, false, true] {
        write_s(&[("anti_brute_force_enabled", json!(en))])?;
        d.signal(Signal::SIGHUP)?;
        wait_until("abf hup", 5, || Ok(matches("Settings reload complete") > n))?;
        n = matches("Settings reload complete");
        let second = if en { AUTH } else { WRONG };
        assert_eq!((gv(WRONG)?, gv(second)?), (401, if en { 403 } else { 401 }));
    }
    d.signal(Signal::SIGTERM)?;
    d.wait(Instant::now() + Duration::from_secs(8))
}

#[test]
fn p1_12_watchdir_transient_retry_and_unlinked_dir_reopen() -> TestResult {
    let d_dir = dir("wd")?;
    let watch = d_dir.0.join("watch");
    fs::create_dir(&watch)?;
    // Dangling symlink yields ENOENT on stat even when running as root (not root-bypassable).
    let target = d_dir.0.join("late-drop.magnet");
    let p1 = watch.join("drop.magnet");
    symlink(&target, &p1)?;
    let cfg = json!({"watch_dir_enabled":true,"watch_dir":watch,"watch_dir_force_generic":true,"start_added_torrents":false});
    let d = Daemon::start("sw-wd", &cfg, false)?;
    let tok = d.endpoint.session()?;
    nap(1400);
    assert!(p1.symlink_metadata().is_ok() && !watch.join("drop.magnet.added").exists());
    fs::write(&target, format!("magnet:?xt=urn:btih:{H1}"))?;
    wait_until("first magnet", 8, || {
        Ok(watch.join("drop.magnet.added").exists())
    })?;
    fs::remove_dir_all(&watch)?;
    fs::create_dir(&watch)?;
    fs::write(
        watch.join("reopen.magnet"),
        format!("magnet:?xt=urn:btih:{H2}"),
    )?;
    wait_until("reopened dir", 8, || {
        let r = rpc(&d, &tok, None, "torrent_get", json!({"fields":["id"]}))?.json()?;
        Ok(watch.join("reopen.magnet.added").exists()
            && r.pointer("/result/torrents")
                .and_then(Value::as_array)
                .is_some_and(|a| a.len() == 2))
    })
}
