use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use log::{Level, LevelFilter, Log, Record};
use tr_codec::tzif::LocalZone;

use crate::error::EngineError;
use crate::log::{LOG_CAPACITY, LogRing};
use crate::seams::{
    ClockMode, EngineSeams, EnvMode, HookInvocation, HookMode, HookRecorder, ManualClock,
    PrivacyProfile, RngMode, StorageRoots, UdpMode, load_local_zone,
};

#[test]
fn manual_clock_shared_between_engine_seams() {
    let clock = ManualClock::new(-1);
    let seams = EngineSeams {
        clock: ClockMode::Manual(clock.clone()),
        ..EngineSeams::default()
    };
    assert_eq!(seams.clock.now_unix(), -1);
    clock.advance(Duration::from_millis(1235));
    assert_eq!(seams.clock.now_millis(), 1234);
    assert_eq!(seams.clone().clock.now_unix(), 1);
    clock.set_millis(i64::MAX - 1);
    clock.advance(Duration::from_millis(5));
    assert_eq!(seams.clock.now_millis(), i64::MAX);
    assert_eq!(seams.udp, UdpMode::Kernel);
}

#[test]
fn seeded_rng_is_repeatable_and_advances() -> Result<(), std::io::Error> {
    let (mut a, mut b) = (RngMode::Seeded(412), RngMode::Seeded(412));
    let first = a.next_u64()?;
    assert_eq!(b.next_u64()?, first);
    b.fill_bytes(&mut [])?;
    for _ in 0..16 {
        let next = a.next_u64()?;
        assert_eq!(b.next_u64()?, next);
        assert_ne!(first, next);
    }
    Ok(())
}

#[test]
fn fixed_environment_drives_zone_and_hook_allowlist() -> Result<(), std::io::Error> {
    let env = EnvMode::Fixed(BTreeMap::from([
        ("PATH".into(), "/bin".into()),
        ("TZ".into(), "EST5EDT,M3.2.0,M11.1.0".into()),
        ("CURL_CA_BUNDLE".into(), "/ca.pem".into()),
        ("TR_RPC_PASSWORD".into(), "secret".into()),
    ]));
    assert_eq!(env.var("CURL_CA_BUNDLE").as_deref(), Some("/ca.pem"));
    assert_eq!(env.var("HOME"), None);
    assert_eq!(load_local_zone(&env).offset_at(0), (-18_000, false));
    assert_eq!(
        load_local_zone(&EnvMode::Fixed(BTreeMap::new())),
        LocalZone::utc()
    );

    let recorder = HookRecorder::default();
    let hook = HookMode::DryRun(recorder.clone());
    let vars = BTreeMap::from([
        ("TR_TORRENT_ID".into(), "42".into()),
        ("TR_TORRENT_NAME".into(), "ubuntu.iso".into()),
        ("TR_RPC_PASSWORD".into(), "secret".into()),
        ("PATH".into(), "/untrusted".into()),
    ]);
    let invocation = HookInvocation::new(PathBuf::from("/nonexistent/hook"), &env, &vars);
    assert_eq!(hook.run(invocation.clone())?, None);
    assert_eq!(
        recorder.drain()?.as_slice(),
        std::slice::from_ref(&invocation)
    );
    assert!(recorder.drain()?.is_empty());
    let allowed = invocation.environment();
    assert_eq!(allowed.len(), 4);
    assert_eq!(allowed.get(&OsString::from("PATH")), Some(&"/bin".into()));
    assert!(!allowed.contains_key(&OsString::from("TR_RPC_PASSWORD")));
    Ok(())
}

#[test]
fn vpn_roots_block_config_siblings_symlinks_and_hardlinks() -> Result<(), EngineError> {
    assert_eq!(PrivacyProfile::default(), PrivacyProfile::UpstreamCompat);
    assert!(!PrivacyProfile::UpstreamCompat.is_strict());
    assert!(PrivacyProfile::VpnStrict.is_strict());

    struct Sandbox(PathBuf);
    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let path = fs::canonicalize(std::env::temp_dir())?.join(format!(
        "tr-engine-seams-{}-{:x}",
        std::process::id(),
        RngMode::Os.next_u64()?,
    ));
    fs::create_dir(&path)?;
    let sandbox = Sandbox(path);
    let download = sandbox.0.join("download");
    let nested = download.join("complete");
    let config = download.join("config");
    let extra = sandbox.0.join("extra");
    for path in [&nested, &config, &extra] {
        fs::create_dir_all(path)?;
    }
    fs::write(extra.join("source"), b"sample")?;
    fs::hard_link(extra.join("source"), download.join("linked.torrent"))?;
    symlink(&extra, download.join("symlink"))?;

    let env = EnvMode::Fixed(BTreeMap::from([(
        "TR_ALLOWED_FILE_ROOTS".into(),
        extra.clone().into_os_string(),
    )]));
    let roots =
        StorageRoots::new(&download, Some(&nested), None, &env)?.with_config_dir(&config)?;
    let missing = nested.join("new.torrent");
    assert_eq!(roots.validate(&missing)?.as_path(), missing);
    assert_eq!(roots.validate(&missing)?.root(), nested);
    assert_eq!(roots.validate(&extra)?.root(), extra);
    for invalid in [
        PathBuf::from("/config/settings.json"),
        sandbox.0.join("download-sibling/source"),
        download.join("../extra/source"),
        config.join("settings.json"),
        download.join("symlink/source"),
        download.join("linked.torrent"),
        PathBuf::from("relative"),
    ] {
        assert!(
            matches!(roots.validate(&invalid), Err(EngineError::PathEscape(_))),
            "{invalid:?}"
        );
    }
    assert!(roots.validate(Path::new("/")).is_err());
    Ok(())
}

fn log_at(ring: &LogRing, level: Level, line: u32, message: &str) {
    ring.log(
        &Record::builder()
            .level(level)
            .target("test")
            .file(Some("seams_tests.rs"))
            .line(Some(line))
            .args(format_args!("{message}"))
            .build(),
    );
}

#[test]
fn log_ring_strips_escape_sequences_redacts_secrets_and_preserves_peer_ids()
-> Result<(), EngineError> {
    let zone = LocalZone::from_posix_tz("EST5")?;
    let ring = LogRing::new(zone, Some(UNIX_EPOCH + Duration::from_millis(1234)));
    ring.set_queue_enabled(true);
    log_at(&ring, Level::Info, 1, "filtered at the default Error level");
    ring.set_level(LevelFilter::Info);
    for message in [
        "torrent\r\n\x00\x1b[31m -TR4140-0123456789ab\x1b[0m\x7f",
        "Authorization: Bearer token-value",
        "request cookie: auth=another-token",
        "rpc_password: a-plaintext-secret",
        "stored {a94a8fe5ccb19ba61c4c0873d391e987982fbbd3salt",
        "tracker https://user:pass@example.test/announce?passkey=abc#fragment",
        "tracker https://example.test/announce?passkey=abc#fragment",
        "passkey = abc",
        "one\x1b]8;;https://secret.example\x07two",
    ] {
        log_at(&ring, Level::Info, 2, message);
    }

    let entries = ring.clone().drain();
    assert!(
        entries
            .iter()
            .all(|entry| entry.timestamp == "1969-12-31T19:00:01.234-0500")
    );
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.message.as_str())
            .collect::<Vec<_>>(),
        [
            "torrent -TR4140-0123456789ab",
            "[redacted]",
            "[redacted]",
            "[redacted]",
            "[redacted]",
            "tracker https://example.test",
            "tracker https://example.test:443",
            "[redacted] = [redacted]",
            "onetwo"
        ]
    );
    assert!(ring.snapshot().is_empty());
    Ok(())
}

#[test]
fn log_capacity_and_warning_repeat_budget_are_shared_across_clones() {
    let ring = LogRing::default();
    let shared = ring.clone();
    ring.set_queue_enabled(true);
    ring.set_level(LevelFilter::Info);
    for idx in 0..=LOG_CAPACITY {
        log_at(&shared, Level::Info, 3, &idx.to_string());
    }
    let entries = ring.drain();
    assert_eq!(entries.len(), LOG_CAPACITY);
    assert_eq!(
        entries.first().map(|entry| entry.message.as_str()),
        Some("1")
    );

    for _ in 0..35 {
        log_at(&ring, Level::Warn, 4, "repeated");
    }
    log_at(&ring, Level::Warn, 5, "distinct site");
    let warnings = shared.drain();
    assert_eq!(warnings.len(), 32);
    assert_eq!(
        warnings
            .iter()
            .filter(|entry| entry.message == "repeated")
            .count(),
        30
    );
    assert_eq!(
        warnings.last().map(|entry| entry.message.as_str()),
        Some("distinct site")
    );
}
