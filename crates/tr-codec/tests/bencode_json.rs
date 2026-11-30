#![forbid(unsafe_code)]

use std::error::Error;
use std::ops::Range;

use serde::{Deserialize, Serialize};
use serde_json::json as value;
use tr_codec::CodecError;
use tr_codec::bencode::{self, BencEvent, BencValue, BencVisitor, MAX_DEPTH_DEFAULT};
use tr_codec::json::{self, MAX_JSON_DEPTH, RpcPayload};

#[test]
fn upstream_bencode_integer_string_and_container_cases() -> Result<(), CodecError> {
    for (raw, expected) in [
        ("i0e", 0),
        ("i64e", 64),
        ("i-10e", -10),
        ("i9223372036854775807e", i64::MAX),
        ("i-9223372036854775808e", i64::MIN),
    ] {
        assert_eq!(
            bencode::decode(raw.as_bytes(), MAX_DEPTH_DEFAULT)?,
            BencValue::Int(expected)
        );
    }
    for raw in [
        "",
        " ",
        "i-03e",
        "i03e",
        "i-0e",
        "i9223372036854775808e",
        "i",
        "i3x3e",
        "i3",
        "1:",
        "0",
        "l1:a1:b1:c",
        "d1:ai0e1:be",
        "d14:failure reason119:The tracker was unable to process your request. It may be down, overloaded, under attack or it just does not like you.12:min intervali1800e8:intervali1800e5:peers0:ee\n",
    ] {
        assert!(
            bencode::decode(raw.as_bytes(), MAX_DEPTH_DEFAULT).is_err(),
            "{raw:?}"
        );
    }
    for raw in [
        "0:",
        "4:spam",
        "llleee",
        "d3:cow3:moo4:spam4:eggse",
        "d4:spaml1:a1:bee",
        "d5:greenli1ei2ei3ee4:spamd1:ai123e3:keyi214eee",
        "d9:publisher3:bob17:publisher-webpage15:www.example.com18:publisher.location4:homee",
        "d8:completei1e8:intervali1800e12:min intervali1800e5:peers0:e",
    ] {
        let (parsed, consumed) = bencode::decode_prefix(raw.as_bytes(), MAX_DEPTH_DEFAULT)?;
        assert_eq!(consumed, raw.len());
        assert_eq!(bencode::encode(&parsed), raw.as_bytes());
    }
    for (raw, expected, consumed) in [
        ("lld1:bi32e1:ai64eeee", "lld1:ai64e1:bi32eeee", 20),
        ("leee", "le", 2),
        ("d1:ai1e1:ai2ee", "d1:ai2ee", 14),
    ] {
        let (parsed, used) = bencode::decode_prefix(raw.as_bytes(), MAX_DEPTH_DEFAULT)?;
        assert_eq!(used, consumed, "{raw}");
        assert_eq!(bencode::encode(&parsed), expected.as_bytes());
    }
    assert_eq!(
        bencode::decode(b"leee", MAX_DEPTH_DEFAULT),
        Err(CodecError::TrailingBytes { count: 2 })
    );
    Ok(())
}

struct ContextTokens<'a> {
    input: &'a [u8],
    tokens: Vec<&'a [u8]>,
}

impl BencVisitor for ContextTokens<'_> {
    fn on_event(&mut self, event: BencEvent<'_>, span: Range<usize>) -> Result<(), CodecError> {
        let raw = self
            .input
            .get(span)
            .ok_or(CodecError::UnexpectedEof("event span"))?;
        match event {
            BencEvent::StartDict => assert_eq!(raw, b"d"),
            BencEvent::StartList => assert_eq!(raw, b"l"),
            BencEvent::EndDict | BencEvent::EndList => assert_eq!(raw.last(), Some(&b'e')),
            BencEvent::DictKey(bytes) | BencEvent::Bytes(bytes) => {
                let length = format!("{}:", bytes.len());
                assert_eq!(raw, [length.as_bytes(), bytes].concat());
            }
            BencEvent::Int(n) => assert_eq!(raw, format!("i{n}e").as_bytes()),
        }
        self.tokens.push(raw);
        Ok(())
    }
}

#[test]
fn upstream_bencode_context_tokens() -> Result<(), CodecError> {
    let input = b"d8:completei3e10:downloadedi2e10:incompletei0e8:intervali1803e12:min intervali1800e5:peers0:e";
    let mut context = ContextTokens {
        input,
        tokens: vec![],
    };
    assert_eq!(
        bencode::decode_stream(input, 32, &mut context)?,
        input.len()
    );
    let expected: &[&[u8]] = &[
        b"d",
        b"8:complete",
        b"i3e",
        b"10:downloaded",
        b"i2e",
        b"10:incomplete",
        b"i0e",
        b"8:interval",
        b"i1803e",
        b"12:min interval",
        b"i1800e",
        b"5:peers",
        b"0:",
        input,
    ];
    assert_eq!(context.tokens, expected);
    Ok(())
}

#[test]
fn upstream_json_types_escaping_and_prefix() -> Result<(), Box<dyn Error>> {
    let escaped = r#"{ "string": "hello world", "escaped": "bell \b formfeed \f linefeed \n carriage return \r tab \t", "int": 5, "float": 6.5, "true": true, "false": false, "null": null }"#;
    let compact = r#"{"escaped":"bell \b formfeed \f linefeed \n carriage return \r tab \t","false":false,"float":6.5,"int":5,"null":null,"string":"hello world","true":true}"#;
    assert_eq!(
        json::encode_rpc(&json::parse(escaped.as_bytes())?)?,
        compact
    );

    for (input, expected) in [
        (
            r#"{"key":"Let\u00f6lt\u00e9sek"}"#,
            r#"{"key":"Letöltések"}"#,
        ),
        (r#"{"key":"Дыскаграфія"}"#, r#"{"key":"Дыскаграфія"}"#),
        (r#"{"key":"\ud83e\udd14"}"#, r#"{"key":"🤔"}"#),
        (r#"{"key":"\u005c"}"#, r#"{"key":"\\"}"#),
        (r#"{"string-1":"\/usr\/lib"}"#, r#"{"string-1":"/usr/lib"}"#),
    ] {
        assert_eq!(json::encode_rpc(&json::parse(input.as_bytes())?)?, expected);
        assert_eq!(
            json::parse(input.as_bytes())?,
            json::parse(expected.as_bytes())?
        );
    }
    let nested = br#"{ "headers":{"type":"request","tag":666},"body":{"name":"torrent-info","arguments":{"ids":[7,10]}} }"#;
    assert_eq!(
        json::parse(nested)?.pointer("/body/arguments/ids"),
        Some(&value!([7, 10]))
    );
    let message = r#"{"error":2,"error_string":"torrent not registered with this tracker 6UHsVW'*C","eta":262792,"id":25,"left_until_done":2275655680}"#;
    let parsed = json::parse(message.as_bytes())?;
    assert_eq!(
        parsed.get("left_until_done"),
        Some(&value!(2_275_655_680_i64))
    );
    assert_eq!(
        parsed.get("error_string"),
        Some(&value!(
            "torrent not registered with this tracker 6UHsVW'*C"
        ))
    );
    assert!(json::parse(b" ").is_err());
    assert_eq!(json::parse_prefix(b"{} {}")?, (value!({}), 2));
    assert!(matches!(
        json::parse(b"{} {}"),
        Err(CodecError::TrailingBytes { count: 3 })
    ));
    Ok(())
}

#[test]
fn json_float_roundtrip_c_da_dk_fr_fr_ru_ru() -> Result<(), Box<dyn Error>> {
    // The same wire decimal is used under each upstream locale.
    for locale in ["C", "da_DK.UTF-8", "fr_FR.UTF-8", "ru_RU.UTF-8"] {
        for (wire, expected) in [
            ("6.5", 6.5_f64),
            ("1.0000000000000002", f64::from_bits(1.0_f64.to_bits() + 1)),
            ("5e-324", f64::from_bits(1)),
            ("1.7976931348623157e308", f64::MAX),
            ("-0.0", -0.0_f64),
        ] {
            let parsed = json::parse(wire.as_bytes())?;
            assert_eq!(
                parsed.as_f64().map(f64::to_bits),
                Some(expected.to_bits()),
                "{locale}: {wire}"
            );
            let encoded = json::encode_rpc(&parsed)?;
            assert_eq!(
                json::parse(encoded.as_bytes())?.as_f64().map(f64::to_bits),
                Some(expected.to_bits()),
                "{locale}: {encoded}"
            );
        }
    }
    Ok(())
}

#[test]
fn rpc_empty_batch_nonfinite_and_depth_boundaries() -> Result<(), CodecError> {
    assert_eq!(
        json::parse_rpc(b"[]")?,
        RpcPayload::InvalidBatch(
            value!({"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"Invalid Request"}})
        )
    );
    for nonfinite in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(
            json::encode_rpc(&json::sanitize_non_finite_f64(nonfinite))?,
            "null"
        );
    }

    let json_at = |depth| "[".repeat(depth) + &"]".repeat(depth);
    assert_eq!(
        json::max_container_depth(&json::parse(json_at(63).as_bytes())?),
        63
    );
    assert_eq!(
        json::parse(json_at(64).as_bytes()),
        Err(CodecError::TooDeep {
            max: MAX_JSON_DEPTH
        })
    );
    let benc_at = |depth| "l".repeat(depth) + &"e".repeat(depth);
    let valid = benc_at(512);
    assert_eq!(
        bencode::encode(&bencode::decode(valid.as_bytes(), MAX_DEPTH_DEFAULT)?),
        valid.as_bytes()
    );
    assert_eq!(
        bencode::decode(benc_at(513).as_bytes(), MAX_DEPTH_DEFAULT),
        Err(CodecError::TooDeep { max: 512 })
    );
    Ok(())
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Rect(i32, i32, i32, i32);

#[test]
fn upstream_serializer_types_and_partial_failure() -> Result<(), Box<dyn Error>> {
    let rectangles = vec![
        vec![Some(Rect(1, 2, 3, 4)), None],
        vec![Some(Rect(10, 20, 640, 480))],
    ];
    let encoded = serde_json::to_value(&rectangles)?;
    assert_eq!(
        encoded,
        json::parse(b"[[[1,2,3,4],null],[[10,20,640,480]]]")?
    );
    assert_eq!(
        serde_json::from_value::<Vec<Vec<Option<Rect>>>>(encoded)?,
        rectangles
    );

    let mut strings = vec![String::from("keep")];
    for invalid in [value!(true), value!(["ok", null, "ok"])] {
        let result = serde_json::from_value(invalid).map(|replacement| strings = replacement);
        assert!(result.is_err());
        assert_eq!(strings, ["keep"]);
    }
    assert!(serde_json::from_value::<Option<String>>(value!(true)).is_err());
    assert_eq!(
        serde_json::from_value::<Option<String>>(value!(null))?,
        None
    );
    assert_eq!(
        serde_json::from_value::<Option<String>>(value!("apple"))?.as_deref(),
        Some("apple")
    );
    Ok(())
}
