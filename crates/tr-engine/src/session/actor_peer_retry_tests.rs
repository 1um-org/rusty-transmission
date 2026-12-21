//! Unit tests for MSE handshake retries, seed-to-seed cooldown, and session DH/uTP state.

use super::*;
use crate::discovery::DiscoveryToggles;
use crate::net::{FamilyPolicy, bind::BindAddresses};
use crate::peer::{TransportKind, handshake::HandshakeCrypto};
use crate::seams::PrivacyProfile;
use crate::session::actor::actor_peer::pre_handshake;
use tokio::io::AsyncReadExt as _;
use tokio::net::{TcpListener, TcpStream};
use tr_codec::PeerId;

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn ctx(mode: EncryptionMode, seed: u64, peer_byte: u8) -> Res<(HandshakeContext, InfoHash)> {
    let (hash, prof) = (InfoHash([0x42; 20]), PrivacyProfile::UpstreamCompat);
    let mut index = Req2Index::default();
    index.insert_for(1, hash);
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
        index,
    };
    let rng = RngMode::Seeded(seed);
    Ok((HandshakeContext { catalog, mode, rng }, hash))
}

async fn tcp_pair() -> Res<(PeerTransport, TcpStream, PeerAddr)> {
    let ln = TcpListener::bind("127.0.0.1:0").await?;
    let addr = ln.local_addr()?;
    let (client, (server, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
    let peer = PeerAddr::new(addr)?;
    let tp = PeerTransport::tcp(client, peer, FamilyPolicy::V4Only)?;
    Ok((tp, server, peer))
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
    let due = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
    let req = c.run_planned(tp, att(peer, Some(hash)), None, plain_ov, due);
    let (res, _) = tokio::join!(req, async {
        let _ = srv.read_exact(&mut [0u8; 20]).await;
        drop(srv);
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
    let due = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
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
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    let clock = crate::seams::ManualClock::new(200_000);
    let (mut actor, _tmp) = make_actor(&clock, "mse-pre")?;
    let io_err = || EngineError::from(std::io::Error::from(std::io::ErrorKind::ConnectionRefused));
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
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::listeners::HandshakeRetry;
    let clock = crate::seams::ManualClock::new(200_000);
    let (mut actor, _tmp) = make_actor(&clock, "retry-reject")?;
    let peer = PeerAddr::new("127.0.0.1:6881".parse()?)?;
    let plan = RetryPlan::RetryPlain {
        transport: TransportKind::Tcp,
    };
    // The torrent is unknown, so the redial is refused before it starts.
    let retry = HandshakeRetry {
        hash: InfoHash::from_bytes([0x77; 20]),
        peer,
        plan,
        utp: None,
    };
    actor.network.handshakes.push_retry(retry);
    actor.drain_handshake_retries();
    let mut t = crate::stats::telemetry::Telemetry::default();
    actor.tel_aux.mse_counts.drain_telemetry(&mut t);
    let x = &t.transport;
    assert_eq!((x.utp_to_tcp_fallbacks, x.mse_to_plain_fallbacks), (0, 0));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn review_single_seed_actor_cooldown() -> Res {
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::utp::{UtpConnectionId, UtpStream, command_channel};
    use crate::peer::{PeerIoEvent, PeerSource};
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use tr_codec::wire::{bt_msg::BtMsg, handshake_frame::BtHandshakeFlags};

    let clock = crate::seams::ManualClock::new(1_000);
    let (mut actor, tmp) = make_actor(&clock, "single-seed")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (tid, pid0, _srv0) = attach_fext_seed_peer(&mut actor, dl).await?;
    actor.disconnect(pid0);
    let hash = InfoHash::from_bytes([0x55; 20]);
    let remote: std::net::SocketAddr = "10.1.0.1:6881".parse()?;
    let remote_peer = PeerAddr::new(remote)?;
    actor.network.manager.set_torrent_state(tid, true, true);
    actor.network.manager.add_candidate(
        tid,
        remote,
        PeerSource::Tracker,
        &actor.inbox.state.blocklist,
    )?;
    let mut have_all = Vec::new();
    tr_codec::wire::bt_msg::encode(&BtMsg::FextHaveAll, &mut have_all)?;
    let have_all = bytes::Bytes::from(have_all);
    let (cmd_tx, _cmd_rx) = command_channel();
    let mut attempts = Vec::new();
    for t in 1..=3600i64 {
        clock.set_millis(t * 1000);
        if !actor.next_dial_candidates(t).is_empty() {
            attempts.push(t);
            let (stream, _frames) = UtpStream::channel(UtpConnectionId(t as u32), cmd_tx.clone());
            let tp = PeerTransport::utp(stream, remote_peer, FamilyPolicy::V4Only)?;
            let hs = HandshakeOutcome {
                torrent: HandshakeTorrent {
                    torrent: tid,
                    info_hash: hash,
                    peer_id: PeerId([1; 20]),
                    private: false,
                },
                peer: remote_peer,
                peer_id: PeerId([2; 20]),
                flags: BtHandshakeFlags {
                    fext: true,
                    ..Default::default()
                },
                transport: TransportKind::Utp,
                direction: PeerDirection::Outbound,
                crypto: HandshakeCrypto::Plaintext,
                buffered: bytes::Bytes::new(),
            };
            let pid = {
                let (st, net) = (&mut actor.inbox.state, &mut actor.network);
                let entry = st.torrents.torrents.get(&tid).ok_or("torrent")?;
                let mut ctrl = PeerControl {
                    manager: &mut net.manager,
                    bandwidth: &mut st.bandwidth,
                    pool: &mut st.blocks,
                };
                let tasks = (&mut net.tasks, net.peer_tx.clone());
                net.book
                    .attach(&mut ctrl, entry, hs, tp, &st.blocklist, tasks)?
            };
            actor.network.peers_by_id.insert(pid, tid);
            actor.on_peer_batch(PeerIoEvent::Read {
                peer: pid,
                bytes: have_all.clone(),
            })?;
            actor.tick_peers_now();
        }
    }
    tokio::join!(
        actor.work.tasks.shutdown(),
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown(),
    );
    assert!(
        attempts.len() <= 5,
        "expected seed cooldown (<=5 dials/hr), got {}",
        attempts.len()
    );
    Ok(())
}
