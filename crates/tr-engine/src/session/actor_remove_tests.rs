//! `torrent_remove` while an internal per-torrent disk job is in flight.

use std::path::{Path, PathBuf};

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

type Res<T> = Result<T, Box<dyn std::error::Error>>;
type TestResult = Res<()>;

pub fn add_seeding(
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

pub fn remove_args(id: TorrentId) -> Value {
    Value::Object(
        [("ids".to_owned(), Value::Array(vec![Value::from(id.0)]))]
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
    actor.drain_deferred_mutations();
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
    actor.drain_deferred_mutations();
    assert!(matches!(
        rx.try_recv(),
        Err(oneshot::error::TryRecvError::Empty)
    ));
    assert_eq!(actor.reload_pin.take_deferred_mutations().len(), 1);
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
        let queued = actor.reload_pin.take_deferred_mutations().len();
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
    actor.drain_deferred_mutations();
    assert!(is_closed(rx.await?));
    assert!(actor.reload_pin.take_deferred_mutations().is_empty());
    Ok(())
}

const LEGACY: &str = "r.bin.6666666666666666";

/// Writes every state file a remove must delete; returns the torrents and resume folders.
fn write_state_files(config: &Path, hex: &str) -> std::io::Result<(PathBuf, PathBuf)> {
    let (torrents, resume) = (config.join("torrents"), config.join("resume"));
    for name in [hex, LEGACY] {
        std::fs::write(torrents.join(format!("{name}.torrent")), b"t")?;
        std::fs::write(torrents.join(format!("{name}.magnet")), b"m")?;
        std::fs::write(resume.join(format!("{name}.resume")), b"r")?;
    }
    Ok((torrents, resume))
}

fn run_remove(actor: &mut SessionActor, id: TorrentId, delete: bool) -> Res<bool> {
    let mut args = remove_args(id);
    if let Value::Object(map) = &mut args {
        map.insert("delete_local_data".to_owned(), Value::Bool(delete));
    }
    let plan = actor.with_context(|c| c.prepare_remove(&args))?;
    let commit = (plan.job)();
    Ok(actor.with_context(commit)?.error.is_none())
}

/// A directory at a state file's name makes its unlink fail, also as root.
#[tokio::test(flavor = "current_thread")]
async fn a_remove_fails_only_while_the_torrent_can_still_boot() -> TestResult {
    let hex = InfoHash::from_bytes([0x66; 20]).to_hex();
    for (delete, blocked) in [(false, "resume"), (true, "resume"), (false, "torrent")] {
        let (mut actor, tmp) = make_actor(&ManualClock::new(30_000_000), "remove-fail")?;
        let id = add_seeding(&mut actor, tmp.0.join("downloads").display().to_string())?;
        let (torrents, resume) = write_state_files(&tmp.0.join("config"), &hex)?;
        let gone = blocked == "resume";
        let dir = if gone { &resume } else { &torrents };
        let path = dir.join(format!("{hex}.{blocked}"));
        std::fs::remove_file(&path)?;
        std::fs::create_dir(&path)?;

        assert_eq!(run_remove(&mut actor, id, delete)?, gone);
        assert_eq!(
            std::fs::read_dir(torrents)?.count(),
            if gone { 0 } else { 4 }
        );
        assert_eq!(std::fs::read_dir(resume)?.count(), if gone { 1 } else { 2 });
        let entry = actor.inbox.state.torrents.torrents.get(&id);
        assert_eq!(entry.map(|e| e.flags.is_deleting), (!gone).then_some(false));
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn a_remove_deletes_every_state_file() -> TestResult {
    let hex = InfoHash::from_bytes([0x66; 20]).to_hex();
    let (mut actor, tmp) = make_actor(&ManualClock::new(30_000_000), "remove-all")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").display().to_string())?;
    let (torrents, resume) = write_state_files(&tmp.0.join("config"), &hex)?;
    assert!(run_remove(&mut actor, id, false)?);
    for dir in [torrents, resume] {
        assert_eq!(std::fs::read_dir(dir)?.count(), 0);
    }
    assert!(actor.inbox.state.torrents.torrents.is_empty());
    Ok(())
}
