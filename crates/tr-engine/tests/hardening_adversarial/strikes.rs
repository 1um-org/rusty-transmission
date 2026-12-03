use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use tr_engine::discovery::blocklist::Blocklist;
use tr_engine::net::FamilyPolicy;
use tr_engine::peer::mgr::{PeerManager, StrikeMap};
use tr_engine::peer::{PeerDirection, PeerSource, TransportKind};
use tr_engine::torrent::TorrentId;

use super::TestResult;

const TROLLS: u32 = 950;
const HEALTHY: u32 = 50;
const STRIKES: u8 = 5;
/// Mirrors the engine's private per-swarm strike-map bound.
const STRIKE_MAP_CAP: usize = 1024;

fn addr(base: u32, n: u32) -> SocketAddr {
    let [a, b, c, d] = base.saturating_add(n).to_be_bytes();
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(a, b, c, d)), 6881)
}

fn healthy(n: u32) -> SocketAddr {
    addr(0x0a00_0000, n)
}

fn troll(n: u32) -> SocketAddr {
    addr(0x0a10_0000, n)
}

fn manager() -> (PeerManager, TorrentId, Blocklist) {
    let mut mgr = PeerManager::new(2_000, FamilyPolicy::V4Only);
    let tor = TorrentId(1);
    mgr.register_torrent(tor, Some(50));
    mgr.set_torrent_state(tor, true, false);
    (mgr, tor, Blocklist::new(false))
}

#[test]
fn strike_map_bans_at_threshold_and_stays_bounded() {
    let mut map = StrikeMap::default();
    let ip = troll(1).ip();
    for _ in 1..STRIKES {
        assert!(!map.strike(ip));
    }
    assert!(!map.is_banned(ip));
    assert!(map.strike(ip));
    assert!(map.is_banned(ip));
    for n in 0..u32::try_from(STRIKE_MAP_CAP).unwrap_or(0) * 2 {
        map.strike(troll(10_000 + n).ip());
        assert!(map.len() <= STRIKE_MAP_CAP);
    }
    // Banned entries are never the eviction victim.
    assert!(map.is_banned(ip));
}

#[test]
fn nine_hundred_fifty_trolls_are_banned_and_evicted_while_healthy_survive() -> TestResult {
    let (mut mgr, tor, bl) = manager();
    // Cap is three candidates per peer slot: 150. Mix 50 healthy with 100 trolls.
    for n in 0..HEALTHY {
        assert!(mgr.add_candidate(tor, healthy(n), PeerSource::Tracker, &bl)?);
    }
    for n in 0..100 {
        assert!(mgr.add_candidate(tor, troll(n), PeerSource::Pex, &bl)?);
        mgr.record_dial_failure(tor, troll(n));
    }
    for n in 0..TROLLS {
        let mut banned = false;
        for _ in 0..STRIKES {
            banned = mgr.strike_peer(tor, troll(n).ip())?;
        }
        assert!(banned, "troll {n} must be banned after {STRIKES} strikes");
    }
    let swarm = mgr.swarm(tor).ok_or("missing swarm")?;
    assert!(swarm.strikes.len() <= STRIKE_MAP_CAP);
    for n in 0..TROLLS {
        assert!(swarm.strikes.is_banned(troll(n).ip()));
    }
    for n in 0..HEALTHY {
        assert!(!swarm.strikes.is_banned(healthy(n).ip()));
    }
    let flagged = swarm.candidates.values().filter(|c| c.banned).count();
    assert_eq!(flagged, 100);

    // Fresh healthy candidates displace banned ones first, never the healthy originals.
    for n in 1_000..1_100 {
        assert!(mgr.add_candidate(tor, healthy(n), PeerSource::Dht, &bl)?);
    }
    let swarm = mgr.swarm(tor).ok_or("missing swarm")?;
    assert!(swarm.candidates.values().all(|c| !c.banned));
    for n in 0..HEALTHY {
        assert!(swarm.candidates.contains_key(&healthy(n)));
    }
    assert_eq!(swarm.candidates.len(), 150);
    // Banned IPs are refused outright, as candidates and as connections.
    assert!(!mgr.add_candidate(tor, troll(3), PeerSource::Pex, &bl)?);
    let refused = mgr.accept_connection(
        tor,
        troll(3),
        TransportKind::Tcp,
        PeerDirection::Inbound,
        &bl,
    );
    assert!(refused.is_err());
    let accepted = mgr.accept_connection(
        tor,
        healthy(1),
        TransportKind::Tcp,
        PeerDirection::Inbound,
        &bl,
    )?;
    assert_eq!(mgr.total_connected(), 1);
    assert!(mgr.disconnect(accepted.id).is_some());
    assert_eq!(mgr.total_connected(), 0);
    Ok(())
}

#[test]
fn failed_candidates_are_evicted_before_healthy_ones() -> TestResult {
    let (mut mgr, tor, bl) = manager();
    mgr.local_v4 = Some(SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(10, 0, 0, 200)),
        6881,
    ));
    for n in 0..150 {
        mgr.add_candidate(tor, healthy(n), PeerSource::Tracker, &bl)?;
    }
    for n in 0..100 {
        for _ in 0..3 {
            mgr.record_dial_failure(tor, healthy(n));
        }
    }
    for n in 2_000..2_400 {
        mgr.add_candidate(tor, healthy(n), PeerSource::Dht, &bl)?;
    }
    let swarm = mgr.swarm(tor).ok_or("missing swarm")?;
    assert!(swarm.candidates.len() <= 150);
    let failed_left = (0..100).any(|n| swarm.candidates.contains_key(&healthy(n)));
    let healthy_all = (100..150).all(|n| swarm.candidates.contains_key(&healthy(n)));
    assert!(
        !failed_left || healthy_all,
        "healthy peer evicted before failed one"
    );
    Ok(())
}
