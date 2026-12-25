use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant as StdInstant},
};

use bytes::BytesMut;
use tr_codec::{
    bitfield::Bitfield,
    crypto::sha1_digest,
    geometry::{BlockInfo, FilePieceMap},
    resume::ResumeData,
};
use tr_engine::disk::{
    ConfinedDir,
    open_files::{LayoutCache, MAX_OPEN_FILES, OpenFileRequest, OpenFiles},
    prealloc::Preallocation,
};
use tr_engine::peer::{
    PeerConnectionId, PeerIoCommand,
    handshake::BtHandshakeFlags,
    peer_io_channels, peer_io_event_channel,
    wire::{
        PeerWire, UploadCredit, WireOptions,
        outbound::{FlushStatus, Outbound, QueueStatus},
    },
};
use tr_engine::session::init::StartupState;
use tr_engine::torrent::{
    TorrentId,
    lifecycle::TorrentLifecycle,
    queue::{QueueConfig, TorrentQueue},
    verify::{VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget},
};
use tr_engine::{
    Engine, EngineSeams, EnvMode, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

use super::{
    BUDGET, add_params,
    common::{COMPAT, Fixture, TestResult, build, pattern},
    entry, meta,
};

/// OPT-S3, OPT-S4 (engine), OPT-S5, OPT-S6, OPT-S7, OPT-S8.
#[tokio::test(flavor = "current_thread")]
async fn opt_s3_to_s8_boot_resume_queue_and_lifecycle() -> TestResult {
    let (mut e, mut blocks) = (entry(1)?, Bitfield::new(200));
    blocks.set_span(0, 10, true);
    let r = ResumeData {
        paused: Some(true),
        blocks: Some(blocks),
        dnd: vec![false; 256],
        file_priorities: vec![0; 256],
        mtimes: vec![0; 256],
        ..Default::default()
    };
    e.apply_resume_data(r.clone(), false);
    assert!(
        e.resume.dnd.is_empty()
            && e.resume.dnd.capacity() == 0
            && e.resume.file_priorities.is_empty()
            && e.resume.file_priorities.capacity() == 0
            && e.resume.mtimes.len() == 256
    );

    let mut lc = TorrentLifecycle::new(QueueConfig::default());
    let id = lc.add_with_resume(add_params(2, meta(2, 1, 16_384, 32_768)), Some(Box::new(r)))?;
    assert!(
        lc.torrents
            .get(&id)
            .is_some_and(|x| x.torrent.completed_blocks.test(0))
    );

    let mut q = TorrentQueue::new();
    q.add(TorrentId(1));
    let g1 = q.generation();
    assert!(q.is_dirty() && q.set_pos(TorrentId(1), 0).is_empty() && q.generation() == g1);
    q.add(TorrentId(2));
    q.mark_saved(g1);
    assert!(q.is_dirty());
    q.mark_saved(q.generation());
    assert!(!q.is_dirty());
    let fx = Fixture::new("opts")?;
    let mut first = None;
    for i in 0..16u8 {
        let built = build(&format!("b{i}"), &[("a.bin", pattern(16_384, i))], 16_384)?;
        built.store(&fx)?;
        if i == 0 {
            built.write_payload(&fx, "")?;
            first = Some(built);
        }
    }
    let (cfg, seams, t0) = (
        fx.config("")?,
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            ..Default::default()
        },
        StdInstant::now(),
    );
    assert_eq!(
        StartupState::load(&cfg, &seams)?.load_torrents(&cfg, &seams, true)?,
        16
    );
    assert!(t0.elapsed() < BUDGET);
    let eng = Engine::start(cfg, seams, acquire_config_lock(&fx.config)?).await?;
    let h = eng.handle();
    assert_eq!(h.load_torrents(true).await?, 16);
    let page = h
        .torrent_get(TorrentGetReq {
            ids: TorrentGetIds::All,
            fields: vec!["id".into()],
            format: TorrentGetFormat::Object,
        })
        .await?;
    assert_eq!(page.torrents.as_array().map(Vec::len), Some(16));
    h.save_state().await?;
    assert!(first.ok_or("first")?.resume_path(&fx).is_file());
    assert!(!eng.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

/// OPT-D1, OPT-D2, OPT-D3, OPT-W1: `LayoutCache`, `OpenFiles` cap+prune, `step_span`, 1-alloc upload.
#[test]
fn opt_d1_to_d3_w1_disk_layout_and_upload_frame() -> TestResult {
    let mut cache: LayoutCache<Vec<u32>> = LayoutCache::new();
    for i in 1..=300u64 {
        cache.insert(i, i, vec![i as u32; 16]);
        assert!(cache.len() <= 256);
    }
    assert_eq!(cache.len(), 256);
    let ptr = cache.lookup(300, 300).map(Vec::as_ptr);
    for _ in 0..500 {
        assert_eq!(cache.lookup(300, 300).map(Vec::as_ptr), ptr);
    }
    cache.invalidate(300);
    assert!(cache.lookup(300, 300).is_none());

    let (fx, mut open) = (
        Fixture::new("disk")?,
        OpenFiles::with_limit_and_idle(MAX_OPEN_FILES, Duration::from_millis(500)),
    );
    let root = ConfinedDir::open_root(&fx.download, COMPAT)?;
    let paths: Vec<PathBuf> = (0..2 * MAX_OPEN_FILES)
        .map(|i| PathBuf::from(format!("f{i}.bin")))
        .collect();
    for (idx, path) in paths.iter().enumerate() {
        open.get_or_open(
            1,
            idx as u32,
            OpenFileRequest {
                root: &root,
                path,
                writable: true,
                expected_len: 1,
                preallocation: Preallocation::None,
                profile: COMPAT,
            },
        )?;
        assert!(open.len() <= MAX_OPEN_FILES);
    }
    assert_eq!(open.len(), MAX_OPEN_FILES);
    std::thread::sleep(Duration::from_millis(550));
    assert_eq!(open.prune(), MAX_OPEN_FILES);
    assert!(open.is_empty());

    let data = vec![0xA5u8; 2 * VERIFY_SPAN_SIZE];
    fs::write(fx.download.join("verify.bin"), &data)?;
    let blocks = BlockInfo::new(data.len() as u64, VERIFY_SPAN_SIZE as u32)?;
    let tgt = VerifyTarget {
        torrent_id: TorrentId(9),
        verify_gen: 1,
        root,
        profile: COMPAT,
        file_paths: vec![PathBuf::from("verify.bin")],
        blocks,
        file_pieces: FilePieceMap::from_file_sizes(&blocks, &[data.len() as u64])?,
        piece_hashes: vec![sha1_digest(&vec![0xA5u8; VERIFY_SPAN_SIZE]); 2],
    };
    let (mut cursor, mut buf) = (VerifyCursor::new(), vec![0u8; VERIFY_SPAN_SIZE]);
    assert_eq!(
        cursor.step_span(&tgt, &mut open, &mut buf),
        VerifyStep::Piece(0, true, false)
    );
    assert_eq!(
        cursor.step_span(&tgt, &mut open, &mut buf),
        VerifyStep::Piece(1, true, true)
    );

    let (mut out, mut credit, mut wire) = (
        Outbound::new(PeerConnectionId(1)),
        UploadCredit::default(),
        PeerWire::new(false, BtHandshakeFlags::default(), 0),
    );
    let (ev_tx, _ev_rx) = peer_io_event_channel();
    let (mailbox, mut ch) = peer_io_channels(ev_tx);
    for i in 0..1_024u32 {
        let frame = BytesMut::zeroed(13 + 16_384).freeze();
        let fptr = frame.as_ptr();
        assert_eq!(
            out.enqueue_piece_frame(&mut credit, frame)?,
            QueueStatus::Queued
        );
        assert_eq!(
            out.flush_one(
                &mut wire,
                &mut credit,
                WireOptions::default(),
                &mailbox,
                u64::from(i)
            ),
            FlushStatus::Sent
        );
        match ch.commands.try_recv()? {
            PeerIoCommand::Write {
                data,
                upload_credit,
                is_piece: true,
            } if data.as_ptr() == fptr => {
                credit.release(PeerConnectionId(1), upload_credit);
            }
            _ => return Err("unexpected outbound command".into()),
        }
    }
    Ok(())
}
