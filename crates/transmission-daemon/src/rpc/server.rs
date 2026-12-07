//! RPC listener admission, HTTP/1.1 connection ownership, and shutdown.

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use http::{Request, StatusCode};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream, UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tr_engine::{ClockMode, RngMode};

use crate::DaemonError;
use crate::rpc::codec::{self, HttpResponse};
use crate::rpc::gate::{Gate, RequestPeer};
use crate::rpc::{
    AntiBruteForce, MethodCtx, RpcBind, RpcServer, bind_failed, dispatch, validate_unix_path,
};

mod bind;
#[cfg(test)]
mod tests;
mod timeout_io;

use bind::{SocketPath, bind_tcp, bind_unix};
use timeout_io::TimeoutIo;

const CONNECTION_LIMIT: usize = 64;
const PER_IP_LIMIT: usize = 8;
const HEADER_DEADLINE: Duration = Duration::from_secs(30);
const ACCEPT_BACKOFF: Duration = Duration::from_millis(50);
const SHUTDOWN_DEADLINE: Duration = Duration::from_secs(8);

/// A synchronously bound RPC listener ready to run on the current Tokio runtime.
pub struct BoundRpcServer {
    listener: Option<Listener>,
    gate: Gate,
    methods: MethodCtx,
    shutdown: watch::Receiver<bool>,
}

pub(super) const fn has_capacity(active: usize) -> bool {
    active < CONNECTION_LIMIT
}

enum Listener {
    Tcp(TcpListener),
    Unix(UnixListener, SocketPath),
}

enum Accepted {
    Tcp(TcpStream, SocketAddr),
    Unix(UnixStream),
}

impl RpcServer {
    pub fn bind(self) -> Result<BoundRpcServer, DaemonError> {
        if self.settings.enabled {
            tokio::runtime::Handle::try_current()
                .map_err(|_| bind_failed("RPC bind requires an entered Tokio runtime"))?;
        }
        let enabled = self.settings.enabled;
        let listener = enabled
            .then(|| Listener::bind(&self.settings.bind, self.settings.socket_mode))
            .transpose()?;
        let gate = Gate::new(&self.settings, ClockMode::System, RngMode::Os)?;
        let (methods, shutdown) = (self.methods, self.shutdown);
        Ok(BoundRpcServer {
            listener,
            gate,
            methods,
            shutdown,
        })
    }
}

/// Canonical peer IP subject to `PER_IP_LIMIT`; loopback peers are exempt.
pub(super) fn tracked_ip(ip: IpAddr) -> Option<IpAddr> {
    let ip = ip.to_canonical();
    (!ip.is_loopback()).then_some(ip)
}

/// Drop one connection from `ip`'s count, forgetting the entry at zero.
fn release(per_ip: &mut BTreeMap<IpAddr, usize>, ip: IpAddr) {
    if let Some(count) = per_ip.get_mut(&ip) {
        *count = count.saturating_sub(1);
        if *count == 0 {
            per_ip.remove(&ip);
        }
    }
}

/// Accept errors that must not kill the daemon (fd exhaustion, aborted handshakes).
pub(super) fn is_transient_accept(error: &io::Error) -> bool {
    use io::ErrorKind::{ConnectionAborted, ConnectionReset, Interrupted, WouldBlock};
    use nix::errno::Errno::{
        self, ECONNREFUSED, EHOSTDOWN, EHOSTUNREACH, EMFILE, ENETDOWN, ENETUNREACH, ENFILE,
        ENOPROTOOPT, EOPNOTSUPP, EPERM, EPROTO,
    };
    matches!(
        error.kind(),
        ConnectionAborted | ConnectionReset | WouldBlock | Interrupted
    ) || match error.raw_os_error().map(Errno::from_raw) {
        Some(
            EMFILE | ENFILE | EPROTO | ENETDOWN | ENOPROTOOPT | EHOSTDOWN | EHOSTUNREACH
            | EOPNOTSUPP | ENETUNREACH | EPERM | ECONNREFUSED,
        ) => true,
        #[cfg(target_os = "linux")]
        Some(Errno::ENONET) => true,
        _ => false,
    }
}

impl BoundRpcServer {
    /// Handle for live gate updates after `run` consumes the server.
    pub fn anti_brute_force_handle(&self) -> AntiBruteForce {
        AntiBruteForce(self.gate.clone())
    }

    /// Runs blocking work (large reads, compression) off the single-threaded reactor.
    #[allow(clippy::disallowed_methods)]
    pub(crate) async fn run_blocking<T: Send + 'static>(
        job: impl FnOnce() -> T + Send + 'static,
    ) -> io::Result<T> {
        tokio::task::spawn_blocking(job)
            .await
            .map_err(io::Error::other)
    }

    pub fn local_bind(&self) -> Option<RpcBind> {
        match self.listener.as_ref()? {
            Listener::Tcp(listener) => listener.local_addr().ok().map(RpcBind::Tcp),
            Listener::Unix(_, path) => Some(RpcBind::Unix(path.path.clone())),
        }
    }

    #[allow(clippy::disallowed_methods)]
    pub async fn run(mut self) -> Result<(), DaemonError> {
        let Some(listener) = self.listener.take() else {
            wait_for_shutdown(&mut self.shutdown).await;
            return Ok(());
        };
        let (mut connections, mut per_ip) = (JoinSet::<Option<IpAddr>>::new(), BTreeMap::new());
        while !*self.shutdown.borrow() {
            tokio::select! {
                biased;
                _ = self.shutdown.changed() => break,
                done = connections.join_next(), if !connections.is_empty() => {
                    if let Some(Ok(Some(ip))) = done {
                        release(&mut per_ip, ip);
                    }
                }
                accepted = listener.accept(), if has_capacity(connections.len()) => {
                    let accepted = match accepted {
                        Ok(accepted) => accepted,
                        Err(error) if is_transient_accept(&error) => {
                            log::warn!("RPC accept failed transiently: {error}");
                            tokio::time::sleep(ACCEPT_BACKOFF).await;
                            continue;
                        }
                        Err(error) => return Err(DaemonError::BindFailed(error)),
                    };
                    let ip = match &accepted {
                        Accepted::Tcp(_, addr) => tracked_ip(addr.ip()),
                        Accepted::Unix(_) => None,
                    };
                    if let Some(ip) = ip {
                        let count = per_ip.get(&ip).copied().unwrap_or(0);
                        if count >= PER_IP_LIMIT {
                            continue;
                        }
                        per_ip.insert(ip, count.saturating_add(1));
                    }
                    let (gate, methods, shutdown) = (self.gate.clone(), self.methods.clone(), self.shutdown.clone());
                    connections.spawn(async move {
                        match accepted {
                            Accepted::Tcp(stream, addr) => serve(stream, RequestPeer::Tcp(addr.ip()), gate, methods, shutdown).await,
                            Accepted::Unix(stream) => serve(stream, RequestPeer::Unix, gate, methods, shutdown).await,
                        }
                        ip
                    });
                }
            }
        }
        drop(listener);
        let _ = tokio::time::timeout(SHUTDOWN_DEADLINE, async {
            while connections.join_next().await.is_some() {}
        })
        .await;
        Ok(())
    }
}

impl Listener {
    fn bind(target: &RpcBind, mode: u32) -> Result<Self, DaemonError> {
        match target {
            RpcBind::Tcp(addr) => Ok(Self::Tcp(bind_tcp(*addr).map_err(DaemonError::BindFailed)?)),
            RpcBind::Unix(path) => {
                validate_unix_path(path)?;
                bind_unix(path, mode).map_err(DaemonError::BindFailed)
            }
        }
    }

    async fn accept(&self) -> io::Result<Accepted> {
        match self {
            Self::Tcp(listener) => {
                let (stream, addr) = listener.accept().await?;
                let _ = stream.set_nodelay(true);
                Ok(Accepted::Tcp(stream, addr))
            }
            Self::Unix(listener, _) => listener
                .accept()
                .await
                .map(|(stream, _)| Accepted::Unix(stream)),
        }
    }
}

async fn wait_for_shutdown(shutdown: &mut watch::Receiver<bool>) {
    while !*shutdown.borrow() {
        if shutdown.changed().await.is_err() {
            break;
        }
    }
}

async fn serve<Io>(
    io: Io,
    peer: RequestPeer,
    gate: Gate,
    methods: MethodCtx,
    mut shutdown: watch::Receiver<bool>,
) where
    Io: AsyncRead + AsyncWrite + Unpin,
{
    let service = service_fn(|request| async {
        Ok::<_, std::convert::Infallible>(serve_request(request, peer, &gate, &methods).await)
    });
    let mut protocol = hyper::server::conn::http1::Builder::new();
    protocol
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_DEADLINE)
        .max_headers(4096)
        .max_buf_size(codec::HEADER_LIMIT)
        .half_close(true);
    let connection = protocol.serve_connection(TokioIo::new(TimeoutIo::new(io)), service);
    tokio::pin!(connection);
    tokio::select! {
        biased;
        _ = &mut connection => {}
        () = wait_for_shutdown(&mut shutdown) => {
            connection.as_mut().graceful_shutdown();
            let _ = connection.await;
        }
    }
}

async fn serve_request(
    request: Request<Incoming>,
    peer: RequestPeer,
    gate: &Gate,
    methods: &MethodCtx,
) -> HttpResponse {
    let mut response = if !codec::headers_fit(&request) {
        codec::empty(StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE)
    } else if let Some(response) = gate.check(peer, &request) {
        return response;
    } else if let Err(status) =
        codec::check_declared_length_capped(request.headers(), codec::TORRENT_ADD_LIMIT)
    {
        codec::empty(status)
    } else {
        let gzip = codec::accepts_gzip(request.headers());
        let body = codec::read_body_capped(request.into_body(), codec::TORRENT_ADD_LIMIT).await;
        match body {
            Ok(body) => {
                let id = gate.session_id().ok();
                let session = id.as_ref().and_then(|v| v.to_str().ok());
                dispatch::dispatch(methods, &body, gzip, session).await
            }
            Err(status) => codec::empty(status),
        }
    };
    gate.decorate(&mut response);
    response
}
