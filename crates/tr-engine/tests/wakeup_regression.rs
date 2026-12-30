#![forbid(unsafe_code)]
#![allow(clippy::disallowed_methods)]

#[allow(dead_code)]
#[path = "timing_transfer_a/common.rs"]
mod common;
#[allow(dead_code)]
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::io::Write;
use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

use common::{Env, TestResult, add, path_value, pattern, shutdown};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tr_codec::geometry::BlockInfo;
use tr_codec::json::{Value, parse};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, RpcTelemetrySnapshot, StorageRoots,
    acquire_config_lock,
};

const TRANSFER_BYTES: usize = 4 * 1024 * 1024;
const PIECE_SIZE: usize = 1024 * 1024;
const EXPECTED_PIECES: u64 = (TRANSFER_BYTES / PIECE_SIZE) as u64;
const EXPECTED_BLOCKS: u64 = (TRANSFER_BYTES / BlockInfo::BLOCK_SIZE as usize) as u64;

struct TransferMetrics {
    wakeups: u64,
    empty: u64,
    lag_max_ms: u64,
    elapsed_ms: u128,
    wakes_per_block: f64,
    throughput_mib_s: f64,
    dials_tcp_ok: u64,
    dials_utp_ok: u64,
    seed_accepts_tcp: u64,
    seed_accepts_utp: u64,
}

fn counter(doc: &Value, ptr: &str) -> TestResult<u64> {
    doc.pointer(ptr)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing or non-u64 telemetry counter {ptr}").into())
}

fn delta(after: &Value, before: &Value, ptr: &str) -> TestResult<u64> {
    let a = counter(after, ptr)?;
    let b = counter(before, ptr)?;
    a.checked_sub(b)
        .ok_or_else(|| format!("telemetry counter {ptr} regressed: {b} -> {a}").into())
}

async fn start_custom(env: &Env, utp: bool, cache_mib: u64) -> TestResult<Engine> {
    let env_mode = EnvMode::Fixed(Default::default());
    let roots =
        StorageRoots::new(&env.download, None, None, &env_mode)?.with_config_dir(&env.config)?;
    let tcp = !utp;
    let port = if utp {
        std::net::UdpSocket::bind("127.0.0.1:0")?
            .local_addr()?
            .port()
    } else {
        std::net::TcpListener::bind("127.0.0.1:0")?
            .local_addr()?
            .port()
    };
    let preferred = if utp { r#"["utp"]"# } else { r#"["tcp"]"# };
    let text = format!(
        r#"{{"download_dir":{:?},"peer_port":{port},"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","tcp_enabled":{tcp},"utp_enabled":{utp},"preferred_transports":{preferred},"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false,"cache_size_mib":{cache_mib},"encryption":"allowed"}}"#,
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

fn spawn_tracker(listener: TcpListener, seed_port: u16) -> JoinHandle<()> {
    let mut peer_bytes = [0u8; 6];
    peer_bytes[..4].copy_from_slice(&Ipv4Addr::LOCALHOST.octets());
    peer_bytes[4..6].copy_from_slice(&seed_port.to_be_bytes());
    tokio::spawn(async move {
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
    })
}

async fn verify_transfer_telemetry(
    label: &str,
    utp: bool,
    elapsed_ms: u128,
    leech_handle: &tr_engine::EngineHandle,
    j0: &Value,
    seed_handle: &tr_engine::EngineHandle,
    seed_j0: &Value,
) -> TestResult<TransferMetrics> {
    let v = parse(
        leech_handle
            .telemetry_json(RpcTelemetrySnapshot::default())
            .await?
            .as_bytes(),
    )?;
    let seed_v = parse(
        seed_handle
            .telemetry_json(RpcTelemetrySnapshot::default())
            .await?
            .as_bytes(),
    )?;

    assert_eq!(
        counter(&v, "/meta/schema_version")?,
        2,
        "{label} unexpected telemetry schema version"
    );
    assert_eq!(counter(&v, "/meta/cfg_utp_enabled")?, u64::from(utp));
    let wakeups = delta(&v, j0, "/reactor_disk/reactor_wakeups")?;
    let empty = delta(&v, j0, "/reactor_disk/reactor_empty_wakeups")?;
    let lag_max_ms = counter(&v, "/reactor_disk/tick_lag_max_ms")?;

    let downloaded_bytes = delta(&v, j0, "/swarm/downloaded_bytes")?;
    let piece_hash_ok = delta(&v, j0, "/swarm/piece_hash_ok")?;
    let piece_hash_fail = delta(&v, j0, "/swarm/piece_hash_fail")?;
    let corrupt_bytes = delta(&v, j0, "/swarm/corrupt_bytes")?;
    assert_eq!(
        downloaded_bytes, TRANSFER_BYTES as u64,
        "{label} downloaded_bytes mismatch"
    );
    assert_eq!(
        piece_hash_ok, EXPECTED_PIECES,
        "{label} piece_hash_ok mismatch"
    );
    assert_eq!(piece_hash_fail, 0, "{label} had piece hash failures");
    assert_eq!(corrupt_bytes, 0, "{label} had corrupt bytes");
    assert_eq!(
        common::field(leech_handle, "have_valid").await?.as_i64(),
        Some(TRANSFER_BYTES as i64),
        "{label} have_valid mismatch"
    );

    let dials_tcp_ok = delta(&v, j0, "/transport/dials_tcp_ok")?;
    let dials_utp_ok = delta(&v, j0, "/transport/dials_utp_ok")?;
    let accepts_tcp = delta(&v, j0, "/transport/accepts_tcp")?;
    let accepts_utp = delta(&v, j0, "/transport/accepts_utp")?;
    let utp_to_tcp_fallbacks = delta(&v, j0, "/transport/utp_to_tcp_fallbacks")?;
    let seed_accepts_tcp = delta(&seed_v, seed_j0, "/transport/accepts_tcp")?;
    let seed_accepts_utp = delta(&seed_v, seed_j0, "/transport/accepts_utp")?;

    assert_eq!(
        utp_to_tcp_fallbacks, 0,
        "{label} had unintended uTP->TCP fallbacks"
    );
    if utp {
        assert!(dials_utp_ok > 0, "{label} expected dials_utp_ok > 0");
        assert!(
            seed_accepts_utp > 0,
            "{label} expected seeder accepts_utp > 0"
        );
        assert_eq!(dials_tcp_ok, 0, "{label} unexpectedly dialed TCP");
        assert_eq!(accepts_tcp, 0, "{label} unexpectedly accepted TCP");
        assert_eq!(
            seed_accepts_tcp, 0,
            "{label} seeder unexpectedly accepted TCP"
        );
    } else {
        assert!(dials_tcp_ok > 0, "{label} expected dials_tcp_ok > 0");
        assert!(
            seed_accepts_tcp > 0,
            "{label} expected seeder accepts_tcp > 0"
        );
        assert_eq!(dials_utp_ok, 0, "{label} unexpectedly dialed uTP");
        assert_eq!(accepts_utp, 0, "{label} unexpectedly accepted uTP");
        assert_eq!(
            seed_accepts_utp, 0,
            "{label} seeder unexpectedly accepted uTP"
        );
    }

    let wakes_per_block = wakeups as f64 / EXPECTED_BLOCKS as f64;
    let secs = (elapsed_ms as f64 / 1000.0).max(0.001);
    let throughput_mib_s = (TRANSFER_BYTES as f64 / (1024.0 * 1024.0)) / secs;
    let _ = writeln!(
        std::io::stderr(),
        "[{label}] wakeups={wakeups} empty={empty} blocks={EXPECTED_BLOCKS} wakes/block={wakes_per_block:.3} elapsed_ms={elapsed_ms} throughput={throughput_mib_s:.2} MiB/s tick_lag_max_ms={lag_max_ms} dials_tcp_ok={dials_tcp_ok} dials_utp_ok={dials_utp_ok} seed_accepts_tcp={seed_accepts_tcp} seed_accepts_utp={seed_accepts_utp}"
    );
    Ok(TransferMetrics {
        wakeups,
        empty,
        lag_max_ms,
        elapsed_ms,
        wakes_per_block,
        throughput_mib_s,
        dials_tcp_ok,
        dials_utp_ok,
        seed_accepts_tcp,
        seed_accepts_utp,
    })
}

async fn run_transfer(label: &str, utp: bool) -> TestResult<TransferMetrics> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", listener.local_addr()?);
    let seed_env = Env::new(&format!("{label}-seed"))?;
    let leech_env = Env::new(&format!("{label}-leech"))?;
    let tor = {
        let payload = pattern(TRANSFER_BYTES, 42);
        seed_env.write(&seed_env.download, "blob.bin", &payload)?;
        seed_env.torrent(
            "blob.bin",
            &[("blob.bin", payload)],
            PIECE_SIZE as u32,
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
    let tracker_task = spawn_tracker(listener, seed_port);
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
    let seed_j0 = parse(
        seed_handle
            .telemetry_json(RpcTelemetrySnapshot::default())
            .await?
            .as_bytes(),
    )?;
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
    // Poll every 250ms rather than 25ms (like common::wait_field) so RPC polling
    // adds minimal artificial reactor wakeups during the transfer window.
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
    let metrics = verify_transfer_telemetry(
        label,
        utp,
        elapsed_ms,
        &leech_handle,
        &j0,
        &seed_handle,
        &seed_j0,
    )
    .await?;
    tracker_task.abort();
    shutdown(leecher).await;
    shutdown(seeder).await;
    Ok(metrics)
}

#[tokio::test(flavor = "current_thread")]
async fn download_keeps_reactor_wakeups_bounded_without_empty_spins_or_tick_lag() -> TestResult {
    let tcp = Box::pin(run_transfer("wake-tcp", false)).await?;
    assert_eq!(tcp.empty, 0, "TCP download had empty reactor wakeups");
    assert!(
        tcp.wakeups <= 300,
        "TCP reactor_wakeups too high: {}",
        tcp.wakeups
    );
    assert!(
        tcp.wakes_per_block <= 1.20,
        "TCP wakes/block too high: {:.3}",
        tcp.wakes_per_block
    );
    assert!(
        tcp.lag_max_ms <= 50,
        "TCP tick_lag_max_ms regressed: {}",
        tcp.lag_max_ms
    );
    assert!(
        tcp.elapsed_ms <= 16_000,
        "TCP download too slow: {}ms",
        tcp.elapsed_ms
    );
    assert!(
        tcp.throughput_mib_s >= 0.25,
        "TCP throughput too low: {:.2} MiB/s",
        tcp.throughput_mib_s
    );
    assert!(tcp.dials_tcp_ok > 0 && tcp.seed_accepts_tcp > 0);

    // The 250ms-polled test enforces a <= 850 uTP wakeup cap (~3.32 wakes/block across 256
    // 16 KiB blocks), whereas a 25ms-polled benchmark reaches ~935 wakeups because 10x more
    // frequent `left_until_done` RPC polls add ~85 extra command wakeups during the transfer.
    let utp = Box::pin(run_transfer("wake-utp", true)).await?;
    assert_eq!(utp.empty, 0, "uTP download had empty reactor wakeups");
    assert!(
        utp.wakeups <= 850,
        "uTP reactor_wakeups too high: {}",
        utp.wakeups
    );
    assert!(
        utp.wakes_per_block <= 3.35,
        "uTP wakes/block too high: {:.3}",
        utp.wakes_per_block
    );
    assert!(
        utp.lag_max_ms <= 50,
        "uTP tick_lag_max_ms regressed: {}",
        utp.lag_max_ms
    );
    assert!(
        utp.elapsed_ms <= 16_000,
        "uTP download too slow: {}ms",
        utp.elapsed_ms
    );
    assert!(
        utp.throughput_mib_s >= 0.25,
        "uTP throughput too low: {:.2} MiB/s",
        utp.throughput_mib_s
    );
    assert!(utp.dials_utp_ok > 0 && utp.seed_accepts_utp > 0);
    Ok(())
}
