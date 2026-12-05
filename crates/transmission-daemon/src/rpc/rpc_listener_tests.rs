use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots, acquire_config_lock,
};

use crate::DaemonError;
use crate::healthcheck::check;
use crate::rpc::{MethodCtx, RpcBind, RpcServer, server::has_capacity};

use super::{TestResult, settings};

struct Fixture(PathBuf);

impl Fixture {
    fn new() -> TestResult<Self> {
        let base = std::env::temp_dir().canonicalize()?;
        let time = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
        let dir = base.join(format!(
            "tr-{}-{:x}-{:?}",
            std::process::id(),
            time.as_nanos(),
            std::thread::current().id()
        ));
        fs::create_dir(&dir)?;
        Ok(Self(dir))
    }

    async fn engine(&self) -> TestResult<(Engine, MethodCtx)> {
        let profile = PrivacyProfile::VpnStrict;
        let env = EnvMode::Fixed(Default::default());
        let download = self.0.join("download");
        let roots = StorageRoots::new(&download, None, None, &env)?.with_config_dir(&self.0)?;
        let config = EngineConfig {
            raw_settings: json!({"download_dir":download.to_string_lossy(),"blocklist_url":""}),
            config_dir: self.0.clone(),
            roots: roots.clone(),
            profile,
            hook_root: None,
            allow_scripts: false,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let seams = EngineSeams {
            env,
            ..EngineSeams::default()
        };
        let engine = Engine::start(config, seams, acquire_config_lock(&self.0)?).await?;
        let ctx = MethodCtx::new(engine.handle(), roots, profile);
        Ok((engine, ctx))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn capacity_is_bounded() {
    assert!(has_capacity(0));
    assert!(has_capacity(63));
    assert!(!has_capacity(64));
    assert!(!has_capacity(65));
}

#[tokio::test]
async fn unix_listener_applies_mode_refuses_conflicts_and_drains() -> TestResult {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("rpc");
    let raw =
        json!({"rpc_bind_address":format!("unix:{}",path.display()),"rpc_socket_mode":"0750"});
    let (engine, ctx) = fixture.engine().await?;
    let settings = settings(raw.clone())?;
    let (server, shutdown) = RpcServer::new(settings.clone(), ctx.clone());
    let bound = server.bind()?;
    assert_eq!(bound.local_bind(), Some(RpcBind::Unix(path.clone())));
    assert_eq!(fs::metadata(&path)?.permissions().mode() & 0o7777, 0o750);
    let (conflict, _) = RpcServer::new(settings, ctx);
    assert!(matches!(conflict.bind(), Err(DaemonError::BindFailed(_))));
    assert!(path.exists());

    fs::write(fixture.0.join("settings.json"), serde_json::to_vec(&raw)?)?;
    let probe = async {
        let result = check(&fixture.0, &EnvMode::Fixed(Default::default())).await;
        shutdown.request();
        result
    };
    let (run, probe) = tokio::join!(bound.run(), probe);
    run?;
    probe?;
    assert!(!path.exists());
    fs::write(
        fixture.0.join("settings.json"),
        serde_json::to_vec(&Value::Object(Default::default()))?,
    )?;
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    Ok(())
}

fn stale_socket(path: &std::path::Path) -> TestResult {
    drop(std::os::unix::net::UnixListener::bind(path)?);
    assert!(path.exists());
    Ok(())
}

#[tokio::test]
async fn stale_unix_socket_is_reclaimed() -> TestResult {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("rpc");
    stale_socket(&path)?;
    let raw = json!({"rpc_bind_address":format!("unix:{}",path.display())});
    let (engine, ctx) = fixture.engine().await?;
    let (server, shutdown) = RpcServer::new(settings(raw)?, ctx);
    let bound = server.bind()?;
    assert_eq!(bound.local_bind(), Some(RpcBind::Unix(path.clone())));
    shutdown.request();
    bound.run().await?;
    assert!(!path.exists());
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    Ok(())
}

#[tokio::test]
async fn stale_socket_boot_succeeds() -> TestResult {
    let fixture = Fixture::new()?;
    let path = fixture.0.join("rpc");
    stale_socket(&path)?;
    let raw = json!({"rpc_bind_address":format!("unix:{}",path.display())});
    fs::write(fixture.0.join("settings.json"), serde_json::to_vec(&raw)?)?;
    let (engine, ctx) = fixture.engine().await?;
    let (server, shutdown) = RpcServer::new(settings(raw)?, ctx);
    let bound = server.bind()?;
    let probe = async {
        let result = check(&fixture.0, &EnvMode::Fixed(Default::default())).await;
        shutdown.request();
        result
    };
    let (run, probe) = tokio::join!(bound.run(), probe);
    run?;
    probe?;
    fs::write(
        fixture.0.join("settings.json"),
        serde_json::to_vec(&Value::Object(Default::default()))?,
    )?;
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    Ok(())
}
