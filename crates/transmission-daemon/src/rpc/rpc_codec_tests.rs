use std::time::Duration;

use bytes::Bytes;
use http::header::{ACCEPT_ENCODING, CONTENT_ENCODING, CONTENT_LENGTH};
use http::{HeaderMap, HeaderValue, Request, StatusCode};
use http_body_util::{BodyExt as _, Full};
use serde_json::{Value, json};
use tr_codec::compat::{Style, convert_outgoing};
use tr_codec::rpc_types::{RpcErrorCode, RpcMethod};
use tr_engine::session::EngineCommand;
use tr_engine::torrent::TorrentId;
use tr_engine::view::{TorrentGetMode, TorrentGetPage};
use tr_engine::{EngineHandle, EngineHandleError};

use crate::rpc::{HttpFailure, RpcError, codec, dispatch, methods};

use super::TestResult;

async fn value(response: codec::HttpResponse) -> TestResult<Value> {
    let bytes = response.into_body().collect().await?.to_bytes();
    Ok(serde_json::from_slice(&bytes)?)
}

#[test]
fn header_and_declared_body_limits() -> TestResult {
    let request = |len| {
        Request::builder()
            .method("POST")
            .uri("/rpc")
            .header("x-example", "z".repeat(len))
            .body(())
    };
    let empty = request(0)?;
    let overhead =
        empty.method().as_str().len() + "/rpc".len() + "HTTP/1.1".len() + "x-example".len() + 10;
    let maximum = codec::HEADER_LIMIT - overhead;
    assert!(codec::headers_fit(&request(maximum)?));
    assert!(!codec::headers_fit(&request(maximum + 1)?));
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_LENGTH, HeaderValue::from_static("33554432"));
    assert_eq!(codec::check_declared_length(&headers), Ok(()));
    headers.insert(CONTENT_LENGTH, HeaderValue::from_static("33554433"));
    assert_eq!(
        codec::check_declared_length(&headers),
        Err(StatusCode::PAYLOAD_TOO_LARGE)
    );
    Ok(())
}

#[tokio::test]
async fn framed_body_rejects_over_limit_without_declared_length() -> TestResult {
    let exact = Bytes::from(vec![b'x'; 32 * 1024 * 1024]);
    assert_eq!(codec::read_body(Full::new(exact.clone())).await, Ok(exact));
    let excess = Bytes::from(vec![b'x'; 32 * 1024 * 1024 + 1]);
    assert_eq!(
        codec::read_body(Full::new(excess)).await,
        Err(StatusCode::PAYLOAD_TOO_LARGE)
    );
    Ok(())
}

#[tokio::test]
async fn tr4_single_and_tr5_batch_share_the_method_catalog() -> TestResult {
    let tr4 = dispatch::dispatch_with(
        br#"{"method":"torrent-get","arguments":{"fields":["downloadDir"]},"tag":17}"#,
        false,
        |method, args| async move {
            assert_eq!(method, RpcMethod::TorrentGet);
            assert_eq!(args.get("fields"), Some(&json!(["download_dir"])));
            Ok(json!({"torrents":[{"download_dir":"/downloads"}]}))
        },
    )
    .await;
    assert_eq!(tr4.status(), StatusCode::OK);
    assert_eq!(
        value(tr4).await?,
        json!({"result":"success","tag":17,"arguments":{"torrents":[{"downloadDir":"/downloads"}]}})
    );

    let mut invoked = Vec::new();
    let tr5 = dispatch::dispatch_with(
        br#"[
          {"jsonrpc":"2.0","method":"session_get"},
          {"jsonrpc":"2.0","method":"torrent_stop"},
          {"jsonrpc":"2.0","method":"torrent_get","id":"a"},
          {"jsonrpc":"2.0","method":"unknown","id":null},
          {"method":"torrent-get"}
        ]"#,
        false,
        |method, _| {
            invoked.push(method);
            async { Ok(json!({})) }
        },
    )
    .await;
    assert_eq!(invoked, [RpcMethod::TorrentStop, RpcMethod::TorrentGet]);
    let tr5 = value(tr5).await?;
    assert_eq!(tr5.pointer("/0/id"), Some(&json!("a")));
    assert_eq!(tr5.pointer("/1/error/code"), Some(&json!(-32601)));
    assert_eq!(tr5.pointer("/2/error/code"), Some(&json!(-32600)));
    Ok(())
}

#[tokio::test]
async fn batch_limits_bad_ids_parse_errors_and_notifications() -> TestResult {
    let count = |n| serde_json::to_vec(&vec![json!({"jsonrpc":"2.0","method":"session_get"}); n]);
    for (body, code) in [
        (b"[".to_vec(), -32700),
        (b"[]".to_vec(), -32600),
        (count(257)?, -32600),
        (
            br#"{"jsonrpc":"2.0","method":"session_get","id":true}"#.to_vec(),
            -32600,
        ),
    ] {
        let response =
            dispatch::dispatch_with(&body, false, |_, _| async { Ok(Value::Null) }).await;
        let result = value(response).await?;
        assert_eq!(result.pointer("/error/code"), Some(&json!(code)));
        assert_eq!(result.get("id"), Some(&Value::Null));
    }
    let body = count(256)?;
    let response = dispatch::dispatch_with(&body, false, |_, _| async { Ok(Value::Null) }).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(response.headers().get(CONTENT_ENCODING).is_none());
    assert!(response.into_body().collect().await?.to_bytes().is_empty());
    Ok(())
}

#[tokio::test]
async fn paged_torrent_replies_match_accumulated_json_and_gzip() -> TestResult {
    let fields = ["name", "download_dir", "wanted", "peers", "tracker_stats"];
    let params = |table, ids| json!({"fields": fields, "format": if table {"table"} else {"object"}, "ids": ids});
    for (style, table) in [
        (Style::Tr4, false),
        (Style::Tr4, true),
        (Style::Tr5, false),
        (Style::Tr5, true),
    ] {
        for gzip in [false, true] {
            let (engine, mut commands) = EngineHandle::channel();
            let id = if style == Style::Tr4 {
                json!(-42)
            } else {
                json!("☃\"id")
            };
            let request = if style == Style::Tr4 {
                json!({"method":"torrent-get", "tag": id, "arguments": params(table, "recently-active")})
            } else {
                json!({"jsonrpc":"2.0", "method":"torrent_get", "id": id, "params": params(table, "recently_active")})
            };
            let request = serde_json::to_vec(&request)?;
            let row_data = json!(["download_dir", "é\\name".repeat(500), [true, false],
                [{"is_utp":true, "peer_id":"peers"}], [{"next_announce_time":800}]]);
            let row = if table {
                row_data
            } else {
                Value::Object(
                    fields
                        .iter()
                        .zip(row_data.as_array().ok_or("row data")?)
                        .map(|(&field, value)| (field.into(), value.clone()))
                        .collect(),
                )
            };

            let mut rows = Vec::new();
            if table {
                rows.push(json!(fields));
            }
            rows.extend(std::iter::repeat_n(row.clone(), 33));
            let mut expected = json!({"id":id,"jsonrpc":"2.0",
                "result":{"removed":[99],"torrents":rows}});
            if style == Style::Tr4 {
                convert_outgoing(&mut expected, style);
            }
            let plain = serde_json::to_vec(&expected)?;
            let expected = if gzip {
                tr_codec::gzip::encode_level(&plain, 1)
            } else {
                plain
            };
            let actor = async {
                for page in [
                    TorrentGetPage {
                        fields: fields.map(str::to_owned).into(),
                        rows: vec![row.clone(); 32],
                        removed: vec![99],
                        rest: (33..=65).map(TorrentId).collect(),
                    },
                    TorrentGetPage {
                        fields: Vec::new(),
                        rows: Vec::new(),
                        removed: Vec::new(),
                        rest: Vec::new(),
                    },
                    TorrentGetPage {
                        fields: Vec::new(),
                        rows: vec![row],
                        removed: Vec::new(),
                        rest: Vec::new(),
                    },
                ] {
                    let Some((_, EngineCommand::TorrentGet(_, _, reply))) = commands.recv().await
                    else {
                        return Err("missing page request");
                    };
                    reply.send(Ok(page)).map_err(|_| "dropped page")?;
                }
                Ok(())
            };
            let dispatch = dispatch::dispatch_with_result(&request, gzip, |_, params| {
                let engine = engine.clone();
                async {
                    let req = methods::torrent_get_request(params)?;
                    Ok(dispatch::MethodResult::TorrentGet(engine, req))
                }
            });
            let (response, fed) = tokio::time::timeout(Duration::from_secs(3), async {
                tokio::join!(dispatch, actor)
            })
            .await?;
            fed?;
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers().contains_key(CONTENT_ENCODING), gzip);
            let actual = response.into_body().collect().await?.to_bytes();
            assert!(actual == expected, "{style:?}, table={table}, gzip={gzip}");
        }
    }
    Ok(())
}

#[tokio::test]
async fn failed_later_page_replaces_only_its_batch_member() -> TestResult {
    let request = br#"[
        {"jsonrpc":"2.0","id":1,"method":"session_get"},
        {"jsonrpc":"2.0","method":"torrent_get"},
        {"jsonrpc":"2.0","id":null,"method":"torrent_get","params":{"fields":["id"]}},
        {"jsonrpc":"2.0","method":"torrent_stop"},
        {"jsonrpc":"2.0","id":"last","method":"session_get"}
    ]"#;
    let (engine, mut commands) = EngineHandle::channel();
    let actor = async {
        let Some((_, EngineCommand::TorrentGet(_, TorrentGetMode::First, first))) =
            commands.recv().await
        else {
            return Err("missing first page");
        };
        first
            .send(Ok(TorrentGetPage {
                fields: vec!["id".into()],
                rows: vec![json!({"id":1})],
                removed: Vec::new(),
                rest: vec![TorrentId(2)],
            }))
            .map_err(|_| "dropped page")?;
        let Some((_, EngineCommand::TorrentGet(_, TorrentGetMode::Rows(ids), next))) =
            commands.recv().await
        else {
            return Err("missing later page");
        };
        assert_eq!(ids, [TorrentId(2)]);
        drop(next);
        Ok(())
    };
    let mut calls = Vec::new();
    let dispatch = dispatch::dispatch_with_result(request, false, |method, params| {
        calls.push(method);
        let engine = engine.clone();
        async move {
            if method == RpcMethod::TorrentGet {
                let req = methods::torrent_get_request(params)?;
                Ok(dispatch::MethodResult::TorrentGet(engine, req))
            } else {
                Ok(dispatch::MethodResult::Value(json!({"ok":true})))
            }
        }
    });
    let (response, fed) = tokio::time::timeout(Duration::from_secs(3), async {
        tokio::join!(dispatch, actor)
    })
    .await?;
    fed?;
    assert_eq!(
        calls,
        [
            RpcMethod::SessionGet,
            RpcMethod::TorrentGet,
            RpcMethod::TorrentStop,
            RpcMethod::SessionGet,
        ]
    );
    let baseline = dispatch::dispatch_with(request, false, |method, _| async move {
        if method == RpcMethod::TorrentGet {
            Err(RpcError::from(tr_engine::EngineError::from(
                EngineHandleError::Closed,
            )))
        } else {
            Ok(json!({"ok":true}))
        }
    })
    .await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.status(), baseline.status());
    assert_eq!(
        response.into_body().collect().await?.to_bytes(),
        baseline.into_body().collect().await?.to_bytes()
    );
    Ok(())
}

#[tokio::test]
async fn busy_status_and_response_only_gzip() -> TestResult {
    let call = br#"{"jsonrpc":"2.0","method":"torrent_get","id":1}"#;
    let response = dispatch::dispatch_with(call, false, |_, _| async {
        Err(RpcError::transport(
            RpcErrorCode::InternalError,
            HttpFailure::ServiceUnavailable,
        ))
    })
    .await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        value(response).await?.pointer("/error/code"),
        Some(&json!(-32603))
    );

    let mut headers = HeaderMap::new();
    for (input, expected) in [
        ("br, gzip;q=0", false),
        ("GZip; q=0.5, br", true),
        ("*", false),
    ] {
        headers.insert(ACCEPT_ENCODING, HeaderValue::from_static(input));
        assert_eq!(codec::accepts_gzip(&headers), expected);
    }
    let plain = codec::json_response_async(StatusCode::OK, json!(null), true).await;
    assert!(plain.headers().get(CONTENT_ENCODING).is_none());

    let long = json!({"payload":"tests".repeat(5000),"nonfinite":f64::NAN});
    let encoded = codec::json_response_async(StatusCode::OK, long.clone(), true).await;
    assert_eq!(
        encoded.headers().get(CONTENT_ENCODING),
        Some(&HeaderValue::from_static("gzip"))
    );
    let bytes = encoded.into_body().collect().await?.to_bytes();
    let decoded = tr_codec::gzip::decode_capped(&bytes, 30_000)?;
    assert_eq!(serde_json::from_slice::<Value>(&decoded)?, long);
    assert_eq!(long.get("nonfinite"), Some(&Value::Null));
    Ok(())
}

#[tokio::test]
async fn large_body_parses_off_reactor_once() {
    let pad = "x".repeat(1024 * 1024 + 16);
    let body = format!(r#"{{"method":"session-get","arguments":{{"pad":"{pad}"}}}}"#);
    let mut calls = 0usize;
    let response = dispatch::dispatch_with(body.as_bytes(), false, |_, _| {
        calls += 1;
        async { Ok(Value::Null) }
    })
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(calls, 1);
}

fn padded(method: &str, len: usize) -> String {
    let pad = "A".repeat(len);
    format!(r#"{{"method":"{method}","arguments":{{"metainfo":"{pad}"}}}}"#)
}

#[tokio::test]
async fn large_body_is_parsed_once_off_reactor_and_classified() -> TestResult {
    let body = padded("torrent-get", 2 * 1024 * 1024);
    let parsed = dispatch::parse_and_enforce(body.as_bytes()).await;
    assert!(matches!(parsed, Ok(Ok(Value::Object(_)))));
    let over = padded("torrent-get", codec::BODY_LIMIT + 10);
    let parsed = dispatch::parse_and_enforce(over.as_bytes()).await;
    assert_eq!(parsed.err(), Some(StatusCode::PAYLOAD_TOO_LARGE));
    let add = padded("torrent-add", codec::BODY_LIMIT + 10);
    assert!(matches!(
        dispatch::parse_and_enforce(add.as_bytes()).await,
        Ok(Ok(_))
    ));
    let junk = vec![b'['; codec::BODY_LIMIT + 1];
    assert_eq!(
        dispatch::parse_and_enforce(&junk).await.err(),
        Some(StatusCode::PAYLOAD_TOO_LARGE)
    );
    assert!(codec::value_is_torrent_add(
        &json!([{"method":"torrent_add"}])
    ));
    assert!(!codec::value_is_torrent_add(&json!([])));
    Ok(())
}
