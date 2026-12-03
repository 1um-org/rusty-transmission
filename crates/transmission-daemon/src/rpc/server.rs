//! RPC listener admission, HTTP/1.1 connection ownership, and shutdown.

use std::fs;
use std::io;
use std::net::SocketAddr;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use http::{Request, StatusCode};
use hyper::body::Incoming;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
#[cfg(not(target_os = "linux"))]
use nix::fcntl::{FcntlArg, FdFlag, fcntl};
use nix::sys::socket::{
    AddressFamily, Backlog, SockFlag, SockType, SockaddrIn6, UnixAddr, bind, listen, setsockopt,
    socket, sockopt::Ipv6V6Only,
};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::{TcpListener, TcpStream, UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tr_engine::{ClockMode, RngMode};

use crate::DaemonError;
use crate::rpc::codec::{self, HttpResponse};
use crate::rpc::dispatch;
use crate::rpc::gate::{Gate, RequestPeer};
use crate::rpc::{MethodCtx, RpcBind, RpcServer, bind_failed};

const CONNECTION_LIMIT: usize = 64;
const HEADER_DEADLINE: Duration = Duration::from_secs(30);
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
        let listener = self
            .settings
            .enabled
            .then(|| Listener::bind(&self.settings.bind, self.settings.socket_mode))
            .transpose()?;
        let gate = Gate::new(&self.settings, ClockMode::System, RngMode::Os)?;
        Ok(BoundRpcServer {
            listener,
            gate,
            methods: self.methods,
            shutdown: self.shutdown,
        })
    }
}

impl BoundRpcServer {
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
        let mut connections = JoinSet::new();
        while !*self.shutdown.borrow() {
            tokio::select! {
                biased;
                _ = self.shutdown.changed() => break,
                _ = connections.join_next(), if !connections.is_empty() => {}
                accepted = listener.accept(), if has_capacity(connections.len()) => {
                    let accepted = accepted.map_err(DaemonError::BindFailed)?;
                    let gate = self.gate.clone();
                    let methods = self.methods.clone();
                    let shutdown = self.shutdown.clone();
                    connections.spawn(async move {
                        match accepted {
                            Accepted::Tcp(stream, addr) => serve(stream, RequestPeer::Tcp(addr.ip()), gate, methods, shutdown).await,
                            Accepted::Unix(stream) => serve(stream, RequestPeer::Unix, gate, methods, shutdown).await,
                        }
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
                let address = path.as_os_str().as_encoded_bytes();
                if !path.is_absolute() || address.len() >= 108 || address.contains(&0) {
                    return Err(bind_failed("invalid Unix RPC socket path"));
                }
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

struct SocketPath {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl SocketPath {
    fn new(path: &Path) -> io::Result<Self> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.file_type().is_socket() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "RPC path is not a socket",
            ));
        }
        Ok(Self {
            path: path.into(),
            device: meta.dev(),
            inode: meta.ino(),
        })
    }
}

impl Drop for SocketPath {
    fn drop(&mut self) {
        if fs::symlink_metadata(&self.path).is_ok_and(|meta| {
            meta.file_type().is_socket() && meta.dev() == self.device && meta.ino() == self.inode
        }) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn bind_tcp(addr: SocketAddr) -> io::Result<TcpListener> {
    let listener = match addr {
        SocketAddr::V4(_) => std::net::TcpListener::bind(addr)?,
        SocketAddr::V6(addr) => {
            let fd = stream_socket(AddressFamily::Inet6)?;
            setsockopt(&fd, Ipv6V6Only, &true)?;
            bind(fd.as_raw_fd(), &SockaddrIn6::from(addr))?;
            listen(&fd, Backlog::MAXCONN)?;
            std::net::TcpListener::from(fd)
        }
    };
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

fn bind_unix(path: &Path, mode: u32) -> io::Result<Listener> {
    let fd = stream_socket(AddressFamily::Unix)?;
    bind(fd.as_raw_fd(), &UnixAddr::new(path)?)?;
    let path = SocketPath::new(path)?;
    fs::set_permissions(&path.path, fs::Permissions::from_mode(mode))?;
    listen(&fd, Backlog::MAXCONN)?;
    let listener = std::os::unix::net::UnixListener::from(fd);
    listener.set_nonblocking(true)?;
    Ok(Listener::Unix(UnixListener::from_std(listener)?, path))
}

fn stream_socket(family: AddressFamily) -> io::Result<OwnedFd> {
    #[cfg(target_os = "linux")]
    let flags = SockFlag::SOCK_CLOEXEC;
    #[cfg(not(target_os = "linux"))]
    let flags = SockFlag::empty();
    let fd = socket(family, SockType::Stream, flags, None)?;
    #[cfg(not(target_os = "linux"))]
    fcntl(&fd, FcntlArg::F_SETFD(FdFlag::FD_CLOEXEC))?;
    Ok(fd)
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
        .max_buf_size(codec::HEADER_LIMIT);
    let connection = protocol.serve_connection(TokioIo::new(io), service);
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
    } else if let Err(status) = codec::check_declared_length(request.headers()) {
        codec::empty(status)
    } else {
        let gzip = codec::accepts_gzip(request.headers());
        match codec::read_body(request.into_body()).await {
            Ok(body) => {
                let session = gate
                    .session_id()
                    .ok()
                    .and_then(|value| value.to_str().ok().map(str::to_owned));
                dispatch::dispatch(methods, &body, gzip, session.as_deref()).await
            }
            Err(status) => codec::empty(status),
        }
    };
    gate.decorate(&mut response);
    response
}
