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
    for bind in ["", "0.0.0.0", "::", "[::]"] {
        let settings = Map::from_iter([("rpc_bind_address".into(), json!(bind))]);
        assert_eq!(
            Probe::new(&settings, &env(&[]))?.target,
            RpcBind::Tcp("127.0.0.1:9091".parse()?)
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
                let response = if retried {
                    Response::builder().status(200)
                } else {
                    Response::builder()
                        .status(409)
                        .header("x-transmission-session-id", "test-id")
                };
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(
                    response.body(Full::new(Bytes::new()))?,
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
