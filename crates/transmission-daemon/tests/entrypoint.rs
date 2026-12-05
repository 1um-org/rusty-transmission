#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use nix::unistd::{getgid, getuid};
use serde_json::{Value, json};
use tr_engine::{
    EngineError, PrivacyProfile, SettingsRecovery, acquire_config_lock,
    acquire_config_lock_with_timeout, recover_settings_backup, write_settings_atomic,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Config(PathBuf);

impl Config {
    fn new(name: &str) -> io::Result<Self> {
        let directory = Path::new("/tmp")
            .canonicalize()?
            .join(format!("tr-entry-{name}-{}", std::process::id()));
        fs::create_dir(&directory)?;
        Ok(Self(directory))
    }

    fn check_started(&self) -> TestResult {
        let socket = self.0.join("rpc");
        let bind = format!("unix:{}", socket.display());
        let mut child = command()
            .args(["-f", "-g"])
            .arg(&self.0)
            .args([
                "-r",
                &bind,
                "-P0",
                "-O",
                "-Y",
                "-M",
                "-i",
                "127.0.0.1",
                "-I",
                "::1",
            ])
            .env("HOME", &self.0)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let deadline = Instant::now() + Duration::from_secs(4);
        let started = loop {
            if UnixStream::connect(&socket).is_ok() {
                break Ok(());
            }
            match child.try_wait() {
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Ok(status) => break Err(io::Error::other(format!("startup failed: {status:?}"))),
                Err(error) => break Err(error),
            }
        };
        let _ = child.kill();
        let output = child.wait_with_output()?;
        started.map_err(|error| {
            io::Error::other(format!(
                "{error}: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        })?;
        Ok(())
    }

    fn primary(&self) -> PathBuf {
        self.0.join("settings.json")
    }

    fn backup(&self) -> PathBuf {
        self.0.join("settings.json.bak")
    }
}

impl Drop for Config {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PROFILE: PrivacyProfile = PrivacyProfile::UpstreamCompat;
const OLD: &[u8] = br#"{"rpc-port":3921}"#;
const NEW: &[u8] = br#"{"rpc-port":3922}"#;

fn command() -> Command {
    let mut process = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
    process.env_clear();
    process
}

#[test]
fn passthrough_and_identity_mismatch() -> TestResult {
    let output = command().args(["entrypoint", "/usr/bin/true"]).output()?;
    assert!(output.status.success(), "{output:?}");
    let uid = getuid().as_raw();
    let gid = getgid().as_raw();
    for (puid, pgid) in [(uid ^ 1, gid), (uid, gid ^ 1)] {
        let output = command()
            .args(["entrypoint", "--version"])
            .env("PUID", puid.to_string())
            .env("PGID", pgid.to_string())
            .output()?;
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stderr)?.contains(&format!("expected user {puid}:{pgid}"))
        );
    }
    Ok(())
}

#[test]
fn typed_environment_proxies_and_mixed_case() -> TestResult {
    let config = Config::new("proxy")?;
    for (literal, expected) in [
        ("null", Value::Null),
        (
            "socks5h://127.0.0.1:3901",
            json!("socks5h://127.0.0.1:3901"),
        ),
    ] {
        let output = command()
            .args(["--dump-settings", "-g"])
            .arg(&config.0)
            .env("TR_SETTING_PROXY_URL", literal)
            .env("tr_setting_peer_port", "25001")
            .output()?;
        assert!(output.status.success(), "{output:?}");
        let dump: Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(dump.get("proxy_url"), Some(&expected));
        assert_eq!(dump.get("peer_port"), Some(&json!(51413)));
    }
    Ok(())
}

#[test]
fn cases_1_2_seed_missing_or_empty_settings_at_mode_0600() -> TestResult {
    for (case, empty) in [("missing", false), ("empty", true)] {
        let config = Config::new(case)?;
        if empty {
            fs::write(config.primary(), [])?;
            let child = command()
                .args(["-f", "-g"])
                .arg(&config.0)
                .arg("-r")
                .arg(format!("unix:{}", config.0.join("rpc").display()))
                .output()?;
            assert_eq!(child.status.code(), Some(1));
            assert!(String::from_utf8(child.stderr)?.contains("corrupt"));
            assert!(fs::read(config.primary())?.is_empty());
        } else {
            config.check_started()?;
        }
        let lock = acquire_config_lock(&config.0)?;
        assert_eq!(
            recover_settings_backup(&config.0, &lock, PROFILE)?,
            SettingsRecovery::NeedsSeed
        );
        write_settings_atomic(&config.0, &lock, PROFILE, NEW, true)?;
        assert_eq!(fs::read(config.primary())?, NEW);
        assert_eq!(fs::metadata(config.primary())?.mode() & 0o777, 0o600);
        drop(lock);
        if empty {
            config.check_started()?;
        }
    }
    Ok(())
}

#[test]
fn cases_3_4_restore_backup_and_preserve_an_existing_inode() -> TestResult {
    for (case, primary) in [("pinned", Some(&b"bad"[..])), ("absent", None)] {
        let config = Config::new(case)?;
        let original = if let Some(bytes) = primary {
            fs::write(config.primary(), bytes)?;
            Some(fs::metadata(config.primary())?)
        } else {
            None
        };
        fs::write(config.backup(), OLD)?;
        config.check_started()?;
        let restored = fs::metadata(config.primary())?;
        assert_eq!(restored.mode() & 0o777, 0o600);
        if let Some(original) = original {
            assert_eq!(
                (restored.dev(), restored.ino()),
                (original.dev(), original.ino())
            );
        }
        assert_eq!(fs::read(config.primary())?, OLD);
        assert!(!config.backup().exists());
    }
    Ok(())
}

#[test]
fn case_5_sweeps_only_stale_artifacts() -> TestResult {
    let config = Config::new("sweep")?;
    let names = [
        "settings.json.bak",
        "settings.json.tmp",
        "settings.json.bak.tmp",
    ];
    for name in names {
        fs::write(config.0.join(name), b"stale")?;
    }
    fs::write(config.primary(), NEW)?;
    config.check_started()?;
    assert_eq!(fs::read(config.primary())?, NEW);
    assert!(names.iter().all(|name| !config.0.join(name).exists()));
    Ok(())
}

#[test]
fn case_6_corruption_fails_closed_before_startup() -> TestResult {
    for (case, primary, backup) in [
        ("corrupt", Some("invalid"), None),
        ("bad-backup", Some("invalid"), Some("invalid backup")),
        ("empty-backup", Some(""), Some("invalid backup")),
        ("absent-backup", None, Some("invalid backup")),
    ] {
        let config = Config::new(case)?;
        if let Some(primary) = primary {
            fs::write(config.primary(), primary)?;
        }
        if let Some(backup) = backup {
            fs::write(config.backup(), backup)?;
        }
        let socket = config.0.join("rpc");
        let child = command()
            .args(["-f", "-g"])
            .arg(&config.0)
            .arg("-r")
            .arg(format!("unix:{}", socket.display()))
            .output()?;
        assert!(!socket.exists());
        assert_eq!(child.status.code(), Some(1));
        assert!(String::from_utf8(child.stderr)?.contains("corrupt"));
        assert_eq!(
            fs::read_to_string(config.primary()).ok().as_deref(),
            primary
        );
        assert_eq!(fs::read_to_string(config.backup()).ok().as_deref(), backup);
    }
    Ok(())
}

#[test]
fn cases_7_8_recover_interrupted_pinned_write_snapshots() -> TestResult {
    for (case, prior, snapshot) in [("old-snapshot", OLD, OLD), ("new-snapshot", b"", NEW)] {
        let config = Config::new(case)?;
        fs::write(config.primary(), prior)?;
        let pinned = fs::metadata(config.primary())?;
        let lock = acquire_config_lock(&config.0)?;
        assert!(matches!(
            acquire_config_lock_with_timeout(&config.0, Duration::ZERO, Duration::ZERO),
            Err(EngineError::ConfigLockContended)
        ));
        fs::write(config.backup(), snapshot)?;
        fs::write(config.primary(), b"{")?;
        assert_eq!(
            recover_settings_backup(&config.0, &lock, PROFILE)?,
            SettingsRecovery::RestoredFromBackup
        );
        let current = fs::metadata(config.primary())?;
        assert_eq!((current.dev(), current.ino()), (pinned.dev(), pinned.ino()));
        assert_eq!(current.mode() & 0o777, 0o600);
        assert_eq!(fs::read(config.primary())?, snapshot);
        assert!(!config.backup().exists());
        assert!(!matches!(
            recover_settings_backup(&config.0, &lock, PROFILE),
            Err(EngineError::ConfigCorrupt)
        ));
    }
    Ok(())
}
