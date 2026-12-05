#![forbid(unsafe_code)]

//! Control operations (except verify, which stays strict) are not rejected during a wire flush.

use bytes::Bytes;
use tr_codec::crypto::sha1_digest;

use super::*;
use crate::session::TorrentAction;

const TAG: u8 = 9;

/// Running one-piece torrent whose only block is staged for a real wire flush that has been
/// submitted to the disk pool but whose completion has not been delivered to the actor yet.
fn flush_in_flight(actor: &mut SessionActor, dir: &Dir, data: &[u8]) -> TestResult<TorrentId> {
    let mut m = meta(TAG, &[16_384], 16_384);
    m.pieces = vec![sha1_digest(data)];
    let id = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: InfoHash::from_bytes([TAG; 20]),
        metainfo: Some(m),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dir.0.join("downloads").to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 1,
        has_local_data_override: Some(false),
    })?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(false), 1, true)?;
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 0, Bytes::copy_from_slice(data))?;
    actor.stage_pieces(id, vec![0])?;
    actor.flush_wire_disk_if_needed(true);
    assert!(
        actor.work.torrent_jobs.contains(&id),
        "flush must be in flight"
    );
    Ok(id)
}

async fn deliver_flush(actor: &mut SessionActor) -> TestResult {
    let done = actor
        .work
        .completed
        .recv()
        .await
        .ok_or("completion channel closed")?;
    actor.work.pending = actor.work.pending.saturating_sub(1);
    actor.on_completion(done);
    assert!(actor.work.torrent_jobs.is_empty() && actor.work.wire_disk_active == 0);
    Ok(())
}

fn ids(id: TorrentId) -> TestResult<TorrentGetIds> {
    Ok(TorrentGetIds::Selected(vec![TorrentGetId::Id(
        u32::try_from(id.0)?,
    )]))
}

/// One test fn: the shared fixture dir name is clock-derived, so parallel tests could collide.
#[tokio::test(flavor = "current_thread")]
async fn control_ops_during_wire_flush_succeed() -> TestResult {
    stop_during_flush_keeps_data_intact().await?;
    other_controls_during_flush().await
}

async fn stop_during_flush_keeps_data_intact() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, dir) = actor(&clock)?;
    let data = vec![7u8; 16_384];
    let id = flush_in_flight(&mut actor, &dir, &data)?;
    let sel = ids(id)?;
    actor.with_context(|c| c.action(&sel, TorrentAction::Stop))?;
    let state = |a: &SessionActor| {
        a.inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .map(|e| e.torrent.state.clone())
    };
    assert_eq!(state(&actor), Some(crate::torrent::TorrentState::Stopped));
    deliver_flush(&mut actor).await?;
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("entry")?;
    let have = entry.torrent.completed_blocks.count();
    assert!(
        have == 0 || have == 1,
        "never a partial or unverified have: {have}"
    );
    actor.save_state(&mut None)?;
    let on_disk = fs::read(dir.0.join("downloads").join("f0"))?;
    assert_eq!(on_disk, data, "flushed bytes must reach the disk");
    assert!(
        !actor.inbox.state.cache.has_torrent_blocks(id.0),
        "no block left in cache"
    );
    Ok(())
}

async fn other_controls_during_flush() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, dir) = actor(&clock)?;
    let id = flush_in_flight(&mut actor, &dir, &vec![7u8; 16_384])?;
    let sel = ids(id)?;
    for action in [
        TorrentAction::MoveTop,
        TorrentAction::MoveDown,
        TorrentAction::Start,
        TorrentAction::StartNow,
    ] {
        actor.with_context(|c| c.action(&sel, action))?;
    }
    let args = Value::Object(
        [
            (
                "ids".to_owned(),
                Value::from(vec![Value::from(u32::try_from(id.0)?)]),
            ),
            ("bandwidth_priority".to_owned(), Value::from(1u32)),
        ]
        .into_iter()
        .collect(),
    );
    actor.with_context(|c| c.set(&args))?;
    // Verify stays strict: rejected as Busy while the flush is in flight, fine once it landed.
    let busy = actor.with_context(|c| c.action(&sel, TorrentAction::Verify));
    assert_eq!(
        busy.err()
            .and_then(|e| crate::session::EngineHandleError::from_engine_error(&e)),
        Some(crate::session::EngineHandleError::Busy)
    );
    deliver_flush(&mut actor).await?;
    actor.with_context(|c| c.action(&sel, TorrentAction::Verify))?;
    Ok(())
}
