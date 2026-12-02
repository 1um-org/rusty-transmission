#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::wire::tracker_dht::{
    encode_udp_connect, encode_udp_scrape, UdpAnnounceReq, UdpEvent, UdpFamily, UdpResponse,
    UDP_ACTION_ANNOUNCE, UDP_ACTION_CONNECT, UDP_ACTION_ERROR, UDP_ACTION_SCRAPE,
    UDP_CONNECT_MAGIC,
};
use tr_codec::{CompactAddr, InfoHash, PeerId, SocketAddr4, SocketAddr6};

#[derive(Arbitrary)]
struct Sample {
    transaction: u32,
    connection: u64,
    words: [u32; 3],
    info_hash: [u8; 20],
    peer_id: [u8; 20],
    port: u16,
    event: u8,
    count: u8,
    v6: bool,
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    check_requests(&input);
    check_responses(&input);
});

fn check_requests(input: &Sample) {
    let tid = input.transaction;
    let connection = input.connection;
    let mut expected = header64(UDP_CONNECT_MAGIC, UDP_ACTION_CONNECT, tid);
    require(encode_udp_connect(tid).as_slice() == expected);

    let hash = InfoHash(input.info_hash);
    expected = header64(connection, UDP_ACTION_SCRAPE, tid);
    expected.extend_from_slice(hash.as_bytes());
    let mut actual = Vec::new();
    encode_udp_scrape(connection, tid, &[hash], &mut actual);
    require(actual == expected);

    let [_, key, _] = input.words;
    let [down, left, up] = input.words.map(u64::from);
    let event = match input.event % 4 {
        0 => UdpEvent::None,
        1 => UdpEvent::Completed,
        2 => UdpEvent::Started,
        _ => UdpEvent::Stopped,
    };
    let req = UdpAnnounceReq {
        conn_id: connection,
        tid,
        info_hash: hash,
        peer_id: PeerId(input.peer_id),
        down,
        left,
        up,
        event,
        ip_v4: 0,
        key,
        num_want: 32,
        port: input.port,
    };
    expected = header64(connection, UDP_ACTION_ANNOUNCE, tid);
    expected.extend(input.info_hash);
    expected.extend(input.peer_id);
    expected.extend(
        [down, left, up]
            .iter()
            .flat_map(|value| value.to_be_bytes()),
    );
    push_words(&mut expected, &[u32::from(input.event % 4), 0, req.key, 32]);
    expected.extend(req.port.to_be_bytes());
    require(expected.len() == 98 && req.encode().as_slice() == expected);
}

fn check_responses(input: &Sample) {
    let family = if input.v6 {
        UdpFamily::V6
    } else {
        UdpFamily::V4
    };
    let tid = input.transaction;
    let mut packet = header(UDP_ACTION_CONNECT, tid);
    packet.extend(input.connection.to_be_bytes());
    require(
        UdpResponse::decode(&packet, family)
            == Ok(UdpResponse::Connect {
                tid,
                conn_id: input.connection,
            }),
    );
    let [interval, leechers, seeders] = input.words;
    packet = header(UDP_ACTION_ANNOUNCE, tid);
    push_words(&mut packet, &input.words);
    let peers = (0..input.count % 25)
        .map(|n| append_peer(&mut packet, family, n, input.port))
        .collect();
    require(
        UdpResponse::decode(&packet, family)
            == Ok(UdpResponse::Announce {
                tid,
                interval,
                leechers,
                seeders,
                peers,
            }),
    );

    packet = header(UDP_ACTION_SCRAPE, tid);
    let entries = [input.words, input.words.map(|value| value.wrapping_add(1))];
    for entry in entries {
        push_words(&mut packet, &entry);
    }
    require(
        UdpResponse::decode(&packet, family)
            == Ok(UdpResponse::Scrape {
                tid,
                entries: entries.to_vec(),
            }),
    );

    packet = header(UDP_ACTION_ERROR, tid);
    packet.extend_from_slice(b"fixture error");
    require(
        UdpResponse::decode(&packet, family) == Ok(UdpResponse::Error(tid, "fixture error".into())),
    );
}

fn append_peer(packet: &mut Vec<u8>, family: UdpFamily, n: u8, port: u16) -> CompactAddr {
    let port = port.wrapping_add(u16::from(n)).max(1);
    let peer = match family {
        UdpFamily::V4 => {
            let ip = [192, 0, 2, n];
            packet.extend(ip);
            CompactAddr::V4(SocketAddr4 { ip, port })
        }
        UdpFamily::V6 => {
            let ip = (0x2001_0db8_u128 << 96 | u128::from(n)).to_be_bytes();
            packet.extend(ip);
            CompactAddr::V6(SocketAddr6 { ip, port })
        }
    };
    packet.extend(port.to_be_bytes());
    peer
}

fn header(action: u32, transaction: u32) -> Vec<u8> {
    let mut packet = Vec::new();
    push_words(&mut packet, &[action, transaction]);
    packet
}

fn header64(connection: u64, action: u32, transaction: u32) -> Vec<u8> {
    let mut packet = connection.to_be_bytes().to_vec();
    push_words(&mut packet, &[action, transaction]);
    packet
}

fn push_words(packet: &mut Vec<u8>, words: &[u32]) {
    packet.extend(words.iter().flat_map(|word| word.to_be_bytes()));
}

fn check_raw(bytes: &[u8]) {
    let datagram = bytes.get(..bytes.len().min(65_507)).unwrap_or_default();
    for family in [UdpFamily::V4, UdpFamily::V6] {
        let _ = std::hint::black_box(UdpResponse::decode(datagram, family));
    }
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
