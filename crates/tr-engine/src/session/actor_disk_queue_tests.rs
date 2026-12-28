//! `torrent_set_location` / `torrent_rename_path` queue like `torrent_remove` while the torrent
//! has disk work in flight (F-4: the `sweep_p0_p1` flake).

use std::path::Path;

use tokio::sync::oneshot;
use tr_codec::json::Value;

use super::SessionActor;
use super::actor_remove_tests::{add_seeding, remove_args};
use super::actor_verify::post::memleak_tests::make_actor;
use crate::error::EngineError;
use crate::seams::ManualClock;
use crate::session::{EngineCommand, EngineHandleError, Reply};
use crate::torrent::TorrentId;

type TestResult = Result<(), Box<dyn std::error::Error>>;
type MakeCmd = fn(Value, Reply<Value>) -> EngineCommand;
type Rx = oneshot::Receiver<Result<Value, EngineError>>;

#[path = "actor_pending_piece_tests.rs"]
mod pending_piece;

fn args(id: TorrentId, pairs: Vec<(&str, Value)>) -> Value {
    let mut args = remove_args(id);
    if let Value::Object(map) = &mut args {
        map.extend(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)));
    }
    args
}

fn location(id: TorrentId, dir: &Path, moving: bool) -> Value {
    let dir = Value::from(dir.to_string_lossy().into_owned());
    args(id, vec![("location", dir), ("move", Value::Bool(moving))])
}

fn rename(id: TorrentId) -> Value {
    args(
        id,
        vec![
            ("path", Value::from("r.bin")),
            ("name", Value::from("s.bin")),
        ],
    )
}

async fn send(actor: &mut SessionActor, make: MakeCmd, args: Value) -> Rx {
    let (tx, rx) = oneshot::channel();
    actor.on_command(make(args, tx)).await;
    rx
}

fn pending(rx: &mut Rx) -> bool {
    matches!(rx.try_recv(), Err(oneshot::error::TryRecvError::Empty))
}

fn handle_error(result: Result<Value, EngineError>) -> Option<EngineHandleError> {
    result
        .err()
        .and_then(|e| EngineHandleError::from_engine_error(&e))
}

/// Runs disk completions (each one drains the queue) until `rx` is answered; returns the answer.
async fn answer(
    actor: &mut SessionActor,
    rx: &mut Rx,
) -> Result<Value, Box<dyn std::error::Error>> {
    loop {
        match rx.try_recv() {
            Ok(answer) => return Ok(answer?),
            Err(oneshot::error::TryRecvError::Closed) => return Err("reply dropped".into()),
            Err(oneshot::error::TryRecvError::Empty) => {}
        }
        let done = actor.work.completed.recv().await.ok_or("no completion")?;
        actor.work.pending = actor.work.pending.saturating_sub(1);
        actor.on_completion(done).await;
    }
}

/// The F-4 repro: with the torrent's job slot held (wire flush + completion move, post-verify
/// refresh) every disk mutation failed `Busy` at once; now each waits for the job.
#[tokio::test(flavor = "current_thread")]
async fn disk_mutations_wait_for_an_internal_torrent_job_instead_of_failing_busy() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-defer")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    let elsewhere = tmp.0.join("elsewhere");
    let cases: [(&str, MakeCmd, Value); 3] = [
        (
            "set_location",
            EngineCommand::TorrentSetLocation,
            location(id, &elsewhere, false),
        ),
        (
            "set_location move",
            EngineCommand::TorrentSetLocation,
            location(id, &elsewhere, true),
        ),
        ("rename_path", EngineCommand::TorrentRenamePath, rename(id)),
    ];
    let mut answered = Vec::new();
    for (name, make, args) in cases {
        actor.work.torrent_jobs.insert(id);
        let mut rx = send(&mut actor, make, args).await;
        if let Ok(answer) = rx.try_recv() {
            answered.push(format!("{name}: {answer:?}"));
        }
    }
    assert!(
        answered.is_empty(),
        "answered while the torrent job was pending: {answered:?}"
    );
    assert_eq!(actor.reload_pin.take_deferred_mutations().len(), 3);
    Ok(())
}

/// agy's ordering rule: once the slot frees, a fresh mutation still queues behind the earlier
/// queued one (the fence), and the drain runs them in order.
#[tokio::test(flavor = "current_thread")]
async fn a_later_mutation_of_a_fenced_torrent_queues_behind_the_earlier_one() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-order")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    let elsewhere = tmp.0.join("elsewhere");
    std::fs::create_dir_all(&elsewhere)?;
    actor.work.torrent_jobs.insert(id);
    let set = EngineCommand::TorrentSetLocation;
    let mut first = send(&mut actor, set, location(id, &elsewhere, false)).await;
    actor.work.torrent_jobs.remove(&id);
    let mut second = send(&mut actor, EngineCommand::TorrentRenamePath, rename(id)).await;
    assert!(
        pending(&mut first) && pending(&mut second),
        "the later one jumped ahead"
    );

    actor.drain_deferred_mutations();
    assert!(
        actor.work.torrent_jobs.contains(&id),
        "the first mutation did not start"
    );
    assert!(pending(&mut second), "the second ran beside the first");
    answer(&mut actor, &mut first).await?;
    assert!(actor.reload_pin.take_deferred_mutations().is_empty());
    let _renamed = answer(&mut actor, &mut second).await;
    assert!(actor.reload_pin.take_deferred_mutations().is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn a_moving_torrent_queues_mutations_until_the_move_finishes() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-moving")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    actor.work.pending_move_torrents.insert(id);
    let mut rx = send(&mut actor, EngineCommand::TorrentRenamePath, rename(id)).await;
    assert!(pending(&mut rx));
    actor.drain_deferred_mutations();
    assert!(pending(&mut rx), "ran while the move was in flight");
    assert_eq!(actor.reload_pin.take_deferred_mutations().len(), 1);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn a_queued_set_location_expires_busy_and_closing_answers_closed() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-expire")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    let elsewhere = tmp.0.join("elsewhere");
    actor.work.torrent_jobs.insert(id);
    let set = EngineCommand::TorrentSetLocation;
    let expiring = send(&mut actor, set, location(id, &elsewhere, false)).await;
    clock.advance(std::time::Duration::from_secs(10));
    let closing = send(&mut actor, set, location(id, &elsewhere, true)).await;
    actor.expire_deferred_mutations();
    assert_eq!(handle_error(expiring.await?), Some(EngineHandleError::Busy));
    clock.advance(std::time::Duration::from_secs(10));
    actor.work.closing = true;
    actor.drain_deferred_mutations();
    assert_eq!(
        handle_error(closing.await?),
        Some(EngineHandleError::Closed)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn mutation_tick_rearms_flush_when_a_fresh_mutation_leaves_queue() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-tick-resume")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    actor.work.torrent_jobs.insert(id);
    let mut rx = send(
        &mut actor,
        EngineCommand::TorrentSetLocation,
        location(id, &tmp.0.join("elsewhere"), false),
    )
    .await;
    assert!(pending(&mut rx));
    actor.work.torrent_jobs.remove(&id);
    actor.work.pending_pieces.insert(id, vec![0]);
    actor.work.disk_flush = None;

    actor.expire_deferred_mutations();

    assert!(actor.reload_pin.take_deferred_mutations().is_empty());
    assert!(
        actor.work.disk_flush.is_some(),
        "held-back flush was not re-armed"
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn completion_drain_rejects_an_expired_mutation_before_running_it() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-drain-expired")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    actor.work.torrent_jobs.insert(id);
    let mut rx = send(&mut actor, EngineCommand::TorrentRenamePath, rename(id)).await;
    assert!(pending(&mut rx));
    clock.advance(std::time::Duration::from_secs(10));
    actor.work.torrent_jobs.remove(&id);

    actor.drain_mutations_after_completion();

    assert_eq!(
        rx.try_recv().ok().and_then(handle_error),
        Some(EngineHandleError::Busy),
    );
    assert!(!actor.work.torrent_jobs.contains(&id));
    Ok(())
}

/// Only removes wait for a pending state save; the other mutations run during it, as before.
#[tokio::test(flavor = "current_thread")]
async fn set_location_and_rename_do_not_wait_for_a_save() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "mutation-saving")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    actor.work.saving = true;
    let elsewhere = tmp.0.join("elsewhere");
    let set = EngineCommand::TorrentSetLocation;
    let mut moved = send(&mut actor, set, location(id, &elsewhere, false)).await;
    assert!(actor.reload_pin.take_deferred_mutations().is_empty());
    answer(&mut actor, &mut moved).await?;
    let _rename = send(&mut actor, EngineCommand::TorrentRenamePath, rename(id)).await;
    assert!(actor.reload_pin.take_deferred_mutations().is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn lost_wire_reply_releases_fence_and_faults_write() -> TestResult {
    use super::actor_transfer::WireDiskDone;
    use crate::disk::DiskJobKind;
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "lost-wire")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    actor.work.torrent_jobs.insert(id);
    actor.work.wire_disk_active = 1;
    actor
        .inbox
        .state
        .torrents
        .torrents
        .get_mut(&id)
        .ok_or("torrent")?
        .torrent
        .completed_blocks
        .set(0, true);
    // Unwinding simulates a dropped reply in tests. A release panic aborts the process.
    let rx = actor.work.disk.try_submit(DiskJobKind::DurableWrite, || {
        std::panic::resume_unwind(Box::new("injected worker failure"))
    })?;
    assert!(actor.work.disk.wait_next().await);
    let pending = vec![(id, vec![(0, bytes::Bytes::from_static(b"x"))], Vec::new())];
    actor.finish_wire_disk(
        WireDiskDone::receive(Ok(rx), std::sync::mpsc::channel().1, pending, 0).await,
    );
    actor.sync_disk_stats();
    assert!(!actor.work.torrent_jobs.contains(&id));
    assert_eq!(actor.work.wire_disk_active, 0);
    assert_eq!(actor.tel().disk_worker_failures, 1);
    assert_eq!(actor.tel().io_faults_by_kind, [0, 1, 0, 0]);
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("torrent")?;
    assert!(entry.flags.local_error.is_some());
    assert!(!entry.torrent.completed_blocks.test(0));
    Ok(())
}

#[tokio::test]
async fn wire_preparation_failure_invalidates_unchecked_piece() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(100), "wire-prep")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    let entries = &mut actor.inbox.state.torrents.torrents;
    let t = &mut entries.get_mut(&id).ok_or("torrent")?.torrent;
    t.completed_blocks.set(0, true);
    t.file_pieces = None;
    actor.stage_pieces(id, vec![0])?;
    actor.flush_wire_disk_if_needed(true);
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("torrent")?;
    assert!(entry.flags.local_error.is_some());
    assert!(!entry.torrent.completed_blocks.test(0));
    Ok(())
}

#[tokio::test]
async fn wire_failure_clears_pending_checks_except_verified() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(100), "wire-pending")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    for verified in [true, false] {
        let entries = &mut actor.inbox.state.torrents.torrents;
        let t = &mut entries.get_mut(&id).ok_or("torrent")?.torrent;
        t.completed_blocks.set(0, true);
        t.checked_pieces.set(0, verified);
        actor.work.pending_pieces.insert(id, vec![0]);
        let err = std::io::Error::other("write failed").into();
        actor.fail_wire_disk(
            id,
            vec![(0, bytes::Bytes::from_static(b"x"))],
            Vec::new(),
            crate::session::io_faults::IoFault::Write,
            &err,
        );
        let entry = actor
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .ok_or("torrent")?;
        assert_eq!(entry.torrent.completed_blocks.test(0), verified);
    }
    Ok(())
}
