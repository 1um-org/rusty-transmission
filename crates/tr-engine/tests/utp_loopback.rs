//! Loopback and deterministic WireGuard/lossy uTP integration tests.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::error::Error;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use bytes::Bytes;
use tr_codec::{InfoHash, PeerId};
use tr_engine::net::FamilyPolicy;
use tr_engine::net::udp_mux::UdpTx;
use tr_engine::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use tr_engine::peer::io::{PeerIo, PeerTransport};
use tr_engine::peer::utp::{
    Mux, UTP_IN_FLIGHT_LIMIT, UtpCommand, UtpCommandRx, UtpEvent, UtpMux, UtpStream, UtpTelemetry,
};
use tr_engine::peer::{
    PeerAddr, PeerConnection, PeerConnectionId, PeerDirection, PeerIoCommand, PeerIoEvent,
    PeerIoEvents, PeerIoMailbox, TransportKind, peer_io_channels, peer_io_event_channel,
};
use tr_engine::seams::RngMode;
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::TorrentId;

#[path = "utp_loopback/network.rs"]
mod network;

use network::Network;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
const NETWORK_TIMEOUT: Duration = Duration::from_secs(12);
const RECEIVE_WINDOW: usize = 256 * 1024;

fn peer_io(
    stream: UtpStream,
    remote: SocketAddr,
    direction: PeerDirection,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(PeerIoMailbox, PeerIoEvents)> {
    let addr = PeerAddr::new(remote)?;
    let torrent = HandshakeTorrent {
        torrent: TorrentId(2),
        info_hash: InfoHash::from_bytes([5; 20]),
        peer_id: PeerId::from_bytes([1; 20]),
        private: false,
    };
    let outcome = HandshakeOutcome {
        torrent,
        peer: addr,
        peer_id: PeerId::from_bytes([2; 20]),
        flags: Default::default(),
        transport: TransportKind::Utp,
        direction,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Bytes::new(),
    };
    let connection = PeerConnection {
        id: PeerConnectionId(stream.id().0),
        torrent: torrent.torrent,
        addr,
        transport: TransportKind::Utp,
        direction,
    };
    let transport = PeerTransport::utp(stream, addr, FamilyPolicy::V4Only)?;
    let (events, rx) = peer_io_event_channel();
    let (mailbox, channels) = peer_io_channels(events);
    PeerIo::new(connection, transport, outcome, channels)?.start(tasks)?;
    Ok((mailbox, rx))
}

fn command(mailbox: &PeerIoMailbox, cmd: PeerIoCommand) -> io::Result<()> {
    mailbox
        .try_send(cmd)
        .map_err(|error| io::Error::other(error.to_string()))
}

fn write(mailbox: &PeerIoMailbox, bytes: Bytes) -> TestResult {
    command(
        mailbox,
        PeerIoCommand::Bandwidth {
            read: 0,
            write: bytes.len(),
        },
    )?;
    command(
        mailbox,
        PeerIoCommand::Write {
            data: bytes,
            upload_credit: 0,
            is_piece: false,
        },
    )?;
    Ok(())
}

fn consume(events: &mut PeerIoEvents, output: &mut Vec<u8>) -> TestResult {
    while let Ok(event) = events.try_recv() {
        match event {
            PeerIoEvent::Read { bytes, .. } => output.extend_from_slice(&bytes),
            PeerIoEvent::Closed { error, .. } => {
                return Err(error
                    .unwrap_or_else(|| io::Error::other("uTP peer closed early"))
                    .into());
            }
            _ => {}
        }
    }
    Ok(())
}

fn payload(len: usize) -> Bytes {
    (0..len)
        .map(|offset| (offset % 251) as u8)
        .collect::<Vec<_>>()
        .into()
}

async fn connect_peers(
    network: &mut Network,
    tasks: &mut ReactorTasks<()>,
) -> TestResult<(PeerIoMailbox, PeerIoMailbox, PeerIoEvents)> {
    let (client, server) = network.connect().await?;
    let (writer, _sent) = peer_io(client, network.right.address, PeerDirection::Outbound, tasks)?;
    let (reader, events) = peer_io(server, network.left.address, PeerDirection::Inbound, tasks)?;
    Ok((writer, reader, events))
}

#[tokio::test(flavor = "current_thread")]
async fn kernel_udp_window_reopens_when_peer_io_gets_a_read_grant() -> TestResult {
    let mut network = Network::start(false).await?;
    let mut tasks = ReactorTasks::default();
    let mut received = Vec::new();
    let (writer, reader, mut events) = connect_peers(&mut network, &mut tasks).await?;
    command(&reader, PeerIoCommand::ReadAllowance(0))?;
    tokio::task::yield_now().await;
    let data = payload(RECEIVE_WINDOW + 16_384);
    write(&writer, data.clone())?;
    network
        .until(|network| Ok((network.left.window == Some(0)).then_some(())))
        .await?;
    assert_eq!(network.right.mux.buffered(), RECEIVE_WINDOW);
    consume(&mut events, &mut received)?;
    assert!(received.is_empty());
    assert_eq!(network.right.read_drains, 0);

    let grant = 4_096;
    command(&reader, PeerIoCommand::ReadAllowance(grant))?;
    network
        .until(|network| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == grant && network.left.reopened).then_some(()))
        })
        .await?;
    assert!(network.right.read_drains > 0);
    assert_eq!(
        received.as_slice(),
        data.get(..grant)
            .ok_or_else(|| io::Error::other("short fixture"))?
    );

    command(&reader, PeerIoCommand::ReadAllowance(data.len() - grant))?;
    network
        .until(|network| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == data.len() && network.right.mux.buffered() == 0).then_some(()))
        })
        .await?;
    assert_eq!(received.as_slice(), data.as_ref());
    tasks.shutdown().await;
    network.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn relay_udp_recovers_a_missing_segment_using_a_variable_sack() -> TestResult {
    let mut network = Network::start(true).await?;
    let mut tasks = ReactorTasks::default();
    let (writer, reader, mut events) = connect_peers(&mut network, &mut tasks).await?;
    let mut received = Vec::new();
    let warmup = payload(32 * 1024);
    let data = payload(96 * 1024);
    command(
        &reader,
        PeerIoCommand::ReadAllowance(warmup.len() + data.len()),
    )?;
    write(&writer, warmup.clone())?;
    network
        .until(|_| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == warmup.len()).then_some(()))
        })
        .await?;
    assert_eq!(received.as_slice(), warmup.as_ref());
    received.clear();
    network
        .relay
        .as_mut()
        .ok_or_else(|| io::Error::other("missing UDP relay"))?
        .armed = true;
    write(&writer, data.clone())?;
    network
        .until(|_| {
            consume(&mut events, &mut received)?;
            Ok((received.len() == data.len()).then_some(()))
        })
        .await?;
    assert_eq!(received.as_slice(), data.as_ref());
    let relay = network
        .relay
        .as_ref()
        .ok_or_else(|| io::Error::other("missing UDP relay"))?;
    assert!(relay.dropped.is_some());
    assert!(relay.saw_retransmission);
    assert!(relay.extended_sack);
    tasks.shutdown().await;
    network.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn utp_inflight_cap_is_shared_across_established_connections() -> TestResult {
    let mut network = Network::start(false).await?;
    let (a, _remote_a) = network.connect().await?;
    let (b, _remote_b) = network.connect().await?;
    let half = Bytes::from(vec![0; UTP_IN_FLIGHT_LIMIT / 2]);
    assert_eq!(UTP_IN_FLIGHT_LIMIT, 12 * 1024 * 1024);
    a.try_write(half.clone())?;
    b.try_write(half)?;
    for _ in 0..2 {
        let command = network.left.commands.try_recv()?;
        network
            .left
            .mux
            .handle_command(command, network.now())
            .map_err(|(_, error)| error)?;
    }
    assert_eq!(network.left.mux.buffered(), UTP_IN_FLIGHT_LIMIT);
    b.try_write(Bytes::from_static(b"x"))?;
    let overflow = network.left.commands.try_recv()?;
    let denied = network.left.mux.handle_command(overflow, network.now());
    assert!(matches!(denied, Err((_, error)) if error.kind() == io::ErrorKind::WouldBlock));
    assert_eq!(network.left.mux.buffered(), UTP_IN_FLIGHT_LIMIT);
    network.shutdown().await;
    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct LinkMetrics {
    kib_s: u64,
    rx_drops: u64,
    mtu_probes: u64,
    rto: u64,
    fast_resend: u64,
    mtu_drops: u64,
}

fn drain_cmds(mux: &mut Mux, rx: &mut UtpCommandRx, held: &mut Option<UtpCommand>, now: u64) {
    while let Some(cmd) = held.take().or_else(|| rx.try_recv().ok()) {
        if let Err((cmd, _)) = mux.handle_command(cmd, now) {
            *held = Some(cmd);
            return;
        }
    }
}

fn take_connected(mux: &mut Mux) -> Option<UtpStream> {
    mux.drain_events().into_iter().find_map(|ev| match ev {
        UtpEvent::Connected { stream, .. } => Some(stream),
        UtpEvent::Reset(_) | UtpEvent::TimedOut(_) | UtpEvent::Closed(_) => None,
    })
}

fn run_link_bench(
    mtu_cap: usize,
    one_way_ms: u64,
    loss_permille: u32,
    spaced_loss: bool,
    recheck: bool,
    seed: u64,
) -> TestResult<LinkMetrics> {
    const PHASE: usize = 2 * 1024 * 1024;
    let total = if recheck { PHASE * 2 } else { PHASE };
    let a_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 1)), 6001);
    let b_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2)), 6002);
    let ((tx_a, mut out_a), (tx_b, mut out_b)) = (UdpTx::channel(), UdpTx::channel());
    let (mut a, mut cmds_a) = Mux::new(tx_a, FamilyPolicy::V4Only, RngMode::Seeded(11 + seed));
    let (mut b, mut cmds_b) = Mux::new(tx_b, FamilyPolicy::V4Only, RngMode::Seeded(12 + seed));
    a.connect(b_addr, 0)?;
    let (mut a2b, mut b2a) = (VecDeque::<(u64, Vec<u8>)>::new(), VecDeque::new());
    let (mut held_a, mut held_b, mut out_s, mut in_s) = (None, None, None, None);
    let (mut sent, mut got, mut target, mut jumped) = (0usize, 0usize, PHASE, false);
    let (mut now, mut active, mut prng, mut mtu_drops, mut data_n) =
        (0u64, 0u64, 0x9e37_79b9_7f4a_7c15u64 ^ seed.wrapping_mul(0x517c_c1b7_2722_0a95), 0u64, 0u64);
    let block = Bytes::from(vec![7u8; 16 * 1024]);
    for _ in 0..180_000u64 {
        now += 1;
        active += 1;
        if now % 50 == 0 {
            a.tick(now);
            b.tick(now);
        }
        drain_cmds(&mut a, &mut cmds_a, &mut held_a, now);
        while let Ok(pkt) = out_a.try_recv() {
            if pkt.payload.len() > mtu_cap {
                mtu_drops += 1;
                continue;
            }
            if pkt.payload.first().is_some_and(|h| h >> 4 == 0) {
                data_n += 1;
                if spaced_loss && (data_n % 120 == 40 || data_n % 120 == 78) {
                    continue;
                }
                if loss_permille > 0 {
                    prng ^= prng << 13;
                    prng ^= prng >> 7;
                    prng ^= prng << 17;
                    if (prng % 1000) < u64::from(loss_permille) {
                        continue;
                    }
                }
            }
            a2b.push_back((now + one_way_ms, pkt.payload));
        }
        while let Ok(pkt) = out_b.try_recv() {
            if pkt.payload.len() <= mtu_cap {
                b2a.push_back((now + one_way_ms, pkt.payload));
            } else {
                mtu_drops += 1;
            }
        }
        while a2b.front().is_some_and(|(t, _)| *t <= now) {
            if let Some((_, p)) = a2b.pop_front() {
                b.handle_packet(a_addr, &p, now);
            }
        }
        b.issue_deferred_acks();
        while b2a.front().is_some_and(|(t, _)| *t <= now) {
            if let Some((_, p)) = b2a.pop_front() {
                a.handle_packet(b_addr, &p, now);
            }
        }
        a.issue_deferred_acks();
        out_s = out_s.or_else(|| take_connected(&mut a));
        in_s = in_s.or_else(|| take_connected(&mut b));
        if let Some(s) = &out_s {
            while sent < target && s.try_write(block.clone()).is_ok() {
                sent += block.len();
            }
        }
        if let Some(s) = &mut in_s {
            let before = got;
            while let Ok(chunk) = s.try_recv() {
                got += chunk.len();
            }
            if got != before {
                s.read_drained()?;
            }
        }
        drain_cmds(&mut b, &mut cmds_b, &mut held_b, now);
        if got >= target {
            let idle = a.buffered() == 0 && b.buffered() == 0 && a2b.is_empty() && b2a.is_empty();
            if recheck && !jumped && idle {
                now += 30 * 60 * 1000;
                a.tick(now);
                b.tick(now);
                jumped = true;
                target = total;
            } else if got >= total {
                let (ta, tb): (UtpTelemetry, UtpTelemetry) = (a.take_telemetry(), b.take_telemetry());
                return Ok(LinkMetrics {
                    kib_s: (total as u64 * 1000) / (1024 * active.max(1)),
                    rx_drops: ta.rx_drops + tb.rx_drops,
                    mtu_probes: ta.mtu_probes + tb.mtu_probes,
                    rto: ta.rto + tb.rto,
                    fast_resend: ta.fast_resend + tb.fast_resend,
                    mtu_drops,
                });
            }
        }
    }
    Err(io::Error::other(format!(
        "transfer stalled at {got}/{total} a_buf={} b_buf={} a_cnt={} b_cnt={} ta={:?} tb={:?}",
        a.buffered(),
        b.buffered(),
        a.connection_count(),
        b.connection_count(),
        a.take_telemetry().rto,
        b.take_telemetry().rx_drops,
    ))
    .into())
}

fn avg_bench(label: &str, mtu: usize, ow: u64, loss: u32, spaced: bool, recheck: bool) -> TestResult {
    let mut sum = LinkMetrics { kib_s: 0, rx_drops: 0, mtu_probes: 0, rto: 0, fast_resend: 0, mtu_drops: 0 };
    let n = if loss > 0 { 8 } else { 1 };
    for s in 0..n {
        let m = run_link_bench(mtu, ow, loss, spaced, recheck, s)?;
        sum.kib_s += m.kib_s;
        sum.rx_drops += m.rx_drops;
        sum.mtu_probes += m.mtu_probes;
        sum.rto += m.rto;
        sum.fast_resend += m.fast_resend;
        sum.mtu_drops += m.mtu_drops;
    }
    let avg_kib = sum.kib_s / n;
    let _ = io::Write::write_fmt(
        &mut io::stderr(),
        format_args!("{label}: avg_kib_s={avg_kib} rx_drops={} mtu_probes={} rto={} fast={} mtu_drops={}\n",
            sum.rx_drops, sum.mtu_probes, sum.rto, sum.fast_resend, sum.mtu_drops),
    );
    Ok(())
}

#[test]
fn wireguard_1392_lossy_and_loopback_benchmark() -> TestResult {
    avg_bench("wg_0.5%_40ms", 1392, 20, 5, false, true)?;
    avg_bench("wg_1.0%_40ms", 1392, 20, 10, false, true)?;
    avg_bench("wg_2.0%_40ms", 1392, 20, 20, false, true)?;
    avg_bench("wg_3.0%_40ms", 1392, 20, 30, false, true)?;
    avg_bench("wg_0.5%_80ms", 1392, 40, 5, false, true)?;
    avg_bench("wg_spaced_50ms", 1392, 25, 0, true, true)?;
    avg_bench("loopback_1472", 1472, 1, 0, false, false)?;
    Ok(())
}
