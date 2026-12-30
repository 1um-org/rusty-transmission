#![forbid(unsafe_code)]
#![allow(clippy::disallowed_methods)]

#[allow(dead_code)]
#[path = "timing_transfer_a/common.rs"]
mod common;
#[allow(dead_code)]
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

use common::{Env, TestResult, add, path_value, pattern, shutdown};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tr_codec::json::{Value, parse};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, RpcTelemetrySnapshot, StorageRoots,
    acquire_config_lock,
};

async fn start_custom(env: &Env, utp: bool, cache_mib: u64) -> TestResult<Engine> {
    let env_mode = EnvMode::Fixed(Default::default());
    let roots =
        StorageRoots::new(&env.download, None, None, &env_mode)?.with_config_dir(&env.config)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let text = format!(
        r#"{{"download_dir":{:?},"peer_port":{port},"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","utp_enabled":{utp},"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false,"cache_size_mib":{cache_mib},"encryption":"allowed"}}"#,
        env.download.to_string_lossy()
    );
    let cfg = EngineConfig {
        raw_settings: parse(text.as_bytes())?,
        config_dir: env.config.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: true,
        allow_any_fetch_target: true,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        env: env_mode,
        ..EngineSeams::default()
    };
    let lock = acquire_config_lock(&env.config)?;
    Ok(Engine::start(cfg, seams, lock).await?)
}

async fn run_transfer(label: &str, utp: bool) -> TestResult<(u64, u64, u64, u128)> {
    let bytes = 4 * 1024 * 1024;
    let piece_size = 1024 * 1024;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let seed_env = Env::new(&format!("{label}-seed"))?;
    let leech_env = Env::new(&format!("{label}-leech"))?;
    let tor = {
        let payload = pattern(bytes, 42);
        seed_env.write(&seed_env.download, "blob.bin", &payload)?;
        seed_env.torrent(
            "blob.bin",
            &[("blob.bin", payload)],
            piece_size,
            &[url],
            &[],
        )?
    };
    let seeder = start_custom(&seed_env, utp, 1).await?;
    let seed_handle = seeder.handle();
    let seed_port = seed_handle
        .settings()
        .await?
        .get("peer_port")
        .and_then(Value::as_u64)
        .ok_or("seed peer_port")? as u16;
    let mut peer_bytes = [0u8; 6];
    peer_bytes[..4].copy_from_slice(&Ipv4Addr::LOCALHOST.octets());
    peer_bytes[4..6].copy_from_slice(&seed_port.to_be_bytes());
    let tracker_task = tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = listener.accept().await else {
                break;
            };
            let mut buf = [0u8; 4096];
            let n = s.read(&mut buf).await.unwrap_or(0);
            let req = String::from_utf8_lossy(buf.get(..n).unwrap_or_default());
            let seeding = req.contains("left=0&") || req.contains("left=0 ");
            let peers: &[u8] = if seeding { &[] } else { &peer_bytes };
            let mut body = format!("d8:intervali60e5:peers{}:", peers.len()).into_bytes();
            body.extend_from_slice(peers);
            body.push(b'e');
            let head = format!("HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
            let _ = s.write_all(head.as_bytes()).await;
            let _ = s.write_all(&body).await;
        }
    });
    add(
        &seed_handle,
        vec![
            ("filename", path_value(&tor)),
            ("download_dir", path_value(&seed_env.download)),
            ("paused", false.into()),
        ],
    )
    .await?;
    common::wait_field(&seed_handle, "status", 15, |v| v.as_i64() == Some(6)).await?;
    let leecher = start_custom(&leech_env, utp, 1).await?;
    let leech_handle = leecher.handle();
    let j0 = parse(
        leech_handle
            .telemetry_json(RpcTelemetrySnapshot::default())
            .await?
            .as_bytes(),
    )?;
    let started = Instant::now();
    add(
        &leech_handle,
        vec![
            ("filename", path_value(&tor)),
            ("download_dir", path_value(&leech_env.download)),
            ("paused", false.into()),
        ],
    )
    .await?;
    let mut completed = false;
    for _ in 0..80 {
        let v = common::field(&leech_handle, "left_until_done").await?;
        if v.as_i64() == Some(0) {
            completed = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(completed, "{label} did not finish within 20s");
    let elapsed_ms = started.elapsed().as_millis();
    let v = parse(
        leech_handle
            .telemetry_json(RpcTelemetrySnapshot::default())
            .await?
            .as_bytes(),
    )?;
    let u = |doc: &Value, p: &str| doc.pointer(p).and_then(Value::as_u64).unwrap_or(0);
    let wakeups = u(&v, "/reactor_disk/reactor_wakeups") - u(&j0, "/reactor_disk/reactor_wakeups");
    let empty = u(&v, "/reactor_disk/reactor_empty_wakeups")
        - u(&j0, "/reactor_disk/reactor_empty_wakeups");
    let lag_max = u(&v, "/reactor_disk/tick_lag_max_ms");
    tracker_task.abort();
    shutdown(leecher).await;
    shutdown(seeder).await;
    Ok((wakeups, empty, lag_max, elapsed_ms))
}

#[tokio::test(flavor = "current_thread")]
async fn download_keeps_reactor_wakeups_bounded_without_empty_spins_or_tick_lag() -> TestResult {
    let (tcp_wake, tcp_empty, tcp_lag, tcp_ms) = Box::pin(run_transfer("wake-tcp", false)).await?;
    assert_eq!(tcp_empty, 0, "TCP download had empty reactor wakeups");
    assert!(tcp_wake <= 300, "TCP reactor_wakeups too high: {tcp_wake}");
    assert!(tcp_lag <= 50, "TCP tick_lag_max_ms regressed: {tcp_lag}");
    assert!(tcp_ms < 20_000, "TCP download too slow: {tcp_ms}ms");

    let (utp_wake, utp_empty, utp_lag, utp_ms) = Box::pin(run_transfer("wake-utp", true)).await?;
    assert_eq!(utp_empty, 0, "uTP download had empty reactor wakeups");
    assert!(utp_wake <= 850, "uTP reactor_wakeups too high: {utp_wake}");
    assert!(utp_lag <= 50, "uTP tick_lag_max_ms regressed: {utp_lag}");
    assert!(utp_ms < 20_000, "uTP download too slow: {utp_ms}ms");
    Ok(())
}
