use std::error::Error;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots, acquire_config_lock,
};

use super::run_helper::{boot_load_torrents, start_paused};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn start_paused_defaults_false_and_reads_the_setting() {
    assert!(!start_paused(&json!({})));
    assert!(!start_paused(&json!({"start_paused": "yes"})));
    assert!(!start_paused(&json!({"start_paused": false})));
    assert!(start_paused(&json!({"start_paused": true})));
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
    let env = EnvMode::Fixed(Default::default());
    let config = EngineConfig {
        raw_settings: json!({
            "download_dir": downloads.to_string_lossy(),
            "start_paused": true,
            "dht_enabled": false,
            "lpd_enabled": false,
            "port_forwarding_enabled": false
        }),
        config_dir: config_dir.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(&downloads, None, None, &env)?.with_config_dir(&config_dir)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let paused = start_paused(&config.raw_settings);
    assert!(paused);
    let seams = EngineSeams {
        env,
        ..EngineSeams::default()
    };
    let engine = Engine::start(config, seams, acquire_config_lock(&config_dir)?).await?;
    let handle = engine.handle();
    assert_eq!(boot_load_torrents(&handle, paused).await?, 0);
    assert_eq!(boot_load_torrents(&handle, false).await?, 0);
    let (_, lock) = engine.close(std::time::Duration::from_secs(3)).await;
    drop(lock);
    fs::remove_dir_all(&root)?;
    Ok(())
}
