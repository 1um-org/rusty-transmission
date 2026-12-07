//! Socket creation for the RPC listener.

use std::fs;
use std::io;
use std::net::SocketAddr;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

#[cfg(not(target_os = "linux"))]
use nix::fcntl::{FcntlArg, FdFlag, fcntl};
use nix::sys::socket::{
    AddressFamily, Backlog, SockFlag, SockType, SockaddrIn6, UnixAddr, bind, listen, setsockopt,
    socket,
    sockopt::{Ipv6V6Only, ReuseAddr},
};
use tokio::net::{TcpListener, UnixListener};

use super::Listener;

pub(super) struct SocketPath {
    pub(super) path: PathBuf,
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

pub(super) fn bind_tcp(addr: SocketAddr) -> io::Result<TcpListener> {
    let listener = match addr {
        SocketAddr::V4(_) => std::net::TcpListener::bind(addr)?,
        SocketAddr::V6(addr) => {
            let fd = stream_socket(AddressFamily::Inet6)?;
            setsockopt(&fd, ReuseAddr, &true)?;
            setsockopt(&fd, Ipv6V6Only, &true)?;
            bind(fd.as_raw_fd(), &SockaddrIn6::from(addr))?;
            listen(&fd, Backlog::MAXCONN)?;
            std::net::TcpListener::from(fd)
        }
    };
    listener.set_nonblocking(true)?;
    TcpListener::from_std(listener)
}

/// Removes a leftover socket file only when nothing is listening on it.
fn reclaim_stale_socket(path: &Path) {
    let stale = fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_socket())
        && matches!(
            std::os::unix::net::UnixStream::connect(path),
            Err(err) if err.kind() == io::ErrorKind::ConnectionRefused
        );
    if stale {
        let _ = fs::remove_file(path);
    }
}

pub(super) fn bind_unix(path: &Path, mode: u32) -> io::Result<Listener> {
    reclaim_stale_socket(path);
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

#[cfg(test)]
mod tests {
    use nix::sys::socket::{getsockopt, sockopt};

    use super::bind_tcp;

    #[tokio::test]
    async fn ipv6_bind_enables_reuse_addr_and_v6_only() -> Result<(), Box<dyn std::error::Error>> {
        let listener = bind_tcp("[::1]:0".parse()?)?;
        assert!(getsockopt(&listener, sockopt::ReuseAddr)?);
        assert!(getsockopt(&listener, sockopt::Ipv6V6Only)?);
        Ok(())
    }
}
