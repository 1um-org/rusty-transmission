#![no_main]
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use libfuzzer_sys::fuzz_target;
use tr_codec::bencode::{self, BencValue};
use tr_codec::json::state_files::{
    encode_bandwidth_groups, encode_queue_json, encode_stats_json, parse_bandwidth_groups,
    parse_object, parse_queue_json, parse_stats_benc, parse_stats_json, StatsData,
};
use tr_codec::json::{
    encode_rpc, parse_rpc, rpc_error_response, sanitize_non_finite_f64, RpcPayload, Value,
};

const MAX_RAW_JSON: usize = 1_048_576;

fuzz_target!(|input: &[u8]| {
    let raw = input
        .get(..input.len().min(MAX_RAW_JSON))
        .unwrap_or_default();
    if !check_raw(raw) {
        std::process::abort();
    }
    if let Some(bytes) = input.first_chunk::<4>() {
        if !check(u32::from_le_bytes(*bytes)) {
            std::process::abort();
        }
    }
});

fn check_raw(data: &[u8]) -> bool {
    let encoded = |value| encode_rpc(&value).ok();
    let rpc = match parse_rpc(data) {
        Ok(RpcPayload::Single(value)) => encoded(value.clone())
            .is_some_and(|text| parse_rpc(text.as_bytes()) == Ok(RpcPayload::Single(value))),
        Ok(RpcPayload::Batch(items)) => encoded(Value::Array(items.clone()))
            .is_some_and(|text| parse_rpc(text.as_bytes()) == Ok(RpcPayload::Batch(items))),
        Ok(RpcPayload::InvalidBatch(error)) => {
            error.pointer("/error/code").and_then(Value::as_i64) == Some(-32600)
        }
        Err(_) => true,
    };
    let object = parse_object(data).ok().is_none_or(|map| {
        encoded(Value::Object(map.clone()))
            .is_some_and(|text| parse_object(text.as_bytes()) == Ok(map))
    });
    let queue = parse_queue_json(data).ok().is_none_or(|queue| {
        encode_queue_json(&queue).is_ok_and(|text| {
            let filtered: Vec<_> = queue.into_iter().filter(|name| !name.is_empty()).collect();
            parse_queue_json(text.as_bytes()) == Ok(filtered)
        })
    });
    let stats = parse_stats_benc(data).ok().is_none_or(|stats| {
        encode_stats_json(&stats).is_ok_and(|text| parse_stats_json(text.as_bytes()) == Ok(stats))
    });
    let stats_json = parse_stats_json(data).ok().is_none_or(|stats| {
        encode_stats_json(&stats).is_ok_and(|text| parse_stats_json(text.as_bytes()) == Ok(stats))
    });
    let groups = parse_bandwidth_groups(data).ok().is_none_or(|groups| {
        encode_bandwidth_groups(&groups)
            .is_ok_and(|text| parse_bandwidth_groups(text.as_bytes()) == Ok(groups))
    });
    rpc && object && queue && stats && stats_json && groups
}

fn check(seed: u32) -> bool {
    let ratio = sanitize_non_finite_f64(f64::from(seed) / 10.0);
    let params = Value::Object(
        [("ratio_limit".into(), ratio.clone())]
            .into_iter()
            .collect(),
    );
    let request = Value::Object(
        [
            ("jsonrpc".into(), "2.0".into()),
            ("method".into(), "session_set".into()),
            ("id".into(), seed.into()),
            ("params".into(), params),
        ]
        .into_iter()
        .collect(),
    );
    let Ok(single) = encode_rpc(&request) else {
        return false;
    };
    let notice = Value::Object(
        [
            ("jsonrpc".into(), "2.0".into()),
            ("method".into(), "session_get".into()),
        ]
        .into_iter()
        .collect(),
    );
    let batch = vec![request.clone(), notice];
    let Ok(wire) = encode_rpc(&Value::Array(batch.clone())) else {
        return false;
    };
    let Ok(object) = parse_object(single.as_bytes()) else {
        return false;
    };
    let empty_batch = parse_rpc(b"[]");
    parse_rpc(single.as_bytes()) == Ok(RpcPayload::Single(request))
        && parse_rpc(wire.as_bytes()) == Ok(RpcPayload::Batch(batch))
        && matches!(empty_batch, Ok(RpcPayload::InvalidBatch(error))
            if error == rpc_error_response(Value::Null, -32600, "Invalid Request")
                && error.pointer("/error/code").and_then(Value::as_i64) == Some(-32600)
                && error.get("id") == Some(&Value::Null))
        && object
            .get("params")
            .and_then(|value| value.get("ratio_limit"))
            == Some(&ratio)
        && sanitize_non_finite_f64(f64::INFINITY) == Value::Null
        && state_files(seed)
}

fn state_files(seed: u32) -> bool {
    let queue = [
        format!("{seed}.torrent"),
        String::new(),
        "fixture.magnet".to_owned(),
    ];
    let Ok(encoded) = encode_queue_json(&queue) else {
        return false;
    };
    let expected: Vec<_> = queue.into_iter().filter(|item| !item.is_empty()).collect();
    let stats = bencode::encode(&BencValue::Dict(BTreeMap::from([
        (
            b"files-added".to_vec(),
            BencValue::Int(i64::from(seed % 100)),
        ),
        (
            b"downloaded_bytes".to_vec(),
            BencValue::Int(i64::from(seed)),
        ),
        (b"session_count".to_vec(), BencValue::Int(1)),
    ])));
    parse_queue_json(encoded.as_bytes()) == Ok(expected)
        && parse_stats_benc(&stats)
            == Ok(StatsData {
                files_added: u64::from(seed % 100),
                downloaded_bytes: u64::from(seed),
                session_count: 1,
                ..StatsData::default()
            })
}
