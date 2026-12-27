//! Unit tests for MSE handshake retries, DH pool recycling, uTP TTL, and ban IP redaction.

use std::io;

use super::*;
use crate::discovery::DiscoveryToggles;
use crate::log::LogRing;
use crate::net::{FamilyPolicy, bind::BindAddresses};
use crate::peer::handshake::HandshakeCrypto;
use crate::peer::handshake::mse::{
    MSE_CRYPTO_TTL_SEC, MseCounts, MseCryptoCache, RetryPlan, is_connect_level_engine_error,
    is_connect_level_error,
};
use crate::peer::utp::{UtpConnectionId, UtpEvent, UtpStream, command_channel};
use crate::peer::{PeerSource, TransportKind};
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::actor::actor_dial::actor_seed_cooldown::TCP_PREF_TTL_SEC;
use crate::session::actor::actor_peer::actor_peer_pre::{
    handshake_error_with_mode, is_plain_handshake_error, post_tcp_dial, post_tcp_dial_with_mode,
};
use crate::session::actor::actor_peer::pre_handshake;
use crate::session::actor::actor_verify::post::memleak_tests::{attach_fext_seed_peer, make_actor};
use crate::stats::telemetry::{HandshakeFailReason, Telemetry};
use log::LevelFilter;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::{PeerId, json::Value, wire::BT_PROTOCOL_HEADER};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn ctx(mode: EncryptionMode, seed: u64, peer_byte: u8) -> Res<(HandshakeContext, InfoHash)> {
    let (hash, prof) = (InfoHash([0x42; 20]), PrivacyProfile::UpstreamCompat);
    let mut idx = Req2Index::default();
    idx.insert_for(1, hash);
    let binds = BindAddresses::parse("127.0.0.1", "", prof)?;
    let policy = DiscoveryPolicy::new(prof, binds, DiscoveryToggles::defaults_for(prof));
    let torrents = vec![HandshakeTorrent {
        torrent: TorrentId(1),
        info_hash: hash,
        peer_id: PeerId::from_bytes([peer_byte; 20]),
        private: false,
    }];
    let catalog = TorrentCatalog {
        policy,
        torrents,
        index: Some(idx),
        utp_failed: None,
    };
    let (rng, dh, track) = (RngMode::Seeded(seed), DhPool::default(), (None, None, None));
    Ok((
        HandshakeContext {
            catalog,
            mode,
            rng,
            dh,
            feedback: None,
            track,
        },
        hash,
    ))
}

async fn tcp_pair() -> Res<(PeerTransport, TcpStream, PeerAddr)> {
    let ln = TcpListener::bind("127.0.0.1:0").await?;
    let addr = ln.local_addr()?;
    let (client, (server, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
    let peer = PeerAddr::new(addr)?;
    Ok((
        PeerTransport::tcp(client, peer, FamilyPolicy::V4Only)?,
        server,
        peer,
    ))
}

fn att(peer: PeerAddr, expected_hash: Option<InfoHash>) -> HandshakeAttempt {
    let direction = expected_hash.map_or(PeerDirection::Inbound, |_| PeerDirection::Outbound);
    HandshakeAttempt {
        peer,
        transport: TransportKind::Tcp,
        direction,
        expected_hash,
    }
}

async fn run_drop(mode: EncryptionMode, plain_ov: Option<bool>) -> Res<Option<RetryPlan>> {
    let (tp, mut srv, peer) = tcp_pair().await?;
    let (c, hash) = ctx(mode, 1, 1)?;
    let due = Instant::now() + Duration::from_secs(10);
    let req = c.run_planned(tp, att(peer, Some(hash)), None, plain_ov, due);
    let (res, _) = tokio::join!(req, async {
        let _ = srv.read_exact(&mut [0u8; 20]).await;
        let _ = srv.shutdown().await;
        let mut rest = [0u8; 256];
        while matches!(srv.read(&mut rest).await, Ok(n) if n > 0) {}
    });
    Ok(res.err().and_then(|(_, r)| r).map(|r| r.plan))
}

type Planned = Result<HandshakeReady, (EngineError, Option<HandshakeRetry>)>;
type Pair = (EncryptionMode, Option<bool>, EncryptionMode);

async fn pair_run((out_m, ov, in_m): Pair) -> Res<(Planned, Planned)> {
    let (tp, srv, peer) = tcp_pair().await?;
    let srv_peer = PeerAddr::new(srv.peer_addr()?)?;
    let srv_tp = PeerTransport::tcp(srv, srv_peer, FamilyPolicy::V4Only)?;
    let ((c_out, hash), (c_in, _)) = (ctx(out_m, 4, 1)?, ctx(in_m, 5, 2)?);
    let due = Instant::now() + Duration::from_secs(10);
    Ok(tokio::join!(
        c_out.run_planned(tp, att(peer, Some(hash)), None, ov, due),
        c_in.run_planned(srv_tp, att(srv_peer, None), None, None, due),
    ))
}

#[tokio::test(flavor = "current_thread")]
async fn plan_reconnect_retries_only_preferred_mse_to_plain() -> Res {
    use EncryptionMode::{ClearPreferred, EncryptionPreferred, EncryptionRequired};
    let plain = Some(RetryPlan::RetryPlain {
        transport: TransportKind::Tcp,
    });
    for (mode, ov, want) in [
        (EncryptionPreferred, None, plain),
        (EncryptionPreferred, Some(true), None),
        (EncryptionRequired, None, None),
        (EncryptionRequired, Some(true), None),
        (ClearPreferred, None, None),
        (ClearPreferred, Some(false), None),
    ] {
        assert_eq!(run_drop(mode, ov).await?, want);
    }
    let (r_out, r_in) = pair_run((ClearPreferred, None, EncryptionRequired)).await?;
    assert!(matches!(r_out, Err((_, None))) && r_in.is_err());
    let (r_out, r_in) = pair_run((EncryptionPreferred, Some(true), ClearPreferred)).await?;
    let (out, inc) = (r_out.map_err(|(e, _)| e)?, r_in.map_err(|(e, _)| e)?);
    assert!(matches!(out.outcome.crypto, HandshakeCrypto::Plaintext));
    assert!(matches!(inc.outcome.crypto, HandshakeCrypto::Plaintext));
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn dial_errors_are_not_mse_failures_but_handshake_errors_are() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, _tmp) = make_actor(&clock, "mse-pre")?;
    let io_err = || EngineError::from(io::Error::from(io::ErrorKind::ConnectionRefused));
    actor.on_handshake(Ok(Err(pre_handshake(io_err()))))?;
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.tel_aux.mse_counts.drain_telemetry(&mut t);
    assert_eq!(t.transport.mse_failed, 0);
    actor.on_handshake(Ok(Err(io_err())))?;
    actor.tel_aux.mse_counts.drain_telemetry(&mut t);
    assert_eq!(t.transport.mse_failed, 1);
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn rejected_retries_are_not_counted_as_fallbacks() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, _tmp) = make_actor(&clock, "retry-reject")?;
    let peer = PeerAddr::new("127.0.0.1:6881".parse()?)?;
    let plan = RetryPlan::RetryPlain {
        transport: TransportKind::Tcp,
    };
    actor.network.handshakes.push_retry(HandshakeRetry {
        hash: InfoHash::from_bytes([0x77; 20]),
        peer,
        plan,
        utp: None,
    });
    actor.drain_handshake_retries();
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.tel_aux.mse_counts.drain_telemetry(&mut t);
    assert_eq!(
        (
            t.transport.utp_to_tcp_fallbacks,
            t.transport.mse_to_plain_fallbacks
        ),
        (0, 0)
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn queued_retry_plain_is_dropped_under_encryption_required() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "retry-enc")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (_tid, pid, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
    let ln = TcpListener::bind("127.0.0.1:0").await?;
    let (target, hash) = (ln.local_addr()?, InfoHash::from_bytes([0x55; 20]));
    let peer = PeerAddr::new(target)?;
    assert!(actor.dial_tcp(peer, hash)?);
    let accept = async {
        let (mut s, mut head) = (ln.accept().await?.0, [0u8; 20]);
        s.read_exact(&mut head).await?;
        let _ = s.shutdown().await;
        let mut rest = [0u8; 256];
        while matches!(s.read(&mut rest).await, Ok(n) if n > 0) {}
        Ok::<[u8; 20], io::Error>(head)
    };
    let (hdr, done) = tokio::join!(accept, actor.network.handshakes.join_next());
    assert!(hdr? != BT_PROTOCOL_HEADER && done.is_some());
    actor
        .inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("obj")?
        .insert("encryption".into(), Value::from("required"));
    actor.drain_handshake_retries();
    assert!(!actor.network.handshakes.has_outbound(&(hash, target)));
    assert!(!actor.dial_tcp_with_plain(peer, hash, Some(true))?);
    actor.disconnect(pid);
    tokio::join!(
        actor.work.tasks.shutdown(),
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}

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
    assert_eq!(actor.network.manager.hs_aux.0.len(), 1);
    assert!(!actor.prefers_tcp(remote, 1_000));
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
    assert_eq!(actor.network.manager.hs_aux.0.len(), 0);
    assert!(actor.prefers_tcp(remote, 1_000));
    assert!(!actor.prefers_tcp(remote, 1_000 + TCP_PREF_TTL_SEC));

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
fn connect_level_errors_skip_plaintext_retry_and_cache_ttl_and_split_counters() -> Res {
    let peer = PeerAddr::new("127.0.0.1:6881".parse()?)?;
    let hash = InfoHash::from_bytes([0x88; 20]);
    let (mut ctx, _) = ctx(EncryptionMode::EncryptionPreferred, 7, 3)?;
    let attempt = att(peer, Some(hash));

    for kind in [
        io::ErrorKind::ConnectionRefused,
        io::ErrorKind::ConnectionReset,
        io::ErrorKind::ConnectionAborted,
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
        let wrapped = post_tcp_dial(handshake_error_with_mode(hs_err, false));
        assert!(is_connect_level_engine_error(&wrapped));
    }

    let eof = HandshakeError::Io(io::Error::from(io::ErrorKind::UnexpectedEof));
    assert_eq!(
        plan_reconnect(
            attempt,
            EncryptionMode::EncryptionPreferred,
            false,
            &eof,
            &mut ctx.catalog
        ),
        Some(RetryPlan::RetryPlain {
            transport: TransportKind::Tcp
        })
    );

    let mut cache = MseCryptoCache::default();
    let addr = peer.socket_addr();
    cache.record_outcome(addr, true, 1_000);
    assert_eq!(cache.prefers_plain(addr, 1_000), Some(true));
    assert_eq!(
        cache.prefers_plain(addr, 1_000 + MSE_CRYPTO_TTL_SEC - 1),
        Some(true)
    );
    assert_eq!(cache.prefers_plain(addr, 1_000 + MSE_CRYPTO_TTL_SEC), None);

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
