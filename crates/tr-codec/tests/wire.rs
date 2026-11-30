#![forbid(unsafe_code)]

use tr_codec::crypto::sha1_digest;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::{
    BtHandshake, BtHandshakeFlags, decode_bt_handshake, decode_bt_handshake_prefix,
    decode_mse_step3_payload, encode_bt_handshake, encode_mse_step3_payload,
};
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery};
use tr_codec::wire::ltep::{LtepHandshake, UtMetadata};
use tr_codec::wire::pex::{PexPeer, UtPex};
use tr_codec::wire::tracker_dht::{
    UdpAnnounceReq, UdpEvent, UdpFamily, UdpResponse, encode_udp_connect, encode_udp_scrape,
};
use tr_codec::{CodecError, CompactAddr, InfoHash, PeerId, SocketAddr4, SocketAddr6};

#[test]
fn peer_frames_decode_incrementally_without_consuming_the_next_message() -> Result<(), CodecError> {
    let request = BtMsg::Request {
        index: 3,
        offset: 0x4000,
        length: 0x4000,
    };
    let mut stream = Vec::new();
    encode(&request, &mut stream)?;
    assert_eq!(stream, b"\0\0\0\x0d\x06\0\0\0\x03\0\0\x40\0\0\0\x40\0");
    let request_len = stream.len();
    let next = BtMsg::Bitfield(&[0x81, 0xc0]);
    encode(&next, &mut stream)?;
    for len in 0..request_len {
        let prefix = stream
            .get(..len)
            .ok_or(CodecError::Truncated("request fixture"))?;
        assert_eq!(decode_frame(prefix, None)?, None);
    }
    assert_eq!(decode_frame(&stream, None)?, Some((request, request_len)));
    let next_frame = stream
        .get(request_len..)
        .ok_or(CodecError::Truncated("bitfield fixture"))?;
    assert_eq!(
        decode_frame(next_frame, Some(10))?,
        Some((next, next_frame.len()))
    );
    assert!(decode_frame(next_frame, Some(8)).is_err());
    Ok(())
}

#[test]
fn ltep_and_pex_preserve_compact_addresses_and_extension_ids() -> Result<(), CodecError> {
    let hello = b"d1:md11:ut_metadatai3e6:ut_pexi1ee13:metadata_sizei20ee";
    let decoded = LtepHandshake::decode(hello)?;
    assert_eq!(decoded.extensions.ut_metadata, Some(3));
    assert_eq!(decoded.extensions.ut_pex, Some(1));
    assert_eq!(decoded.encode(true, true)?, hello);
    assert_eq!(decoded.encode(false, true)?, b"d1:md6:ut_pexi1eee");

    let metadata = UtMetadata::Request { piece: 0 };
    let mut metadata_bytes = Vec::new();
    metadata.encode(&mut metadata_bytes)?;
    assert_eq!(metadata_bytes, b"d8:msg_typei0e5:piecei0ee");
    assert_eq!(UtMetadata::decode(&metadata_bytes)?, metadata);

    let peer = SocketAddr4 {
        ip: [192, 168, 1, 2],
        port: 2021,
    };
    let bytes = b"d5:added6:\xc0\xa8\x01\x02\x07\xe57:added.f1:\x03e";
    let parsed = UtPex::decode(bytes)?;
    assert_eq!(
        parsed.added,
        [PexPeer {
            addr: peer,
            flags: 3
        }]
    );
    assert_eq!(parsed.encode(), bytes);
    Ok(())
}

#[test]
fn upstream_plaintext_handshake_and_mse_payload_framing() -> Result<(), CodecError> {
    let info_hash = InfoHash::from_bytes(sha1_digest(b"abcde"));
    let peer_id = PeerId::from_bytes(*b"-UW110Q-000000000000");
    let plaintext = [
        b"\x13BitTorrent protocol".as_slice(),
        &[0; 8],
        info_hash.as_bytes(),
        peer_id.as_bytes(),
    ]
    .concat();
    let flags = BtHandshakeFlags::default();
    assert_eq!(
        encode_bt_handshake(flags, &info_hash, &peer_id).as_slice(),
        plaintext
    );
    assert_eq!(
        decode_bt_handshake(&plaintext)?,
        BtHandshake {
            flags,
            info_hash,
            peer_id
        }
    );
    let prefix = plaintext
        .get(..48)
        .ok_or(CodecError::Truncated("handshake fixture"))?;
    assert_eq!(decode_bt_handshake_prefix(prefix)?, (flags, info_hash));
    assert!(decode_bt_handshake(prefix).is_err());

    let mut payload = Vec::new();
    encode_mse_step3_payload(2, b"", &plaintext, &mut payload)?;
    assert_eq!(
        payload.get(..16),
        Some(b"\0\0\0\0\0\0\0\0\0\0\0\x02\0\0\0\x44".as_slice())
    );
    assert_eq!(
        decode_mse_step3_payload(&payload)?,
        (2, plaintext.as_slice(), payload.len())
    );
    assert!(
        decode_mse_step3_payload(
            payload
                .get(..payload.len() - 1)
                .ok_or(CodecError::Truncated("MSE fixture"))?
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn udp_tracker_requests_match_network_byte_order() {
    let tid = 0x1234_5678;
    assert_eq!(
        encode_udp_connect(tid),
        *b"\0\0\x04\x17\x27\x10\x19\x80\0\0\0\0\x12\x34\x56\x78"
    );
    let info_hash = InfoHash::from_bytes([0x55; 20]);
    let other_hash = InfoHash::from_bytes([0x66; 20]);
    let peer_id = PeerId::from_bytes([0x33; 20]);
    let req = UdpAnnounceReq {
        conn_id: 99,
        tid,
        info_hash,
        peer_id,
        down: 2,
        left: 100,
        up: 1,
        event: UdpEvent::Started,
        ip_v4: 0,
        key: 0xcafe,
        num_want: 20,
        port: 80,
    };
    let expected = [
        b"\0\0\0\0\0\0\0\x63\0\0\0\x01\x12\x34\x56\x78".as_slice(),
        info_hash.as_bytes(),
        peer_id.as_bytes(),
        b"\0\0\0\0\0\0\0\x02\0\0\0\0\0\0\0\x64\0\0\0\0\0\0\0\x01",
        b"\0\0\0\x02\0\0\0\0\0\0\xca\xfe\0\0\0\x14\0\x50",
    ]
    .concat();
    assert_eq!(req.encode().as_slice(), expected);
    let mut scrape = Vec::new();
    encode_udp_scrape(99, tid, &[info_hash, other_hash], &mut scrape);
    assert_eq!(
        scrape,
        [
            b"\0\0\0\0\0\0\0\x63\0\0\0\x02\x12\x34\x56\x78".as_slice(),
            info_hash.as_bytes(),
            other_hash.as_bytes(),
        ]
        .concat()
    );
}

#[test]
fn upstream_udp_announce_decodes_both_compact_families() -> Result<(), CodecError> {
    let ipv4 = b"\x0a\x0a\x0a\x05\0\x80\xc0\xa8\x01\x02\x07\xe5\xc0\xa8\x01\x03\x07\xe6";
    let ipv6 = b"\xfd\x12\x34\x56\x78\x9a\0\x01\0\0\0\0\0\0\0\x01\0\x80\
                 \xfd\x12\x34\x56\x78\x9a\0\x01\0\0\0\0\0\0\0\x02\x07\xe5\
                 \xfd\x12\x34\x56\x78\x9a\0\x01\0\0\0\0\0\0\0\x03\x07\xe6";
    let v4_peers = [
        SocketAddr4 {
            ip: [10, 10, 10, 5],
            port: 128,
        },
        SocketAddr4 {
            ip: [192, 168, 1, 2],
            port: 2021,
        },
        SocketAddr4 {
            ip: [192, 168, 1, 3],
            port: 2022,
        },
    ]
    .map(CompactAddr::V4);
    let v6_peers = [(1, 128), (2, 2021), (3, 2022)].map(|(tail, port)| {
        let addr = 0xfd12_3456_789a_0001_0000_0000_0000_0000u128 + tail;
        CompactAddr::V6(SocketAddr6 {
            ip: addr.to_be_bytes(),
            port,
        })
    });
    let header = b"\0\0\0\x01\0\0\0\x09\0\0\x0e\x10\0\0\0\x0a\0\0\0\x14";
    for (family, bytes, peers) in [
        (UdpFamily::V4, ipv4.as_slice(), v4_peers),
        (UdpFamily::V6, ipv6.as_slice(), v6_peers),
    ] {
        let packet = [header.as_slice(), bytes].concat();
        assert_eq!(
            UdpResponse::decode(&packet, family)?,
            UdpResponse::Announce {
                tid: 9,
                interval: 3600,
                leechers: 10,
                seeders: 20,
                peers: peers.to_vec()
            }
        );
    }
    for invalid in [
        b"\0\0\0\0".as_slice(),
        b"\0\0\0\x09\0\0\0\x09",
        b"\0\0\0\0\0\0\0\x09",
    ] {
        assert!(UdpResponse::decode(invalid, UdpFamily::V4).is_err());
    }
    Ok(())
}

#[test]
fn dht_krpc_ping_and_announce_preserve_transaction_ids() -> Result<(), CodecError> {
    let ping = b"d1:ad2:id20:abcdefghij0123456789e1:q4:ping1:t2:aa1:y1:qe";
    let msg = KrpcMessage::decode(ping)?;
    assert_eq!(msg.tid, b"aa");
    assert_eq!(
        msg.body,
        KrpcBody::Query(KrpcQuery::Ping(*b"abcdefghij0123456789"))
    );
    assert_eq!(msg.encode()?, ping);

    let announce = b"d1:ad2:id20:abcdefghij012345678912:implied_porti1e\
                     9:info_hash20:0123456789abcdefghij4:porti6881e5:token4:tokne\
                     1:q13:announce_peer1:t2:ab1:y1:qe";
    let msg = KrpcMessage::decode(announce)?;
    assert_eq!(msg.tid, b"ab");
    assert_eq!(
        msg.body,
        KrpcBody::Query(KrpcQuery::AnnouncePeer {
            id: *b"abcdefghij0123456789",
            info_hash: InfoHash::from_bytes(*b"0123456789abcdefghij"),
            port: 6881,
            implied_port: true,
            token: b"tokn".to_vec(),
        })
    );
    assert_eq!(msg.encode()?, announce);
    Ok(())
}
