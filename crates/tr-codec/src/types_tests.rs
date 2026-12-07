use core::ops::Range;
use std::collections::BTreeMap;

use crate::bencode::{self, BencEvent, BencValue, BencVisitor, MAX_DEPTH_TRACKER};
use crate::clients::identify_peer;
use crate::json::{self, MAX_JSON_DEPTH, RpcPayload};
use crate::metainfo::{TorrentFile, TorrentMetainfo, ensure_unique_paths, sanitize_subpath};
use crate::resume::{legacy_resume_filename, resume_filename};
use crate::types::{parse_ipv4, parse_ipv6};
use crate::wire::{
    BtMsgId, MAX_LTEP_FRAME_LEN, MAX_METADATA_SIZE, METADATA_PIECE_SIZE, METADATA_REQ_Q,
};
use crate::{
    BoundedBody, CodecError, CompactAddr, InfoHash, InfoHashV2, IpAddr, IpCidr, PeerId, Port,
    SocketAddr4, SocketAddr6,
};

fn err_str(e: CodecError) -> String {
    e.to_string()
}

fn tf(path: &str, length: u64) -> TorrentFile {
    TorrentFile {
        path: path.to_owned(),
        length,
        begin_piece: 0,
        end_piece: 1,
        is_pad: false,
    }
}

struct SpanRecorder {
    events: Vec<(String, Range<usize>)>,
}

impl BencVisitor for SpanRecorder {
    fn on_event(&mut self, event: BencEvent<'_>, span: Range<usize>) -> Result<(), CodecError> {
        let tag = match event {
            BencEvent::Int(n) => format!("int:{n}"),
            BencEvent::Bytes(b) => format!("bytes:{}", String::from_utf8_lossy(b)),
            BencEvent::StartList => "list_start".to_owned(),
            BencEvent::EndList => "list_end".to_owned(),
            BencEvent::StartDict => "dict_start".to_owned(),
            BencEvent::DictKey(k) => format!("key:{}", String::from_utf8_lossy(k)),
            BencEvent::EndDict => "dict_end".to_owned(),
        };
        self.events.push((tag, span));
        Ok(())
    }
}

#[test]
fn info_hash_peer_id_and_port() -> Result<(), String> {
    let hex = "0123456789abcdef0123456789abcdef01234567";
    let ih = InfoHash::from_hex(hex).map_err(err_str)?;
    assert_eq!(ih.to_hex(), hex);
    assert_eq!(
        InfoHash::from_base32(&"A".repeat(32)).map_err(err_str)?,
        InfoHash::from_bytes([0u8; 20])
    );
    assert_eq!(
        InfoHash::from_base32(&"7".repeat(32)).map_err(err_str)?,
        InfoHash::from_bytes([0xff; 20])
    );
    assert!(InfoHash::from_hex("zz").is_err());
    assert!(InfoHash::from_base32("short").is_err());

    let btmh = format!("urn:btmh:1220{}", "ab".repeat(32));
    let v2 = InfoHashV2::from_btmh(&btmh).map_err(err_str)?;
    assert_eq!(v2.as_bytes(), &[0xab; 32]);
    assert!(InfoHashV2::from_btmh("urn:btmh:9999").is_err());

    let pid = PeerId::from_random_bytes(PeerId::TR4140_PREFIX, [7u8; 12]);
    assert!(pid.is_valid_mod36());
    assert_eq!(
        pid.as_bytes().get(..8),
        Some(PeerId::TR4140_PREFIX.as_slice())
    );
    let mut bad = *pid.as_bytes();
    if let Some(last) = bad.last_mut() {
        *last = b'!';
    }
    assert!(!PeerId::from_bytes(bad).is_valid_mod36());

    assert!(Port::new(0).is_err());
    assert_eq!(Port::new(51413).map_err(err_str)?.get(), 51413);
    Ok(())
}

#[test]
fn ip_compact_cidr_and_bounded_body() -> Result<(), String> {
    assert!(parse_ipv4("01.0.0.1").is_err());
    assert_eq!(parse_ipv4("0.0.0.0").map_err(err_str)?, [0, 0, 0, 0]);
    assert_eq!(
        parse_ipv6("::1").map_err(err_str)?,
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
    );
    assert_eq!(
        parse_ipv6("::ffff:192.0.2.1").map_err(err_str)?,
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 192, 0, 2, 1]
    );
    assert!(parse_ipv6(":::").is_err());

    let v4 = vec![SocketAddr4 {
        ip: [192, 0, 2, 1],
        port: 6881,
    }];
    assert_eq!(
        CompactAddr::decode_v4(&CompactAddr::encode_v4(&v4)).map_err(err_str)?,
        v4
    );
    let v6 = vec![SocketAddr6 {
        ip: parse_ipv6("2001:db8::1").map_err(err_str)?,
        port: 51413,
    }];
    assert_eq!(
        CompactAddr::decode_v6(&CompactAddr::encode_v6(&v6)).map_err(err_str)?,
        v6
    );

    assert!(
        IpCidr::parse("0.0.0.0/0")
            .map_err(err_str)?
            .contains(IpAddr::V4([1, 2, 3, 4]))
    );
    let net10 = IpCidr::parse("10.0.0.0/8").map_err(err_str)?;
    assert!(net10.contains(IpAddr::V4([10, 42, 0, 1])));
    assert!(!net10.contains(IpAddr::V4([11, 0, 0, 1])));
    let link_local = IpCidr::parse("fe80::/10").map_err(err_str)?;
    assert!(link_local.contains(IpAddr::V6(parse_ipv6("fe80::1").map_err(err_str)?)));
    assert!(link_local.contains(IpAddr::V6(parse_ipv6("febf::1").map_err(err_str)?)));
    assert!(!link_local.contains(IpAddr::V6(parse_ipv6("fec0::1").map_err(err_str)?)));

    assert_eq!(BoundedBody::rpc(vec![1, 2, 3]).map_err(err_str)?.len(), 3);
    assert_eq!(
        BoundedBody::new(vec![0; 5], 4),
        Err(CodecError::TooLarge { max: 4 })
    );
    Ok(())
}

#[test]
fn bencode_decode_stream_encode_and_rejects() -> Result<(), String> {
    let ok_nested = format!(
        "{}i1e{}",
        "l".repeat(MAX_DEPTH_TRACKER),
        "e".repeat(MAX_DEPTH_TRACKER)
    );
    assert!(bencode::decode(ok_nested.as_bytes(), MAX_DEPTH_TRACKER).is_ok());
    let too_deep = format!("l{ok_nested}e");
    assert_eq!(
        bencode::decode(too_deep.as_bytes(), MAX_DEPTH_TRACKER),
        Err(CodecError::TooDeep {
            max: MAX_DEPTH_TRACKER
        })
    );

    assert_eq!(
        bencode::decode_prefix(b"i-42etail", MAX_DEPTH_TRACKER).map_err(err_str)?,
        (BencValue::Int(-42), 5)
    );

    let dup_payload = b"d1:ai1e1:ai2ee";
    let mut rec = SpanRecorder { events: Vec::new() };
    let consumed =
        bencode::decode_stream(dup_payload, MAX_DEPTH_TRACKER, &mut rec).map_err(err_str)?;
    assert_eq!(consumed, dup_payload.len());
    assert_eq!(
        rec.events,
        vec![
            ("dict_start".to_owned(), 0..1),
            ("key:a".to_owned(), 1..4),
            ("int:1".to_owned(), 4..7),
            ("key:a".to_owned(), 7..10),
            ("int:2".to_owned(), 10..13),
            ("dict_end".to_owned(), 0..14),
        ]
    );
    let decoded = bencode::decode(dup_payload, MAX_DEPTH_TRACKER).map_err(err_str)?;
    assert_eq!(decoded.get(b"a"), Some(&BencValue::Int(2)));

    let mut dict = BTreeMap::new();
    dict.insert(b"z".to_vec(), BencValue::Int(2));
    dict.insert(b"a".to_vec(), BencValue::Int(1));
    assert_eq!(bencode::encode(&BencValue::Dict(dict)), b"d1:ai1e1:zi2ee");

    assert!(bencode::decode(b"i04e", MAX_DEPTH_TRACKER).is_err());
    assert!(bencode::decode(b"i-0e", MAX_DEPTH_TRACKER).is_err());
    assert_eq!(
        bencode::decode(b"i1ex", MAX_DEPTH_TRACKER),
        Err(CodecError::TrailingBytes { count: 1 })
    );
    Ok(())
}

#[test]
fn json_depth_rpc_sanitize_and_encode() -> Result<(), String> {
    let (pref_val, used) = json::parse_prefix(b"{\"k\":2}tail").map_err(err_str)?;
    assert_eq!(pref_val, serde_json::json!({"k": 2}));
    assert_eq!(used, 7);

    let ok_json = format!(
        "{}1{}",
        "[".repeat(MAX_JSON_DEPTH),
        "]".repeat(MAX_JSON_DEPTH)
    );
    assert!(json::parse(ok_json.as_bytes()).is_ok());
    let deep_json = format!("[{ok_json}]");
    assert_eq!(
        json::parse(deep_json.as_bytes()),
        Err(CodecError::TooDeep {
            max: MAX_JSON_DEPTH
        })
    );

    let RpcPayload::InvalidBatch(err_obj) = json::parse_rpc(b"[]").map_err(err_str)? else {
        return Err("expected InvalidBatch for empty JSON-RPC array".to_owned());
    };
    let code = err_obj
        .get("error")
        .and_then(|e| e.get("code"))
        .and_then(json::Value::as_i64);
    assert_eq!(code, Some(-32600));

    assert_eq!(
        json::sanitize_non_finite_f64(f64::INFINITY),
        json::Value::Null
    );
    assert_eq!(json::sanitize_non_finite_f64(f64::NAN), json::Value::Null);

    let encoded =
        json::encode_rpc(&serde_json::json!({"jsonrpc": "2.0", "id": 1})).map_err(err_str)?;
    assert_eq!(
        json::parse(encoded.as_bytes()).map_err(err_str)?,
        serde_json::json!({"jsonrpc": "2.0", "id": 1})
    );
    Ok(())
}

#[test]
fn metainfo_resume_clients_and_wire() -> Result<(), String> {
    assert_eq!(sanitize_subpath(".", true), "_.");
    assert_eq!(sanitize_subpath("..", true), "_..");
    assert_eq!(sanitize_subpath("a/b", true), "a/b");
    assert_eq!(sanitize_subpath("a\\b", false), "a_b");

    let dup_files = vec![tf("dir/a.bin", 10), tf("dir/a.bin", 20)];
    assert!(matches!(
        ensure_unique_paths(&dup_files),
        Err(CodecError::Invalid(_))
    ));

    let video_meta = TorrentMetainfo {
        files: vec![tf("track.mp3", 100), tf("clip.mp4", 500)],
        ..TorrentMetainfo::default()
    };
    assert_eq!(video_meta.primary_mime_type(), "video/mp4");

    let audio_meta = TorrentMetainfo {
        files: vec![tf("track.mp3", 900), tf("clip.mp4", 100)],
        ..TorrentMetainfo::default()
    };
    assert_eq!(audio_meta.primary_mime_type(), "audio/mpeg");

    let hash = InfoHash::from_bytes([0xab; 20]);
    assert_eq!(
        resume_filename(&hash),
        "abababababababababababababababababababab.resume"
    );
    assert_eq!(
        legacy_resume_filename("ubuntu", &hash),
        "ubuntu.abababababababab.resume"
    );

    assert_eq!(identify_peer(b"-TR4140-000000000000"), "Transmission 4.1.4");
    let mut bs = [0u8; 20];
    if let Some(head) = bs.get_mut(..4) {
        head.copy_from_slice(&[0, 3, b'B', b'S']);
    }
    assert_eq!(identify_peer(&bs), "BitSpirit 3");

    assert_eq!(MAX_LTEP_FRAME_LEN, 1_048_576);
    assert_eq!(MAX_METADATA_SIZE, 33_554_432);
    assert_eq!(METADATA_PIECE_SIZE, 16_384);
    assert_eq!(METADATA_REQ_Q, 64);
    assert_eq!(BtMsgId::try_from(20).map_err(err_str)?, BtMsgId::Ltep);
    Ok(())
}
