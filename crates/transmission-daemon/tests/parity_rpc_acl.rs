#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::json;

use common::{Daemon, RPC, TestResult};

const GOOD: (&str, &str) = ("Authorization", "Basic dXNlcjpwYXNz");
const BAD: (&str, &str) = ("Authorization", "Basic ZmFrZTp3cm9uZw==");
const MAGNET: &str = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";

fn auth_daemon(case: &str) -> TestResult<Daemon> {
    Daemon::start(
        case,
        &json!({
            "rpc_authentication_required":true, "rpc_username":"user",
            "rpc_password":tr_codec::crypto::ssha1::hash_with_salt("pass", "testSalt"),
            "anti_brute_force_enabled":true, "anti_brute_force_threshold":2
        }),
        false,
    )
}

#[test]
fn missing_authorization_does_not_trip_brute_force_lockout() -> TestResult {
    let daemon = auth_daemon("acl-noauth")?;
    for _ in 0..5 {
        let response = daemon
            .endpoint
            .request("POST", RPC, "localhost", &[], b"")?;
        assert_eq!(response.status, 401);
    }
    let ok = daemon
        .endpoint
        .request("POST", RPC, "localhost", &[GOOD], b"")?;
    assert_eq!(ok.status, 409);
    Ok(())
}

#[test]
fn bad_basic_credentials_trip_lockout() -> TestResult {
    let daemon = auth_daemon("acl-badauth")?;
    for _ in 0..2 {
        let response = daemon
            .endpoint
            .request("POST", RPC, "localhost", &[BAD], b"")?;
        assert_eq!(response.status, 401);
    }
    let locked = daemon
        .endpoint
        .request("POST", RPC, "localhost", &[GOOD], b"")?;
    assert_eq!(locked.status, 403);
    Ok(())
}

struct V6Daemon {
    child: std::process::Child,
    dir: std::path::PathBuf,
    port: u16,
}

impl Drop for V6Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn v6_daemon(case: &str, pattern: &str) -> TestResult<V6Daemon> {
    let dir = std::path::Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-{case}-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let port = TcpListener::bind("[::1]:0")?.local_addr()?.port();
    let settings = json!({
        "rpc_bind_address":"::1", "rpc_port":port, "download_dir":dir, "peer_port":0,
        "bind_address_ipv4":"127.0.0.1", "bind_address_ipv6":"::1", "dht_enabled":false,
        "lpd_enabled":false, "port_forwarding_enabled":false, "watch_dir_enabled":false,
        "rpc_whitelist_enabled":true, "rpc_whitelist":pattern
    });
    fs::write(dir.join("settings.json"), settings.to_string())?;
    let child = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
        .env_clear()
        .args(["-f", "-g"])
        .arg(&dir)
        .arg("-x")
        .arg(dir.join("daemon.pid"))
        .arg("--logfile")
        .arg(dir.join("daemon.log"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(V6Daemon { child, dir, port })
}

fn v6_status(daemon: &mut V6Daemon) -> TestResult<u16> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = daemon.child.try_wait()? {
            return Err(io::Error::other(format!("daemon exited {status}")).into());
        }
        if let Ok(mut stream) = TcpStream::connect(("::1", daemon.port)) {
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            stream.write_all(
                b"POST /transmission/rpc HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            )?;
            let mut text = String::new();
            stream.read_to_string(&mut text)?;
            let code = text.split_whitespace().nth(1);
            return Ok(code.ok_or_else(|| io::Error::other("no status"))?.parse()?);
        }
        if Instant::now() >= deadline {
            return Err(io::Error::other("::1 RPC did not listen").into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn ipv6_wildcard_whitelist_forms_gate_the_ipv6_peer() -> TestResult {
    let admit = [
        "::1",
        "0:0:0:0:0:0:0:*",
        "0000:0000:0000:0000:0000:0000:0000:*",
    ];
    for (index, pattern) in admit.iter().enumerate() {
        let mut daemon = v6_daemon(&format!("acl-v6a{index}"), pattern)?;
        assert_eq!(v6_status(&mut daemon)?, 409, "{pattern}");
    }
    let deny = ["fd66:0:0:0:0:10:*", "fd66::10:*", "2001:0db8::*"];
    for (index, pattern) in deny.iter().enumerate() {
        let mut daemon = v6_daemon(&format!("acl-v6d{index}"), pattern)?;
        assert_eq!(v6_status(&mut daemon)?, 403, "{pattern}");
    }
    Ok(())
}

fn wait_for(path: &std::path::Path) -> TestResult {
    let deadline = Instant::now() + Duration::from_secs(8);
    while !path.exists() {
        if Instant::now() >= deadline {
            return Err(io::Error::other(format!("timeout: {}", path.display())).into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

#[test]
fn watchdir_renames_repeated_drops_of_the_same_hash_without_error() -> TestResult {
    let watch = std::path::Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-aclw-dir-{}", std::process::id()));
    fs::create_dir(&watch)?;
    let result = (|| -> TestResult {
        let daemon = Daemon::start(
            "acl-watch",
            &json!({"watch_dir_enabled":true, "watch_dir":watch}),
            false,
        )?;
        for name in ["one.magnet", "two.magnet"] {
            fs::write(watch.join(name), format!("{MAGNET}\n"))?;
            wait_for(&watch.join(format!("{name}.added")))?;
            assert!(!watch.join(name).exists());
        }
        drop(daemon);
        Ok(())
    })();
    let _ = fs::remove_dir_all(&watch);
    result
}

fn watch_config(root: &std::path::Path) -> TestResult<tr_engine::EngineConfig> {
    let (config, downloads, watch) = (root.join("config"), root.join("downloads"), root.join("w"));
    for dir in [&config, &downloads, &watch] {
        fs::create_dir_all(dir)?;
    }
    let env = tr_engine::EnvMode::Fixed(Default::default());
    Ok(tr_engine::EngineConfig {
        raw_settings: json!({
            "watch_dir_enabled":true, "watch_dir":watch, "download_dir":downloads,
            "start_added_torrents":false, "dht_enabled":false, "lpd_enabled":false,
            "port_forwarding_enabled":false
        }),
        roots: tr_engine::StorageRoots::new(&downloads, None, Some(&watch), &env)?
            .with_config_dir(&config)?,
        config_dir: config,
        profile: tr_engine::PrivacyProfile::UpstreamCompat,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

#[tokio::test]
async fn watchdir_busy_engine_retries_the_same_file_without_failed_cache() -> TestResult {
    let root = std::path::Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-aclw-busy-{}", std::process::id()));
    fs::create_dir(&root)?;
    let result = async {
        let config = watch_config(&root)?;
        let watch = root.join("w");
        let mut dir = transmission_daemon::watchdir::Watchdir::from_config(&config)?
            .ok_or_else(|| io::Error::other("watchdir disabled"))?;
        let lock = tr_engine::acquire_config_lock(&root.join("config"))?;
        let engine =
            tr_engine::Engine::start(config, tr_engine::EngineSeams::default(), lock).await?;
        let real_handle = engine.handle();
        let (busy_handle, _commands) = tr_engine::EngineHandle::channel();
        for _ in 0..64 {
            let _ = tokio::time::timeout(Duration::from_millis(1), busy_handle.settings()).await;
        }
        let input = watch.join("busy.magnet");
        fs::write(&input, format!("{MAGNET}\n"))?;
        dir.next(&busy_handle).await?;
        assert!(input.exists(), "busy drop must stay unrenamed");
        assert!(!watch.join("busy.magnet.added").exists());
        tokio::time::timeout(Duration::from_secs(10), dir.next(&real_handle)).await??;
        assert!(watch.join("busy.magnet.added").exists());
        assert!(!input.exists());
        engine.close(Duration::from_secs(5)).await;
        Ok(())
    }
    .await;
    let _ = fs::remove_dir_all(&root);
    result
}
