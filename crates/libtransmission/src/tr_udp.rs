use crate::*;
//@ upstream: libtransmission/tr-udp.cc
//| // This file Copyright © Juliusz Chroboczek.
//| // It may be used under the MIT (SPDX: MIT) license.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <netinet/in.h> // IPV6_V6ONLY, IPPROTO_IPV6
use libc;
use std::ffi::{c_short, c_void};
//| #include <sys/socket.h> // setsockopt, SOL_SOCKET, bind
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
use tr_libevent_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::fmt::*;
use crate::shim::strings::*;
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/session.h"
use crate::session::*;
use crate::shim::sys::*;
use crate::utils_ev::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-utp.h"
use crate::tr_utp::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
use crate::crypto_utils::*;

// [deviation: tr_udp.200]
// Safe wrappers for the libc and libevent calls this file makes (P6 U13): every call site below used to carry its own unsafe block and
// pointer casts; each wrapper holds the single unsafe call for its function and takes references or slices instead of pointers.
// socket(domain, SOCK_DGRAM, 0)
fn sys_socket(domain: i32) -> tr_socket_t {
    // SAFETY: socket() takes only integer arguments and has no pointer preconditions.
    unsafe { libc::socket(domain, libc::SOCK_DGRAM, 0) }
}
// setsockopt with an int option value
fn sys_setsockopt(fd: tr_socket_t, level: i32, name: i32, value: &i32) -> i32 {
    // SAFETY: value is a live reference to an i32, so it is valid for the size_of::<i32>() bytes passed; setsockopt only reads them.
    unsafe { libc::setsockopt(fd, level, name, value as *const i32 as *const c_void, std::mem::size_of::<i32>() as libc::socklen_t) }
}
// getsockopt of an int option
fn sys_getsockopt_int(fd: tr_socket_t, level: i32, name: i32, value: &mut i32, len: &mut libc::socklen_t) -> i32 {
    // SAFETY: value and len are live exclusive references; getsockopt writes at most *len bytes into value, and callers pass the size of an i32.
    unsafe { libc::getsockopt(fd, level, name, value as *mut i32 as *mut c_void, len) }
}
// bind(sock, ss, sslen)
fn sys_bind(sock: tr_socket_t, ss: &libc::sockaddr_storage, sslen: libc::socklen_t) -> i32 {
    // [deviation: tr_udp.115] BUG-43b (DHT-UDP-B4): a caller length larger than the storage is clamped to it
    let sslen = sslen.min(std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t);
    // SAFETY: ss is a live sockaddr_storage, large enough for any sockaddr; bind only reads the first sslen bytes of it, and the kernel rejects a length that does not match the family.
    unsafe { libc::bind(sock, ss as *const libc::sockaddr_storage as *const libc::sockaddr, sslen) }
}
// recvfrom(s, buf, buf.len(), 0, from, fromlen)
fn sys_recvfrom(s: tr_socket_t, buf: &mut [u8], from: &mut libc::sockaddr_storage, fromlen: &mut libc::socklen_t) -> isize {
    // [deviation: tr_udp.115] BUG-43b (DHT-UDP-B4): a caller length larger than the storage is clamped to it, so the kernel never writes past `from`
    *fromlen = (*fromlen).min(std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t);
    // SAFETY: buf is a live slice and recvfrom writes at most buf.len() bytes into it; from and fromlen are live exclusive references and the kernel writes at most *fromlen bytes into from (callers pass its size).
    unsafe { libc::recvfrom(s, buf.as_mut_ptr() as *mut c_void, buf.len(), 0, from as *mut libc::sockaddr_storage as *mut libc::sockaddr, fromlen) }
}
// sendto(sock, buf, buf.len(), 0, to, tolen)
fn sys_sendto(sock: tr_socket_t, buf: &[u8], to: *const libc::sockaddr, tolen: libc::socklen_t) -> isize {
    // SAFETY: buf is a live slice and sendto only reads buf.len() bytes from it; to is never dereferenced by Rust, the kernel reads at most tolen bytes from it and fails with EFAULT or EINVAL for an address it cannot use.
    unsafe { libc::sendto(sock, buf.as_ptr() as *const c_void, buf.len(), 0, to, tolen) }
}
// evutil_make_listen_socket_reuseable(sock)
fn sys_make_listen_socket_reuseable(sock: tr_socket_t) -> i32 {
    // SAFETY: takes only a descriptor; libevent has no other precondition.
    unsafe { evutil_make_listen_socket_reuseable(sock) }
}
// evutil_make_socket_nonblocking(sock)
fn sys_make_socket_nonblocking(sock: tr_socket_t) -> i32 {
    // SAFETY: takes only a descriptor; libevent has no other precondition.
    unsafe { evutil_make_socket_nonblocking(sock) }
}
// event_add(ev, nullptr) on the event an owner holds; a null event (event_new failed) is left alone instead of crashing libevent
fn sys_event_add(ev: &evhelpers::event_unique_ptr) -> i32 {
    let p = ev.get();
    if p.is_null() {
        return -1;
    }
    // SAFETY: p is the live event the owner holds (non-null, checked above); a null timeout means no timer.
    unsafe { event_add(p, std::ptr::null()) }
}
// [deviation: tr_udp.116] BUG-43b (DHT-UDP-B9): event_add failure (or a null event_new result) closes the socket so callers see "no socket" instead of a socket nobody polls
fn event_add_or_close(ev: &mut evhelpers::event_unique_ptr, sock: &mut tr_socket_t, protocol: &str) {
    if sys_event_add(ev) == 0 {
        return;
    }
    tr_logAddWarn!(bformat!("Couldn't watch the UDP {} socket for reads; closing it", protocol));
    ev.clear();
    tr_net_close_socket(*sock);
    *sock = TR_BAD_SOCKET;
}
// [deviation: tr_udp.117] BUG-43b (DHT-UDP-B8): the sendto warning text from the errno captured right after the failing call
fn sendto_failed_message(display_name: &[u8], err: i32) -> Vec<u8> {
    let error_str = strerror_sv(err);
    shim::fmt_runtime(__!(b"Couldn't send to {address}: {errno} ({error})"), &[("address", &B(display_name) as &dyn std::fmt::Display), ("errno", &err as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display)])
}
// tr_strerror(code) as a byte string
fn strerror_sv(code: i32) -> &'static [u8] {
    // SAFETY: tr_strerror returns a NUL-terminated static string.
    unsafe { cstr_to_sv(tr_strerror(code)) }
}
// [deviation: tr_udp.203] the sockaddr length the kernel needs for a family (the whole storage for an unknown one)
fn sockaddr_len_of_family(family: i32) -> libc::socklen_t {
    (match family {
        libc::AF_INET => std::mem::size_of::<libc::sockaddr_in>(),
        libc::AF_INET6 => std::mem::size_of::<libc::sockaddr_in6>(),
        _ => std::mem::size_of::<libc::sockaddr_storage>(),
    }) as libc::socklen_t
}
// [deviation: tr_udp.203] copies a raw sockaddr of tolen bytes (clamped to the storage size) into a zeroed sockaddr_storage
// SAFETY: `to` must be valid for reads of `tolen` bytes.
pub unsafe fn sockaddr_to_storage(to: *const libc::sockaddr, tolen: libc::socklen_t) -> libc::sockaddr_storage {
    // SAFETY: sockaddr_storage is plain old data; all-zero bytes are a valid value.
    let mut ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
    let n = (tolen as usize).min(std::mem::size_of::<libc::sockaddr_storage>());
    // SAFETY: the caller guarantees `to` is readable for tolen bytes; n <= tolen and n fits in ss, and the two do not overlap.
    unsafe { std::ptr::copy_nonoverlapping(to as *const u8, &mut ss as *mut libc::sockaddr_storage as *mut u8, n) };
    ss
}
// tr_socket_address::from_sockaddr of a local sockaddr_storage
fn address_of_storage(from: &libc::sockaddr_storage) -> Option<tr_socket_address> {
    // SAFETY: from is a live sockaddr_storage, which is valid storage for any sockaddr family.
    unsafe { tr_socket_address::from_sockaddr(from as *const libc::sockaddr_storage as *const libc::sockaddr) }
}
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| // Since we use a single UDP socket in order to implement multiple
//| // µTP sockets, try to set up huge buffers.
//| void set_socket_buffers(tr_socket_t fd, bool large)
//| {
fn set_socket_buffers(fd: tr_socket_t, large: bool) {
//|     static auto constexpr RecvBufferSize = 4 * 1024 * 1024;
    const RecvBufferSize: i32 = 4 * 1024 * 1024;
//|     static auto constexpr SendBufferSize = 1 * 1024 * 1024;
    const SendBufferSize: i32 = 1 * 1024 * 1024;
//|     static auto constexpr SmallBufferSize = 32 * 1024;
    const SmallBufferSize: i32 = 32 * 1024;
//|
//|     int rbuf = 0;
    let mut rbuf: i32 = 0;
//|     int sbuf = 0;
    let mut sbuf: i32 = 0;
//|     socklen_t rbuf_len = sizeof(rbuf);
    let mut rbuf_len: libc::socklen_t = std::mem::size_of_val(&rbuf) as libc::socklen_t;
//|     socklen_t sbuf_len = sizeof(sbuf);
    let mut sbuf_len: libc::socklen_t = std::mem::size_of_val(&sbuf) as libc::socklen_t;
//|
//|     int size = large ? RecvBufferSize : SmallBufferSize;
    let mut size: i32 = if large { RecvBufferSize } else { SmallBufferSize };
//|     if (setsockopt(fd, SOL_SOCKET, SO_RCVBUF, reinterpret_cast<char const*>(&size), sizeof(size)) < 0)
//|     {
    if sys_setsockopt(fd, libc::SOL_SOCKET, libc::SO_RCVBUF, &size) < 0 {
//|         tr_logAddDebug(fmt::format("Couldn't set receive buffer: {}", tr_net_strerror(sockerrno)));
        // [deviation: tr_udp.100]
        tr_logAddDebug!(bformat!("Couldn't set receive buffer: {}", B(&tr_net_strerror(sockerrno!()))));
//|     }
    }
//|
//|     size = large ? SendBufferSize : SmallBufferSize;
    size = if large { SendBufferSize } else { SmallBufferSize };
//|     if (setsockopt(fd, SOL_SOCKET, SO_SNDBUF, reinterpret_cast<char const*>(&size), sizeof(size)) < 0)
//|     {
    if sys_setsockopt(fd, libc::SOL_SOCKET, libc::SO_SNDBUF, &size) < 0 {
//|         tr_logAddDebug(fmt::format("Couldn't set send buffer: {}", tr_net_strerror(sockerrno)));
        // [deviation: tr_udp.101]
        tr_logAddDebug!(bformat!("Couldn't set send buffer: {}", B(&tr_net_strerror(sockerrno!()))));
//|     }
    }
//|
//|     if (large)
//|     {
    if large {
//|         if (getsockopt(fd, SOL_SOCKET, SO_RCVBUF, reinterpret_cast<char*>(&rbuf), &rbuf_len) < 0)
//|         {
        if sys_getsockopt_int(fd, libc::SOL_SOCKET, libc::SO_RCVBUF, &mut rbuf, &mut rbuf_len) < 0 {
//|             rbuf = 0;
            rbuf = 0;
//|         }
        }
//|
//|         if (getsockopt(fd, SOL_SOCKET, SO_SNDBUF, reinterpret_cast<char*>(&sbuf), &sbuf_len) < 0)
//|         {
        if sys_getsockopt_int(fd, libc::SOL_SOCKET, libc::SO_SNDBUF, &mut sbuf, &mut sbuf_len) < 0 {
//|             sbuf = 0;
            sbuf = 0;
//|         }
        }
//|
//|         if (rbuf < RecvBufferSize)
//|         {
        if rbuf < RecvBufferSize {
//|             tr_logAddDebug(fmt::format("Couldn't set receive buffer: requested {}, got {}", RecvBufferSize, rbuf));
            // [deviation: tr_udp.102]
            tr_logAddDebug!(bformat!("Couldn't set receive buffer: requested {}, got {}", RecvBufferSize, rbuf));
//| #ifdef __linux__
// [no-equivalent: preprocessor directive]
//|             tr_logAddDebug(fmt::format("Please add the line 'net.core.rmem_max = {}' to /etc/sysctl.conf", RecvBufferSize));
            // [deviation: tr_udp.103]
            tr_logAddDebug!(bformat!("Please add the line 'net.core.rmem_max = {}' to /etc/sysctl.conf", RecvBufferSize));
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
        }
//|
//|         if (sbuf < SendBufferSize)
//|         {
        if sbuf < SendBufferSize {
//|             tr_logAddDebug(fmt::format("Couldn't set send buffer: requested {}, got {}", SendBufferSize, sbuf));
            // [deviation: tr_udp.104]
            tr_logAddDebug!(bformat!("Couldn't set send buffer: requested {}, got {}", SendBufferSize, sbuf));
//| #ifdef __linux__
// [no-equivalent: preprocessor directive]
//|             tr_logAddDebug(fmt::format("Please add the line 'net.core.wmem_max = {}' to /etc/sysctl.conf", SendBufferSize));
            // [deviation: tr_udp.105]
            tr_logAddDebug!(bformat!("Please add the line 'net.core.wmem_max = {}' to /etc/sysctl.conf", SendBufferSize));
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
        }
//|     }
    }
//| }
}
//|
//| void event_callback(evutil_socket_t s, [[maybe_unused]] short type, void* vsession)
//| {
// SAFETY: libevent calls this with the session pointer that tr_udp_core passed to event_new(); the pointer is live while the event is.
unsafe extern "C" fn event_callback(s: evutil_socket_t, r#type: c_short, vsession: *mut c_void) {
//|     TR_ASSERT(vsession != nullptr);
    TR_ASSERT!(!vsession.is_null());
//|     TR_ASSERT(type == EV_READ);
    TR_ASSERT!((r#type as i32 as u32) == EV_READ);
//|
//|     auto buf = std::array<unsigned char, 8192>{};
    let mut buf: [u8; 8192] = [0; 8192];
//|     auto from = sockaddr_storage{};
    // SAFETY: an all-zero sockaddr_storage is a valid value, as the C++ value-initialisation gives.
    let mut from: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto fromlen = socklen_t{ sizeof(from) };
    let mut fromlen: libc::socklen_t = std::mem::size_of_val(&from) as libc::socklen_t;
//|     auto* const from_sa = reinterpret_cast<sockaddr*>(&from);
    // [deviation: tr_udp.201]
    // from_sa is derived from the storage on each use (a pointer kept across the &mut borrows recvfrom takes would be invalidated).
    let from_sa = |from: &mut libc::sockaddr_storage| -> *mut libc::sockaddr { from as *mut libc::sockaddr_storage as *mut libc::sockaddr };
//|     auto* const session = static_cast<tr_session*>(vsession);
    let session: *mut tr_session = vsession as *mut tr_session;
//|     auto got_utp_packet = false;
    let mut got_utp_packet = false;
//|
//|     auto const from_str = [from_sa]
//|     {
    let from_str = |from: &libc::sockaddr_storage| {
//|         return tr_socket_address::from_sockaddr(from_sa).value_or(tr_socket_address{}).display_name();
        // [deviation: net.024]
        return address_of_storage(from).unwrap_or(tr_socket_address::new()).display_name__2();
//|     };
    };
//|
//|     for (;;)
//|     {
    loop {
//|         auto const n_read = recvfrom(s, reinterpret_cast<char*>(std::data(buf)), std::size(buf) - 1, 0, from_sa, &fromlen);
        let recv_len = buf.len().wrapping_sub(1);
        let n_read = sys_recvfrom(s, &mut buf[..recv_len], &mut from, &mut fromlen);
//|         if (n_read <= 0)
//|         {
        if n_read <= 0 {
//|             if (got_utp_packet)
//|             {
            if got_utp_packet {
//|                 // To reduce protocol overhead, we wait until we've read all UDP packets
//|                 // we can, then send one ACK for each µTP socket that received packet(s).
//|                 tr_utp_issue_deferred_acks(session);
                // SAFETY: session is the live session that owns the µTP context this callback serves.
                unsafe { tr_utp_issue_deferred_acks(session) };
//|             }
            }
//|             return;
            return;
//|         }
        }
//|
//|         // Since most packets we receive here are µTP, make quick inline
//|         // checks for the other protocols. The logic is as follows:
//|         // - all DHT packets start with 'd' (100)
//|         // - all UDP tracker packets start with a 32-bit (!) "action", which
//|         //   is between 0 and 3
//|         // - the above cannot be µTP packets, since these start with a 4-bit
//|         //   "type" between 0 and 4, followed by a 4-bit version number (1)
//|         if (buf[0] == 'd')
//|         {
        if (buf[0] as i32) == (b'd' as i32) {
//|             if (session->dht_)
//|             {
            // SAFETY: session is the live session this callback serves.
            if unsafe { (*session).dht_.is_some() } {
//|                 buf[n_read] = '\0'; // libdht requires zero-terminated messages
                buf[n_read as usize] = 0;
//|                 session->dht_->handle_message(std::data(buf), n_read, from_sa, fromlen);
                // SAFETY: the outer &mut dyn to dht_ is live across handle_message, which may re-enter this session through a callback (Phase 4 Miri list, D-106(a)); dht_ is set (checked above) and buf holds n_read bytes followed by its NUL terminator.
                unsafe { (*session).dht_.as_mut().unwrap().handle_message(&buf[..=(n_read as usize)], &from, fromlen) };
//|             }
            }
//|         }
//|         else if (n_read >= 8 && buf[0] == 0 && buf[1] == 0 && buf[2] == 0 && buf[3] <= 3)
//|         {
        } else if n_read >= 8 && (buf[0] as i32) == 0 && (buf[1] as i32) == 0 && (buf[2] as i32) == 0 && (buf[3] as i32) <= 3 {
//|             if (!session->announcer_udp_->handle_message(std::data(buf), n_read, from_sa, fromlen))
//|             {
            // SAFETY: the outer &mut dyn to announcer_udp_ is live across handle_message, which may re-enter this session through a callback (Phase 4 Miri list, D-106(a)); announcer_udp_ is set for the life of the session, and buf holds n_read bytes.
            if !unsafe { (*session).announcer_udp_.as_mut().unwrap().handle_message(buf.as_ptr(), n_read as usize, from_sa(&mut from), fromlen) } {
//|                 tr_logAddTrace(fmt::format("{} Couldn't parse UDP tracker packet.", from_str()));
                // [deviation: tr_udp.106]
                tr_logAddTrace!(bformat!("{} Couldn't parse UDP tracker packet.", B(&from_str(&from))));
//|             }
            }
//|         }
//|         else if (session->allowsUTP() && session->utp_context != nullptr)
//|         {
        // SAFETY: session is the live session this callback serves.
        } else if unsafe { (*session).allowsUTP() && !(*session).utp_context.is_null() } {
//|             if (tr_utp_packet(std::data(buf), n_read, from_sa, fromlen, session))
//|             {
            // SAFETY: session is live, and buf holds n_read bytes that recvfrom has just written.
            if unsafe { tr_utp_packet(buf.as_ptr(), n_read as usize, from_sa(&mut from) as *const libc::sockaddr, fromlen, session) } {
//|                 got_utp_packet = true;
                got_utp_packet = true;
//|             }
//|             else
//|             {
            } else {
//|                 tr_logAddTrace(
//|                     fmt::format(
//|                         "{} Unexpected UDP packet... len {} [{}]",
//|                         from_str(),
//|                         n_read,
//|                         tr_base64_encode({ reinterpret_cast<char const*>(std::data(buf)), static_cast<size_t>(n_read) })));
                let unexpected = &buf[..n_read as usize];
                // [deviation: tr_udp.107]
                tr_logAddTrace!(bformat!("{} Unexpected UDP packet... len {} [{}]", B(&from_str(&from)), n_read, B(&tr_base64_encode(unexpected))));
//|             }
            }
//|         }
        }
//|     }
    }
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // BEP-32 explains why we need to bind to one IPv6 address
//|
//| tr_session::tr_udp_core::tr_udp_core(tr_session& session, tr_port udp_port)
//|     : udp_port_{ udp_port }
//|     , session_{ session }
//| {
impl tr_session__tr_udp_core {
// [deviation: tr_udp.200]
// The session this object belongs to (upstream's session_ reference); the one place the raw session_ pointer is read for shared access.
fn session(&self) -> &tr_session {
    // SAFETY: session_ is the live session that owns this object and outlives it, as upstream requires; the &tr_session is a temporary borrow for one call.
    unsafe { &*self.session_ }
}
pub fn new(session: &mut tr_session, udp_port: tr_port) -> Self {
    let mut this = Self {
        udp_port_: udp_port,
        session_: session as *mut tr_session,
        udp4_socket_: TR_BAD_SOCKET,
        udp6_socket_: TR_BAD_SOCKET,
        udp4_event_: evhelpers::event_unique_ptr::default(),
        udp6_event_: evhelpers::event_unique_ptr::default(),
    };
//|     if (std::empty(udp_port_))
//|     {
    if this.udp_port_.empty() {
//|         return;
        return this;
//|     }
    }
//|
//|     if (!session.has_ip_protocol(TR_AF_INET))
//|     {
    if !session.has_ip_protocol(TR_AF_INET) {
//|         // no IPv4; do nothing
//|     }
//|     else if (auto sock = socket(PF_INET, SOCK_DGRAM, 0); is_valid_socket(sock))
//|     {
    } else {
        let sock = sys_socket(libc::PF_INET);
        if is_valid_socket(sock) {
//|         (void)evutil_make_listen_socket_reuseable(sock);
            let _ = sys_make_listen_socket_reuseable(sock);
//|
//|         auto const addr = session_.bind_address(TR_AF_INET);
            let addr = this.session().bind_address(TR_AF_INET);
//|         auto const [ss, sslen] = tr_socket_address::to_sockaddr(addr, udp_port_);
            let (ss, sslen) = tr_socket_address::to_sockaddr(&addr, this.udp_port_);
//|
//|         if (evutil_make_socket_nonblocking(sock) != 0)
//|         {
            if sys_make_socket_nonblocking(sock) != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't make IPv4 socket non-blocking {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                let error_str = strerror_sv(error_code);
                // [deviation: tr_udp.108]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't make IPv4 socket non-blocking {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_)) as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|
//|             tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|         }
//|         else if (bind(sock, reinterpret_cast<sockaddr const*>(&ss), sslen) != 0)
//|         {
            } else if sys_bind(sock, &ss, sslen) != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't bind IPv4 socket {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                let error_str = strerror_sv(error_code);
                // [deviation: tr_udp.109]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't bind IPv4 socket {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_)) as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|
//|             tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddInfo(fmt::format("Bound UDP IPv4 address {:s}", tr_socket_address::display_name(addr, udp_port_)));
                // [deviation: tr_udp.110]
                tr_logAddInfo!(bformat!("Bound UDP IPv4 address {}", B(&tr_socket_address::display_name(&addr, this.udp_port_))));
//|             session_.setSocketDiffServ(sock, TR_AF_INET);
                this.session().setSocketDiffServ(sock, TR_AF_INET);
//|             set_socket_buffers(sock, session_.allowsUTP());
                set_socket_buffers(sock, this.session().allowsUTP());
//|             udp4_socket_ = sock;
                this.udp4_socket_ = sock;
//|             udp4_event_.reset(event_new(session_.event_base(), udp4_socket_, EV_READ | EV_PERSIST, event_callback, &session_));
                // SAFETY: the session and its event base outlive this socket; the callback receives the session pointer, as upstream passes &session_. The fresh event is owned by nothing else, so the handle may take it over (EvOwned contract).
                unsafe { this.udp4_event_.reset(event_new((*this.session_).event_base(), this.udp4_socket_, (EV_READ | EV_PERSIST) as i16, Some(event_callback), this.session_ as *mut c_void)) };
//|             event_add(udp4_event_.get(), nullptr);
                event_add_or_close(&mut this.udp4_event_, &mut this.udp4_socket_, "IPv4");
//|         }
            }
//|     }
        }
    }
//|
//|     if (!session.has_ip_protocol(TR_AF_INET6))
//|     {
    if !session.has_ip_protocol(TR_AF_INET6) {
//|         // no IPv6; do nothing
//|     }
//|     else if (auto sock = socket(PF_INET6, SOCK_DGRAM, 0); is_valid_socket(sock))
//|     {
    } else {
        let sock = sys_socket(libc::PF_INET6);
        if is_valid_socket(sock) {
//|         (void)evutil_make_listen_socket_reuseable(sock);
            let _ = sys_make_listen_socket_reuseable(sock);
//|         (void)tr_make_listen_socket_ipv6only(sock);
            let _ = tr_make_listen_socket_ipv6only(sock);
//|
//|         auto const addr = session_.bind_address(TR_AF_INET6);
            let addr = this.session().bind_address(TR_AF_INET6);
//|         auto const [ss, sslen] = tr_socket_address::to_sockaddr(addr, udp_port_);
            let (ss, sslen) = tr_socket_address::to_sockaddr(&addr, this.udp_port_);
//|
//|         if (evutil_make_socket_nonblocking(sock) != 0)
//|         {
            if sys_make_socket_nonblocking(sock) != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't make IPv6 socket non-blocking {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                let error_str = strerror_sv(error_code);
                // [deviation: tr_udp.111]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't make IPv6 socket non-blocking {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_)) as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|
//|             tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|         }
//|         else if (bind(sock, reinterpret_cast<sockaddr const*>(&ss), sslen) != 0)
//|         {
            } else if sys_bind(sock, &ss, sslen) != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't bind IPv6 socket {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                let error_str = strerror_sv(error_code);
                // [deviation: tr_udp.112]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't bind IPv6 socket {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_)) as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|
//|             tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|         }
//|         else
//|         {
            } else {
//|             tr_logAddInfo(fmt::format("Bound UDP IPv6 address {:s}", tr_socket_address::display_name(addr, udp_port_)));
                // [deviation: tr_udp.113]
                tr_logAddInfo!(bformat!("Bound UDP IPv6 address {}", B(&tr_socket_address::display_name(&addr, this.udp_port_))));
//|             session_.setSocketDiffServ(sock, TR_AF_INET6);
                this.session().setSocketDiffServ(sock, TR_AF_INET6);
//|             set_socket_buffers(sock, session_.allowsUTP());
                set_socket_buffers(sock, this.session().allowsUTP());
//|             udp6_socket_ = sock;
                this.udp6_socket_ = sock;
//|             udp6_event_.reset(event_new(session_.event_base(), udp6_socket_, EV_READ | EV_PERSIST, event_callback, &session_));
                // SAFETY: the session and its event base outlive this socket; the callback receives the session pointer, as upstream passes &session_. The fresh event is owned by nothing else, so the handle may take it over (EvOwned contract).
                unsafe { this.udp6_event_.reset(event_new((*this.session_).event_base(), this.udp6_socket_, (EV_READ | EV_PERSIST) as i16, Some(event_callback), this.session_ as *mut c_void)) };
//|             event_add(udp6_event_.get(), nullptr);
                event_add_or_close(&mut this.udp6_event_, &mut this.udp6_socket_, "IPv6");
//|         }
            }
//|     }
        }
    }
//|
//|     if (!is_valid_socket(udp4_socket_) && !is_valid_socket(udp6_socket_))
//|     {
    if !is_valid_socket(this.udp4_socket_) && !is_valid_socket(this.udp6_socket_) {
//|         tr_logAddError(_("Couldn't create any UDP sockets."));
        tr_logAddError!(__!(b"Couldn't create any UDP sockets.").to_vec());
//|     }
    }
    this
//| }
}
}
//|
//| tr_session::tr_udp_core::~tr_udp_core()
//| {
// [gap: drop order]
impl Drop for tr_session__tr_udp_core {
fn drop(&mut self) {
//|     udp6_event_.reset();
    self.udp6_event_.clear();
//|
//|     if (is_valid_socket(udp6_socket_))
//|     {
    if is_valid_socket(self.udp6_socket_) {
//|         tr_net_close_socket(udp6_socket_);
        tr_net_close_socket(self.udp6_socket_);
//|         udp6_socket_ = TR_BAD_SOCKET;
        self.udp6_socket_ = TR_BAD_SOCKET;
//|     }
    }
//|
//|     udp4_event_.reset();
    self.udp4_event_.clear();
//|
//|     if (is_valid_socket(udp4_socket_))
//|     {
    if is_valid_socket(self.udp4_socket_) {
//|         tr_net_close_socket(udp4_socket_);
        tr_net_close_socket(self.udp4_socket_);
//|         udp4_socket_ = TR_BAD_SOCKET;
        self.udp4_socket_ = TR_BAD_SOCKET;
//|     }
    }
//| }
}
}
//|
//| void tr_session::tr_udp_core::sendto(void const* buf, size_t buflen, struct sockaddr const* to, socklen_t const tolen) const
//| {
impl tr_session__tr_udp_core {
// [deviation: tr_udp.203] BUG-43b (DHT-UDP-B4): safe signature, a byte slice and a sockaddr_storage; the sockaddr length is derived from the family
pub fn sendto(&self, buf: &[u8], to_storage: &libc::sockaddr_storage) {
    let tolen = sockaddr_len_of_family(to_storage.ss_family as i32);
    let to = to_storage as *const libc::sockaddr_storage as *const libc::sockaddr;
    // [deviation: tr_udp.117] errno of the failure, captured right after the failing call
    let mut err = 0;
//|     auto const addrport = tr_socket_address::from_sockaddr(to);
    // [deviation: net.024] [deviation: tr_udp.203]
    let addrport = address_of_storage(to_storage);
//|     if (to->sa_family != AF_INET && to->sa_family != AF_INET6)
//|     {
    // [deviation: tr_udp.202]
    // [deviation: tr_udp.203]
    let sa_family = to_storage.ss_family as i32;
    if sa_family != libc::AF_INET
        && sa_family != libc::AF_INET6
    {
//|         errno = EAFNOSUPPORT;
        shim::set_errno(libc::EAFNOSUPPORT);
        err = shim::errno();
//|     }
//|     else if (auto const sock = to->sa_family == AF_INET ? udp4_socket_ : udp6_socket_; !is_valid_socket(sock))
//|     {
    } else {
        let sock = if sa_family == libc::AF_INET { self.udp4_socket_ } else { self.udp6_socket_ };
        if !is_valid_socket(sock) {
//|         // don't warn on bad sockets; the system may not support IPv6
//|         return;
            return;
//|     }
//|     else if (
//|         addrport && !addrport->address().is_ipv4_loopback() && !addrport->address().is_ipv6_loopback() &&
//|         !session_.source_address(tr_af_to_ip_protocol(to->sa_family)))
//|     {
        } else if addrport.is_some()
            && !addrport.as_ref().unwrap().address().is_ipv4_loopback()
            && !addrport.as_ref().unwrap().address().is_ipv6_loopback()
            && self.session().source_address(tr_af_to_ip_protocol(sa_family)).is_none()
        {
//|         // don't try to send if we don't have a route in this IP protocol
//|         return;
            return;
//|     }
//|     else if (::sendto(sock, static_cast<char const*>(buf), buflen, 0, to, tolen) != -1)
//|     {
        } else if {
            // [deviation: tr_udp.203] buf is a slice now
            let sent = sys_sendto(sock, buf, to, tolen);
            if sent == -1 {
                err = shim::errno();
            }
            sent != -1
        } {
//|         return;
            return;
//|     }
        }
    }
//|
//|     auto display_name = std::string{};
    let mut display_name: Vec<u8> = Vec::new();
//|     if (addrport)
//|     {
    if addrport.is_some() {
//|         display_name = addrport->display_name();
        display_name = addrport.as_ref().unwrap().display_name__2();
//|     }
    }
//|
//|     tr_logAddWarn(
//|         fmt::format(
//|             "Couldn't send to {address}: {errno} ({error})",
//|             fmt::arg("address", display_name),
//|             fmt::arg("errno", errno),
//|             fmt::arg("error", tr_strerror(errno))));
    // [deviation: tr_udp.114]
    tr_logAddWarn!(sendto_failed_message(&display_name, err));
//| }
}
}

// Tests for the P6 U13 refactor: the safe wrappers around the libc calls.
#[cfg(test)]
mod p6_u13_tests {
    use super::*;
    use std::net::UdpSocket;
    use std::os::fd::AsRawFd;

    #[test]
    fn sys_sendto_delivers_a_datagram_to_the_given_sockaddr_bytes() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let to: libc::sockaddr_in = libc::sockaddr_in { sin_family: libc::AF_INET as libc::sa_family_t, sin_port: rx.local_addr().unwrap().port().to_be(), sin_addr: libc::in_addr { s_addr: u32::from_ne_bytes([127, 0, 0, 1]) }, sin_zero: [0; 8] };
        let sock = sys_socket(libc::PF_INET);
        assert!(is_valid_socket(sock));
        let n = std::mem::size_of_val(&to) as libc::socklen_t;
        assert_eq!(sys_sendto(sock, b"hello udp", &to as *const libc::sockaddr_in as *const libc::sockaddr, n), 9);
        let mut buf = [0u8; 32];
        let (got, _) = rx.recv_from(&mut buf).unwrap();
        assert_eq!(&buf[..got], b"hello udp");
        tr_net_close_socket(sock);
    }

    #[test]
    fn sys_recvfrom_fills_the_buffer_and_the_source_address() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        tx.send_to(b"xyz", rx.local_addr().unwrap()).unwrap();
        let mut buf = [0u8; 16];
        let (mut from, _) = tr_socket_address::to_sockaddr(&tr_address::any(TR_AF_INET), tr_port::from_host(0));
        let mut len = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
        let n = sys_recvfrom(rx.as_raw_fd(), &mut buf[..15], &mut from, &mut len);
        assert_eq!(n, 3);
        assert_eq!(&buf[..3], b"xyz");
        assert_eq!(address_of_storage(&from).unwrap().port().host(), tx.local_addr().unwrap().port());
    }

    #[test]
    fn socket_options_and_bind_wrappers_work_and_buffers_read_back() {
        let sock = sys_socket(libc::PF_INET);
        assert!(is_valid_socket(sock));
        assert_eq!(sys_make_listen_socket_reuseable(sock), 0);
        assert_eq!(sys_make_socket_nonblocking(sock), 0);
        let (ss, sslen) = tr_socket_address::to_sockaddr(&tr_address::any(TR_AF_INET), tr_port::from_host(0));
        assert_eq!(sys_bind(sock, &ss, sslen), 0);
        set_socket_buffers(sock, false);
        let mut got: i32 = 0;
        let mut len = std::mem::size_of::<i32>() as libc::socklen_t;
        assert_eq!(sys_getsockopt_int(sock, libc::SOL_SOCKET, libc::SO_RCVBUF, &mut got, &mut len), 0);
        assert!(got > 0);
        let mut bad: i32 = 0;
        assert_eq!(sys_getsockopt_int(sock, 12345, libc::SO_RCVBUF, &mut bad, &mut len), -1);
        tr_net_close_socket(sock);
    }

    #[test]
    fn sys_event_add_ignores_a_null_event_and_strerror_sv_names_the_errno() {
        assert_eq!(sys_event_add(&evhelpers::event_unique_ptr::default()), -1);
        assert_eq!(strerror_sv(libc::ENOENT), b"No such file or directory");
    }

    // [BUG-43b] DHT-UDP-B4: an oversized caller length is clamped to the storage size before the kernel sees it
    #[test]
    fn bug43b_sys_recvfrom_clamps_an_oversized_fromlen() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_nonblocking(true).unwrap();
        let mut buf = [0u8; 16];
        let mut from: libc::sockaddr_storage = tr_socket_address::to_sockaddr(&tr_address::any(TR_AF_INET), tr_port::from_host(0)).0;
        let mut len: libc::socklen_t = 4096;
        // nothing was sent: recvfrom fails with EAGAIN and leaves *fromlen as the wrapper passed it
        assert_eq!(sys_recvfrom(rx.as_raw_fd(), &mut buf, &mut from, &mut len), -1);
        assert!(len as usize <= std::mem::size_of::<libc::sockaddr_storage>(), "fromlen {} exceeds the storage", len);
    }

    #[test]
    fn bug43b_sys_bind_clamps_an_oversized_sslen() {
        let sock = sys_socket(libc::PF_INET);
        assert!(is_valid_socket(sock));
        let (ss, _) = tr_socket_address::to_sockaddr(&tr_address::any(TR_AF_INET), tr_port::from_host(0));
        assert_eq!(sys_bind(sock, &ss, 4096), 0);
        tr_net_close_socket(sock);
    }

    // [BUG-43b] DHT-UDP-B9: a failed event_add (here a null event) resets the socket
    #[test]
    fn bug43b_event_add_failure_closes_and_resets_the_socket() {
        let mut sock = sys_socket(libc::PF_INET);
        assert!(is_valid_socket(sock));
        let mut ev = evhelpers::event_unique_ptr::default();
        event_add_or_close(&mut ev, &mut sock, "IPv4");
        assert_eq!(sock, TR_BAD_SOCKET);
        assert!(ev.get().is_null());
    }

    // [BUG-43b] DHT-UDP-B8: the warning shows the errno it was given (EAFNOSUPPORT for a non-IP sockaddr)
    #[test]
    fn bug43b_sendto_failed_message_names_the_given_errno() {
        let msg = sendto_failed_message(b"unix:/x", libc::EAFNOSUPPORT);
        let text = String::from_utf8_lossy(&msg).to_string();
        assert!(text.contains(&format!("{}", libc::EAFNOSUPPORT)), "{}", text);
        assert!(text.contains("unix:/x"), "{}", text);
        assert!(text.contains(&String::from_utf8_lossy(strerror_sv(libc::EAFNOSUPPORT)).to_string()), "{}", text);
    }
}
