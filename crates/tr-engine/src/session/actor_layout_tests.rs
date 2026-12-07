#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use bytes::Bytes;
use tr_codec::InfoHash;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::{AnnounceList, TorrentFile, TorrentMetainfo};

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::prealloc::Preallocation;
use crate::disk::{ConfinedDir, open_files::OpenFiles};
use crate::peer::PeerConnectionId;
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::EngineEvent;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::session::actor::actor_work::{Completion, VerifySlot, VerifyWork};
use crate::session::on_io::{ReadyLayout, layout_spec};
use crate::torrent::lifecycle::AddTorrentParams;
use crate::torrent::verify::{VerifyCursor, VerifyTarget};
use crate::torrent::{TorrentId, TorrentState};

type TestResult = Result<(), Box<dyn Error>>;

fn sample_meta(tag: u8, size: u64, piece_size: u32) -> TorrentMetainfo {
    let count = u32::try_from(size.div_ceil(u64::from(piece_size))).unwrap_or(1);
    TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([tag; 20])),
        name: format!("t{tag}"),
        piece_size,
        piece_count: count,
        pieces: vec![[tag; 20]; count as usize],
        total_size: size,
        files: vec![TorrentFile {
            path: "f0".into(),
            length: size,
            begin_piece: 0,
            end_piece: count,
            is_pad: false,
        }],
        ..TorrentMetainfo::default()
    }
}

#[tokio::test(flavor = "current_thread")]
async fn agy02a_and_note1_cleanup() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "layout")?;
    let (id, p1, p2) = (TorrentId(1), PeerConnectionId(1), PeerConnectionId(2));
    let stale_hash = InfoHash::from_bytes([9; 20]);
    actor.network.local.dht_due.insert(stale_hash, 999);
    actor.work.record_piece_peer(id, 0, p1);
    actor.work.record_piece_peer(id, 0, p2);
    actor.work.clear_peer_uploads(p1);
    actor.work.clear_peer_uploads(p2);
    assert_eq!(actor.work.piece_blame.get(&(id, 0)), Some(&None));
    let (blocks, dl) = (BlockInfo::new(16_384, 16_384)?, tmp.0.join("downloads"));
    let target = VerifyTarget {
        torrent_id: id,
        verify_gen: 1,
        root: ConfinedDir::open_root(&dl, PrivacyProfile::UpstreamCompat)?,
        profile: PrivacyProfile::UpstreamCompat,
        file_paths: vec!["f0".into()],
        blocks,
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &[16_384])?,
        piece_hashes: vec![[0; 20]],
    };
    let work = VerifyWork {
        target,
        cursor: VerifyCursor::new(),
        files: OpenFiles::new(),
        buf: vec![0; 64],
    };
    let meta = sample_meta(8, 16_384, 16_384);
    let _ = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: meta.info_hash.ok_or("hash")?,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 10,
        has_local_data_override: Some(false),
    })?;
    actor.work.verifying = VerifySlot::Paused(id, 1, Box::new(work));
    let (tx, rx) = tokio::sync::oneshot::channel();
    let rename = tr_codec::json::parse(br#"{"ids":1,"path":"f0","name":"f1"}"#)?;
    actor.rename_path(rename, tx);
    assert_eq!(
        rx.await?
            .err()
            .and_then(|e| crate::session::EngineHandleError::from_engine_error(&e)),
        Some(crate::session::EngineHandleError::Busy)
    );
    actor.apply_event_effects(&EngineEvent::TorrentRemoved(2));
    assert!(matches!(actor.work.verifying, VerifySlot::Paused(p, ..) if p == id));
    assert!(actor.network.local.dht_due.is_empty());
    actor.apply_event_effects(&EngineEvent::TorrentRemoved(1));
    assert!(actor.work.piece_blame.is_empty() && matches!(actor.work.verifying, VerifySlot::Idle));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn check_layout_data_no_data_found_stops_even_with_cached_block() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_001_000), "nodata")?;
    let dl = tmp.0.join("downloads");
    let mut meta = sample_meta(3, 16_384, 16_384);
    meta.announce_list = AnnounceList::from_tiers(&[vec!["http://t.example/announce".into()]]);
    let hash = meta.info_hash.ok_or("hash")?;
    let id = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta.clone()),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 200_001,
        has_local_data_override: Some(false),
    })?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(true), 200_001, true)?;
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 0, Bytes::from(vec![1u8; 16_384]))?;
    let entry = state.torrents.torrents.get_mut(&id).ok_or("entry")?;
    entry.torrent.completed_blocks.set(0, true);
    let file_pieces = entry.torrent.file_pieces.clone().ok_or("pieces")?;
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &meta.announce_list, 200_001);
    ann.queue_event(hash, AnnounceEvent::Started, 200_001);

    let ep = actor.network.local.reserve_layout(id);
    actor.network.layout_queue.enqueue(id);
    let _ = actor.network.layout_queue.pop_ready();
    let empty_layout = ReadyLayout {
        root_path: dl,
        file_pieces,
        paths: vec![PathBuf::from("f0")],
        preallocation: Preallocation::None,
        any_found: false,
        stamps: vec![None],
    };
    actor.finish_layout(id, ep, Ok(empty_layout));

    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("entry")?;
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    assert_eq!(entry.flags.local_error.as_deref(), Some("No data found!"));
    assert!(!actor.network.layouts.contains_key(&id));
    let due = actor.network.discovery.announcer.tick(200_001);
    assert!(
        due.announces
            .iter()
            .any(|a| a.tier.info_hash == hash && a.event == AnnounceEvent::Stopped)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn start_verify_arms_flush_for_subpiece_cached_blocks() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "armflush")?;
    let dl = tmp.0.join("downloads");
    let meta = sample_meta(4, 32_768, 32_768);
    let hash = meta.info_hash.ok_or("hash")?;
    let id = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 10,
        has_local_data_override: Some(false),
    })?;
    let state = &mut actor.inbox.state;
    state
        .cache
        .insert_block(&mut state.blocks, id.0, 0, Bytes::from(vec![2u8; 16_384]))?;
    actor.inbox.state.torrents.request_verify(id, 11)?;
    assert!(actor.work.disk_flush.is_none());
    actor.start_verify()?;
    assert!(actor.work.disk_flush.is_some());
    assert!(actor.work.torrent_jobs.is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn layout_spec_honors_inc_when_done_and_paused_verify_stays_untouched() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "incprobe")?;
    let (dl, inc) = (tmp.0.join("downloads/dl"), tmp.0.join("downloads/inc"));
    fs::create_dir_all(&dl)?;
    fs::create_dir_all(&inc)?;
    fs::write(dl.join("f0"), vec![1u8; 100])?;
    fs::write(inc.join("f0"), vec![2u8; 16_384])?;
    let meta = sample_meta(5, 16_384, 16_384);
    let hash = meta.info_hash.ok_or("hash")?;
    let id = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl.to_string_lossy().into_owned(),
        incomplete_dir: Some(inc.to_string_lossy().into_owned()),
        now_unix: 10,
        has_local_data_override: Some(true),
    })?;
    {
        let e = actor
            .inbox
            .state
            .torrents
            .torrents
            .get_mut(&id)
            .ok_or("entry")?;
        e.torrent.completed_blocks.set_has_all();
        e.torrent.checked_pieces.set_has_all();
        let spec = layout_spec(e)?;
        assert_eq!(spec.base, inc);
        assert_eq!(spec.download_dir, Some(dl.clone()));
        // Now test paused verify with downloaded > 0 and incomplete piece leaves inc/f0 untouched.
        e.torrent.completed_blocks.set_has_none();
        e.torrent.checked_pieces.set_has_none();
        e.resume.downloaded = Some(16_384);
        e.flags.start_when_stable = false;
    }
    actor.refresh_verified_paths(id, 12, true, None);
    let done = actor.work.completed.recv().await.ok_or("done")?;
    actor.work.pending = actor.work.pending.saturating_sub(1);
    let Completion::VerifiedPaths(vp) = done else {
        return Err("expected VerifiedPaths completion".into());
    };
    actor.finish_verified_paths(*vp);
    let e = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("entry")?;
    assert_eq!(
        e.file_stamps.first().and_then(|s| s.map(|st| st.len)),
        Some(16_384)
    );
    assert!(inc.join("f0").is_file() && !inc.join("f0.part").exists());
    assert!(dl.join("f0").is_file() && !dl.join("f0.part").exists());
    Ok(())
}
