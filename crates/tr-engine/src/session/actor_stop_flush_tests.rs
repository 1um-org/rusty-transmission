#![forbid(unsafe_code)]

//! Control operations, VerifyQueue flush safety, and single-CompleteMove ordering.

use bytes::Bytes;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};

use super::*;
use crate::session::TorrentAction;
use crate::session::init::StartupState;
use crate::session::on_io::on_block_received;
use crate::torrent::TorrentState;
use crate::torrent::state::VerifyState;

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
    actor.stage_pieces(id, vec![0])?;
    actor.flush_wire_disk_if_needed(true);
    assert!(
        actor.work.torrent_jobs.contains(&id),
        "flush must be in flight"
    );
    Ok(id)
}

fn add_ctor(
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

async fn recv_one(actor: &mut SessionActor) -> TestResult {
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

async fn pump_all(actor: &mut SessionActor, drive_verify: bool) -> TestResult {
    while actor.work.pending > 0 {
        recv_one(actor).await?;
        if drive_verify {
            let _ = actor.start_verify();
        }
    }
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
    other_controls_during_flush().await?;
    verify_queue_drains_cached_blocks_for_second_verify().await?;
    complete_move_ordering(false).await?;
    complete_move_ordering(true).await
}

async fn stop_during_flush_keeps_data_intact() -> TestResult {
    let clock = ManualClock::new(200_000_000);
    let (mut actor, dir) = actor(&clock)?;
    let data = vec![7u8; 16_384];
    let id = flush_in_flight(&mut actor, &dir, &data)?;
    actor.with_context(|c| c.action(&ids(id)?, TorrentAction::Stop))?;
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

/// P0-1: sub-piece + full-piece blocks in BlockCache when Verify / Stop->Start happens before 25ms flush
/// must drain on flush so the 2nd queued Verify in VerifyQueue completes instead of deadlocking.
async fn verify_queue_drains_cached_blocks_for_second_verify() -> TestResult {
    let clock = ManualClock::new(200_001_000);
    let (mut actor, dir) = actor(&clock)?;
    let (d1, d2) = (dir.0.join("downloads/d1"), dir.0.join("downloads/d2"));
    fs::create_dir_all(&d1)?;
    fs::create_dir_all(&d2)?;
    let (p0, p1, d2_data) = (vec![1u8; 32_768], vec![2u8; 32_768], vec![3u8; 16_384]);
    let mut m1 = meta(10, &[65_536], 32_768);
    m1.pieces = vec![sha1_digest(&p0), sha1_digest(&p1)];
    let mut m2 = meta(11, &[16_384], 16_384);
    m2.pieces = vec![sha1_digest(&d2_data)];
    fs::write(d2.join("f0"), &d2_data)?;

    let id1 = add_ctor(&mut actor, m1, d1.to_string_lossy().as_ref(), None)?;
    let id2 = add_ctor(&mut actor, m2, d2.to_string_lossy().as_ref(), None)?;
    actor
        .inbox
        .state
        .torrents
        .start(id1, true, Some(false), 1, true)?;

    // Stage full-piece (blocks 0, 1) + sub-piece (block 2) in BlockCache without flushing yet.
    for (blk, slice) in [
        (0u32, p0.get(..16_384)),
        (1, p0.get(16_384..)),
        (2, p1.get(..16_384)),
    ] {
        let bytes = Bytes::copy_from_slice(slice.ok_or("slice")?);
        let state = &mut actor.inbox.state;
        state
            .cache
            .insert_block(&mut state.blocks, id1.0, blk, bytes)?;
        let e = state.torrents.torrents.get_mut(&id1).ok_or("e1")?;
        on_block_received(e, blk)?;
    }
    actor.stage_pieces(id1, vec![0])?;
    assert_eq!(actor.work.wire_disk_active, 0);

    // Transition out of Running (Stop -> Start -> Verify) and queue 2nd Verify before 25ms flush.
    let (sel1, sel2) = (ids(id1)?, ids(id2)?);
    for act in [
        TorrentAction::Stop,
        TorrentAction::Start,
        TorrentAction::Verify,
    ] {
        actor.with_context(|c| c.action(&sel1, act))?;
    }
    actor.with_context(|c| c.action(&sel2, TorrentAction::Verify))?;
    assert_eq!(
        actor.inbox.state.torrents.verify.active().map(|(i, _)| i),
        Some(id1)
    );
    assert_eq!(actor.inbox.state.torrents.verify.pending_len(), 1);

    actor.start_verify()?;
    assert!(
        actor.work.torrent_jobs.is_empty(),
        "verify waits for BlockCache drain"
    );
    actor.flush_wire_disk_if_needed(true);
    assert_eq!(
        actor.work.wire_disk_active, 1,
        "verify_flush must drain Verifying cache"
    );
    pump_all(&mut actor, true).await?;

    assert!(!actor.inbox.state.cache.has_torrent_blocks(id1.0));
    assert!(
        actor.inbox.state.torrents.verify.active().is_none()
            && actor.inbox.state.torrents.verify.pending_len() == 0
    );
    let e1 = actor.inbox.state.torrents.torrents.get(&id1).ok_or("e1")?;
    let e2 = actor.inbox.state.torrents.torrents.get(&id2).ok_or("e2")?;
    assert!(e1.torrent.checked_pieces.test(0) && !e1.torrent.checked_pieces.test(1));
    assert!(
        e2.torrent.checked_pieces.has_all(),
        "2nd queued Verify must complete"
    );
    assert_eq!(e2.flags.verify_state, VerifyState::None);
    assert_eq!(
        fs::read(d1.join("f0.part"))?.get(..49_152),
        Some(
            [p0.as_slice(), p1.get(..16_384).ok_or("p1")?]
                .concat()
                .as_slice()
        )
    );
    Ok(())
}

/// P1-22 + P1-24 + P1-35: both orderings (VerifiedPaths first vs wire completion while `torrent_jobs` holds `id`)
/// execute exactly one CompleteMove and persist cleanly across restart.
async fn complete_move_ordering(wire_while_busy: bool) -> TestResult {
    let clock = ManualClock::new(200_002_000 + i64::from(wire_while_busy) * 1_000);
    let (mut actor, dir) = actor(&clock)?;
    let (dl, inc) = (dir.0.join("downloads/dl"), dir.0.join("downloads/inc"));
    fs::create_dir_all(&dl)?;
    fs::create_dir_all(&inc)?;
    let (p0, p1) = (vec![4u8; 16_384], vec![5u8; 16_384]);
    let hashes = [sha1_digest(&p0), sha1_digest(&p1)];
    let raw = makemeta(&MakemetaInput {
        name: "mv",
        files: &[("f0", 32_768)],
        piece_size: 16_384,
        piece_hashes: &hashes,
        ..Default::default()
    })?;
    let m = parse_torrent(&raw)?;
    let hash = m.info_hash.ok_or("hash")?;
    fs::write(
        dir.0
            .join(format!("config/torrents/{}.torrent", hash.to_hex())),
        &raw,
    )?;
    fs::write(
        inc.join("f0.part"),
        [p0.as_slice(), &[0u8; 16_384]].concat(),
    )?;

    let id = add_ctor(
        &mut actor,
        m,
        dl.to_string_lossy().as_ref(),
        Some(inc.to_string_lossy().into_owned()),
    )?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(false), 1, true)?;
    actor.with_context(|c| c.action(&ids(id)?, TorrentAction::Verify))?;
    actor.start_verify()?;
    while actor.inbox.state.torrents.verify.active().is_some() {
        recv_one(&mut actor).await?;
    }
    assert!(
        actor.work.torrent_jobs.contains(&id) && actor.work.pending == 1,
        "VerifiedPaths in flight"
    );

    let stage_wire = |a: &mut SessionActor| -> TestResult {
        let s = &mut a.inbox.state;
        s.cache
            .insert_block(&mut s.blocks, id.0, 1, Bytes::copy_from_slice(&p1))?;
        on_block_received(s.torrents.torrents.get_mut(&id).ok_or("e")?, 1)?;
        a.stage_pieces(id, vec![1])?;
        a.flush_wire_disk_if_needed(true);
        Ok(())
    };
    if !wire_while_busy {
        recv_one(&mut actor).await?; // VerifiedPaths completes first
        assert!(
            !actor.work.torrent_jobs.contains(&id)
                && inc.join("f0.part").is_file()
                && !dl.join("f0").exists()
        );
        stage_wire(&mut actor)?;
        assert_eq!(actor.work.wire_disk_active, 1);
    } else {
        stage_wire(&mut actor)?; // wire completion staged while torrent_jobs holds id
        assert_eq!(
            actor.work.wire_disk_active, 0,
            "must defer while torrent_jobs holds id"
        );
        assert!(actor.work.pending_pieces.contains_key(&id));
        recv_one(&mut actor).await?; // VerifiedPaths releases torrent_jobs and flushes wire
        assert_eq!(actor.work.wire_disk_active, 1);
    }
    pump_all(&mut actor, false).await?;

    assert_eq!(
        (
            actor.work.pending_moves,
            actor.work.pending_move_torrents.len(),
            actor.work.pending_verify_moves.len()
        ),
        (0, 0, 0)
    );
    assert!(actor.work.torrent_jobs.is_empty());
    let e = actor.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert!(e.torrent.checked_pieces.has_all() && e.torrent.state == TorrentState::Running);
    assert!(
        e.resume.incomplete_dir.is_none()
            && e.resume.done_date.is_some()
            && e.flags.local_error.is_none()
    );
    assert_eq!(
        fs::read(dl.join("f0"))?,
        [p0.as_slice(), p1.as_slice()].concat()
    );
    assert!(!inc.join("f0").exists() && !inc.join("f0.part").exists());

    actor.save_state(&mut None)?;
    pump_all(&mut actor, false).await?;
    let mut reloaded = StartupState::load(&actor.inbox.config, &actor.inbox.seams)?;
    assert_eq!(
        reloaded.load_torrents(&actor.inbox.config, &actor.inbox.seams, false)?,
        1
    );
    let r = reloaded
        .torrents
        .torrents
        .get(&reloaded.torrents.id_by_hash(&hash).ok_or("reloaded")?)
        .ok_or("r")?;
    assert!(
        r.torrent.checked_pieces.has_all()
            && r.resume.incomplete_dir.is_none()
            && r.resume.done_date.is_some()
    );
    assert_eq!(r.torrent.state, TorrentState::Running);
    Ok(())
}
