use crate::*;
// Safe wrappers shared by tr_udp.rs and tr_lpd.rs (UNS-17a). They used to be two copies, one per file, of the same libc and libevent
// calls; each wrapper holds the single unsafe call for its function and takes references or slices instead of pointers.
// [no-equivalent: Rust-only support module; the C++ code calls the socket functions directly]
use crate::utils_ev::*;
use crate::net::*;
use crate::utils::*;
use tr_libevent_sys::*;
use std::ffi::c_void;

// socket(domain, SOCK_DGRAM, 0)
pub(crate) fn sys_socket(domain: i32) -> tr_socket_t {
    // SAFETY: socket() takes only integer arguments and has no pointer preconditions.
    unsafe { libc::socket(domain, libc::SOCK_DGRAM, 0) }
}
// setsockopt with a plain-data option value (the kernel reads size_of::<T>() bytes from it; T: CPlain means no padding to leak)
pub(crate) fn sys_setsockopt<T: CPlain>(fd: tr_socket_t, level: i32, name: i32, value: &T) -> i32 {
    // SAFETY: value is a live reference, so it is valid for the size_of::<T>() bytes passed; setsockopt only reads them.
    unsafe { libc::setsockopt(fd, level, name, value as *const T as *const c_void, std::mem::size_of::<T>() as libc::socklen_t) }
}
// getsockopt of an int option
pub(crate) fn sys_getsockopt_int(fd: tr_socket_t, level: i32, name: i32, value: &mut i32, len: &mut libc::socklen_t) -> i32 {
    // SAFETY: value and len are live exclusive references; getsockopt writes at most *len bytes into value, and callers pass the size of an i32.
    unsafe { libc::getsockopt(fd, level, name, value as *mut i32 as *mut c_void, len) }
}
// bind(sock, ss, sslen)
pub(crate) fn sys_bind(sock: tr_socket_t, ss: &libc::sockaddr_storage, sslen: libc::socklen_t) -> i32 {
    // [deviation: tr_udp.115] [deviation: tr_lpd.203] BUG-43b (DHT-UDP-B4): a caller length larger than the storage is clamped to it
    let sslen = sslen.min(std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t);
    // SAFETY: ss is a live sockaddr_storage, large enough for any sockaddr; bind only reads the first sslen bytes of it, and the kernel rejects a length that does not match the family.
    unsafe { libc::bind(sock, ss as *const libc::sockaddr_storage as *const libc::sockaddr, sslen) }
}
// recvfrom(s, buf, buf.len(), 0, from, fromlen)
pub(crate) fn sys_recvfrom(s: tr_socket_t, buf: &mut [u8], from: &mut libc::sockaddr_storage, fromlen: &mut libc::socklen_t) -> isize {
    // [deviation: tr_udp.115] [deviation: tr_lpd.203] BUG-43b (DHT-UDP-B4): a caller length larger than the storage is clamped to it, so the kernel never writes past `from`
    *fromlen = (*fromlen).min(std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t);
    // SAFETY: buf is a live slice and recvfrom writes at most buf.len() bytes into it; from and fromlen are live exclusive references and the kernel writes at most *fromlen bytes into from (callers pass its size).
    unsafe { libc::recvfrom(s, buf.as_mut_ptr() as *mut c_void, buf.len(), 0, from as *mut libc::sockaddr_storage as *mut libc::sockaddr, fromlen) }
}
// evutil_make_listen_socket_reuseable(sock)
pub(crate) fn sys_make_listen_socket_reuseable(sock: tr_socket_t) -> i32 {
    // SAFETY: takes only a descriptor; libevent has no other precondition.
    unsafe { evutil_make_listen_socket_reuseable(sock) }
}
// evutil_make_socket_nonblocking(sock)
pub(crate) fn sys_make_socket_nonblocking(sock: tr_socket_t) -> i32 {
    // SAFETY: takes only a descriptor; libevent has no other precondition.
    unsafe { evutil_make_socket_nonblocking(sock) }
}
// event_add(ev, nullptr) on the event an owner holds; a null event (event_new failed) is left alone instead of crashing libevent
pub(crate) fn sys_event_add(ev: &evhelpers::event_unique_ptr) -> i32 {
    let p = ev.get();
    if p.is_null() {
        return -1;
    }
    // SAFETY: p is the live event the owner holds (non-null, checked above); a null timeout means no timer.
    unsafe { event_add(p, std::ptr::null()) }
}
// tr_strerror(code) as a byte string
pub(crate) fn strerror_sv(code: i32) -> Vec<u8> {
    tr_strerror(code)
}
// tr_socket_address::from_sockaddr of a local sockaddr_storage
pub(crate) fn address_of_storage(from: &libc::sockaddr_storage) -> Option<tr_socket_address> {
    tr_socket_address::from_storage(from)
}
// RW-08: the sockaddr views and copies net.rs needs. libc::sockaddr_storage has private padding fields, so it cannot be
// built or viewed as a sockaddr_in/sockaddr_in6 without one pointer cast; these are the only such casts.
// a sockaddr_storage holding sin (its first size_of::<sockaddr_in>() bytes), the rest zero
pub(crate) fn storage_from_in(sin: &libc::sockaddr_in) -> libc::sockaddr_storage {
    let mut ss: libc::sockaddr_storage = CPlain::zeroed();
    // SAFETY: sockaddr_storage is larger than sockaddr_in and at least as aligned, and ss is a live local we own.
    unsafe { *(&mut ss as *mut libc::sockaddr_storage as *mut libc::sockaddr_in) = *sin };
    ss
}
// a sockaddr_storage holding sin6 (its first size_of::<sockaddr_in6>() bytes), the rest zero
pub(crate) fn storage_from_in6(sin6: &libc::sockaddr_in6) -> libc::sockaddr_storage {
    let mut ss: libc::sockaddr_storage = CPlain::zeroed();
    // SAFETY: sockaddr_storage is larger than sockaddr_in6 and at least as aligned, and ss is a live local we own.
    unsafe { *(&mut ss as *mut libc::sockaddr_storage as *mut libc::sockaddr_in6) = *sin6 };
    ss
}
// the typed view of a sockaddr_storage, chosen by its family
pub(crate) enum SockaddrRef<'a> {
    In(&'a libc::sockaddr_in),
    In6(&'a libc::sockaddr_in6),
    Other(libc::sa_family_t),
}
pub(crate) fn sockaddr_ref(ss: &libc::sockaddr_storage) -> SockaddrRef<'_> {
    match ss.ss_family as i32 {
        // SAFETY: sockaddr_storage is larger than sockaddr_in and at least as aligned, every bit pattern is a valid sockaddr_in, and the view borrows ss.
        libc::AF_INET => SockaddrRef::In(unsafe { &*(ss as *const libc::sockaddr_storage as *const libc::sockaddr_in) }),
        // SAFETY: sockaddr_storage is larger than sockaddr_in6 and at least as aligned, every bit pattern is a valid sockaddr_in6, and the view borrows ss.
        libc::AF_INET6 => SockaddrRef::In6(unsafe { &*(ss as *const libc::sockaddr_storage as *const libc::sockaddr_in6) }),
        _ => SockaddrRef::Other(ss.ss_family),
    }
}
// if_nametoindex(name)
pub(crate) fn sys_if_nametoindex(name: &std::ffi::CStr) -> u32 {
    // SAFETY: name is a live NUL-terminated string; if_nametoindex only reads it.
    unsafe { libc::if_nametoindex(name.as_ptr()) }
}
// C plain-data structs for which the all-zero bit pattern is a valid value (C++ `T x = {}`)
pub(crate) trait CPlain: Copy {
    fn zeroed() -> Self;
}
macro_rules! c_plain {
    ($($t:ty),*) => { $(impl CPlain for $t {
        fn zeroed() -> Self {
            // SAFETY: the type is plain C data (integers, byte arrays and nested plain structs) for which all-zero is a valid value.
            unsafe { std::mem::zeroed() }
        }
    })* };
}
c_plain!(i32, u32, libc::in_addr, libc::sockaddr_storage, libc::sockaddr_in, libc::sockaddr_in6, libc::ip_mreq, libc::ipv6_mreq);
c_plain!(tr_dht_sys::sockaddr_in, tr_dht_sys::sockaddr_in6, libc::addrinfo);
