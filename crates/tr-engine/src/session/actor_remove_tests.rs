//! `torrent_remove` while an internal per-torrent disk job is in flight.

use tokio::sync::oneshot;
use tr_codec::InfoHash;
use tr_codec::json::Value;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

use super::SessionActor;
use super::actor_verify::post::memleak_tests::make_actor;
use crate::seams::ManualClock;
use crate::session::EngineCommand;
use crate::torrent::TorrentId;
use crate::torrent::lifecycle::AddTorrentParams;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn add_seeding(
    actor: &mut SessionActor,
    download_dir: String,
) -> Result<TorrentId, Box<dyn std::error::Error>> {
    let hash = InfoHash::from_bytes([0x66; 20]);
    let meta = TorrentMetainfo {
        info_hash: Some(hash),
        name: "r.bin".into(),
        piece_size: 16_384,
        piece_count: 1,
        pieces: vec![[0x66; 20]],
        total_size: 16_384,
        files: vec![TorrentFile {
            path: "r.bin".into(),
            length: 16_384,
            begin_piece: 0,
            end_piece: 1,
            is_pad: false,
        }],
        ..TorrentMetainfo::default()
    };
    let id = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir,
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    Ok(id)
}

fn remove_args(id: TorrentId) -> Value {
    Value::Object(
        [(
            "ids".to_owned(),
            Value::Array(vec![Value::from(u64::from(id.0))]),
        )]
        .into_iter()
        .collect(),
    )
}

/// The chaos flake: verify finished (status seeding), then `refresh_verified_paths` holds the
/// torrent's `torrent_jobs` slot off-reactor. A remove in that window must wait for the job,
/// not fail with `Busy`.
#[tokio::test(flavor = "current_thread")]
async fn remove_waits_for_an_internal_torrent_job_instead_of_failing_busy() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-defer")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);

    let (tx, mut rx) = oneshot::channel();
    actor
        .on_command(EngineCommand::TorrentRemove(remove_args(id), tx))
        .await;
    let early = rx.try_recv();
    assert!(
        matches!(early, Err(oneshot::error::TryRecvError::Empty)),
        "remove answered while the torrent job was pending: {early:?}"
    );
    assert!(actor.inbox.state.torrents.torrents.contains_key(&id));

    actor.work.torrent_jobs.remove(&id);
    actor.drain_deferred_removes();
    let done = actor
        .work
        .completed
        .recv()
        .await
        .ok_or("no remove completion")?;
    actor.work.pending = actor.work.pending.saturating_sub(1);
    actor.on_completion(done).await;
    assert!(rx.await?.is_ok());
    assert!(!actor.inbox.state.torrents.torrents.contains_key(&id));
    Ok(())
}

fn is_closed(result: Result<Value, crate::error::EngineError>) -> bool {
    result
        .err()
        .and_then(|e| crate::session::EngineHandleError::from_engine_error(&e))
        == Some(crate::session::EngineHandleError::Closed)
}

#[tokio::test(flavor = "current_thread")]
async fn a_remove_drained_while_still_blocked_is_queued_again() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-requeue")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);
    let (tx, mut rx) = oneshot::channel();
    actor
        .on_command(EngineCommand::TorrentRemove(remove_args(id), tx))
        .await;
    actor.drain_deferred_removes();
    assert!(matches!(
        rx.try_recv(),
        Err(oneshot::error::TryRecvError::Empty)
    ));
    assert_eq!(actor.reload_pin.take_deferred_removes().len(), 1);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn invalid_ids_are_answered_at_once_and_never_queued() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-invalid")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);
    for (saving, ids) in [false, true].into_iter().flat_map(|saving| {
        [
            Value::from("not-a-hash"),
            Value::Array(vec![Value::from(9_999u64)]),
        ]
        .map(|ids| (saving, ids))
    }) {
        actor.work.saving = saving;
        let args = Value::Object([("ids".to_owned(), ids)].into_iter().collect());
        let (tx, mut rx) = oneshot::channel();
        actor
            .on_command(EngineCommand::TorrentRemove(args, tx))
            .await;
        let queued = actor.reload_pin.take_deferred_removes().len();
        assert_eq!(queued, 0, "invalid ids were queued (saving: {saving})");
        if matches!(rx.try_recv(), Err(oneshot::error::TryRecvError::Empty)) {
            let done = actor
                .work
                .completed
                .recv()
                .await
                .ok_or("no remove completion")?;
            actor.work.pending = actor.work.pending.saturating_sub(1);
            actor.on_completion(done).await;
        }
        assert!(rx.await.is_ok(), "invalid ids got no answer");
    }
    assert!(actor.inbox.state.torrents.torrents.contains_key(&id));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn closing_answers_queued_removes_with_closed() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-closing")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);
    let (tx, rx) = oneshot::channel();
    actor
        .on_command(EngineCommand::TorrentRemove(remove_args(id), tx))
        .await;
    actor.work.closing = true;
    actor.drain_deferred_removes();
    assert!(is_closed(rx.await?));
    assert!(actor.reload_pin.take_deferred_removes().is_empty());
    Ok(())
}
