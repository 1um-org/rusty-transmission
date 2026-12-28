//! Loopback and deterministic WireGuard/lossy uTP integration tests.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::{error::Error, io, time::Duration};

use bytes::Bytes;
use tokio::sync::mpsc::Receiver;
use tr_codec::{InfoHash, PeerId};
use tr_engine::net::{FamilyPolicy, udp_mux::UdpOutPacket as Out, udp_mux::UdpTx};
use tr_engine::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use tr_engine::peer::io::{PeerIo, PeerTransport};
use tr_engine::peer::utp::{Mux, UTP_IN_FLIGHT_LIMIT, UtpCommandRx, UtpEvent, UtpMux, UtpStream};
use tr_engine::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand as Cmd, PeerIoEvent,
    PeerIoEvents as Ev, PeerIoMailbox as Mb, TransportKind, peer_io_channels,
    peer_io_event_channel,
};
use tr_engine::{seams::RngMode, spawner::ReactorTasks, torrent::TorrentId};

#[path = "utp_loopback/network.rs"]
mod network;
use network::Network;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const NETWORK_TIMEOUT: Duration = Duration::from_secs(12);
const RECEIVE_WINDOW: usize = 256 * 1024;
const WG_UDP_MTU: usize = 1392; // wg0 1420 MTU minus 28 B IPv4/UDP header.

fn peer_io(
    stream: UtpStream,
    remote: SocketAddr,
    direction: PeerDirection,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(Mb, Ev)> {
    let addr = PeerAddr::new(remote)?;
    let (events, rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(events);
    let conn = PeerConnection {
        id: PeerConnectionId(stream.id().0),
        torrent: TorrentId(2),
        addr,
        transport: TransportKind::Utp,
        direction,
        source: tr_engine::peer::PeerSource::Incoming,
    };
    let outcome = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: TorrentId(2),
            info_hash: InfoHash::from_bytes([5; 20]),
            peer_id: PeerId::from_bytes([1; 20]),
            private: false,
        },
        peer: addr,
        peer_id: PeerId::from_bytes([2; 20]),
        flags: Default::default(),
        transport: TransportKind::Utp,
        direction,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Bytes::new(),
    };
    let tr = PeerTransport::utp(stream, addr, FamilyPolicy::V4Only)?;
    PeerIo::new(conn, tr, outcome, channels)?.start(tasks)?;
    Ok((mailbox, rx))
}

fn cmd(tx: &Mb, c: Cmd) -> io::Result<()> {
    tx.try_send(c).map_err(|e| io::Error::other(e.to_string()))
}

fn write(tx: &Mb, data: Bytes) -> TestResult {
    let n = data.len();
    cmd(tx, Cmd::Bandwidth { read: 0, write: n })?;
    let w = Cmd::Write {
        data,
        upload_credit: 0,
        is_piece: false,
    };
    Ok(cmd(tx, w)?)
}

fn payload(len: usize) -> Bytes {
    (0..len).map(|i| (i % 251) as u8).collect::<Vec<_>>().into()
}

type Pair = (Network, ReactorTasks<()>, Mb, Ev, Mb, Ev);

async fn start_pair(relay: bool) -> TestResult<Pair> {
    let (mut net, mut tasks) = (Network::start(relay).await?, ReactorTasks::default());
    let (c, s) = net.connect().await?;
    let (w, w_ev) = peer_io(c, net.right.address, PeerDirection::Outbound, &mut tasks)?;
    let (r, r_ev) = peer_io(s, net.left.address, PeerDirection::Inbound, &mut tasks)?;
    Ok((net, tasks, w, w_ev, r, r_ev))
}

async fn wait_rx(net: &mut Network, ev: &mut Ev, out: &mut Vec<u8>, len: usize) -> TestResult {
    net.until(|_| {
        while let Ok(e) = ev.try_recv() {
            match e {
                PeerIoEvent::Read { bytes, .. } => out.extend_from_slice(&bytes),
                PeerIoEvent::Written { .. } => {}
                PeerIoEvent::Closed { error, .. } => {
                    return Err(error.unwrap_or_else(|| io::Error::other("closed")).into());
                }
            }
        }
        Ok((out.len() == len).then_some(()))
    })
    .await
}

#[tokio::test(flavor = "current_thread")]
async fn kernel_udp_window_reopens_when_peer_io_gets_a_read_grant() -> TestResult {
    let (mut net, mut tasks, writer, _sent, reader, mut ev) = start_pair(false).await?;
    let (mut rx, data, grant) = (Vec::new(), payload(RECEIVE_WINDOW + 16_384), 4_096);
    cmd(&reader, Cmd::ReadAllowance(0))?;
    tokio::task::yield_now().await;
    write(&writer, data.clone())?;
    net.until(|n| Ok((n.left.window == Some(0)).then_some(())))
        .await?;
    assert_eq!(net.right.mux.buffered(), RECEIVE_WINDOW);
    assert!(ev.try_recv().is_err() && net.right.read_drains == 0);
    cmd(&reader, Cmd::ReadAllowance(grant))?;
    wait_rx(&mut net, &mut ev, &mut rx, grant).await?;
    net.until(|n| Ok(n.left.reopened.then_some(()))).await?;
    assert!(net.right.read_drains > 0 && rx.as_slice() == data.get(..grant).ok_or("short")?);
    cmd(&reader, Cmd::ReadAllowance(data.len() - grant))?;
    wait_rx(&mut net, &mut ev, &mut rx, data.len()).await?;
    net.until(|n| Ok((n.right.mux.buffered() == 0).then_some(())))
        .await?;
    assert_eq!(rx.as_slice(), data.as_ref());
    tasks.shutdown().await;
    net.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn relay_udp_recovers_a_missing_segment_using_a_variable_sack() -> TestResult {
    let (mut net, mut tasks, writer, _sent, reader, mut ev) = start_pair(true).await?;
    let (mut rx, warmup, data) = (Vec::new(), payload(32 * 1024), payload(96 * 1024));
    cmd(&reader, Cmd::ReadAllowance(warmup.len() + data.len()))?;
    write(&writer, warmup.clone())?;
    wait_rx(&mut net, &mut ev, &mut rx, warmup.len()).await?;
    assert_eq!(rx.as_slice(), warmup.as_ref());
    rx.clear();
    net.relay.as_mut().ok_or("missing relay")?.armed = true;
    write(&writer, data.clone())?;
    wait_rx(&mut net, &mut ev, &mut rx, data.len()).await?;
    assert_eq!(rx.as_slice(), data.as_ref());
    let relay = net.relay.as_ref().ok_or("missing relay")?;
    assert!(relay.dropped.is_some() && relay.saw_retransmission && relay.extended_sack);
    tasks.shutdown().await;
    net.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn utp_inflight_cap_is_shared_across_established_connections() -> TestResult {
    let mut net = Network::start(false).await?;
    let ((a, _), (b, _)) = (net.connect().await?, net.connect().await?);
    let half = Bytes::from(vec![0; UTP_IN_FLIGHT_LIMIT / 2]);
    assert_eq!(UTP_IN_FLIGHT_LIMIT, 12 * 1024 * 1024);
    a.try_write(half.clone())?;
    b.try_write(half)?;
    let now = net.now();
    for _ in 0..2 {
        let c = net.left.commands.try_recv()?;
        net.left.mux.handle_command(c, now).map_err(|(_, e)| e)?;
    }
    assert_eq!(net.left.mux.buffered(), UTP_IN_FLIGHT_LIMIT);
    b.try_write(Bytes::from_static(b"x"))?;
    let denied = net
        .left
        .mux
        .handle_command(net.left.commands.try_recv()?, now);
    assert!(matches!(denied, Err((_, e)) if e.kind() == io::ErrorKind::WouldBlock));
    assert_eq!(net.left.mux.buffered(), UTP_IN_FLIGHT_LIMIT);
    net.shutdown().await;
    Ok(())
}

type Wire = VecDeque<(u64, Vec<u8>)>;
type Node = (Mux, UtpCommandRx, Receiver<Out>, Wire, Option<UtpStream>);

fn step(
    n: &mut Node,
    peer_q: &mut Wire,
    (src, now, mtu, ow): (SocketAddr, u64, usize, u64),
    mtu_drops: &mut u64,
    mut keep: impl FnMut(&[u8]) -> bool,
) -> TestResult {
    if now % 50 == 0 {
        n.0.tick(now);
    }
    while let Ok(c) = n.1.try_recv() {
        n.0.handle_command(c, now).map_err(|(_, e)| e)?;
    }
    while n.3.front().is_some_and(|(t, _)| *t <= now) {
        if let Some((_, p)) = n.3.pop_front() {
            n.0.handle_packet(src, &p, now);
        }
    }
    n.0.issue_deferred_acks();
    while let Ok(p) = n.2.try_recv() {
        if p.payload.len() > mtu {
            *mtu_drops += 1;
        } else if keep(&p.payload) {
            peer_q.push_back((now + ow, p.payload));
        }
    }
    for ev in n.0.drain_events() {
        match ev {
            UtpEvent::Connected { stream, .. } => n.4 = Some(stream),
            UtpEvent::Reset(_) | UtpEvent::TimedOut(_) | UtpEvent::Closed(_) => {}
        }
    }
    Ok(())
}

/// Deterministic link metrics `[kib_s, rx_drops, mtu_probes, rto, mtu_drops]`.
/// `loss`: `None` = lossless, `Some(0)` = spaced loss, `Some(pm)` = per-mille random loss.
fn run_bench(mtu: usize, ow: u64, loss: Option<u32>) -> TestResult<[u64; 5]> {
    const PHASE: usize = 2 * 1024 * 1024;
    let total = if loss.is_some() { PHASE * 2 } else { PHASE };
    let mk = |seed| {
        let (tx, out) = UdpTx::channel();
        let (mux, cmds) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(seed));
        (mux, cmds, out, VecDeque::new(), None)
    };
    let (aa, ba) = (
        SocketAddr::from(([10, 0, 0, 1], 6001)),
        SocketAddr::from(([10, 0, 0, 2], 6002)),
    );
    let (mut a, mut b, block) = (mk(11), mk(12), Bytes::from(vec![7u8; 16_384]));
    a.0.connect(ba, 0)?;
    let (mut sent, mut got, mut target, mut jumped) = (0usize, 0usize, PHASE, false);
    let (mut now, mut active, mut rng, mut md, mut data_n) =
        (0u64, 0u64, 0x9e37_79b9_7f4a_7c15u64, 0u64, 0u64);
    for _ in 0..180_000u64 {
        (now, active) = (now + 1, active + 1);
        let mut keep = |p: &[u8]| {
            let data = p.first().is_some_and(|h| h >> 4 == 0);
            data_n += u64::from(data);
            rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            !data
                || match loss {
                    Some(0) => data_n % 120 != 40 && data_n % 120 != 78,
                    Some(pm) => (rng >> 33) % 1000 >= u64::from(pm),
                    None => true,
                }
        };
        step(&mut a, &mut b.3, (ba, now, mtu, ow), &mut md, &mut keep)?;
        step(&mut b, &mut a.3, (aa, now, mtu, ow), &mut md, |_| true)?;
        if let Some(s) = &a.4 {
            while sent < target && a.0.buffered() < 512 * 1024 && s.try_write(block.clone()).is_ok()
            {
                sent += block.len();
            }
        }
        if let Some(s) = &mut b.4 {
            let before = got;
            while let Ok(c) = s.try_recv() {
                got += c.len();
            }
            if got != before {
                s.read_drained()?;
            }
        }
        let idle = a.0.buffered() == 0 && b.0.buffered() == 0 && a.3.is_empty() && b.3.is_empty();
        if got >= target && loss.is_some() && !jumped && idle {
            now += 30 * 60 * 1000;
            a.0.tick(now);
            b.0.tick(now);
            (jumped, target) = (true, total);
        } else if got >= total {
            let mut t = a.0.take_telemetry();
            t.merge(&b.0.take_telemetry());
            let k = (total as u64 * 1000) / (1024 * active.max(1));
            return Ok([k, t.rx_drops, t.mtu_probes, t.rto, md]);
        }
    }
    Err(io::Error::other(format!("stalled at {got}/{total}")).into())
}

#[test]
fn wireguard_1392_lossy_and_loopback_benchmark() -> TestResult {
    let [k1, r1 @ ..] = run_bench(WG_UDP_MTU, 20, Some(5))?;
    let [k2, d2, p2, rto2, m2] = run_bench(WG_UDP_MTU, 25, Some(0))?;
    let [k3, r3 @ ..] = run_bench(1472, 1, None)?;
    assert!(k1 >= 700 && r1 == [0, 12, 0, 0], "wg_loss=({k1}, {r1:?})");
    assert!(
        k2 >= 310 && [d2, p2, m2] == [0, 12, 0] && rto2 <= 1,
        "wg_sp=({k2}, {d2}, {p2}, {rto2}, {m2})"
    );
    assert!(k3 >= 10_000 && r3 == [0, 6, 0, 0], "lo=({k3}, {r3:?})");
    Ok(())
}
