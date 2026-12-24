//! Pending checks survive disk mutations and worker layout invalidation.

use super::{
    EngineCommand, ManualClock, SessionActor, TestResult, TorrentId, add_seeding, answer, args,
    location, make_actor, send,
};
use crate::session::cmd_torrent::{DiskWorker, WireDiskJob};
use crate::session::on_io::{layout_spec, resolve_layout};
use crate::torrent::lifecycle::AddTorrentParams;
use bytes::Bytes;
use std::path::Path;
use tr_codec::{InfoHash, crypto::sha1_digest};

const DATA: &[u8] = &[7; 16_384];

fn stage(actor: &mut SessionActor, id: TorrentId) -> TestResult {
    let state = &mut actor.inbox.state;
    let entry = state.torrents.torrents.get_mut(&id).ok_or("torrent")?;
    let t = &mut entry.torrent;
    t.metainfo.as_mut().ok_or("meta")?.pieces = vec![sha1_digest(DATA)];
    t.completed_blocks.set(0, true);
    t.checked_pieces.unset(0);
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 0, Bytes::from_static(DATA))?;
    actor.stage_pieces(id, vec![0])?;
    Ok(())
}

async fn check(actor: &mut SessionActor, id: TorrentId) -> TestResult {
    actor.flush_wire_disk_if_needed(true);
    while actor.work.pending > 0 {
        let done = actor.work.completed.recv().await.ok_or("completion")?;
        actor.work.pending = actor.work.pending.saturating_sub(1);
        actor.on_completion(done).await;
    }
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("torrent")?;
    assert!(entry.torrent.checked_pieces.test(0));
    assert!(entry.torrent.completed_blocks.test(0));
    Ok(())
}

#[tokio::test]
async fn move_defers_check_until_success_or_failure() -> TestResult {
    for fail in [false, true] {
        let (mut actor, tmp) = make_actor(&ManualClock::new(100), "pending-move")?;
        let id = add_seeding(&mut actor, tmp.0.join("downloads").display().to_string())?;
        stage(&mut actor, id)?;
        let target = tmp.0.join("destination");
        if fail {
            std::fs::write(&target, b"blocked")?;
        }
        let mut rx = send(
            &mut actor,
            EngineCommand::TorrentSetLocation,
            location(id, &target, true),
        )
        .await;
        assert!(actor.work.pending_move_torrents.contains(&id));
        actor.work.disk_flush = None;
        actor.flush_wire_disk_if_needed(true);
        assert!(actor.work.pending_pieces.contains_key(&id));
        assert!(actor.work.disk_flush.is_none());
        assert_eq!(answer(&mut actor, &mut rx).await.is_err(), fail);
        assert!(actor.work.disk_flush.is_some());
        check(&mut actor, id).await?;
    }
    Ok(())
}

#[tokio::test]
async fn close_settles_move_then_checks_piece() -> TestResult {
    use tokio::time::{Duration, Instant};

    let (mut actor, tmp) = make_actor(&ManualClock::new(100), "pending-close")?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").display().to_string())?;
    stage(&mut actor, id)?;
    let args = location(id, &tmp.0.join("destination"), true);
    let mut rx = send(&mut actor, EngineCommand::TorrentSetLocation, args).await;
    assert!(actor.work.pending_move_torrents.contains(&id));
    let limit = Instant::now() + Duration::from_secs(5);
    actor.settle_jobs((limit, limit)).await;
    rx.try_recv()??;
    assert!(actor.work.pending_pieces.is_empty());
    let entries = &actor.inbox.state.torrents.torrents;
    assert!(
        entries
            .get(&id)
            .ok_or("torrent")?
            .torrent
            .checked_pieces
            .test(0)
    );
    Ok(())
}

#[tokio::test]
async fn failed_remove_restores_check_unless_data_was_deleted() -> TestResult {
    for delete in [false, true] {
        let (mut actor, tmp) = make_actor(&ManualClock::new(100), "pending-remove")?;
        let id = add_seeding(&mut actor, tmp.0.join("downloads").display().to_string())?;
        stage(&mut actor, id)?;
        let hex = InfoHash::from_bytes([0x66; 20]).to_hex();
        let dir = tmp.0.join("config/torrents");
        std::fs::create_dir(dir.join(format!("{hex}.torrent")))?;
        let args = args(id, vec![("delete_local_data", delete.into())]);
        let mut rx = send(&mut actor, EngineCommand::TorrentRemove, args).await;
        assert!(actor.work.torrent_jobs.contains(&id));
        assert!(answer(&mut actor, &mut rx).await.is_err());
        if !delete {
            assert!(actor.work.pending_pieces.contains_key(&id));
            check(&mut actor, id).await?;
            continue;
        }
        actor.flush_wire_disk_if_needed(true);
        assert_eq!(actor.work.wire_disk_active, 0);
        assert!(actor.work.pending_pieces.is_empty());
    }
    Ok(())
}

fn pair(
    actor: &mut SessionActor,
    root: &Path,
) -> Result<(TorrentId, TorrentId), Box<dyn std::error::Error>> {
    let first = add_seeding(actor, root.join("downloads").display().to_string())?;
    let torrents = &mut actor.inbox.state.torrents;
    let mut meta = torrents
        .torrents
        .get(&first)
        .ok_or("torrent")?
        .torrent
        .metainfo
        .clone()
        .ok_or("meta")?;
    let hash = InfoHash::from_bytes([9; 20]);
    meta.info_hash = Some(hash);
    let dir = root.join("second");
    std::fs::create_dir(&dir)?;
    let second = torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: dir.display().to_string(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    Ok((first, second))
}

fn warm(actor: &mut SessionActor, id: TorrentId, count: u64) -> TestResult {
    let profile = actor.inbox.config.profile;
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("torrent")?;
    let layout = resolve_layout(layout_spec(entry)?, profile)?;
    actor.network.layouts.insert(id, layout.clone());
    let generation = actor.ensure_layout_gen(id).ok_or("generation")?;
    let jobs = (0..count).map(|i| WireDiskJob {
        id: TorrentId(id.0.saturating_add(i)),
        layout: Some(layout.clone()),
        layout_gen: generation,
        spec: None,
        check: None,
        blocks: None,
        writes: vec![],
        profile,
        complete_move: None,
    });
    let (tx, rx) = std::sync::mpsc::channel();
    let mut worker = DiskWorker::new();
    worker.sync_fd_epoch(actor.work.fd_epoch);
    let worker = WireDiskJob::run_batch(jobs, worker, tx);
    assert!(rx.into_iter().all(|item| item.pieces.is_ok()));
    actor.work.disk_workers.push(worker);
    Ok(())
}

#[tokio::test]
async fn warm_job_survives_later_preparation_error() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(100), "pending-epoch")?;
    let (a, b) = pair(&mut actor, &tmp.0)?;
    warm(&mut actor, a, 1)?;
    stage(&mut actor, a)?;
    stage(&mut actor, b)?;
    let entries = &mut actor.inbox.state.torrents.torrents;
    entries.get_mut(&b).ok_or("b")?.torrent.file_pieces = None;
    check(&mut actor, a).await?;
    let entries = &actor.inbox.state.torrents.torrents;
    assert!(entries.get(&a).ok_or("a")?.flags.local_error.is_none());
    assert!(entries.get(&b).ok_or("b")?.flags.local_error.is_some());
    assert!(std::fs::read(tmp.0.join("downloads/r.bin"))? == DATA);
    Ok(())
}

#[tokio::test]
async fn warm_job_survives_earlier_cache_eviction() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(100), "pending-evict")?;
    let (a, b) = pair(&mut actor, &tmp.0)?;
    // B has the lowest (generation, id) in a full worker cache.
    warm(&mut actor, b, 256)?;
    let entry = actor.inbox.state.torrents.torrents.get(&a).ok_or("a")?;
    let layout = resolve_layout(layout_spec(entry)?, actor.inbox.config.profile)?;
    actor.network.layouts.insert(a, layout);
    stage(&mut actor, a)?;
    stage(&mut actor, b)?;
    check(&mut actor, b).await?;
    let entries = &actor.inbox.state.torrents.torrents;
    assert!(entries.get(&b).ok_or("b")?.flags.local_error.is_none());
    assert!(std::fs::read(tmp.0.join("second/r.bin"))? == DATA);
    Ok(())
}
