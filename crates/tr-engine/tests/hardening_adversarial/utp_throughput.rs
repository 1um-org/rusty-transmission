use std::time::{Duration, Instant};

use tr_engine::peer::utp::pkt::{HEADER_LEN, Header, IPV4_MTU, Packet, PacketKind};
use tr_engine::peer::utp::{UtpCommand, UtpEvent, UtpMux, UtpStreamCmd};

use super::TestResult;
use super::utp_pair::{Node, connect, transfer};

const TOTAL: usize = 8 * 1024 * 1024;
const MIB: f64 = 1024.0 * 1024.0;

fn raw(kind: PacketKind, cid: u16, seq: u16, ack: u16) -> TestResult<Vec<u8>> {
    let header = Header {
        kind,
        connection_id: cid,
        timestamp: 0,
        timestamp_delta: 0,
        window: 1 << 18,
        seq,
        ack,
    };
    let packet = Packet {
        header,
        sack: &[],
        payload: &[],
    };
    Ok(packet.encode(IPV4_MTU)?)
}

#[test]
fn single_stream_throughput_is_far_above_one_mib_per_second() -> TestResult {
    let (mut client, mut server) = (
        Node::new(11, "127.0.0.1:7001")?,
        Node::new(12, "127.0.0.1:7002")?,
    );
    let (out, mut inc) = connect(&mut client, &mut server)?;
    let wall = Instant::now();
    let (sim_ms, got) = transfer((&mut client, &mut server), (&out, &mut inc), TOTAL, 300)?;
    assert_eq!(got, TOTAL, "transfer stalled after {sim_ms} simulated ms");
    let sim_rate = TOTAL as f64 / MIB / (sim_ms.max(1) as f64 / 1000.0);
    assert!(sim_rate > 8.0, "simulated rate {sim_rate:.1} MiB/s");
    assert!(
        wall.elapsed() < Duration::from_secs(30),
        "wall {:?}",
        wall.elapsed()
    );
    Ok(())
}

#[test]
fn unsolicited_reset_flood_is_rate_limited_and_resets_never_echo() -> TestResult {
    let mut victim = Node::new(21, "127.0.0.1:7003")?;
    let now = 5_000;
    for i in 0..1_000u32 {
        let source = format!("10.7.{}.{}:9000", i / 250, i % 250 + 1).parse()?;
        let bytes = raw(PacketKind::State, 40_000, 1, 0)?;
        victim.mux.handle_packet(source, &bytes, now);
    }
    let mut resets = 0;
    while let Ok(packet) = victim.output.try_recv() {
        assert!(packet.payload.len() <= HEADER_LEN);
        resets += 1;
    }
    assert!(resets > 0 && resets <= 64, "{resets} resets sent");
    // Incoming Resets are swallowed: no reply, no connection state.
    let source = "10.8.0.1:9000".parse()?;
    victim
        .mux
        .handle_packet(source, &raw(PacketKind::Reset, 5, 1, 0)?, now + 2_000);
    assert!(victim.output.try_recv().is_err());
    assert_eq!(victim.mux.connection_count(), 0);
    // The window re-opens once a second has passed.
    victim
        .mux
        .handle_packet(source, &raw(PacketKind::State, 77, 1, 0)?, now + 4_000);
    assert!(victim.output.try_recv().is_ok());
    Ok(())
}

#[test]
fn unestablished_linger_connections_are_dropped_on_the_next_tick() -> TestResult {
    let mut client = Node::new(31, "127.0.0.1:7004")?;
    let target = "127.0.0.1:7005".parse()?;
    let id = client.mux.connect(target, 0)?;
    let close = UtpCommand {
        conn_id: id,
        command: UtpStreamCmd::Close,
    };
    assert!(client.mux.handle_command(close, 1).is_ok());
    assert_eq!(client.mux.connection_count(), 1);
    client.mux.tick(2);
    assert_eq!(client.mux.connection_count(), 0);
    assert!(matches!(client.mux.drain_events().as_slice(), [UtpEvent::Closed(c)] if *c == id));
    assert_eq!(client.mux.buffered(), 0);

    // Server side: a SYN-only peer that closes before the handshake is also reaped.
    let mut server = Node::new(32, "127.0.0.1:7006")?;
    let source = "10.9.0.1:9000".parse()?;
    assert!(
        server
            .mux
            .handle_packet(source, &raw(PacketKind::Syn, 100, 1, 0)?, 10)
    );
    assert_eq!(server.mux.connection_count(), 1);
    // Pre-established: no stream yet. A State ack from the peer completes the handshake.
    assert!(server.stream().is_none());
    let reply = server.output.try_recv()?;
    let synack = Packet::decode(&reply.payload)?;
    let ack = raw(PacketKind::State, 101, 2, synack.header.seq.wrapping_sub(1))?;
    assert!(server.mux.handle_packet(source, &ack, 10));
    let stream = server.stream().ok_or("missing incoming stream")?;
    stream.close()?;
    server.service(11)?;
    let mut fin = None;
    while let Ok(out) = server.output.try_recv() {
        let packet = Packet::decode(&out.payload)?;
        if packet.header.kind == PacketKind::Fin {
            fin = Some(packet.header.seq);
        }
    }
    let fin = fin.ok_or("missing FIN")?;
    assert!(
        server
            .mux
            .handle_packet(source, &raw(PacketKind::State, 101, 2, fin)?, 12)
    );
    server.service(12)?;
    server.service(60_000)?;
    assert_eq!(server.mux.connection_count(), 0);
    assert_eq!(server.mux.buffered(), 0);
    Ok(())
}
