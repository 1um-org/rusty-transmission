//! System (section 11): `errno`, and system-header items the `libc` crate lacks (D-039).

use std::ffi::c_char;

#[cfg(any(target_os = "linux", target_os = "android"))]
fn errno_location() -> *mut i32 {
    // SAFETY: always valid for the calling thread.
    unsafe { libc::__errno_location() }
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd"))]
fn errno_location() -> *mut i32 {
    // SAFETY: always valid for the calling thread.
    unsafe { libc::__error() }
}

/// libevent `evutil_socket_t` (`typedef int` on POSIX; not emitted by the libevent bindings). D-039.
pub type evutil_socket_t = std::ffi::c_int;

/// The calling thread's `errno`.
pub fn errno() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

pub fn set_errno(v: i32) {
    // SAFETY: as above.
    unsafe { *errno_location() = v }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errno_roundtrip_and_thread_local() {
        set_errno(libc::ENOENT);
        assert_eq!(errno(), libc::ENOENT);
        std::thread::spawn(|| {
            set_errno(libc::EINVAL);
            assert_eq!(errno(), libc::EINVAL);
        })
        .join()
        .unwrap();
        assert_eq!(errno(), libc::ENOENT);
        // a failing syscall sets it
        // SAFETY: path is a valid NUL-terminated string.
        let r = unsafe { libc::open(c"/nonexistent/zz".as_ptr(), libc::O_RDONLY) };
        assert_eq!(r, -1);
        assert_eq!(errno(), libc::ENOENT);
    }
}

// D-039: system header items that the `libc` crate lacks (glibc sys/quota.h, paths.h).

/// `QCMD(cmd, type)` from glibc `sys/quota.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn QCMD(cmd: i32, typ: i32) -> i32 {
    (cmd << 8) | (typ & 0x00ff)
}

/// `_PATH_MOUNTED` from glibc `paths.h` (D-039).
pub const _PATH_MOUNTED: *const c_char = c"/etc/mtab".as_ptr();

/// `QIF_DQBLKSIZE_BITS` from glibc `sys/quota.h` (D-039).
pub const QIF_DQBLKSIZE_BITS: i32 = 10;

fn file_type_is(mode: libc::mode_t, kind: libc::mode_t) -> bool {
    (mode & libc::S_IFMT) == kind
}

/// `S_ISREG(mode)` from POSIX `sys/stat.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn S_ISREG(mode: libc::mode_t) -> bool {
    file_type_is(mode, libc::S_IFREG)
}

/// `S_ISDIR(mode)` from POSIX `sys/stat.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn S_ISDIR(mode: libc::mode_t) -> bool {
    file_type_is(mode, libc::S_IFDIR)
}

/// `INET_ADDRSTRLEN` from glibc `netinet/in.h` (D-039).
pub const INET_ADDRSTRLEN: i32 = 16;

/// `INET6_ADDRSTRLEN` from glibc `netinet/in.h` (D-039).
pub const INET6_ADDRSTRLEN: i32 = 46;

fn ipv6(a: &libc::in6_addr) -> std::net::Ipv6Addr {
    std::net::Ipv6Addr::from(a.s6_addr)
}

/// `IN6_IS_ADDR_UNSPECIFIED(a)` from glibc `netinet/in.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn IN6_IS_ADDR_UNSPECIFIED(a: &libc::in6_addr) -> bool {
    ipv6(a).is_unspecified()
}

/// `IN6_IS_ADDR_LOOPBACK(a)` from glibc `netinet/in.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn IN6_IS_ADDR_LOOPBACK(a: &libc::in6_addr) -> bool {
    ipv6(a).is_loopback()
}

/// `IN6_IS_ADDR_MULTICAST(a)` from glibc `netinet/in.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn IN6_IS_ADDR_MULTICAST(a: &libc::in6_addr) -> bool {
    ipv6(a).is_multicast()
}

/// `IN6_IS_ADDR_LINKLOCAL(a)` from glibc `netinet/in.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn IN6_IS_ADDR_LINKLOCAL(a: &libc::in6_addr) -> bool {
    ipv6(a).is_unicast_link_local()
}

/// `IN6_IS_ADDR_V4MAPPED(a)` from glibc `netinet/in.h` (function-like macro, D-039).
#[allow(non_snake_case)]
pub fn IN6_IS_ADDR_V4MAPPED(a: &libc::in6_addr) -> bool {
    ipv6(a).to_ipv4_mapped().is_some()
}
