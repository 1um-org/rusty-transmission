//! HTTP/1.1 RPC configuration and server ownership.

pub mod methods;

mod acl;
mod auth;
mod codec;
mod csrf;
mod dispatch;
mod gate;
mod prescan;
mod server;
mod torrent_get_reply;

#[cfg(test)]
#[path = "dispatch_index_tests.rs"]
mod dispatch_index_tests;
#[cfg(test)]
mod rpc_gate_tests;

pub(crate) use acl::Whitelist;
pub use server::BoundRpcServer;

/// Live updater for the gate's anti-brute-force threshold.
#[derive(Clone)]
pub struct AntiBruteForce(gate::Gate);

impl AntiBruteForce {
    pub fn apply(&self, settings: &RpcSettings) {
        self.0.set_anti_brute_force(
            settings.anti_brute_force_enabled,
            settings.anti_brute_force_threshold,
        );
        self.0.apply(settings);
    }

    pub fn set(&self, enabled: bool, threshold: u64) {
        self.0.set_anti_brute_force(enabled, threshold);
    }

    pub(crate) fn record_watchdir(&self, added: u64, errors: u64) {
        self.0.record_watchdir(added, errors);
    }
}

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tokio::sync::watch;
use tr_engine::PrivacyProfile;

use crate::DaemonError;
pub use methods::{HttpFailure, MethodCtx, RpcError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RpcBind {
    Tcp(SocketAddr),
    Unix(PathBuf),
}

impl RpcBind {
    pub fn parse(input: &str, port: u16) -> Result<Self, DaemonError> {
        if let Some(path) = input.strip_prefix("unix:") {
            let path = PathBuf::from(path);
            validate_unix_path(&path)?;
            return Ok(Self::Unix(path));
        }
        let ip = input
            .parse::<IpAddr>()
            .map_err(|_| bind_failed("invalid RPC bind address"))?;
        Ok(Self::Tcp(SocketAddr::new(ip, port)))
    }
}

#[derive(Clone)]
pub struct RpcSettings {
    pub enabled: bool,
    pub bind: RpcBind,
    pub url: String,
    pub socket_mode: u32,
    pub authentication_required: bool,
    pub username: String,
    pub password: String,
    pub whitelist_enabled: bool,
    pub whitelist: String,
    pub host_whitelist_enabled: bool,
    pub host_whitelist: String,
    pub anti_brute_force_enabled: bool,
    pub anti_brute_force_threshold: u64,
}

impl RpcSettings {
    pub fn from_settings(
        raw: &Map<String, Value>,
        profile: PrivacyProfile,
    ) -> Result<Self, DaemonError> {
        let get = |name, default| {
            raw.get(name).map_or(Ok(default), |value| {
                value
                    .as_str()
                    .ok_or_else(|| bind_failed(format!("{name} must be a string")))
            })
        };
        let flag = |name, default| {
            raw.get(name).map_or(Ok(default), |value| {
                value
                    .as_bool()
                    .ok_or_else(|| bind_failed(format!("{name} must be a boolean")))
            })
        };
        let uint = |name, default| {
            raw.get(name).map_or(Ok(default), |value| {
                value
                    .as_u64()
                    .ok_or_else(|| bind_failed(format!("{name} must be a nonnegative integer")))
            })
        };
        let port =
            u16::try_from(uint("rpc_port", 9091)?).map_err(|_| bind_failed("invalid RPC port"))?;
        let default_ip = if profile.is_strict() {
            "127.0.0.1"
        } else {
            "0.0.0.0"
        };
        let bind = RpcBind::parse(get("rpc_bind_address", default_ip)?, port)?;
        let socket_mode = match raw.get("rpc_socket_mode") {
            None => 0o750,
            Some(value) => value
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .or_else(|| value.as_str().and_then(|s| u32::from_str_radix(s, 8).ok()))
                .filter(|&mode| mode <= 0o7777)
                .ok_or_else(|| bind_failed("invalid RPC socket mode"))?,
        };
        let url = normalize_url(get("rpc_url", "/transmission/")?)?;
        Ok(Self {
            enabled: flag("rpc_enabled", true)?,
            bind,
            url,
            socket_mode,
            authentication_required: flag("rpc_authentication_required", false)?,
            username: get("rpc_username", "")?.into(),
            password: get("rpc_password", "")?.into(),
            whitelist_enabled: flag("rpc_whitelist_enabled", true)?,
            whitelist: get("rpc_whitelist", "127.0.0.1,::1")?.into(),
            host_whitelist_enabled: flag("rpc_host_whitelist_enabled", true)?,
            host_whitelist: get("rpc_host_whitelist", "")?.into(),
            anti_brute_force_enabled: flag("anti_brute_force_enabled", false)?,
            anti_brute_force_threshold: uint("anti_brute_force_threshold", 100)?.max(1),
        })
    }
}

pub(crate) fn validate_unix_path(path: &Path) -> Result<(), DaemonError> {
    let bytes = path.as_os_str().as_encoded_bytes();
    if !path.is_absolute() || bytes.len() >= 108 || bytes.contains(&0) {
        return Err(bind_failed("invalid Unix RPC socket path"));
    }
    Ok(())
}

pub(crate) fn normalize_url(input: &str) -> Result<String, DaemonError> {
    let inner = input.trim_matches('/');
    let normalized = if inner.is_empty() {
        "/".to_owned()
    } else {
        format!("/{inner}/")
    };
    http::uri::PathAndQuery::try_from(normalized.as_str())
        .ok()
        .filter(|uri| uri.query().is_none() && !normalized.contains('#'))
        .map(|_| normalized)
        .ok_or_else(|| bind_failed("invalid RPC URL path"))
}

fn bind_failed(message: impl Into<String>) -> DaemonError {
    DaemonError::BindFailed(io::Error::new(io::ErrorKind::InvalidInput, message.into()))
}

/// Settings and method state are ready for the HTTP listener to take ownership.
pub struct RpcServer {
    pub settings: RpcSettings,
    pub methods: MethodCtx,
    pub shutdown: watch::Receiver<bool>,
}

impl RpcServer {
    pub fn new(settings: RpcSettings, methods: MethodCtx) -> (Self, RpcShutdown) {
        let (sender, shutdown) = watch::channel(false);
        let request = RpcShutdown(sender);
        (
            Self {
                settings,
                methods: methods.with_shutdown(request.clone()),
                shutdown,
            },
            request,
        )
    }
}

#[derive(Clone)]
pub struct RpcShutdown(watch::Sender<bool>);

impl RpcShutdown {
    pub fn request(&self) {
        self.0.send_replace(true);
    }
}

/// Unified TCP/Unix stream so `hyper` HTTP/1.1 monomorphizes only once.
pub(crate) enum RpcStream {
    Tcp(tokio::net::TcpStream),
    Unix(tokio::net::UnixStream),
}

impl tokio::io::AsyncRead for RpcStream {
    fn poll_read(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Tcp(s) => std::pin::Pin::new(s).poll_read(cx, buf),
            Self::Unix(s) => std::pin::Pin::new(s).poll_read(cx, buf),
        }
    }
}

impl tokio::io::AsyncWrite for RpcStream {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<io::Result<usize>> {
        match self.get_mut() {
            Self::Tcp(s) => std::pin::Pin::new(s).poll_write(cx, buf),
            Self::Unix(s) => std::pin::Pin::new(s).poll_write(cx, buf),
        }
    }

    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Tcp(s) => std::pin::Pin::new(s).poll_flush(cx),
            Self::Unix(s) => std::pin::Pin::new(s).poll_flush(cx),
        }
    }

    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Tcp(s) => std::pin::Pin::new(s).poll_shutdown(cx),
            Self::Unix(s) => std::pin::Pin::new(s).poll_shutdown(cx),
        }
    }

    fn is_write_vectored(&self) -> bool {
        match self {
            Self::Tcp(s) => s.is_write_vectored(),
            Self::Unix(s) => s.is_write_vectored(),
        }
    }

    fn poll_write_vectored(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> std::task::Poll<io::Result<usize>> {
        match self.get_mut() {
            Self::Tcp(s) => std::pin::Pin::new(s).poll_write_vectored(cx, bufs),
            Self::Unix(s) => std::pin::Pin::new(s).poll_write_vectored(cx, bufs),
        }
    }
}
