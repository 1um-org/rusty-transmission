//! End-to-end Tier 1 transport telemetry tests: gauges, uTP inflight, dials, disconnect reasons.

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use bytes::Bytes;
use tokio::io::AsyncWriteExt as _;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::Instant;
use tr_codec::{InfoHash, json::Value};

use super::swarm_tests::attach_utp_peer as attach_utp;
use super::*;
use crate::net::FamilyPolicy;
use crate::peer::handshake::HandshakeAttempt;
use crate::peer::io::PeerTransport;
use crate::peer::utp::{
    UtpCommand, UtpConnectionId, UtpEvent, UtpStream, UtpStreamCmd, command_channel,
};
use crate::peer::wire::WireOptions;
use crate::peer::{PeerAddr, PeerDirection, PeerIoEvent, TransportKind};
use crate::seams::ManualClock;
use crate::session::actor::actor_verify::post::memleak_tests::{attach_fext_seed_peer, make_actor};
use crate::stats::telemetry::{DisconnectReason, PreAdmissionRejectReason};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

async fn shutdown_actor(actor: &mut SessionActor) {
    tokio::join!(
        actor.work.tasks.shutdown(),
        actor.network.handshakes.shutdown(),
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown(),
    );
}

#[tokio::test(flavor = "current_thread")]
async fn transport_gauges_and_utp_inflight_survive_rebind() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "tel-tr-gauge")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (tid, _p_tcp, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
    let _p_utp = attach_utp(&mut actor, tid, 2).await?;
    actor.drain_subsystems();
    let t = &actor.telemetry.transport;
    assert_eq!((t.peers_now, t.peers_tcp_now, t.peers_utp_now), (2, 1, 1));
    assert_eq!(t.peers_now, t.peers_tcp_now + t.peers_utp_now);

    let remote = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 6111);
    actor.network.utp.set_enabled(true);
    let cid = actor.network.utp.connect(remote, 1)?;
    let cmd = UtpCommand {
        conn_id: cid,
        command: UtpStreamCmd::Write(Bytes::from(vec![0x55; 3000])),
    };
    assert!(actor.network.utp.handle_command(cmd, 2).is_ok());
    let json = actor.telemetry_json(&RpcTelemetrySnapshot::default());
    assert!(json.contains("\"utp_buffered_bytes_now\":3000"));
    assert!(json.contains("\"utp_buffered_bytes_peak\":3000"));
    assert!(json.contains("\"peers_tcp_now\":1"));
    assert!(json.contains("\"peers_utp_now\":1"));

    let mut raw = actor.inbox.config.raw_settings.clone();
    raw.as_object_mut()
        .ok_or("obj")?
        .insert("peer_port".into(), Value::from(0u64));
    actor.rebind_network(raw).await?;
    let t = &actor.telemetry.transport;
    assert_eq!(
        (t.utp_buffered_bytes_now, t.utp_buffered_bytes_peak),
        (0, 3000)
    );
    assert_eq!((t.peers_now, t.peers_tcp_now, t.peers_utp_now), (0, 0, 0));
    assert_eq!(
        t.peer_disconnects_by_reason
            .get(DisconnectReason::StopOrShutdown.index()),
        Some(&2)
    );
    shutdown_actor(&mut actor).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn tcp_and_utp_dial_outcomes_never_conflate_mse_or_double_count() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "tel-dials")?;
    // The hash must be a known torrent, or outbound handshakes fail before any I/O.
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (_tid, pid, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
    actor.disconnect(pid);
    let hash = InfoHash::from_bytes([0x55; 20]);
    let peer = PeerAddr::new(SocketAddr::from(([127, 0, 0, 1], 51413)))?;
    let attempt = HandshakeAttempt {
        peer,
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        expected_hash: Some(hash),
    };

    let tcp_stats = |a: &mut SessionActor| {
        a.drain_subsystems();
        let t = &a.telemetry.transport;
        (
            t.dials_tcp_ok,
            t.dials_tcp_err,
            t.dials_tcp_timeout,
            t.mse_failed,
            t.plain_failed,
        )
    };
    let secs = |n| Instant::now() + Duration::from_secs(n);

    // 1. TCP dial connect timeout -> dials_tcp_timeout == 1, mse_failed == 0 (fires before +50ms outer slack).
    assert!(actor.schedule_handshake(attempt, secs(5), None, None, std::future::pending())?);
    tokio::time::advance(Duration::from_millis(5_001)).await;
    let res = actor.network.handshakes.join_next().await.ok_or("join")?;
    actor.on_handshake(res)?;
    assert_eq!(tcp_stats(&mut actor), (0, 0, 1, 0, 0));

    // 2. TCP dial connect error -> dials_tcp_err == 1, mse_failed == 0.
    let refused = std::future::ready(Err(io::Error::from(io::ErrorKind::ConnectionRefused).into()));
    assert!(actor.schedule_handshake(attempt, secs(5), None, None, refused)?);
    let res = actor.network.handshakes.join_next().await.ok_or("join")?;
    actor.on_handshake(res)?;
    assert_eq!(tcp_stats(&mut actor), (0, 1, 1, 0, 0));

    // 3. TCP connect OK then EOF on plain -> dials_tcp_ok == 1, plain_failed == 1; inbound MSE -> mse_failed == 1.
    let ln = TcpListener::bind("127.0.0.1:0").await?;
    let addr = ln.local_addr()?;
    let live = PeerAddr::new(addr)?;
    let (cli, (mut srv, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
    srv.shutdown().await?;
    let tp = PeerTransport::tcp(cli, live, FamilyPolicy::V4Only)?;
    let live_att = HandshakeAttempt {
        peer: live,
        ..attempt
    };
    assert!(actor.schedule_handshake(
        live_att,
        secs(5),
        None,
        Some(true),
        std::future::ready(Ok(tp))
    )?);
    let res = actor.network.handshakes.join_next().await.ok_or("join")?;
    actor.on_handshake(res)?;
    assert_eq!(tcp_stats(&mut actor), (1, 1, 1, 0, 1));
    let (cli, (mut srv, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
    srv.shutdown().await?;
    let in_tp = PeerTransport::tcp(cli, live, FamilyPolicy::V4Only)?;
    let in_att = HandshakeAttempt {
        direction: PeerDirection::Inbound,
        expected_hash: None,
        ..live_att
    };
    assert!(actor.schedule_handshake(
        in_att,
        secs(5),
        None,
        None,
        std::future::ready(Ok(in_tp))
    )?);
    let res = actor.network.handshakes.join_next().await.ok_or("join")?;
    actor.on_handshake(res)?;
    assert_eq!(tcp_stats(&mut actor), (1, 1, 1, 1, 1));

    // 3b. TCP connect OK then silent stall until expires -> inner post_tcp_dial fires before outer slack.
    let (cli, (_stall_srv, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
    let stall_tp = PeerTransport::tcp(cli, live, FamilyPolicy::V4Only)?;
    assert!(actor.schedule_handshake(
        live_att,
        secs(5),
        None,
        Some(true),
        std::future::ready(Ok(stall_tp))
    )?);
    tokio::time::advance(Duration::from_millis(5_001)).await;
    let res = actor.network.handshakes.join_next().await.ok_or("join")?;
    actor.on_handshake(res)?;
    assert_eq!(tcp_stats(&mut actor), (2, 1, 1, 1, 2));
    assert_eq!(actor.telemetry.transport.mse_failed_by_reason, [1, 0, 0, 0]);
    assert_eq!(
        actor.telemetry.transport.plain_failed_by_reason,
        [1, 1, 0, 0]
    );

    // 4. uTP dial outcomes: timeout, reset before connect, connect OK + later reset, inbound.
    let raw = &mut actor.inbox.config.raw_settings;
    raw.as_object_mut()
        .ok_or("obj")?
        .insert("tcp_enabled".into(), Value::from(false));
    let (u_to, u_err, u_ok, u_in) = (
        UtpConnectionId(1),
        UtpConnectionId(2),
        UtpConnectionId(3),
        UtpConnectionId(4),
    );
    for id in [u_to, u_err, u_ok] {
        actor.network.dial.waiting.insert(id, (hash, peer, false));
    }
    let (cmd_tx, _cmd_rx) = command_channel();
    let (s_ok, _f1) = UtpStream::channel(u_ok, cmd_tx.clone());
    let (s_in, _f2) = UtpStream::channel(u_in, cmd_tx);
    let remote = peer.socket_addr();
    actor.on_utp_events(vec![
        UtpEvent::TimedOut(u_to),
        UtpEvent::Reset(u_err),
        UtpEvent::Connected {
            stream: s_ok,
            remote,
            incoming: false,
        },
        UtpEvent::Reset(u_ok),
        UtpEvent::Connected {
            stream: s_in,
            remote,
            incoming: true,
        },
    ])?;
    actor.drain_subsystems();
    let t = &actor.telemetry.transport;
    assert_eq!(
        (t.dials_utp_ok, t.dials_utp_err, t.dials_utp_timeout),
        (1, 1, 1)
    );
    assert_eq!(
        t.pre_admission_rejects_by_reason
            .get(PreAdmissionRejectReason::PendingDialRace.index()),
        Some(&1)
    );
    shutdown_actor(&mut actor).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn all_eight_disconnect_reasons_count_once_without_cascade_double_counting() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "tel-disc8")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (tid, p_eof, _s1) = attach_fext_seed_peer(&mut actor, dl).await?;
    let p_io = attach_utp(&mut actor, tid, 10).await?;
    let p_proto = attach_utp(&mut actor, tid, 11).await?;
    let p_idle = attach_utp(&mut actor, tid, 12).await?;
    let p_ban = attach_utp(&mut actor, tid, 13).await?;
    let p_limit = attach_utp(&mut actor, tid, 14).await?;
    let p_stop = attach_utp(&mut actor, tid, 15).await?;
    let p_dup = attach_utp(&mut actor, tid, 16).await?;

    actor.on_peer_batch(PeerIoEvent::Closed {
        peer: p_eof,
        error: None,
    })?;
    let io_cid = actor.network.utp_ids.get(&p_io).copied().ok_or("utp id")?;
    actor.on_peer_batch(PeerIoEvent::Closed {
        peer: p_io,
        error: Some(io::Error::from(io::ErrorKind::ConnectionReset)),
    })?;
    actor.on_utp_events(vec![UtpEvent::Reset(io_cid)])?;
    actor.on_peer_batch(PeerIoEvent::Read {
        peer: p_proto,
        bytes: Bytes::from_static(&[0x7f, 0xff, 0xff, 0xff]),
    })?;
    let future_ms = 500_000;
    for p in [p_ban, p_limit, p_stop, p_dup] {
        actor.network.book.stamp_connected(p, future_ms);
    }
    actor.tick_peers(WireOptions::default(), future_ms);
    assert!(actor.network.book.get(p_idle).is_none());
    for _ in 0..5 {
        actor.strike_peer(p_ban, crate::session::peer_strikes::StrikeReason::Wire);
    }
    actor.disconnect_with(p_ban, DisconnectReason::ProtocolError);
    actor.disconnect_with(p_limit, DisconnectReason::ChokeOrLimit);
    assert!(attach_utp(&mut actor, tid, 15).await.is_err());
    actor.disconnect_with(p_dup, DisconnectReason::Duplicate);
    actor.disconnect_with(p_stop, DisconnectReason::StopOrShutdown);

    actor.drain_subsystems();
    assert_eq!(actor.telemetry.transport.peer_disconnects_by_reason, [1; 8]);
    assert_eq!(
        actor
            .telemetry
            .transport
            .pre_admission_rejects_by_reason
            .get(PreAdmissionRejectReason::DuplicateIp.index()),
        Some(&1)
    );
    shutdown_actor(&mut actor).await;
    Ok(())
}

#[path = "actor_telemetry_transport_admission_tests.rs"]
mod admission;
