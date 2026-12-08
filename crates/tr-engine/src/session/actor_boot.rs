#![forbid(unsafe_code)]

//! Engine spawn and close for the session reactor.

use std::io;
use std::time::Duration;

use tokio::sync::{broadcast, oneshot, watch};
use tokio::time::{Instant, timeout_at};

use crate::disk::lock::ConfigLock;
use crate::error::EngineError;
use crate::log::LogRing;
use crate::seams::{EngineSeams, load_local_zone};
use crate::spawner::ReactorTasks;

use super::SessionActor;
use crate::session::init::StartupState;
use crate::session::settings;
use crate::session::{
    CloseReport, ENGINE_EVENT_CAPACITY, Engine, EngineConfig, EngineHandle, EngineInbox,
    MAX_CLOSE_TIME,
};

pub(in crate::session) fn spawn_actor(
    mut config: EngineConfig,
    seams: EngineSeams,
    lock: ConfigLock,
) -> Result<Engine, EngineError> {
    settings::normalize(&mut config.raw_settings)?;
    let mut state = StartupState::load(&config, &seams)?;
    settings::sync_alt_speeds(&mut config, &mut state);
    state.load_torrents(&config, &seams, false)?;
    let restored = state.torrents.torrents.keys().copied().collect();
    let log = LogRing::new(load_local_zone(&seams.env), None);
    let (handle, commands) = EngineHandle::channel();
    let (events, _) = broadcast::channel(ENGINE_EVENT_CAPACITY);
    let ((failure, died), (close, shutdown)) = (watch::channel(None), oneshot::channel());
    let inbox = EngineInbox {
        config,
        state,
        restored,
        seams,
        commands,
        events: events.clone(),
        failure,
        close: shutdown,
    };
    let actor = SessionActor::new(inbox, log.clone(), lock.try_clone()?)?;
    let mut task = ReactorTasks::default();
    task.spawn(actor.run()).map_err(io::Error::other)?;
    Ok(Engine {
        handle,
        log,
        events,
        died,
        close,
        task,
        lock,
    })
}

pub(in crate::session) async fn close_actor(
    mut engine: Engine,
    duration: Duration,
    may_write_config: bool,
) -> (CloseReport, ConfigLock) {
    let start = Instant::now();
    let deadline = start + duration.min(MAX_CLOSE_TIME);
    let _ = engine.close.send(deadline);
    let mut report = match timeout_at(deadline, engine.task.join_next()).await {
        Ok(Some(Ok(actor))) => {
            actor
                .shutdown(&engine.lock, (deadline, may_write_config))
                .await
        }
        Ok(Some(Err(error))) => {
            log::warn!("Session reactor stopped before shutdown: {error}");
            CloseReport::default()
        }
        Ok(None) => CloseReport::default(),
        Err(_) => {
            engine.task.shutdown().await;
            CloseReport {
                timed_out: true,
                ..CloseReport::default()
            }
        }
    };
    report.elapsed = start.elapsed();
    (report, engine.lock)
}

#[cfg(test)]
mod blocklist_boot_tests {
    use std::fs::{self, File};
    use std::net::Ipv6Addr;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use tr_codec::blocklist::{Range, encode_v3};
    use tr_codec::gzip::MAX_BLOCKLIST_BODY;
    use tr_codec::json::{Value, parse};
    use tr_codec::{CodecError, IpAddr as CodecIp};

    use crate::disk::ConfinedDir;
    use crate::disk::lock::acquire_config_lock;
    use crate::error::EngineError;
    use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
    use crate::session::init::{StartupState, load_blocklist_capped};
    use crate::session::{Engine, EngineConfig, settings};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct Fixture {
        root: PathBuf,
        config: PathBuf,
        download: PathBuf,
        blocklists: PathBuf,
    }

    impl Fixture {
        fn new(tag: &str) -> Result<Self, Box<dyn std::error::Error>> {
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
            let name = format!("tr-bl-boot-{tag}-{}-{stamp}", std::process::id());
            let root = std::env::temp_dir().canonicalize()?.join(name);
            let (config, download) = (root.join("config"), root.join("download"));
            let blocklists = config.join("blocklists");
            fs::create_dir_all(&blocklists)?;
            fs::create_dir(&download)?;
            Ok(Self {
                root,
                config,
                download,
                blocklists,
            })
        }

        fn seams() -> EngineSeams {
            EngineSeams {
                env: EnvMode::Fixed(Default::default()),
                ..EngineSeams::default()
            }
        }

        fn config(&self, enabled: bool) -> Result<EngineConfig, Box<dyn std::error::Error>> {
            let mut raw = parse(
                br#"{"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"",
                     "dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false}"#,
            )?;
            raw.as_object_mut()
                .ok_or("settings object")?
                .insert("blocklist_enabled".into(), Value::from(enabled));
            settings::normalize(&mut raw)?;
            let env = EnvMode::Fixed(Default::default());
            let roots = StorageRoots::new(&self.download, None, None, &env)?
                .with_config_dir(&self.config)?;
            Ok(EngineConfig {
                raw_settings: raw,
                config_dir: self.config.clone(),
                profile: PrivacyProfile::UpstreamCompat,
                roots,
                allow_scripts: false,
                hook_root: None,
                allow_private_fetch: false,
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

    fn v4(a: [u8; 4], b: [u8; 4]) -> Range {
        let (first, second) = (CodecIp::V4(a), CodecIp::V4(b));
        Range { first, second }
    }

    fn v6(lo: u16, hi: u16) -> Range {
        let mk = |n| CodecIp::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, n).octets());
        let (first, second) = (mk(lo), mk(hi));
        Range { first, second }
    }

    #[test]
    fn boot_fails_closed_when_enabled_and_skips_oversized_when_disabled() -> TestResult {
        let fx = Fixture::new("boot")?;
        File::create(fx.blocklists.join("huge.txt"))?.set_len(MAX_BLOCKLIST_BODY as u64 + 1)?;
        let seams = Fixture::seams();
        let res = StartupState::load(&fx.config(true)?, &seams);
        assert!(matches!(
            res,
            Err(EngineError::Codec(CodecError::TooLarge { max })) if max == MAX_BLOCKLIST_BODY
        ));
        let state = StartupState::load(&fx.config(false)?, &seams)?;
        assert!(!state.blocklist.is_enabled() && state.blocklist.ranges().is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn reload_oversized_blocklist_fails_closed_and_preserves_snapshot() -> TestResult {
        let fx = Fixture::new("reload")?;
        fs::write(
            fx.blocklists.join("good.txt"),
            b"a:10.0.0.1-10.0.0.10\nb:10.0.1.1-10.0.1.10\n",
        )?;
        let lock = acquire_config_lock(&fx.config)?;
        let engine = Engine::start(fx.config(true)?, Fixture::seams(), lock).await?;
        let handle = engine.handle();
        let fields = Some(vec!["blocklist_size".to_owned()]);
        let size = handle.session_get(fields.clone()).await?;
        assert_eq!(size.get("blocklist_size").and_then(Value::as_u64), Some(2));

        fs::remove_file(fx.blocklists.join("good.txt"))?;
        fs::write(fx.blocklists.join("other.txt"), b"c:10.0.2.1-10.0.2.10\n")?;
        File::create(fx.blocklists.join("huge.txt"))?.set_len(MAX_BLOCKLIST_BODY as u64 + 1)?;
        let reload_res = handle.reload(fx.config(true)?).await;
        assert!(matches!(
            reload_res,
            Err(EngineError::Codec(CodecError::TooLarge { max })) if max == MAX_BLOCKLIST_BODY
        ));
        let kept = handle.session_get(fields.clone()).await?;
        assert_eq!(kept.get("blocklist_size").and_then(Value::as_u64), Some(2));

        fs::remove_file(fx.blocklists.join("huge.txt"))?;
        handle.reload(fx.config(true)?).await?;
        let next = handle.session_get(fields).await?;
        assert_eq!(next.get("blocklist_size").and_then(Value::as_u64), Some(1));
        let (_report, _lock) = engine.close_without_saving(Duration::from_secs(5)).await;
        Ok(())
    }

    #[test]
    fn multi_file_streaming_merge_collapses_duplicates_and_enforces_cap() -> TestResult {
        let fx = Fixture::new("collapse")?;
        fs::write(
            fx.blocklists.join("a.txt"),
            b"r1:10.0.0.1-10.0.0.10\nr2:10.0.0.5-10.0.0.20\nr3:2001:db8::1-2001:db8::10\n",
        )?;
        let bin = encode_v3(&[v4([10, 0, 0, 2], [10, 0, 0, 15]), v6(5, 0x20)]);
        fs::write(fx.blocklists.join("b.bin"), bin)?;
        let mixed = Range {
            first: CodecIp::V4([1; 4]),
            second: CodecIp::V6(Ipv6Addr::LOCALHOST.octets()),
        };
        let corrupt = encode_v3(&[v4([198, 51, 100, 1], [198, 51, 100, 5]), mixed]);
        fs::write(fx.blocklists.join("c_bad.bin"), corrupt)?;
        let dir = ConfinedDir::open_root(&fx.blocklists, PrivacyProfile::UpstreamCompat)?;
        let list = load_blocklist_capped(&dir, &fx.config(true)?, true, 2)?;
        assert_eq!(list.ranges().len(), 2);
        assert!(list.is_blocked("10.0.0.15".parse()?) && list.is_blocked("2001:db8::18".parse()?));
        assert!(!list.is_blocked("198.51.100.2".parse()?));

        let over = Fixture::new("union-over")?;
        fs::write(
            over.blocklists.join("a.txt"),
            b"r1:10.0.0.1-10.0.0.2\nr2:10.0.1.1-10.0.1.2\n",
        )?;
        let bin_over = encode_v3(&[
            v4([10, 0, 2, 1], [10, 0, 2, 2]),
            v4([10, 0, 3, 1], [10, 0, 3, 2]),
        ]);
        fs::write(over.blocklists.join("b.bin"), bin_over)?;
        let dir = ConfinedDir::open_root(&over.blocklists, PrivacyProfile::UpstreamCompat)?;
        let err = load_blocklist_capped(&dir, &over.config(true)?, true, 3);
        assert!(matches!(
            err,
            Err(EngineError::Codec(CodecError::TooLarge { max: 3 }))
        ));
        let disabled = load_blocklist_capped(&dir, &over.config(false)?, false, 3)?;
        assert!(!disabled.is_enabled() && disabled.ranges().is_empty());
        Ok(())
    }
}
