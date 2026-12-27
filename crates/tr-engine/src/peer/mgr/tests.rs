//! Unit tests for `PeerManager` dial selection, BEP 40 limits, stepped backoff, and seed cooldown.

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

#[test]
fn next_dial_candidates_caps_per_ip_and_spreads_across_seeders() -> R {
    let (mut m, _, bl) = manager();
    m.local_v4 = Some(SocketAddr::from(([10, 203, 0, 4], 51413)));
    let seeders = [
        SocketAddr::from(([10, 203, 0, 2], 51413)),
        SocketAddr::from(([10, 203, 0, 3], 51413)),
    ];
    for t in 2..=10 {
        m.register_torrent(TorrentId(t), None);
        m.set_torrent_state(TorrentId(t), true, false);
    }
    for t in 1..=10 {
        for s in seeders {
            m.add_candidate(TorrentId(t), s, PeerSource::Tracker, &bl)?;
        }
    }
    let picked = m.next_dial_candidates(1000, 8, 30, &bl);
    assert_eq!(picked.len(), 8);
    for s in seeders {
        let n = picked
            .iter()
            .filter(|p| p.1.socket_addr().ip() == s.ip())
            .count();
        assert_eq!(n, 4);
    }
    Ok(())
}

#[test]
fn undo_dial_attempt_restores_deferred_candidate_without_cooldown() -> R {
    let (mut m, tor, bl) = manager();
    let addr = sock(9);
    m.add_candidate(tor, addr, PeerSource::Tracker, &bl)?;
    assert_eq!(m.next_dial_candidates(1000, 1, 30, &bl).len(), 1);
    assert!(m.next_dial_candidates(1000, 1, 30, &bl).is_empty());
    m.undo_dial_attempt(tor, addr, 999);
    let stamped = m
        .swarm(tor)
        .and_then(|s| s.candidates.get(&addr))
        .map(|c| c.last_attempt_sec);
    assert_eq!(stamped, Some(1000));
    m.undo_dial_attempt(tor, addr, 1000);
    assert_eq!(m.next_dial_candidates(1000, 1, 30, &bl).len(), 1);
    Ok(())
}

#[test]
fn torrent_limit_update_applies_to_existing_swarm() -> R {
    let (mut m, tor, bl) = manager();
    for n in 1..=50 {
        m.accept_connection(
            tor,
            sock(n),
            TransportKind::Tcp,
            PeerDirection::Outbound,
            &bl,
        )?;
        m.add_candidate(tor, sock(1000 + n), PeerSource::Tracker, &bl)?;
    }
    m.register_torrent(tor, Some(5));
    assert_eq!(m.swarm(tor).map(|s| s.peer_limit), Some(5));
    assert!(m.next_dial_candidates(1000, 10, 30, &bl).is_empty());
    let late = (sock(900), TransportKind::Tcp, PeerDirection::Inbound);
    assert!(
        m.accept_connection(tor, late.0, late.1, late.2, &bl)
            .is_err()
    );
    let idle: Vec<_> = (0..50).map(|i| (PeerConnectionId(i), 100)).collect();
    while m.evict_unproductive_peer(tor, &idle, 10).is_some() {}
    assert!(m.swarm(tor).is_some_and(|s| s.connected.len() <= 5));
    Ok(())
}

#[test]
fn session_limit_change_keeps_overrides() {
    let (mut m, tor, _) = manager();
    let other = TorrentId(2);
    m.register_torrent(tor, Some(5));
    m.register_torrent(other, Some(50));
    // The session default moves to 20: the caller re-registers with the resolved limit.
    for (id, over) in [(tor, Some(5)), (other, None)] {
        m.register_torrent(id, Some(over.unwrap_or(20)));
    }
    let limit = |m: &PeerManager, id| m.swarm(id).map(|s| s.peer_limit);
    assert_eq!((limit(&m, tor), limit(&m, other)), (Some(5), Some(20)));
    // A plain "ensure registered" call never clobbers a live limit.
    m.register_torrent(tor, None);
    assert_eq!(limit(&m, tor), Some(5));
}

#[test]
fn evict_per_torrent_never_drops_other_swarm_peer() -> R {
    let (mut m, a, bl) = manager();
    let b = TorrentId(2);
    m.register_torrent(a, Some(2));
    m.register_torrent(b, Some(2));
    let pa = m.accept_connection(a, sock(1), TransportKind::Tcp, PeerDirection::Outbound, &bl)?;
    let _pa2 = m.accept_connection(a, sock(2), TransportKind::Tcp, PeerDirection::Outbound, &bl)?;
    let pb = m.accept_connection(b, sock(3), TransportKind::Tcp, PeerDirection::Outbound, &bl)?;
    let idle = vec![(pa.id, 60_000), (pb.id, 1_000)];
    assert_eq!(m.evict_unproductive_peer(b, &idle, 30_000), None);
    assert_eq!(m.swarm(a).map(|s| s.connected.len()), Some(2));
    assert_eq!(m.evict_unproductive_peer(a, &idle, 30_000), Some(pa.id));
    assert_eq!(m.swarm(a).map(|s| s.connected.len()), Some(1));
    Ok(())
}

#[test]
fn full_swarms_never_starve_new_swarms_past_pulse_cap() -> R {
    let mut m = PeerManager::new(500, FamilyPolicy::DualStack);
    let bl = Blocklist::new(false);
    for id in 1..=70u64 {
        let tor = TorrentId(id);
        m.register_torrent(tor, Some(2));
        m.set_torrent_state(tor, true, false);
        m.accept_connection(
            tor,
            sock(1),
            TransportKind::Tcp,
            PeerDirection::Outbound,
            &bl,
        )?;
        m.accept_connection(
            tor,
            sock(2),
            TransportKind::Tcp,
            PeerDirection::Outbound,
            &bl,
        )?;
    }
    for id in 71..=75u64 {
        let tor = TorrentId(id);
        m.register_torrent(tor, Some(2));
        m.set_torrent_state(tor, true, false);
        m.add_candidate(tor, sock(3), PeerSource::Tracker, &bl)?;
    }
    let picked = m.next_dial_candidates(100, 8, 30, &bl);
    assert_eq!(picked.len(), 4);
    assert!(picked.iter().all(|(tor, _, _)| tor.0 >= 71));
    Ok(())
}

#[test]
fn accept_keeps_fail_count_and_short_session_backoff_escalates_until_useful() -> R {
    let (mut m, tor, bl) = manager();
    let addr = sock(50);
    m.add_candidate(tor, addr, PeerSource::Tracker, &bl)?;
    assert_eq!(m.candidate_utp_capable(tor, addr), None);
    m.set_candidate_utp_capable(tor, addr, true);
    assert_eq!(m.candidate_utp_capable(tor, addr), Some(true));
    // Candidate rediscovery preserves utp_capable.
    m.add_candidate(tor, addr, PeerSource::Pex, &bl)?;
    assert_eq!(m.candidate_utp_capable(tor, addr), Some(true));

    // Prior dial failure is NOT cleared on accept_connection.
    assert_eq!(m.next_dial_candidates(1000, 8, 5, &bl).len(), 1);
    m.record_dial_timeout(tor, addr, 1000);
    let c = m.accept_connection(tor, addr, TransportKind::Utp, PeerDirection::Outbound, &bl)?;
    let cand = m
        .swarm(tor)
        .and_then(|s| s.candidates.get(&addr))
        .ok_or("cand")?;
    assert_eq!(cand.fail_count, 1);
    assert!(cand.timed_out);
    assert!(m.disconnect(c.id).is_some());

    // Exponential short-session backoff steps: [10, 30, 120, 600, 1800, 3600].
    let mut now = 1000;
    for step in [10, 30, 120, 600, 1800, 3600, 3600] {
        m.record_session_end(tor, addr, 1_500, 0);
        // Rediscovery and reset_candidates retain short_session_backoff.
        m.add_candidate(tor, addr, PeerSource::Tracker, &bl)?;
        m.reset_candidates(tor);
        assert!(m.next_dial_candidates(now + step - 1, 8, 5, &bl).is_empty());
        assert_eq!(m.next_dial_candidates(now + step, 8, 5, &bl).len(), 1);
        now += step;
    }

    // Useful bytes or >=30s session resets fail_count, timed_out, and short_session_backoff.
    m.record_dial_timeout(tor, addr, now);
    m.record_session_end(tor, addr, 1_000, 1024);
    let cand = m
        .swarm(tor)
        .and_then(|s| s.candidates.get(&addr))
        .ok_or("cand")?;
    assert_eq!(cand.fail_count, 0);
    assert!(!cand.timed_out);
    assert_eq!(m.next_dial_candidates(now + 5, 8, 5, &bl).len(), 1);
    Ok(())
}

#[test]
fn blackholed_in_flight_dial_is_not_redialed_concurrently_within_handshake_window() -> R {
    let (mut m, tor, bl) = manager();
    let blackhole = sock(42);
    let healthy = sock(43);
    m.add_candidate(tor, blackhole, PeerSource::Tracker, &bl)?;
    m.add_candidate(tor, healthy, PeerSource::Tracker, &bl)?;
    let mut in_flight = std::collections::BTreeSet::new();
    let first =
        m.next_dial_candidates_excluding(1000, 8, 5, &bl, |id, a| in_flight.contains(&(id, a)));
    assert_eq!(first.len(), 2);
    in_flight.insert((tor, blackhole));
    // Every 5s inside the 30s handshake timeout window, the in-flight blackholed peer is skipped.
    for t in [1005, 1010, 1015, 1020, 1025] {
        let again =
            m.next_dial_candidates_excluding(t, 8, 5, &bl, |id, a| in_flight.contains(&(id, a)));
        assert!(again.iter().all(|(_, p, _)| p.socket_addr() != blackhole));
    }
    // After timeout #1, stepped backoff starts at 10s, then escalates 60s -> 5m -> 15m -> 60m.
    in_flight.remove(&(tor, blackhole));
    let mut t = 1030;
    for step in [10, 60, 300, 900, 3600, 3600] {
        m.record_dial_timeout(tor, blackhole, t);
        let early = m.next_dial_candidates_excluding(t + step - 1, 8, 5, &bl, |_, _| false);
        assert!(early.iter().all(|(_, p, _)| p.socket_addr() != blackhole));
        let due = m.next_dial_candidates_excluding(t + step, 8, 5, &bl, |_, _| false);
        assert!(due.iter().any(|(_, p, _)| p.socket_addr() == blackhole));
        t += step + 30;
    }
    Ok(())
}

#[test]
fn non_timeout_dial_failures_keep_fast_retry_until_repeated_then_back_off() -> R {
    let (mut m, tor, bl) = manager();
    let flaky = sock(44);
    m.add_candidate(tor, flaky, PeerSource::Tracker, &bl)?;
    assert_eq!(m.next_dial_candidates(1000, 8, 5, &bl).len(), 1);
    m.record_dial_failure(tor, flaky);
    assert_eq!(m.next_dial_candidates(1005, 8, 5, &bl).len(), 1);
    m.record_dial_failure(tor, flaky);
    assert_eq!(m.next_dial_candidates(1010, 8, 5, &bl).len(), 1);
    let mut last = 1010;
    for step in [10, 60, 300, 900, 3600, 3600] {
        m.record_dial_failure(tor, flaky);
        assert!(
            m.next_dial_candidates(last + step - 1, 8, 5, &bl)
                .is_empty()
        );
        assert_eq!(m.next_dial_candidates(last + step, 8, 5, &bl).len(), 1);
        last += step;
    }
    Ok(())
}
