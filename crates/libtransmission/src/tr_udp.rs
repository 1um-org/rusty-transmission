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
// [no-equivalent: RW-31f S4b: no name of event2/event.h is used any more; the socket watch is timer_ev::FdWatch]
use crate::timer_ev::FdWatch;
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
use crate::sys_net::*;

// [deviation: tr_udp.200]
// Safe wrappers for the libc and libevent calls this file makes (P6 U13): every call site below used to carry its own unsafe block and
// pointer casts; each wrapper holds the single unsafe call for its function and takes references or slices instead of pointers.
// sendto(sock, buf, buf.len(), 0, to, tolen)
fn sys_sendto(sock: tr_socket_t, buf: &[u8], to: *const libc::sockaddr, tolen: libc::socklen_t) -> isize {
    // SAFETY: buf is a live slice and sendto only reads buf.len() bytes from it; to is never dereferenced by Rust, the kernel reads at most tolen bytes from it and fails with EFAULT or EINVAL for an address it cannot use.
    unsafe { libc::sendto(sock, buf.as_ptr() as *const c_void, buf.len(), 0, to, tolen) }
}
// RW-31b: the watch of a UDP socket on the session's event base; on_readable gets the session pointer, as upstream's event_callback gets &session_
// RW-31f S4b (RS-12): the closure calls on_readable(session, fd) directly; no extern "C" callback, no void* user data, no event type.
fn watch_udp_socket(session: *mut tr_session, sock: tr_socket_t) -> Option<FdWatch> {
    let session_addr = session as usize;
    // RW-31f S4c (design r4 sec. 2.7): the session's base by the session loop registry; null on a miss (no watch)
    let base = crate::session_thread::SessionLoops::event_base(session_addr);
    // SAFETY: the session and its event base outlive the watch: it is dropped before the socket is closed, in Drop and in event_add_or_close, and before the session is freed. The closure runs on the loop thread of that base while the watch exists, so on_readable gets the live session its contract requires.
    FdWatch::new(base, sock, Box::new(move |fd| unsafe { on_readable(session_addr as *mut tr_session, fd) }))
}
// [deviation: tr_udp.116] BUG-43b (DHT-UDP-B9): event_add failure (or a null event_new result) closes the socket so callers see "no socket" instead of a socket nobody polls
fn event_add_or_close(ev: &mut Option<FdWatch>, sock: &mut tr_socket_t, protocol: &str) {
    if ev.is_some() {
        return;
    }
    tr_logAddWarn!(bformat!("Couldn't watch the UDP {} socket for reads; closing it", protocol));
    *ev = None;
    tr_net_close_socket(*sock);
    *sock = TR_BAD_SOCKET;
}
// [deviation: tr_udp.117] BUG-43b (DHT-UDP-B8): the sendto warning text from the errno captured right after the failing call
fn sendto_failed_message(display_name: &[u8], err: i32) -> Vec<u8> {
    let error_str: &[u8] = &strerror_sv(err);
    shim::fmt_runtime(__!(b"Couldn't send to {address}: {errno} ({error})"), &[("address", &B(display_name)), ("errno", &err), ("error", &B(error_str))])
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
    let mut ss: libc::sockaddr_storage = CPlain::zeroed();
    let n = (tolen as usize).min(std::mem::size_of::<libc::sockaddr_storage>());
    // SAFETY: the caller guarantees `to` is readable for tolen bytes; n <= tolen and n fits in ss, and the two do not overlap.
    unsafe { std::ptr::copy_nonoverlapping(to as *const u8, &mut ss as *mut libc::sockaddr_storage as *mut u8, n) };
    ss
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
// RW-31f S4b (RS-12): the protocol test on the first bytes of a datagram (upstream: the if / else if chain of
// event_callback below) as one slice match, so on_readable can `match` on the kind. Dht: the first byte is 'd'.
// Tracker: at least 8 bytes and a 32-bit big-endian "action" between 0 and 3. Anything else: Other (the uTP branch).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UdpPacketKind {
    Dht,
    Tracker,
    Other,
}
fn udp_packet_kind(packet: &[u8]) -> UdpPacketKind {
    match packet {
        [b'd', ..] => UdpPacketKind::Dht,
        [0, 0, 0, 0..=3, _, _, _, _, ..] => UdpPacketKind::Tracker,
        _ => UdpPacketKind::Other,
    }
}
// RW-31f S4b: the packet kinds of upstream's if / else if chain (tr-udp.cc:116-139), boundary by boundary.
#[cfg(test)]
mod rw31f_s4b_tests {
    use super::*;

    #[test]
    fn rw31f_s4b_udp_packet_kind_matches_upstreams_if_chain() {
        use UdpPacketKind::*;
        // 'd' first: DHT, whatever the length
        assert_eq!(udp_packet_kind(b"d"), Dht);
        assert_eq!(udp_packet_kind(b"d1:ad2:id20:"), Dht);
        // tracker: n_read >= 8 and a 32-bit action 0..=3
        for action in 0u8..=3 {
            assert_eq!(udp_packet_kind(&[0, 0, 0, action, 9, 9, 9, 9]), Tracker, "action {}", action);
            assert_eq!(udp_packet_kind(&[0, 0, 0, action, 9, 9, 9, 9, 1, 2, 3]), Tracker, "action {} long", action);
        }
        // action 4, a high action byte, or fewer than 8 bytes: not a tracker packet
        assert_eq!(udp_packet_kind(&[0, 0, 0, 4, 9, 9, 9, 9]), Other);
        assert_eq!(udp_packet_kind(&[0, 0, 1, 0, 9, 9, 9, 9]), Other);
        assert_eq!(udp_packet_kind(&[0, 1, 0, 0, 9, 9, 9, 9]), Other);
        assert_eq!(udp_packet_kind(&[1, 0, 0, 0, 9, 9, 9, 9]), Other);
        assert_eq!(udp_packet_kind(&[0, 0, 0, 0, 9, 9, 9]), Other);
        // uTP headers (type 0..4 in the high nibble, version 1) and an empty read
        assert_eq!(udp_packet_kind(&[0x41, 0, 0, 0, 0, 0, 0, 0]), Other);
        assert_eq!(udp_packet_kind(&[0x01, 0, 0, 0, 0, 0, 0, 0]), Other);
        assert_eq!(udp_packet_kind(b""), Other);
    }

    // The watch of watch_udp_socket reaches on_readable: a datagram queued on the session's IPv4 UDP socket while the
    // session thread is held is read (drained) once the thread runs its loop again. Mutation M3 (a closure that does not
    // call on_readable) leaves it queued and fails the last assert.
    #[test]
    fn rw31f_s4b_session_udp_watch_drains_the_socket() {
        use crate::quark::*;
        use crate::transmission::*;
        use crate::variant::*;
        use std::time::{Duration, Instant};
        // HK-43: tr_sessionInit writes the process-global log level and queue flag; hold the BUG-69 lock for the whole
        // body (BUG-78 pattern) and restore the level at the end, so a log-state test never sees this init. The restore is
        // a scope guard (HK-43, 2026-11-22): it runs also on a panic, and before `_g` drops (declared after it).
        let _g = crate::shim::gtest::global_state_lock();
        struct OnDrop<F: FnMut()>(F);
        impl<F: FnMut()> Drop for OnDrop<F> {
            fn drop(&mut self) {
                (self.0)();
            }
        }
        let saved = crate::log::tr_logGetLevel();
        let _restore = OnDrop(move || crate::log::tr_logSetLevel(saved));
        crate::utils::tr_lib_init();
        let dir = std::env::temp_dir().join(format!("rw31f-s4b-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.to_str().unwrap().to_string();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let mut settings = tr_sessionGetDefaultSettings();
        {
            let map = settings.get_if::<tr_variant__Map>().unwrap();
            map.insert_or_assign(TR_KEY_port_forwarding_enabled, false);
            map.insert_or_assign(TR_KEY_dht_enabled, false);
            map.insert_or_assign(TR_KEY_lpd_enabled, false);
            map.insert_or_assign(TR_KEY_rpc_enabled, false);
            map.insert_or_assign(TR_KEY_message_level, TR_LOG_ERROR.0 as i64);
            map.insert_or_assign(TR_KEY_peer_port_random_on_start, false);
            map.insert_or_assign(TR_KEY_peer_port, port as i64);
            map.insert_or_assign(TR_KEY_download_dir, dir.as_bytes());
            map.insert_or_assign(TR_KEY_incomplete_dir, dir.as_bytes());
        }
        let session = tr_sessionInit(dir.as_bytes(), false, &settings);
        // SAFETY: session is live until tr_sessionClose below; udp_core_ and its socket are set by init and not changed later.
        let sock = unsafe { (*session).udp_core_.as_ref().unwrap().udp4_socket_ };
        assert!(is_valid_socket(sock));
        let queued = move || {
            let mut b = [0u8; 1];
            // SAFETY: b is a live one-byte buffer; MSG_PEEK leaves the datagram queued and MSG_DONTWAIT never blocks.
            unsafe { libc::recv(sock, b.as_mut_ptr() as *mut c_void, 1, libc::MSG_PEEK | libc::MSG_DONTWAIT) >= 0 }
        };
        let (held_tx, held_rx) = std::sync::mpsc::channel::<()>();
        let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
        // SAFETY: session is live; the closure only uses its own channels.
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    held_tx.send(()).unwrap();
                    go_rx.recv().unwrap();
                },
                (),
            )
        };
        held_rx.recv().unwrap();
        // DHT is off, so on_readable reads this 'd' datagram and drops it.
        let tx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        tx.send_to(b"d1:ad2:id20:abcdefghij0123456789e1:q4:ping1:t2:aa1:y1:qe", ("127.0.0.1", port)).unwrap();
        let until = |want: bool| {
            let end = Instant::now() + Duration::from_secs(5);
            while queued() != want && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(10));
            }
            queued() == want
        };
        assert!(until(true), "the datagram never reached the session's UDP socket");
        go_tx.send(()).unwrap();
        let drained = until(false);
        // SAFETY: session came from tr_sessionInit above and is closed once.
        unsafe { tr_sessionClose(session, 5) };
        let _ = std::fs::remove_dir_all(&dir);
        assert!(drained, "the session loop never read the UDP socket (watch_udp_socket -> on_readable)");
    }
}
//| void event_callback(evutil_socket_t s, [[maybe_unused]] short type, void* vsession)
//| {
// RW-31f S4b (RS-12): upstream's libevent callback is a plain Rust fn called by the FdWatch closure of
// watch_udp_socket: the session comes typed as the first parameter (no void* user data) and there is no event type
// argument (the watch only reports reads). The two upstream asserts follow the parameters.
// SAFETY: (contract) session is the live session that owns the watched socket s, and the call is on the session's loop
// thread; watch_udp_socket's closure is the only caller and its watch is dropped before the session is freed.
unsafe fn on_readable(session: *mut tr_session, s: tr_socket_t) {
//|     TR_ASSERT(vsession != nullptr);
    TR_ASSERT!(!session.is_null());
//|     TR_ASSERT(type == EV_READ);
    // [no-equivalent: on_readable has no event type parameter; the FdWatch only reports reads]
//|
//|     auto buf = std::array<unsigned char, 8192>{};
    let mut buf: [u8; 8192] = [0; 8192];
//|     auto from = sockaddr_storage{};
    let mut from: libc::sockaddr_storage = CPlain::zeroed();
//|     auto fromlen = socklen_t{ sizeof(from) };
    let mut fromlen: libc::socklen_t = std::mem::size_of_val(&from) as libc::socklen_t;
//|     auto* const from_sa = reinterpret_cast<sockaddr*>(&from);
    // [deviation: tr_udp.201]
    // from_sa is derived from the storage on each use (a pointer kept across the &mut borrows recvfrom takes would be invalidated).
    let from_sa = |from: &mut libc::sockaddr_storage| -> *mut libc::sockaddr { from as *mut libc::sockaddr_storage as *mut libc::sockaddr };
//|     auto* const session = static_cast<tr_session*>(vsession);
    // [no-equivalent: session is on_readable's typed parameter]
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
        // RW-31f S4b (RS-12): the if / else if chain is a match on udp_packet_kind (same tests, same order); the uTP
        // branch is the Other arm with upstream's condition kept as its inner if.
        match udp_packet_kind(&buf[..n_read as usize]) {
//|         if (buf[0] == 'd')
//|         {
            UdpPacketKind::Dht => {
//|             if (session->dht_)
//|             {
                // SAFETY: session is the live session this callback serves (on_readable's contract). The outer &mut dyn to dht_ is live across handle_message, which may re-enter this session through a callback (Phase 4 Miri list, D-106(a)).
                if let Some(dht) = unsafe { (*session).dht_.as_mut() } {
//|                 buf[n_read] = '\0'; // libdht requires zero-terminated messages
                    buf[n_read as usize] = 0;
//|                 session->dht_->handle_message(std::data(buf), n_read, from_sa, fromlen);
                    // buf holds n_read bytes followed by its NUL terminator.
                    dht.handle_message(&buf[..=(n_read as usize)], &from, fromlen);
//|             }
                }
//|         }
            }
//|         else if (n_read >= 8 && buf[0] == 0 && buf[1] == 0 && buf[2] == 0 && buf[3] <= 3)
//|         {
            UdpPacketKind::Tracker => {
//|             if (!session->announcer_udp_->handle_message(std::data(buf), n_read, from_sa, fromlen))
//|             {
                // SAFETY: the outer &mut dyn to announcer_udp_ is live across handle_message, which may re-enter this session through a callback (Phase 4 Miri list, D-106(a)); announcer_udp_ is set for the life of the session.
                if !unsafe { (*session).announcer_udp_.as_mut().unwrap().handle_message(&buf[..(n_read as usize)], &from, fromlen) } {
//|                 tr_logAddTrace(fmt::format("{} Couldn't parse UDP tracker packet.", from_str()));
                    // [deviation: tr_udp.106]
                    tr_logAddTrace!(bformat!("{} Couldn't parse UDP tracker packet.", B(&from_str(&from))));
//|             }
                }
//|         }
            }
//|         else if (session->allowsUTP() && session->utp_context != nullptr)
//|         {
            UdpPacketKind::Other => {
                // SAFETY: session is the live session this callback serves.
                if unsafe { (*session).allowsUTP() && !(*session).utp_context.is_null() } {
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
            }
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
    // SAFETY: session_ is the live session that owns this object and outlives it, as upstream requires; the &tr_session is a temporary borrow for one call. Every reader runs on the session thread with no session `&mut` above it and only reads (RW-19c wave 2 trace, docs/audit/batches/A106/RW-19c-wave2-design.md sec. 4).
    unsafe { &*self.session_ }
}
// INVARIANT: session is the live session creating udp_core_; stored in that session's udp_core_ field.
pub fn new(session: *mut tr_session, udp_port: tr_port) -> Self {
    let mut this = Self {
        udp_port_: udp_port,
        session_: session,
        udp4_socket_: TR_BAD_SOCKET,
        udp6_socket_: TR_BAD_SOCKET,
        udp4_event_: None,
        udp6_event_: None,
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
    if !this.session().has_ip_protocol(TR_AF_INET) {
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
                let error_str: &[u8] = &strerror_sv(error_code);
                // [deviation: tr_udp.108]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't make IPv4 socket non-blocking {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_))), ("error", &B(error_str)), ("error_code", &error_code)]));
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
                let error_str: &[u8] = &strerror_sv(error_code);
                // [deviation: tr_udp.109]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't bind IPv4 socket {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_))), ("error", &B(error_str)), ("error_code", &error_code)]));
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
                // RW-31b: the socket is watched through the mio bridge of the session's event base (FdWatch), not a libevent event of its own; its closure calls on_readable with the session pointer, as upstream passes &session_ to event_callback (RW-31f S4b).
                this.udp4_event_ = watch_udp_socket(this.session_, this.udp4_socket_);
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
    if !this.session().has_ip_protocol(TR_AF_INET6) {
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
                let error_str: &[u8] = &strerror_sv(error_code);
                // [deviation: tr_udp.111]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't make IPv6 socket non-blocking {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_))), ("error", &B(error_str)), ("error_code", &error_code)]));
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
                let error_str: &[u8] = &strerror_sv(error_code);
                // [deviation: tr_udp.112]
                tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't bind IPv6 socket {address}: {error} ({error_code})"), &[("address", &B(&tr_socket_address::display_name(&addr, this.udp_port_))), ("error", &B(error_str)), ("error_code", &error_code)]));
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
                // RW-31b: the socket is watched through the mio bridge of the session's event base (FdWatch), not a libevent event of its own; its closure calls on_readable with the session pointer, as upstream passes &session_ to event_callback (RW-31f S4b).
                this.udp6_event_ = watch_udp_socket(this.session_, this.udp6_socket_);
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
    self.udp6_event_ = None;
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
    self.udp4_event_ = None;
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
        let mut ev: Option<FdWatch> = None;
        event_add_or_close(&mut ev, &mut sock, "IPv4");
        assert_eq!(sock, TR_BAD_SOCKET);
        assert!(ev.is_none());
    }

    // [BUG-43b] DHT-UDP-B8: the warning shows the errno it was given (EAFNOSUPPORT for a non-IP sockaddr)
    #[test]
    fn bug43b_sendto_failed_message_names_the_given_errno() {
        let msg = sendto_failed_message(b"unix:/x", libc::EAFNOSUPPORT);
        let text = String::from_utf8_lossy(&msg).to_string();
        assert!(text.contains(&format!("{}", libc::EAFNOSUPPORT)), "{}", text);
        assert!(text.contains("unix:/x"), "{}", text);
        assert!(text.contains(&String::from_utf8_lossy(&strerror_sv(libc::EAFNOSUPPORT)).to_string()), "{}", text);
    }
}
