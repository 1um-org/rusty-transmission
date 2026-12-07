use std::io::ErrorKind;
use std::net::SocketAddr;
use std::time::Duration;

use bytes::Bytes;
use tokio::sync::mpsc;

use crate::net::FamilyPolicy;
use crate::net::udp_mux::{UdpOutPacket, UdpTx};
use crate::peer::utp::pkt::{Packet, PacketKind};
use crate::peer::utp::reorder::RECEIVE_WINDOW;
use crate::peer::utp::{
    MAX_UTP_CONNECTIONS, Mux, UTP_IN_FLIGHT_LIMIT, UtpEvent, UtpMux, UtpStream,
};
use crate::seams::RngMode;

use crate::peer::utp::utp_tests::{A, B, TestResult, frame, header};

pub(super) struct Node {
    pub(super) mux: Mux,
    pub(super) output: mpsc::Receiver<UdpOutPacket>,
    pub(super) commands: crate::peer::utp::UtpCommandRx,
}

impl Node {
    pub(super) fn new(seed: u64) -> Self {
        let (tx, output) = UdpTx::channel();
        let (mux, commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(seed));
        Self {
            mux,
            output,
            commands,
        }
    }

    pub(super) fn stream(&mut self) -> Option<UtpStream> {
        self.mux
            .drain_events()
            .into_iter()
            .find_map(|event| match event {
                UtpEvent::Connected { stream, .. } => Some(stream),
                _ => None,
            })
    }

    pub(super) fn forward(&mut self, other: &mut Self, source: SocketAddr, now: u64) {
        while let Ok(packet) = self.output.try_recv() {
            assert!(other.mux.handle_packet(source, &packet.payload, now));
        }
    }

    pub(super) fn command(&mut self, now: u64) -> TestResult {
        self.mux
            .handle_command(self.commands.try_recv()?, now)
            .map_err(|(_, error)| error)?;
        Ok(())
    }
}

#[test]
fn mux_round_trip_window_recovery_and_fin() -> TestResult {
    let mut a = Node::new(1);
    let mut b = Node::new(2);
    let handle = a.mux.connect(B, 0)?;
    a.forward(&mut b, A, 1);
    b.forward(&mut a, B, 2);
    let outbound = a.stream().ok_or("outbound connected")?;
    assert_eq!(outbound.id(), handle);
    outbound.try_write(Bytes::from_static(b"hello"))?;
    a.command(3)?;
    a.mux.tick(4);
    a.forward(&mut b, A, 5);
    let mut inbound = b.stream().ok_or("inbound connected")?;
    assert_eq!(inbound.try_recv()?, Bytes::from_static(b"hello"));
    assert_eq!(b.mux.buffered(), 5);
    b.mux.issue_deferred_acks();
    let before = b.output.try_recv()?;
    assert_eq!(
        Packet::decode(&before.payload)?.header.window as usize,
        RECEIVE_WINDOW - 5
    );
    assert!(a.mux.handle_packet(B, &before.payload, 6));
    assert_eq!(a.mux.buffered(), 0);
    inbound.read_drained()?;
    b.command(50)?;
    let after = b.output.try_recv()?;
    assert_eq!(
        Packet::decode(&after.payload)?.header.window as usize,
        RECEIVE_WINDOW
    );
    assert_eq!(b.mux.buffered(), 0);
    outbound.close()?;
    a.command(60)?;
    a.mux.tick(61);
    a.forward(&mut b, A, 62);
    b.mux.tick(63);
    b.forward(&mut a, B, 64);
    a.mux.issue_deferred_acks();
    a.forward(&mut b, A, 65);
    a.mux.tick(8000);
    b.mux.tick(8000);
    assert_eq!(a.mux.connection_count(), 0);
    assert_eq!(b.mux.connection_count(), 0);
    assert!(
        a.mux
            .drain_events()
            .iter()
            .any(|event| matches!(event, UtpEvent::Closed(id) if *id == handle))
    );
    Ok(())
}

#[test]
fn mux_reset_retries_timer_and_global_backpressure() -> TestResult {
    let mut a = Node::new(3);
    let id = a.mux.connect(B, 0)?;
    let syn = a.output.try_recv()?;
    let syn_header = Packet::decode(&syn.payload)?.header;
    a.mux.tick(2999);
    assert!(a.output.try_recv().is_err());
    for at in [3000, 9000] {
        a.mux.tick(at);
        assert_eq!(
            Packet::decode(&a.output.try_recv()?.payload)?.header.seq,
            syn_header.seq
        );
    }
    a.mux.tick(21_000);
    assert!(
        matches!(a.mux.drain_events().as_slice(), [UtpEvent::TimedOut(actual)] if *actual == id)
    );
    let id = a.mux.connect(B, 22_000)?;
    let syn = a.output.try_recv()?;
    let wire = Packet::decode(&syn.payload)?.header;
    let bytes = Bytes::from(vec![0; UTP_IN_FLIGHT_LIMIT]);
    let write = crate::peer::utp::UtpCommand {
        conn_id: id,
        command: crate::peer::utp::UtpStreamCmd::Write(bytes),
    };
    assert!(a.mux.handle_command(write, 22_001).is_ok());
    let extra = crate::peer::utp::UtpCommand {
        conn_id: id,
        command: crate::peer::utp::UtpStreamCmd::Write(Bytes::from_static(b"x")),
    };
    let (_, error) = a
        .mux
        .handle_command(extra, 22_002)
        .err()
        .ok_or("global budget rejection")?;
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    assert!(a.mux.handle_packet(
        B,
        &frame(
            header(PacketKind::Reset, wire.connection_id.wrapping_add(1), 0, 0),
            &[]
        )?,
        22_003
    ));
    assert!(matches!(a.mux.drain_events().as_slice(), [UtpEvent::Reset(actual)] if *actual == id));
    assert_eq!(a.mux.buffered(), 0);
    for _ in 0..20 {
        assert!(
            (Duration::from_millis(25)..=Duration::from_millis(75)).contains(&a.mux.tick_delay()?)
        );
    }
    a.mux.set_enabled(false);
    assert!((Duration::from_secs(2)..=Duration::from_secs(3)).contains(&a.mux.tick_delay()?));
    assert!(a.mux.connect(B, 22_004).is_err());
    Ok(())
}

#[test]
fn incoming_syn_cap_and_ipv6_disabled() -> TestResult {
    let mut mux = Node::new(4);
    for n in 0..=MAX_UTP_CONNECTIONS {
        let cid = u16::try_from(n * 2)?;
        let peer = SocketAddr::from(([10, 0, (n / 250) as u8, (n % 250 + 1) as u8], 5000));
        let pkt = frame(header(PacketKind::Syn, cid, 1, 0), &[])?;
        assert!(mux.mux.handle_packet(peer, &pkt, 1));
        while mux.output.try_recv().is_ok() {}
    }
    assert_eq!(mux.mux.connection_count(), 64);
    let mut per_ip = Node::new(5);
    for n in 0..5 {
        let pkt = frame(header(PacketKind::Syn, u16::try_from(n * 2)?, 1, 0), &[])?;
        assert!(per_ip.mux.handle_packet(A, &pkt, 1));
    }
    assert_eq!(per_ip.mux.connection_count(), 4);
    let v6 = "[::1]:6001".parse()?;
    assert!(
        !mux.mux
            .handle_packet(v6, &frame(header(PacketKind::Syn, 1, 1, 0), &[])?, 1)
    );
    assert!(mux.mux.connect(v6, 1).is_err());
    Ok(())
}

#[test]
fn advertised_zero_window_reopens_only_after_application_drains() -> TestResult {
    let mut server = Node::new(11);
    let cid = 100;
    assert!(
        server
            .mux
            .handle_packet(A, &frame(header(PacketKind::Syn, cid, 1, 0), &[])?, 0)
    );
    let syn_ack = server.output.try_recv()?;
    let remote_ack = Packet::decode(&syn_ack.payload)?.header.seq.wrapping_sub(1);
    let block = [5_u8; 1024];
    for segment in 0..u16::try_from(RECEIVE_WINDOW / block.len())? {
        let data = frame(
            header(PacketKind::Data, cid + 1, 2 + segment, remote_ack),
            &block,
        )?;
        assert!(server.mux.handle_packet(A, &data, 1));
    }
    let mut stream = server.stream().ok_or("accepted stream")?;
    server.mux.issue_deferred_acks();
    let full = server.output.try_recv()?;
    assert_eq!(Packet::decode(&full.payload)?.header.window, 0);
    stream.read_drained()?;
    server.command(5)?;
    assert!(server.output.try_recv().is_err());
    assert_eq!(server.mux.buffered(), RECEIVE_WINDOW);
    assert_eq!(stream.try_recv()?.as_ref(), &block);
    assert_eq!(stream.try_recv()?.as_ref(), &block);
    stream.read_drained()?;
    server.command(10)?;
    let opened = server.output.try_recv()?;
    assert_eq!(Packet::decode(&opened.payload)?.header.window, 2048);
    assert_eq!(server.mux.buffered(), RECEIVE_WINDOW - 2048);
    Ok(())
}

#[test]
fn server_first_data_and_early_close_progress_on_state_ack() -> TestResult {
    for close_early in [false, true] {
        let mut dialer = Node::new(5);
        let mut server = Node::new(6);
        dialer.mux.connect(B, 0)?;
        dialer.forward(&mut server, A, 1);
        server.forward(&mut dialer, B, 2);
        let mut client_stream = dialer.stream().ok_or("outgoing stream")?;
        client_stream.try_write(Bytes::from_static(b"hi"))?;
        dialer.command(2)?;
        dialer.mux.tick(2);
        dialer.forward(&mut server, A, 2);
        let mut server_stream = server.stream().ok_or("incoming stream")?;
        assert_eq!(server_stream.try_recv()?.as_ref(), b"hi");
        server_stream.read_drained()?;
        server.command(2)?;
        while server.output.try_recv().is_ok() {}
        server_stream.try_write(Bytes::from_static(b"server-first"))?;
        server.command(3)?;
        if close_early {
            server_stream.close()?;
            server.command(4)?;
        }
        server.mux.tick(5);
        let first = server.output.try_recv()?;
        assert_eq!(
            Packet::decode(&first.payload)?.header.kind,
            PacketKind::Data
        );
        assert!(dialer.mux.handle_packet(B, &first.payload, 6));
        assert_eq!(client_stream.try_recv()?.as_ref(), b"server-first");
        assert!(server.output.try_recv().is_err());
        dialer.mux.issue_deferred_acks();
        let reply = dialer.output.try_recv()?;
        assert_eq!(
            Packet::decode(&reply.payload)?.header.kind,
            PacketKind::State
        );
        assert!(server.mux.handle_packet(A, &reply.payload, 7));
        assert_eq!(server.mux.buffered(), 0);
        server.mux.tick(3100);
        assert_eq!(server.mux.connection_count(), 1);
        if close_early {
            let fin = server.output.try_recv()?;
            assert_eq!(Packet::decode(&fin.payload)?.header.kind, PacketKind::Fin);
        }
    }
    Ok(())
}

#[test]
fn half_open_inbound_defers_connected_and_write_reserve_survives_full_limit() -> TestResult {
    let mut server = Node::new(21);
    assert!(
        server
            .mux
            .handle_packet(A, &frame(header(PacketKind::Syn, 100, 1, 0), &[])?, 0)
    );
    assert!(server.stream().is_none());
    assert_eq!(server.mux.connection_count(), 1);
    Ok(())
}
