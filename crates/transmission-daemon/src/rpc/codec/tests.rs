use bytes::Bytes;
use http::header::{CONTENT_ENCODING, CONTENT_LENGTH};
use http::{HeaderMap, HeaderValue, StatusCode};
use http_body_util::Full;
use serde_json::{Value, json};

use super::*;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn gzip_level1_roundtrips_with_valid_framing() -> TestResult {
    let input = "level one ".repeat(2000).into_bytes();
    let gz = gzip_level1(&input);
    assert_eq!(gz.get(..3), Some(&[0x1F, 0x8B, 0x08][..]));
    assert!(gz.len() < input.len());
    let decoded = tr_codec::gzip::decode_capped(&gz, input.len() + 1)?;
    assert_eq!(decoded, input);
    Ok(())
}

#[tokio::test]
async fn gzip_applies_only_above_four_kib() -> TestResult {
    assert_eq!(GZIP_MIN, 4096);
    let at = json!("a".repeat(GZIP_MIN - 2)); // 4096 bytes with quotes
    let small = json_response_async(StatusCode::OK, at, true).await;
    assert!(small.headers().get(CONTENT_ENCODING).is_none());
    let big = json!({"p": "tests".repeat(2000)});
    let response = json_response_async(StatusCode::OK, big.clone(), true).await;
    assert_eq!(
        response.headers().get(CONTENT_ENCODING),
        Some(&HeaderValue::from_static("gzip"))
    );
    let bytes = response.into_body().collect().await?.to_bytes();
    let plain = tr_codec::gzip::decode_capped(&bytes, 64 * 1024)?;
    assert_eq!(serde_json::from_slice::<Value>(&plain)?, big);
    Ok(())
}

#[tokio::test]
async fn large_gzip_runs_off_reactor_and_roundtrips() -> TestResult {
    let big = json!({"p": "x y z ".repeat(GZIP_OFF_REACTOR)});
    let response = json_response_async(StatusCode::OK, big.clone(), true).await;
    assert!(response.headers().get(CONTENT_ENCODING).is_some());
    let bytes = response.into_body().collect().await?.to_bytes();
    let plain = tr_codec::gzip::decode_capped(&bytes, 4 * GZIP_OFF_REACTOR * 2)?;
    assert_eq!(serde_json::from_slice::<Value>(&plain)?, big);
    Ok(())
}

#[tokio::test]
async fn serialized_response_preserves_gzip_bytes_and_incompressible_fallback() -> TestResult {
    for len in [GZIP_OFF_REACTOR, GZIP_OFF_REACTOR + 1] {
        let plain = serde_json::to_vec(&"a".repeat(len - 2))?;
        let expected = gzip_level1(&plain);
        let reply = json_bytes_response(StatusCode::OK, plain, true).await;
        assert_eq!(
            reply.headers().get(CONTENT_ENCODING),
            Some(&HeaderValue::from_static("gzip"))
        );
        assert_eq!(
            reply.headers().get(VARY),
            Some(&HeaderValue::from_static("Accept-Encoding"))
        );
        let body = reply.into_body().collect().await?.to_bytes();
        assert_eq!(body, expected);
    }
    let mut state = 7u32;
    let bytes: Vec<_> = (0..GZIP_MIN + 1)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let [byte, ..] = state.to_le_bytes();
            byte
        })
        .collect();
    assert!(gzip_level1(&bytes).len() >= bytes.len());
    let reply = json_bytes_response(StatusCode::OK, bytes.clone(), true).await;
    assert!(reply.headers().get(CONTENT_ENCODING).is_none());
    let body = reply.into_body().collect().await?.to_bytes();
    assert_eq!(body, bytes);
    Ok(())
}

#[test]
fn torrent_add_cap_is_48_mib_and_others_32_mib() -> TestResult {
    assert_eq!(BODY_LIMIT, 32 * 1024 * 1024);
    assert_eq!(TORRENT_ADD_LIMIT, 48 * 1024 * 1024);
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_LENGTH, HeaderValue::from_static("50331648"));
    assert_eq!(
        check_declared_length_capped(&headers, TORRENT_ADD_LIMIT),
        Ok(())
    );
    assert_eq!(
        check_declared_length(&headers),
        Err(StatusCode::PAYLOAD_TOO_LARGE)
    );
    let pad = "A".repeat(BODY_LIMIT + 10);
    for (method, ok) in [
        ("torrent-add", true),
        ("torrent_add", true),
        ("torrent-get", false),
    ] {
        let body = format!(r#"{{"method":"{method}","arguments":{{"metainfo":"{pad}"}}}}"#);
        let expected = if ok {
            Ok(())
        } else {
            Err(StatusCode::PAYLOAD_TOO_LARGE)
        };
        let parsed = serde_json::from_slice::<Value>(body.as_bytes());
        assert_eq!(enforce_parsed(body.len(), &parsed), expected);
    }
    Ok(())
}

#[tokio::test]
async fn capped_read_allows_48_mib_and_rejects_beyond() {
    let exact = Bytes::from(vec![b'x'; TORRENT_ADD_LIMIT]);
    assert_eq!(
        read_body_capped(Full::new(exact.clone()), TORRENT_ADD_LIMIT).await,
        Ok(exact)
    );
    let excess = Bytes::from(vec![b'x'; TORRENT_ADD_LIMIT + 1]);
    assert_eq!(
        read_body_capped(Full::new(excess), TORRENT_ADD_LIMIT).await,
        Err(StatusCode::PAYLOAD_TOO_LARGE)
    );
}
