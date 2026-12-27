use super::tracker_dht::*;
use crate::bencode::{
    self,
    BencValue::{self, Bytes as B, Dict as D},
    MAX_DEPTH_TRACKER,
};
use crate::*;

fn bdict(p: &[(&[u8], BencValue)]) -> Vec<u8> {
    bencode::encode(&D(p.iter().map(|(k, v)| (k.to_vec(), v.clone())).collect()))
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test covers tracker and DHT wire codecs"
)]
fn tracker_and_dht_codecs() -> Result<(), CodecError> {
    use CompactAddr::{V4 as C4, V6 as C6};
    use KrpcBody::{Query, Reply};
    use KrpcQuery::*;
    use UdpResponse::*;
    let sa4 = |ip: [u8; 4], port: u16| SocketAddr4 { ip, port };
    let sa6 = |ip: [u8; 16], port: u16| SocketAddr6 { ip, port };
    let tl = |max: usize| CodecError::TooLarge { max };
    let be = |w: &[u32]| -> Vec<u8> { w.iter().flat_map(|x| x.to_be_bytes()).collect() };
    let d4 = |b: &[u8]| UdpResponse::decode(b, UdpFamily::V4);
    let conn = encode_udp_connect(0x1234_5678);
    assert_eq!(
        conn.get(..8),
        Some(UDP_CONNECT_MAGIC.to_be_bytes().as_slice())
    );
    assert_eq!(
        conn.get(8..16),
        Some([0u8, 0, 0, 0, 0x12, 0x34, 0x56, 0x78].as_slice())
    );
    let ih = InfoHash::from_bytes([0x55; 20]);
    let ann = UdpAnnounceReq {
        conn_id: 99,
        tid: 7,
        info_hash: ih,
        peer_id: PeerId::from_bytes([0x66; 20]),
        down: 2,
        left: 100,
        up: 1,
        event: UdpEvent::Started,
        ip_v4: 0,
        key: 0xCAFE,
        num_want: 20,
        port: 80,
    }
    .encode();
    assert_eq!(
        (ann.len(), ann.get(96..98)),
        (98, Some(80u16.to_be_bytes().as_slice()))
    );
    assert!(ann.get(80..84) == Some(&*be(&[2])) && ann.get(88..92) == Some(&*be(&[0xCAFE])));
    let mut sr = Vec::new();
    encode_udp_scrape(99, 8, &[ih, ih], &mut sr);
    assert_eq!(sr.len(), 56);
    let c_raw = [be(&[UDP_ACTION_CONNECT, 7]), 99u64.to_be_bytes().to_vec()].concat();
    assert_eq!(
        d4(&c_raw)?,
        Connect {
            tid: 7,
            conn_id: 99
        }
    );
    let p4 = vec![
        sa4([10, 10, 10, 5], 128),
        sa4([192, 168, 1, 2], 2021),
        sa4([192, 168, 1, 3], 2022),
    ];
    let hdr = be(&[UDP_ACTION_ANNOUNCE, 7, 3600, 10, 20]);
    let a4 = [hdr, CompactAddr::encode_v4(&p4), vec![0xff, 0xee]].concat();
    let cp4: Vec<_> = p4.into_iter().map(C4).collect();
    let ar = |tid, interval, leechers, seeders, peers| Announce {
        tid,
        interval,
        leechers,
        seeders,
        peers,
    };
    assert_eq!(d4(&a4)?, ar(7, 3600, 10, 20, cp4));
    let s6 = sa6([0x20; 16], 51413);
    let a6 = [
        be(&[UDP_ACTION_ANNOUNCE, 9, 60, 1, 2]),
        CompactAddr::encode_v6(&[s6]),
    ]
    .concat();
    assert_eq!(
        UdpResponse::decode(&a6, UdpFamily::V6)?,
        ar(9, 60, 1, 2, vec![C6(s6)])
    );
    let sc = Scrape {
        tid: 8,
        entries: vec![[5, 12, 3]],
    };
    assert_eq!(d4(&be(&[UDP_ACTION_SCRAPE, 8, 5, 12, 3]))?, sc);
    let eh = be(&[UDP_ACTION_ERROR, 4]);
    let er = |m: &str| Error(4, m.into());
    assert_eq!(
        (d4(&eh)?, d4(&[eh, b"bad".to_vec()].concat())?),
        (er("Unknown error"), er("bad"))
    );
    assert!(d4(&[0u8; 15]).is_err() && d4(&[0u8; 17]).is_err() && d4(&be(&[99, 1])).is_err());
    assert!(d4(&be(&[UDP_ACTION_SCRAPE, 1, 0, 0])).is_err());
    assert!(d4(&be(&[UDP_ACTION_ANNOUNCE, 1, 0])).is_err());
    let (id, target, ih) = ([0x11; 20], [0x22; 20], InfoHash::from_bytes([0x33; 20]));
    let msg = |t: &[u8], body| KrpcMessage {
        tid: t.to_vec(),
        body,
    };
    let ping = msg(b"pn01", Query(Ping(id)));
    let penc = ping.encode()?;
    let exp = [
        b"d1:ad2:id20:".as_slice(),
        &id,
        b"e1:q4:ping1:t4:pn011:y1:qe",
    ]
    .concat();
    assert_eq!((&penc, KrpcMessage::decode(&penc)?), (&exp, ping));
    let reply = KrpcReply {
        id,
        nodes: vec![KrpcNode {
            id: target,
            addr: C4(sa4([1, 2, 3, 4], 5000)),
        }],
        nodes6: vec![KrpcNode {
            id: target,
            addr: C6(sa6([9; 16], 5001)),
        }],
        values: vec![C4(sa4([5, 6, 7, 8], 6000)), C6(sa6([8; 16], 6001))],
        token: Some(b"tok8byte".to_vec()),
    };
    let a = AnnouncePeer {
        id,
        info_hash: ih,
        port: 6881,
        implied_port: true,
        token: b"tok".into(),
    };
    for m in [
        msg(
            b"fn",
            Query(FindNode {
                id,
                target,
                want: KrpcWant { v4: true, v6: true },
            }),
        ),
        msg(
            b"gp",
            Query(GetPeers {
                id,
                info_hash: ih,
                want: KrpcWant {
                    v4: true,
                    v6: false,
                },
            }),
        ),
        msg(b"ap", Query(a)),
        msg(b"rp", Reply(reply)),
        msg(b"er", KrpcBody::Error(203, "bad".into())),
    ] {
        assert_eq!(KrpcMessage::decode(&m.encode()?)?, m);
    }
    let cap = |r| msg(b"t", Reply(r)).encode();
    assert!(msg(b"", Query(Ping(id))).encode().is_err());
    assert!(
        msg(&vec![1; PARSE_TID_LEN.saturating_add(1)], Query(Ping(id)))
            .encode()
            .is_err()
    );
    let kr = || KrpcReply {
        id,
        ..Default::default()
    };
    let tok = vec![2; PARSE_TOKEN_LEN.saturating_add(1)];
    assert!(
        cap(KrpcReply {
            token: Some(tok),
            ..kr()
        })
        .is_err()
    );
    let n4 = vec![
        KrpcNode {
            id,
            addr: C4(sa4([1; 4], 1))
        };
        17
    ];
    let n6 = vec![
        KrpcNode {
            id,
            addr: C6(sa6([1; 16], 1))
        };
        17
    ];
    let (v4, v6) = (
        vec![C4(sa4([1; 4], 1)); 342],
        vec![C6(sa6([1; 16], 1)); 114],
    );
    assert_eq!(
        cap(KrpcReply { nodes: n4, ..kr() }),
        Err(tl(PARSE_NODES_LEN))
    );
    assert_eq!(
        cap(KrpcReply { nodes6: n6, ..kr() }),
        Err(tl(PARSE_NODES6_LEN))
    );
    assert_eq!(
        cap(KrpcReply { values: v4, ..kr() }),
        Err(tl(PARSE_VALUES_LEN))
    );
    assert_eq!(
        cap(KrpcReply { values: v6, ..kr() }),
        Err(tl(PARSE_VALUES_LEN))
    );
    let deep = b"d1:ad2:id20:aaaaaaaaaaaaaaaaaaaa1:xllllllllleee1:q4:ping1:t2:aa1:y1:qe";
    assert_eq!(
        KrpcMessage::decode(deep),
        Err(CodecError::TooDeep {
            max: MAX_DEPTH_TRACKER
        })
    );
    for (k, n) in [(b"nodes".as_slice(), 27), (b"nodes6".as_slice(), 39)] {
        let rd = D([
            (b"id".to_vec(), B(id.to_vec())),
            (k.to_vec(), B(vec![0; n])),
        ]
        .into());
        let d = bdict(&[
            (b"t", B(b"aa".to_vec())),
            (b"y", B(b"r".to_vec())),
            (b"r", rd),
        ]);
        assert!(KrpcMessage::decode(&d).is_err());
    }
    Ok(())
}
