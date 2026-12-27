#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use tr_codec::json::Value;

use crate::disk::lock::acquire_config_lock;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::{Engine, EngineEvent, TorrentAction};
use crate::view::{TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetReq};

use super::{Fixture, TestResult, obj, path_value};

#[tokio::test(flavor = "current_thread")]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test exercises live engine commands and cleanup"
)]
async fn reactor_dispatches_engine_commands_and_hands_back_the_config_lock() -> TestResult {
    let fixture = Fixture::new()?;
    let config = fixture.config(PrivacyProfile::UpstreamCompat)?;
    let engine = Engine::start(
        config.clone(),
        fixture.seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let mut events = engine.events();
    assert!(engine.died().borrow().is_none());
    assert_eq!(handle.load_torrents(true).await?, 0);
    assert!(handle.session_get(None).await?.get("rpc_version").is_some());
    assert!(handle.session_stats().await?.get("current_stats").is_some());
    handle
        .session_set(obj([("speed_limit_down", 113.into())]))
        .await?;
    assert_eq!(
        handle
            .settings()
            .await?
            .get("speed_limit_down")
            .and_then(Value::as_u64),
        Some(113)
    );
    handle
        .group_set(obj([
            ("name", "group-a".into()),
            ("speed_limit_up", 2.into()),
        ]))
        .await?;
    assert_eq!(
        handle
            .group_get(Some(vec!["group-a".into()]))
            .await?
            .pointer("/group/0/name")
            .and_then(Value::as_str),
        Some("group-a")
    );
    let path = fixture.torrent_path()?;
    let args = obj([
        ("filename", path_value(&path)),
        ("paused", true.into()),
        ("sequential_download", true.into()),
        ("sequential_download_from_piece", 0.into()),
    ]);
    let reply = handle.torrent_add(args.clone()).await?;
    let id = reply
        .pointer("/torrent_added/id")
        .and_then(Value::as_u64)
        .and_then(|id| u32::try_from(id).ok())
        .ok_or_else(|| io::Error::other("missing added torrent"))?;
    assert_eq!(
        handle
            .torrent_add(args)
            .await?
            .pointer("/torrent_duplicate/id")
            .and_then(Value::as_u64),
        Some(u64::from(id))
    );
    let hash = reply
        .pointer("/torrent_added/hash_string")
        .and_then(Value::as_str)
        .ok_or_else(|| io::Error::other("missing torrent hash"))?;
    let selected = TorrentGetIds::Selected(vec![TorrentGetId::Id(id)]);
    handle
        .torrent_action(selected.clone(), TorrentAction::Stop)
        .await?;
    handle
        .torrent_set(obj([
            ("ids", id.into()),
            ("labels", Value::from(vec!["test"])),
            ("files_unwanted", Value::Array(vec![])),
            ("priority_high", Value::Array(vec![])),
            ("tracker_list", "https://tracker.example/announce".into()),
        ]))
        .await?;
    handle
        .torrent_set(obj([("ids", id.into()), ("upload_limit", 64.into())]))
        .await?;
    let err = handle
        .torrent_set(obj([
            ("ids", id.into()),
            (
                "tracker_add",
                Value::from(vec!["https://tracker.example/announce"]),
            ),
        ]))
        .await
        .err()
        .ok_or_else(|| io::Error::other("expected unchanged announce list error"))?;
    assert!(err.to_string().contains("error setting announce list"));
    let stored = fs::read(
        fixture
            .config
            .join("torrents")
            .join(format!("{hash}.torrent")),
    )?;
    let persisted = tr_codec::metainfo::parse_torrent(&stored)?;
    assert_eq!(
        persisted.info_hash,
        Some(tr_codec::InfoHash::from_hex(hash)?)
    );
    assert_eq!(
        persisted
            .announce_list
            .entries()
            .first()
            .map(|tracker| tracker.announce.as_str()),
        Some("https://tracker.example/announce")
    );
    let table = handle
        .torrent_get(TorrentGetReq {
            ids: selected,
            fields: vec![
                "id".into(),
                "wanted".into(),
                "priorities".into(),
                "sequential_download".into(),
            ],
            format: TorrentGetFormat::Table,
        })
        .await?;
    assert_eq!(
        table.torrents.pointer("/1/1/0").and_then(Value::as_bool),
        Some(false)
    );
    assert_eq!(
        table.torrents.pointer("/1/2/0").and_then(Value::as_i64),
        Some(1)
    );
    assert_eq!(
        table.torrents.pointer("/1/3").and_then(Value::as_bool),
        Some(true)
    );
    fs::write(fixture.downloads.join("fixture.txt"), b"data")?;
    let destination = fixture.downloads.join("dest");
    fs::create_dir(&destination)?;
    handle
        .torrent_set_location(obj([
            ("ids", id.into()),
            ("location", path_value(&destination)),
            ("move", true.into()),
        ]))
        .await?;
    assert_eq!(fs::read(destination.join("fixture.txt"))?, b"data");
    assert!(!fixture.downloads.join("fixture.txt").exists());
    handle
        .torrent_rename_path(obj([
            ("ids", id.into()),
            ("path", "fixture.txt".into()),
            ("name", "renamed.txt".into()),
        ]))
        .await?;
    assert_eq!(fs::read(destination.join("renamed.txt"))?, b"data");
    assert!(
        handle
            .free_space(destination.clone())
            .await?
            .get("size_bytes")
            .is_some()
    );
    assert!(handle.blocklist_update().await.is_err());
    assert!(
        handle
            .port_test(obj([("ip_protocol", "invalid".into())]))
            .await
            .is_err()
    );
    handle
        .torrent_remove(obj([
            ("ids", Value::from(vec![id, id])),
            ("delete_local_data", true.into()),
        ]))
        .await?;
    assert!(!destination.join("renamed.txt").exists());
    let mut removals = 0;
    while let Ok(event) = events.try_recv() {
        removals += usize::from(event == EngineEvent::TorrentRemoved(id));
    }
    assert_eq!(removals, 1);
    handle.reload(config).await?;
    handle.save_state().await?;
    let _ = handle.drain_log().await?;
    let (report, lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    assert!(report.disk_pool_drained);
    assert!(acquire_config_lock_with_zero_wait(&fixture.config).is_err());
    drop(lock);
    let _ = acquire_config_lock(&fixture.config)?;
    let invocations = fixture.recorder.drain()?;
    assert_eq!(invocations.len(), 1);
    Ok(())
}

fn acquire_config_lock_with_zero_wait(path: &Path) -> Result<crate::ConfigLock, EngineError> {
    crate::disk::lock::acquire_config_lock_with_timeout(
        path,
        Duration::ZERO,
        Duration::from_millis(1),
    )
}

#[tokio::test(flavor = "current_thread")]
async fn action_deduplicates_ids_and_honors_queue_order() -> TestResult {
    let fixture = Fixture::new()?;
    let engine = Engine::start(
        fixture.config(PrivacyProfile::UpstreamCompat)?,
        fixture.seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let mut events = engine.events();
    let mut ids = Vec::new();
    for digit in ["01", "02"] {
        let magnet = format!("magnet:?xt=urn:btih:{}&dn=paused", digit.repeat(20));
        let reply = handle
            .torrent_add(obj([("filename", magnet.into()), ("paused", true.into())]))
            .await?;
        let id = reply
            .pointer("/torrent_added/id")
            .and_then(Value::as_u64)
            .and_then(|id| u32::try_from(id).ok())
            .ok_or_else(|| io::Error::other("missing magnet ID"))?;
        ids.push(id);
    }
    let [first, second] = ids.as_slice() else {
        return Err(io::Error::other("expected two magnets").into());
    };
    let select =
        |ids: &[u32]| TorrentGetIds::Selected(ids.iter().copied().map(TorrentGetId::Id).collect());
    handle
        .torrent_action(select(&[*first, *first]), TorrentAction::StartNow)
        .await?;
    let mut changed = 0;
    while let Ok(event) = events.try_recv() {
        changed += usize::from(event == EngineEvent::TorrentChanged(*first));
    }
    assert_eq!(changed, 1);
    handle
        .torrent_action(select(&[*first]), TorrentAction::Reannounce)
        .await?;
    handle
        .torrent_action(select(&[*first]), TorrentAction::Stop)
        .await?;
    for (action, position) in [
        (TorrentAction::MoveTop, 0),
        (TorrentAction::MoveDown, 1),
        (TorrentAction::MoveUp, 0),
        (TorrentAction::MoveBottom, 1),
    ] {
        handle.torrent_action(select(&[*second]), action).await?;
        let view = handle
            .torrent_get(TorrentGetReq {
                ids: select(&[*second]),
                fields: vec!["queue_position".into()],
                format: TorrentGetFormat::Object,
            })
            .await?;
        assert_eq!(
            view.torrents
                .pointer("/0/queue_position")
                .and_then(Value::as_u64),
            Some(position)
        );
    }
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    Ok(())
}
