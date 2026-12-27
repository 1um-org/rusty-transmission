use std::net::{Ipv4Addr, SocketAddr};

use tokio::sync::mpsc;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply, KrpcWant};

use crate::discovery::{dht_krpc::Krpc, dht_persist::compact_addr, dht_table::Routing};
use crate::net::{IpFamily, udp_mux::UdpTx};

const NOW: i64 = 9_000;
fn addr(p: u16) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, p))
}
fn reply_msg(tid: Vec<u8>, id: [u8; 20], nodes: Vec<KrpcNode>) -> KrpcMessage {
    KrpcMessage {
        tid,
        body: KrpcBody::Reply(KrpcReply {
            id,
            nodes,
            ..Default::default()
        }),
    }
}

#[test]
fn review_table_at_deployed_capacity() -> Result<(), Box<dyn std::error::Error>> {
    let (mut routes, mut first, mut n) = (Routing::new([0; 20], 300), [0u8; 20], 0u16);
    'fill: for depth in 0..14usize {
        for i in 0..(128usize >> depth).max(8) {
            let mut nid = [0u8; 20];
            if let Some(slot) = nid.get_mut(depth / 8) {
                *slot = 0x80 >> (depth % 8);
            }
            let [.., last] = &mut nid;
            *last = u8::try_from(i)?;
            if n == 0 {
                first = nid;
            }
            routes.heard(nid, addr(7000 + n), NOW, true);
            n += 1;
            if n == 300 {
                break 'fill;
            }
        }
    }
    assert!(
        routes.table(IpFamily::V4).node_count() == 300 && routes.table(IpFamily::V4).ready(NOW)
    );
    let ((udp, mut queue), (peers, _)) = (UdpTx::channel(), mpsc::channel(2));
    let want = KrpcWant {
        v4: true,
        v6: false,
    };
    let mut engine = Krpc::new([0; 20], udp, peers, want, [42; 32], NOW);
    engine.refresh(addr(7000), NOW);
    for _ in 0..2000 {
        let Ok(out) = queue.try_recv() else { break };
        let (msg, src) = (KrpcMessage::decode(&out.payload)?, out.destination.port());
        let sender = match src {
            7000 => first,
            8000 => [245; 20],
            _ => [247; 20],
        };
        let nodes = if matches!(msg.body, KrpcBody::Query(KrpcQuery::FindNode { .. })) {
            let (p, o) = if src == 8000 {
                (8001, [247; 20])
            } else {
                (8000, [245; 20])
            };
            vec![KrpcNode {
                id: o,
                addr: compact_addr(addr(p)),
            }]
        } else {
            assert!(matches!(msg.body, KrpcBody::Query(KrpcQuery::Ping(_))));
            Vec::new()
        };
        let wire = reply_msg(msg.tid, sender, nodes).encode()?;
        engine.packet(
            out.destination,
            KrpcMessage::decode(&wire)?,
            &mut routes,
            NOW,
        );
    }
    let stats = engine.snapshot(&routes);
    assert!(stats.nodes_now == 300 && !routes.knows(addr(8000)) && !routes.knows(addr(8001)));
    assert!(
        stats.queries_sent <= 4 && queue.is_empty(),
        "sent={}",
        stats.queries_sent
    );
    for _ in 0..3 {
        routes.missed(addr(7001));
    }
    let mut cand = first;
    let [.., last] = &mut cand;
    *last = 250;
    engine.refresh_for(addr(7000), &routes, NOW + 1);
    let q = KrpcMessage::decode(&queue.try_recv()?.payload)?;
    let nodes = vec![KrpcNode {
        id: cand,
        addr: compact_addr(addr(8002)),
    }];
    engine.packet(
        addr(7000),
        reply_msg(q.tid, first, nodes),
        &mut routes,
        NOW + 1,
    );
    let p = KrpcMessage::decode(&queue.try_recv()?.payload)?;
    assert!(matches!(p.body, KrpcBody::Query(KrpcQuery::Ping(_))) && queue.is_empty());
    engine.packet(
        addr(8002),
        reply_msg(p.tid, cand, Vec::new()),
        &mut routes,
        NOW + 1,
    );
    assert!(routes.knows(addr(8002)) && queue.is_empty());
    Ok(())
}
