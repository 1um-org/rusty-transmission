use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::json;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineError, EngineSeams, EnvMode, ManualClock,
    PrivacyProfile, RngMode, StorageRoots, acquire_config_lock, acquire_config_lock_with_timeout,
};

use crate::DaemonError;
use crate::cli::Cli;
use crate::run::{finish_runtime, prepare};
use crate::signals::{SignalEvent, Signals};
use crate::watchdir::Watchdir;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const COMPAT: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const STRICT: PrivacyProfile = PrivacyProfile::VpnStrict;
const WAIT: Duration = Duration::from_secs(3);
const MAGNET: &str = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789&dn=fixture";

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    watch: PathBuf,
    downloads: PathBuf,
}

impl Fixture {
    fn new(label: &str) -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-watch-{label}-{}-{stamp}", std::process::id()));
        let config = root.join("config");
        let watch = root.join("watch");
        let downloads = root.join("downloads");
        fs::create_dir_all(&config)?;
        fs::create_dir(&watch)?;
        fs::create_dir(&downloads)?;
        Ok(Self {
            root,
            config,
            watch,
            downloads,
        })
    }

    fn config(
        &self,
        profile: PrivacyProfile,
        force_generic: bool,
        trash: bool,
    ) -> TestResult<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        Ok(EngineConfig {
            raw_settings: json!({
                "watch_dir_enabled": true,
                "watch_dir": self.watch.to_string_lossy(),
                "watch_dir_force_generic": force_generic,
                "trash_original_torrent_files": trash,
                "download_dir": self.downloads.to_string_lossy(),
                "start_added_torrents": false,
                "dht_enabled": false,
                "lpd_enabled": false,
                "port_forwarding_enabled": false
            }),
            config_dir: self.config.clone(),
            profile,
            roots: StorageRoots::new(&self.downloads, None, Some(&self.watch), &env)?
                .with_config_dir(&self.config)?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }

    async fn start(&self, config: EngineConfig) -> TestResult<Engine> {
        let seams = EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            clock: ClockMode::Manual(ManualClock::new(230_000)),
            rng: RngMode::Seeded(17),
            ..EngineSeams::default()
        };
        Ok(Engine::start(config, seams, acquire_config_lock(&self.config)?).await?)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn torrent_bytes() -> TestResult<Vec<u8>> {
    Ok(makemeta(&MakemetaInput {
        name: "fixture",
        files: &[("fixture", 4)],
        piece_size: 16_384,
        piece_hashes: &[sha1_digest(b"data")],
        ..MakemetaInput::default()
    })?)
}

async fn close(engine: Engine) {
    let (report, _lock) = engine.close(WAIT).await;
    assert!(report.disk_pool_drained);
    assert!(!report.timed_out);
}

#[tokio::test(flavor = "current_thread")]
async fn configured_backend_ingests_extensions_and_ignores_dotfiles_and_directories() -> TestResult
{
    for force_generic in [true, false] {
        let fixture = Fixture::new("backend")?;
        let config = fixture.config(COMPAT, force_generic, false)?;
        let mut disabled = config.clone();
        let settings = disabled
            .raw_settings
            .as_object_mut()
            .ok_or_else(|| io::Error::other("missing settings object"))?;
        settings.insert("watch_dir_enabled".into(), false.into());
        assert!(Watchdir::from_config(&disabled)?.is_none());
        let engine = fixture.start(config.clone()).await?;
        let handle = engine.handle();
        let mut watch = Watchdir::from_config(&config)?
            .ok_or_else(|| io::Error::other("watchdir should be enabled"))?;
        assert_eq!(
            watch.is_generic(),
            force_generic || !cfg!(target_os = "linux")
        );
        watch.next(&handle).await?;

        let bytes = torrent_bytes()?;
        fs::write(fixture.watch.join("item.TORRENT"), &bytes)?;
        fs::write(fixture.watch.join("item.MaGnEt"), format!("{MAGNET}\n"))?;
        fs::write(fixture.watch.join(".hidden.torrent"), &bytes)?;
        fs::write(fixture.watch.join("ignored.torrent.part"), &bytes)?;
        fs::create_dir(fixture.watch.join("directory.magnet"))?;
        tokio::time::timeout(WAIT, watch.next(&handle)).await??;

        assert_eq!(fs::read(fixture.watch.join("item.TORRENT.added"))?, bytes);
        assert!(fixture.watch.join("item.MaGnEt.added").is_file());
        assert!(!fixture.watch.join("item.TORRENT").exists());
        assert!(!fixture.watch.join("item.MaGnEt").exists());
        assert!(fixture.watch.join(".hidden.torrent").is_file());
        assert!(fixture.watch.join("ignored.torrent.part").is_file());
        assert!(fixture.watch.join("directory.magnet").is_dir());
        close(engine).await;
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn invalid_inputs_are_retried_and_trash_removes_only_completed_inputs() -> TestResult {
    let fixture = Fixture::new("retry")?;
    let path = fixture.watch.join("input.torrent");
    fs::write(&path, b"incomplete header")?;
    let config = fixture.config(COMPAT, true, true)?;
    let engine = fixture.start(config.clone()).await?;
    let handle = engine.handle();
    let mut watch =
        Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
    watch.next(&handle).await?;
    assert!(path.is_file());
    assert!(!fixture.watch.join("input.torrent.added").exists());

    fs::write(&path, torrent_bytes()?)?;
    tokio::time::timeout(WAIT, watch.next(&handle)).await??;
    assert!(!path.exists());
    assert!(!fixture.watch.join("input.torrent.added").exists());
    close(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn both_profiles_reject_symlinked_inputs() -> TestResult {
    for profile in [COMPAT, STRICT] {
        let fixture = Fixture::new("links")?;
        let target = fixture.watch.join("fixture.data");
        let alias = fixture.watch.join("link.torrent");
        fs::write(&target, torrent_bytes()?)?;
        std::os::unix::fs::symlink("fixture.data", &alias)?;
        let config = fixture.config(profile, true, false)?;
        let engine = fixture.start(config.clone()).await?;
        let handle = engine.handle();
        let mut watch =
            Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
        watch.next(&handle).await?;
        let added = fixture.watch.join("link.torrent.added");
        assert!(alias.is_symlink());
        assert!(!added.exists() && !added.is_symlink());
        assert!(target.is_file());
        close(engine).await;
    }
    Ok(())
}

#[test]
fn startup_holds_the_lock_through_runtime_shutdown_and_fails_closed_on_corruption() -> TestResult {
    let fixture = Fixture::new("startup")?;
    let config = format!("--config-dir={}", fixture.config.display());
    let download = format!("--download-dir={}", fixture.downloads.display());
    let cli = Cli::parse([config, download])?;
    let env = EnvMode::Fixed(Default::default());
    let (_, lock) = prepare(&cli, &env)?;
    assert!(matches!(
        acquire_config_lock_with_timeout(&fixture.config, Duration::ZERO, Duration::from_millis(1)),
        Err(EngineError::ConfigLockContended),
    ));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()?;
    finish_runtime(runtime, lock, Instant::now() + WAIT);
    drop(acquire_config_lock(&fixture.config)?);

    let malformed = b"{ broken settings";
    fs::write(fixture.config.join("settings.json"), malformed)?;
    assert!(matches!(
        prepare(&cli, &env),
        Err(DaemonError::Engine(EngineError::ConfigCorrupt))
    ));
    assert_eq!(fs::read(fixture.config.join("settings.json"))?, malformed);
    let _next_lock = acquire_config_lock(&fixture.config)?;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn signal_stream_routes_hangup_to_reload_and_term_to_stop() -> TestResult {
    let mut signals = Signals::new()?;
    nix::sys::signal::raise(nix::sys::signal::Signal::SIGHUP)?;
    assert!(matches!(
        tokio::time::timeout(WAIT, signals.next()).await?,
        SignalEvent::Reload
    ));
    nix::sys::signal::raise(nix::sys::signal::Signal::SIGTERM)?;
    assert!(matches!(
        tokio::time::timeout(WAIT, signals.next()).await?,
        SignalEvent::Stop
    ));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn cancelled_waits_preserve_the_retry_deadline() -> TestResult {
    let fixture = Fixture::new("cancel")?;
    fs::write(fixture.watch.join("input.torrent"), b"incomplete metainfo")?;
    let config = fixture.config(COMPAT, false, false)?;
    let engine = fixture.start(config.clone()).await?;
    let handle = engine.handle();
    let mut watch =
        Watchdir::from_config(&config)?.ok_or_else(|| io::Error::other("missing watcher"))?;
    watch.next(&handle).await?;
    let mut retried = false;
    for _ in 0..5 {
        if let Ok(result) =
            tokio::time::timeout(Duration::from_millis(300), watch.next(&handle)).await
        {
            result?;
            retried = true;
            break;
        }
    }
    assert!(retried);
    assert!(fixture.watch.join("input.torrent").is_file());
    close(engine).await;
    Ok(())
}

#[tokio::test]
async fn set_trash_updates_live_watcher_flag() -> TestResult {
    let fixture = Fixture::new("set-trash")?;
    let config = fixture.config(COMPAT, true, false)?;
    let mut watch = Watchdir::from_config(&config)?
        .ok_or_else(|| io::Error::other("watchdir should be enabled"))?;
    assert!(!watch.trash());
    watch.set_trash(true);
    assert!(watch.trash());
    watch.set_trash(false);
    assert!(!watch.trash());
    Ok(())
}
