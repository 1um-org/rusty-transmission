#![forbid(unsafe_code)]

use std::time::Duration;

use crate::disk::lock::acquire_config_lock;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::session::Engine;

use super::{Fixture, TestResult, obj, path_value};

#[tokio::test(flavor = "current_thread")]
async fn strict_torrent_commands_validate_storage_before_source_io() -> TestResult {
    let fixture = Fixture::new()?;
    let config = fixture.config(PrivacyProfile::VpnStrict)?;
    let engine = Engine::start(
        config,
        fixture.seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let escaped = fixture.config.join("forbidden");
    let candidates = [
        (
            "filename",
            "magnet:?xt=urn:btih:0123456789012345678901234567890123456789",
        ),
        ("filename", "http://127.0.0.1:1/fixture.torrent"),
        ("metainfo", "ZA=="),
    ];
    for (key, source) in candidates {
        let result = handle
            .torrent_add(obj([
                (key, source.into()),
                ("download_dir", path_value(&escaped)),
            ]))
            .await;
        assert!(matches!(result, Err(EngineError::PathEscape(_))));
    }
    let result = handle
        .torrent_add(obj([("filename", path_value(&escaped))]))
        .await;
    assert!(matches!(result, Err(EngineError::PathEscape(_))));
    let result = handle
        .torrent_add(obj([(
            "filename",
            "ftp://127.0.0.1/fixture.torrent".into(),
        )]))
        .await;
    assert!(matches!(result, Err(EngineError::Io(error)) if matches!(
        error.get_ref().and_then(|inner| inner.downcast_ref::<TorrentError>()),
        Some(TorrentError::UnsupportedUrlScheme(scheme)) if scheme == "ftp"
    )));
    assert!(matches!(
        handle.free_space(escaped.clone()).await,
        Err(EngineError::PathEscape(_))
    ));
    assert!(matches!(
        handle
            .torrent_set_location(obj([
                ("location", path_value(&escaped)),
                ("move", true.into())
            ]))
            .await,
        Err(EngineError::PathEscape(_))
    ));
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn save_state_decouples_metainfo_sync_error_from_resume_queue_and_stats() -> TestResult {
    let fixture = Fixture::new()?;
    let config = fixture.config(PrivacyProfile::UpstreamCompat)?;
    let engine = Engine::start(
        config,
        fixture.seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let input = fixture.torrent_path()?;
    let added = handle
        .torrent_add(obj([("filename", path_value(&input))]))
        .await?;
    let hash = added
        .get("torrent_added")
        .and_then(|v| v.get("hash_string"))
        .and_then(tr_codec::json::Value::as_str)
        .ok_or("missing hash_string")?
        .to_owned();
    let stored = fixture
        .config
        .join("torrents")
        .join(format!("{hash}.torrent"));
    let backup = std::fs::read(&stored)?;
    // Replace stored metainfo with a symlink so sync_files_and_dir fails on that entry.
    std::fs::remove_file(&stored)?;
    std::os::unix::fs::symlink("broken", &stored)?;

    // Save must still succeed and persist resume, queue.json, and stats.json.
    handle.save_state().await?;
    assert!(
        fixture
            .config
            .join("resume")
            .join(format!("{hash}.resume"))
            .is_file()
    );
    assert!(fixture.config.join("queue.json").is_file());
    assert!(fixture.config.join("stats.json").is_file());

    // Restore regular metainfo file and verify clean save + shutdown.
    std::fs::remove_file(&stored)?;
    std::fs::write(&stored, backup)?;
    handle.save_state().await?;
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(report.disk_pool_drained && !report.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn close_session_reports_dht_saved_when_routing_table_ready() -> TestResult {
    use std::{net::Ipv4Addr, path::PathBuf};
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcReply};

    use crate::discovery::{
        DiscoveryPolicy, DiscoveryToggles,
        dht::{DhtConfig, DhtHandle},
    };
    use crate::net::{bind::BindAddresses, udp_mux::UdpTx};
    use crate::session::{
        init::StartupState,
        listeners::dht_event_channel,
        shutdown::{ShutdownIo, close_session},
    };
    use crate::spawner::{DnsProcPool, ReactorTasks};

    let fixture = Fixture::new()?;
    let (config, seams) = (
        fixture.config(PrivacyProfile::UpstreamCompat)?,
        fixture.seams(),
    );
    let state = StartupState::load(&config, &seams)?;
    let lock = crate::acquire_config_lock(&fixture.config)?;
    let binds = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::UpstreamCompat)?;
    let policy = DiscoveryPolicy::new(
        PrivacyProfile::UpstreamCompat,
        binds,
        DiscoveryToggles::default(),
    );
    let ((udp, mut sent), (peers_tx, _peers_rx)) = (UdpTx::channel(), dht_event_channel());
    let (mut tasks, mut dns) = (ReactorTasks::default(), DnsProcPool::new(2));
    let dht_cfg = DhtConfig {
        bootstrap_file: PathBuf::new(),
        bootstrap_host: String::new(),
        max_nodes: 300,
        state_dir: state.dirs.config.try_clone()?,
        v4_enabled: true,
        v6_enabled: false,
    };
    let dht = DhtHandle::start(dht_cfg, &seams, policy, udp, peers_tx, &mut tasks, &mut dns)?;
    for n in 1..=40u8 {
        dht.add_node((Ipv4Addr::LOCALHOST, 7000 + u16::from(n)).into());
    }
    for n in 1..=40u8 {
        let pkt = tokio::time::timeout(Duration::from_secs(2), sent.recv())
            .await?
            .ok_or("probe")?;
        let probe = KrpcMessage::decode(&pkt.payload)?;
        let body = KrpcBody::Reply(KrpcReply {
            id: [n; 20],
            ..KrpcReply::default()
        });
        dht.handle_packet(
            pkt.destination,
            &KrpcMessage {
                tid: probe.tid,
                body,
            }
            .encode()?,
        );
    }
    let io = ShutdownIo {
        dht: Some(dht),
        tasks,
        ..ShutdownIo::default()
    };
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    let report = close_session(state, &config, &seams, &lock, io, deadline, |_| async {}).await;
    assert!(report.dht_saved && !report.timed_out && report.disk_pool_drained);
    assert!(fixture.config.join("dht.dat").is_file());
    Ok(())
}
