#![forbid(unsafe_code)]

use std::net::{Ipv4Addr, SocketAddr};

use bytes::Bytes;
use tokio::sync::mpsc;

use super::Mux;
use crate::net::FamilyPolicy;
use crate::net::udp_mux::{UdpOutPacket, UdpTx};
use crate::peer::utp::pkt::{Header, IPV4_MTU, Packet, PacketKind};
use crate::peer::utp::reorder::RECEIVE_WINDOW;
use crate::peer::utp::{
    UTP_IN_FLIGHT_LIMIT, UtpCommand, UtpCommandRx, UtpEvent, UtpMux, UtpStream,
};
use crate::seams::RngMode;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const SERVER: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::new(10, 1, 0, 1)), 6881);
const PEERS: u16 = 48;
const BASE_PORT: u16 = 7000;

struct Node {
    mux: Mux,
    output: mpsc::Receiver<UdpOutPacket>,
    commands: UtpCommandRx,
    held: Option<UtpCommand>,
}

impl Node {
    fn new(seed: u64) -> Self {
        let (tx, output) = UdpTx::channel();
        let (mux, commands) = Mux::new(tx, FamilyPolicy::V4Only, RngMode::Seeded(seed));
        Self {
            mux,
            output,
            commands,
            held: None,
        }
    }

    fn stream(&mut self) -> Option<UtpStream> {
        self.mux
            .drain_events()
            .into_iter()
            .find_map(|event| match event {
                UtpEvent::Connected { stream, .. } => Some(stream),
                _ => None,
            })
    }

    fn run_commands(&mut self, now: u64) {
        while let Some(command) = self.held.take().or_else(|| self.commands.try_recv().ok()) {
            if let Err((command, _)) = self.mux.handle_command(command, now) {
                self.held = Some(command);
                return;
            }
        }
    }
}

fn addr(index: u16) -> SocketAddr {
    SocketAddr::new(
        std::net::IpAddr::V4(Ipv4Addr::new(10, 0, 0, (index + 1) as u8)),
        BASE_PORT + index,
    )
}

fn data(cid: u16, seq: u16, payload: &[u8]) -> Result<Vec<u8>, tr_codec::CodecError> {
    let header = Header {
        kind: PacketKind::Data,
        connection_id: cid,
        seq,
        ack: 0,
        timestamp: 17,
        timestamp_delta: 23,
        window: RECEIVE_WINDOW as u32,
    };
    Packet {
        header,
        sack: &[],
        payload,
    }
    .encode(IPV4_MTU)
}

#[test]
fn single_stream_throughput_is_not_capped_by_the_50ms_tick() -> TestResult {
    const TOTAL: usize = 8 * 1024 * 1024;
    let (mut a, mut b) = (Node::new(1), Node::new(2));
    let a_addr = addr(0);
    a.mux.connect(SERVER, 0)?;
    let mut inbound = None;
    let mut outbound = None;
    let (mut sent, mut got, mut done_at) = (0usize, 0usize, None);
    let block = Bytes::from(vec![7u8; 16 * 1024]);
    for now in 1..=2_000u64 {
        if now % 50 == 0 {
            a.mux.tick(now);
            b.mux.tick(now);
        }
        a.run_commands(now);
        while let Ok(packet) = a.output.try_recv() {
            b.mux.handle_packet(a_addr, &packet.payload, now);
        }
        b.mux.issue_deferred_acks();
        while let Ok(packet) = b.output.try_recv() {
            a.mux.handle_packet(SERVER, &packet.payload, now);
        }
        a.mux.issue_deferred_acks();
        inbound = inbound.or_else(|| b.stream());
        outbound = outbound.or_else(|| a.stream());
        if let Some(stream) = &outbound {
            while sent < TOTAL && stream.try_write(block.clone()).is_ok() {
                sent += block.len();
            }
        }
        if let Some(stream) = &mut inbound {
            let before = got;
            while let Ok(chunk) = stream.try_recv() {
                got += chunk.len();
            }
            if got != before {
                stream.read_drained()?;
            }
        }
        b.run_commands(now);
        if got >= TOTAL && done_at.is_none() {
            done_at = Some(now);
        }
    }
    let done = done_at.ok_or("transfer did not finish")?;
    // 8 MiB in <= 2 s of virtual time is >= 4 MiB/s, far above the old tick-bound rate.
    assert!(done <= 2_000, "finished at {done} ms");
    Ok(())
}

#[test]
fn pre_and_post_handshake_out_of_order_buffers_are_isolated_per_peer() -> TestResult {
    let mut pre = Node::new(5);
    for index in 0..PEERS {
        let syn = Header {
            kind: PacketKind::Syn,
            connection_id: 100 + index,
            seq: 1,
            ack: 0,
            timestamp: 17,
            timestamp_delta: 0,
            window: RECEIVE_WINDOW as u32,
        };
        let frame = Packet {
            header: syn,
            sack: &[],
            payload: &[],
        }
        .encode(IPV4_MTU)?;
        assert!(pre.mux.handle_packet(addr(index), &frame, 1));
        for k in 0..300u16 {
            let flood = data(101 + index, 4 + k, &[9; 1000])?;
            pre.mux.handle_packet(addr(index), &flood, 2);
        }
    }
    assert_eq!(pre.mux.connection_count(), usize::from(PEERS));
    assert!(pre.mux.buffered() <= usize::from(PEERS) * 64 * 1024);

    let mut server = Node::new(6);
    let mut clients: Vec<Node> = (0..PEERS).map(|i| Node::new(100 + u64::from(i))).collect();
    let (mut cids, mut streams) = (Vec::new(), Vec::new());
    for (index, client) in (0u16..).zip(clients.iter_mut()) {
        client.mux.connect(SERVER, 0)?;
        let syn = client.output.try_recv()?;
        cids.push(Packet::decode(&syn.payload)?.header);
        server.mux.handle_packet(addr(index), &syn.payload, 1);
    }
    server.mux.issue_deferred_acks();
    for round in 2..5 {
        while let Ok(packet) = server.output.try_recv() {
            let slot = usize::from(packet.destination.port() - BASE_PORT);
            if let Some(client) = clients.get_mut(slot) {
                client.mux.handle_packet(SERVER, &packet.payload, round);
            }
        }
        for (index, client) in (0u16..).zip(clients.iter_mut()) {
            // First in-order data completes the server-side handshake.
            if let Some(stream) = client.stream() {
                stream.try_write(Bytes::from_static(b"x"))?;
                streams.push(stream);
            }
            client.run_commands(round);
            client.mux.issue_deferred_acks();
            while let Ok(packet) = client.output.try_recv() {
                server
                    .mux
                    .handle_packet(addr(index), &packet.payload, round);
            }
        }
    }
    assert_eq!(server.mux.connection_count(), usize::from(PEERS));
    let cap = 256 * 1024;
    for (index, syn) in (0u16..).zip(&cids) {
        let before = server.mux.buffered();
        // Seq+1 carried "x"; missing seq+2 and seq+3 keep every packet out of order and buffered.
        for k in 0..400u16 {
            let seq = syn.seq.wrapping_add(4).wrapping_add(k);
            let flood = data(syn.connection_id.wrapping_add(1), seq, &[3; 1000])?;
            server.mux.handle_packet(addr(index), &flood, 6);
        }
        let grown = server.mux.buffered() - before;
        assert!(grown <= cap, "peer {index} exceeded its cap: {grown}");
        assert!(grown >= cap - 2_000, "peer {index} starved: {grown}");
    }
    assert!(server.mux.buffered() <= UTP_IN_FLIGHT_LIMIT);
    Ok(())
}
