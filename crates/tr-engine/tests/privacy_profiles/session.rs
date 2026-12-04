#![forbid(unsafe_code)]

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use nix::fcntl::OFlag;
use tr_codec::{InfoHash, json::Value};
use tr_engine::disk::{ConfinedDir, FileOpenOptions};
use tr_engine::session::init::StartupState;
use tr_engine::session::scripts::{ScriptEvent, submit_hook};
use tr_engine::spawner::DnsProcPool;
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::{Torrent, TorrentId};
use tr_engine::{
    Engine, EngineConfig, EngineError, EngineSeams, EnvMode, HookMode, HookRecorder,
    PrivacyProfile, StorageRoots, acquire_config_lock,
};

use super::{COMPAT, STRICT, TestResult};

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    download: PathBuf,
}

impl Fixture {
    fn new(label: &str) -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-privacy-{label}-{}-{stamp}", std::process::id()));
        let config = root.join("config");
        let download = root.join("download");
        fs::create_dir_all(&config)?;
        fs::create_dir(&download)?;
        Ok(Self {
            root,
            config,
            download,
        })
    }

    fn config(&self, profile: PrivacyProfile) -> TestResult<EngineConfig> {
        Ok(EngineConfig {
            raw_settings: object([
                ("download_dir", path_value(&self.download)),
                ("peer_limit_global", 99.into()),
            ]),
            config_dir: self.config.clone(),
            profile,
            roots: StorageRoots::new(
                &self.download,
                None,
                None,
                &EnvMode::Fixed(Default::default()),
            )?
            .with_config_dir(&self.config)?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: profile == COMPAT,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn object<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(
        items
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    )
}

fn path_value(path: &Path) -> Value {
    path.to_string_lossy().as_ref().into()
}

#[tokio::test(flavor = "current_thread")]
async fn strict_settings_reject_locked_keys_or_escaped_roots_atomically() -> TestResult {
    for profile in [COMPAT, STRICT] {
        let fixture = Fixture::new("settings")?;
        let config = fixture.config(profile)?;
        fs::write(
            fixture.config.join("cookies.txt"),
            "127.0.0.1\tFALSE\t/\tFALSE\t0\tfixture\tvalue\n",
        )?;
        let state = StartupState::load(&config, &EngineSeams::default())?;
        assert_eq!(state.cookies.len(), usize::from(profile == COMPAT));
        let seams = EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            ..EngineSeams::default()
        };
        let engine =
            Engine::start(config.clone(), seams, acquire_config_lock(&fixture.config)?).await?;
        let handle = engine.handle();
        if profile == STRICT {
            let before = handle.settings().await?;
            for (key, value) in [
                ("dht_enabled", false.into()),
                ("lpd_enabled", false.into()),
                ("port_forwarding_enabled", false.into()),
                ("blocklist_url", "".into()),
                ("script_torrent_added_enabled", false.into()),
                ("script_torrent_done_enabled", false.into()),
                ("script_torrent_done_seeding_enabled", false.into()),
                ("script_torrent_added_filename", "".into()),
                ("script_torrent_done_filename", "".into()),
                ("script_torrent_done_seeding_filename", "".into()),
            ] {
                let result = handle
                    .session_set(object([("peer_limit_global", 100.into()), (key, value)]))
                    .await;
                assert!(
                    matches!(result, Err(EngineError::PrivacyBlocked(_))),
                    "{key}"
                );
                assert_eq!(handle.settings().await?, before);
            }
            for key in ["download_dir", "incomplete_dir"] {
                let path = fixture.config.join("forbidden");
                let result = handle
                    .session_set(object([
                        ("peer_limit_global", 100.into()),
                        (key, path_value(&path)),
                    ]))
                    .await;
                assert!(matches!(result, Err(EngineError::PathEscape(_))), "{key}");
                assert_eq!(handle.settings().await?, before);
            }
            assert!(matches!(
                handle.port_test(object([])).await,
                Err(EngineError::PrivacyBlocked(_))
            ));
        } else {
            let outside = fixture.root.join("other");
            fs::create_dir(&outside)?;
            handle
                .session_set(object([
                    ("download_dir", path_value(&outside)),
                    ("dht_enabled", false.into()),
                    ("peer_limit_global", 100.into()),
                ]))
                .await?;
            let settings = handle.settings().await?;
            assert_eq!(settings.get("download_dir"), Some(&path_value(&outside)));
            assert_eq!(
                settings.get("peer_limit_global").and_then(Value::as_u64),
                Some(100)
            );
        }
        let (report, _lock) = engine.close(Duration::from_secs(2)).await;
        assert!(!report.timed_out);
        assert!(report.disk_pool_drained);
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn hook_root_and_environment_allowlist_apply_before_execution() -> TestResult {
    let fixture = Fixture::new("hooks")?;
    let script = fixture.download.join("hook");
    fs::write(&script, b"dry run fixture")?;
    let outside = fixture.root.join("outside-hook");
    fs::write(&outside, b"dry run fixture")?;
    let recorder = HookRecorder::default();
    let seams = EngineSeams {
        env: EnvMode::Fixed(
            [
                ("PATH".into(), "/usr/bin:/bin".into()),
                ("TZ".into(), "UTC".into()),
                ("FIXTURE_SECRET".into(), "excluded".into()),
                ("TR_TORRENT_ID".into(), "caller value".into()),
            ]
            .into(),
        ),
        hooks: HookMode::DryRun(recorder.clone()),
        ..EngineSeams::default()
    };
    let mut config = fixture.config(STRICT)?;
    config.allow_scripts = true;
    config.raw_settings = object([
        ("script_torrent_added_enabled", true.into()),
        ("script_torrent_added_filename", path_value(&script)),
    ]);
    let entry = TorrentEntry::new(
        Torrent::from_magnet(TorrentId(7), InfoHash::from_bytes([7; 20])),
        fixture.download.to_string_lossy().into_owned(),
        None,
        1,
    );
    let mut pool = DnsProcPool::new(2);
    assert!(matches!(
        submit_hook(
            &mut pool,
            &config,
            &seams,
            ScriptEvent::Added,
            &entry,
            &fixture.download
        ),
        Err(EngineError::PrivacyBlocked(_))
    ));
    config.hook_root = Some(fixture.download.clone());
    let result = submit_hook(
        &mut pool,
        &config,
        &seams,
        ScriptEvent::Added,
        &entry,
        &fixture.download,
    )?
    .ok_or_else(|| io::Error::other("missing allowed hook job"))?;
    assert!(result.await??.is_none());
    config.raw_settings = object([
        ("script_torrent_added_enabled", true.into()),
        ("script_torrent_added_filename", path_value(&outside)),
    ]);
    let result = submit_hook(
        &mut pool,
        &config,
        &seams,
        ScriptEvent::Added,
        &entry,
        &fixture.download,
    )?
    .ok_or_else(|| io::Error::other("missing confined hook job"))?;
    assert!(matches!(result.await?, Err(EngineError::PathEscape(_))));
    let calls = recorder.drain()?;
    let [call] = calls.as_slice() else {
        return Err(io::Error::other("expected one hook").into());
    };
    assert_eq!(call.program, script);
    let env = call.environment();
    assert_eq!(
        env.get(OsStr::new("TZ")).map(|value| value.as_os_str()),
        Some(OsStr::new("UTC"))
    );
    assert_eq!(
        env.get(OsStr::new("TR_TORRENT_ID"))
            .map(|value| value.as_os_str()),
        Some(OsStr::new("7"))
    );
    assert!(!env.contains_key(OsStr::new("FIXTURE_SECRET")));
    assert!(env.contains_key(OsStr::new("PATH")));
    Ok(())
}

#[test]
fn confinement_distinguishes_regular_files_symlinks_and_hardlinks() -> TestResult {
    let fixture = Fixture::new("storage")?;
    fs::write(
        fixture.download.join("link-target"),
        b"ordinary local fixture",
    )?;
    fs::write(fixture.download.join("single"), b"single link fixture")?;
    fs::write(fixture.download.join("shared"), b"hard link fixture")?;
    fs::hard_link(
        fixture.download.join("shared"),
        fixture.download.join("hard"),
    )?;
    std::os::unix::fs::symlink("link-target", fixture.download.join("soft"))?;
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    for profile in [COMPAT, STRICT] {
        let root = ConfinedDir::open_root(&fixture.download, profile)?;
        assert!(root.open_file(Path::new("single"), opts, profile).is_ok());
        let open = |n: &str, o| root.open_file(Path::new(n), o, profile).is_ok();
        assert!(open("hard", opts), "hard rdonly");
        assert_eq!(open("soft", opts), profile == COMPAT, "soft rdonly");
        let wr = FileOpenOptions::new(OFlag::O_WRONLY, 0);
        assert_eq!(open("hard", wr), profile == COMPAT, "hard wronly");
    }
    let config = fixture.config(STRICT)?;
    assert!(
        config
            .roots
            .validate(&fixture.download.join("single"))
            .is_ok()
    );
    assert!(matches!(
        config.roots.validate(&fixture.download.join("soft")),
        Err(EngineError::PathEscape(_))
    ));
    assert!(matches!(
        config.roots.validate(&fixture.config),
        Err(EngineError::PathEscape(_))
    ));
    Ok(())
}
