#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::task::{Context, Poll, Waker};
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::json::Value;
use tr_codec::metainfo::{MakemetaInput, makemeta};

use crate::seams::{
    ClockMode, EngineSeams, EnvMode, HookMode, HookRecorder, ManualClock, PrivacyProfile, RngMode,
    StorageRoots,
};

use super::{ENGINE_COMMAND_CAPACITY, EngineConfig, EngineHandle, EngineHandleError};

#[path = "session_commands_tests.rs"]
mod commands_tests;
#[path = "session_peer_tests.rs"]
mod peer_tests;
#[path = "session_privacy_tests.rs"]
mod privacy_tests;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    downloads: PathBuf,
    recorder: HookRecorder,
}

impl Fixture {
    fn new() -> TestResult<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-w5-{}-{stamp}", std::process::id()));
        let config = root.join("config");
        let downloads = root.join("downloads");
        fs::create_dir_all(&config)?;
        fs::create_dir(&downloads)?;
        Ok(Self {
            root,
            config,
            downloads,
            recorder: HookRecorder::default(),
        })
    }

    fn config(&self, profile: PrivacyProfile) -> TestResult<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        let roots =
            StorageRoots::new(&self.downloads, None, None, &env)?.with_config_dir(&self.config)?;
        let ipv6 = if profile.is_strict() { "" } else { "::1" };
        Ok(EngineConfig {
            raw_settings: obj([
                ("download_dir", path_value(&self.downloads)),
                ("bind_address_ipv4", "127.0.0.1".into()),
                ("bind_address_ipv6", ipv6.into()),
                ("peer_port", 0.into()),
                ("dht_enabled", false.into()),
                ("lpd_enabled", false.into()),
                ("port_forwarding_enabled", false.into()),
                ("scrape_paused_torrents_enabled", false.into()),
                ("blocklist_url", "".into()),
                (
                    "script_torrent_added_enabled",
                    (!profile.is_strict()).into(),
                ),
                ("script_torrent_added_filename", "/bin/echo".into()),
            ]),
            config_dir: self.config.clone(),
            profile,
            roots,
            allow_scripts: !profile.is_strict(),
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }

    fn seams(&self) -> EngineSeams {
        EngineSeams {
            clock: ClockMode::Manual(ManualClock::new(200_000)),
            rng: RngMode::Seeded(73),
            env: EnvMode::Fixed(Default::default()),
            hooks: HookMode::DryRun(self.recorder.clone()),
            ..EngineSeams::default()
        }
    }

    fn torrent_path(&self) -> TestResult<PathBuf> {
        let path = self.downloads.join("input.torrent");
        let bytes = makemeta(&MakemetaInput {
            name: "fixture.txt",
            files: &[("fixture.txt", 4)],
            piece_size: 16_384,
            piece_hashes: &[tr_codec::crypto::sha1_digest(b"data")],
            ..MakemetaInput::default()
        })?;
        fs::write(&path, bytes)?;
        Ok(path)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn obj<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn path_value(path: &Path) -> Value {
    path.to_string_lossy().as_ref().into()
}

#[tokio::test(flavor = "current_thread")]
async fn session_handle_rejects_the_sixty_fifth_pending_command() -> TestResult {
    let (handle, mut inbox) = EngineHandle::channel();
    let mut calls: Vec<_> = (0..ENGINE_COMMAND_CAPACITY)
        .map(|_| Box::pin(handle.settings()))
        .collect();
    let mut context = Context::from_waker(Waker::noop());
    for call in &mut calls {
        assert!(matches!(call.as_mut().poll(&mut context), Poll::Pending));
    }
    assert_eq!(inbox.len(), 64);
    let error = handle
        .settings()
        .await
        .err()
        .ok_or_else(|| io::Error::other("unexpected acceptance"))?;
    assert_eq!(
        EngineHandleError::from_engine_error(&error),
        Some(EngineHandleError::Busy)
    );
    inbox.close();
    let error = handle
        .settings()
        .await
        .err()
        .ok_or_else(|| io::Error::other("unexpected acceptance"))?;
    assert_eq!(
        EngineHandleError::from_engine_error(&error),
        Some(EngineHandleError::Closed)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn reload_replaces_local_blocklists_in_both_privacy_profiles() -> TestResult {
    for profile in [PrivacyProfile::UpstreamCompat, PrivacyProfile::VpnStrict] {
        let fixture = Fixture::new()?;
        let mut config = fixture.config(profile)?;
        let settings = config
            .raw_settings
            .as_object_mut()
            .ok_or_else(|| io::Error::other("missing settings object"))?;
        settings.remove("peer_port");
        let lock = crate::acquire_config_lock(&fixture.config)?;
        let engine = crate::Engine::start(config.clone(), fixture.seams(), lock).await?;
        let handle = engine.handle();
        let fields = vec!["blocklist_size".into(), "blocklist_enabled".into()];
        let blocklist = fixture.config.join("blocklists/local.txt");

        fs::write(
            &blocklist,
            "fixture:192.0.2.1-192.0.2.4\nfixture:198.51.100.1-198.51.100.2\n",
        )?;
        config
            .raw_settings
            .as_object_mut()
            .ok_or_else(|| io::Error::other("missing settings object"))?
            .insert("blocklist_enabled".into(), true.into());
        handle.reload(config.clone()).await?;
        assert_eq!(
            handle.session_get(Some(fields.clone())).await?,
            obj([
                ("blocklist_size", 2.into()),
                ("blocklist_enabled", true.into())
            ])
        );

        fs::remove_file(blocklist)?;
        handle.reload(config).await?;
        assert_eq!(
            handle.session_get(Some(fields)).await?,
            obj([
                ("blocklist_size", 0.into()),
                ("blocklist_enabled", true.into())
            ])
        );
        let (report, _lock) = engine.close(std::time::Duration::from_secs(5)).await;
        assert!(report.disk_pool_drained);
        assert!(!report.timed_out);
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn discovery_toggles_do_not_rebind_live_port() -> TestResult {
    let fixture = Fixture::new()?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let mut config = fixture.config(PrivacyProfile::UpstreamCompat)?;
    let map = config
        .raw_settings
        .as_object_mut()
        .ok_or_else(|| io::Error::other("missing settings object"))?;
    map.insert("peer_port".into(), i64::from(port).into());
    map.insert("dht_enabled".into(), true.into());
    map.insert("lpd_enabled".into(), true.into());
    map.insert("port_forwarding_enabled".into(), true.into());
    let lock = crate::acquire_config_lock(&fixture.config)?;
    let engine = crate::Engine::start(config, fixture.seams(), lock).await?;
    let handle = engine.handle();
    for enabled in [false, true] {
        handle
            .session_set(obj([
                ("dht_enabled", enabled.into()),
                ("lpd_enabled", enabled.into()),
                ("port_forwarding_enabled", enabled.into()),
            ]))
            .await?;
        let reply = handle.session_get(Some(vec!["peer_port".into()])).await?;
        assert_eq!(
            reply.get("peer_port").and_then(Value::as_i64),
            Some(i64::from(port))
        );
    }
    let (report, _lock) = engine.close(std::time::Duration::from_secs(2)).await;
    assert!(!report.timed_out && !report.dht_saved);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn enabling_blocklist_on_oversized_reload_keeps_it_disabled() -> TestResult {
    use crate::error::EngineError;
    use tr_codec::{CodecError, gzip::MAX_BLOCKLIST_BODY};

    let fx = Fixture::new()?;
    let bl_dir = fx.config.join("blocklists");
    fs::create_dir_all(&bl_dir)?;
    fs::File::create(bl_dir.join("huge.txt"))?.set_len(MAX_BLOCKLIST_BODY as u64 + 1)?;
    let mut cfg = fx.config(PrivacyProfile::UpstreamCompat)?;
    cfg.raw_settings
        .as_object_mut()
        .ok_or("obj")?
        .insert("blocklist_enabled".into(), false.into());
    let lock = crate::acquire_config_lock(&fx.config)?;
    let engine = crate::Engine::start(cfg.clone(), fx.seams(), lock).await?;
    let h = engine.handle();
    let fields = Some(vec!["blocklist_enabled".into(), "blocklist_size".into()]);
    cfg.raw_settings
        .as_object_mut()
        .ok_or("obj")?
        .insert("blocklist_enabled".into(), true.into());
    assert!(matches!(
        h.reload(cfg.clone()).await,
        Err(EngineError::Codec(CodecError::TooLarge { max })) if max == MAX_BLOCKLIST_BODY
    ));
    assert_eq!(
        h.session_get(fields.clone()).await?,
        obj([
            ("blocklist_enabled", false.into()),
            ("blocklist_size", 0.into())
        ])
    );
    fs::remove_file(bl_dir.join("huge.txt"))?;
    fs::write(bl_dir.join("ok.txt"), b"ok:10.0.0.1-10.0.0.2\n")?;
    h.reload(cfg).await?;
    assert_eq!(
        h.session_get(fields).await?,
        obj([
            ("blocklist_enabled", true.into()),
            ("blocklist_size", 1.into())
        ])
    );
    let _ = engine
        .close_without_saving(std::time::Duration::from_secs(5))
        .await;
    Ok(())
}
