#![forbid(unsafe_code)]

use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;

use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::reorder::{RECEIVE_WINDOW, ReceiveQueue};
use crate::peer::utp::{
    UTP_IN_FLIGHT_LIMIT, UTP_INTERVAL, UTP_MIN_TICK, UtpCommand, UtpMux, UtpStreamCmd,
    jittered_tick_delay,
};

use super::mux_tests::Node;
use super::{A, B, TestResult, frame, header};

const C: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 6003);
const STREAM_RESERVE: usize = 64 * 1024;

#[test]
fn stream_reserve_survives_full_global_inflight_limit() -> TestResult {
    let mut node = Node::new(31);
    let hog = node.mux.connect(B, 0)?;
    let healthy = node.mux.connect(C, 0)?;
    let fill = UtpCommand {
        conn_id: hog,
        command: UtpStreamCmd::Write(Bytes::from(vec![1u8; UTP_IN_FLIGHT_LIMIT])),
    };
    assert!(node.mux.handle_command(fill, 1).is_ok());
    assert_eq!(node.mux.buffered(), UTP_IN_FLIGHT_LIMIT);

    // Another stream can still buffer up to its 64 KiB STREAM_RESERVE despite global room == 0.
    let reserve_write = UtpCommand {
        conn_id: healthy,
        command: UtpStreamCmd::Write(Bytes::from(vec![2u8; STREAM_RESERVE])),
    };
    assert!(node.mux.handle_command(reserve_write, 2).is_ok());
    assert_eq!(node.mux.buffered(), UTP_IN_FLIGHT_LIMIT + STREAM_RESERVE);

    // Exceeding STREAM_RESERVE while global room == 0 fails with WouldBlock.
    let over = UtpCommand {
        conn_id: healthy,
        command: UtpStreamCmd::Write(Bytes::from_static(b"z")),
    };
    let (_, err) = node
        .mux
        .handle_command(over, 3)
        .err()
        .ok_or("expected WouldBlock above STREAM_RESERVE")?;
    assert_eq!(err.kind(), ErrorKind::WouldBlock);
    Ok(())
}

#[test]
fn utp_tick_rng_error_falls_back_non_fatally() {
    let err = || Err(io::Error::other("urandom unavailable"));
    assert_eq!(
        jittered_tick_delay(err(), UTP_MIN_TICK, 51, UTP_INTERVAL),
        UTP_INTERVAL
    );
    assert_eq!(
        jittered_tick_delay(
            err(),
            Duration::from_millis(2000),
            1001,
            Duration::from_millis(2500),
        ),
        Duration::from_millis(2500)
    );
    assert_eq!(
        jittered_tick_delay(Ok(15), UTP_MIN_TICK, 51, UTP_INTERVAL),
        UTP_MIN_TICK + Duration::from_millis(15)
    );
    assert_eq!(
        jittered_tick_delay(
            Ok(123),
            Duration::from_millis(2000),
            1001,
            Duration::from_millis(2500),
        ),
        Duration::from_millis(2123)
    );
}

#[test]
fn reorder_drops_zero_byte_data_caps_ooo_and_still_delivers_in_order() {
    let mut rx = ReceiveQueue::new(10);
    // 0-byte Data is dropped (both in-order and out-of-order); ack stays unchanged.
    rx.insert(10, b"", false, RECEIVE_WINDOW);
    rx.insert(11, b"", false, RECEIVE_WINDOW);
    assert_eq!(rx.ack(), 9);
    assert_eq!(rx.pending_len(), 0);
    assert!(!rx.ended());

    // Small-packet (< 512B) OOO flood is capped at 64 packets.
    for k in 1..=120u16 {
        rx.insert(10 + k, b"tiny", false, RECEIVE_WINDOW);
    }
    assert_eq!(rx.pending_len(), 64);

    // Head-of-line in-order seq == next MUST still be accepted and drain buffered segments.
    rx.insert(10, b"head", false, RECEIVE_WINDOW);
    assert_eq!(rx.ack(), 74);
    assert_eq!(rx.pending_len(), 0);
    let mut count = 0usize;
    assert!(rx.deliver(|_| {
        count += 1;
        true
    }));
    assert_eq!(count, 65);

    // Empty FIN still ends the stream cleanly.
    rx.insert(75, b"", true, RECEIVE_WINDOW);
    assert!(rx.ended());

    // Full-size (>= 512B) OOO flood is capped at 264 packets while seq == next still delivers.
    let mut big = ReceiveQueue::new(1);
    let chunk = [7u8; 512];
    for k in 1..=350u16 {
        big.insert(1 + k, &chunk, false, RECEIVE_WINDOW);
    }
    assert_eq!(big.pending_len(), 264);
    big.insert(1, &chunk, false, RECEIVE_WINDOW);
    assert_eq!(big.ack(), 265);
    assert_eq!(big.pending_len(), 0);
}

#[test]
fn post_close_and_zero_byte_data_are_dropped_by_connection() -> TestResult {
    let mut client = Node::new(41);
    let mut server = Node::new(42);
    client.mux.connect(B, 0)?;
    client.forward(&mut server, A, 1);
    server.forward(&mut client, B, 2);
    let out = client.stream().ok_or("outbound")?;
    out.try_write(Bytes::from_static(b"hi"))?;
    client.command(3)?;
    client.mux.tick(4);
    let first = client.output.try_recv()?;
    let data_hdr = Packet::decode(&first.payload)?.header;
    assert!(server.mux.handle_packet(A, &first.payload, 5));
    let mut inc = server.stream().ok_or("inbound")?;
    assert_eq!(inc.try_recv()?.as_ref(), b"hi");
    inc.read_drained()?;
    server.command(6)?;
    assert_eq!(server.mux.buffered(), 0);

    // 0-byte Data packet on an established connection must be dropped (0 buffered).
    let empty_data = frame(
        header(
            PacketKind::Data,
            data_hdr.connection_id,
            data_hdr.seq.wrapping_add(1),
            data_hdr.ack,
        ),
        &[],
    )?;
    assert!(server.mux.handle_packet(A, &empty_data, 7));
    assert_eq!(server.mux.buffered(), 0);

    // After closing locally (Phase::Closing), incoming OOO and in-order Data must be dropped.
    inc.close()?;
    server.command(8)?;
    for k in 1..=10u16 {
        let pkt = frame(
            header(
                PacketKind::Data,
                data_hdr.connection_id,
                data_hdr.seq.wrapping_add(k),
                data_hdr.ack,
            ),
            &[9u8; 600],
        )?;
        assert!(server.mux.handle_packet(A, &pkt, 9));
    }
    assert_eq!(server.mux.buffered(), 0);

    // Dropping an established stream closes `feed` and drops incoming Data before Close runs.
    let mut c2 = Node::new(43);
    let mut s2 = Node::new(44);
    c2.mux.connect(B, 0)?;
    c2.forward(&mut s2, A, 1);
    s2.forward(&mut c2, B, 2);
    let out2 = c2.stream().ok_or("outbound2")?;
    out2.try_write(Bytes::from_static(b"ok"))?;
    c2.command(3)?;
    c2.mux.tick(4);
    let first2 = c2.output.try_recv()?;
    let hdr2 = Packet::decode(&first2.payload)?.header;
    assert!(s2.mux.handle_packet(A, &first2.payload, 5));
    let mut inc2 = s2.stream().ok_or("inbound2")?;
    assert_eq!(inc2.try_recv()?.as_ref(), b"ok");
    inc2.read_drained()?;
    s2.command(6)?;
    assert_eq!(s2.mux.buffered(), 0);
    drop(inc2);
    let pkt = frame(
        header(
            PacketKind::Data,
            hdr2.connection_id,
            hdr2.seq.wrapping_add(2),
            hdr2.ack,
        ),
        &[8u8; 600],
    )?;
    assert!(s2.mux.handle_packet(A, &pkt, 10));
    assert_eq!(s2.mux.buffered(), 0);
    Ok(())
}
