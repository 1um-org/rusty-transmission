#![forbid(unsafe_code)]

use std::fs;

use bytes::Bytes;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};

use super::{TestResult, actor, add_ctor, ids, meta, recv_one};
use crate::seams::ManualClock;
use crate::session::TorrentAction;
use crate::session::actor::SessionActor;
use crate::session::init::StartupState;
use crate::session::on_io::on_block_received;
use crate::torrent::TorrentState;
use crate::torrent::state::VerifyState;

async fn pump_all(actor: &mut SessionActor, drive_verify: bool) -> TestResult {
    while actor.work.pending > 0 {
        recv_one(actor).await?;
        if drive_verify {
            let _ = actor.start_verify();
        }
    }
    Ok(())
}

/// P0-1: sub-piece + full-piece blocks in BlockCache when Verify / Stop->Start happens before 25ms flush
/// must drain on flush so the 2nd queued Verify in VerifyQueue completes instead of deadlocking.
pub(super) async fn verify_queue_drains_cached_blocks_for_second_verify() -> TestResult {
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
pub(super) async fn complete_move_ordering(wire_while_busy: bool) -> TestResult {
    let clock = ManualClock::new(200_002_000 + i64::from(wire_while_busy) * 1_000);
    let (mut actor, dir) = actor(&clock)?;
    let (dl, inc) = (dir.0.join("downloads/dl"), dir.0.join("downloads/inc"));
    fs::create_dir_all(&dl)?;
    fs::create_dir_all(&inc)?;
    let (p0, p1) = (vec![4u8; 16_384], vec![5u8; 16_384]);
    let hashes = [sha1_digest(&p0), sha1_digest(&p1)];
    let raw = makemeta(&MakemetaInput {
        name: "f0",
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
    let target = ids(id)?;
    actor.with_context(|c| c.action(&target, TorrentAction::Verify))?;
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
    assert!(r.resume.mtimes.iter().all(|&t| t > 0));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn layout_survives_torrent_set_and_invalidation_during_wire_disk_job() -> TestResult {
    use tr_codec::json::{Map, Value};
    let clock = ManualClock::new(200_009_000);
    let (mut a, dir) = actor(&clock)?;
    let (p0, p1) = (vec![1u8; 16_384], vec![2u8; 16_384]);
    let mut m = meta(21, &[32_768], 16_384);
    m.pieces = vec![sha1_digest(&p0), sha1_digest(&p1)];
    let id = add_ctor(&mut a, m, &dir.0.join("downloads").to_string_lossy(), None)?;
    a.inbox
        .state
        .torrents
        .start(id, true, Some(false), 1, true)?;
    a.prepare_layout(id);
    pump_all(&mut a, false).await?;
    assert!(a.network.layouts.contains_key(&id));
    let flush = |a: &mut SessionActor, blk: u32, data: &[u8]| -> TestResult {
        let st = &mut a.inbox.state;
        st.cache
            .insert_block(&mut st.blocks, id.0, blk, Bytes::copy_from_slice(data))?;
        on_block_received(st.torrents.torrents.get_mut(&id).ok_or("e")?, blk)?;
        a.stage_pieces(id, vec![blk])?;
        a.flush_wire_disk_if_needed(true);
        Ok(())
    };
    flush(&mut a, 0, &p0)?;
    assert!(a.work.torrent_jobs.contains(&id));
    // (a) Non-layout torrent_set (rate uncap) must NOT tear down the live layout.
    let mut args = Map::new();
    args.insert("ids".into(), Value::Array(vec![Value::from(id.0)]));
    args.insert("download_limited".into(), Value::Bool(false));
    args.insert("group".into(), Value::String(String::new()));
    let (tx, _rx) = tokio::sync::oneshot::channel();
    a.with_torrents(tx, |c| c.set(&Value::Object(args)));
    assert!(a.network.layouts.contains_key(&id));
    // (b) Explicit layout invalidation + completion racing with `torrent_jobs` must recover.
    a.invalidate_layout(id);
    let ep = a.network.local.reserve_layout(id);
    let e = a.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    let spec = crate::session::on_io::layout_spec_with(e, &a.inbox.config.raw_settings)?;
    let ready = crate::session::on_io::resolve_layout(spec, a.inbox.config.profile)?;
    a.finish_layout(id, ep, Ok(ready));
    pump_all(&mut a, false).await?;
    assert!(a.work.torrent_jobs.is_empty() && a.network.layouts.contains_key(&id));
    // Subsequent wire write + verification after layout recovery completes the torrent.
    flush(&mut a, 1, &p1)?;
    pump_all(&mut a, false).await?;
    let t = &a.inbox.state.torrents.torrents;
    assert!(
        t.get(&id)
            .is_some_and(|e| e.torrent.checked_pieces.has_all())
    );
    Ok(())
}
