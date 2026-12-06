#[path = "torrent_storage_tests.rs"]
mod storage;

use std::time::Duration;

use tr_codec::bitfield::Bitfield;
use tr_codec::metainfo::{MagnetMetainfo, MakemetaInput, makemeta, parse_torrent};
use tr_codec::wire::METADATA_PIECE_SIZE;

use crate::bandwidth::{Direction, Limits};
use crate::error::TorrentError;
use crate::seams::{ClockMode, ManualClock};
use crate::torrent::limits::{LimitMode, SeedLimitReason, SeedLimitState, SessionLimitValues};
use crate::torrent::magnet_dl::MagnetDownload;
use crate::torrent::peers_stats::{
    EtaInput, EtaSmoother, EtaValue, RatioValue, SeedProgressStats, desired_available,
};
use crate::torrent::state::{Activity, TorrentEntry};
use crate::torrent::{Torrent, TorrentId};

use super::torrent_core_tests::{TempDir, TestResult, ih, meta};
use crate::torrent::TorrentState;
use crate::torrent::lifecycle::{AddTorrentParams, TorrentLifecycle};
use crate::torrent::queue::QueueConfig;

#[test]
fn speed_settings_persist_and_zero_limits_block_piece_transfer() -> TestResult {
    let torrent =
        Torrent::from_metainfo(TorrentId(1), meta(1, "file", 16_384, &[("file", b"data")]))?;
    let mut entry = TorrentEntry::new(torrent, "/downloads".into(), None, 1);
    let defaults = SessionLimitValues {
        download_bps: 1000,
        upload_bps: 2000,
        seed_ratio: 2.0,
        seed_idle_minutes: 30,
    };
    let mut own = entry.limits(defaults);
    assert_eq!(own.download.desired_bps, 1000);
    assert!(!own.download.enabled && own.honors_session_limits());
    let session = Limits {
        download: Some(0),
        upload: None,
    };
    assert!(!own.is_piece_transfer_allowed(Direction::Download, session));
    own.set_honors_session_limits(false);
    assert!(own.is_piece_transfer_allowed(Direction::Download, session));
    own.upload.enabled = true;
    own.upload.desired_bps = 0;
    assert!(!own.is_piece_transfer_allowed(Direction::Upload, session));
    assert!(entry.update_limits(own));
    assert!(!entry.update_limits(own));
    assert_eq!(entry.limits(defaults), own);
    assert_eq!(own.bandwidth(Some("group".into())).limits.upload, Some(0));
    assert!(entry.flags.dirty_resume);
    Ok(())
}

#[test]
fn seed_limits_prioritize_ratio_and_manual_restart_keeps_idle_limit() -> TestResult {
    let torrent =
        Torrent::from_metainfo(TorrentId(1), meta(1, "file", 16_384, &[("file", b"data")]))?;
    let mut entry = TorrentEntry::new(torrent, "/downloads".into(), None, 1);
    let defaults = SessionLimitValues {
        seed_ratio: 2.0,
        seed_idle_minutes: 30,
        ..Default::default()
    };
    let mut limits = entry.limits(defaults);
    assert!(!limits.set_seed_ratio(2.009)?);
    assert!(limits.set_seed_ratio(2.02)?);
    assert!(limits.set_seed_ratio(f64::INFINITY).is_err());
    limits.ratio_mode = LimitMode::Single;
    limits.idle_mode = LimitMode::Single;
    assert!(entry.update_limits(limits));
    let mut state = SeedLimitState {
        running: true,
        done: true,
        uploaded_ever: 202,
        size_when_done: 100,
        idle_seconds: Some(1800),
        ..Default::default()
    };
    assert_eq!(
        limits.stop_seed_reason(None, None, state),
        Some(SeedLimitReason::Ratio)
    );
    assert!(entry.restart_after_ratio_limit(defaults, None, state));
    limits = entry.limits(defaults);
    assert_eq!(limits.ratio_mode, LimitMode::Unlimited);
    assert_eq!(
        limits.stop_seed_reason(None, None, state),
        Some(SeedLimitReason::Idle)
    );
    state.stopping = true;
    assert_eq!(limits.stop_seed_reason(None, None, state), None);
    Ok(())
}

#[test]
fn eta_smoothing_uses_exact_age_thresholds_and_preserves_typed_sentinels() {
    let manual = ManualClock::new(0);
    let clock = ClockMode::Manual(manual.clone());
    let mut smooth = EtaSmoother::default();
    for (time, input, expected) in [
        (799, 100, 0),
        (800, 100, 20),
        (1599, 800, 20),
        (1600, 120, 40),
        (5600, 77, 77),
    ] {
        manual.set_millis(time);
        assert_eq!(smooth.update(&clock, input), expected);
    }
    let mut input = EtaInput {
        download_bps: 100,
        left_until_done: 1000,
        ..Default::default()
    };
    assert_eq!(
        smooth.estimate(Activity::Download, input, &clock).eta,
        EtaValue::NotAvailable
    );
    input.webseed_count = 1;
    manual.set_millis(9600);
    assert_eq!(
        smooth.estimate(Activity::Download, input, &clock).eta,
        EtaValue::Seconds(10)
    );
    manual.set_millis(13600);
    input.download_bps = 0;
    assert_eq!(
        smooth.estimate(Activity::Download, input, &clock).eta,
        EtaValue::Unknown
    );
    input.idle_seconds_left = Some(17);
    assert_eq!(
        smooth.estimate(Activity::Seed, input, &clock).eta_idle,
        EtaValue::Seconds(17)
    );
    assert_eq!(RatioValue::from_bytes(0, 0), RatioValue::NotAvailable);
    assert_eq!(RatioValue::from_bytes(4, 0), RatioValue::Infinite);
    assert_eq!(RatioValue::from_bytes(15, 10), RatioValue::Finite(1.5));
}

#[test]
fn swarm_availability_only_counts_missing_wanted_bytes() {
    let mut pieces = Bitfield::new(3);
    pieces.set(1, true);
    let missing = [(0, 40), (1, 30), (2, 20)];
    assert_eq!(
        desired_available(true, false, Some(&pieces), 90, missing),
        30
    );
    assert_eq!(desired_available(true, true, Some(&pieces), 90, missing), 0);
    pieces.set_has_all();
    assert_eq!(
        desired_available(true, false, Some(&pieces), 90, missing),
        90
    );
    let progress = crate::torrent::limits::SeedRatioProgress { goal: 0, left: 0 };
    assert!(!SeedProgressStats::new(Some(progress), 0, false).finished);
    assert!(SeedProgressStats::new(Some(progress), 1, false).finished);
}

#[test]
fn magnet_download_repeat_window_errors_and_failed_hash_reset() -> TestResult {
    let hashes = vec![[0; 20]; 1000];
    let data = makemeta(&MakemetaInput {
        name: "test",
        files: &[("test", 16_384_000)],
        piece_size: 16_384,
        piece_hashes: &hashes,
        ..Default::default()
    })?;
    let metainfo = parse_torrent(&data)?;
    let hash = metainfo.info_hash.ok_or("fixture needs v1 hash")?;
    let info = data
        .get(metainfo.info_dict_offset..metainfo.info_dict_offset + metainfo.info_dict_size)
        .ok_or("invalid fixture info span")?;
    let (first, last) = info
        .split_at_checked(METADATA_PIECE_SIZE)
        .ok_or("fixture needs two metadata pieces")?;
    let magnet = MagnetMetainfo {
        info_hash: Some(hash),
        ..Default::default()
    };

    assert!(matches!(
        MagnetDownload::new(magnet.clone(), 0),
        Err(TorrentError::InvalidMetadata(_))
    ));
    let manual = ManualClock::new(10_000);
    let clock = ClockMode::Manual(manual.clone());
    let mut download = MagnetDownload::new(magnet, info.len())?;
    assert_eq!(download.next_request(clock.now_unix()), Some(0));
    assert_eq!(download.next_request(clock.now_unix()), Some(1));
    assert_eq!(download.next_request(clock.now_unix()), None);
    manual.advance(Duration::from_secs(3));
    assert_eq!(download.next_request(clock.now_unix()), None);
    manual.advance(Duration::from_secs(1));
    assert_eq!(download.next_request(clock.now_unix()), Some(0));

    assert!(!download.accept_piece(1, last)?);
    assert!(!download.accept_piece(1, last)?);
    assert_eq!(download.percent(), 0.5);
    assert!(matches!(
        download.accept_piece(2, last),
        Err(TorrentError::InvalidMetadata(_))
    ));
    assert!(matches!(
        download.accept_piece(0, b"short"),
        Err(TorrentError::InvalidMetadata(_))
    ));

    let bad_first = vec![0xAA; first.len()];
    assert!(download.accept_piece(0, &bad_first)?);
    let root = TempDir::new("b5-magnet-reset")?;
    let dir = root.dir()?;
    let mut entry = TorrentEntry::new(
        Torrent::from_magnet(TorrentId(1), hash),
        "/downloads".into(),
        None,
        1,
    );
    assert!(matches!(
        download.finish(&mut entry, &dir),
        Err(TorrentError::MetadataHashMismatch)
    ));
    assert_eq!(download.percent(), 0.0);
    assert!(!entry.torrent.has_metadata());
    assert!(!download.accept_piece(0, first)?);
    assert!(download.accept_piece(1, last)?);
    download.finish(&mut entry, &dir)?;
    assert!(entry.torrent.has_metadata());
    assert_eq!(download.percent(), 1.0);
    Ok(())
}

#[test]
fn promote_queued_one_pass_preserves_order_and_limits() -> TestResult {
    let cfg = QueueConfig {
        download_queue_size: 1,
        seed_queue_enabled: true,
        seed_queue_size: 1,
        ..QueueConfig::default()
    };
    let mut lc = TorrentLifecycle::new(cfg);
    let add = |tag| AddTorrentParams {
        info_hash: ih(tag),
        metainfo: Some(meta(tag, "t", 16_384, &[("a.bin", &[tag; 1024])])),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: "/dl".into(),
        incomplete_dir: None,
        now_unix: 1000,
        has_local_data_override: Some(true),
    };
    let (d1, d2, d3) = (lc.add(add(1))?, lc.add(add(2))?, lc.add(add(3))?);
    assert!(lc.promote_queued(1001).is_empty());
    lc.stop(d1, 1002, true)?;
    lc.queue.move_top(&[d3]);
    assert_eq!(lc.promote_queued(1003), vec![(d3, ih(3))]);
    let e2 = lc.torrents.get_mut(&d2).ok_or("d2")?;
    assert_eq!(e2.torrent.state, TorrentState::Queued);
    e2.torrent.completed_blocks.set_has_all();
    assert_eq!(lc.promote_queued(1004), vec![(d2, ih(2))]);
    assert!(lc.promote_queued(1005).is_empty());
    Ok(())
}
