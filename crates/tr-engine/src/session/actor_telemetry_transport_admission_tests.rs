//! Transport telemetry tests: MTU probes, bans, pre-admission and handshake failures.

use super::*;

#[tokio::test]
async fn expired_mtu_probe_counts_one_failure() -> Res {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000), "mtu-loss")?;
    actor.network.utp = crate::peer::utp::utp_telemetry_tests::expired_probe()?;
    actor.drain_subsystems();
    actor.drain_subsystems();
    let t = &actor.telemetry.transport;
    assert_eq!(
        (t.utp_mtu_probes, t.utp_mtu_probe_failures, t.utp_rto_events),
        (1, 1, 0)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn protocol_error_that_bans_counts_as_banned() -> Res {
    let (mut actor, tmp) = make_actor(&ManualClock::new(200_000), "tel-ban")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (_, peer, _sock) = attach_fext_seed_peer(&mut actor, dl).await?;
    let ip = actor.network.book.get(peer).ok_or("peer")?;
    let ip = ip.connection.addr.socket_addr().ip();
    for _ in 0..2 {
        actor.strike_ip(ip, crate::session::peer_strikes::StrikeReason::Wire);
    }
    let bytes = Bytes::from_static(&[0x7f, 0xff, 0xff, 0xff]);
    actor.on_peer_batch(PeerIoEvent::Read { peer, bytes })?;
    actor.drain_subsystems();
    let got = actor.telemetry.transport.peer_disconnects_by_reason;
    let banned = got.get(DisconnectReason::Banned.index());
    assert_eq!((banned, got.iter().sum::<u64>()), (Some(&1), 1));
    shutdown_actor(&mut actor).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn pre_admission_dedup_happy_eyeballs_pex_utp_and_unavailable_torrent() -> Res {
    use crate::peer::PeerSource;
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::session::actor::actor_network::HandshakeReady;
    use crate::torrent::lifecycle::AddTorrentParams;
    use crate::torrent::{TorrentId, TorrentState};
    use tr_codec::PeerId;

    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "dedup-eyeballs")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let hash = InfoHash([0x55; 20]);
    let tid = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: None,
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: dl,
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    let entry = actor
        .inbox
        .state
        .torrents
        .torrents
        .get_mut(&tid)
        .ok_or("torrent")?;
    entry.torrent.state = TorrentState::Running;
    actor.network.manager.register_torrent(tid, None);
    actor.network.manager.set_torrent_state(tid, true, false);
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    actor.network.utp.set_enabled(true);

    // 1. PEX uTP capability = Some(false) prefers TCP instead of uTP.
    let pex_tcp_addr: SocketAddr = "198.51.100.20:6881".parse()?;
    actor.network.manager.add_candidate(
        tid,
        pex_tcp_addr,
        PeerSource::Pex,
        &actor.inbox.state.blocklist,
    )?;
    actor
        .network
        .manager
        .set_candidate_utp_capable(tid, pex_tcp_addr, false);
    actor.dial_peers();
    assert!(actor.network.dial.waiting.is_empty());
    assert!(actor.network.handshakes.has_outbound(&(hash, pex_tcp_addr)));

    // 2. Inbound uTP from the same IP while outbound handshake is pending hits PendingDialRace.
    let (cmd_tx, _cmd_rx) = command_channel();
    let (in_stream, _in_feed) = UtpStream::channel(UtpConnectionId(91), cmd_tx.clone());
    let race_addr: SocketAddr = "198.51.100.20:50000".parse()?;
    actor.on_utp_events(vec![UtpEvent::Connected {
        stream: in_stream,
        remote: race_addr,
        incoming: true,
    }])?;
    // Calling dial_tcp_with_plain while outbound handshake is pending also hits PendingDialRace.
    assert!(!actor.dial_tcp_with_plain(PeerAddr::new(race_addr)?, hash, None)?);

    // 3. Happy Eyeballs: uTP dial enters dial.waiting; after 300ms staggered TCP starts without closing uTP.
    let utp_addr: SocketAddr = "198.51.100.21:6881".parse()?;
    actor.network.manager.add_candidate(
        tid,
        utp_addr,
        PeerSource::Tracker,
        &actor.inbox.state.blocklist,
    )?;
    actor.dial_peers();
    assert_eq!(actor.network.dial.waiting.len(), 1);
    assert!(!actor.network.handshakes.has_outbound(&(hash, utp_addr)));
    tokio::time::advance(Duration::from_millis(200)).await;
    actor.dial_peers();
    assert!(!actor.network.handshakes.has_outbound(&(hash, utp_addr)));
    tokio::time::advance(Duration::from_millis(150)).await;
    actor.dial_peers();
    assert_eq!(actor.network.dial.waiting.len(), 1);
    assert!(actor.network.handshakes.has_outbound(&(hash, utp_addr)));

    // 4. UnavailableTorrent in on_handshake records PreAdmissionRejectReason::UnavailableTorrent, not StopOrShutdown.
    let (dead_stream, _dead_feed) = UtpStream::channel(UtpConnectionId(92), cmd_tx);
    let dead_peer = PeerAddr::new("198.51.100.22:6881".parse()?)?;
    let dead_tp = PeerTransport::utp(dead_stream, dead_peer, FamilyPolicy::V4Only)?;
    let ready = HandshakeReady {
        outcome: HandshakeOutcome {
            torrent: HandshakeTorrent {
                torrent: TorrentId(999),
                info_hash: InfoHash([0x99; 20]),
                peer_id: PeerId([1; 20]),
                private: false,
            },
            peer: dead_peer,
            peer_id: PeerId([2; 20]),
            flags: Default::default(),
            transport: TransportKind::Utp,
            direction: PeerDirection::Inbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Default::default(),
        },
        transport: dead_tp,
        utp: None,
    };
    actor.on_handshake(Ok(Ok(ready)))?;

    actor.drain_subsystems();
    let t = &actor.telemetry.transport;
    assert_eq!(
        t.pre_admission_rejects_by_reason
            .get(PreAdmissionRejectReason::PendingDialRace.index()),
        Some(&2)
    );
    assert_eq!(
        t.pre_admission_rejects_by_reason
            .get(PreAdmissionRejectReason::UnavailableTorrent.index()),
        Some(&1)
    );
    assert_eq!(
        t.peer_disconnects_by_reason
            .get(DisconnectReason::StopOrShutdown.index()),
        Some(&0)
    );

    shutdown_actor(&mut actor).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn on_handshake_splits_plain_and_mse_failure_telemetry() -> Res {
    use crate::peer::handshake::HandshakeError;
    use crate::session::actor::actor_peer::actor_peer_pre::{
        handshake_error_with_mode, post_tcp_dial_with_mode, pre_handshake_tcp_dial,
    };

    let clock = ManualClock::new(200_000);
    let (mut actor, _tmp) = make_actor(&clock, "hs-split-tel")?;

    // Pre-handshake TCP dial timeout does not count toward mse_failed or plain_failed.
    let pre_to = pre_handshake_tcp_dial(io::Error::from(io::ErrorKind::TimedOut).into());
    actor.on_handshake(Ok(Err(pre_to)))?;

    // Plaintext EOF after TCP connect increments plain_failed (not mse_failed).
    let plain_eof =
        post_tcp_dial_with_mode(io::Error::from(io::ErrorKind::UnexpectedEof).into(), true);
    actor.on_handshake(Ok(Err(plain_eof)))?;

    // Plaintext handshake timeout increments plain_failed_by_reason[Timeout].
    let plain_to = handshake_error_with_mode(HandshakeError::Timeout, true);
    actor.on_handshake(Ok(Err(plain_to)))?;

    // MSE protocol failure increments mse_failed and mse_failed_by_reason[Protocol].
    let mse_proto = handshake_error_with_mode(
        HandshakeError::Codec(tr_codec::CodecError::Invalid("bad mse".into())),
        false,
    );
    actor.on_handshake(Ok(Err(mse_proto)))?;

    actor.drain_subsystems();
    let t = &actor.telemetry.transport;
    assert_eq!((t.dials_tcp_ok, t.dials_tcp_timeout), (1, 1));
    assert_eq!((t.mse_failed, t.plain_failed), (1, 2));
    assert_eq!(t.mse_failed_by_reason, [0, 0, 1, 0]);
    assert_eq!(t.plain_failed_by_reason, [1, 1, 0, 0]);

    shutdown_actor(&mut actor).await;
    Ok(())
}
