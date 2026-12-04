//! Classification of UDP errors that must never stop the shared socket task.

use std::io;

/// True for per-datagram or interface hiccups (ICMP, buffer pressure, EINTR).
pub(super) fn is_transient(error: &io::Error) -> bool {
    use io::ErrorKind::{
        AddrNotAvailable, ConnectionRefused, ConnectionReset, HostUnreachable, Interrupted,
        NetworkUnreachable, WouldBlock,
    };
    matches!(
        error.kind(),
        ConnectionReset
            | ConnectionRefused
            | NetworkUnreachable
            | HostUnreachable
            | Interrupted
            | WouldBlock
            | AddrNotAvailable
    ) || error.raw_os_error() == Some(nix::errno::Errno::ENOBUFS as i32)
}

pub(super) fn unsupported_family(error: &io::Error) -> bool {
    use nix::errno::Errno;
    matches!(
        error.raw_os_error().map(Errno::from_raw),
        Some(Errno::EAFNOSUPPORT | Errno::EPROTONOSUPPORT)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_errors_are_classified() {
        for kind in [
            io::ErrorKind::ConnectionReset,
            io::ErrorKind::HostUnreachable,
            io::ErrorKind::Interrupted,
        ] {
            assert!(is_transient(&kind.into()));
        }
        assert!(is_transient(&io::Error::from_raw_os_error(
            nix::errno::Errno::ENOBUFS as i32
        )));
        assert!(!is_transient(&io::ErrorKind::PermissionDenied.into()));
    }
}
