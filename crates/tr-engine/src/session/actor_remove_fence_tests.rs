//! Queued `torrent_remove`: disk-job fence, 10 s bound, and ordering against a deferred reload.

use std::time::Duration;

use tokio::sync::oneshot;
use tr_codec::json::Value;

use super::SessionActor;
use super::actor_remove_tests::{add_seeding, remove_args};
use super::actor_verify::post::memleak_tests::make_actor;
use crate::seams::ManualClock;
use crate::session::{EngineCommand, EngineHandleError};
use crate::torrent::TorrentId;

type TestResult = Result<(), Box<dyn std::error::Error>>;
type RemoveRx = oneshot::Receiver<Result<Value, crate::error::EngineError>>;

async fn queue_remove(actor: &mut SessionActor, id: TorrentId) -> RemoveRx {
    let (tx, rx) = oneshot::channel();
    actor
        .on_command(EngineCommand::TorrentRemove(remove_args(id), tx))
        .await;
    rx
}

/// (g) A queued remove fences its torrent: once the held slot frees, a wire flush with pending
/// pieces must not take it again, so the next drain runs the remove.
#[tokio::test(flavor = "current_thread")]
async fn queued_mutation_fences_new_wire_disk_jobs() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-fence")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);
    let mut rx = queue_remove(&mut actor, id).await;

    actor.work.torrent_jobs.remove(&id);
    actor.work.pending_pieces.insert(id, vec![0]);
    actor.flush_wire_disk_if_needed(true);
    assert!(
        !actor.work.torrent_jobs.contains(&id),
        "wire flush took the slot of a torrent with a queued remove"
    );
    assert!(rx.try_recv().is_err());

    actor.drain_deferred_mutations();
    assert!(actor.work.mutation_fence.is_empty());
    let done = actor.work.completed.recv().await.ok_or("no completion")?;
    actor.work.pending = actor.work.pending.saturating_sub(1);
    actor.on_completion(done).await;
    assert!(rx.await?.is_ok());
    assert!(!actor.inbox.state.torrents.torrents.contains_key(&id));
    Ok(())
}

/// (h) A remove still blocked after 10 s is answered `Busy`; a re-queue in between keeps the
/// original queue time; expiry clears the fence and re-arms held-back disk work.
#[tokio::test(flavor = "current_thread")]
async fn queued_remove_expires_busy_after_ten_seconds() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-expire")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);
    let mut rx = queue_remove(&mut actor, id).await;

    clock.advance(Duration::from_secs(6));
    actor.drain_deferred_mutations();
    actor.expire_deferred_mutations();
    assert!(rx.try_recv().is_err(), "expired after 6 s");
    assert!(actor.work.mutation_fence.contains(&id));

    clock.advance(Duration::from_secs(4));
    actor.work.saving = true;
    actor.work.pending_pieces.insert(id, vec![0]);
    actor.work.disk_flush = None;
    actor.expire_deferred_mutations();
    let answer = rx.try_recv()?.err().ok_or("expected Busy")?;
    assert_eq!(
        EngineHandleError::from_engine_error(&answer),
        Some(EngineHandleError::Busy)
    );
    assert!(actor.work.mutation_fence.is_empty());
    assert!(
        actor.work.disk_flush.is_some(),
        "held-back flush not re-armed"
    );
    assert!(actor.inbox.state.torrents.torrents.contains_key(&id));
    Ok(())
}

/// (i) When a save finishes, queued removes run before a deferred reload, which may start a new
/// save and would otherwise hold them back again.
#[tokio::test(flavor = "current_thread")]
async fn save_completion_runs_queued_removes_before_a_deferred_reload() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-order")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.save_state(&mut None)?;
    assert!(actor.work.saving);
    let _rx = queue_remove(&mut actor, id).await;
    let mut config = actor.inbox.config.clone();
    let settings = config.raw_settings.as_object_mut().ok_or("settings")?;
    settings.insert("speed_limit_down".into(), Value::from(333u64));
    let (tx, _reload_rx) = oneshot::channel();
    actor.reload(config, tx).await;

    while actor.work.saving {
        actor.work.disk.pump();
        let done = actor.work.completed.recv().await.ok_or("no completion")?;
        actor.work.pending = actor.work.pending.saturating_sub(1);
        actor.on_completion(done).await;
        if !actor.reload_pin.take_deferred_mutations().is_empty() {
            return Err("remove still queued after the save finished".into());
        }
    }
    Ok(())
}

/// Review follow-ups: the direct moving `set_location` path (uploads) is `Busy` while fenced (client
/// commands queue instead, TF-2), and a wall clock stepped backwards expires a queued remove.
#[tokio::test(flavor = "current_thread")]
async fn fence_blocks_moves_and_a_backward_clock_step_expires() -> TestResult {
    let clock = ManualClock::new(30_000_000);
    let (mut actor, tmp) = make_actor(&clock, "remove-fence-move")?;
    let downloads = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = add_seeding(&mut actor, downloads)?;
    actor.work.torrent_jobs.insert(id);
    let mut rx = queue_remove(&mut actor, id).await;

    let target = tmp.0.join("moved").to_string_lossy().into_owned();
    let mut args = remove_args(id);
    let map = args.as_object_mut().ok_or("args object")?;
    map.insert("location".into(), Value::from(target));
    map.insert("move".into(), Value::from(true));
    let (tx, move_rx) = oneshot::channel();
    actor.set_location(args, tx);
    let answer = move_rx.await?.err().ok_or("move was not refused")?;
    assert_eq!(
        EngineHandleError::from_engine_error(&answer),
        Some(EngineHandleError::Busy)
    );

    actor.inbox.seams.clock = crate::seams::ClockMode::Manual(ManualClock::new(29_000_000));
    actor.expire_deferred_mutations();
    assert!(
        rx.try_recv()?.is_err(),
        "remove not expired after a clock step back"
    );
    assert!(actor.work.mutation_fence.is_empty());
    Ok(())
}
