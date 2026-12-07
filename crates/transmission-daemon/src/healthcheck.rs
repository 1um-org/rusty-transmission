//! Bounded JSON-RPC liveness probe for the container healthcheck.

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
use crate::cli::{Cli, default_download_dir};
use crate::config_load::read_existing;
use crate::rpc::{RpcBind, normalize_url};

const SESSION_ID: &str = "x-transmission-session-id";
const SESSION_GET: &[u8] = br#"{"jsonrpc":"2.0","method":"session_get","id":1}"#;
const MAX_PROBE_BODY: usize = 1024 * 1024;

pub(crate) struct Probe {
    pub(crate) target: RpcBind,
    host: String,
    path: String,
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

pub async fn check_with_cli(directory: &Path, cli: &Cli, env: &EnvMode) -> Result<(), DaemonError> {
    let profile = cli.profile(env).map_err(probe_error)?;
    let mut file = read_existing(directory, profile)
        .map_err(probe_error)?
        .unwrap_or_default();
    if profile.is_strict() {
        file.entry("rpc_bind_address")
            .or_insert_with(|| Value::from("127.0.0.1"));
    }
    let (settings, _) = cli
        .merged_settings(file, env_settings(env)?, &default_download_dir(env))
        .map_err(probe_error)?;
    let probe = Probe::new(&settings, env)?;
    tokio::time::timeout(
        Duration::from_secs(10),
        probe.run_with(|request| async {
            match &probe.target {
                RpcBind::Tcp(addr) => {
                    exchange(
                        TcpStream::connect(addr).await.map_err(probe_error)?,
                        request,
                    )
                    .await
                }
                RpcBind::Unix(path) => {
                    exchange(
                        UnixStream::connect(path).await.map_err(probe_error)?,
                        request,
                    )
                    .await
                }
            }
        }),
    )
    .await
    .map_err(|_| failure("RPC probe timed out"))?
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
        Ok(Self {
            target,
            host,
            path,
            authorization: credentials(env)?,
        })
    }

    pub(crate) async fn run_with<F, Fut>(&self, mut send: F) -> Result<(), DaemonError>
    where
        F: FnMut(ProbeRequest) -> Fut,
        Fut: Future<Output = Result<ProbeResponse, DaemonError>>,
    {
        let response = send(self.request(None)?).await?;
        let response = if response.status == StatusCode::CONFLICT {
            let session = response
                .session
                .filter(|value| !value.is_empty())
                .ok_or_else(|| failure("RPC session challenge did not include a session ID"))?;
            send(self.request(Some(session))?).await?
        } else {
            response
        };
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

    fn request(&self, session: Option<HeaderValue>) -> Result<ProbeRequest, DaemonError> {
        let mut request = Request::post(&self.path)
            .header(HOST, &self.host)
            .header(CONTENT_TYPE, "application/json")
            .body(Full::new(Bytes::from_static(SESSION_GET)))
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

fn valid_rpc_envelope(body: &[u8]) -> bool {
    let Ok(Value::Object(map)) = serde_json::from_slice::<Value>(body) else {
        return false;
    };
    let tr5_ok = map.get("jsonrpc").and_then(Value::as_str) == Some("2.0")
        && map.contains_key("result")
        && !map.contains_key("error");
    let tr4_ok = map.get("result").and_then(Value::as_str) == Some("success");
    tr5_ok || tr4_ok
}

fn credentials(env: &EnvMode) -> Result<Option<HeaderValue>, DaemonError> {
    let read = |key| -> Result<Option<String>, DaemonError> {
        env.var_os(key)
            .filter(|value| !value.is_empty())
            .map(|value| {
                value
                    .into_string()
                    .map_err(|_| failure("invalid RPC credentials"))
            })
            .transpose()
    };
    let raw = if let Some(auth) = read("TR_AUTH")? {
        auth
    } else {
        match (
            read("TRANSMISSION_RPC_USERNAME")?,
            read("TRANSMISSION_RPC_PASSWORD")?,
        ) {
            (None, None) => return Ok(None),
            (Some(user), Some(password)) => format!("{user}:{password}"),
            _ => {
                return Err(failure(
                    "RPC environment credentials require both username and password",
                ));
            }
        }
    };
    if !raw.contains(':') {
        return Err(failure("TR_AUTH must be in user:password form"));
    }
    let encoded = tr_codec::base64_encode(raw.as_bytes());
    let mut value = HeaderValue::from_str(&format!("Basic {encoded}")).map_err(probe_error)?;
    value.set_sensitive(true);
    Ok(Some(value))
}

fn env_settings(env: &EnvMode) -> Result<Vec<(String, String)>, DaemonError> {
    let vars: Vec<_> = match env {
        EnvMode::Fixed(vars) => vars
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        EnvMode::Process => std::env::vars_os().collect(),
    };
    vars.into_iter()
        .filter_map(
            |(key, value)| match (key.into_string(), value.into_string()) {
                (Ok(key), Ok(value)) if key.starts_with("TR_SETTING_") => Some(Ok((key, value))),
                (Ok(key), Err(_)) if key.starts_with("TR_SETTING_") => {
                    Some(Err(failure(format!("invalid environment setting {key}"))))
                }
                _ => None,
            },
        )
        .collect()
}

fn probe_error(error: impl std::fmt::Display) -> DaemonError {
    failure(error.to_string())
}

fn failure(message: impl Into<String>) -> DaemonError {
    DaemonError::HealthcheckFailed(message.into())
}
