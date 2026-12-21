//! Bounded JSON-RPC liveness probe for the container healthcheck.

use std::error::Error as StdError;
use std::future::Future;
use std::io::{self, ErrorKind as IoKind};
use std::{path::Path, pin::Pin, time::Duration};

use bytes::Bytes;
use http::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderName, HeaderValue};
use http::{Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::client::conn::http1::{Connection, SendRequest, handshake};
use hyper_util::rt::TokioIo;
use serde_json::{Map, Value};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpStream, UnixStream};
use tr_engine::EnvMode;

use crate::DaemonError;
use crate::cli::Cli;
use crate::rpc::{RpcBind, RpcStream, normalize_url};

#[path = "healthcheck_config.rs"]
mod config;

use config::{credentials, load_settings, valid_rpc_envelope};
pub use config::validate_telemetry;

const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const SESSION_ID: &str = "x-transmission-session-id";
const SESSION_GET: &[u8] = br#"{"jsonrpc":"2.0","method":"session_get","id":1}"#;
const MAX_PROBE_BODY: usize = 1024 * 1024;
pub const PROBE_HEADER: HeaderName = HeaderName::from_static("x-transmission-healthcheck");
pub const PROBE_HEADER_VALUE: &str = "1";

#[derive(Debug)]
pub struct Probe {
    pub target: RpcBind,
    host: String,
    path: String,
    telemetry_path: String,
    authorization: Option<HeaderValue>,
}

#[derive(Debug)]
pub struct ProbeResponse {
    pub status: StatusCode,
    pub session: Option<HeaderValue>,
    pub body: Bytes,
}

#[derive(Debug)]
pub enum SessionOutcome {
    Done(ProbeResponse),
    ClosedAfterChallenge(HeaderValue),
}

pub type ProbeRequest = Request<Full<Bytes>>;

pub async fn check(directory: &Path, env: &EnvMode) -> Result<(), DaemonError> {
    check_with_cli(directory, &Cli::default(), env).await
}

async fn run_probe(
    d: &Path,
    cli: &Cli,
    env: &EnvMode,
    tel: bool,
) -> Result<(Probe, ProbeResponse), DaemonError> {
    let probe = Probe::new(&load_settings(d, cli, env)?, env)?;
    let msg = if tel {
        "telemetry request timed out"
    } else {
        "RPC probe timed out"
    };
    let res = tokio::time::timeout(PROBE_TIMEOUT, probe.execute(tel))
        .await
        .map_err(|_| failure(msg))??;
    Ok((probe, res))
}

pub async fn check_with_cli(dir: &Path, cli: &Cli, env: &EnvMode) -> Result<(), DaemonError> {
    let (probe, res) = run_probe(dir, cli, env, false).await?;
    probe.validate_healthcheck(res)
}

pub async fn telemetry_with_cli(d: &Path, cli: &Cli, env: &EnvMode) -> Result<String, DaemonError> {
    validate_telemetry(run_probe(d, cli, env, true).await?.1)
}

impl Probe {
    pub fn new(settings: &Map<String, Value>, env: &EnvMode) -> Result<Self, DaemonError> {
        let port = settings.get("rpc_port").map_or(Ok(9091), |p| {
            p.as_u64()
                .and_then(|v| u16::try_from(v).ok())
                .ok_or_else(|| failure("invalid RPC port"))
        })?;
        let bind = settings
            .get("rpc_bind_address")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let norm = match bind {
            "" | "0.0.0.0" => "127.0.0.1",
            "::" | "[::]" => "::1",
            t => t
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap_or(t),
        };
        let target = RpcBind::parse(norm, port).map_err(probe_error)?;
        let host = match &target {
            RpcBind::Tcp(addr) => addr.to_string(),
            RpcBind::Unix(_) => "localhost".into(),
        };
        let url = settings.get("rpc_url").map_or(Ok("/transmission/"), |v| {
            v.as_str().ok_or_else(|| failure("invalid RPC URL path"))
        })?;
        let base = normalize_url(url).map_err(probe_error)?;
        Ok(Self {
            target,
            host,
            path: format!("{base}rpc/"),
            telemetry_path: format!("{base}telemetry"),
            authorization: credentials(env)?,
        })
    }

    async fn connect(&self) -> Result<RpcStream, DaemonError> {
        match &self.target {
            RpcBind::Tcp(a) => TcpStream::connect(a)
                .await
                .map(RpcStream::Tcp)
                .map_err(probe_error),
            RpcBind::Unix(p) => UnixStream::connect(p)
                .await
                .map(RpcStream::Unix)
                .map_err(probe_error),
        }
    }

    async fn execute(&self, telemetry: bool) -> Result<ProbeResponse, DaemonError> {
        let first = self.request(telemetry)?;
        let retry = self.request(telemetry)?;
        match exchange_session(self.connect().await?, first, Some(retry)).await? {
            SessionOutcome::Done(res) => Ok(res),
            SessionOutcome::ClosedAfterChallenge(id) => {
                let mut req = self.request(telemetry)?;
                req.headers_mut().insert(SESSION_ID, id);
                exchange(self.connect().await?, req).await
            }
        }
    }

    pub fn validate_healthcheck(&self, response: ProbeResponse) -> Result<(), DaemonError> {
        match response.status {
            StatusCode::OK if valid_rpc_envelope(&response.body) => Ok(()),
            StatusCode::OK => Err(failure("RPC returned invalid JSON-RPC envelope")),
            StatusCode::UNAUTHORIZED if self.authorization.is_none() => Ok(()),
            status => Err(failure(format!("RPC returned HTTP {status}"))),
        }
    }

    pub fn request(&self, telemetry: bool) -> Result<ProbeRequest, DaemonError> {
        let builder = if telemetry {
            Request::get(&self.telemetry_path)
        } else {
            Request::post(&self.path).header(CONTENT_TYPE, "application/json")
        };
        let body: &'static [u8] = if telemetry { &[] } else { SESSION_GET };
        let mut req = builder
            .header(HOST, &self.host)
            .body(Full::new(Bytes::from_static(body)))
            .map_err(probe_error)?;
        let h = req.headers_mut();
        if !telemetry {
            h.insert(PROBE_HEADER, HeaderValue::from_static(PROBE_HEADER_VALUE));
        }
        if let Some(value) = &self.authorization {
            h.insert(AUTHORIZATION, value.clone());
        }
        Ok(req)
    }
}

pub async fn exchange<Io: AsyncRead + AsyncWrite + Unpin>(
    stream: Io,
    request: ProbeRequest,
) -> Result<ProbeResponse, DaemonError> {
    match exchange_session(stream, request, None).await? {
        SessionOutcome::Done(response) => Ok(response),
        SessionOutcome::ClosedAfterChallenge(_) => {
            Err(failure("connection closed after challenge"))
        }
    }
}

pub async fn exchange_session<Io: AsyncRead + AsyncWrite + Unpin>(
    stream: Io,
    first_request: ProbeRequest,
    retry_request: Option<ProbeRequest>,
) -> Result<SessionOutcome, DaemonError> {
    let (mut client, connection) = handshake(TokioIo::new(stream)).await.map_err(probe_error)?;
    tokio::pin!(connection);
    let mut done = false;
    let first = drive(
        &mut connection,
        &mut done,
        send_one(&mut client, first_request),
    )
    .await
    .map_err(probe_error)??;
    let Some(mut retry) = retry_request.filter(|_| first.status == StatusCode::CONFLICT) else {
        return Ok(SessionOutcome::Done(first));
    };
    let session = challenge_session(first)?;
    if done || client.is_closed() {
        return Ok(SessionOutcome::ClosedAfterChallenge(session));
    }
    retry.headers_mut().insert(SESSION_ID, session.clone());
    let work = async move {
        client.ready().await?;
        send_one(&mut client, retry).await
    };
    match drive(&mut connection, &mut done, work).await {
        Ok(res) => res.map(SessionOutcome::Done),
        Err(err) if is_closed_error(&err) => Ok(SessionOutcome::ClosedAfterChallenge(session)),
        Err(err) => Err(probe_error(err)),
    }
}

async fn drive<Io: AsyncRead + AsyncWrite + Unpin, T>(
    connection: &mut Pin<&mut Connection<TokioIo<Io>, Full<Bytes>>>,
    conn_done: &mut bool,
    work: impl Future<Output = Result<T, hyper::Error>>,
) -> Result<T, hyper::Error> {
    if *conn_done {
        return work.await;
    }
    tokio::pin!(work);
    tokio::select! {
        biased;
        result = &mut work => result,
        conn = connection.as_mut() => { *conn_done = true; conn?; work.await }
    }
}

async fn send_one(
    client: &mut SendRequest<Full<Bytes>>,
    request: ProbeRequest,
) -> Result<Result<ProbeResponse, DaemonError>, hyper::Error> {
    let res = client.send_request(request).await?;
    let (status, session) = (res.status(), res.headers().get(SESSION_ID).cloned());
    let body = if matches!(status, StatusCode::OK | StatusCode::CONFLICT) {
        let collected = Limited::new(res.into_body(), MAX_PROBE_BODY)
            .collect()
            .await;
        match collected {
            Ok(c) if status == StatusCode::OK => c.to_bytes(),
            Err(e) if status == StatusCode::OK => return Ok(Err(probe_error(e))),
            _ => Bytes::new(),
        }
    } else {
        Bytes::new()
    };
    Ok(Ok(ProbeResponse {
        status,
        session,
        body,
    }))
}

fn is_closed_error(error: &hyper::Error) -> bool {
    use IoKind::{BrokenPipe, ConnectionAborted, ConnectionReset, UnexpectedEof};
    let io_closed = error
        .source()
        .and_then(|e| e.downcast_ref::<io::Error>())
        .is_some_and(|e| {
            matches!(
                e.kind(),
                BrokenPipe | ConnectionReset | ConnectionAborted | UnexpectedEof
            )
        });
    error.is_closed() || error.is_canceled() || error.is_incomplete_message() || io_closed
}

pub fn challenge_session(response: ProbeResponse) -> Result<HeaderValue, DaemonError> {
    response
        .session
        .filter(|value| !value.is_empty())
        .ok_or_else(|| failure("RPC session challenge did not include a session ID"))
}

pub(super) fn probe_error(error: impl std::fmt::Display) -> DaemonError {
    failure(error.to_string())
}

pub(super) fn failure(message: impl Into<String>) -> DaemonError {
    DaemonError::HealthcheckFailed(message.into())
}
