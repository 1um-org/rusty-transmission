use tr_engine::peer::utp::UTP_IN_FLIGHT_LIMIT;
use tr_engine::peer::utp::pkt::{Header, IPV4_MTU, Packet, PacketKind};

use super::TestResult;
use super::utp_pair::{Node, connect, step, transfer};

const ATTACKERS: u16 = 48;
const PRE_HANDSHAKE_RX_CAP: usize = 64 * 1024;

fn frame(kind: PacketKind, cid: u16, seq: u16, payload: &[u8]) -> TestResult<Vec<u8>> {
    let header = Header {
        kind,
        connection_id: cid,
        timestamp: 0,
        timestamp_delta: 0,
        window: 1 << 18,
        seq,
        ack: 0,
    };
    let packet = Packet {
        header,
        sack: &[],
        payload,
    };
    Ok(packet.encode(IPV4_MTU)?)
}

#[test]
fn forty_eight_unauthenticated_peers_are_capped_and_do_not_starve_a_healthy_peer() -> TestResult {
    let mut server = Node::new(41, "127.0.0.1:7101")?;
    let mut client = Node::new(42, "127.0.0.1:7102")?;
    let (out, mut inc) = connect(&mut client, &mut server)?;
    let junk = vec![0xEE; 1_200];
    let mut now = 400;
    for n in 0..ATTACKERS {
        let source = format!("10.20.{n}.1:9000").parse()?;
        let cid = 1_000 + n * 4;
        assert!(
            server
                .mux
                .handle_packet(source, &frame(PacketKind::Syn, cid, 1, &[])?, now)
        );
        // Out-of-order data before (and without) ever finishing the handshake.
        for k in 0..120u16 {
            let data = frame(PacketKind::Data, cid.wrapping_add(1), 5_000 + k * 2, &junk)?;
            server.mux.handle_packet(source, &data, now);
        }
        server.output = drain(server.output);
    }
    let attacker_bytes = server.mux.buffered();
    assert!(
        attacker_bytes <= usize::from(ATTACKERS) * PRE_HANDSHAKE_RX_CAP,
        "{attacker_bytes} bytes buffered for unauthenticated peers"
    );
    assert!(attacker_bytes < UTP_IN_FLIGHT_LIMIT / 2);
    assert_eq!(server.mux.connection_count(), usize::from(ATTACKERS) + 1);

    // The healthy peer still transfers a full payload while the attackers sit there.
    now += 10;
    let total = 1024 * 1024;
    let (_, got) = transfer((&mut client, &mut server), (&out, &mut inc), total, now)?;
    assert_eq!(got, total);
    assert!(server.mux.buffered() <= attacker_bytes + 256 * 1024);
    step(&mut client, &mut server, now + 5_000)?;
    Ok(())
}

fn drain(
    mut output: tokio::sync::mpsc::Receiver<tr_engine::net::udp_mux::UdpOutPacket>,
) -> tokio::sync::mpsc::Receiver<tr_engine::net::udp_mux::UdpOutPacket> {
    // Replies to attackers are discarded; they are never delivered to the healthy client.
    while output.try_recv().is_ok() {}
    output
}
