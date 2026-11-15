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
use std::ffi::{c_char, c_short, c_void};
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
    // SAFETY: fd is the socket this function was given, and size is a live i32 for the duration of the call.
    if unsafe { libc::setsockopt(fd, libc::SOL_SOCKET, libc::SO_RCVBUF, &size as *const i32 as *const c_void, std::mem::size_of_val(&size) as libc::socklen_t) } < 0 {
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
    // SAFETY: fd is the socket this function was given, and size is a live i32 for the duration of the call.
    if unsafe { libc::setsockopt(fd, libc::SOL_SOCKET, libc::SO_SNDBUF, &size as *const i32 as *const c_void, std::mem::size_of_val(&size) as libc::socklen_t) } < 0 {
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
        // SAFETY: fd is the socket this function was given; rbuf and rbuf_len are live locals for the call.
        if unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_RCVBUF, &mut rbuf as *mut i32 as *mut c_void, &mut rbuf_len) } < 0 {
//|             rbuf = 0;
            rbuf = 0;
//|         }
        }
//|
//|         if (getsockopt(fd, SOL_SOCKET, SO_SNDBUF, reinterpret_cast<char*>(&sbuf), &sbuf_len) < 0)
//|         {
        // SAFETY: fd is the socket this function was given; sbuf and sbuf_len are live locals for the call.
        if unsafe { libc::getsockopt(fd, libc::SOL_SOCKET, libc::SO_SNDBUF, &mut sbuf as *mut i32 as *mut c_void, &mut sbuf_len) } < 0 {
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
    let from_sa: *mut libc::sockaddr = &mut from as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     auto* const session = static_cast<tr_session*>(vsession);
    let session: *mut tr_session = vsession as *mut tr_session;
//|     auto got_utp_packet = false;
    let mut got_utp_packet = false;
//|
//|     auto const from_str = [from_sa]
//|     {
    let from_str = || {
//|         return tr_socket_address::from_sockaddr(from_sa).value_or(tr_socket_address{}).display_name();
        // [deviation: net.024]
        // SAFETY: from_sa points at the local from storage, which is live during this call.
        return unsafe { tr_socket_address::from_sockaddr(from_sa) }.unwrap_or(tr_socket_address::new()).display_name__2();
//|     };
    };
//|
//|     for (;;)
//|     {
    loop {
//|         auto const n_read = recvfrom(s, reinterpret_cast<char*>(std::data(buf)), std::size(buf) - 1, 0, from_sa, &fromlen);
        // SAFETY: s is the socket libevent reported readable; buf, from and fromlen are live locals and buf.len() - 1 bytes fit in buf.
        let n_read = unsafe { libc::recvfrom(s, buf.as_mut_ptr() as *mut c_void, buf.len().wrapping_sub(1), 0, from_sa, &mut fromlen) };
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
                unsafe { (*session).dht_.as_mut().unwrap().handle_message(buf.as_ptr(), n_read as usize, from_sa, fromlen) };
//|             }
            }
//|         }
//|         else if (n_read >= 8 && buf[0] == 0 && buf[1] == 0 && buf[2] == 0 && buf[3] <= 3)
//|         {
        } else if n_read >= 8 && (buf[0] as i32) == 0 && (buf[1] as i32) == 0 && (buf[2] as i32) == 0 && (buf[3] as i32) <= 3 {
//|             if (!session->announcer_udp_->handle_message(std::data(buf), n_read, from_sa, fromlen))
//|             {
            // SAFETY: the outer &mut dyn to announcer_udp_ is live across handle_message, which may re-enter this session through a callback (Phase 4 Miri list, D-106(a)); announcer_udp_ is set for the life of the session, and buf holds n_read bytes.
            if !unsafe { (*session).announcer_udp_.as_mut().unwrap().handle_message(buf.as_ptr(), n_read as usize, from_sa, fromlen) } {
//|                 tr_logAddTrace(fmt::format("{} Couldn't parse UDP tracker packet.", from_str()));
                // [deviation: tr_udp.106]
                tr_logAddTrace!(bformat!("{} Couldn't parse UDP tracker packet.", B(&from_str())));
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
            if unsafe { tr_utp_packet(buf.as_ptr(), n_read as usize, from_sa as *const libc::sockaddr, fromlen, session) } {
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
                // SAFETY: buf holds n_read bytes that recvfrom has just written.
                let unexpected = unsafe { shim::slice_from_raw_parts(buf.as_ptr(), n_read as usize) };
                // [deviation: tr_udp.107]
                tr_logAddTrace!(bformat!("{} Unexpected UDP packet... len {} [{}]", B(&from_str()), n_read, B(&tr_base64_encode(unexpected))));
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
pub fn new(session: &mut tr_session, udp_port: tr_port) -> Self {
    let mut this = Self {
        udp_port_: udp_port,
        session_: session as *mut tr_session,
        udp4_socket_: TR_BAD_SOCKET,
        udp6_socket_: TR_BAD_SOCKET,
        udp4_event_: evhelpers::event_unique_ptr::new(std::ptr::null_mut()),
        udp6_event_: evhelpers::event_unique_ptr::new(std::ptr::null_mut()),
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
        // SAFETY: socket() takes no pointers; the descriptor is checked before use.
        let sock = unsafe { libc::socket(libc::PF_INET, libc::SOCK_DGRAM, 0) };
        if is_valid_socket(sock) {
//|         (void)evutil_make_listen_socket_reuseable(sock);
            // SAFETY: sock is the socket just created.
            let _ = unsafe { evutil_make_listen_socket_reuseable(sock) };
//|
//|         auto const addr = session_.bind_address(TR_AF_INET);
            // SAFETY: session_ is the live session that owns this object, as upstream requires.
            let addr = unsafe { (*this.session_).bind_address(TR_AF_INET) };
//|         auto const [ss, sslen] = tr_socket_address::to_sockaddr(addr, udp_port_);
            let (ss, sslen) = tr_socket_address::to_sockaddr(&addr, this.udp_port_);
//|
//|         if (evutil_make_socket_nonblocking(sock) != 0)
//|         {
            // SAFETY: sock is the socket just created.
            if unsafe { evutil_make_socket_nonblocking(sock) } != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't make IPv4 socket non-blocking {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                // SAFETY: tr_strerror returns a NUL-terminated static string.
                let error_str = unsafe { cstr_to_sv(tr_strerror(error_code)) };
                // [deviation: tr_udp.108]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't make IPv4 socket non-blocking {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_)) as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|
//|             tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|         }
//|         else if (bind(sock, reinterpret_cast<sockaddr const*>(&ss), sslen) != 0)
//|         {
            // SAFETY: sock is the socket just created; ss and sslen describe the address built above.
            } else if unsafe { libc::bind(sock, &ss as *const libc::sockaddr_storage as *const libc::sockaddr, sslen) } != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't bind IPv4 socket {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                // SAFETY: tr_strerror returns a NUL-terminated static string.
                let error_str = unsafe { cstr_to_sv(tr_strerror(error_code)) };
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
                // SAFETY: session_ is the live session that owns this object.
                unsafe { (*this.session_).setSocketDiffServ(sock, TR_AF_INET) };
//|             set_socket_buffers(sock, session_.allowsUTP());
                // SAFETY: session_ is the live session that owns this object.
                set_socket_buffers(sock, unsafe { (*this.session_).allowsUTP() });
//|             udp4_socket_ = sock;
                this.udp4_socket_ = sock;
//|             udp4_event_.reset(event_new(session_.event_base(), udp4_socket_, EV_READ | EV_PERSIST, event_callback, &session_));
                // SAFETY: the session and its event base outlive this socket; the callback receives the session pointer, as upstream passes &session_.
                this.udp4_event_.reset(unsafe { event_new((*this.session_).event_base(), this.udp4_socket_, (EV_READ | EV_PERSIST) as i16, Some(event_callback), this.session_ as *mut c_void) });
//|             event_add(udp4_event_.get(), nullptr);
                // SAFETY: udp4_event_ was just created and stays live until this object drops.
                unsafe { event_add(this.udp4_event_.get(), std::ptr::null()) };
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
        // SAFETY: socket() takes no pointers; the descriptor is checked before use.
        let sock = unsafe { libc::socket(libc::PF_INET6, libc::SOCK_DGRAM, 0) };
        if is_valid_socket(sock) {
//|         (void)evutil_make_listen_socket_reuseable(sock);
            // SAFETY: sock is the socket just created.
            let _ = unsafe { evutil_make_listen_socket_reuseable(sock) };
//|         (void)tr_make_listen_socket_ipv6only(sock);
            let _ = tr_make_listen_socket_ipv6only(sock);
//|
//|         auto const addr = session_.bind_address(TR_AF_INET6);
            // SAFETY: session_ is the live session that owns this object, as upstream requires.
            let addr = unsafe { (*this.session_).bind_address(TR_AF_INET6) };
//|         auto const [ss, sslen] = tr_socket_address::to_sockaddr(addr, udp_port_);
            let (ss, sslen) = tr_socket_address::to_sockaddr(&addr, this.udp_port_);
//|
//|         if (evutil_make_socket_nonblocking(sock) != 0)
//|         {
            // SAFETY: sock is the socket just created.
            if unsafe { evutil_make_socket_nonblocking(sock) } != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't make IPv6 socket non-blocking {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                // SAFETY: tr_strerror returns a NUL-terminated static string.
                let error_str = unsafe { cstr_to_sv(tr_strerror(error_code)) };
                // [deviation: tr_udp.111]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't make IPv6 socket non-blocking {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_)) as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display), ("error_code", &error_code as &dyn std::fmt::Display)]));
//|
//|             tr_net_close_socket(sock);
                tr_net_close_socket(sock);
//|         }
//|         else if (bind(sock, reinterpret_cast<sockaddr const*>(&ss), sslen) != 0)
//|         {
            // SAFETY: sock is the socket just created; ss and sslen describe the address built above.
            } else if unsafe { libc::bind(sock, &ss as *const libc::sockaddr_storage as *const libc::sockaddr, sslen) } != 0 {
//|             auto const error_code = errno;
                let error_code = shim::errno();
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't bind IPv6 socket {address}: {error} ({error_code})")),
//|                     fmt::arg("address", tr_socket_address::display_name(addr, udp_port_)),
//|                     fmt::arg("error", tr_strerror(error_code)),
//|                     fmt::arg("error_code", error_code)));
                // SAFETY: tr_strerror returns a NUL-terminated static string.
                let error_str = unsafe { cstr_to_sv(tr_strerror(error_code)) };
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
                // SAFETY: session_ is the live session that owns this object.
                unsafe { (*this.session_).setSocketDiffServ(sock, TR_AF_INET6) };
//|             set_socket_buffers(sock, session_.allowsUTP());
                // SAFETY: session_ is the live session that owns this object.
                set_socket_buffers(sock, unsafe { (*this.session_).allowsUTP() });
//|             udp6_socket_ = sock;
                this.udp6_socket_ = sock;
//|             udp6_event_.reset(event_new(session_.event_base(), udp6_socket_, EV_READ | EV_PERSIST, event_callback, &session_));
                // SAFETY: the session and its event base outlive this socket; the callback receives the session pointer, as upstream passes &session_.
                this.udp6_event_.reset(unsafe { event_new((*this.session_).event_base(), this.udp6_socket_, (EV_READ | EV_PERSIST) as i16, Some(event_callback), this.session_ as *mut c_void) });
//|             event_add(udp6_event_.get(), nullptr);
                // SAFETY: udp6_event_ was just created and stays live until this object drops.
                unsafe { event_add(this.udp6_event_.get(), std::ptr::null()) };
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
    self.udp6_event_.reset(std::ptr::null_mut());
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
    self.udp4_event_.reset(std::ptr::null_mut());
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
pub fn sendto(&self, buf: *const c_void, buflen: usize, to: *const libc::sockaddr, tolen: libc::socklen_t) {
//|     auto const addrport = tr_socket_address::from_sockaddr(to);
    // [deviation: net.024]
    // SAFETY: to is a valid sockaddr for this call, as the family checks below assume.
    let addrport = unsafe { tr_socket_address::from_sockaddr(to) };
//|     if (to->sa_family != AF_INET && to->sa_family != AF_INET6)
//|     {
    // SAFETY: to is a valid sockaddr for this call; its family field is always readable.
    if unsafe { (*to).sa_family as i32 } != libc::AF_INET
        // SAFETY: to is a valid sockaddr for this call; its family field is always readable.
        && unsafe { (*to).sa_family as i32 } != libc::AF_INET6
    {
//|         errno = EAFNOSUPPORT;
        shim::set_errno(libc::EAFNOSUPPORT);
//|     }
//|     else if (auto const sock = to->sa_family == AF_INET ? udp4_socket_ : udp6_socket_; !is_valid_socket(sock))
//|     {
    } else {
        // SAFETY: to is a valid sockaddr for this call; its family field is always readable.
        let sock = if unsafe { (*to).sa_family as i32 } == libc::AF_INET { self.udp4_socket_ } else { self.udp6_socket_ };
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
            // SAFETY: session_ is the live session that owns this object, and to is a valid sockaddr for this call.
            && unsafe {
                (*self.session_).source_address(tr_af_to_ip_protocol((*to).sa_family as i32))
            }
            .is_none()
        {
//|         // don't try to send if we don't have a route in this IP protocol
//|         return;
            return;
//|     }
//|     else if (::sendto(sock, static_cast<char const*>(buf), buflen, 0, to, tolen) != -1)
//|     {
        // SAFETY: sock is a valid descriptor for this family (checked above); buf, buflen, to and tolen describe the datagram.
        } else if unsafe { libc::sendto(sock, buf as *const c_char as *const c_void, buflen, 0, to, tolen) } != -1 {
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
    // SAFETY: tr_strerror returns a NUL-terminated static string.
    let error_str = unsafe { cstr_to_sv(tr_strerror(shim::errno())) };
    // [deviation: tr_udp.114]
    tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't send to {address}: {errno} ({error})"), &[("address", &B(&display_name) as &dyn std::fmt::Display), ("errno", &shim::errno() as &dyn std::fmt::Display), ("error", &B(error_str) as &dyn std::fmt::Display)]));
//| }
}
}
