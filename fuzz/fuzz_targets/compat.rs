#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_METAINFO};
use tr_codec::compat::{
    convert_benc_incoming, convert_benc_outgoing, convert_jsonrpc,
    rpc_keys::{lookup_rpc, RPC_KEYS},
    session_keys::{lookup_session, SESSION_KEYS},
    Style,
};
use tr_codec::json::{self, Value};

#[derive(Arbitrary)]
struct Sample {
    rpc_index: u16,
    settings_index: u16,
    id: i64,
    value: i64,
    wanted: bool,
}

fuzz_target!(|bytes: &[u8]| {
    check_raw(bytes);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    let Some(&(current, legacy)) = RPC_KEYS.get(usize::from(input.rpc_index) % RPC_KEYS.len())
    else {
        std::process::abort();
    };
    require(lookup_rpc(current) == Some((current, legacy)));
    require(lookup_rpc(legacy) == Some((current, legacy)));

    let request = object([
        ("jsonrpc", "2.0".into()),
        ("method", "session_get".into()),
        ("id", input.id.into()),
        ("params", object([(current, input.value.into())])),
    ]);
    let expected = object([
        ("method", "session-get".into()),
        ("tag", input.id.into()),
        ("arguments", object([(legacy, input.value.into())])),
    ]);
    check_pair(request, expected);
    check_wanted(input.id, input.wanted);
    check_setting(input.settings_index, input.value);
});

fn check_pair(current: Value, legacy: Value) {
    require(convert_jsonrpc(current.clone(), Style::Tr4) == Ok(legacy.clone()));
    require(convert_jsonrpc(legacy, Style::Tr5) == Ok(current));
}

fn check_wanted(id: i64, wanted: bool) {
    let torrents = |item| {
        object([(
            "torrents",
            Value::Array(vec![object([("wanted", Value::Array(vec![item]))])]),
        )])
    };
    check_pair(
        object([
            ("jsonrpc", "2.0".into()),
            ("id", id.into()),
            ("result", torrents(wanted.into())),
        ]),
        object([
            ("tag", id.into()),
            ("result", "success".into()),
            ("arguments", torrents(i64::from(wanted).into())),
        ]),
    );
}

fn check_setting(index: u16, value: i64) {
    let Some(&(current, legacy)) = SESSION_KEYS.get(usize::from(index) % SESSION_KEYS.len()) else {
        std::process::abort();
    };
    require(lookup_session(current) == Some((current, legacy)));
    require(lookup_session(legacy) == Some((current, legacy)));

    let setting =
        |key: &str| BencValue::Dict([(key.as_bytes().to_vec(), BencValue::Int(value))].into());
    let mut current_value = setting(current);
    convert_benc_outgoing(&mut current_value, Style::Tr4);
    require(current_value == setting(legacy));
    convert_benc_incoming(&mut current_value, Style::Tr5);
    require(current_value == setting(current));
}

fn object<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn check_raw(bytes: &[u8]) {
    let bytes = bytes.get(..bytes.len().min(65_536)).unwrap_or_default();
    if let Ok(value) = json::parse(bytes) {
        let _ = std::hint::black_box(convert_jsonrpc(value.clone(), Style::Tr4));
        let _ = std::hint::black_box(convert_jsonrpc(value, Style::Tr5));
    }
    if let Ok(value) = bencode::decode(bytes, MAX_DEPTH_METAINFO) {
        for style in [Style::Tr4, Style::Tr5] {
            let mut settings = value.clone();
            convert_benc_incoming(&mut settings, style);
            convert_benc_outgoing(&mut settings, style);
            let _ = std::hint::black_box(settings);
        }
    }
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
