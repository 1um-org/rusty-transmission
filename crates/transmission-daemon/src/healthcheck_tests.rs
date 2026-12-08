use bytes::Bytes;
use http::{Response, StatusCode, header::AUTHORIZATION};
use http_body_util::{BodyExt as _, Full};
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use serde_json::{Map, Value, json};

use crate::healthcheck::{Probe, ProbeResponse, exchange};
use crate::rpc::RpcBind;

use super::{TestResult, env};

#[tokio::test]
async fn healthcheck_tcp_unix_targets_and_retry_budget() -> TestResult {
    for (bind, expected) in [
        ("", "127.0.0.1:9091"),
        ("0.0.0.0", "127.0.0.1:9091"),
        ("::", "[::1]:9091"),
        ("[::]", "[::1]:9091"),
    ] {
        let settings = Map::from_iter([("rpc_bind_address".into(), json!(bind))]);
        assert_eq!(
            Probe::new(&settings, &env(&[]))?.target,
            RpcBind::Tcp(expected.parse()?),
            "{bind}"
        );
    }
    let settings = Map::from_iter([("rpc_bind_address".into(), json!("unix:/tmp/test.sock"))]);
    let probe = Probe::new(&settings, &env(&[]))?;
    assert_eq!(probe.target, RpcBind::Unix("/tmp/test.sock".into()));
    assert!(
        probe
            .run_with(|_| async {
                Ok(ProbeResponse {
                    status: StatusCode::UNAUTHORIZED,
                    session: None,
                    body: Bytes::new(),
                })
            })
            .await
            .is_ok()
    );
    let authenticated = Probe::new(&settings, &env(&[("TR_AUTH", "alice:pass")]))?;
    assert!(
        authenticated
            .run_with(|_| async {
                Ok(ProbeResponse {
                    status: StatusCode::UNAUTHORIZED,
                    session: None,
                    body: Bytes::new(),
                })
            })
            .await
            .is_err()
    );
    let mut requests = 0;
    assert!(
        probe
            .run_with(|_| {
                requests += 1;
                async {
                    Ok(ProbeResponse {
                        status: StatusCode::CONFLICT,
                        session: Some(http::HeaderValue::from_static("test")),
                        body: Bytes::new(),
                    })
                }
            })
            .await
            .is_err()
    );
    assert_eq!(requests, 2);
    Ok(())
}

#[tokio::test]
async fn healthcheck_validates_json_rpc_200_envelopes() -> TestResult {
    let settings = Map::from_iter([("rpc_bind_address".into(), json!("127.0.0.1"))]);
    let probe = Probe::new(&settings, &env(&[]))?;
    for good in [
        br#"{"arguments":{},"result":"success"}"#.as_slice(),
        br#"{"jsonrpc":"2.0","id":1,"result":{"version":"6.0.1"}}"#.as_slice(),
    ] {
        assert!(
            probe
                .run_with(|_| async {
                    Ok(ProbeResponse {
                        status: StatusCode::OK,
                        session: None,
                        body: Bytes::copy_from_slice(good),
                    })
                })
                .await
                .is_ok(),
            "{}",
            String::from_utf8_lossy(good)
        );
    }
    for bad in [
        b"".as_slice(),
        b"<html>ok</html>".as_slice(),
        b"{}".as_slice(),
        b"[]".as_slice(),
        br#"{"result":"error"}"#.as_slice(),
        br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32603,"message":"fail"}}"#.as_slice(),
        br#"{"jsonrpc":"2.0","id":1,"result":{},"error":{"code":-32603}}"#.as_slice(),
    ] {
        assert!(
            probe
                .run_with(|_| async {
                    Ok(ProbeResponse {
                        status: StatusCode::OK,
                        session: None,
                        body: Bytes::copy_from_slice(bad),
                    })
                })
                .await
                .is_err(),
            "{}",
            String::from_utf8_lossy(bad)
        );
    }
    Ok(())
}

#[tokio::test]
async fn healthcheck_hyper_drives_session_get_and_challenge_retry() -> TestResult {
    let settings = Map::from_iter([
        ("rpc_bind_address".into(), json!("[::1]")),
        ("rpc_url".into(), json!("custom/")),
    ]);
    let probe = Probe::new(&settings, &env(&[("TR_AUTH", "user:password")]))?;
    assert_eq!(probe.target, RpcBind::Tcp("[::1]:9091".parse()?));
    probe
        .run_with(|request| async {
            let (client, server) = tokio::io::duplex(16 * 1024);
            let response = service_fn(|request: http::Request<hyper::body::Incoming>| async move {
                assert_eq!(request.uri().path(), "/custom/rpc/");
                assert_eq!(
                    request
                        .headers()
                        .get(http::header::HOST)
                        .and_then(|h| h.to_str().ok()),
                    Some("[::1]:9091")
                );
                assert_eq!(
                    request
                        .headers()
                        .get(AUTHORIZATION)
                        .and_then(|h| h.to_str().ok()),
                    Some("Basic dXNlcjpwYXNzd29yZA==")
                );
                let retried = request
                    .headers()
                    .get("x-transmission-session-id")
                    .and_then(|h| h.to_str().ok())
                    == Some("test-id");
                let body = request.into_body().collect().await?.to_bytes();
                assert_eq!(
                    serde_json::from_slice::<Value>(&body)
                        .ok()
                        .and_then(|value| value.get("method").cloned()),
                    Some(json!("session_get"))
                );
                let (response, reply_body) = if retried {
                    (
                        Response::builder().status(200),
                        Bytes::from_static(br#"{"arguments":{},"result":"success"}"#),
                    )
                } else {
                    (
                        Response::builder()
                            .status(409)
                            .header("x-transmission-session-id", "test-id"),
                        Bytes::new(),
                    )
                };
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(
                    response.body(Full::new(reply_body))?,
                )
            });
            let connection = hyper::server::conn::http1::Builder::new()
                .keep_alive(false)
                .serve_connection(TokioIo::new(server), response);
            let (client, _) = tokio::join!(exchange(client, request), connection);
            client
        })
        .await?;
    Ok(())
}

fn reply(status: StatusCode, session: Option<&'static str>, body: &'static str) -> ProbeResponse {
    ProbeResponse {
        status,
        session: session.map(http::HeaderValue::from_static),
        body: Bytes::from_static(body.as_bytes()),
    }
}

#[tokio::test]
async fn telemetry_sends_get_retries_409_and_returns_raw_json() -> TestResult {
    let settings = Map::from_iter([("rpc_url".into(), json!("custom/"))]);
    let probe = Probe::new(&settings, &env(&[("TR_AUTH", "user:password")]))?;
    let mut seen = Vec::new();
    let json = probe
        .telemetry_with(|request| {
            let header = |name: &str| {
                request
                    .headers()
                    .get(name)
                    .and_then(|v| v.to_str().ok())
                    .map(str::to_owned)
            };
            seen.push((
                request.method().clone(),
                request.uri().path().to_owned(),
                header("content-type"),
                header("host"),
                header("authorization"),
                header("x-transmission-session-id"),
            ));
            let retried = seen.len() > 1;
            async move {
                Ok(if retried {
                    reply(StatusCode::OK, None, r#"{"a":1}"#)
                } else {
                    reply(StatusCode::CONFLICT, Some("sid"), "")
                })
            }
        })
        .await?;
    assert_eq!(json, r#"{"a":1}"#);
    assert_eq!(seen.len(), 2);
    for (method, path, content_type, host, auth, _) in &seen {
        assert_eq!(method, http::Method::GET);
        assert_eq!(path, "/custom/telemetry");
        assert_eq!(*content_type, None);
        assert_eq!(host.as_deref(), Some("127.0.0.1:9091"));
        assert_eq!(auth.as_deref(), Some("Basic dXNlcjpwYXNzd29yZA=="));
    }
    assert_eq!(seen.first().and_then(|s| s.5.clone()), None);
    assert_eq!(seen.get(1).and_then(|s| s.5.as_deref()), Some("sid"));
    Ok(())
}

#[tokio::test]
async fn telemetry_rejects_bad_status_bodies_and_repeated_409() -> TestResult {
    let anon = Probe::new(&Map::new(), &env(&[]))?;
    let authed = Probe::new(&Map::new(), &env(&[("TR_AUTH", "a:b")]))?;
    for probe in [&anon, &authed] {
        for status in [
            StatusCode::UNAUTHORIZED,
            StatusCode::FORBIDDEN,
            StatusCode::INTERNAL_SERVER_ERROR,
        ] {
            let result = probe
                .telemetry_with(|_| async move { Ok(reply(status, None, "{}")) })
                .await;
            assert!(result.is_err(), "{status}");
        }
    }
    for body in ["", "<html>", "[]", "123"] {
        let result = anon
            .telemetry_with(|_| async move { Ok(reply(StatusCode::OK, None, body)) })
            .await;
        assert!(result.is_err(), "{body}");
    }
    let mut requests = 0;
    let result = anon
        .telemetry_with(|_| {
            requests += 1;
            async { Ok(reply(StatusCode::CONFLICT, Some("sid"), "")) }
        })
        .await;
    assert!(result.is_err());
    assert_eq!(requests, 2);
    let result = anon
        .telemetry_with(|_| async { Ok(reply(StatusCode::CONFLICT, None, "")) })
        .await;
    assert!(result.is_err());
    Ok(())
}
