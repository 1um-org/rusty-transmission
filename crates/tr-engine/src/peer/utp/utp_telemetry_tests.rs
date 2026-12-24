use crate::net::FamilyPolicy;
use crate::net::udp_mux::UdpTx;
use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::reorder::{Insert, ReceiveQueue};
use crate::peer::utp::send_queue::SendQueue;
use crate::peer::utp::utp_tests::{frame, header};
use crate::peer::utp::{Mux, UtpMux, UtpTelemetry};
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
    assert_eq!(rx.insert(11, b"abcd", false, 2), Insert::Dropped);
    assert_eq!(rx.insert(11 + 2000, b"a", false, 1024), Insert::Dropped);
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
    let t = mux.take_telemetry();
    assert_eq!((t.rto, t.rto_events, t.mtu_probe_failures), (4, 1, 0));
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
