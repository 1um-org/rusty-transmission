use std::net::SocketAddr;

use bytes::Bytes;
use tr_codec::CodecError;

use crate::peer::utp::congestion::{Congestion, MtuSearch};
use crate::peer::utp::pkt::{HEADER_LEN, Header, IPV4_MTU, IPV6_MTU, Packet, PacketKind, udp_mtu};
use crate::peer::utp::reorder::{RECEIVE_WINDOW, ReceiveQueue};
use crate::peer::utp::send_queue::{SendQueue, SentPacket};

#[path = "utp_mux_tests.rs"]
mod mux_tests;
#[path = "utp_mux_reserve_tests.rs"]
mod utp_mux_reserve_tests;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const A: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 6001);
const B: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 6002);

pub(super) fn header(kind: PacketKind, connection_id: u16, seq: u16, ack: u16) -> Header {
    Header {
        kind,
        connection_id,
        seq,
        ack,
        timestamp: 17,
        timestamp_delta: 23,
        window: RECEIVE_WINDOW as u32,
    }
}

pub(super) fn frame(header: Header, payload: &[u8]) -> Result<Vec<u8>, CodecError> {
    Packet {
        header,
        sack: &[],
        payload,
    }
    .encode(IPV4_MTU)
}

#[test]
fn packet_wire_header_mtu_and_variable_sack() -> TestResult {
    let sack = [0, 0, 0, 0, 1, 0, 0];
    let packet = Packet {
        header: header(PacketKind::State, 0x1234, 0xabcd, 0xffff),
        sack: &sack,
        payload: b"x",
    };
    let bytes = packet.encode(IPV4_MTU)?;
    assert_eq!(
        bytes.get(..HEADER_LEN),
        Some(
            [
                0x21, 1, 0x12, 0x34, 0, 0, 0, 17, 0, 0, 0, 23, 0, 4, 0, 0, 0xab, 0xcd, 0xff, 0xff
            ]
            .as_slice()
        )
    );
    assert_eq!(Packet::decode(&bytes)?, packet);
    assert!(packet.acknowledges(33));
    assert!(!packet.acknowledges(32));
    assert!(!packet.acknowledges(34));
    assert!(Packet::decode(bytes.get(..25).ok_or("truncated SACK")?).is_err());
    let mut broken = bytes.clone();
    *broken.first_mut().ok_or("version byte")? = 0x22;
    assert!(Packet::decode(&broken).is_err());
    *broken.first_mut().ok_or("type byte")? = 0x51;
    assert!(Packet::decode(&broken).is_err());
    assert_eq!(udp_mtu(A), 1402);
    assert_eq!(udp_mtu("[::1]:6001".parse()?), 1232);
    let body = vec![0; IPV4_MTU - HEADER_LEN];
    let max = Packet {
        header: header(PacketKind::Data, 1, 0, 0),
        sack: &[],
        payload: &body,
    };
    assert_eq!(max.encode(IPV4_MTU)?.len(), IPV4_MTU);
    assert!(max.encode(IPV6_MTU).is_err());
    Ok(())
}

#[test]
fn reorder_sack_and_receive_window_follow_delivered_chunks() {
    let mut rx = ReceiveQueue::new(u16::MAX);
    rx.insert(0, b"second", false, RECEIVE_WINDOW);
    assert_eq!(rx.ack(), u16::MAX - 1);
    assert_eq!(rx.sack(), [1, 0, 0, 0]);
    rx.insert(u16::MAX, b"first", false, RECEIVE_WINDOW);
    assert_eq!(rx.ack(), 0);
    assert_eq!(rx.sack(), [0; 4]);
    let mut ordered = Vec::new();
    assert!(rx.deliver(|bytes| {
        ordered.push(bytes.clone());
        true
    }));
    assert_eq!(
        ordered,
        [Bytes::from_static(b"first"), Bytes::from_static(b"second")]
    );
    assert_eq!(rx.window(), RECEIVE_WINDOW - 11);
    assert!(rx.read_drained(1));
    assert_eq!(rx.window(), RECEIVE_WINDOW - 6);
    assert!(rx.read_drained(0));
    assert_eq!(rx.window(), RECEIVE_WINDOW);
    assert!(!rx.read_drained(0));
}

fn send_packets(tx: &mut SendQueue) {
    for seq in 10..=14 {
        let payload = Bytes::from_static(b"x");
        tx.push(payload.clone());
        tx.remember(SentPacket {
            kind: PacketKind::Data,
            seq,
            payload,
            at: 0,
            tries: 0,
            mtu_probe: false,
            fast_resend: false,
        });
    }
}

#[test]
fn only_third_duplicate_state_triggers_fast_resend() -> TestResult {
    let mut tx = SendQueue::new(10);
    let packet = |kind, seq| Packet {
        header: header(kind, 0, seq, 9),
        sack: &[],
        payload: &[],
    };
    for _ in 0..4 {
        tx.acknowledge(packet(PacketKind::State, 1), 10)
            .ok_or("idle state")?;
    }
    send_packets(&mut tx);
    for seq in 1..=3 {
        tx.acknowledge(packet(PacketKind::Data, seq), 10)
            .ok_or("data")?;
        assert!(!tx.sent.iter().any(|pkt| pkt.fast_resend));
    }
    for count in 1..=3 {
        tx.acknowledge(packet(PacketKind::State, 4), 10)
            .ok_or("state")?;
        assert_eq!(
            tx.sent.front().ok_or("first packet")?.fast_resend,
            count == 3
        );
    }
    let first = tx.sent.front_mut().ok_or("first packet")?;
    first.tries = 1;
    first.fast_resend = false;
    tx.acknowledge(packet(PacketKind::Data, 4), 10)
        .ok_or("data")?;
    assert!(!tx.sent.iter().any(|pkt| pkt.fast_resend));
    Ok(())
}

#[test]
fn selective_ack_marks_loss_after_three_later_segments() -> TestResult {
    let mut tx = SendQueue::new(10);
    send_packets(&mut tx);
    let ack = Packet {
        header: header(PacketKind::State, 0, 0, 9),
        sack: &[0b0000_0111, 0, 0, 0, 1],
        payload: &[],
    };
    assert_eq!(tx.acknowledge(ack, 10).ok_or("valid ACK")?.bytes, 3);
    assert_eq!(tx.bytes(), 2);
    assert!(
        tx.sent
            .front()
            .is_some_and(|pkt| pkt.seq == 10 && pkt.fast_resend)
    );
    assert!(
        tx.sent
            .back()
            .is_some_and(|pkt| pkt.seq == 14 && !pkt.fast_resend)
    );
    Ok(())
}

#[test]
fn ledbat_rtt_and_mtu_response_to_delay_and_loss() {
    let mut control = Congestion::new(1000, 0);
    assert_eq!(control.rto(), 3000);
    control.full(1);
    control.acknowledge(1000, 1000, Some(100), 1000, 2);
    assert_eq!(control.rto(), 1000);
    let grown = control.window();
    assert!(grown > 1000);
    for now in 3..=6 {
        control.acknowledge(1000, 250_000, None, 1000, now);
    }
    assert!(control.window() < grown * 2);
    control.timeout(800, 10);
    assert_eq!(control.window(), 800);
    assert_eq!(control.rto(), 2000);
    let mut mtu = MtuSearch::new(IPV4_MTU, 0);
    for _ in 0..12 {
        let probe = mtu.candidate();
        if probe <= 1200 {
            mtu.acknowledged(probe);
        } else {
            mtu.failed(probe);
        }
    }
    assert!((1184..=1200).contains(&mtu.candidate()));
    assert_eq!(mtu.floor(), mtu.candidate());
    mtu.tick(30 * 60 * 1000);
    assert_eq!(mtu.floor(), 576);
}

#[test]
fn inbound_datagrams_can_exceed_local_outbound_mtu() -> TestResult {
    use crate::net::{FamilyPolicy, udp_mux::UdpTx};
    use crate::peer::utp::{Mux, UtpEvent, UtpMux};
    use crate::seams::RngMode;

    let (udp, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(udp, FamilyPolicy::DualStack, RngMode::Seeded(8));
    for remote in [A, "[::1]:6001".parse()?] {
        assert!(mux.handle_packet(remote, &frame(header(PacketKind::Syn, 10, 0, 0), &[])?, 0));
        let response = output.try_recv()?;
        let ack = Packet::decode(&response.payload)?
            .header
            .seq
            .wrapping_sub(1);
        let body = vec![5; udp_mtu(remote) + 1 - HEADER_LEN];
        let data = Packet {
            header: header(PacketKind::Data, 11, 1, ack),
            sack: &[],
            payload: &body,
        };
        let bytes = data.encode(udp_mtu(remote) + 1)?;
        assert!(mux.handle_packet(remote, &bytes, 1));
        let mut stream = mux
            .drain_events()
            .into_iter()
            .find_map(|event| match event {
                UtpEvent::Connected { stream, .. } => Some(stream),
                _ => None,
            })
            .ok_or("incoming stream")?;
        assert_eq!(stream.try_recv()?.as_ref(), body.as_slice());
    }
    Ok(())
}

#[test]
fn bad_extension_closes_only_the_routed_connection() -> TestResult {
    use crate::net::{FamilyPolicy, udp_mux::UdpTx};
    use crate::peer::utp::{Mux, UtpEvent, UtpMux, UtpTelemetry};
    use crate::seams::RngMode;

    let (udp, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(udp, FamilyPolicy::V4Only, RngMode::Seeded(9));
    let id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let cid = syn.connection_id;
    let syn_ack = header(PacketKind::State, cid, 10, syn.seq);
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _ = mux.drain_events();
    // Announces EXT_SACK with no extension header behind it.
    let bad = |version_type: u8, cid: u16| -> Result<Vec<u8>, tr_codec::CodecError> {
        let mut bytes = frame(header(PacketKind::State, cid, 0, 0), &[])?;
        if let Some([first, extension, ..]) = bytes.get_mut(..) {
            (*first, *extension) = (version_type, 1);
        }
        Ok(bytes)
    };
    // Unrouted cid, our send cid, another version, unknown type.
    for (version_type, to) in [(0x21, cid + 9), (0x21, cid + 1), (0x22, cid), (0x71, cid)] {
        assert!(!mux.handle_packet(B, &bad(version_type, to)?, 2));
    }
    assert_eq!(mux.connection_count(), 1);
    assert!(mux.take_telemetry() == UtpTelemetry::default());
    assert!(mux.handle_packet(B, &bad(0x21, cid)?, 3));
    assert!(matches!(mux.drain_events().as_slice(), [UtpEvent::Closed(got)] if *got == id));
    assert_eq!(mux.take_telemetry().malformed_closes, 1);
    assert_eq!(mux.connection_count(), 0);
    // A SYN reusing the cid pair is accepted only once both routes are gone.
    assert!(mux.handle_packet(B, &frame(header(PacketKind::Syn, cid, 1, 0), &[])?, 4));
    assert_eq!(mux.connection_count(), 1);
    Ok(())
}

#[test]
fn rto_cuts_cwnd_before_resend_and_paces_oldest_packets_first() -> TestResult {
    use crate::net::{FamilyPolicy, udp_mux::UdpTx};
    use crate::peer::utp::{Mux, UtpCommand, UtpMux, UtpStreamCmd};
    use crate::seams::RngMode;

    let (udp, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(udp, FamilyPolicy::V4Only, RngMode::Seeded(11));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _ = mux.drain_events();

    // Emit 3 packets at t=10 so all share the same initial send timestamp.
    for _ in 0..3 {
        assert!(
            mux.handle_command(
                UtpCommand {
                    conn_id,
                    command: UtpStreamCmd::Write(Bytes::from_static(&[9; 100])),
                },
                10
            )
            .is_ok()
        );
    }
    let mut initial_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            initial_seqs.push(p.header.seq);
        }
    }
    let [s0, s1, s2] = initial_seqs.as_slice() else {
        return Err("expected 3 initial data packets".into());
    };
    let (s0, s1, s2) = (*s0, *s1, *s2);
    let _ = mux.take_telemetry();

    // At t=3010 (rto=3000), only 2 packets resend due to pacing; s2 stays at at=10.
    mux.tick(3010);
    let mut tick1_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            tick1_seqs.push(p.header.seq);
        }
    }
    assert_eq!(tick1_seqs, vec![s0, s1]);
    let tel1 = mux.take_telemetry();
    assert_eq!((tel1.rto, tel1.rto_events), (2, 1));

    // At t=9010 (new rto=6000), all 3 are expired, and s2 (at=10) is older than s0..=s1 (at=3010).
    mux.tick(9010);
    let mut tick2_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            tick2_seqs.push(p.header.seq);
        }
    }
    assert_eq!(tick2_seqs, vec![s2, s0]);
    let tel2 = mux.take_telemetry();
    assert_eq!((tel2.rto, tel2.rto_events), (2, 1));

    // Next tick in same RTO epoch (rto=12000) resends the remaining packet without another rto_event.
    mux.tick(9060);
    let mut tick3_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            tick3_seqs.push(p.header.seq);
        }
    }
    assert_eq!(tick3_seqs, vec![s1]);
    let tel3 = mux.take_telemetry();
    assert_eq!((tel3.rto, tel3.rto_events), (1, 0));
    Ok(())
}

#[test]
fn rto_cuts_cwnd_before_burst_runs() -> TestResult {
    use crate::net::{FamilyPolicy, udp_mux::UdpTx};
    use crate::peer::utp::{Mux, UtpCommand, UtpMux, UtpStreamCmd};
    use crate::seams::RngMode;

    let (udp, mut output) = UdpTx::channel();
    let (mut mux, _commands) = Mux::new(udp, FamilyPolicy::V4Only, RngMode::Seeded(12));
    let conn_id = mux.connect(B, 0)?;
    let syn = Packet::decode(&output.try_recv()?.payload)?.header;
    let mut syn_ack = header(PacketKind::State, syn.connection_id, 10, syn.seq);
    syn_ack.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(syn_ack, &[])?, 1));
    let _connected = mux.drain_events();

    // Acknowledge an initial 969-byte packet to raise MTU floor to 989 (969 payload) and set rto=1000.
    assert!(
        mux.handle_command(
            UtpCommand {
                conn_id,
                command: UtpStreamCmd::Write(Bytes::from(vec![0x33; 969])),
            },
            10
        )
        .is_ok()
    );
    while output.try_recv().is_ok() {}

    let mut ack1 = header(
        PacketKind::State,
        syn.connection_id,
        10,
        syn.seq.wrapping_add(1),
    );
    ack1.window = 1 << 20;
    assert!(mux.handle_packet(B, &frame(ack1, &[])?, 11));

    // Fill the grown cwnd with non-probe segments and leave trailing bytes queued.
    for _ in 0..3 {
        assert!(
            mux.handle_command(
                UtpCommand {
                    conn_id,
                    command: UtpStreamCmd::Write(Bytes::from(vec![0x44; 500])),
                },
                12
            )
            .is_ok()
        );
    }
    assert!(
        mux.handle_command(
            UtpCommand {
                conn_id,
                command: UtpStreamCmd::Write(Bytes::from(vec![0x44; 4000])),
            },
            12
        )
        .is_ok()
    );
    let mut initial_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            initial_seqs.push(p.header.seq);
        }
    }
    assert!(initial_seqs.len() >= 3);
    let _ = mux.take_telemetry();

    mux.tick(5000);
    let mut resent_seqs = Vec::new();
    while let Ok(pkt) = output.try_recv() {
        let p = Packet::decode(&pkt.payload)?;
        if p.header.kind == PacketKind::Data {
            resent_seqs.push(p.header.seq);
        }
    }
    let tel = mux.take_telemetry();
    // Only the two oldest expired packets resend; burst() does not emit new data into the cut cwnd.
    assert_eq!((tel.rto, tel.rto_events, tel.mtu_probe_failures), (2, 1, 0));
    assert_eq!(Some(resent_seqs.as_slice()), initial_seqs.get(..2));
    Ok(())
}
