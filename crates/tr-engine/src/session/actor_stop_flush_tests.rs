#![forbid(unsafe_code)]

//! Control operations, VerifyQueue flush safety, and single-CompleteMove ordering.

use std::fs;

use bytes::Bytes;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::Value;
use tr_codec::metainfo::TorrentMetainfo;

#[path = "actor_stop_move_tests.rs"]
mod move_tests;

use super::{Dir, add};
pub(super) use super::{TestResult, actor, meta};
use crate::seams::ManualClock;
use crate::session::TorrentAction;
use crate::session::actor::SessionActor;
use crate::torrent::TorrentId;
use crate::torrent::TorrentState;
use crate::torrent::lifecycle::AddTorrentParams;
use crate::view::{TorrentGetFormat, TorrentGetId, TorrentGetIds, TorrentGetMode, TorrentGetReq};

const TAG: u8 = 9;

fn flush_in_flight(actor: &mut SessionActor, dir: &Dir, data: &[u8]) -> TestResult<TorrentId> {
    let mut m = meta(TAG, &[16_384], 16_384);
    m.pieces = vec![sha1_digest(data)];
    let id = add_ctor(
        actor,
        m,
        dir.0.join("downloads").to_string_lossy().as_ref(),
        None,
    )?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(false), 1, true)?;
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 0, Bytes::copy_from_slice(data))?;
    crate::session::on_io::on_block_received(
        state.torrents.torrents.get_mut(&id).ok_or("entry")?,
        0,
    )?;
    actor.stage_pieces(id, vec![0])?;
    actor.flush_wire_disk_if_needed(true);
    assert!(
        actor.work.torrent_jobs.contains(&id),
        "flush must be in flight"
    );
    Ok(id)
}

pub(super) fn add_ctor(
    actor: &mut SessionActor,
    m: TorrentMetainfo,
    dl: &str,
    inc: Option<String>,
) -> TestResult<TorrentId> {
    let hash = m.info_hash.ok_or("missing info_hash")?;
    Ok(actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(m),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl.to_owned(),
        incomplete_dir: inc,
        now_unix: 1,
        has_local_data_override: Some(false),
    })?)
}

pub(super) async fn recv_one(actor: &mut SessionActor) -> TestResult {
    let done = actor
        .work
        .completed
        .recv()
        .await
        .ok_or("completion channel closed")?;
    actor.work.pending = actor.work.pending.saturating_sub(1);
    actor.on_completion(done);
    Ok(())
}

async fn deliver_flush(actor: &mut SessionActor) -> TestResult {
    recv_one(actor).await?;
    assert!(actor.work.torrent_jobs.is_empty() && actor.work.wire_disk_active == 0);
    Ok(())
}

pub(super) fn ids(id: TorrentId) -> TestResult<TorrentGetIds> {
    Ok(TorrentGetIds::Selected(vec![TorrentGetId::Id(
        u32::try_from(id.0)?,
    )]))
}

/// One test fn: the shared fixture dir name is clock-derived, so parallel tests could collide.
#[tokio::test(flavor = "current_thread")]
async fn control_ops_during_wire_flush_succeed() -> TestResult {
    stop_during_flush_keeps_data_intact().await?;
    other_controls_during_flush().await?;
    move_tests::verify_queue_drains_cached_blocks_for_second_verify().await?;
    move_tests::complete_move_ordering(false).await?;
    move_tests::complete_move_ordering(true).await?;
    partial_download_flush_and_shutdown_restarts_running().await
}

async fn stop_during_flush_keeps_data_intact() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, dir) = actor(&clock)?;
    let data = vec![7u8; 16_384];
    let id = flush_in_flight(&mut actor, &dir, &data)?;
    let target = ids(id)?;
    actor.with_context(|c| c.action(&target, TorrentAction::Stop))?;
    assert_eq!(
        actor
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .map(|e| e.torrent.state.clone()),
        Some(TorrentState::Stopped)
    );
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
    assert_eq!(
        fs::read(dir.0.join("downloads/f0"))?,
        data,
        "flushed bytes must reach disk"
    );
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

#[tokio::test(flavor = "current_thread")]
async fn runtime_fields_are_wired_for_idle_torrent() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, _dir) = actor(&clock)?;
    add(&mut actor, 1, &[16_384, 16_384], 1)?;
    let fields = [
        "peers",
        "tracker_stats",
        "availability",
        "error_string",
        "desired_available",
        "manual_announce_time",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let get = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields,
        format: TorrentGetFormat::Object,
    };
    let page = actor.torrent_get(&get, TorrentGetMode::SyncSnapshot)?;
    let row = page.rows.first().ok_or("row")?;
    assert_eq!(row.get("peers"), Some(&Value::Array(Vec::new())));
    assert_eq!(row.get("availability"), Some(&Value::from(vec![0, 0])));
    assert_eq!(row.get("desired_available"), Some(&Value::from(0u64)));
    assert_eq!(row.get("manual_announce_time"), Some(&Value::from(0i64)));
    assert_eq!(row.get("error_string"), Some(&Value::from("")));
    Ok(())
}

async fn partial_download_flush_and_shutdown_restarts_running() -> TestResult {
    use std::os::unix::fs::MetadataExt as _;
    use std::time::Duration;
    use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};

    let clock = ManualClock::new(200_005_000);
    let (mut actor, dir) = actor(&clock)?;
    let dl = dir.0.join("downloads");
    let (p0, p1) = (vec![0x33u8; 16_384], vec![0x44u8; 16_384]);
    let raw = makemeta(&MakemetaInput {
        name: "partial.bin",
        files: &[("partial.bin", 32_768)],
        piece_size: 16_384,
        piece_hashes: &[sha1_digest(&p0), sha1_digest(&p1)],
        ..Default::default()
    })?;
    let m = parse_torrent(&raw)?;
    let hash = m.info_hash.ok_or("hash")?;
    fs::write(
        dir.0
            .join(format!("config/torrents/{}.torrent", hash.to_hex())),
        &raw,
    )?;
    let id = add_ctor(&mut actor, m, dl.to_string_lossy().as_ref(), None)?;
    // Simulate initial empty verify setting mtimes = [0], then starting the leecher.
    let target = ids(id)?;
    actor.with_context(|c| c.action(&target, TorrentAction::Verify))?;
    actor.start_verify()?;
    while actor.work.pending > 0 {
        recv_one(&mut actor).await?;
    }
    actor.with_context(|c| c.action(&target, TorrentAction::Start))?;
    actor.prepare_layout(id);
    while actor.work.pending > 0 {
        recv_one(&mut actor).await?;
    }
    // Flush piece 0 via WireDiskJob, then stage block 1 in BlockCache for shutdown flush_all.
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 0, Bytes::copy_from_slice(&p0))?;
    crate::session::on_io::on_block_received(state.torrents.torrents.get_mut(&id).ok_or("e")?, 0)?;
    actor.stage_pieces(id, vec![0])?;
    actor.flush_wire_disk_if_needed(true);
    deliver_flush(&mut actor).await?;
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 1, Bytes::copy_from_slice(&p1))?;
    crate::session::on_io::on_block_received(state.torrents.torrents.get_mut(&id).ok_or("e")?, 1)?;
    let (cfg, seams, lock) = (
        actor.inbox.config.clone(),
        actor.inbox.seams.clone(),
        actor.lock.try_clone()?,
    );
    let report = actor
        .shutdown(
            &lock,
            (tokio::time::Instant::now() + Duration::from_secs(8), true),
        )
        .await;
    assert!(!report.timed_out && report.torrents_saved >= 1);
    let mut reloaded = crate::session::init::StartupState::load(&cfg, &seams)?;
    assert_eq!(reloaded.load_torrents(&cfg, &seams, false)?, 1);
    let r = reloaded
        .torrents
        .torrents
        .get(&reloaded.torrents.id_by_hash(&hash).ok_or("reloaded")?)
        .ok_or("entry")?;
    let part_mtime = fs::metadata(dl.join("partial.bin.part"))?.mtime();
    assert_eq!(r.torrent.state, TorrentState::Running);
    assert!(r.flags.local_error.is_none());
    assert!(r.torrent.checked_pieces.test(0) && !r.torrent.checked_pieces.test(1));
    assert!(r.torrent.completed_blocks.test(0) && r.torrent.completed_blocks.test(1));
    assert_eq!(r.resume.mtimes, vec![part_mtime]);
    Ok(())
}
