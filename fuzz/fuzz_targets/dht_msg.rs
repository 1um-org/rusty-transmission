#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::wire::krpc::{
    KrpcBody, KrpcMessage, KrpcNode, KrpcQuery, KrpcReply, KrpcWant, PARSE_TID_LEN, PARSE_TOKEN_LEN,
};
use tr_codec::{CodecError, CompactAddr, InfoHash, SocketAddr4, SocketAddr6};

#[derive(Arbitrary)]
struct Sample {
    id: [u8; 20],
    target: [u8; 20],
    tid_size: u8,
    token_size: u8,
    port: u16,
    want_v4: bool,
    want_v6: bool,
    implied_port: bool,
    nodes: u8,
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    let tid = bounded_bytes(input.id, input.tid_size, PARSE_TID_LEN);
    let token = bounded_bytes(input.target, input.token_size, PARSE_TOKEN_LEN);
    let id = input.id;
    let target = input.target;
    let info_hash = InfoHash(target);
    let want = KrpcWant {
        v4: input.want_v4,
        v6: input.want_v6,
    };
    for query in [
        KrpcQuery::Ping(id),
        KrpcQuery::FindNode { id, target, want },
        KrpcQuery::GetPeers {
            id,
            info_hash,
            want,
        },
        KrpcQuery::AnnouncePeer {
            id,
            info_hash,
            port: input.port.max(1),
            implied_port: input.implied_port,
            token: token.clone(),
        },
    ] {
        roundtrip(&tid, KrpcBody::Query(query));
    }
    roundtrip(&tid, KrpcBody::Reply(reply(&input, token)));
    roundtrip(&tid, KrpcBody::Error(203, "Protocol error".to_owned()));

    let over = KrpcMessage {
        tid: vec![0; PARSE_TID_LEN + 1],
        body: KrpcBody::Query(KrpcQuery::Ping(id)),
    };
    require(over.encode() == Err(CodecError::TooLarge { max: PARSE_TID_LEN }));
});

fn bounded_bytes(data: [u8; 20], count: u8, limit: usize) -> Vec<u8> {
    data.into_iter()
        .cycle()
        .take(usize::from(count) % limit + 1)
        .collect()
}

fn reply(input: &Sample, token: Vec<u8>) -> KrpcReply {
    let mut result = KrpcReply {
        id: input.id,
        token: Some(token),
        ..KrpcReply::default()
    };
    for n in 0..(input.nodes % 17) {
        let port = input.port.wrapping_add(u16::from(n)).max(1);
        let v4 = CompactAddr::V4(SocketAddr4 {
            ip: [192, 0, 2, n],
            port,
        });
        let v6 = CompactAddr::V6(SocketAddr6 {
            ip: (0x2001_0db8_u128 << 96 | u128::from(n)).to_be_bytes(),
            port,
        });
        result.nodes.push(KrpcNode {
            id: input.id,
            addr: v4,
        });
        result.nodes6.push(KrpcNode {
            id: input.target,
            addr: v6,
        });
        result.values.extend([v4, v6]);
    }
    result
}

fn roundtrip(tid: &[u8], body: KrpcBody) {
    let message = KrpcMessage {
        tid: tid.to_vec(),
        body,
    };
    let Ok(bytes) = message.encode() else {
        std::process::abort();
    };
    require(matches!(KrpcMessage::decode(&bytes),
        Ok(decoded) if decoded == message && decoded.encode() == Ok(bytes)));
}

fn check_raw(bytes: &[u8]) {
    let datagram = bytes.get(..bytes.len().min(16_384)).unwrap_or_default();
    let _ = std::hint::black_box(KrpcMessage::decode(datagram));
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
