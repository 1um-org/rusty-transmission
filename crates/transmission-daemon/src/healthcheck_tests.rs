use std::future::{Future, Ready, ready};

use bytes::Bytes;
use http::header::AUTHORIZATION;
use http::{HeaderValue, Response, StatusCode};
use http_body_util::{BodyExt as _, Full};
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use serde_json::{Map, Value, json};

use crate::DaemonError;
use crate::healthcheck::{
    PROBE_HEADER, PROBE_HEADER_VALUE, Probe, ProbeRequest, ProbeResponse, SessionOutcome,
    challenge_session, exchange, exchange_session, validate_telemetry,
};
use crate::rpc::RpcBind;

use super::{TestResult, env};

type BoxErr = Box<dyn std::error::Error + Send + Sync>;

fn http_reply(
    status: u16,
    sid: Option<&str>,
    body: &'static [u8],
) -> Result<Response<Full<Bytes>>, BoxErr> {
    let mut resp = Response::builder().status(status);
    if let Some(id) = sid {
        resp = resp.header("x-transmission-session-id", id);
    }
    Ok(resp.body(Full::new(Bytes::from_static(body)))?)
}

fn reply(status: StatusCode, session: Option<&'static str>, body: &'static str) -> ProbeResponse {
    ProbeResponse {
        status,
        session: session.map(HeaderValue::from_static),
        body: Bytes::from_static(body.as_bytes()),
    }
}

fn ok(
    status: StatusCode,
    session: Option<&'static str>,
    body: &'static str,
) -> Ready<Result<ProbeResponse, DaemonError>> {
    ready(Ok(reply(status, session, body)))
}

async fn execute_with<F, Fut>(
    probe: &Probe,
    telemetry: bool,
    mut send: F,
) -> Result<ProbeResponse, DaemonError>
where
    F: FnMut(ProbeRequest) -> Fut,
    Fut: Future<Output = Result<ProbeResponse, DaemonError>>,
{
    let response = send(probe.request(telemetry)?).await?;
    if response.status != StatusCode::CONFLICT {
        return Ok(response);
    }
    let mut retry = probe.request(telemetry)?;
    retry
        .headers_mut()
        .insert("x-transmission-session-id", challenge_session(response)?);
    send(retry).await
}

fn hdr<'a, B>(request: &'a http::Request<B>, name: &str) -> Option<&'a str> {
    request.headers().get(name).and_then(|v| v.to_str().ok())
}

#[tokio::test]
async fn healthcheck_tcp_unix_targets_and_retry_budget() -> TestResult {
    for (bind, expected) in [
        ("", "127.0.0.1:9091"),
        ("0.0.0.0", "127.0.0.1:9091"),
        ("::", "[::1]:9091"),
        ("[::]", "[::1]:9091"),
    ] {
        let s = Map::from_iter([("rpc_bind_address".into(), json!(bind))]);
        assert_eq!(
            Probe::new(&s, &env(&[]))?.target,
            RpcBind::Tcp(expected.parse()?)
        );
    }
    let settings = Map::from_iter([("rpc_bind_address".into(), json!("unix:/tmp/test.sock"))]);
    let probe = Probe::new(&settings, &env(&[]))?;
    assert_eq!(probe.target, RpcBind::Unix("/tmp/test.sock".into()));
    assert!(
        probe
            .validate_healthcheck(reply(StatusCode::UNAUTHORIZED, None, ""))
            .is_ok()
    );
    let authed = Probe::new(&settings, &env(&[("TR_AUTH", "alice:pass")]))?;
    let unauth = reply(StatusCode::UNAUTHORIZED, None, "");
    assert!(authed.validate_healthcheck(unauth).is_err());
    let mut requests = 0;
    let r = execute_with(&probe, false, |_| {
        requests += 1;
        ok(StatusCode::CONFLICT, Some("test"), "")
    })
    .await?;
    assert!(probe.validate_healthcheck(r).is_err() && requests == 2);
    Ok(())
}

#[tokio::test]
async fn healthcheck_validates_json_rpc_200_envelopes() -> TestResult {
    let settings = Map::from_iter([("rpc_bind_address".into(), json!("127.0.0.1"))]);
    let probe = Probe::new(&settings, &env(&[]))?;
    let valid = |b| {
        probe
            .validate_healthcheck(reply(StatusCode::OK, None, b))
            .is_ok()
    };
    for good in [
        r#"{"arguments":{},"result":"success"}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":{"version":"6.0.1"}}"#,
    ] {
        assert!(valid(good), "{good}");
    }
    for bad in [
        "",
        "<html>ok</html>",
        "{}",
        "[]",
        r#"{"result":"error"}"#,
        r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32603,"message":"fail"}}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":{},"error":{"code":-32603}}"#,
    ] {
        assert!(!valid(bad));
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
    let res = execute_with(&probe, false, |request| async {
        let (client, server) = tokio::io::duplex(16 * 1024);
        let svc = service_fn(|request: http::Request<hyper::body::Incoming>| async move {
            assert_eq!(request.uri().path(), "/custom/rpc/");
            assert_eq!(hdr(&request, "host"), Some("[::1]:9091"));
            assert_eq!(
                hdr(&request, AUTHORIZATION.as_str()),
                Some("Basic dXNlcjpwYXNzd29yZA==")
            );
            assert_eq!(
                hdr(&request, PROBE_HEADER.as_str()),
                Some(PROBE_HEADER_VALUE)
            );
            let retried = hdr(&request, "x-transmission-session-id") == Some("test-id");
            let body = request.into_body().collect().await?.to_bytes();
            let method = serde_json::from_slice::<Value>(&body)
                .ok()
                .and_then(|v| v.get("method").cloned());
            assert_eq!(method, Some(json!("session_get")));
            if retried {
                http_reply(200, None, br#"{"arguments":{},"result":"success"}"#)
            } else {
                http_reply(409, Some("test-id"), b"")
            }
        });
        let conn = hyper::server::conn::http1::Builder::new()
            .keep_alive(false)
            .serve_connection(TokioIo::new(server), svc);
        tokio::join!(exchange(client, request), conn).0
    })
    .await?;
    probe.validate_healthcheck(res)?;
    Ok(())
}

async fn duplex_session<S, Fut>(
    probe: &Probe,
    keep_alive: bool,
    svc: S,
) -> Result<SessionOutcome, DaemonError>
where
    S: Fn(http::Request<hyper::body::Incoming>) -> Fut,
    Fut: Future<Output = Result<Response<Full<Bytes>>, BoxErr>>,
{
    let (client, server) = tokio::io::duplex(16 * 1024);
    let conn = hyper::server::conn::http1::Builder::new()
        .keep_alive(keep_alive)
        .serve_connection(TokioIo::new(server), service_fn(svc));
    tokio::join!(
        exchange_session(client, probe.request(false)?, Some(probe.request(false)?)),
        conn
    )
    .0
}

#[tokio::test]
async fn healthcheck_reuses_single_keepalive_connection_and_falls_back_on_close() -> TestResult {
    let probe = Probe::new(&Map::new(), &env(&[]))?;
    let (tx, mut rx) = tokio::sync::mpsc::channel(4);
    let outcome = duplex_session(&probe, true, move |request| {
        let tx = tx.clone();
        async move {
            assert_eq!(
                hdr(&request, PROBE_HEADER.as_str()),
                Some(PROBE_HEADER_VALUE)
            );
            let retried = hdr(&request, "x-transmission-session-id") == Some("sid-1");
            let _ = tx.send(retried).await;
            if retried {
                http_reply(200, None, br#"{"jsonrpc":"2.0","id":1,"result":{}}"#)
            } else {
                http_reply(409, Some("sid-1"), b"<h1>409: Conflict</h1><p>Resend</p>")
            }
        }
    })
    .await?;
    assert_eq!(
        [rx.try_recv().ok(), rx.try_recv().ok()],
        [Some(false), Some(true)]
    );
    assert!(rx.try_recv().is_err());
    let SessionOutcome::Done(res) = outcome else {
        return Err("expected single-connection completion".into());
    };
    probe.validate_healthcheck(res)?;
    let closed = duplex_session(&probe, false, |_| async {
        http_reply(409, Some("sid-2"), b"conflict")
    })
    .await?;
    assert!(matches!(closed, SessionOutcome::ClosedAfterChallenge(id) if id == "sid-2"));
    Ok(())
}

#[tokio::test]
async fn telemetry_sends_get_retries_409_and_returns_raw_json() -> TestResult {
    let settings = Map::from_iter([("rpc_url".into(), json!("custom/"))]);
    let probe = Probe::new(&settings, &env(&[("TR_AUTH", "user:password")]))?;
    let mut seen = Vec::new();
    let res = execute_with(&probe, true, |request| {
        assert_eq!(request.method(), http::Method::GET);
        assert_eq!(request.uri().path(), "/custom/telemetry");
        assert_eq!(hdr(&request, "content-type"), None);
        assert_eq!(hdr(&request, "host"), Some("127.0.0.1:9091"));
        assert_eq!(
            hdr(&request, "authorization"),
            Some("Basic dXNlcjpwYXNzd29yZA==")
        );
        assert_eq!(hdr(&request, PROBE_HEADER.as_str()), None);
        seen.push(hdr(&request, "x-transmission-session-id").map(str::to_owned));
        if seen.len() > 1 {
            ok(StatusCode::OK, None, r#"{"a":1}"#)
        } else {
            ok(StatusCode::CONFLICT, Some("sid"), "")
        }
    })
    .await?;
    assert_eq!(validate_telemetry(res)?, r#"{"a":1}"#);
    assert_eq!(seen, vec![None, Some("sid".into())]);
    Ok(())
}

#[tokio::test]
async fn telemetry_rejects_bad_status_bodies_and_repeated_409() -> TestResult {
    let anon = Probe::new(&Map::new(), &env(&[]))?;
    let tel = [
        StatusCode::UNAUTHORIZED,
        StatusCode::FORBIDDEN,
        StatusCode::INTERNAL_SERVER_ERROR,
    ];
    for status in tel {
        assert!(validate_telemetry(reply(status, None, "{}")).is_err());
    }
    for body in ["", "<html>", "[]", "123"] {
        assert!(validate_telemetry(reply(StatusCode::OK, None, body)).is_err());
    }
    let mut requests = 0;
    let r = execute_with(&anon, true, |_| {
        requests += 1;
        ok(StatusCode::CONFLICT, Some("sid"), "")
    })
    .await?;
    assert!(validate_telemetry(r).is_err() && requests == 2);
    assert!(
        execute_with(&anon, true, |_| ok(StatusCode::CONFLICT, None, ""))
            .await
            .is_err()
    );
    Ok(())
}
