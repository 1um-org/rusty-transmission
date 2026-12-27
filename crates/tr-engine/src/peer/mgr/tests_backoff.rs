use super::*;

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
