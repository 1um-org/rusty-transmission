//! Bounded JSON-RPC liveness probe for the container healthcheck.

#[cfg(test)]
use std::future::Future;
use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use http::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderValue};
use http::{Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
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

use config::{credentials, load_settings, valid_rpc_envelope, validate_telemetry};

const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const SESSION_ID: &str = "x-transmission-session-id";
const SESSION_GET: &[u8] = br#"{"jsonrpc":"2.0","method":"session_get","id":1}"#;
const MAX_PROBE_BODY: usize = 1024 * 1024;

pub(crate) struct Probe {
    pub(crate) target: RpcBind,
    host: String,
    path: String,
    telemetry_path: String,
    authorization: Option<HeaderValue>,
}

pub(crate) struct ProbeResponse {
    pub(crate) status: StatusCode,
    pub(crate) session: Option<HeaderValue>,
    pub(crate) body: Bytes,
}

type ProbeRequest = Request<Full<Bytes>>;

pub async fn check(directory: &Path, env: &EnvMode) -> Result<(), DaemonError> {
    check_with_cli(directory, &Cli::default(), env).await
}

async fn probe_timeout(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
    telemetry: bool,
) -> Result<(Probe, ProbeResponse), DaemonError> {
    let probe = Probe::load(directory, cli, env)?;
    let response = tokio::time::timeout(PROBE_TIMEOUT, probe.execute(telemetry))
        .await
        .map_err(|_| {
            failure(if telemetry {
                "telemetry request timed out"
            } else {
                "RPC probe timed out"
            })
        })??;
    Ok((probe, response))
}

pub async fn check_with_cli(directory: &Path, cli: &Cli, env: &EnvMode) -> Result<(), DaemonError> {
    let (probe, response) = probe_timeout(directory, cli, env, false).await?;
    probe.validate_healthcheck(response)
}

pub async fn telemetry_with_cli(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
) -> Result<String, DaemonError> {
    let (_, response) = probe_timeout(directory, cli, env, true).await?;
    validate_telemetry(response)
}

impl Probe {
    pub(crate) fn new(settings: &Map<String, Value>, env: &EnvMode) -> Result<Self, DaemonError> {
        let port = settings.get("rpc_port").map_or(Ok(9091), |port| {
            port.as_u64()
                .and_then(|port| u16::try_from(port).ok())
                .ok_or_else(|| failure("invalid RPC port"))
        })?;
        let bind = settings
            .get("rpc_bind_address")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let normalized = match bind {
            "" | "0.0.0.0" => "127.0.0.1",
            "::" | "[::]" => "::1",
            text => text
                .strip_prefix('[')
                .and_then(|text| text.strip_suffix(']'))
                .unwrap_or(text),
        };
        let target = RpcBind::parse(normalized, port).map_err(probe_error)?;
        let host = match &target {
            RpcBind::Tcp(addr) => addr.to_string(),
            RpcBind::Unix(_) => "localhost".into(),
        };
        let url = settings
            .get("rpc_url")
            .map_or(Ok("/transmission/"), |value| {
                value
                    .as_str()
                    .ok_or_else(|| failure("invalid RPC URL path"))
            })?;
        let base = normalize_url(url).map_err(probe_error)?;
        let path = format!("{base}rpc/");
        let telemetry_path = format!("{base}telemetry");
        Ok(Self {
            target,
            host,
            path,
            telemetry_path,
            authorization: credentials(env)?,
        })
    }

    pub(crate) fn load(directory: &Path, cli: &Cli, env: &EnvMode) -> Result<Self, DaemonError> {
        Self::new(&load_settings(directory, cli, env)?, env)
    }

    async fn send_over_target(&self, request: ProbeRequest) -> Result<ProbeResponse, DaemonError> {
        let stream = match &self.target {
            RpcBind::Tcp(addr) => {
                RpcStream::Tcp(TcpStream::connect(addr).await.map_err(probe_error)?)
            }
            RpcBind::Unix(path) => {
                RpcStream::Unix(UnixStream::connect(path).await.map_err(probe_error)?)
            }
        };
        exchange(stream, request).await
    }

    async fn execute(&self, telemetry: bool) -> Result<ProbeResponse, DaemonError> {
        let response = self
            .send_over_target(self.request(telemetry, None)?)
            .await?;
        if response.status != StatusCode::CONFLICT {
            return Ok(response);
        }
        let session = challenge_session(response)?;
        self.send_over_target(self.request(telemetry, Some(session))?)
            .await
    }

    #[cfg(test)]
    async fn send_with_csrf<F, Fut>(
        &self,
        telemetry: bool,
        mut send: F,
    ) -> Result<ProbeResponse, DaemonError>
    where
        F: FnMut(ProbeRequest) -> Fut,
        Fut: Future<Output = Result<ProbeResponse, DaemonError>>,
    {
        let response = send(self.request(telemetry, None)?).await?;
        if response.status != StatusCode::CONFLICT {
            return Ok(response);
        }
        let session = challenge_session(response)?;
        send(self.request(telemetry, Some(session))?).await
    }

    #[cfg(test)]
    pub(crate) async fn run_with<F, Fut>(&self, send: F) -> Result<(), DaemonError>
    where
        F: FnMut(ProbeRequest) -> Fut,
        Fut: Future<Output = Result<ProbeResponse, DaemonError>>,
    {
        self.validate_healthcheck(self.send_with_csrf(false, send).await?)
    }

    #[cfg(test)]
    pub(crate) async fn telemetry_with<F, Fut>(&self, send: F) -> Result<String, DaemonError>
    where
        F: FnMut(ProbeRequest) -> Fut,
        Fut: Future<Output = Result<ProbeResponse, DaemonError>>,
    {
        validate_telemetry(self.send_with_csrf(true, send).await?)
    }

    fn validate_healthcheck(&self, response: ProbeResponse) -> Result<(), DaemonError> {
        match response.status {
            StatusCode::OK => {
                if valid_rpc_envelope(&response.body) {
                    Ok(())
                } else {
                    Err(failure("RPC returned invalid JSON-RPC envelope"))
                }
            }
            StatusCode::UNAUTHORIZED if self.authorization.is_none() => Ok(()),
            status => Err(failure(format!("RPC returned HTTP {status}"))),
        }
    }

    fn request(
        &self,
        telemetry: bool,
        session: Option<HeaderValue>,
    ) -> Result<ProbeRequest, DaemonError> {
        let builder = if telemetry {
            Request::get(&self.telemetry_path)
        } else {
            Request::post(&self.path).header(CONTENT_TYPE, "application/json")
        };
        let body = if telemetry { &[][..] } else { SESSION_GET };
        let mut request = builder
            .header(HOST, &self.host)
            .body(Full::new(Bytes::from_static(body)))
            .map_err(probe_error)?;
        if let Some(value) = &self.authorization {
            request.headers_mut().insert(AUTHORIZATION, value.clone());
        }
        if let Some(value) = session {
            request.headers_mut().insert(SESSION_ID, value);
        }
        Ok(request)
    }
}

pub(crate) async fn exchange<Io: AsyncRead + AsyncWrite + Unpin>(
    stream: Io,
    request: ProbeRequest,
) -> Result<ProbeResponse, DaemonError> {
    let (mut client, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(probe_error)?;
    let work = async {
        let response = client.send_request(request).await.map_err(probe_error)?;
        let status = response.status();
        let session = response.headers().get(SESSION_ID).cloned();
        let body = if status == StatusCode::OK {
            Limited::new(response.into_body(), MAX_PROBE_BODY)
                .collect()
                .await
                .map_err(probe_error)?
                .to_bytes()
        } else {
            Bytes::new()
        };
        Ok(ProbeResponse {
            status,
            session,
            body,
        })
    };
    tokio::pin!(work);
    tokio::pin!(connection);
    tokio::select! {
        biased;
        result = &mut work => result,
        conn = &mut connection => {
            conn.map_err(probe_error)?;
            work.await
        }
    }
}

fn challenge_session(response: ProbeResponse) -> Result<HeaderValue, DaemonError> {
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
