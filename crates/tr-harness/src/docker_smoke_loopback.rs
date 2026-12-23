//! In-process loopback transfer between two engines, checked by SHA-256.

use std::fs;
use std::io;
use std::net::Ipv4Addr;
use std::path::Path;
use std::time::Duration;

use serde_json::json;
use tokio::net::TcpListener;
use tr_codec::crypto::sha256_digest;
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    TorrentAction, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

use super::{FILES, ROOT, ensure, payload, payload_len};
use crate::privacy_netns::docker::{Result, fail};
use crate::privacy_stubs::http_response;

pub(in crate::docker_smoke) fn selftest() -> Result<()> {
    run_transfer(false)?;
    run_transfer(true)
}

fn run_transfer(private: bool) -> Result<()> {
    let root = crate::temp_root::unique_temp_root("tr-smoke");
    fs::create_dir(&root)?;
    let output = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()?
        .block_on(local_transfer(&root, private));
    let _ = fs::remove_dir_all(root);
    output
}

async fn local_transfer(root: &Path, private: bool) -> Result<()> {
    let tracker = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let seed_reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let seed_addr = seed_reservation.local_addr()?;
    let metainfo = payload(
        &root.join("seed"),
        &format!("http://{}/announce", tracker.local_addr()?),
        private,
    )?;
    drop(seed_reservation);
    let seed = engine(root, "seed", seed_addr.port()).await?;
    let leecher = engine(root, "leech", 0).await?;
    let tracker_task = async {
        loop {
            let (mut stream, _) = tracker.accept().await?;
            http_response(&mut stream, Some(seed_addr)).await?;
        }
    };
    let (seed_handle, leech_handle) = (seed.handle(), leecher.handle());
    let action = async |handle: &EngineHandle, action| {
        handle.torrent_action(TorrentGetIds::All, action).await
    };
    let transfer = async {
        seed_handle
            .torrent_add(json!({"filename":metainfo,"paused":true}))
            .await?;
        let await_state = async |handle: &EngineHandle, role: &str, field, expected| {
            let req = TorrentGetReq {
                fields: [
                    "status",
                    "have_valid",
                    "uploaded_ever",
                    "peers_connected",
                    "tracker_stats",
                ]
                .map(str::to_owned)
                .into(),
                ..TorrentGetReq::default()
            };
            let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
            loop {
                let value = handle
                    .torrent_get(req.clone())
                    .await
                    .map_err(io::Error::other)?
                    .torrents;
                if value.pointer(field).and_then(serde_json::Value::as_u64) == Some(expected) {
                    return Ok(());
                }
                if tokio::time::Instant::now() >= deadline {
                    return Err(fail(format!("loopback {role} stalled: {value}")));
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        let expected = payload_len();
        await_state(&seed_handle, "seeder", "/0/have_valid", expected).await?;
        action(&seed_handle, TorrentAction::StartNow).await?;
        leech_handle
            .torrent_add(json!({"filename":metainfo,"paused":true}))
            .await?;
        await_state(&leech_handle, "leecher verify", "/0/status", 0).await?;
        action(&leech_handle, TorrentAction::StartNow).await?;
        await_state(&leech_handle, "leecher", "/0/have_valid", expected).await?;
        await_state(
            &seed_handle,
            "upload accounting",
            "/0/uploaded_ever",
            expected,
        )
        .await?;
        for &(name, expected) in FILES {
            ensure(
                sha256_digest(&fs::read(root.join("leech").join(ROOT).join(name))?)
                    == sha256_digest(expected),
                "local transfer SHA-256 mismatch",
            )?;
        }
        Ok::<(), crate::HarnessError>(())
    };
    let lifecycle = async {
        let outcome = tokio::time::timeout(Duration::from_secs(60), transfer)
            .await
            .unwrap_or_else(|error| Err(io::Error::other(error).into()));
        let ((seed_report, _), (leech_report, _)) = tokio::join!(
            seed.close(Duration::from_secs(8)),
            leecher.close(Duration::from_secs(8))
        );
        outcome?;
        ensure(
            !seed_report.timed_out && !leech_report.timed_out,
            "local transfer shutdown timed out",
        )
    };
    tokio::select! {
        result = tracker_task => result,
        result = lifecycle => result,
    }
}

async fn engine(root: &Path, name: &str, port: u16) -> Result<Engine> {
    let config_dir = root.join(format!("{name}-config"));
    let download = root.join(name);
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(&download)?;
    let env = EnvMode::Fixed(Default::default());
    let cfg = EngineConfig {
        raw_settings: json!({"download_dir":download, "peer_port":port, "bind_address_ipv4":"127.0.0.1",
            "dht_enabled":false, "lpd_enabled":false,"port_forwarding_enabled":false,
            "encryption":"allowed","preferred_transports":["tcp"]}),
        roots: StorageRoots::new(&download, None, None, &env)?.with_config_dir(&config_dir)?,
        config_dir: config_dir.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: true,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let lock = acquire_config_lock(&config_dir)?;
    Ok(Engine::start(
        cfg,
        EngineSeams {
            env,
            ..EngineSeams::default()
        },
        lock,
    )
    .await?)
}
