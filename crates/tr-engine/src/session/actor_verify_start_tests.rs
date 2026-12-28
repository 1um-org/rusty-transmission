use std::error::Error;
use tr_codec::json::Value;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_codec::{InfoHash, crypto::sha1_digest};

use super::*;
use crate::seams::ManualClock;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::torrent::lifecycle::AddTorrentParams;
use crate::view::{TorrentGetFormat, TorrentGetIds, TorrentGetMode, TorrentGetReq};

fn add_tor(
    a: &mut SessionActor,
    tag: u8,
    pieces: Vec<[u8; 20]>,
    files: &[(&str, bool)],
    dir: &str,
    at: i64,
) -> Result<TorrentId, Box<dyn Error>> {
    let (info_hash, count) = (InfoHash::from_bytes([tag; 20]), pieces.len() as u32);
    let tfiles = files
        .iter()
        .enumerate()
        .map(|(i, &(p, is_pad))| TorrentFile {
            path: p.into(),
            length: 16_384,
            begin_piece: i as u32,
            end_piece: i as u32 + 1,
            is_pad,
        })
        .collect();
    let meta = TorrentMetainfo {
        info_hash: Some(info_hash),
        name: format!("t{tag}"),
        piece_size: 16_384,
        piece_count: count,
        pieces,
        total_size: u64::from(count) * 16_384,
        files: tfiles,
        ..TorrentMetainfo::default()
    };
    let id = a.inbox.state.torrents.add(AddTorrentParams {
        info_hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dir.to_owned(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(false),
    })?;
    a.inbox.state.torrents.request_verify(id, at)?;
    Ok(id)
}

#[tokio::test(flavor = "current_thread")]
async fn layout_spec_error_faults_head_and_starts_next_verify() -> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-wedge")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let bad = add_tor(&mut actor, 1, vec![[1; 20]], &[("f1.bin", false)], "", 101)?;
    let good = add_tor(&mut actor, 2, vec![[2; 20]], &[("f2.bin", false)], &dl, 102)?;
    let active = |a: &SessionActor| a.inbox.state.torrents.verify.active().map(|(i, _)| i);
    assert_eq!(active(&actor), Some(bad));
    actor.start_verify()?;
    let e = actor.inbox.state.torrents.torrents.get(&bad).ok_or("bad")?;
    let err = e.flags.local_error.as_deref();
    assert!(e.torrent.state == TorrentState::Stopped && err.is_some_and(|m| m.contains("dir")));
    assert_eq!(active(&actor), Some(good));
    assert!(matches!(actor.work.verifying, VerifySlot::Running(id, ..) if id == good));
    assert!(actor.work.ownership.job_running(&good));
    Ok(())
}

async fn drain(a: &mut SessionActor) -> Result<(), Box<dyn Error>> {
    while a.work.pending > 0 {
        let ev = a.work.completed.recv().await.ok_or("ev")?;
        a.work.pending = a.work.pending.saturating_sub(1);
        a.on_completion(ev).await;
        a.work.disk.pump();
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn verify_passes_pad_pieces_when_no_physical_files_exist() -> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-pad")?;
    let (dl, miss) = (tmp.0.join("downloads"), tmp.0.join("missing/dl"));
    let (d, m) = (dl.to_string_lossy(), miss.to_string_lossy());
    std::fs::write(tmp.0.join("a.bin"), [0x55u8; 16_384])?;
    let (zero, f1) = (sha1_digest(&[0u8; 16_384]), [(".pad/16384", true)]);
    let p_id = add_tor(&mut actor, 0x11, vec![zero], &f1, &d, 101)?;
    let p2 = vec![sha1_digest(&[0x55u8; 16_384]), zero];
    let f2 = [("a.bin", false), (".pad/16384", true)];
    let m_id = add_tor(&mut actor, 0x22, p2, &f2, &m, 102)?;
    actor.start_verify()?;
    drain(&mut actor).await?;
    let t = &actor.inbox.state.torrents.torrents;
    let (ep, em) = (t.get(&p_id).ok_or("p")?, t.get(&m_id).ok_or("m")?);
    let cp = &em.torrent.checked_pieces;
    assert!(ep.torrent.checked_pieces.test(0) && !dl.join(".pad").exists());
    assert!(!cp.test(0) && cp.test(1) && !tmp.0.join("missing").exists());
    let all = crate::view::TorrentGetIds::All;
    actor.with_context(|c| c.action(&all, crate::session::TorrentAction::Start))?;
    actor.prepare_layout(m_id);
    drain(&mut actor).await?;
    let em = actor.inbox.state.torrents.torrents.get(&m_id).ok_or("m2")?;
    assert!(em.torrent.state == TorrentState::Running && em.flags.local_error.is_none());
    Ok(())
}

fn verify_counts(a: &mut SessionActor) -> (u64, u64, u64) {
    let t = a.tel();
    (t.verify_enqueued, t.verify_completed, t.verify_bytes_hashed)
}

#[tokio::test(flavor = "current_thread")]
async fn multi_piece_verify_counts_one_generation_and_exact_bytes() -> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-tel")?;
    let dl = tmp.0.join("downloads");
    std::fs::write(dl.join("a.bin"), [0x11u8; 16_384])?;
    std::fs::write(dl.join("b.bin"), [0x22u8; 16_384])?;
    let hashes = vec![
        sha1_digest(&[0x11u8; 16_384]),
        sha1_digest(&[0x22u8; 16_384]),
    ];
    let files = [("a.bin", false), ("b.bin", false)];
    add_tor(&mut actor, 0x31, hashes, &files, &dl.to_string_lossy(), 101)?;
    actor.start_verify()?;
    drain(&mut actor).await?;
    assert_eq!(verify_counts(&mut actor), (1, 1, 32_768));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn missing_files_hash_zero_bytes_and_errored_verify_is_not_completed()
-> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-tel2")?;
    let dl = tmp.0.join("downloads");
    add_tor(
        &mut actor,
        0x32,
        vec![[3; 20]],
        &[("m.bin", false)],
        &dl.to_string_lossy(),
        101,
    )?;
    actor.start_verify()?;
    drain(&mut actor).await?;
    assert_eq!(verify_counts(&mut actor), (1, 1, 0));
    assert_eq!(actor.tel().verify_completed_no_data, 1);
    // A download dir below a regular file cannot be opened: the verify errors out.
    let blocker = tmp.0.join("blocker");
    std::fs::write(&blocker, b"x")?;
    let bad = blocker.join("sub").to_string_lossy().into_owned();
    add_tor(
        &mut actor,
        0x33,
        vec![[4; 20]],
        &[("n.bin", false)],
        &bad,
        102,
    )?;
    actor.start_verify()?;
    drain(&mut actor).await?;
    let (enq, done, bytes) = verify_counts(&mut actor);
    assert_eq!((enq, done, bytes), (2, 1, 0));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn torrent_counts_cover_every_state_and_stalled_downloads() -> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "counts")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let states = [
        TorrentState::Queued,
        TorrentState::Verifying,
        TorrentState::Running,
        TorrentState::Running,
    ];
    let mut ids = Vec::new();
    for (n, state) in (0u8..).zip(states) {
        let files = [("c.bin", false)];
        let id = add_tor(&mut actor, 0x40 + n, vec![[n; 20]], &files, &dl, 110)?;
        let torrents = &mut actor.inbox.state.torrents.torrents;
        let entry = torrents.get_mut(&id).ok_or("entry")?;
        entry.torrent.state = state;
        entry.flags.verify_state = crate::torrent::state::VerifyState::None;
        // Both running ones were just started and have moved no data.
        if matches!(entry.torrent.state, TorrentState::Running) {
            entry.mark_started(110);
        }
        ids.push(id);
    }
    actor.inbox.state.torrents.queue_cfg.queue_stalled_minutes = 0;
    let third = *ids.get(2).ok_or("third")?;
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    // Only the last one has then been idle longer than the stall limit.
    let torrents = &mut actor.inbox.state.torrents.torrents;
    let busy = torrents.get_mut(&third).ok_or("busy")?;
    busy.flags.touch_activity_mono(0);
    let get = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["is_stalled".to_owned()],
        format: TorrentGetFormat::Object,
    };
    let page = actor.torrent_get(&get, TorrentGetMode::SyncSnapshot)?;
    let stalled: Vec<_> = page.rows.iter().map(|r| r.get("is_stalled")).collect();
    let (no, yes) = (Value::from(false), Value::from(true));
    assert_eq!(stalled, [Some(&no), Some(&no), Some(&no), Some(&yes)]);
    let m = actor.torrent_counts();
    assert_eq!((m.torrents_total, m.torrents_downloading), (4, 2));
    assert_eq!((m.torrents_queued, m.torrents_verifying), (1, 1));
    assert_eq!((m.torrents_relocating, m.torrents_stalled), (0, 1));

    // A stall restored from the resume file shows until the torrent moves data.
    let torrents = &mut actor.inbox.state.torrents.torrents;
    let restored = torrents.get_mut(&third).ok_or("restored")?;
    restored.mark_started(110);
    restored.resume.queue_stalled = Some(true);
    actor.inbox.state.torrents.queue_cfg.queue_stalled_minutes = 30;
    assert_eq!(actor.torrent_counts().torrents_stalled, 1);
    Ok(())
}

fn work_with_miss(tmp: &std::path::Path, id: TorrentId) -> Result<Box<VerifyWork>, Box<dyn Error>> {
    let profile = crate::seams::PrivacyProfile::UpstreamCompat;
    let blocks = tr_codec::geometry::BlockInfo::new(16_384, 16_384)?;
    let (dl, sizes) = (tmp.join("downloads"), [16_384]);
    let target = VerifyTarget {
        torrent_id: id,
        verify_gen: 1,
        root: crate::disk::ConfinedDir::open_root(&dl, profile)?,
        profile,
        file_paths: vec!["f0".into()],
        blocks,
        file_pieces: tr_codec::geometry::FilePieceMap::from_file_sizes(&blocks, &sizes)?,
        piece_hashes: vec![[0; 20]],
    };
    let mut files = OpenFiles::new();
    assert!(files.get_cached(id.0, 0, false).is_none());
    let (cursor, buf, root_path) = (VerifyCursor::new(), vec![0; 64], dl);
    Ok(Box::new(VerifyWork {
        target,
        cursor,
        files,
        buf,
        root_path,
    }))
}

#[tokio::test(flavor = "current_thread")]
async fn superseded_verify_completion_folds_open_file_deltas() -> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-sup")?;
    let id = TorrentId(77);
    let work = work_with_miss(&tmp.0, id)?;
    let result = Ok((Some(work), VerifyStep::Finished, None, None, 0));
    actor.finish_verify(VerifyCompletion {
        id,
        generation: 1,
        result,
    });
    assert_eq!(actor.telemetry.process.open_files_misses, 1);
    assert_eq!(actor.tel().verify_superseded, 1);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn mismatched_paused_verify_folds_deltas_before_drop() -> Result<(), Box<dyn Error>> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "verify-mis")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    add_tor(&mut actor, 5, vec![[5; 20]], &[("f5.bin", false)], &dl, 101)?;
    let stale = TorrentId(999);
    actor.work.verifying = VerifySlot::Paused(stale, 9, work_with_miss(&tmp.0, stale)?);
    actor.start_verify()?;
    assert_eq!(actor.telemetry.process.open_files_misses, 1);
    assert!(!matches!(actor.work.verifying, VerifySlot::Paused(..)));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn running_verify_slot_counts_in_open_files_now_and_peak() -> Result<(), Box<dyn Error>> {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "verify-run")?;
    actor.work.verifying = VerifySlot::Running(TorrentId(1), 0.5, 3);
    actor.sync_disk_stats();
    let p = &actor.telemetry.process;
    assert_eq!((p.open_files_now, p.open_files_peak), (3, 3));
    Ok(())
}
