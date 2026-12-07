use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;
use tr_codec::base64_encode;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    TorrentGetFormat, TorrentGetIds, TorrentGetReq, acquire_config_lock,
};

use crate::DaemonError;

use super::run_helper::{boot_load_torrents, fail_exit, start_paused};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn start_paused_defaults_false_and_reads_the_setting() {
    assert!(!start_paused(&json!({})));
    assert!(!start_paused(&json!({"start_paused": "yes"})));
    assert!(!start_paused(&json!({"start_paused": false})));
    assert!(start_paused(&json!({"start_paused": true})));
}

fn make_config(config_dir: &Path, downloads: &Path, paused: bool) -> TestResult<EngineConfig> {
    let env = EnvMode::Fixed(Default::default());
    Ok(EngineConfig {
        raw_settings: json!({
            "download_dir": downloads.to_string_lossy(),
            "start_paused": paused,
            "dht_enabled": false,
            "lpd_enabled": false,
            "port_forwarding_enabled": false,
            "peer_port": 0,
            "bind_address_ipv4": "127.0.0.1",
            "bind_address_ipv6": "::1"
        }),
        config_dir: config_dir.to_path_buf(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(downloads, None, None, &env)?.with_config_dir(config_dir)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

async fn first_status(handle: &EngineHandle) -> TestResult<i64> {
    let res = handle
        .torrent_get(TorrentGetReq {
            ids: TorrentGetIds::All,
            fields: vec!["status".into()],
            format: TorrentGetFormat::Object,
        })
        .await?;
    res.torrents
        .as_array()
        .and_then(|rows| rows.first())
        .and_then(|row| row.get("status"))
        .and_then(serde_json::Value::as_i64)
        .ok_or_else(|| io::Error::other("missing persisted torrent status").into())
}

#[tokio::test(flavor = "current_thread")]
async fn boot_load_torrents_resumes_persisted_state_for_both_pause_modes() -> TestResult {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-boot-{}-{stamp}", std::process::id()));
    let (config_dir, downloads) = (root.join("config"), root.join("downloads"));
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(&downloads)?;

    let seams = || EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let raw = makemeta(&MakemetaInput {
        name: "boot-fixture",
        files: &[("boot-fixture", 10)],
        piece_size: 16_384,
        piece_hashes: &[sha1_digest(&[5u8; 10])],
        ..MakemetaInput::default()
    })?;
    let engine = Engine::start(
        make_config(&config_dir, &downloads, false)?,
        seams(),
        acquire_config_lock(&config_dir)?,
    )
    .await?;
    engine
        .handle()
        .torrent_add_synced(json!({"metainfo": base64_encode(&raw), "paused": false}))
        .await?;
    let (_, lock) = engine.close(Duration::from_secs(3)).await;
    drop(lock);

    // Boot 1: start_paused = false resumes the persisted torrent running (status != 0).
    let running_cfg = make_config(&config_dir, &downloads, false)?;
    assert!(!start_paused(&running_cfg.raw_settings));
    let engine = Engine::start(running_cfg, seams(), acquire_config_lock(&config_dir)?).await?;
    assert_eq!(boot_load_torrents(&engine.handle(), false).await?, 1);
    assert_ne!(first_status(&engine.handle()).await?, 0);
    let (_, lock) = engine.close(Duration::from_secs(3)).await;
    drop(lock);

    // Boot 2: start_paused = true resumes the persisted torrent stopped (status == 0).
    let paused_cfg = make_config(&config_dir, &downloads, true)?;
    assert!(start_paused(&paused_cfg.raw_settings));
    let engine = Engine::start(paused_cfg, seams(), acquire_config_lock(&config_dir)?).await?;
    assert_eq!(boot_load_torrents(&engine.handle(), true).await?, 1);
    assert_eq!(first_status(&engine.handle()).await?, 0);
    let (_, lock) = engine.close(Duration::from_secs(3)).await;
    drop(lock);

    fs::remove_dir_all(&root)?;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn fail_exit_closes_without_writing_config_state() -> TestResult {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-bootfail-{}-{stamp}", std::process::id()));
    let (config_dir, downloads) = (root.join("config"), root.join("downloads"));
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(&downloads)?;
    let engine = Engine::start(
        make_config(&config_dir, &downloads, false)?,
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            ..EngineSeams::default()
        },
        acquire_config_lock(&config_dir)?,
    )
    .await?;
    let exit = fail_exit(
        engine,
        DaemonError::BindFailed(io::Error::other("simulated bind failure")),
        Duration::from_secs(3),
    )
    .await;
    assert!(exit.result.is_err());
    drop(exit.lock);
    assert!(!config_dir.join("stats.json").exists());
    fs::remove_dir_all(&root)?;
    Ok(())
}
