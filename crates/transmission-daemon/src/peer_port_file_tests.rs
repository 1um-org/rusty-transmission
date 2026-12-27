use std::fs;
use std::io;
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tr_engine::{
    Engine, EngineConfig, EngineSeams, EnvMode, PrivacyProfile, StorageRoots, acquire_config_lock,
};

use super::{
    ENV, POLL_INTERVAL, PeerPortFile, Problem, applied_message, keep_message, read, retry_message,
};
use crate::cli::Cli;
use crate::config_load::config_load;
use crate::temp_root::unique_temp_root;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> io::Result<Self> {
        let path = unique_temp_root(&format!("tr-portfile-{label}"));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    fn port_file(&self) -> PathBuf {
        self.0.join("forwarded_port")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn port(value: u16) -> Result<NonZeroU16, io::Error> {
    NonZeroU16::new(value).ok_or_else(|| io::Error::other("zero port"))
}

fn env(entries: &[(&str, &str)]) -> EnvMode {
    EnvMode::Fixed(entries.iter().map(|&(k, v)| (k.into(), v.into())).collect())
}

#[test]
fn read_parses_the_sidecar_format_and_rejects_bad_values() -> TestResult {
    let dir = TempDir::new("read")?;
    let path = dir.port_file();
    assert_eq!(read(&path), Err(Problem::Missing));
    for (content, expected) in [
        ("51820\n", Ok(port(51820)?)),
        (" 443 ", Ok(port(443)?)),
        ("65535", Ok(port(65535)?)),
        ("", Err(Problem::Empty)),
        ("\n", Err(Problem::Empty)),
        ("0\n", Err(Problem::Zero)),
        ("65536\n", Err(Problem::Invalid("65536".into()))),
        ("-1\n", Err(Problem::Invalid("-1".into()))),
        ("garbage\n", Err(Problem::Invalid("garbage".into()))),
        ("12 34", Err(Problem::Invalid("12 34".into()))),
    ] {
        fs::write(&path, content)?;
        assert_eq!(read(&path), expected, "{content:?}");
    }
    fs::write(&path, "9".repeat(4096))?;
    assert!(matches!(read(&path), Err(Problem::Invalid(text)) if text.len() <= 64));
    Ok(())
}

#[test]
fn port_fifo_is_unreadable_without_blocking() -> TestResult {
    crate::exit_reason::check_fifo_in_subprocess(
        "peer_port_file::tests::port_fifo_is_unreadable_without_blocking",
        "forwarded_port",
        |path| assert!(matches!(read(path), Err(Problem::Unreadable(_)))),
    )
}

#[test]
fn port_symlink_to_regular_file_is_read() -> TestResult {
    let dir = TempDir::new("symlink")?;
    let target = dir.0.join("target");
    fs::write(&target, "51820\n")?;
    std::os::unix::fs::symlink(target, dir.port_file())?;
    assert_eq!(read(&dir.port_file()), Ok(port(51820)?));
    Ok(())
}

#[test]
fn startup_file_overrides_env_and_persisted_settings() -> TestResult {
    let dir = TempDir::new("startup")?;
    fs::write(dir.0.join("settings.json"), br#"{"peer-port": 40000}"#)?;
    // A path may contain the port's digits without exposing the configured value.
    let file = dir.0.join("forwarded_port-41000");
    fs::write(&file, "51820\n")?;
    let path = file.to_string_lossy().into_owned();
    let warning_prefix = format!("{ENV} {path} ");
    let lock = acquire_config_lock(&dir.0)?;
    let peer_port = |entries: &[(&str, &str)]| -> Result<(Option<Value>, Vec<String>), Box<dyn std::error::Error>> {
        let loaded = config_load(&dir.0, &lock, &Cli::default(), &env(entries))?;
        Ok((loaded.engine.raw_settings.get("peer_port").cloned(), loaded.warnings))
    };

    let (value, warnings) = peer_port(&[(ENV, &path), ("TR_SETTING_PEER_PORT", "41000")])?;
    assert_eq!(value, Some(json!(51820)));
    assert!(warnings.is_empty(), "{warnings:?}");

    for content in ["", "0\n", "garbage\n", "70000\n"] {
        fs::write(&file, content)?;
        let (value, warnings) = peer_port(&[(ENV, &path), ("TR_SETTING_PEER_PORT", "41000")])?;
        assert_eq!(value, Some(json!(41000)), "{content:?}");
        assert_eq!(warnings.len(), 1, "{content:?}");
        assert!(
            warnings
                .first()
                .and_then(|warning| warning.strip_prefix(warning_prefix.as_str()))
                .is_some_and(|message| !message.contains("41000")),
            "{warnings:?}"
        );
    }
    fs::remove_file(&file)?;
    let (value, warnings) = peer_port(&[(ENV, &path)])?;
    assert_eq!(value, Some(json!(40000)));
    assert!(warnings.iter().any(|w| w.contains("does not exist")));

    let (value, warnings) = peer_port(&[])?;
    assert_eq!(value, Some(json!(40000)));
    assert!(warnings.is_empty());
    let (value, warnings) = peer_port(&[(ENV, "")])?;
    assert_eq!(value, Some(json!(40000)));
    assert!(warnings.is_empty());
    Ok(())
}

#[test]
fn watcher_is_only_built_when_the_variable_is_set() {
    assert!(PeerPortFile::from_env(&env(&[]), 51413).is_none());
    assert!(PeerPortFile::from_env(&env(&[(ENV, "")]), 51413).is_none());
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn poll_picks_up_a_file_that_appears_and_ignores_bad_values() -> TestResult {
    let dir = TempDir::new("poll")?;
    let file = dir.port_file();
    let path = file.to_string_lossy().into_owned();
    let mut watcher = PeerPortFile::from_env(&env(&[(ENV, &path)]), 51413)
        .ok_or_else(|| io::Error::other("watcher not built"))?;
    let three_polls = POLL_INTERVAL * 3 + Duration::from_secs(1);

    // Missing at start: no change for several polls.
    assert!(
        tokio::time::timeout(three_polls, watcher.next_port())
            .await
            .is_err()
    );

    // Same value as the current port: no-op.
    fs::write(&file, "51413\n")?;
    assert!(
        tokio::time::timeout(three_polls, watcher.next_port())
            .await
            .is_err()
    );

    // 0, garbage and out-of-range values never change the port.
    for bad in ["0\n", "garbage\n", "65536\n", ""] {
        fs::write(&file, bad)?;
        assert!(
            tokio::time::timeout(three_polls, watcher.next_port())
                .await
                .is_err(),
            "{bad:?}"
        );
    }

    // The file appears with a valid port: picked up on the next poll, not before.
    fs::write(&file, "51820\n")?;
    let start = tokio::time::Instant::now();
    assert_eq!(watcher.next_port().await?, port(51820)?);
    assert!(start.elapsed() <= POLL_INTERVAL);
    watcher.reset(51820);
    assert!(
        tokio::time::timeout(three_polls, watcher.next_port())
            .await
            .is_err()
    );

    // A later change is picked up.
    fs::write(&file, "60000\n")?;
    assert_eq!(watcher.next_port().await?, port(60000)?);

    // Not applied (e.g. rebind failed): offered again on the next poll.
    let before = tokio::time::Instant::now();
    assert_eq!(watcher.next_port().await?, port(60000)?);
    assert!(before.elapsed() >= POLL_INTERVAL);
    Ok(())
}

fn engine_config(
    config_dir: &Path,
    downloads: &Path,
) -> Result<EngineConfig, Box<dyn std::error::Error>> {
    let env = EnvMode::Fixed(Default::default());
    Ok(EngineConfig {
        raw_settings: json!({
            "download_dir": downloads.to_string_lossy(),
            "dht_enabled": false,
            "lpd_enabled": false,
            "port_forwarding_enabled": false,
            "peer_port": 0,
            "bind_address_ipv4": "127.0.0.1",
            "bind_address_ipv6": "::1"
        }),
        config_dir: config_dir.to_path_buf(),
        profile: PrivacyProfile::VpnStrict,
        roots: StorageRoots::new(downloads, None, None, &env)?.with_config_dir(config_dir)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

fn free_port() -> Result<NonZeroU16, io::Error> {
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    NonZeroU16::new(port).ok_or_else(|| io::Error::other("zero port"))
}

#[tokio::test(flavor = "current_thread")]
async fn apply_goes_through_session_set_and_rebinds() -> TestResult {
    let dir = TempDir::new("apply")?;
    let (config_dir, downloads) = (dir.0.join("config"), dir.0.join("downloads"));
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(&downloads)?;
    let engine = Engine::start(
        engine_config(&config_dir, &downloads)?,
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            ..EngineSeams::default()
        },
        acquire_config_lock(&config_dir)?,
    )
    .await?;
    let handle = engine.handle();
    let path = dir.port_file().to_string_lossy().into_owned();
    let mut watcher = PeerPortFile::from_env(&env(&[(ENV, &path)]), 0)
        .ok_or_else(|| io::Error::other("watcher not built"))?;
    let target = free_port()?;
    watcher.apply(&handle, target).await;
    let session = handle.session_get(Some(vec!["peer_port".into()])).await?;
    assert_eq!(
        session.get("peer_port").and_then(Value::as_u64),
        Some(u64::from(target.get()))
    );
    // The new listener is bound on the forwarded port.
    assert!(std::net::TcpListener::bind(("127.0.0.1", target.get())).is_err());
    let (_, lock) = engine.close(Duration::from_secs(3)).await;
    drop(lock);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn reload_reset_lets_the_same_file_port_be_applied_again() -> TestResult {
    let dir = TempDir::new("reload")?;
    let file = dir.port_file();
    fs::write(&file, "51820\n")?;
    let path = file.to_string_lossy().into_owned();
    let mut watcher = PeerPortFile::from_env(&env(&[(ENV, &path)]), 51820)
        .ok_or_else(|| io::Error::other("watcher not built"))?;
    assert!(watcher.reported.is_none());
    // A SIGHUP while the sidecar had removed the file put the engine back on 40000.
    watcher.reset(40000);
    assert_eq!(watcher.next_port().await?, port(51820)?);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_problem_seen_at_load_is_not_reported_again_by_the_poller() -> TestResult {
    let dir = TempDir::new("seed")?;
    let path = dir.port_file().to_string_lossy().into_owned();
    let watcher = PeerPortFile::from_env(&env(&[(ENV, &path)]), 51413)
        .ok_or_else(|| io::Error::other("watcher not built"))?;
    assert_eq!(watcher.reported, Some(Problem::Missing));
    Ok(())
}

#[test]
fn operational_logs_redact_forwarded_port_numbers() -> TestResult {
    let dir = TempDir::new("redact")?;
    let port_path = dir.port_file();
    let path_str = port_path.to_string_lossy().into_owned();
    let mut settings = serde_json::Map::from_iter([("peer_port".into(), json!(41987))]);
    let mut warnings = Vec::new();
    super::apply_startup(&env(&[(ENV, &path_str)]), &mut settings, &mut warnings);
    assert_eq!(settings.get("peer_port"), Some(&json!(41987)));
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings
            .iter()
            .all(|w| w.contains(ENV) && !w.contains("41987"))
    );

    let clean_path = Path::new("/run/vpn/forwarded_port");
    for msg in [
        keep_message(clean_path, &Problem::Missing),
        applied_message(clean_path),
        retry_message(&io::Error::other("busy")),
    ] {
        assert!(msg.contains(ENV), "{msg}");
        assert!(!msg.chars().any(|c| c.is_ascii_digit()), "{msg}");
    }
    Ok(())
}
