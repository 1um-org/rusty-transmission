#![forbid(unsafe_code)]

#[path = "hardening_chaos/common.rs"]
mod common;

use std::{
    fs,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    time::{Duration, Instant as StdInstant},
};

use bytes::{Bytes, BytesMut};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::{Instant as TokioInstant, sleep, timeout},
};
use tr_codec::{
    InfoHash, PeerId,
    bitfield::Bitfield,
    crypto::{Rc4, sha1_digest},
    geometry::{BlockInfo, FilePieceMap},
    metainfo::{AnnounceList, TorrentFile, TorrentMetainfo},
    resume::ResumeData,
};
use tr_engine::bandwidth::{BandwidthTree, Direction, TorrentBandwidth, TorrentKey};
use tr_engine::discovery::{announcer::Announcer, blocklist::Blocklist};
use tr_engine::disk::{
    ConfinedDir,
    cache::BlockPool,
    open_files::{LayoutCache, MAX_OPEN_FILES, OpenFileRequest, OpenFiles},
    prealloc::Preallocation,
};
use tr_engine::net::{
    FamilyPolicy, IpFamily,
    bind::{BindAddresses, SocketOptions},
    udp_mux::{DualUdpSockets, UdpMux, UdpTx},
};
use tr_engine::peer::handshake::{
    BtHandshakeFlags, HandshakeCiphers, HandshakeCrypto, HandshakeOutcome, HandshakeTorrent,
};
use tr_engine::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand, PeerIoEvent,
    PeerIoEvents, PeerIoMailbox, PeerSource,
    io::{PeerIo, PeerTransport},
    mgr::PeerManager,
    peer_io_channels, peer_io_event_channel,
    utp::{Mux, UTP_MAX_TICK, UTP_MIN_TICK, UtpCommandRx, UtpEvent, UtpMux as _, UtpStream},
    wire::{
        PeerWire, UploadCredit, WireOptions,
        outbound::{FlushStatus, Outbound, QueueStatus},
    },
};
use tr_engine::session::{
    init::StartupState,
    on_peer::{PeerBook, PeerControl},
    timers::{MAINTENANCE_INTERVAL, SessionTimers},
};
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::{
    Torrent, TorrentId,
    lifecycle::{AddTorrentParams, TorrentLifecycle},
    limits::SessionLimitValues,
    queue::{QueueConfig, TorrentQueue},
    state::TorrentEntry,
    verify::{VERIFY_SPAN_SIZE, VerifyCursor, VerifyStep, VerifyTarget},
};
use tr_engine::view::{
    TORRENT_GET_CHUNK_SIZE, TorrentGetMode, torrent_get_page, torrent_scalars::TorrentView,
};
use tr_engine::{
    Engine, EngineError, EngineSeams, EnvMode, PrivacyProfile, RngMode, TorrentGetFormat,
    TorrentGetIds, TorrentGetReq, UdpMode, acquire_config_lock,
};

use common::{COMPAT, Fixture, TestResult, build, pattern};

const BUDGET: Duration = Duration::from_secs(10);

fn hash(n: u32) -> InfoHash {
    let mut b = [0u8; 20];
    if let Some(h) = b.get_mut(..4) {
        h.copy_from_slice(&n.to_be_bytes());
    }
    InfoHash::from_bytes(b)
}

fn meta(n: u32, files: usize, piece_size: u32, total_size: u64) -> TorrentMetainfo {
    let f = (0..files)
        .map(|i| TorrentFile {
            path: format!("f{i}.bin"),
            length: total_size / files as u64,
            begin_piece: 0,
            end_piece: 0,
        })
        .collect();
    TorrentMetainfo {
        info_hash: Some(hash(n)),
        name: format!("t-{n}"),
        piece_size,
        total_size,
        files: f,
        ..Default::default()
    }
}

fn entry(n: u32) -> TestResult<TorrentEntry> {
    Ok(TorrentEntry::new(
        Torrent::from_metainfo(TorrentId(u64::from(n) + 1), meta(n, 2, 16_384, 3_276_800))?,
        "/dl".into(),
        None,
        1,
    ))
}

fn add_params(n: u32, m: TorrentMetainfo) -> AddTorrentParams<'static> {
    AddTorrentParams {
        info_hash: hash(n),
        metainfo: Some(m),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(true),
        download_dir: "/dl".into(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(false),
    }
}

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
    for i in 0..16u8 {
        let built = build(&format!("b{i}"), &[("a.bin", pattern(16_384, i))], 16_384)?;
        built.store(&fx)?;
        if i == 0 {
            built.write_payload(&fx, "")?;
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
    assert!(!eng.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

/// OPT-T1, OPT-T2, OPT-T3, OPT-T4, OPT-T5, OPT-T6: idle <=3Hz wakeups & zero-alloc fast paths.
#[test]
fn opt_t1_to_t6_timers_and_idle_fast_paths() -> TestResult {
    let start = TokioInstant::now();
    let (tx, _rx) = UdpTx::channel();
    let (mut mux, _cmds) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(7));
    let (mut timers, mut now, mut wakeups) = (SessionTimers::new(start, &mut mux)?, start, 0usize);
    while timers.deadline() <= start + Duration::from_secs(10) {
        now = timers.deadline();
        assert!(now - start >= MAINTENANCE_INTERVAL * u32::try_from(wakeups + 1)?);
        let _ = timers.advance(now, &mut mux)?;
        wakeups += 1;
    }
    assert!(wakeups <= 30, "idle 10s wakeups exceeded 3 Hz: {wakeups}");
    mux.set_enabled(true);
    mux.connect("127.0.0.1:9999".parse()?, 10_000)?;
    timers.sync_utp(now, &mut mux)?;
    assert!((UTP_MIN_TICK..=UTP_MAX_TICK).contains(&(timers.deadline() - now)));
    timers.advance(now + UTP_MAX_TICK, &mut mux)?;
    timers.advance(now + Duration::from_secs(35), &mut mux)?;
    assert!(
        mux.connection_count() == 0
            && timers.deadline() - (now + Duration::from_secs(35)) > UTP_MAX_TICK
    );

    let mut lc = TorrentLifecycle::new(QueueConfig::default());
    for n in 0..1_000u32 {
        let _ = lc.add(add_params(n, meta(n, 1, 16_384, 16_384)))?;
    }
    let t2 = StdInstant::now();
    for _ in 0..50 {
        let p = lc.promote_queued(2);
        assert!(p.is_empty() && p.capacity() == 0);
    }
    assert!(t2.elapsed() < BUDGET);

    let (mut mgr, bl) = (
        PeerManager::new(200, FamilyPolicy::V4Only),
        Blocklist::new(false),
    );
    for n in 0..500u64 {
        let tid = TorrentId(n + 1);
        mgr.register_torrent(tid, Some(50));
        if n < 2 {
            mgr.set_torrent_state(tid, true, false);
            mgr.add_candidate(
                tid,
                SocketAddr::new(IpAddr::V4(Ipv4Addr::new(198, 51, 100, n as u8 + 1)), 6881),
                PeerSource::Tracker,
                &bl,
            )?;
        }
    }
    assert_eq!(
        (
            mgr.next_dial_candidates(10, 0, 60, &bl).capacity(),
            mgr.next_dial_candidates(10, 4, 60, &bl).len()
        ),
        (0, 2)
    );

    let (mut book, mut bw, mut pool) = (
        PeerBook::default(),
        BandwidthTree::default(),
        BlockPool::new(),
    );
    assert!(book.active_torrents().next().is_none());
    let mut ctrl = PeerControl {
        manager: &mut mgr,
        bandwidth: &mut bw,
        pool: &mut pool,
    };
    book.broadcast_pex(
        &mut ctrl,
        &lc.torrents,
        WireOptions {
            dht_enabled: false,
            pex_enabled: true,
        },
        0,
    );
    for n in 0..1_000u64 {
        bw.put_torrent(TorrentKey(n + 1), TorrentBandwidth::default());
    }
    let (mut rng, t6) = (RngMode::Seeded(7), StdInstant::now());
    for _ in 0..1_000 {
        let g = bw.grant_pulse(Direction::Upload, 100, &mut rng);
        assert!(g.is_empty() && g.capacity() == 0);
    }
    assert!(t6.elapsed() < BUDGET);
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
        OpenFiles::with_limit_and_idle(MAX_OPEN_FILES, Duration::from_millis(20)),
    );
    let root = ConfinedDir::open_root(&fx.download, COMPAT)?;
    let paths: Vec<PathBuf> = (0..64)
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
        assert!(open.len() <= MAX_OPEN_FILES && open.len() <= 75);
    }
    std::thread::sleep(Duration::from_millis(40));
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
        assert!(
            matches!(ch.commands.try_recv()?, PeerIoCommand::Write { data, is_piece: true, .. } if data.as_ptr() == fptr)
        );
    }
    Ok(())
}

fn spawn_peer(
    id: u64,
    addr: PeerAddr,
    direction: PeerDirection,
    tr: PeerTransport,
    crypto: HandshakeCrypto,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(PeerIoMailbox, PeerIoEvents)> {
    let conn = PeerConnection {
        id: PeerConnectionId(id),
        torrent: TorrentId(1),
        addr,
        transport: tr.kind(),
        direction,
    };
    let outcome = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: TorrentId(1),
            info_hash: hash(1),
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer: addr,
        peer_id: PeerId([2; 20]),
        flags: BtHandshakeFlags::default(),
        transport: tr.kind(),
        direction,
        crypto,
        buffered: Bytes::new(),
    };
    let (ev_tx, ev_rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(ev_tx);
    PeerIo::new(conn, tr, outcome, channels)?.start(tasks)?;
    Ok((mailbox, ev_rx))
}

fn send_payload(w: &PeerIoMailbox, r: &PeerIoMailbox, payload: &Bytes) -> TestResult {
    r.try_send(PeerIoCommand::ReadAllowance(payload.len()))?;
    w.try_send(PeerIoCommand::Bandwidth {
        read: 0,
        write: payload.len(),
    })?;
    w.try_send(PeerIoCommand::Write {
        data: payload.clone(),
        upload_credit: 0,
        is_piece: false,
    })?;
    Ok(())
}

struct Cap(mpsc::Sender<(SocketAddr, Vec<u8>)>);
impl UdpMux for Cap {
    fn dht_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn tracker_packet(&mut self, _: SocketAddr, _: &[u8]) {}
    fn utp_packet(&mut self, src: SocketAddr, pkt: &[u8]) -> bool {
        self.0.try_send((src, pkt.to_vec())).is_ok()
    }
    fn issue_deferred_acks(&mut self) {}
}

fn bind_udp(
    seed: u64,
    tasks: &mut ReactorTasks<Result<(), EngineError>>,
) -> TestResult<(
    SocketAddr,
    Mux,
    UtpCommandRx,
    mpsc::Receiver<(SocketAddr, Vec<u8>)>,
)> {
    let s = DualUdpSockets::bind(
        BindAddresses::parse("127.0.0.1", "", PrivacyProfile::VpnStrict)?,
        0,
        SocketOptions::default(),
        UdpMode::Kernel,
    )?;
    let (addr, (tx, rx)) = (
        s.local_addr(IpFamily::V4)?.ok_or("no v4")?,
        mpsc::channel(256),
    );
    let (mux, cmds) = Mux::new(
        s.start(Cap(tx), tasks)?,
        FamilyPolicy::V4Only,
        RngMode::Seeded(seed),
    );
    Ok((addr, mux, cmds, rx))
}

fn step_mux(
    m: &mut Mux,
    c: &mut UtpCommandRx,
    r: &mut mpsc::Receiver<(SocketAddr, Vec<u8>)>,
    ms: u64,
) -> TestResult {
    while let Ok(cmd) = c.try_recv() {
        m.handle_command(cmd, ms).map_err(|(_, e)| e)?;
    }
    while let Ok((src, pkt)) = r.try_recv() {
        m.handle_packet(src, &pkt, ms);
    }
    m.issue_deferred_acks();
    m.tick(ms);
    Ok(())
}

/// OPT-W2, OPT-W3, OPT-W4, OPT-W5: encrypted TCP RX, public UDP/uTP loopback, and <=128B slack guard.
#[tokio::test(flavor = "current_thread")]
async fn opt_w2_to_w5_encrypted_tcp_and_udp_utp_loopback() -> TestResult {
    let mut tasks = ReactorTasks::default();
    let payload: Bytes = (0..65_536usize)
        .map(|i| (i % 251) as u8)
        .collect::<Vec<_>>()
        .into();
    assert_eq!(
        payload.slice_ref(payload.get(64..).ok_or("s")?).as_ptr(),
        payload.get(64..).ok_or("s")?.as_ptr()
    );
    assert_ne!(
        Bytes::copy_from_slice(payload.get(256..).ok_or("s")?).as_ptr(),
        payload.get(256..).ok_or("s")?.as_ptr()
    );

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let (cli_r, acc_r) = tokio::join!(
        TcpStream::connect(listener.local_addr()?),
        listener.accept()
    );
    let (cli, (srv, srv_peer)) = (cli_r?, acc_r?);
    let (ca, sa) = (PeerAddr::new(cli.peer_addr()?)?, PeerAddr::new(srv_peer)?);
    let rc4 = || -> TestResult<HandshakeCrypto> {
        Ok(HandshakeCrypto::Rc4(Box::new(HandshakeCiphers {
            read: Rc4::new_mse(b"k")?,
            write: Rc4::new_mse(b"k")?,
        })))
    };
    let (w_mb, _) = spawn_peer(
        1,
        ca,
        PeerDirection::Outbound,
        PeerTransport::tcp(cli, ca, FamilyPolicy::V4Only)?,
        rc4()?,
        &mut tasks,
    )?;
    let (r_mb, mut r_ev) = spawn_peer(
        2,
        sa,
        PeerDirection::Inbound,
        PeerTransport::tcp(srv, sa, FamilyPolicy::V4Only)?,
        rc4()?,
        &mut tasks,
    )?;
    send_payload(&w_mb, &r_mb, &payload)?;
    let mut got = Vec::with_capacity(payload.len());
    timeout(BUDGET, async {
        while got.len() < payload.len() {
            if let Some(PeerIoEvent::Read { bytes, .. }) = r_ev.recv().await {
                got.extend_from_slice(&bytes);
            }
        }
    })
    .await?;
    assert_eq!(got, payload.as_ref());
    let _ = (
        w_mb.try_send(PeerIoCommand::Close),
        r_mb.try_send(PeerIoCommand::Close),
    );

    let mut sock_tasks = ReactorTasks::default();
    let ((la, mut lm, mut lc, mut lr), (ra, mut rm, mut rc, mut rr)) =
        (bind_udp(1, &mut sock_tasks)?, bind_udp(2, &mut sock_tasks)?);
    lm.connect(ra, 1)?;
    let (mut ls, mut rs, start): (Option<UtpStream>, Option<UtpStream>, _) =
        (None, None, TokioInstant::now());
    let ms_since = || u64::try_from(start.elapsed().as_millis()).map_or(1, |m| m + 10);
    timeout(BUDGET, async {
        while ls.is_none() || rs.is_none() {
            let ms = ms_since();
            step_mux(&mut lm, &mut lc, &mut lr, ms)?;
            step_mux(&mut rm, &mut rc, &mut rr, ms)?;
            for ev in lm.drain_events() {
                if let UtpEvent::Connected { stream, .. } = ev {
                    ls = Some(stream);
                }
            }
            for ev in rm.drain_events() {
                if let UtpEvent::Connected { stream, .. } = ev {
                    rs = Some(stream);
                }
            }
            sleep(Duration::from_millis(2)).await;
        }
        TestResult::Ok(())
    })
    .await??;
    let (lpa, rpa) = (PeerAddr::new(ra)?, PeerAddr::new(la)?);
    let (uw, _) = spawn_peer(
        3,
        lpa,
        PeerDirection::Outbound,
        PeerTransport::utp(ls.ok_or("l")?, lpa, FamilyPolicy::V4Only)?,
        HandshakeCrypto::Plaintext,
        &mut tasks,
    )?;
    let (ur, mut uev) = spawn_peer(
        4,
        rpa,
        PeerDirection::Inbound,
        PeerTransport::utp(rs.ok_or("r")?, rpa, FamilyPolicy::V4Only)?,
        HandshakeCrypto::Plaintext,
        &mut tasks,
    )?;
    send_payload(&uw, &ur, &payload)?;
    let mut ugot = Vec::with_capacity(payload.len());
    timeout(BUDGET, async {
        while ugot.len() < payload.len() {
            let ms = ms_since();
            let _ = (
                step_mux(&mut lm, &mut lc, &mut lr, ms),
                step_mux(&mut rm, &mut rc, &mut rr, ms),
            );
            while let Ok(PeerIoEvent::Read { bytes, .. }) = uev.try_recv() {
                ugot.extend_from_slice(&bytes);
            }
            sleep(Duration::from_millis(2)).await;
        }
    })
    .await?;
    assert_eq!(ugot, payload.as_ref());
    tasks.shutdown().await;
    sock_tasks.shutdown().await;
    Ok(())
}

/// OPT-R1, OPT-R3, OPT-R4: chunked view projection, `!need_pieces` progress, and range `Announcer::tracker_stats`.
#[test]
fn opt_r1_r3_r4_view_and_tracker_budgets() -> TestResult {
    let mut entries: Vec<TorrentEntry> = (0..500u32).map(entry).collect::<Result<_, _>>()?;
    for e in &mut entries {
        e.torrent.completed_blocks.set_span(0, 50, true);
    }
    let queue = QueueConfig::default();
    let views: Vec<TorrentView<'_>> = entries
        .iter()
        .map(|e| TorrentView {
            entry: e,
            queue: &queue,
            limit_defaults: SessionLimitValues::default(),
            torrent_dir: Path::new("/t"),
            metrics: Default::default(),
        })
        .collect();
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        format: TorrentGetFormat::Table,
        fields: vec![
            "id".into(),
            "left_until_done".into(),
            "percent_done".into(),
            "have_valid".into(),
        ],
    };
    let t0 = StdInstant::now();
    let p0 = torrent_get_page(
        &req,
        TorrentGetMode::Chunk {
            offset: 0,
            expected_revision: None,
        },
        1,
        1_000,
        &views,
        &[],
    )?;
    let p1 = torrent_get_page(
        &req,
        TorrentGetMode::Chunk {
            offset: TORRENT_GET_CHUNK_SIZE,
            expected_revision: Some(1),
        },
        1,
        1_000,
        &views,
        &[],
    )?;
    assert!(
        (p0.rows.len(), p1.rows.len(), p0.has_more)
            == (TORRENT_GET_CHUNK_SIZE, TORRENT_GET_CHUNK_SIZE, true)
            && !p0.fields.is_empty()
            && p1.fields.is_empty()
            && torrent_get_page(&req, TorrentGetMode::SyncSnapshot, 1, 1_000, &views, &[])?
                .rows
                .len()
                == 500
            && t0.elapsed() < BUDGET
    );
    let (mut ann, tiers) = (
        Announcer::new(false),
        AnnounceList::from_tiers(&[
            vec!["http://10.0.0.1:6969/announce".into()],
            vec!["http://10.0.0.2:6969/announce".into()],
        ]),
    );
    for n in 0..1_000u32 {
        ann.register(hash(n), &tiers, 1_000);
    }
    let r3 = StdInstant::now();
    for n in 0..1_000u32 {
        assert_eq!(ann.tracker_stats(hash(n)).len(), 2);
        let _ = (
            ann.tracker_error(hash(n)),
            ann.manual_announce_time(hash(n)),
        );
    }
    assert!(r3.elapsed() < BUDGET);
    Ok(())
}
