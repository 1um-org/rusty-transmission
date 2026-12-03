use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use super::*;
use crate::torrent::TorrentId;

type R = Result<(), Box<dyn std::error::Error>>;

fn sock(n: u32) -> SocketAddr {
    let [a, b, c, d] = (0x0a00_0000u32.saturating_add(n)).to_be_bytes();
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(a, b, c, d)), 6881)
}

fn manager() -> (PeerManager, TorrentId, Blocklist) {
    let mut m = PeerManager::new(200, FamilyPolicy::default());
    let tor = TorrentId(1);
    m.register_torrent(tor, None);
    m.set_torrent_state(tor, true, false);
    (m, tor, Blocklist::new(false))
}

#[test]
fn zero_budget_returns_immediately() -> R {
    let (mut m, tor, bl) = manager();
    for n in 1..=100 {
        m.add_candidate(tor, sock(n), PeerSource::Tracker, &bl)?;
    }
    assert!(m.next_dial_candidates(1000, 0, 30, &bl).is_empty());
    m.global_limit = 0;
    assert!(m.next_dial_candidates(1000, 10, 30, &bl).is_empty());
    Ok(())
}

#[test]
fn dial_cursor_rotates_and_backwards_clock_is_safe() -> R {
    let (mut m, tor, bl) = manager();
    for n in 1..=100 {
        m.add_candidate(tor, sock(n), PeerSource::Tracker, &bl)?;
    }
    let first = m.next_dial_candidates(1000, 3, 30, &bl);
    assert_eq!(first.len(), 3);
    // clock jumped back an hour: no panic, attempted peers are not redialed
    let second = m.next_dial_candidates(-2600, 3, 30, &bl);
    assert!(
        second
            .iter()
            .all(|p| first.iter().all(|f| f.1.socket_addr() != p.1.socket_addr()))
    );
    Ok(())
}

#[test]
fn troll_strikes_ban_and_evict_banned_first() -> R {
    let (mut m, tor, bl) = manager();
    let cap = DEFAULT_TORRENT_PEER_LIMIT * 3;
    for n in 1..=u32::try_from(cap)? {
        m.add_candidate(tor, sock(n), PeerSource::Pex, &bl)?;
    }
    let troll = sock(7);
    for _ in 0..counts::MAX_STRIKES {
        m.strike_peer(tor, troll.ip())?;
    }
    for n in 1000..1950 {
        m.strike_peer(tor, sock(n).ip())?;
    }
    let swarm = m.swarm(tor).ok_or("swarm")?;
    assert!(swarm.strikes.len() <= counts::STRIKE_MAP_CAP);
    assert!(swarm.candidates.get(&troll).is_some_and(|c| c.banned));
    assert!(m.add_candidate(tor, sock(5000), PeerSource::Dht, &bl)?);
    let swarm = m.swarm(tor).ok_or("swarm")?;
    assert!(!swarm.candidates.contains_key(&troll));
    assert_eq!(swarm.candidates.len(), cap);
    assert!(!m.add_candidate(tor, troll, PeerSource::Dht, &bl)?);
    Ok(())
}

#[test]
fn source_counts_are_14_bytes() {
    assert_eq!(std::mem::size_of::<PeerSourceCounts>(), 14);
    let mut counts = PeerSourceCounts::default();
    counts.record(PeerSource::Dht);
    counts.record(PeerSource::Dht);
    assert_eq!(counts.count(PeerSource::Dht), 2);
    assert_eq!(counts.values().count(), 2);
}
