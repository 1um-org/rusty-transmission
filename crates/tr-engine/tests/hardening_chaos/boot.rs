//! Boot-time recovery: corrupt resume, rolled-forward moves, unmounted roots.

use std::fs;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_engine::session::init::StartupState;
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::TorrentState;
use tr_engine::{
    Engine, EngineSeams, EnvMode, StorageRoots, TorrentAction, TorrentGetFormat, TorrentGetIds,
    TorrentGetReq, acquire_config_lock,
};

use super::common::{Built, Fixture, TestResult, build, pattern};

const PIECE: u32 = 32 * 1024;

fn journal_json(hash: &str, src: &str, dst: &str, phase: &str, files: &[(&str, u64)]) -> String {
    let entries: Vec<String> = files
        .iter()
        .map(|(rel, len)| {
            format!(r#"{{"destination":"{rel}","expected_len":{len},"source":"{rel}"}}"#)
        })
        .collect();
    format!(
        r#"{{"destination_root":"{dst}","files":[{}],"info_hash":"{hash}","phase":"{phase}","source_root":"{src}"}}"#,
        entries.join(",")
    )
}

#[test]
fn corrupt_resume_falls_back_to_cold_verify_instead_of_dropping_torrent() -> TestResult {
    let fixture = Fixture::new("corrupt-resume")?;
    let built = build(
        "solo",
        &[("solo.bin", pattern(PIECE as usize * 2, 3))],
        PIECE,
    )?;
    built.store(&fixture)?;
    fs::create_dir_all(fixture.config.join("resume"))?;
    fs::write(built.resume_path(&fixture), b"\x00not bencode at all\xff")?;
    let cfg = fixture.config("")?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, false)?, 1);
    let id = state
        .torrents
        .id_by_hash(&built.hash)
        .ok_or("torrent was dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    assert!(entry.flags.local_error.is_none());
    assert_eq!(entry.torrent.completed_blocks.count(), 0);
    Ok(())
}

#[test]
fn non_dictionary_resume_file_also_restarts_cold() -> TestResult {
    let fixture = Fixture::new("truncated-resume")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 9))], PIECE)?;
    built.store(&fixture)?;
    fs::create_dir_all(fixture.config.join("resume"))?;
    fs::write(built.resume_path(&fixture), b"i42e")?;
    let cfg = fixture.config("")?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, false)?, 1);
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.torrent.state, TorrentState::Verifying);
    Ok(())
}

#[test]
fn rolled_forward_move_clears_incomplete_dir_and_adopts_destination() -> TestResult {
    let fixture = Fixture::new("rolled-forward")?;
    let incomplete = fixture.root.join("incomplete");
    fs::create_dir(&incomplete)?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 5))], PIECE)?;
    built.store(&fixture)?;
    // The interrupted move already copied the payload and was unlinking the source.
    let dest = fixture.root.join("moved");
    fs::create_dir_all(dest.join("solo"))?;
    fs::write(dest.join("solo/solo.bin"), pattern(PIECE as usize, 5))?;
    fs::create_dir_all(incomplete.join("solo"))?;
    fs::write(incomplete.join("solo/solo.bin"), pattern(PIECE as usize, 5))?;
    let rel = "solo/solo.bin";
    let json = journal_json(
        &built.hash.to_hex(),
        &incomplete.to_string_lossy(),
        &dest.to_string_lossy(),
        "unlinking_source",
        &[(rel, PIECE as u64)],
    );
    fs::write(
        fixture
            .config
            .join(format!("{}.move.pending", built.hash.to_hex())),
        json,
    )?;
    let extra = format!(
        r#""incomplete_dir":{:?},"incomplete_dir_enabled":true"#,
        incomplete.to_string_lossy()
    );
    let cfg = fixture.config(&extra)?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, true)?, 1);
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    assert_eq!(entry.resume.incomplete_dir, None);
    assert_eq!(
        entry.resume.download_dir.as_deref(),
        Some(dest.to_string_lossy().as_ref())
    );
    assert!(entry.flags.local_error.is_none());
    assert!(!incomplete.join("solo/solo.bin").try_exists()?);
    Ok(())
}

#[test]
fn unmounted_move_root_sets_local_error_without_aborting_boot() -> TestResult {
    let fixture = Fixture::new("unmounted")?;
    let built = build("solo", &[("solo.bin", pattern(PIECE as usize, 7))], PIECE)?;
    built.store(&fixture)?;
    let other = build("other", &[("o.bin", pattern(PIECE as usize, 8))], PIECE)?;
    other.store(&fixture)?;
    let gone = fixture.root.join("unmounted-volume");
    let json = journal_json(
        &built.hash.to_hex(),
        &fixture.download.to_string_lossy(),
        &gone.to_string_lossy(),
        "copying",
        &[("solo/solo.bin", PIECE as u64)],
    );
    fs::write(
        fixture
            .config
            .join(format!("{}.move.pending", built.hash.to_hex())),
        json,
    )?;
    let cfg = fixture.config("")?;
    let seams = EngineSeams::default();
    let mut state = StartupState::load(&cfg, &seams)?;
    assert_eq!(state.load_torrents(&cfg, &seams, false)?, 2);
    let id = state.torrents.id_by_hash(&built.hash).ok_or("dropped")?;
    let entry = state.torrents.torrents.get(&id).ok_or("missing entry")?;
    let message = entry.flags.local_error.as_deref().ok_or("no local_error")?;
    assert!(message.contains("move root unavailable"), "{message}");
    assert_eq!(entry.torrent.state, TorrentState::Stopped);
    let sibling = state
        .torrents
        .id_by_hash(&other.hash)
        .ok_or("sibling lost")?;
    let sibling = state
        .torrents
        .torrents
        .get(&sibling)
        .ok_or("missing entry")?;
    assert!(sibling.flags.local_error.is_none());
    Ok(())
}

async fn serve_tracker(listener: TcpListener, port: u16) {
    let mut body = b"d8:intervali60e5:peers6:\x7f\x00\x00\x01".to_vec();
    body.extend(port.to_be_bytes());
    body.push(b'e');
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
    while let Ok((mut sock, _)) = listener.accept().await {
        let (mut buf, mut tmp) = (Vec::new(), [0u8; 512]);
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
            match sock.read(&mut tmp).await {
                Ok(n) if n > 0 => buf.extend(tmp.iter().take(n).copied()),
                _ => break,
            }
        }
        let _ = sock.write_all(head.as_bytes()).await;
        let _ = sock.write_all(&body).await;
    }
}

fn tracked(tracker: &str, a: &[u8], b: &[u8]) -> TestResult<Built> {
    let hashes: Vec<[u8; 20]> = [a, b]
        .concat()
        .chunks(PIECE as usize)
        .map(sha1_digest)
        .collect();
    let sizes = [
        ("first.bin", a.len() as u64),
        ("second.bin", b.len() as u64),
    ];
    let list = AnnounceList::from_tiers(&[vec![tracker.to_owned()]]);
    let bytes = makemeta(&MakemetaInput {
        name: "payload",
        files: &sizes,
        piece_size: PIECE,
        piece_hashes: &hashes,
        announce_list: Some(&list),
        ..MakemetaInput::default()
    })?;
    let meta = parse_torrent(&bytes)?;
    Ok(Built {
        hash: meta.info_hash.ok_or("missing info hash")?,
        meta,
        bytes,
        files: vec![
            ("first.bin".into(), a.to_vec()),
            ("second.bin".into(), b.to_vec()),
        ],
    })
}

#[tokio::test(flavor = "current_thread")]
async fn incomplete_dir_moves_completed_files_before_have_valid_completes() -> TestResult {
    let (first, second) = (pattern(PIECE as usize, 5), pattern(PIECE as usize, 9));
    let total = u64::from(PIECE) * 2;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let tracker = TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/announce", tracker.local_addr()?);
    let built = tracked(&url, &first, &second)?;
    let mut tasks = ReactorTasks::default();
    tasks.spawn(serve_tracker(tracker, port))?;

    let env = EnvMode::Fixed(Default::default());
    let seams = EngineSeams {
        env: env.clone(),
        ..EngineSeams::default()
    };
    let (seed, leech) = (Fixture::new("move-seed")?, Fixture::new("move-leech")?);
    built.store(&seed)?;
    built.write_payload(&seed, "")?;
    let mut seed_cfg = seed.config(&format!(r#""peer_port":{port},"utp_enabled":false"#))?;
    seed_cfg.allow_private_fetch = true;
    let seeder = Engine::start(seed_cfg, seams.clone(), acquire_config_lock(&seed.config)?).await?;
    assert_eq!(seeder.handle().load_torrents(false).await?, 1);

    let torrent_path = leech.root.join("payload.torrent");
    fs::write(&torrent_path, &built.bytes)?;
    let inc = leech.root.join("leech_inc");
    fs::create_dir(&inc)?;
    let mut cfg = leech.config(&format!(
        r#""utp_enabled":false,"incomplete_dir":{inc:?},"incomplete_dir_enabled":true,"rename_partial_files":true"#
    ))?;
    cfg.allow_private_fetch = true;
    cfg.roots = StorageRoots::new(&leech.download, Some(&inc), None, &env)?
        .with_config_dir(&leech.config)?;
    let leecher = Engine::start(cfg, seams, acquire_config_lock(&leech.config)?).await?;
    let handle = leecher.handle();
    let add = format!(
        r#"{{"filename":{torrent_path:?},"download_dir":{:?}}}"#,
        leech.download
    );
    handle
        .torrent_add(tr_codec::json::parse(add.as_bytes())?)
        .await?;
    // A torrent added mid-verify never queues `Started`; bounce it once it is running.
    for action in [TorrentAction::Stop, TorrentAction::Start] {
        tokio::time::sleep(Duration::from_millis(300)).await;
        handle.torrent_action(TorrentGetIds::All, action).await?;
    }
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["have_valid".into()],
        format: TorrentGetFormat::Object,
    };
    let mut done = false;
    for _ in 0..400 {
        let rows = handle.torrent_get(req.clone()).await?.torrents;
        if rows
            .as_array()
            .and_then(|r| r.first())
            .and_then(|r| r.get("have_valid"))
            .and_then(Value::as_u64)
            == Some(total)
        {
            done = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(done, "leecher never finished");
    let dest = leech.download.join("payload");
    assert_eq!(fs::read(dest.join("first.bin"))?, first);
    assert_eq!(fs::read(dest.join("second.bin"))?, second);
    assert!(!inc.join("payload/first.bin").exists() && !inc.join("payload").exists());
    for engine in [leecher, seeder] {
        assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    }
    Ok(())
}
