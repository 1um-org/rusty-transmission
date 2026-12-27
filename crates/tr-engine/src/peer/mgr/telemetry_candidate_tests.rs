use super::*;

#[test]
fn candidates_report_new_vs_known_and_blocklist_hits() -> Res {
    let (mut m, tor) = (PeerManager::new(10, FamilyPolicy::default()), TorrentId(1));
    m.register_torrent(tor, None);
    m.set_torrent_state(tor, true, false);
    let mut bl = Blocklist::new(true);
    bl.reload(b"bad:10.9.0.0-10.9.255.255\n")?;
    let known = sock(0, 1);
    assert!(matches!(
        m.add_candidate(tor, known, PeerSource::Pex, &bl),
        Ok(true)
    ));
    assert!(matches!(
        m.add_candidate(tor, known, PeerSource::Lpd, &bl),
        Ok(false)
    ));
    let troll = sock(0, 2);
    for _ in 0..crate::peer::mgr::counts::MAX_STRIKES {
        m.strike_peer(tor, troll.ip())?;
    }
    assert!(matches!(
        m.add_candidate(tor, troll, PeerSource::Pex, &bl),
        Ok(false)
    ));
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    assert_eq!(t.discovery.blocklist_hits, 0);
    assert!(
        m.add_candidate(tor, sock(9, 5), PeerSource::Pex, &bl)
            .is_err()
    );
    assert!(
        m.accept_connection(
            tor,
            sock(9, 6),
            TransportKind::Tcp,
            PeerDirection::Inbound,
            &bl
        )
        .is_err()
    );
    m.drain_telemetry(&mut t);
    assert_eq!(t.discovery.blocklist_hits, 2);
    assert_eq!(
        reject_count(&t, PreAdmissionRejectReason::BannedOrBlocked),
        1
    );
    assert_eq!(reason_count(&t, DisconnectReason::Banned), 0);
    Ok(())
}

#[test]
fn review_single_seed() -> Res {
    let mut m = PeerManager::new(200, FamilyPolicy::default());
    let (tor, bl, remote) = (TorrentId(1), Blocklist::new(false), sock(1, 1));
    m.register_torrent(tor, Some(50));
    m.set_torrent_state(tor, true, true);
    m.add_candidate(tor, remote, PeerSource::Tracker, &bl)?;
    let mut attempts = Vec::new();
    for t in 1..=3600 {
        if t % 300 == 0 {
            let _ = m.add_candidate(tor, remote, PeerSource::Tracker, &bl)?;
        }
        if !m.next_dial_candidates(t, 8, 5, &bl).is_empty() {
            attempts.push(t);
            let dir = PeerDirection::Outbound;
            let c = m.accept_connection(tor, remote, TransportKind::Utp, dir, &bl)?;
            let _ = m.disconnect(c.id);
            m.telemetry_mut()
                .record_disconnect(DisconnectReason::ChokeOrLimit);
            m.note_redundant_seed(tor, remote, dir, t);
        }
    }
    assert_eq!(attempts.len(), 3, "attempts={attempts:?}");
    let c_in = m.accept_connection(tor, remote, TransportKind::Tcp, PeerDirection::Inbound, &bl)?;
    let _ = m.disconnect(c_in.id);
    m.add_candidate(tor, sock(1, 2), PeerSource::Tracker, &bl)?;
    assert_eq!(m.next_dial_candidates(3601, 8, 5, &bl).len(), 1);
    m.set_torrent_state(tor, true, false);
    assert_eq!(m.next_dial_candidates(3607, 8, 5, &bl).len(), 2);
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    let x = &t.transport;
    assert_eq!(
        (x.disconnects_redundant_seed, x.retries_after_redundant_seed),
        (3, 2)
    );
    assert_eq!((x.accepts_inbound, x.accepts_outbound), (1, 3));
    assert_eq!(reason_count(&t, DisconnectReason::ChokeOrLimit), 3);
    Ok(())
}

#[test]
fn redial_reasons_and_session_duration_buckets_track_and_undo() -> Res {
    let mut m = PeerManager::new(200, FamilyPolicy::default());
    let (tor, bl, a1, a2) = (TorrentId(1), Blocklist::new(false), sock(2, 1), sock(2, 2));
    m.register_torrent(tor, Some(50));
    m.set_torrent_state(tor, true, false);
    m.add_candidate(tor, a1, PeerSource::Tracker, &bl)?;
    m.add_candidate(tor, a2, PeerSource::Tracker, &bl)?;

    // First dial: Fresh for both, undo a2.
    let picked = m.next_dial_candidates(1000, 8, 5, &bl);
    assert_eq!(picked.len(), 2);
    m.undo_dial_attempt(tor, a2, 1000);
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    assert_eq!(t.transport.peer_redials_by_reason, [1, 0, 0, 0]);

    // a1 ends with short zero-payload session -> ShortSessionBackoff on next dial.
    m.record_session_end(tor, a1, 2_000, 0);
    assert_eq!(m.next_dial_candidates(1010, 8, 5, &bl).len(), 2);
    m.drain_telemetry(&mut t);
    // a2 was undone so Fresh (+1), a1 had ShortSessionBackoff (+1).
    assert_eq!(t.transport.peer_redials_by_reason, [2, 1, 0, 0]);
    assert_eq!(
        t.transport.peer_session_duration_ms_buckets,
        [1, 0, 0, 0, 0, 0]
    );

    // a2 times out -> DialRetry on next dial.
    m.record_dial_timeout(tor, a2, 1015);
    let picked2 = m.next_dial_candidates(1025, 8, 5, &bl);
    assert!(picked2.iter().any(|(_, p, _)| p.socket_addr() == a2));
    m.drain_telemetry(&mut t);
    assert_eq!(
        t.transport
            .peer_redials_by_reason
            .get(RedialReason::DialRetry.index())
            .copied()
            .unwrap_or(0),
        1
    );
    Ok(())
}
