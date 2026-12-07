//! Regression tests for daemon keep-alive RPC buffer retention and watchdir bounds.

use std::fs;
use std::future::Future;
use std::io::{self, Read as _, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::task::Poll;
use std::time::{Duration, SystemTime};

use nix::sys::stat::{UtimensatFlags, utimensat};
use nix::sys::time::TimeSpec;
use serde_json::json;
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineSeams, EnvMode, ManualClock, PrivacyProfile, RngMode,
    StorageRoots, acquire_config_lock,
};
use transmission_daemon::watchdir::Watchdir;

use crate::common::{Endpoint, RPC, SESSION_ID, TestResult};
use crate::support::{fresh_dir, launch, magnet, wait_until};

const MIB: usize = 1024 * 1024;

fn rss_kib(pid: u32) -> TestResult<u64> {
    let out = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other("ps failed").into());
    }
    Ok(std::str::from_utf8(&out.stdout)?.trim().parse::<u64>()?)
}

fn connect_rpc(endpoint: &Endpoint) -> TestResult<TcpStream> {
    let Endpoint::Tcp(addr) = endpoint else {
        return Err(io::Error::other("expected TCP endpoint").into());
    };
    let stream = TcpStream::connect(addr)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    Ok(stream)
}

fn keep_alive_exchange(stream: &mut TcpStream, request: &[u8]) -> TestResult<(u16, usize)> {
    stream.write_all(request)?;
    let (mut header_buf, mut scratch) = (Vec::with_capacity(512), [0u8; 64 * 1024]);
    let split = loop {
        let n = stream.read(&mut scratch)?;
        if n == 0 {
            return Err(io::Error::other("EOF reading headers").into());
        }
        header_buf.extend_from_slice(scratch.get(..n).unwrap_or_default());
        if let Some(pos) = header_buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
    };
    let head = std::str::from_utf8(header_buf.get(..split).unwrap_or_default())?;
    let status = head
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| io::Error::other("missing HTTP status"))?
        .parse::<u16>()?;
    let content_len = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0);
    let mut remaining = content_len.saturating_sub(header_buf.len().saturating_sub(split + 4));
    while remaining > 0 {
        let take = remaining.min(scratch.len());
        let n = stream.read(scratch.get_mut(..take).unwrap_or_default())?;
        if n == 0 {
            return Err(io::Error::other("EOF reading body").into());
        }
        remaining = remaining.saturating_sub(n);
    }
    Ok((status, content_len))
}

fn set_mtime(path: &Path, when: SystemTime) -> TestResult {
    let stamp = TimeSpec::from(when.duration_since(SystemTime::UNIX_EPOCH)?);
    utimensat(
        nix::fcntl::AT_FDCWD,
        path,
        &stamp,
        &stamp,
        UtimensatFlags::FollowSymlink,
    )?;
    Ok(())
}

async fn open_watch(root: &Path) -> TestResult<(Engine, Watchdir, PathBuf)> {
    let (config_dir, downloads, watch_dir) = (root.join("cfg"), root.join("dl"), root.join("w"));
    for dir in [&config_dir, &downloads, &watch_dir] {
        fs::create_dir_all(dir)?;
    }
    let env = EnvMode::Fixed(Default::default());
    let config = EngineConfig {
        raw_settings: json!({
            "watch_dir_enabled": true, "watch_dir": watch_dir, "watch_dir_force_generic": true,
            "download_dir": downloads, "start_added_torrents": false,
            "dht_enabled": false, "lpd_enabled": false, "port_forwarding_enabled": false
        }),
        roots: StorageRoots::new(&downloads, None, Some(&watch_dir), &env)?
            .with_config_dir(&config_dir)?,
        config_dir: config_dir.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        env,
        clock: ClockMode::Manual(ManualClock::new(230_000)),
        rng: RngMode::Seeded(19),
        ..EngineSeams::default()
    };
    let watch = Watchdir::from_config(&config)?
        .ok_or_else(|| io::Error::other("watchdir should be enabled"))?;
    let engine = Engine::start(config, seams, acquire_config_lock(&config_dir)?).await?;
    Ok((engine, watch, watch_dir))
}

#[test]
fn keep_alive_rpc_does_not_retain_peak_response_buffers() -> TestResult {
    let dir = fresh_dir("memleak-keepalive")?;
    let daemon = launch(&dir, &json!({}), false)?;
    let pid = fs::read_to_string(dir.join("daemon.pid"))?
        .trim()
        .parse::<u32>()?;
    let token = daemon.endpoint.session()?;
    let payload_size = 12 * MIB;
    let mut body = Vec::with_capacity(payload_size + 64);
    body.extend_from_slice(br#"{"jsonrpc":"2.0","method":"torrent-add","id":""#);
    body.resize(body.len() + payload_size, b'a');
    body.extend_from_slice(br#""}"#);
    let make_req = |conn: &str| {
        let mut req = format!(
            "POST {RPC} HTTP/1.1\r\nHost: localhost\r\nConnection: {conn}\r\n\
             Accept-Encoding: identity\r\nContent-Type: application/json\r\n\
             {SESSION_ID}: {token}\r\nContent-Length: {}\r\n\r\n",
            body.len()
        )
        .into_bytes();
        req.extend_from_slice(&body);
        req
    };

    let mut warm = connect_rpc(&daemon.endpoint)?;
    let (status, len) = keep_alive_exchange(&mut warm, &make_req("close"))?;
    assert!(status == 200 && len >= payload_size);
    drop(warm);
    std::thread::sleep(Duration::from_millis(150));
    let warm_kib = rss_kib(pid)?;

    let req = make_req("keep-alive");
    drop(body);
    let mut conns = Vec::with_capacity(6);
    for _ in 0..6 {
        let mut stream = connect_rpc(&daemon.endpoint)?;
        let (status, len) = keep_alive_exchange(&mut stream, &req)?;
        assert!(status == 200 && len >= payload_size);
        conns.push(stream);
    }
    drop(req);

    let ping =
        format!("OPTIONS {RPC} HTTP/1.1\r\nHost: localhost\r\nConnection: keep-alive\r\n\r\n");
    for stream in &mut conns {
        let (status, _) = keep_alive_exchange(stream, ping.as_bytes())?;
        assert!(status == 200 || status == 204);
    }
    std::thread::sleep(Duration::from_millis(150));
    let settled_kib = rss_kib(pid)?;
    let retained_kib = settled_kib.saturating_sub(warm_kib);
    drop(conns);
    assert!(
        warm_kib > 0 && settled_kib > 0 && retained_kib < 32 * 1024,
        "keep-alive pinned buffers: warm={warm_kib} settled={settled_kib} retained={retained_kib} KiB"
    );
    Ok(())
}

#[test]
fn watchdir_prunes_deleted_corrupt_files_and_does_not_cancel_mid_scan() -> TestResult {
    let dir = fresh_dir("memleak-watch-prune")?;
    let watch = dir.join("watch");
    fs::create_dir(&watch)?;
    let valid = magnet("4444444444444444444444444444444444444444");
    let broken = format!("xxxxxx{}", valid.get(6..).unwrap_or_default());
    let bad = watch.join("bad.magnet");
    fs::write(&bad, &broken)?;
    let stamp = fs::metadata(&bad)?.modified()?;

    let settings = json!({
        "watch_dir_enabled": true, "watch_dir": watch,
        "watch_dir_force_generic": true, "start_added_torrents": false
    });
    let _daemon = launch(&dir, &settings, false)?;
    std::thread::sleep(Duration::from_millis(1500));
    assert!(bad.exists());

    fs::remove_file(&bad)?;
    for idx in 0..12u32 {
        fs::write(
            watch.join(format!("g{idx:02}.magnet")),
            magnet(&format!("{idx:040x}")),
        )?;
    }
    wait_until("first trigger magnet ingested", 6, || {
        Ok((0..12u32).any(|idx| watch.join(format!("g{idx:02}.magnet.added")).exists()))
    })?;
    fs::write(&bad, &valid)?;
    set_mtime(&bad, stamp)?;

    wait_until(
        "all 12 triggers and recreated bad.magnet ingested",
        10,
        || {
            let all = (0..12u32).all(|idx| watch.join(format!("g{idx:02}.magnet.added")).exists());
            Ok(all && watch.join("bad.magnet.added").exists())
        },
    )?;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn watchdir_failed_is_capped_at_4096_and_shrinks_after_burst() -> TestResult {
    let root = fresh_dir("memleak-failed-cap")?;
    let (engine, mut watch, watch_dir) = open_watch(&root).await?;
    let handle = engine.handle();

    let total = 4_150usize;
    for idx in 0..total {
        fs::write(watch_dir.join(format!("c{idx:04}.magnet")), b"not-a-magnet")?;
    }
    for _ in 0..5 {
        let mut step = Box::pin(watch.next(&handle));
        let _ = std::future::poll_fn(|cx| Poll::Ready(step.as_mut().poll(cx).is_ready())).await;
    }
    assert_eq!(
        watch.scan_spawns(),
        1,
        "cancelled initial poll spawned overlapping scans"
    );
    watch.next(&handle).await?;
    assert_eq!(
        watch.scan_spawns(),
        1,
        "resumed scan spawned duplicate scan_dir"
    );
    let (len, _) = watch.failed_stats();
    assert_eq!(len, 4_096, "Watchdir::failed must populate to cap: {len}");
    // S5: a second scan over > 4096 persistent invalid files evicts at cap without arming retry.
    watch.next(&handle).await?;
    assert!(
        !watch.retry_pending(),
        "S5: evicting at 4096 cap must not arm retry spin loop"
    );

    for idx in 20..total {
        fs::remove_file(watch_dir.join(format!("c{idx:04}.magnet")))?;
    }
    watch.next(&handle).await?;
    let (len, cap) = watch.failed_stats();
    assert!(
        len == 20 && cap <= 256,
        "failed did not retain remaining entries and shrink: len={len} cap={cap}"
    );

    for idx in 0..20 {
        fs::remove_file(watch_dir.join(format!("c{idx:04}.magnet")))?;
    }
    watch.next(&handle).await?;
    assert_eq!(
        watch.failed_stats(),
        (0, 0),
        "empty failed map retained capacity"
    );

    engine.close(Duration::from_secs(5)).await;
    let _ = fs::remove_dir_all(&root);
    Ok(())
}
