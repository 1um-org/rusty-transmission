#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::time::Duration;
use tokio::time::Instant;
use tr_codec::bencode::{self, BencValue};
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_torrent};
use tr_codec::resume::{ResumeShape, decode, legacy_resume_filename, resume_filename};
use tr_engine::net::{FamilyPolicy, udp_mux::UdpTx};
use tr_engine::peer::utp::Mux;
use tr_engine::session::init::StartupState;
use tr_engine::session::shutdown::{ShutdownIo, close_session};
use tr_engine::session::timers::{SAVE_INTERVAL, SessionTimers};
use tr_engine::torrent::TorrentState;
use tr_engine::{EngineSeams, RngMode, acquire_config_lock};

use super::{Fixture, TestResult};

#[test]
fn legacy_status_zero_uses_paused_and_missing_blocks_reloads_cleanly() -> TestResult {
    let fixture = Fixture::new("legacy")?;
    let config = fixture.config()?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&config, &seams)?;
    let mut hashes = Vec::new();
    for (name, paused) in [("paused", true), ("running", false)] {
        let bytes = makemeta(&MakemetaInput {
            name,
            files: &[(name, 4)],
            piece_size: 16_384,
            piece_hashes: &[sha1_digest(name.as_bytes())],
            ..MakemetaInput::default()
        })?;
        let hash = parse_torrent(&bytes)?
            .info_hash
            .ok_or_else(|| io::Error::other("missing hash"))?;
        let progress =
            BencValue::Dict([(b"pieces".to_vec(), BencValue::Bytes(b"all".to_vec()))].into());
        let legacy = BencValue::Dict(
            [
                (b"status".to_vec(), BencValue::Int(0)),
                (b"paused".to_vec(), BencValue::Int(i64::from(paused))),
                (b"progress".to_vec(), progress),
            ]
            .into(),
        );
        let resume = config
            .config_dir
            .join("resume")
            .join(legacy_resume_filename(name, &hash));
        fs::write(resume, bencode::encode(&legacy))?;
        fs::write(
            config
                .config_dir
                .join("torrents")
                .join(format!("{}.torrent", hash.to_hex())),
            bytes,
        )?;
        hashes.push((hash, paused));
    }
    assert_eq!(state.load_torrents(&config, &seams, false)?, 2);
    for (hash, paused) in &hashes {
        let id = state
            .torrents
            .id_by_hash(hash)
            .ok_or_else(|| io::Error::other("missing loaded hash"))?;
        let entry = state
            .torrents
            .torrents
            .get_mut(&id)
            .ok_or_else(|| io::Error::other("missing loaded torrent"))?;
        assert_eq!(entry.resume.paused, Some(*paused));
        let expected = if *paused {
            TorrentState::Stopped
        } else {
            TorrentState::Running
        };
        assert_eq!(entry.torrent.state, expected);
        assert!(!entry.torrent.completed_blocks.test(0));
        assert!(!entry.torrent.checked_pieces.test(0));
        entry.mark_edited(10);
    }
    let (tx, _packets) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(71));
    let origin = Instant::now();
    let mut timer = SessionTimers::new(origin, &mut mux)?;
    assert_eq!(SAVE_INTERVAL, Duration::from_secs(360));
    assert!(
        !timer
            .advance(origin + Duration::from_secs(359), &mut mux)?
            .save
    );
    assert!(timer.advance(origin + SAVE_INTERVAL, &mut mux)?.save);
    assert!(
        !timer
            .advance(origin + Duration::from_secs(361), &mut mux)?
            .save
    );
    let lock = acquire_config_lock(&config.config_dir)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let deadline = Instant::now() + Duration::from_secs(8);
    let report = runtime.block_on(close_session(
        state,
        &config,
        &seams,
        &lock,
        ShutdownIo::default(),
        deadline,
        |_| async {},
    ));
    assert_eq!(report.torrents_saved, 2);
    let shape = ResumeShape {
        file_sizes: &[4],
        piece_count: 1,
        block_count: 1,
    };
    for (hash, paused) in &hashes {
        let name = resume_filename(hash);
        let modern = fs::read(config.config_dir.join("resume").join(name))?;
        let decoded = decode(&modern, Some(shape))?;
        assert_eq!(decoded.paused, Some(*paused));
        assert!(
            decoded
                .blocks
                .as_ref()
                .is_some_and(|blocks| blocks.has_none())
        );
    }
    let mut reloaded = StartupState::load(&config, &seams)?;
    assert_eq!(reloaded.load_torrents(&config, &seams, false)?, 2);
    for (hash, paused) in hashes {
        let id = reloaded
            .torrents
            .id_by_hash(&hash)
            .ok_or_else(|| io::Error::other("missing saved hash"))?;
        let entry = reloaded
            .torrents
            .torrents
            .get(&id)
            .ok_or_else(|| io::Error::other("missing saved torrent"))?;
        assert_eq!(entry.resume.paused, Some(paused));
        assert!(!entry.torrent.checked_pieces.test(0));
    }
    Ok(())
}

#[test]
fn boot_preserves_arbitrary_torrent_names_and_unlinks_legacy_name_hash_files() -> TestResult {
    let fixture = Fixture::new("legacy-parity")?;
    let config = fixture.config()?;
    let seams = EngineSeams::default();
    let tdir = config.config_dir.join("torrents");
    fs::create_dir_all(&tdir)?;
    let mk = |name: &str| -> TestResult<(Vec<u8>, String)> {
        let bytes = makemeta(&MakemetaInput {
            name,
            files: &[(name, 4)],
            piece_size: 16_384,
            piece_hashes: &[sha1_digest(name.as_bytes())],
            ..MakemetaInput::default()
        })?;
        let hash = parse_torrent(&bytes)?
            .info_hash
            .ok_or_else(|| io::Error::other("missing hash"))?;
        Ok((bytes, hash.to_hex()))
    };
    let (arb_bytes, arb_hex) = mk("multi")?;
    let (leg_bytes, leg_hex) = mk("legacy-pack")?;
    let arb_src = tdir.join("fixture.torrent");
    let arb_can = tdir.join(format!("{arb_hex}.torrent"));
    let leg_prefix = leg_hex.get(..16).ok_or_else(|| io::Error::other("hex"))?;
    let leg_src = tdir.join(format!("legacy-pack.{leg_prefix}.torrent"));
    let leg_can = tdir.join(format!("{leg_hex}.torrent"));
    fs::write(&arb_src, &arb_bytes)?;
    fs::write(&leg_src, &leg_bytes)?;

    for boot in 0..2 {
        let mut state = StartupState::load(&config, &seams)?;
        assert_eq!(
            state.load_torrents(&config, &seams, true)?,
            2,
            "boot={boot}"
        );
        assert_eq!(fs::read(&arb_can)?, arb_bytes);
        assert_eq!(fs::read(&arb_src)?, arb_bytes);
        assert_eq!(fs::read(&leg_can)?, leg_bytes);
        assert!(!leg_src.exists());
    }
    Ok(())
}
