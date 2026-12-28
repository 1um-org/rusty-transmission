//! uTP failure cleanup and connect-level error classification.

use super::*;

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn utp_failed_dh_pool_recycle_outbound_index_skip_and_ban_redaction() -> Res {
    let clock = ManualClock::new(1_000_000);
    let (mut actor, tmp) = make_actor(&clock, "utp-dh-redact")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (tid, pid0, _srv0) = attach_fext_seed_peer(&mut actor, dl).await?;
    actor.disconnect(pid0);
    let hash = InfoHash::from_bytes([0x55; 20]);
    actor.network.mse_index.insert_for(tid.0, hash);
    let out_ctx = actor.handshake_context_for(PeerDirection::Outbound)?;
    let in_ctx = actor.handshake_context_for(PeerDirection::Inbound)?;
    assert!(!out_ctx.has_obfuscated_index() && in_ctx.has_obfuscated_index());

    // Two uTP handshake timeouts recycle the unconsumed 768-bit DH keypair and track utp_failed.
    let (tp_ok, srv_ok, rpeer) = tcp_pair().await?;
    let remote = rpeer.socket_addr();
    let (cmd_tx, _cmd_rx) = command_channel();
    for n in 1..=2u64 {
        let cid = UtpConnectionId(n);
        actor.network.dial.waiting.insert(cid, (hash, rpeer, false));
        let (stream, _feed) = UtpStream::channel(cid, cmd_tx.clone());
        actor.on_utp_events(vec![UtpEvent::Connected {
            stream,
            remote,
            incoming: false,
        }])?;
        tokio::time::advance(Duration::from_secs(31)).await;
        let res = actor.network.handshakes.join_next().await.ok_or("join")?;
        let _ = actor.network.handshakes.take_retries();
        let _ = actor.on_handshake(res);
    }
    assert_eq!(actor.network.manager.hs_aux.dh_pool.len(), 1);
    let now = 1_000; // `ManualClock` takes milliseconds.
    assert!(actor.prefers_tcp(remote, now));
    let srv_p = PeerAddr::new(srv_ok.peer_addr()?)?;
    let due = Instant::now() + Duration::from_secs(5);
    let srv_tp = PeerTransport::tcp(srv_ok, srv_p, FamilyPolicy::V4Only)?;
    let c_out = actor.handshake_context_for(PeerDirection::Outbound)?;
    let mut c_in = actor.handshake_context_for(PeerDirection::Inbound)?;
    c_in.feedback = None;
    if let Some(t) = c_in.catalog.torrents.first_mut() {
        t.peer_id = PeerId::from_bytes([9; 20]);
    }
    tokio::time::resume();
    let f_out = c_out.run_planned(tp_ok, att(rpeer, Some(hash)), None, None, due);
    let f_in = c_in.run_planned(srv_tp, att(srv_p, None), None, None, due);
    let (r_out, r_in) = tokio::join!(f_out, f_in);
    let _ = (r_out.map_err(|(e, _)| e)?, r_in.map_err(|(e, _)| e)?);
    actor.drain_handshake_feedback();
    assert_eq!(actor.network.manager.hs_aux.dh_pool.len(), 0);
    assert!(actor.prefers_tcp(remote, now));
    assert!(!actor.prefers_tcp(remote, now + TCP_PREF_TTL_SEC));

    // File-selection DND epoch bump clears seed cooldown on `tid`.
    let (mgr, bl) = (&mut actor.network.manager, &actor.inbox.state.blocklist);
    mgr.set_torrent_state(tid, true, true);
    mgr.add_candidate(tid, remote, PeerSource::Tracker, bl)?;
    mgr.note_redundant_seed(tid, remote, PeerDirection::Outbound, 1_000);
    assert!(mgr.next_dial_candidates(1_010, 8, 5, bl).is_empty());
    let tor = &mut actor.inbox.state.torrents.torrents;
    tor.get_mut(&tid).ok_or("t")?.flags.bump_dnd();
    actor.sync_peer_dnd(tid);
    let (mgr, bl) = (&mut actor.network.manager, &actor.inbox.state.blocklist);
    assert_eq!(mgr.next_dial_candidates(1_010, 8, 5, bl).len(), 1);

    // Sentinel banned peer IPs are redacted at Info/Warn/Error operational log levels.
    let ring = LogRing::default();
    ring.set_queue_enabled(true);
    ring.set_level(LevelFilter::Info);
    let (v4, v6) = ("198.51.100.217".parse()?, "2001:db8::bad:beef".parse()?);
    SessionActor::log_peer_banned(&ring, v4);
    SessionActor::log_peer_banned(&ring, v6);
    (0..5).for_each(|_| actor.strike_ip(v4, crate::session::peer_strikes::StrikeReason::Wire));
    let msgs: Vec<_> = ring.drain().into_iter().map(|e| e.message).collect();
    assert_eq!(msgs, ["Peer address [redacted] is temporarily banned"; 2]);
    assert!(
        msgs.iter()
            .all(|m| !m.contains("198.51.100.217") && !m.contains("2001:db8"))
    );
    tokio::join!(
        actor.work.tasks.shutdown(),
        actor.network.handshakes.shutdown(),
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}

#[test]
fn connect_level_errors_skip_plaintext_retry_and_split_counters() -> Res {
    let peer = PeerAddr::new("127.0.0.1:6881".parse()?)?;
    let hash = InfoHash::from_bytes([0x88; 20]);
    let (mut ctx, _) = ctx(EncryptionMode::EncryptionPreferred, 7, 3)?;
    let attempt = att(peer, Some(hash));

    for kind in [
        io::ErrorKind::ConnectionRefused,
        io::ErrorKind::NotConnected,
        io::ErrorKind::AddrNotAvailable,
        io::ErrorKind::NetworkUnreachable,
        io::ErrorKind::HostUnreachable,
        io::ErrorKind::TimedOut,
    ] {
        let hs_err = HandshakeError::Io(io::Error::from(kind));
        assert!(is_connect_level_error(&hs_err));
        assert_eq!(
            plan_reconnect(
                attempt,
                EncryptionMode::EncryptionPreferred,
                false,
                &hs_err,
                &mut ctx.catalog
            ),
            None
        );
    }

    let eof = HandshakeError::Io(io::Error::from(io::ErrorKind::UnexpectedEof));
    let reset = HandshakeError::Io(io::Error::from(io::ErrorKind::ConnectionReset));
    for err in [&eof, &reset] {
        assert_eq!(
            plan_reconnect(
                attempt,
                EncryptionMode::EncryptionPreferred,
                false,
                err,
                &mut ctx.catalog
            ),
            Some(RetryPlan::RetryPlain {
                transport: TransportKind::Tcp
            })
        );
    }

    let plain_eof = post_tcp_dial(handshake_error_with_mode(eof, true));
    let mse_codec = post_tcp_dial(handshake_error_with_mode(
        HandshakeError::Codec(tr_codec::CodecError::Invalid("bad vc".into())),
        false,
    ));
    let plain_to = post_tcp_dial_with_mode(
        EngineError::from(io::Error::from(io::ErrorKind::TimedOut)),
        true,
    );
    assert!(is_plain_handshake_error(&plain_eof));
    assert!(!is_plain_handshake_error(&mse_codec));
    assert!(is_plain_handshake_error(&plain_to));
    assert_eq!(
        MseCounts::classify_error(&plain_eof),
        HandshakeFailReason::Eof
    );
    assert_eq!(
        MseCounts::classify_error(&mse_codec),
        HandshakeFailReason::Protocol
    );
    assert_eq!(
        MseCounts::classify_error(&plain_to),
        HandshakeFailReason::Timeout
    );

    let mut counts = MseCounts::default();
    for err in [&plain_eof, &mse_codec, &plain_to] {
        counts.record_handshake_failure(
            is_plain_handshake_error(err),
            MseCounts::classify_error(err),
        );
    }
    let mut telemetry = Telemetry::default();
    counts.drain_telemetry(&mut telemetry);
    assert_eq!(telemetry.transport.mse_failed, 1);
    assert_eq!(telemetry.transport.plain_failed, 2);
    assert_eq!(telemetry.transport.mse_failed_by_reason, [0, 0, 1, 0]);
    assert_eq!(telemetry.transport.plain_failed_by_reason, [1, 1, 0, 0]);
    Ok(())
}
