#![forbid(unsafe_code)]
//! Timing-hardening regressions: bandwidth caps, alt-speed timer, DND, backpressure, stalls.

use std::error::Error;
use std::time::Duration;

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;
use tr_codec::tzif::LocalZone;
use tr_codec::wire::bt_msg::BtMsg;
use tr_engine::bandwidth::{
    AltSpeeds, BandwidthTree, Direction, GroupUpdate, Limits, PeerGrant, PeerKey, TorrentBandwidth,
    TorrentKey,
};
use tr_engine::disk::cache::{BlockPool, is_backpressure};
use tr_engine::peer::wire::outbound::{FlushStatus, Outbound};
use tr_engine::peer::wire::piece_io::{PieceIo, REQUEST_TIMEOUT};
use tr_engine::peer::wire::{PeerWire, UploadCredit, WireOptions};
use tr_engine::peer::{BlockRequest, PeerConnectionId, peer_io_channels, peer_io_event_channel};
use tr_engine::{ClockMode, EngineError, ManualClock, RngMode};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

const PERIOD_MS: u64 = 500;

fn tree(peers: u64, torrent_limits: Limits, group: bool) -> TestResult<BandwidthTree> {
    let mut tree = BandwidthTree::default();
    tree.session = Limits {
        download: Some(100_000),
        upload: Some(100_000),
    };
    if group {
        tree.update_group(
            "g",
            GroupUpdate {
                download_limit: Some(40),
                download_limited: Some(true),
                ..GroupUpdate::default()
            },
        )?;
    }
    tree.put_torrent(
        TorrentKey(1),
        TorrentBandwidth {
            group: group.then(|| "g".to_owned()),
            limits: torrent_limits,
            honors_session_limits: true,
        },
    );
    for peer in 0..peers {
        tree.set_peer_torrent(PeerKey(peer), TorrentKey(1));
    }
    Ok(tree)
}

fn total(grants: &[PeerGrant]) -> u64 {
    grants.iter().map(|grant| grant.bytes).sum()
}

#[test]
fn ten_peers_obey_session_torrent_and_group_caps() -> TestResult {
    let mut rng = RngMode::Seeded(7);
    // N=2 session cap: 100_000 B/s * 0.5 s -> sum <= 50_000, ~25_000 each.
    let mut two = tree(2, Limits::default(), false)?;
    let grants = two.grant_pulse(Direction::Download, PERIOD_MS, &mut rng);
    assert_eq!(grants.len(), 2);
    assert!(total(&grants) <= 50_000 && grants.iter().all(|g| g.bytes > 0));
    // Session cap: 100_000 B/s * 0.5 s across 10 peers.
    let mut session = tree(10, Limits::default(), false)?;
    let grants = session.grant_pulse(Direction::Download, PERIOD_MS, &mut rng);
    assert_eq!(grants.len(), 10);
    assert!(total(&grants) <= 50_000 && grants.iter().all(|g| g.bytes > 0));
    // Torrent cap tighter than session.
    let limits = Limits {
        download: Some(60_000),
        upload: None,
    };
    let mut torrent = tree(10, limits, false)?;
    let grants = torrent.grant_pulse(Direction::Download, PERIOD_MS, &mut rng);
    assert_eq!(grants.len(), 10);
    assert!(total(&grants) <= 30_000 && grants.iter().all(|g| g.bytes > 0));
    // Group cap of 40 kB/s is tighter still.
    let mut group = tree(10, limits, true)?;
    let grants = group.grant_pulse(Direction::Download, PERIOD_MS, &mut rng);
    assert_eq!(grants.len(), 10);
    assert!(total(&grants) <= 20_000 && total(&grants) > 0);
    assert!(grants.iter().all(|g| g.bytes > 0));
    Ok(())
}

#[test]
fn alt_speed_timer_toggles_on_and_off() -> TestResult {
    let manual = ManualClock::new(0);
    let clock = ClockMode::Manual(manual.clone());
    let mut alt = AltSpeeds::new(LocalZone::utc());
    alt.set_scheduler_enabled(true, &clock);
    assert!(!alt.is_active());
    manual.set_millis(10 * 3_600_000);
    let on = alt
        .check_scheduler(&clock)
        .ok_or("expected activation at 10:00")?;
    assert!(on.is_active && alt.is_active());
    assert!(alt.check_scheduler(&clock).is_none());
    manual.advance(Duration::from_secs(8 * 3_600));
    let off = alt
        .check_scheduler(&clock)
        .ok_or("expected deactivation at 18:00")?;
    assert!(!off.is_active && !alt.is_active());
    Ok(())
}

fn req(piece: u32, block: u32) -> BlockRequest {
    BlockRequest {
        piece,
        offset: block * 16_384,
        length: 16_384,
    }
}

#[test]
fn dnd_cancels_unwanted_and_keeps_wanted_deadline() -> TestResult {
    let wire = PeerWire::new(false, Default::default(), 0);
    let mut io = PieceIo::new(BlockInfo::new(4 * 32_768, 32_768)?);
    let (unwanted, wanted_req) = (req(0, 0), req(1, 0));
    assert!(io.track(&wire, unwanted, 0)?);
    assert!(io.track(&wire, wanted_req, 0)?);
    let mut wanted = Bitfield::new(4);
    wanted.set(1, true);
    assert_eq!(io.cancel_unwanted(&wanted), vec![unwanted]);
    assert!(io.is_pending(&wanted_req) && !io.is_pending(&unwanted));
    let ms = REQUEST_TIMEOUT.as_millis() as u64;
    assert_eq!(REQUEST_TIMEOUT, Duration::from_secs(25));
    assert!(io.expire(ms - 1).is_empty());
    assert_eq!(io.expire(ms), vec![wanted_req]);
    Ok(())
}

#[test]
fn pool_backpressure_throttles_without_failing() -> TestResult {
    let mut pool = BlockPool::with_limits(32_768, 16_384);
    pool.reserve_bytes(32_768)?;
    let error = pool.reserve_bytes(1).err().ok_or("expected backpressure")?;
    assert!(is_backpressure(&EngineError::from(error)));
    pool.release_bytes(16_384);
    pool.reserve_bytes(16_384)?;
    assert_eq!(pool.used_bytes(), 32_768);
    Ok(())
}

#[test]
fn outbound_stalls_only_after_thirty_seconds() -> TestResult {
    let (events, _event_rx) = peer_io_event_channel();
    let (mailbox, _channels) = peer_io_channels(events);
    let mut wire = PeerWire::new(false, Default::default(), 0);
    let mut credit = UploadCredit::default();
    let mut out = Outbound::new(PeerConnectionId(1));
    let opts = WireOptions::default();
    let mut now = 1_000;
    loop {
        out.enqueue(&wire, &mut credit, opts, BtMsg::KeepAlive)?;
        match out.flush_one(&mut wire, &mut credit, opts, &mailbox, now) {
            FlushStatus::Sent => {}
            FlushStatus::Backpressure => break,
            other => return Err(format!("unexpected flush status {other:?}").into()),
        }
    }
    assert!(!out.stalled(now));
    assert!(!out.stalled(now + 29_999));
    assert!(out.stalled(now + 30_000));
    now += 10_000;
    assert_eq!(
        out.flush_one(&mut wire, &mut credit, opts, &mailbox, now),
        FlushStatus::Backpressure
    );
    assert!(!out.stalled(now + 19_999) && out.stalled(now + 20_000));
    Ok(())
}

#[test]
fn idle_trolls_do_not_starve_honest_peers() -> TestResult {
    let mut tree = tree(205, Limits::default(), false)?;
    let mut rng = RngMode::Seeded(3);
    // Peers 0..200 are idle trolls (1 byte per 399 s): they never ask for budget.
    let grants = tree.grant_pulse(Direction::Download, PERIOD_MS, &mut rng);
    assert_eq!(grants.len(), 205);
    let honest: Vec<u64> = grants
        .iter()
        .filter(|g| g.peer.0 >= 200)
        .map(|g| g.bytes)
        .collect();
    assert_eq!(honest.len(), 5);
    assert!(
        honest.iter().all(|&b| b > 0),
        "honest peers starved by trolls"
    );
    assert!(total(&grants) <= 50_000);
    Ok(())
}
