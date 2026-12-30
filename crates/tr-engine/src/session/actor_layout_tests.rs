#![forbid(unsafe_code)]

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use bytes::Bytes;
use tr_codec::InfoHash;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::metainfo::{AnnounceList, TorrentFile, TorrentMetainfo};

use crate::discovery::announcer::AnnounceEvent;
use crate::disk::{ConfinedDir, open_files::OpenFiles, prealloc::Preallocation};
use crate::peer::PeerConnectionId;
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::session::actor::{
    SessionActor,
    actor_work::{Completion, VerifySlot, VerifyWork},
};
use crate::session::on_io::{ReadyLayout, layout_spec, resolve_layout};
use crate::session::{EngineEvent, EngineHandleError, TorrentAction};
use crate::torrent::lifecycle::AddTorrentParams;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{find_torrent_file, refresh_current_dir};
use crate::torrent::verify::{VerifyCursor, VerifyTarget};
use crate::torrent::{TorrentId, TorrentState};
use crate::view::TorrentGetIds;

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

fn add_tor(
    actor: &mut SessionActor,
    meta: TorrentMetainfo,
    dl: &Path,
    inc: Option<&Path>,
    now: i64,
    local: bool,
) -> Result<TorrentId, Box<dyn Error>> {
    let info_hash = meta.info_hash.ok_or("hash")?;
    Ok(actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl.to_string_lossy().into_owned(),
        incomplete_dir: inc.map(|p| p.to_string_lossy().into_owned()),
        now_unix: now,
        has_local_data_override: Some(local),
    })?)
}

fn run_layout(actor: &mut SessionActor, id: TorrentId, layout: ReadyLayout) {
    let ep = actor.network.local.reserve_layout(id);
    actor.network.layout_queue.enqueue(id);
    let _ = actor.network.layout_queue.pop_ready();
    actor.finish_layout(id, ep, Ok(layout));
}

#[tokio::test(flavor = "current_thread")]
async fn agy02a_and_note1_cleanup() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "layout")?;
    let id = TorrentId(1);
    actor
        .network
        .local
        .dht
        .due
        .insert(InfoHash::from_bytes([9; 20]), 999);
    let meta = sample_meta(2, 32_768, 32_768);
    let mut torrent = crate::torrent::Torrent::from_metainfo(id, meta)?;
    let sources = [[1; 4], [2; 4]].map(|ip| crate::session::timers::PieceSource::Peer(ip.into()));
    for (idx, source) in (0..).zip(sources) {
        torrent.completed_blocks.set(idx as usize, true);
        crate::session::timers::record_block(
            &mut actor.work.piece_blame,
            &torrent,
            idx,
            Some(source),
        );
    }
    actor.work.clear_peer_uploads(PeerConnectionId(1));
    actor.work.clear_peer_uploads(PeerConnectionId(2));
    let kept = sources.map(Some).into();
    assert_eq!(actor.work.piece_blame.get(id, 0), Some(&kept));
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
        root_path: dl.clone(),
    };
    let m = sample_meta(8, 16_384, 16_384);
    let _ = add_tor(&mut actor, m, &dl, None, 10, false)?;
    actor.work.verifying = VerifySlot::Paused(id, 1, Box::new(work));
    let (tx, rx) = tokio::sync::oneshot::channel();
    let rename = tr_codec::json::parse(br#"{"ids":1,"path":"f0","name":"f1"}"#)?;
    actor.rename_path(rename, tx);
    let err = rx.await?.err();
    let got = err.as_ref().and_then(EngineHandleError::from_engine_error);
    assert_eq!(got, Some(EngineHandleError::Busy));
    actor.apply_event_effects(&EngineEvent::TorrentRemoved(2));
    assert!(matches!(actor.work.verifying, VerifySlot::Paused(p, ..) if p == id));
    assert!(actor.network.local.dht.due.is_empty());
    actor.apply_event_effects(&EngineEvent::TorrentRemoved(1));
    assert!(actor.work.piece_blame.is_empty() && matches!(actor.work.verifying, VerifySlot::Idle));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn check_layout_data_respects_cached_blocks_and_stops_when_unbacked() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_001_000), "nodata")?;
    let dl = tmp.0.join("downloads");
    let mut meta = sample_meta(3, 32_768, 32_768);
    meta.announce_list = AnnounceList::from_tiers(&[vec!["http://t.example/announce".into()]]);
    let hash = meta.info_hash.ok_or("hash")?;
    let id = add_tor(&mut actor, meta.clone(), &dl, None, 200_001, false)?;
    let state = &mut actor.inbox.state;
    state.torrents.start(id, true, Some(true), 200_001, true)?;
    let blk = Bytes::from(vec![1u8; 16_384]);
    state.cache.insert_block(&mut state.blocks, id.0, 0, blk)?;
    let entry = state.torrents.torrents.get_mut(&id).ok_or("entry")?;
    entry.torrent.completed_blocks.set(0, true);
    let file_pieces = entry.torrent.file_pieces.clone().ok_or("pieces")?;
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &meta.announce_list, 200_001);
    ann.queue_event(hash, AnnounceEvent::Started, 200_001);

    let empty = ReadyLayout {
        root_path: dl,
        file_pieces,
        paths: vec![PathBuf::from("f0")],
        preallocation: Preallocation::None,
        any_found: false,
        stamps: vec![None],
    };
    run_layout(&mut actor, id, empty.clone());
    let entry = actor.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert_eq!(entry.torrent.state, TorrentState::Running);
    assert!(entry.flags.local_error.is_none() && actor.network.layouts.contains_key(&id));
    assert!(!actor.inbox.state.preserve_resume.contains(&hash));

    for (_, data) in actor.inbox.state.cache.take_torrent_blocks(id.0) {
        actor.inbox.state.blocks.reclaim(data);
    }
    run_layout(&mut actor, id, empty.clone());
    let entry = actor.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    assert_eq!(entry.flags.local_error.as_deref(), Some("No data found!"));
    assert!(!entry.flags.dirty_resume && actor.inbox.state.preserve_resume.contains(&hash));
    assert!(!actor.network.layouts.contains_key(&id));
    let due = actor.network.discovery.announcer.tick(200_001);
    assert!(
        due.announces
            .iter()
            .any(|a| a.tier.info_hash == hash && a.event == AnnounceEvent::Stopped)
    );
    // Start clears local_error without clearing preserve_resume until backing data returns.
    let start = |a: &mut SessionActor| {
        a.with_context(|c| c.action(&TorrentGetIds::All, TorrentAction::Start))
    };
    let _ = start(&mut actor)?;
    assert!(actor.inbox.state.preserve_resume.contains(&hash));
    run_layout(&mut actor, id, empty.clone());
    assert!(actor.inbox.state.preserve_resume.contains(&hash));
    let _ = start(&mut actor)?;
    if let Some(e) = actor.inbox.state.torrents.torrents.get_mut(&id) {
        e.flags.clear_dirty(&mut e.torrent);
    }
    let mut found = empty;
    found.any_found = true;
    run_layout(&mut actor, id, found.clone());
    let entry = actor.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert!(!actor.inbox.state.preserve_resume.contains(&hash) && entry.flags.dirty_resume);
    // Unreadable chmod-000 resume stays protected even when backing data is found.
    actor.inbox.state.preserve_resume.insert(hash);
    actor.inbox.state.unreadable_resume.insert(hash);
    run_layout(&mut actor, id, found);
    assert!(actor.inbox.state.preserve_resume.contains(&hash));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn start_verify_arms_flush_for_subpiece_cached_blocks() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "armflush")?;
    let dl = tmp.0.join("downloads");
    let m = sample_meta(4, 32_768, 32_768);
    let id = add_tor(&mut actor, m, &dl, None, 10, false)?;
    let state = &mut actor.inbox.state;
    let blk = Bytes::from(vec![2u8; 16_384]);
    state.cache.insert_block(&mut state.blocks, id.0, 0, blk)?;
    actor.inbox.state.torrents.request_verify(id, 11)?;
    assert!(actor.work.disk_flush.is_none());
    actor.start_verify()?;
    assert!(actor.work.disk_flush.is_some());
    assert!(!actor.work.ownership.has_jobs());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn state_aware_probe_order_and_paused_verify_stays_untouched() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "incprobe")?;
    let (dl, inc) = (tmp.0.join("downloads/dl"), tmp.0.join("downloads/inc"));
    let prof = PrivacyProfile::UpstreamCompat;
    fs::create_dir_all(&dl)?;
    fs::create_dir_all(&inc)?;
    fs::write(dl.join("f0"), vec![1u8; 16_384])?;
    fs::write(inc.join("f0"), vec![2u8; 100])?;
    let m = sample_meta(5, 16_384, 16_384);
    let id = add_tor(&mut actor, m, &dl, Some(&inc), 10, true)?;
    let check = |e: &TorrentEntry, first: &PathBuf, second: &PathBuf| -> TestResult {
        let spec = layout_spec(e)?;
        assert_eq!(
            (&spec.base, spec.download_dir.as_ref()),
            (first, Some(second))
        );
        let found = find_torrent_file(e, 0, prof)?;
        assert_eq!(found, Some((first.clone(), "f0".into())));
        assert_eq!(refresh_current_dir(e, prof)?, Some(first.clone()));
        assert_eq!(resolve_layout(spec, prof)?.root_path, *first);
        Ok(())
    };
    {
        let tor = &mut actor.inbox.state.torrents.torrents;
        let e = tor.get_mut(&id).ok_or("e")?;
        // Completed torrent resolves to `dl` first even with a partial file in `inc`.
        e.torrent.completed_blocks.set_has_all();
        e.torrent.checked_pieces.set_has_all();
        check(e, &dl, &inc)?;
        // Incomplete torrent resolves to `inc` first; paused verify leaves inc/f0 untouched.
        e.torrent.completed_blocks.set_has_none();
        e.torrent.checked_pieces.set_has_none();
        check(e, &inc, &dl)?;
        e.resume.downloaded = Some(16_384);
        e.flags.start_when_stable = false;
    }
    actor.refresh_verified_paths(id, 12, true, None, None);
    let done = actor.work.completed.recv().await.ok_or("done")?;
    actor.work.pending = actor.work.pending.saturating_sub(1);
    let Completion::VerifiedPaths(vp) = done else {
        return Err("expected VerifiedPaths completion".into());
    };
    actor.finish_verified_paths(*vp);
    let tor = &mut actor.inbox.state.torrents.torrents;
    let e = tor.get_mut(&id).ok_or("e")?;
    assert_eq!(
        e.file_stamps.first().and_then(|s| s.map(|st| st.len)),
        Some(100)
    );
    assert!(inc.join("f0").is_file() && !inc.join("f0.part").exists());
    assert!(dl.join("f0").is_file() && !dl.join("f0.part").exists());
    // Completed torrent stranded in `inc` with nothing in `dl` falls back to `inc`.
    fs::remove_file(dl.join("f0"))?;
    e.torrent.completed_blocks.set_has_all();
    e.torrent.checked_pieces.set_has_all();
    assert_eq!(
        find_torrent_file(e, 0, prof)?,
        Some((inc.clone(), "f0".into()))
    );
    assert_eq!(refresh_current_dir(e, prof)?, Some(inc.clone()));
    let stranded = resolve_layout(layout_spec(e)?, prof)?;
    assert!(stranded.any_found && stranded.root_path == inc);
    Ok(())
}

#[path = "actor_webseed_tests.rs"]
mod webseed_tests;

#[tokio::test(flavor = "current_thread")]
async fn preallocation_change_replaces_active_and_pending_layouts() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "prealloc")?;
    let dl = tmp.0.join("downloads");
    let id = add_tor(
        &mut actor,
        sample_meta(3, 32_768, 32_768),
        &dl,
        None,
        10,
        false,
    )?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(false), 10, false)?;
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&id)
        .ok_or("entry")?;
    let spec = crate::session::on_io::layout_spec_with(entry, &actor.inbox.config.raw_settings)?;
    let layout = resolve_layout(spec, PrivacyProfile::UpstreamCompat)?;
    assert_eq!(layout.preallocation, Preallocation::Sparse);
    run_layout(&mut actor, id, layout);
    assert!(actor.network.layouts.contains_key(&id));
    actor.network.port = Some(tr_codec::Port::new(51413)?);

    let mut pending = None;
    for mode in [0u64, 2] {
        let mut raw = actor.inbox.config.raw_settings.clone();
        let values = raw.as_object_mut().ok_or("settings")?;
        values.insert("preallocation".into(), tr_codec::json::Value::from(mode));
        actor
            .apply_settings(crate::session::settings::SettingsChange {
                raw,
                rebind: false,
                network_flags_changed: false,
            })
            .await?;
        assert!(
            !actor.network.layouts.contains_key(&id),
            "stale layout kept"
        );
        let epoch = actor.network.local.layout_pending.get(&id).copied();
        assert!(
            epoch.is_some() && epoch != pending,
            "pending layout not replaced"
        );
        pending = epoch;
    }
    while !actor.network.layouts.contains_key(&id) {
        match actor.work.completed.recv().await.ok_or("completion")? {
            Completion::Layout(id, epoch, result) => actor.finish_layout(id, epoch, result),
            _ => return Err("unexpected completion".into()),
        }
    }
    let ready = actor.network.layouts.get(&id).ok_or("layout")?;
    assert_eq!(ready.preallocation, Preallocation::Full);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn finish_layout_drops_stamps_and_prune_idle_clears_upload_workers() -> TestResult {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000_000), "layout-trim")?;
    let meta = sample_meta(1, 16_384, 16_384);
    let hash = meta.info_hash.ok_or("hash")?;
    let id = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: true,
        ctor_paused: Some(false),
        download_dir: tmp.0.to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 200_000,
        has_local_data_override: None,
    })?;
    if let Some(entry) = actor.inbox.state.torrents.torrents.get_mut(&id) {
        entry.torrent.state = TorrentState::Running;
    }
    let blocks = BlockInfo::new(16_384, 16_384)?;
    let layout = ReadyLayout {
        root_path: tmp.0.clone(),
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &[16_384])?,
        paths: vec![PathBuf::from("f0")],
        preallocation: Preallocation::None,
        any_found: false,
        stamps: vec![None; 64],
    };
    run_layout(&mut actor, id, layout);
    let stored = actor.network.layouts.get(&id).ok_or("stored layout")?;
    assert_eq!(stored.stamps.capacity(), 0);

    for _ in 0..4 {
        let mut w = crate::session::actor::actor_work::UploadWorker {
            files: OpenFiles::new(),
            layouts: crate::disk::open_files::LayoutCache::with_capacity(
                crate::disk::open_files::WORKER_LAYOUT_CACHE,
            ),
            fd_epoch: actor.work.fd_epoch,
        };
        w.layouts.insert(id.0, 1, stored.clone());
        actor.work.upload_workers.push(w);
    }
    assert_eq!(actor.work.upload_workers.len(), 4);
    let (work, state, tel) = (
        &mut actor.work,
        &mut actor.inbox.state,
        &mut actor.telemetry,
    );
    work.prune_idle(&mut state.open_files, &mut tel.process);
    assert!(actor.work.upload_workers.is_empty());
    Ok(())
}
