use std::ffi::OsStr;
use std::fs;
use std::io;
use std::sync::mpsc;
use std::time::Duration;

use tokio::runtime::Builder;
use tokio::sync::oneshot;
use tokio::time::Instant;
use tr_codec::InfoHash;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

use crate::disk::lock::{acquire_config_lock, acquire_config_lock_with_timeout};
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::seams::{EngineSeams, EnvMode, HOOK_ENV_KEYS, HookMode, HookRecorder};
use crate::session::init::StartupState;
use crate::session::on_io::{
    VerifyResult, on_block_received, on_piece_completed, on_verify_result,
};
use crate::session::scripts::{ScriptEvent, submit_hook};
use crate::session::session_core_tests::{COMPAT, Fixture, STRICT, TestResult};
use crate::session::shutdown::{ShutdownIo, close_session};
use crate::session::{Engine, MAX_CLOSE_TIME};
use crate::spawner::DnsProcPool;
use crate::torrent::completion::CompletionIo;
use crate::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use crate::torrent::state::TorrentEntry;

#[tokio::test]
async fn engine_close_returns_the_lock_after_saving() -> TestResult {
    let fixture = Fixture::new("engine-close")?;
    let lock = acquire_config_lock(&fixture.config)?;
    let cfg = fixture.config(COMPAT, parse(br#"{"peer_port":51413}"#)?)?;
    let seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let engine = Engine::start(cfg, seams, lock).await?;
    let (report, returned) = engine.close(Duration::from_secs(60)).await;
    assert!(report.disk_pool_drained && report.stats_saved && !report.timed_out);
    assert!(report.elapsed <= MAX_CLOSE_TIME);
    assert_eq!(
        parse(&fs::read(fixture.config.join("settings.json"))?)?
            .get("peer-port")
            .and_then(Value::as_u64),
        Some(51413)
    );
    assert_lock_held(&fixture)?;
    drop(returned);
    let _reacquired = acquire_config_lock(&fixture.config)?;
    Ok(())
}

fn assert_lock_held(fixture: &Fixture) -> TestResult {
    assert!(matches!(
        acquire_config_lock_with_timeout(&fixture.config, Duration::ZERO, Duration::ZERO),
        Err(EngineError::ConfigLockContended)
    ));
    Ok(())
}

#[test]
fn stalled_process_workers_leave_queued_work_undispatched_until_runtime_shutdown() -> TestResult {
    let fixture = Fixture::new("stalled-process")?;
    let lock = acquire_config_lock(&fixture.config)?;
    let runtime = Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()?;
    let mut release = Vec::new();
    let result: TestResult = runtime.block_on(async {
        let seams = EngineSeams::default();
        let config = fixture.config(COMPAT, parse(b"{}")?)?;
        let state = StartupState::load(&config, &seams)?;
        let mut io = ShutdownIo::default();
        for _ in 0..2 {
            let (start, started) = oneshot::channel();
            let (tx, rx) = mpsc::channel::<()>();
            release.push(tx);
            let _reply = io.dns.try_submit(move || {
                let _ = start.send(());
                let _ = rx.recv();
            })?;
            started.await?;
        }
        let forbidden = fixture.root.join("queued-hook-ran");
        let queued = io
            .dns
            .try_submit(move || fs::write(forbidden, b"unexpected"))?;
        let deadline = Instant::now() + MAX_CLOSE_TIME;
        let report = close_session(state, &config, &seams, &lock, io, deadline, |_| {
            std::future::ready(())
        })
        .await;
        assert!(report.elapsed <= MAX_CLOSE_TIME);
        assert!(report.stats_saved && report.disk_pool_drained);
        assert_eq!(report.dns_proc_stalled_active, 2);
        assert_eq!(report.dns_proc_dropped_queued, 1);
        assert!(queued.await.is_err());
        assert_lock_held(&fixture)?;
        Ok(())
    });
    drop(release);
    runtime.shutdown_timeout(Duration::from_secs(1));
    result?;
    assert!(!fixture.root.join("queued-hook-ran").try_exists()?);
    assert_lock_held(&fixture)?;
    drop(lock);
    let _reacquired = acquire_config_lock(&fixture.config)?;
    Ok(())
}

#[tokio::test]
async fn strict_hook_checks_root_before_recording_allowlisted_environment() -> TestResult {
    let fixture = Fixture::new("hook")?;
    let root = fixture.root.join("hooks");
    fs::create_dir(&root)?;
    let script = root.join("script");
    fs::write(&script, b"fixture only")?;
    let escaped = fixture.root.join("escaped");
    fs::write(&escaped, b"outside hook root")?;
    std::os::unix::fs::symlink(escaped, root.join("escape"))?;
    let raw = parse(
        br#"{"script_torrent_added_enabled":true,"script_torrent_added_filename":"script"}"#,
    )?;
    let mut config = fixture.config(STRICT, raw)?;
    let recorder = HookRecorder::default();
    let seams = EngineSeams {
        env: EnvMode::Fixed(
            [
                ("PATH".into(), "/bin".into()),
                ("TZ".into(), "".into()),
                ("TR_TORRENT_HOOK_ROOT".into(), root.as_os_str().to_owned()),
                ("SECRET".into(), "never passed".into()),
            ]
            .into(),
        ),
        hooks: HookMode::DryRun(recorder.clone()),
        ..EngineSeams::default()
    };
    let mut pool = DnsProcPool::new(2);
    let torrent = crate::torrent::Torrent::from_magnet(
        crate::torrent::TorrentId(1),
        InfoHash::from_bytes([1; 20]),
    );
    let entry = TorrentEntry::new(
        torrent,
        fixture.download.to_string_lossy().into_owned(),
        None,
        1,
    );
    config.allow_scripts = true;
    let submit = |pool: &mut DnsProcPool, cfg: &crate::session::EngineConfig| {
        submit_hook(
            pool,
            cfg,
            &seams,
            ScriptEvent::Added,
            &entry,
            &fixture.download,
        )
    };
    assert!(matches!(
        submit(&mut pool, &config),
        Err(EngineError::PrivacyBlocked(_))
    ));
    config.hook_root = Some(root);
    let mut outside = config.clone();
    let raw = outside
        .raw_settings
        .as_object_mut()
        .ok_or(EngineError::ConfigCorrupt)?;
    raw.insert(
        "script_torrent_added_filename".into(),
        Value::String("escape".into()),
    );
    let rejected = submit(&mut pool, &outside)?
        .ok_or_else(|| io::Error::other("root rejection was not evaluated"))?;
    assert!(matches!(rejected.await?, Err(EngineError::PathEscape(_))));
    let reply =
        submit(&mut pool, &config)?.ok_or_else(|| io::Error::other("hook was not queued"))?;
    assert!(reply.await??.is_none());
    let records = recorder.drain()?;
    let [invocation] = records.as_slice() else {
        return Err(io::Error::other("expected one recorded hook").into());
    };
    assert_eq!(invocation.program, script);
    let env = invocation.environment();
    assert_eq!(env.len(), 12);
    assert!(
        HOOK_ENV_KEYS
            .iter()
            .all(|key| env.contains_key(OsStr::new(key)))
    );
    assert_eq!(
        env.get(OsStr::new("PATH")).and_then(|s| s.to_str()),
        Some("/bin")
    );
    assert!(env.contains_key(OsStr::new("TZ")));
    assert!(!env.contains_key(OsStr::new("TR_TORRENT_HOOK_ROOT")));
    assert!(!env.contains_key(OsStr::new("SECRET")));
    Ok(())
}

#[test]
fn stale_verify_cannot_complete_a_piece_and_live_completion_replaces_part() -> TestResult {
    let fixture = Fixture::new("completion")?;
    let root = crate::disk::ConfinedDir::open_root(&fixture.download, COMPAT)?;
    fs::write(fixture.download.join("file.part"), b"data")?;
    let hash = InfoHash::from_bytes([7; 20]);
    let meta = TorrentMetainfo {
        info_hash: Some(hash),
        name: "file".into(),
        piece_size: 16_384,
        piece_count: 1,
        pieces: vec![sha1_digest(b"data")],
        total_size: 4,
        files: vec![TorrentFile {
            path: "file".into(),
            length: 4,
            begin_piece: 0,
            end_piece: 0,
            is_pad: false,
        }],
        ..TorrentMetainfo::default()
    };
    let mut lifecycle = TorrentLifecycle::default();
    let id = lifecycle.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: fixture.download.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 1,
        has_local_data_override: Some(true),
    })?;
    let stale = lifecycle.request_verify(id, 2)?;
    lifecycle.stop(id, 3, true)?;
    let live = lifecycle.request_verify(id, 4)?;
    assert_ne!(stale, live);
    let piece = VerifyResult::Piece {
        piece: 0,
        passed: true,
    };
    assert!(!on_verify_result(&mut lifecycle, id, stale, piece, 5)?);
    let entry = lifecycle
        .torrents
        .get_mut(&id)
        .ok_or_else(|| io::Error::other("missing torrent"))?;
    assert!(!entry.torrent.checked_pieces.test(0));
    assert_eq!(on_block_received(entry, 0)?, [0]);
    let mut files = OpenFiles::new();
    let completed = on_piece_completed(
        entry,
        0,
        &mut files,
        CompletionIo {
            root: &root,
            profile: COMPAT,
            rename_partial_files: true,
            now: 6,
        },
        || {
            assert!(
                fixture
                    .download
                    .join("file.part")
                    .try_exists()
                    .map_err(EngineError::from)?
            );
            Ok(())
        },
    )?;
    assert_eq!(completed.completed_files, [0]);
    assert_eq!(fs::read(fixture.download.join("file"))?, b"data");
    assert!(!fixture.download.join("file.part").try_exists()?);
    Ok(())
}
