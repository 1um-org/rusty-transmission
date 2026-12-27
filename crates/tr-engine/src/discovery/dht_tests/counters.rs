//! Inbound and outbound KRPC counters.

use super::*;

#[test]
fn inbound_and_outbound_counters_split_cleanly() -> TestResult {
    let (udp, mut udp_rx) = UdpTx::channel();
    let (peers, _peer_rx) = mpsc::channel(2);
    let mut krpc = Krpc::new(
        id(1),
        udp,
        peers,
        KrpcWant {
            v4: true,
            v6: false,
        },
        [8; 32],
        NOW,
    );
    let mut routing = Routing::new(id(1), 128);

    // 400 inbound queries fit in RateLimit burst; the 401st and 402nd drop.
    for n in 0..402u16 {
        let msg = KrpcMessage {
            tid: n.to_be_bytes().to_vec(),
            body: KrpcBody::Query(KrpcQuery::Ping(id(2))),
        };
        krpc.packet(v4(5000 + (n % 50)), msg, &mut routing, NOW);
    }
    while udp_rx.try_recv().is_ok() {}

    // 2 outbound probes, 1 timed out.
    krpc.probe(v4(6001), NOW);
    krpc.probe(v4(6002), NOW);
    let pkt1 = udp_rx.try_recv()?;
    let msg1 = KrpcMessage::decode(&pkt1.payload)?;
    krpc.packet(
        pkt1.destination,
        KrpcMessage {
            tid: msg1.tid,
            body: KrpcBody::Reply(KrpcReply {
                id: id(3),
                ..Default::default()
            }),
        },
        &mut routing,
        NOW,
    );
    krpc.tick(NOW + 60, &mut routing);

    let snap = krpc.snapshot(&routing);
    let detail = krpc.detail_snapshot(true);
    assert_eq!(snap.rate_limit_drops, 2);
    // 2 initial probes + 1 follow-up FindNode triggered by v4(6001) probe reply.
    assert_eq!(snap.queries_sent, 3);
    assert_eq!(snap.queries_ok, 1);
    assert_eq!(snap.queries_timeout, 2);
    assert_eq!(detail.inbound_queries, 402);
    assert_eq!(detail.inbound_rate_limit_drops, 2);
    assert_eq!(detail.outbound_queries, 3);
    assert_eq!(detail.outbound_timeouts, 2);
    assert_eq!(detail.outbound_rate_limit_drops, 0);
    Ok(())
}
