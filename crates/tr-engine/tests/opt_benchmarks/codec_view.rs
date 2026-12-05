use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::Path,
    time::{Duration, Instant as StdInstant},
};

use tokio::time::Instant as TokioInstant;
use tr_codec::metainfo::AnnounceList;
use tr_engine::bandwidth::{BandwidthTree, Direction, TorrentBandwidth, TorrentKey};
use tr_engine::discovery::{announcer::Announcer, blocklist::Blocklist};
use tr_engine::disk::cache::BlockPool;
use tr_engine::net::{FamilyPolicy, udp_mux::UdpTx};
use tr_engine::peer::{
    PeerSource,
    mgr::PeerManager,
    utp::{Mux, UTP_MAX_TICK, UTP_MIN_TICK},
    wire::WireOptions,
};
use tr_engine::session::{
    on_peer::{PeerBook, PeerControl},
    timers::{MAINTENANCE_INTERVAL, SessionTimers},
};
use tr_engine::torrent::{
    TorrentId, lifecycle::TorrentLifecycle, limits::SessionLimitValues, queue::QueueConfig,
    state::TorrentEntry,
};
use tr_engine::view::{
    TORRENT_GET_CHUNK_SIZE, TorrentGetMode, torrent_get_page, torrent_scalars::TorrentView,
};
use tr_engine::{RngMode, TorrentGetFormat, TorrentGetIds, TorrentGetReq};

use super::{BUDGET, add_params, common::TestResult, entry, hash, meta};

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
