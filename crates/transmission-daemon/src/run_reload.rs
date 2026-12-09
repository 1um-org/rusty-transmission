//! Live SIGHUP settings reload: single-open validation, live RPC policy re-check, and mode check.

use std::path::PathBuf;

use serde_json::{Map, Value};
use tr_engine::{Engine, EngineError, EnvMode, PrivacyProfile};

use crate::DaemonError;
use crate::cli::Cli;
use crate::config_load::{LoadedConfig, check_rpc_bind, finish_load, read_existing_checked};
use crate::rpc::{AntiBruteForce, BoundRpcServer, RpcBind};
use crate::signals;

use super::run_helper::{Reloaded, open_watchdir};
use super::run_logging::log_level;

/// Reads `settings.json` in a single open off the reactor, rejecting missing or empty files.
async fn read_reload_settings(
    directory: PathBuf,
    profile: PrivacyProfile,
) -> Result<Map<String, Value>, DaemonError> {
    BoundRpcServer::run_blocking(move || {
        read_existing_checked(&directory, profile, true)?
            .ok_or_else(|| EngineError::ConfigCorrupt.into())
    })
    .await
    .map_err(EngineError::from)?
}

/// Re-validates the reloaded RPC policy against the *live* listener bind address.
fn verify_live_rpc(
    profile: PrivacyProfile,
    live_bind: Option<&RpcBind>,
    loaded: &LoadedConfig,
) -> Result<(), DaemonError> {
    let Some(bind) = live_bind else {
        return Ok(());
    };
    let mut live = loaded.rpc.clone();
    live.bind = bind.clone();
    live.enabled = true;
    check_rpc_bind(profile, &live)?;
    Ok(())
}

pub(super) async fn reload(
    cli: &Cli,
    env: &EnvMode,
    engine: &Engine,
    abf: &AntiBruteForce,
    live_bind: Option<RpcBind>,
) -> Result<Reloaded, DaemonError> {
    let directory = cli.config_path(env);
    let profile = cli.profile(env)?;
    let file = read_reload_settings(directory.clone(), profile).await?;
    let loaded = finish_load(&directory, cli, env, profile, file)?;
    verify_live_rpc(profile, live_bind.as_ref(), &loaded)?;
    if loaded.secret_mode {
        let dir = directory.clone();
        BoundRpcServer::run_blocking(move || crate::entrypoint::enforce_mode(&dir, profile))
            .await
            .map_err(EngineError::from)??;
    }
    for line in &loaded.warnings {
        log::warn!(target: "transmission_daemon::run", "{line}");
    }
    let watcher = open_watchdir(loaded.engine.clone()).await?;
    let level = log_level(&loaded.engine);
    let peer_port = crate::peer_port_file::settings_port(&loaded.engine.raw_settings);
    engine.handle().reload(loaded.engine.clone()).await?;
    abf.apply(&loaded.rpc);
    signals::apply_umask(&loaded.engine);
    Ok((level, watcher, peer_port))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use serde_json::{Map, json};
    use tr_engine::{EngineError, EnvMode, PrivacyProfile, acquire_config_lock};

    use super::{read_reload_settings, verify_live_rpc};
    use crate::DaemonError;
    use crate::cli::Cli;
    use crate::config_load::{check_rpc_bind, finish_load, load_with_policy};
    use crate::rpc::{RpcBind, RpcSettings};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[tokio::test(flavor = "current_thread")]
    async fn single_open_reload_rejects_missing_empty_and_strict_symlink() -> TestResult {
        let dir = std::env::temp_dir()
            .canonicalize()?
            .join(format!("trd-reload-fs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;

        let lock = acquire_config_lock(&dir)?;
        let env = EnvMode::Fixed(Default::default());
        assert!(load_with_policy(&dir, &lock, &Cli::default(), &env, true).is_ok());
        assert!(
            read_reload_settings(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_err()
        );

        std::fs::write(dir.join("settings.json"), b"")?;
        assert!(matches!(
            load_with_policy(&dir, &lock, &Cli::default(), &env, true),
            Err(DaemonError::Engine(EngineError::ConfigCorrupt))
        ));
        assert!(matches!(
            read_reload_settings(dir.clone(), PrivacyProfile::UpstreamCompat).await,
            Err(DaemonError::Engine(EngineError::ConfigCorrupt))
        ));

        std::fs::remove_file(dir.join("settings.json"))?;
        let target = dir.join("real.json");
        std::fs::write(&target, b"{}")?;
        symlink(&target, dir.join("settings.json"))?;
        assert!(
            read_reload_settings(dir.clone(), PrivacyProfile::VpnStrict)
                .await
                .is_err()
        );
        assert!(
            read_reload_settings(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_ok()
        );

        std::fs::remove_file(dir.join("settings.json"))?;
        std::fs::write(dir.join("settings.json"), b"{}")?;
        assert!(
            read_reload_settings(dir.clone(), PrivacyProfile::UpstreamCompat)
                .await
                .is_ok()
        );
        drop(lock);
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn live_rpc_check_blocks_non_loopback_downgrade_on_sighup() -> TestResult {
        let dir = std::env::temp_dir()
            .canonicalize()?
            .join(format!("trd-live-rpc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let env = EnvMode::Fixed(Default::default());
        let file = Map::from_iter([
            ("download_dir".into(), json!(dir.to_string_lossy())),
            ("rpc_bind_address".into(), json!("127.0.0.1")),
            ("rpc_enabled".into(), json!(false)),
            ("rpc_authentication_required".into(), json!(false)),
            ("rpc_whitelist_enabled".into(), json!(false)),
        ]);
        let loaded = finish_load(&dir, &Cli::default(), &env, PrivacyProfile::VpnStrict, file)?;

        for live in ["0.0.0.0:9091", "192.0.2.5:9091", "[2001:db8::1]:9091"] {
            let bind = RpcBind::Tcp(live.parse()?);
            assert!(
                matches!(
                    verify_live_rpc(PrivacyProfile::VpnStrict, Some(&bind), &loaded),
                    Err(DaemonError::Engine(EngineError::PrivacyBlocked(_)))
                ),
                "{live}"
            );
        }
        let loopback = RpcBind::Tcp("127.0.0.1:9091".parse()?);
        verify_live_rpc(PrivacyProfile::VpnStrict, Some(&loopback), &loaded)?;
        verify_live_rpc(PrivacyProfile::VpnStrict, None, &loaded)?;

        let lan = RpcSettings::from_settings(
            &Map::from_iter([
                ("rpc_bind_address".into(), json!("192.0.2.5")),
                ("rpc_whitelist_enabled".into(), json!(false)),
            ]),
            PrivacyProfile::VpnStrict,
        )?;
        assert!(matches!(
            check_rpc_bind(PrivacyProfile::VpnStrict, &lan),
            Err(EngineError::PrivacyBlocked(_))
        ));
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
