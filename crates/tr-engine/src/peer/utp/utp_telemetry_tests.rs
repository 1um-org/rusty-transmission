use crate::net::FamilyPolicy;
use crate::net::udp_mux::UdpTx;
use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::reorder::{Insert, RECEIVE_WINDOW, ReceiveQueue};
use crate::peer::utp::send_queue::SendQueue;
use crate::peer::utp::utp_tests::{frame, header};
use crate::peer::utp::{Mux, UTP_IN_FLIGHT_LIMIT, UtpMux, UtpTelemetry};
use crate::stats::telemetry::UtpRxDropReason;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const B: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 6002);
use crate::seams::RngMode;

#[test]
fn rto_resends_counted_live_and_after_close() -> TestResult {
    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(9));
    mux.connect(B, 0)?;
    output.try_recv()?;
    mux.tick(3000);
    assert_eq!(mux.take_telemetry().rto, 1);
    assert!(mux.take_telemetry() == UtpTelemetry::default());
    mux.tick(9000);
    mux.tick(21_000);
    assert_eq!(mux.connection_count(), 0);
    assert_eq!(mux.take_telemetry().rto, 1);
    Ok(())
}

#[test]
fn merge_sums_every_counter() {
    let one = UtpTelemetry {
        rto: 1,
        rto_events: 8,
        fast_resend: 2,
        mtu_probes: 3,
        mtu_probe_failures: 9,
        sack: 4,
        burst_cap_hits: 5,
        rx_drops: 6,
        rx_drops_by_reason: [1, 2, 3],
        malformed_closes: 7,
        inflight_bytes_now: 1200,
        inflight_bytes_peak: 4096,
    };
    let mut total = one;
    total.merge(&UtpTelemetry {
        inflight_bytes_now: 500,
        inflight_bytes_peak: 8192,
        ..one
    });
    assert_eq!(total.malformed_closes, 14);
    assert_eq!((total.rto_events, total.mtu_probe_failures), (16, 18));
    assert_eq!(total.rto + total.fast_resend + total.mtu_probes, 12);
    assert_eq!(total.sack + total.burst_cap_hits + total.rx_drops, 30);
    assert_eq!(total.rx_drops_by_reason, [2, 4, 6]);
    assert_eq!(
        (total.inflight_bytes_now, total.inflight_bytes_peak),
        (500, 8192)
    );
}

#[test]
fn per_connection_state_holds_no_telemetry() {
    use std::collections::VecDeque;
    use std::mem::size_of;
    let queues = 2 * size_of::<VecDeque<u8>>() + 2 * size_of::<usize>() + 8;
    assert!(size_of::<SendQueue>() <= queues);
    let (tx, _output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(1));
    for port in 7000..7040 {
        let peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
        assert!(mux.connect(peer, 0).is_ok());
    }
    assert_eq!(mux.connection_count(), 40);
    assert!(mux.take_telemetry() == UtpTelemetry::default());
}

#[test]
fn remote_reset_is_not_a_malformed_close() -> TestResult {
    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(9));
    mux.connect(B, 0)?;
    let syn = output.try_recv()?;
    let wire = Packet::decode(&syn.payload)?.header;
    let reset = frame(
        header(PacketKind::Reset, wire.connection_id.wrapping_add(1), 0, 0),
        &[],
    )?;
    assert!(mux.handle_packet(B, &reset, 1));
    assert_eq!(mux.connection_count(), 0);
    assert_eq!(mux.take_telemetry().malformed_closes, 0);
    Ok(())
}

#[test]
fn duplicates_are_benign_but_overflow_is_a_drop() {
    let mut rx = ReceiveQueue::new(10);
    assert_eq!(rx.insert(10, b"a", false, 1024), Insert::Accepted);
    assert_eq!(rx.insert(10, b"a", false, 1024), Insert::Duplicate);
    assert_eq!(rx.insert(5, b"a", false, 1024), Insert::Duplicate);
    assert_eq!(rx.insert(12, b"a", false, 1024), Insert::Accepted);
    assert_eq!(rx.insert(12, b"a", false, 1024), Insert::Duplicate);
    assert_eq!(
        rx.insert(11, b"abcd", false, 2),
        Insert::Dropped(UtpRxDropReason::Space)
    );
    assert_eq!(
        rx.insert(11 + 2000, b"a", false, 1024),
        Insert::Dropped(UtpRxDropReason::Window)
    );
    let mut big = ReceiveQueue::new(10);
    assert_eq!(
        big.insert(
            10,
            &vec![0u8; RECEIVE_WINDOW + 1],
            false,
            RECEIVE_WINDOW * 2
        ),
        Insert::Dropped(UtpRxDropReason::Window)
    );
    let mut small_ooo = ReceiveQueue::new(10);
    for seq in 11..11 + 64u16 {
        assert_eq!(
            small_ooo.insert(seq, b"x", false, RECEIVE_WINDOW),
            Insert::Accepted
        );
    }
    assert_eq!(
        small_ooo.insert(11 + 64, b"x", false, RECEIVE_WINDOW),
        Insert::Dropped(UtpRxDropReason::Reorder)
    );
}

#[test]
fn failed_udp_send_counts_nothing() -> TestResult {
    let (tx, output) = UdpTx::channel();
    drop(output);
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(9));
    mux.connect(B, 0)?;
    mux.tick(5000);
    assert!(mux.take_telemetry() == UtpTelemetry::default());
    Ok(())
}

#[test]
fn inflight_bytes_tracks_live_and_transient_peak() -> TestResult {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;

    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let id = mux.connect(B, 0)?;
    let syn = output.try_recv()?;
    let wire = Packet::decode(&syn.payload)?.header;
    let syn_ack = frame(
        header(PacketKind::State, wire.connection_id, 10, wire.seq),
        &[],
    )?;
    assert!(mux.handle_packet(B, &syn_ack, 1));
    let _ = mux.drain_events();
    let cmd = UtpCommand {
        conn_id: id,
        command: UtpStreamCmd::Write(Bytes::from(vec![0xAB; 2048])),
    };
    assert!(mux.handle_command(cmd, 2).is_ok());
    let snap = mux.take_telemetry();
    assert_eq!(
        (snap.inflight_bytes_now, snap.inflight_bytes_peak),
        (2048, 2048)
    );
    // First surge higher, then RST before take_telemetry to prove transient peak is captured.
    let cmd2 = UtpCommand {
        conn_id: id,
        command: UtpStreamCmd::Write(Bytes::from(vec![0xCD; 4096])),
    };
    assert!(mux.handle_command(cmd2, 3).is_ok());
    assert_eq!(mux.buffered(), 6144);
    let reset = frame(
        header(PacketKind::Reset, wire.connection_id.wrapping_add(1), 0, 0),
        &[],
    )?;
    assert!(mux.handle_packet(B, &reset, 4));
    assert_eq!(mux.buffered(), 0);
    let after = mux.take_telemetry();
    assert_eq!(
        (after.inflight_bytes_now, after.inflight_bytes_peak),
        (0, 6144)
    );
    let quiet = mux.take_telemetry();
    assert_eq!(
        (quiet.inflight_bytes_now, quiet.inflight_bytes_peak),
        (0, 0)
    );
    Ok(())
}

#[test]
fn one_expiry_resends_many_packets_but_is_one_event() -> TestResult {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;

    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let id = mux.connect(B, 0)?;
    let wire = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, wire.connection_id, 10, wire.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _ = mux.drain_events();
    // Small writes leave as separate packets, all inside the initial window.
    for _ in 0..4 {
        let command = UtpStreamCmd::Write(Bytes::from_static(&[7; 100]));
        assert!(
            mux.handle_command(
                UtpCommand {
                    conn_id: id,
                    command
                },
                2
            )
            .is_ok()
        );
    }
    let _ = mux.take_telemetry();
    mux.tick(20_000);
    let t1 = mux.take_telemetry();
    assert_eq!((t1.rto, t1.rto_events, t1.mtu_probe_failures), (2, 1, 0));
    mux.tick(20_050);
    let t2 = mux.take_telemetry();
    assert_eq!((t2.rto, t2.rto_events, t2.mtu_probe_failures), (2, 0, 0));
    Ok(())
}

#[test]
fn mux_rx_drops_are_split_by_reason() -> TestResult {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;

    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(15));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, syn.connection_id, 100, syn.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _connected = mux.drain_events();
    let _ = mux.take_telemetry();

    // Window drop: sequence number beyond MAX_SEQUENCE_WINDOW (1024).
    assert!(mux.handle_packet(
        B,
        &frame(
            header(PacketKind::Data, syn.connection_id, 101 + 1500, syn.seq),
            b"win"
        )?,
        2
    ));

    // Reorder drop: exceed MAX_OOO_SMALL_PACKETS (64) out-of-order small packets.
    for offset in 1..=65u16 {
        assert!(mux.handle_packet(
            B,
            &frame(
                header(PacketKind::Data, syn.connection_id, 101 + offset, syn.seq),
                b"ooo"
            )?,
            3
        ));
    }

    // Space drop: consume nearly all global uTP buffer budget so the next packet fails room.
    let fill = UTP_IN_FLIGHT_LIMIT
        .saturating_sub(mux.buffered())
        .saturating_sub(4);
    assert!(
        mux.handle_command(
            UtpCommand {
                conn_id,
                command: UtpStreamCmd::Write(Bytes::from(vec![1u8; fill])),
            },
            4
        )
        .is_ok()
    );
    // Send a 64-byte packet when global room is <= 4.
    let space_payload = [2u8; 64];
    assert!(mux.handle_packet(
        B,
        &frame(
            header(PacketKind::Data, syn.connection_id, 101 + 66, syn.seq),
            &space_payload
        )?,
        5
    ));
    let tel = mux.take_telemetry();
    assert_eq!(tel.rx_drops, 3);
    assert_eq!(
        (
            tel.rx_drops_by_reason.get(UtpRxDropReason::Window.index()),
            tel.rx_drops_by_reason.get(UtpRxDropReason::Reorder.index()),
            tel.rx_drops_by_reason.get(UtpRxDropReason::Space.index()),
        ),
        (Some(&1), Some(&1), Some(&1))
    );
    Ok(())
}

pub(crate) fn expired_probe() -> Result<Mux, Box<dyn std::error::Error>> {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;
    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut ack = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(ack, &[])?, 1));
    let command = UtpStreamCmd::Write(Bytes::from_static(&[7; 800]));
    assert!(
        mux.handle_command(UtpCommand { conn_id, command }, 2)
            .is_ok()
    );
    mux.tick(20_000);
    Ok(mux)
}

#[test]
fn sack_resends_before_new_data_without_a_tick() -> TestResult {
    use crate::peer::utp::{UtpCommand, UtpStreamCmd};
    use bytes::Bytes;

    let (tx, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut ack = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(ack, &[])?, 1));
    // Five small segments leave at once; the big write fills the window and stays queued.
    for len in [50, 50, 50, 50, 50, 4000] {
        let command = UtpStreamCmd::Write(Bytes::from(vec![7; len]));
        assert!(
            mux.handle_command(UtpCommand { conn_id, command }, 2)
                .is_ok()
        );
    }
    while output.try_recv().is_ok() {}
    // The first two segments are lost, the next three arrive.
    let header = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    let sack = Packet {
        header: crate::peer::utp::pkt::Header {
            window: 1 << 20,
            ..header
        },
        sack: &[0b1110, 0, 0, 0],
        payload: &[],
    };
    let sack = sack.encode(1402)?;
    assert!(mux.handle_packet(B, &sack, 3));
    let mut sent = Vec::new();
    while let Ok(packet) = output.try_recv() {
        sent.push(Packet::decode(&packet.payload)?.header.seq);
    }
    let lost = [syn.seq.wrapping_add(1), syn.seq.wrapping_add(2)];
    assert_eq!(sent.get(..2), Some(lost.as_slice()));
    let telemetry = mux.take_telemetry();
    assert_eq!((telemetry.fast_resend, telemetry.rto), (2, 0));
    // A halved window has no room left for new data; an un-halved or unsent one would differ.
    assert_eq!(sent.len(), 2);
    // Repeats of the same SACK must not resend the next, still unreported, segment.
    for now in [4, 5] {
        assert!(mux.handle_packet(B, &sack, now));
        assert!(output.try_recv().is_err());
    }
    Ok(())
}
