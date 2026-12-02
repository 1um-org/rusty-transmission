use core::ops::Range;
use std::collections::BTreeMap;

use serde_json::json;

use super::state_files::{
    BandwidthGroup, StatsData, encode_bandwidth_groups, encode_pretty, encode_queue_json,
    encode_settings, encode_stats_json, parse_bandwidth_groups, parse_object, parse_queue_json,
    parse_settings, parse_stats_benc, parse_stats_json,
};
use super::{
    MAX_JSON_DEPTH, RpcPayload, Value, encode_rpc, parse, parse_rpc, sanitize_non_finite_f64,
};
use crate::CodecError;
use crate::bencode::{
    self, BencEvent, BencValue, BencVisitor, MAX_DEPTH_DEFAULT, MAX_DEPTH_METAINFO,
    MAX_DEPTH_TRACKER,
};

struct SpanLog(Vec<(&'static str, Range<usize>)>);

impl BencVisitor for SpanLog {
    fn on_event(&mut self, event: BencEvent<'_>, span: Range<usize>) -> Result<(), CodecError> {
        let kind = match event {
            BencEvent::Int(_) => "int",
            BencEvent::Bytes(_) => "bytes",
            BencEvent::StartList => "list_start",
            BencEvent::EndList => "list_end",
            BencEvent::StartDict => "dict_start",
            BencEvent::DictKey(_) => "dict_key",
            BencEvent::EndDict => "dict_end",
        };
        self.0.push((kind, span));
        Ok(())
    }
}

fn nested_json_array(depth: usize) -> String {
    format!("{}1{}", "[".repeat(depth), "]".repeat(depth))
}

fn nested_json_object(depth: usize) -> String {
    let inner = depth.saturating_sub(1);
    format!("{}{{}}{}", "{\"a\":".repeat(inner), "}".repeat(inner))
}

#[test]
fn bencode_depth_canonical_malformed_dup_and_spans() -> Result<(), CodecError> {
    for max in [MAX_DEPTH_TRACKER, MAX_DEPTH_METAINFO, MAX_DEPTH_DEFAULT] {
        let ok = format!("{}i1e{}", "l".repeat(max), "e".repeat(max));
        let too_deep = format!("{}i1e{}", "l".repeat(max + 1), "e".repeat(max + 1));
        assert!(bencode::decode(ok.as_bytes(), max).is_ok());
        assert_eq!(
            bencode::decode(too_deep.as_bytes(), max),
            Err(CodecError::TooDeep { max })
        );
    }

    let decoded = bencode::decode(b"lld1:bi32e1:ai64eeee", MAX_DEPTH_DEFAULT)?;
    assert_eq!(bencode::encode(&decoded), b"lld1:ai64e1:bi32eeee");

    assert_eq!(
        bencode::decode_prefix(b"leee", MAX_DEPTH_DEFAULT)?,
        (BencValue::List(Vec::new()), 2)
    );
    assert_eq!(
        bencode::decode(b"leee", MAX_DEPTH_DEFAULT),
        Err(CodecError::TrailingBytes { count: 2 })
    );
    assert!(matches!(
        bencode::decode(b"l1:a1:b1:c", MAX_DEPTH_DEFAULT),
        Err(CodecError::UnexpectedEof(_))
    ));
    assert!(matches!(
        bencode::decode(b"1:", MAX_DEPTH_DEFAULT),
        Err(CodecError::UnexpectedEof(_))
    ));

    let dup = bencode::decode(b"d1:ai1e1:ai2ee", MAX_DEPTH_DEFAULT)?;
    assert_eq!(dup.get(b"a").and_then(BencValue::as_int), Some(2));

    let payload = b"d4:infod3:keyi7eee";
    let mut log = SpanLog(Vec::new());
    assert_eq!(
        bencode::decode_stream(payload, MAX_DEPTH_DEFAULT, &mut log)?,
        payload.len()
    );
    assert_eq!(
        log.0,
        vec![
            ("dict_start", 0..1),
            ("dict_key", 1..7),
            ("dict_start", 7..8),
            ("dict_key", 8..13),
            ("int", 13..16),
            ("dict_end", 7..17),
            ("dict_end", 0..18),
        ]
    );
    assert_eq!(payload.get(7..17), Some(b"d3:keyi7ee".as_slice()));
    assert_eq!(payload.get(0..18), Some(payload.as_slice()));
    Ok(())
}

#[test]
fn json_depth_eof_trailing_rpc_and_floats() -> Result<(), CodecError> {
    assert!(parse(nested_json_array(MAX_JSON_DEPTH).as_bytes()).is_ok());
    assert_eq!(
        parse(nested_json_array(MAX_JSON_DEPTH + 1).as_bytes()),
        Err(CodecError::TooDeep {
            max: MAX_JSON_DEPTH
        })
    );
    assert!(matches!(parse(b""), Err(CodecError::UnexpectedEof(_))));
    assert!(matches!(
        parse(b" \t\r\n "),
        Err(CodecError::UnexpectedEof(_))
    ));
    assert_eq!(
        parse(b"{\"a\":1}tail"),
        Err(CodecError::TrailingBytes { count: 4 })
    );

    let RpcPayload::InvalidBatch(err_val) = parse_rpc(b"[]")? else {
        return Err(CodecError::Invalid("expected InvalidBatch".into()));
    };
    assert_eq!(
        err_val
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(Value::as_i64),
        Some(-32600)
    );
    assert!(matches!(
        parse_rpc(b"{\"jsonrpc\":\"2.0\",\"id\":1}")?,
        RpcPayload::Single(_)
    ));
    let RpcPayload::Batch(items) = parse_rpc(b"[{\"id\":1},{\"id\":2}]")? else {
        return Err(CodecError::Invalid("expected Batch".into()));
    };
    assert_eq!(items.len(), 2);
    assert!(matches!(parse_rpc(b"42"), Err(CodecError::Invalid(_))));
    assert!(matches!(parse_rpc(b"\"s\""), Err(CodecError::Invalid(_))));
    let compact = encode_rpc(&json!({ "jsonrpc": "2.0", "id": 1 }))?;
    assert!(!compact.chars().any(char::is_whitespace));

    assert_eq!(sanitize_non_finite_f64(f64::INFINITY), Value::Null);
    assert_eq!(sanitize_non_finite_f64(f64::NEG_INFINITY), Value::Null);
    assert_eq!(sanitize_non_finite_f64(f64::NAN), Value::Null);
    assert_eq!(serde_json::to_value(f64::INFINITY)?, Value::Null);
    let non_finite = json!({ "inf": f64::INFINITY, "ninf": f64::NEG_INFINITY, "nan": f64::NAN });
    assert_eq!(
        encode_rpc(&non_finite)?,
        r#"{"inf":null,"nan":null,"ninf":null}"#
    );
    assert_eq!(
        encode_pretty(&non_finite)?,
        "{\n    \"inf\": null,\n    \"nan\": null,\n    \"ninf\": null\n}"
    );
    assert_eq!(encode_rpc(&json!(1e-10_f64))?, "1e-10");
    assert_eq!(encode_rpc(&json!(0.1_f64))?, "0.1");
    assert_eq!(parse(b"2275655680")?.as_u64(), Some(2275655680));
    assert_eq!(encode_rpc(&json!(2275655680_u64))?, "2275655680");
    Ok(())
}

#[test]
fn settings_and_queue_json_roundtrip() -> Result<(), CodecError> {
    let deep_obj = nested_json_object(MAX_JSON_DEPTH + 1);
    for raw in [
        b"".as_slice(),
        b" \n\t ",
        b"{} x",
        deep_obj.as_bytes(),
        b"[]",
        b"42",
    ] {
        assert!(parse_object(raw).is_err());
        assert!(parse_settings(raw).is_err());
    }
    assert_eq!(
        parse_object(deep_obj.as_bytes()),
        Err(CodecError::TooDeep {
            max: MAX_JSON_DEPTH
        })
    );
    assert!(matches!(parse_settings(b"[]"), Err(CodecError::Invalid(_))));

    assert_eq!(encode_settings(&serde_json::Map::new())?, "{}");
    let mut map = serde_json::Map::new();
    map.insert("z".into(), json!(1));
    map.insert("a".into(), json!(true));
    let encoded_settings = encode_settings(&map)?;
    assert_eq!(encoded_settings, "{\n    \"a\": true,\n    \"z\": 1\n}");
    assert!(!encoded_settings.ends_with('\n'));

    assert_eq!(encode_queue_json(&[])?, "[]");
    assert_eq!(encode_queue_json(&["".into()])?, "[]");
    assert_eq!(
        encode_queue_json(&["".into(), "a.torrent".into(), "".into(), "b.torrent".into()])?,
        "[\n    \"a.torrent\",\n    \"b.torrent\"\n]"
    );
    assert_eq!(
        parse_queue_json(br#"[1, "a.torrent", null, {}, "b.torrent"]"#)?,
        vec!["a.torrent".to_owned(), "b.torrent".to_owned()]
    );
    assert_eq!(parse_queue_json(b"{}")?, Vec::<String>::new());
    Ok(())
}

#[test]
fn bandwidth_groups_and_stats_codecs() -> Result<(), CodecError> {
    let bg_json = br#"{
        "zeta": { "download_limit": 77.0, "upload_limit": 77, "name": "wrong", "download_limited": true },
        "alpha": { "honors_session_limits": false, "upload_limited": true },
        "skip_num": 123,
        "skip_arr": []
    }"#;
    let groups = parse_bandwidth_groups(bg_json)?;
    assert_eq!(groups.len(), 2);
    assert_eq!(
        groups.get("zeta"),
        Some(&BandwidthGroup {
            download_limit: 77,
            download_limited: true,
            honors_session_limits: true,
            name: "zeta".into(),
            upload_limit: 77,
            upload_limited: false,
        })
    );
    assert_eq!(
        groups.get("alpha"),
        Some(&BandwidthGroup {
            honors_session_limits: false,
            name: "alpha".into(),
            upload_limited: true,
            ..BandwidthGroup::default()
        })
    );

    let encoded_bg = encode_bandwidth_groups(&groups)?;
    assert!(!encoded_bg.ends_with('\n'));
    let expected_bg = "{\n    \"alpha\": {\n        \"download_limit\": 0,\n        \"download_limited\": false,\n        \"honors_session_limits\": false,\n        \"name\": \"alpha\",\n        \"upload_limit\": 0,\n        \"upload_limited\": true\n    },\n    \"zeta\": {\n        \"download_limit\": 77,\n        \"download_limited\": true,\n        \"honors_session_limits\": true,\n        \"name\": \"zeta\",\n        \"upload_limit\": 77,\n        \"upload_limited\": false\n    }\n}";
    assert_eq!(encoded_bg, expected_bg);
    assert_eq!(encode_bandwidth_groups(&BTreeMap::new())?, "{}");

    let stats = StatsData {
        downloaded_bytes: 100,
        files_added: 3,
        seconds_active: 45,
        session_count: 2,
        uploaded_bytes: 50,
    };
    let encoded_stats = encode_stats_json(&stats)?;
    assert!(!encoded_stats.ends_with('\n'));
    assert_eq!(
        encoded_stats,
        "{\n    \"downloaded_bytes\": 100,\n    \"files_added\": 3,\n    \"seconds_active\": 45,\n    \"session_count\": 2,\n    \"uploaded_bytes\": 50\n}"
    );
    assert_eq!(
        parse_stats_json(br#"{"downloaded_bytes":"bad","files_added":7}"#)?,
        StatsData {
            files_added: 7,
            ..StatsData::default()
        }
    );
    assert_eq!(parse_stats_json(b"[]")?, StatsData::default());
    assert_eq!(
        parse_stats_json(
            br#"{"downloaded-bytes":10,"files-added":2,"seconds-active":30,"session-count":4,"uploaded-bytes":20}"#
        )?,
        StatsData { downloaded_bytes: 10, files_added: 2, seconds_active: 30, session_count: 4, uploaded_bytes: 20 }
    );

    let tr4 = b"d16:downloaded-bytesi10e11:files-addedi2e14:seconds-activei30e13:session-counti4e14:uploaded-bytesi20ee";
    assert_eq!(
        parse_stats_benc(tr4)?,
        StatsData {
            downloaded_bytes: 10,
            files_added: 2,
            seconds_active: 30,
            session_count: 4,
            uploaded_bytes: 20
        }
    );
    let tr5 = b"d16:downloaded_bytesi11e11:files_addedi3e14:seconds_activei31e13:session_counti5e14:uploaded_bytesi21ee";
    assert_eq!(
        parse_stats_benc(tr5)?,
        StatsData {
            downloaded_bytes: 11,
            files_added: 3,
            seconds_active: 31,
            session_count: 5,
            uploaded_bytes: 21
        }
    );
    assert_eq!(parse_stats_benc(b"le")?, StatsData::default());
    Ok(())
}
