#![forbid(unsafe_code)]

//! Runtime view wiring and regression tests for completion, layout faults, trackers, and 0B verify.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::{fs, io};

use bytes::Bytes;
use tr_codec::InfoHash;
use tr_codec::crypto::sha1_digest;
use tr_codec::geometry::{BlockInfo, FilePieceMap};
use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};

use super::{TestResult, actor, add, add_ctor, meta, recv_one};
use crate::discovery::announcer::AnnounceEvent;
use crate::disk::{ConfinedDir, open_files::OpenFiles, prealloc::Preallocation};
use crate::error::EngineError;
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::cmd_torrent::{DiskWorker, WireDiskJob};
use crate::session::on_io::ReadyLayout;
use crate::torrent::completion::Completeness;
use crate::torrent::lifecycle::AddTorrentParams;
use crate::torrent::verify::{VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget};
use crate::torrent::{TorrentId, TorrentState};
use crate::view::{TorrentGetFormat, TorrentGetIds, TorrentGetMode, TorrentGetReq};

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

#[tokio::test(flavor = "current_thread")]
async fn completion_save_resume_persists_resume_file() -> TestResult {
    let (mut actor, dir) = actor(&ManualClock::new(200_010_000))?;
    let m = meta(31, &[16_384], 16_384);
    let hash = m.info_hash.ok_or("hash")?.to_hex();
    let dl = dir.0.join("downloads").to_string_lossy().into_owned();
    let id = add_ctor(&mut actor, m, &dl, None)?;
    let e = actor
        .inbox
        .state
        .torrents
        .torrents
        .get_mut(&id)
        .ok_or("e")?;
    e.torrent.completed_blocks.set(0, true);
    e.torrent.checked_pieces.set(0, true);
    actor.recheck_after_commit(id, Completeness::Leech, true, Some(16_384));
    assert!(actor.work.saving, "SaveResume must schedule a state save");
    recv_one(&mut actor).await?;
    assert!(!actor.work.saving);
    assert!(dir.0.join(format!("config/resume/{hash}.resume")).is_file());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn finish_layout_err_stops_torrent_and_queues_stopped_announce() -> TestResult {
    let (mut actor, dir) = actor(&ManualClock::new(200_011_000))?;
    let mut m = meta(32, &[16_384], 16_384);
    m.announce_list = AnnounceList::from_tiers(&[vec!["http://t.example/announce".into()]]);
    let hash = m.info_hash.ok_or("hash")?;
    let dl = dir.0.join("downloads").to_string_lossy().into_owned();
    let id = add_ctor(&mut actor, m.clone(), &dl, None)?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(false), 200_011, true)?;
    let ann = &mut actor.network.discovery.announcer;
    ann.register(hash, &m.announce_list, 200_011);
    ann.queue_event(hash, AnnounceEvent::Started, 200_011);
    let ep = actor.network.local.reserve_layout(id);
    actor.network.layout_queue.enqueue(id);
    let _ = actor.network.layout_queue.pop_ready();
    let err = EngineError::Io(io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
    actor.finish_layout(id, ep, Err(err));

    let e = actor.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert_eq!(e.torrent.state, TorrentState::Stopped);
    assert!(
        e.flags
            .local_error
            .as_deref()
            .is_some_and(|s| s.contains("layout error:"))
    );
    assert!(!actor.network.layouts.contains_key(&id));
    assert!(!actor.network.discovery.announcer.is_running(hash));
    let due = actor.network.discovery.announcer.tick(200_011);
    assert!(
        due.announces
            .iter()
            .any(|a| a.tier.info_hash == hash && a.event == AnnounceEvent::Stopped)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn default_trackers_overlay_skips_private_and_magnets() -> TestResult {
    let (mut actor, dir) = actor(&ManualClock::new(200_012_000))?;
    actor.network.discovery.announcer = crate::discovery::announcer::Announcer::new(false);
    let dl = dir.0.join("downloads").to_string_lossy().into_owned();
    let (mut pub_m, mut priv_m) = (meta(33, &[16_384], 16_384), meta(34, &[16_384], 16_384));
    pub_m.announce_list = AnnounceList::from_tiers(&[vec!["http://pub.example/announce".into()]]);
    priv_m.announce_list = AnnounceList::from_tiers(&[vec!["http://priv.example/announce".into()]]);
    priv_m.is_private = true;
    let (pub_h, priv_h, mag_h) = (
        pub_m.info_hash.ok_or("h1")?,
        priv_m.info_hash.ok_or("h2")?,
        InfoHash::from_bytes([35; 20]),
    );
    let _ = add_ctor(&mut actor, pub_m, &dl, None)?;
    let _ = add_ctor(&mut actor, priv_m, &dl, None)?;
    let _ = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: mag_h,
        metainfo: None,
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: dl,
        incomplete_dir: None,
        now_unix: 10,
        has_local_data_override: None,
    })?;
    actor.inbox.state.magnets.insert(
        mag_h,
        MagnetMetainfo {
            info_hash: Some(mag_h),
            announce_list: AnnounceList::from_tiers(&[vec!["http://mag.example/announce".into()]]),
            ..MagnetMetainfo::default()
        },
    );
    actor.register_torrents();

    // Direct mutation + maintenance() must NOT call sync_default_trackers.
    actor
        .inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("settings")?
        .insert(
            "default_trackers".into(),
            Value::from("http://stale.example/announce"),
        );
    actor.maintenance(tokio::time::Instant::now())?;
    let urls = |a: &crate::session::actor::SessionActor, h| -> Vec<String> {
        a.network
            .discovery
            .announcer
            .tracker_stats(h)
            .into_iter()
            .map(|s| s.announce_url)
            .collect()
    };
    assert_eq!(urls(&actor, pub_h), vec!["http://pub.example/announce"]);

    // Changing default_trackers via apply_settings syncs public torrents only.
    let mut raw = actor.inbox.config.raw_settings.clone();
    raw.as_object_mut().ok_or("settings")?.insert(
        "default_trackers".into(),
        Value::from("http://def.example/announce"),
    );
    actor
        .apply_settings(crate::session::settings::SettingsChange {
            raw,
            rebind: false,
            network_flags_changed: false,
        })
        .await?;
    let pub_urls = urls(&actor, pub_h);
    assert!(pub_urls.contains(&"http://pub.example/announce".to_owned()));
    assert!(pub_urls.contains(&"http://def.example/announce".to_owned()));
    assert!(!pub_urls.contains(&"http://stale.example/announce".to_owned()));
    assert_eq!(urls(&actor, priv_h), vec!["http://priv.example/announce"]);
    assert_eq!(urls(&actor, mag_h), vec!["http://mag.example/announce"]);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn verify_cursor_fails_only_pieces_spanning_missing_wanted_empty_file() -> TestResult {
    let (_actor, dir) = actor(&ManualClock::new(200_013_000))?;
    let dl = dir.0.join("downloads");
    let (d0, d2) = (vec![0x11u8; 16_384], vec![0x22u8; 16_384]);
    fs::write(dl.join("f0"), &d0)?;
    fs::write(dl.join("f2"), &d2)?;
    let blocks = BlockInfo::new(32_768, 16_384)?;
    let tgt = VerifyTarget {
        torrent_id: TorrentId(40),
        verify_gen: 1,
        root: ConfinedDir::open_root(&dl, PrivacyProfile::UpstreamCompat)?,
        profile: PrivacyProfile::UpstreamCompat,
        file_paths: vec!["f0".into(), "f1".into(), "f2".into()],
        blocks,
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &[16_384, 0, 16_384])?,
        piece_hashes: vec![sha1_digest(&d0), sha1_digest(&d2)],
    };
    let bad = tgt.missing_wanted_empty_pieces(|_| true);
    assert_eq!(bad, BTreeSet::from([1]));
    let (mut open, mut cur, mut buf) = (
        OpenFiles::new(),
        VerifyCursor::with_bad_pieces(bad),
        vec![0u8; VERIFY_SPAN_SIZE],
    );
    assert_eq!(
        cur.step_span(&tgt, &mut open, &mut buf),
        VerifyStep::Piece(0, true, false)
    );
    assert_eq!(
        cur.step_span(&tgt, &mut open, &mut buf),
        VerifyStep::Piece(1, false, true)
    );
    assert!(tgt.missing_wanted_empty_pieces(|i| i != 1).is_empty());
    fs::write(dl.join("f1"), b"")?;
    assert!(tgt.missing_wanted_empty_pieces(|_| true).is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn partial_seed_dnd_ratio_limit_and_wire_worker_root_autocreate() -> TestResult {
    let (mut actor, dir) = actor(&ManualClock::new(200_014_000))?;
    let map = actor.inbox.config.raw_settings.as_object_mut().ok_or("s")?;
    map.insert("ratio_limit_enabled".into(), Value::Bool(true));
    map.insert("ratio_limit".into(), Value::from(1.0));
    let dl = dir.0.join("downloads").to_string_lossy().into_owned();
    let id = add_ctor(&mut actor, meta(36, &[16_384, 16_384], 16_384), &dl, None)?;
    actor
        .inbox
        .state
        .torrents
        .start(id, true, Some(false), 10, true)?;
    let e = actor
        .inbox
        .state
        .torrents
        .torrents
        .get_mut(&id)
        .ok_or("e")?;
    e.resume.dnd = vec![false, true];
    e.torrent.completed_blocks.set(0, true);
    e.resume.uploaded = Some(16_384);
    actor.enforce_seed_limits(100);
    let e = actor.inbox.state.torrents.torrents.get(&id).ok_or("e")?;
    assert!(e.torrent.state == TorrentState::Stopped && e.flags.finished_by_limit);
    // WireDiskJob auto-creates missing root directory on NotFound.
    let nested = dir.0.join("downloads/auto/created");
    let blocks = BlockInfo::new(16_384, 16_384)?;
    let layout = ReadyLayout {
        root_path: nested.clone(),
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &[16_384])?,
        paths: vec![PathBuf::from("f0")],
        preallocation: Preallocation::None,
        any_found: false,
        stamps: vec![None],
    };
    let payload = vec![0xABu8; 16_384];
    let job = WireDiskJob {
        id: TorrentId(99),
        layout: Some(layout),
        layout_gen: 1,
        spec: None,
        check: None,
        blocks: Some(blocks),
        writes: vec![(0, Bytes::copy_from_slice(&payload))],
        profile: PrivacyProfile::UpstreamCompat,
        complete_move: None,
    };
    let (tx, rx) = std::sync::mpsc::channel();
    WireDiskJob::run_batch(vec![job], DiskWorker::new(), tx);
    assert!(rx.try_recv()?.pieces.is_ok());
    assert_eq!(fs::read(nested.join("f0"))?, payload);
    Ok(())
}
