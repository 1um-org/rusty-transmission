use crate::*;
//@ upstream: libtransmission/tr-utp.h
//| // This file Copyright © Juliusz Chroboczek.
//| // It may be used under the MIT (SPDX: MIT) license.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #include <sys/socket.h>
use libc;
use std::ffi::c_void;
//| #else
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| struct tr_session;
// [no-equivalent: forward declaration]
//|
//| void tr_utp_init(tr_session* session);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_utp_packet(unsigned char const* buf, size_t buflen, struct sockaddr const* from, socklen_t fromlen, tr_session* ss);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_utp_issue_deferred_acks(tr_session* ss);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_utp_close(tr_session* session);
// [no-equivalent: declaration; definition in source section]
//@ upstream: libtransmission/tr-utp.cc
//| // This file Copyright © Juliusz Chroboczek.
//| // It may be used under the MIT (SPDX: MIT) license.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::time::*;
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h> // fmt::ptr
// [no-equivalent: replaced library fmt]
//|
//| #include <libutp/utp.h>
use tr_libutp_sys::*;
//|
//| #include "libtransmission/crypto-utils.h" // tr_rand_int()
use crate::crypto_utils::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/peer-io.h"
use crate::peer_io::*;
//| #include "libtransmission/peer-socket.h"
use crate::peer_socket::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-utp.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h"
use crate::utils::*;
use crate::sys_net::{CPlain, address_of_storage};
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| #ifndef WITH_UTP
// [no-equivalent-block: inactive configuration (WITH_UTP)]
//|
//| void utp_close(UTPSocket* socket)
//| {
//|     tr_logAddTrace(fmt::format("utp_close({}) was called.", fmt::ptr(socket)));
//| }
//|
//| void utp_read_drained(UTPSocket* socket)
//| {
//|     tr_logAddTrace(fmt::format("utp_read_drained({}) was called.", fmt::ptr(socket)));
//| }
//|
//| ssize_t utp_write(UTPSocket* socket, void* buf, size_t count)
//| {
//|     tr_logAddTrace(fmt::format("utp_write({}, {}, {}) was called.", fmt::ptr(socket), fmt::ptr(socket), count));
//|     return -1;
//| }
//|
//| void tr_utpInit(tr_session* /*session*/)
//| {
//| }
//|
//| bool tr_utpPacket(
//|     unsigned char const* /*buf*/,
//|     size_t /*buflen*/,
//|     sockaddr const* /*from*/,
//|     socklen_t /*fromlen*/,
//|     tr_session* /*ss*/)
//| {
//|     return false;
//| }
//|
//| struct UTPSocket* utp_create_socket(struct_utp_context* /*ctx*/)
//| {
//|     return nullptr;
//| }
//|
//| int utp_connect(UTPSocket* /*socket*/, sockaddr const* /*to*/, socklen_t /*tolen*/)
//| {
//|     return -1;
//| }
//|
//| void tr_utpClose(tr_session* /*session*/)
//| {
//| }
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| /* Greg says 50ms works for them. */
//| auto constexpr UtpInterval = 50ms;
const UtpInterval: milliseconds = milliseconds(50);
//|
//| void utp_on_accept(tr_session* const session, UTPSocket* const utp_sock)
//| {
// [deviation: tr_utp.009]
// SAFETY: utp_sock is the live socket that libutp hands to its accept callback, and session is the live session that owns it; session is not borrowed across utp_close, because libutp can re-enter utp_callback with the same session.
unsafe fn utp_on_accept(session: *mut tr_session, utp_sock: *mut UTPSocket) {
//|     auto from_storage = sockaddr_storage{};
    let mut from_storage: libc::sockaddr_storage = CPlain::zeroed();
//|     auto* const from = reinterpret_cast<sockaddr*>(&from_storage);
    let from = &mut from_storage as *mut libc::sockaddr_storage as *mut libc::sockaddr;
//|     socklen_t fromlen = sizeof(from_storage);
    let mut fromlen: libc::socklen_t = std::mem::size_of_val(&from_storage) as libc::socklen_t;
//|
//|     if (!session->allowsUTP() || tr_peer_socket::limit_reached(session))
//|     {
    // [deviation: tr_utp.009]
    // SAFETY: session is live, per this fn's SAFETY contract above (the caller guarantees the pointers are live).
    if unsafe { !(*session).allowsUTP() || tr_peer_socket::limit_reached(&*session) } {
//|         utp_close(utp_sock);
        // SAFETY: utp_sock is live and closed once on this path, per this fn's SAFETY contract above (the caller guarantees the pointers are live).
        unsafe { utp_close(utp_sock) };
//|         return;
        return;
//|     }
    }
//|
//|     utp_getpeername(utp_sock, from, &fromlen);
    // [deviation: tr_utp.002]
    // [deviation: tr_utp.010] BUG-43b (DHT-UDP-B11): a failed utp_getpeername is reported and the socket closed, instead of the misleading "Unknown socket family"
    // SAFETY: utp_sock is live, per this fn's SAFETY contract above (the caller guarantees the pointers are live); from and fromlen point at live locals sized for a sockaddr_storage.
    if unsafe { utp_getpeername(utp_sock, from as *mut tr_libutp_sys::sockaddr, &mut fromlen) } != 0 {
        tr_logAddWarn!(__!(b"couldn't get peer name").to_vec());
        // SAFETY: utp_sock is live and closed once on this path, per this fn's SAFETY contract above (the caller guarantees the pointers are live).
        unsafe { utp_close(utp_sock) };
        return;
    }
//|
//|     if (auto addrport = tr_socket_address::from_sockaddr(reinterpret_cast<struct sockaddr*>(&from_storage)); addrport)
//|     {
    {
        // [deviation: net.024]
        let addrport = address_of_storage(&from_storage);
        if addrport.is_some() {
//|         session->addIncoming({ *addrport, utp_sock });
            // [deviation: tr_utp.009]
            // SAFETY: session is live, per this fn's SAFETY contract above (the caller guarantees the pointers are live).
            unsafe { tr_session::addIncoming(session, tr_peer_socket::new__3(&addrport.unwrap(), utp_sock)) };
//|     }
        }
//|     else
//|     {
        else {
//|         tr_logAddWarn(_("Unknown socket family"));
            // [deviation: tr_utp.003]
            tr_logAddWarn!(__!(b"Unknown socket family").to_vec());
//|         utp_close(utp_sock);
            // SAFETY: utp_sock is live and closed once on this path, per this fn's SAFETY contract above (the caller guarantees the pointers are live).
            unsafe { utp_close(utp_sock) };
//|     }
        }
    }
//| }
}
//|
//| void utp_send_to(
//|     tr_session const* const ss,
//|     uint8_t const* const buf,
//|     size_t const buflen,
//|     struct sockaddr const* const to,
//|     socklen_t const tolen)
//| {
// [deviation: tr_utp.012] BUG-43b (DHT-UDP-B4): slice and sockaddr_storage arguments, built by the caller from the libutp pointers
fn utp_send_to(ss: &tr_session, buf: &[u8], to: &libc::sockaddr_storage) {
//|     ss->udp_core_->sendto(buf, buflen, to, tolen);
    ss.udp_core_.as_ref().unwrap().sendto(buf, to);
//| }
}
//|
//| uint64 utp_callback(utp_callback_arguments* args)
//| {
// SAFETY: args is the live argument block that libutp passes to its callback for the duration of the call.
unsafe extern "C" fn utp_callback(args: *mut utp_callback_arguments) -> u64 {
//|     auto* const session = static_cast<tr_session*>(utp_context_get_userdata(args->context));
    // SAFETY: args is live, per this fn's SAFETY contract above; its context is the live libutp context.
    let session = unsafe { utp_context_get_userdata((*args).context) } as *mut tr_session;
//|
//|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
//|     TR_ASSERT(session->utp_context == args->context);
    // SAFETY: args is live per this fn's SAFETY contract above, and session is the live session stored as the context userdata.
    TR_ASSERT!(unsafe { (*session).utp_context == (*args).context });
//|
//|     switch (args->callback_type)
//|     {
    // [deviation: tr_utp.004]
    // SAFETY: args is live, per this fn's SAFETY contract above.
    match unsafe { (*args).callback_type } as u32 {
//| #ifdef TR_UTP_TRACE
// [no-equivalent-block: inactive configuration (TR_UTP_TRACE)]
//|     case UTP_LOG:
//|         tr_logAddTrace(fmt::format("[µTP] {}", reinterpret_cast<char const*>(args->buf)));
//|         break;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     case UTP_ON_ACCEPT:
        UTP_ON_ACCEPT => {
//|         utp_on_accept(session, args->socket);
            // [deviation: tr_utp.009]
            // SAFETY: args is live per this fn's SAFETY contract above; session is the live session and socket the live accepted socket from libutp.
            unsafe { utp_on_accept(session, (*args).socket) };
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|
//|     case UTP_SENDTO:
        UTP_SENDTO => {
//|         utp_send_to(session, args->buf, args->len, args->address, args->address_len);
            // [deviation: tr_utp.005]
            // [deviation: tr_utp.012] libutp gives a readable buffer of len bytes and an address of address_len bytes for this callback
            // SAFETY: args is live per this fn's SAFETY contract above; for UTP_SENDTO libutp gives a readable buf of len bytes and an address of address_len bytes; session is the live session.
            unsafe { utp_send_to(&*session, shim::slice_from_raw_parts((*args).buf, (*args).len), &crate::tr_udp::sockaddr_to_storage((*args).__bindgen_anon_1.address as *const libc::sockaddr, (*args).__bindgen_anon_2.address_len)) };
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|
//|     default:
        _ => {
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|     }
    }
//|
//|     return 0;
    return 0;
//| }
}
//|
//| void restart_timer(tr_session* session)
//| {
// [deviation: tr_utp.013] RW-19d: an `unsafe fn` over the raw session (upstream's `tr_session*`); allowsUTP is a shared temporary and the
// timer is reached by a field place, so no whole-session `&mut` is formed while allowsUTP waits for the session lock
// SAFETY: `session` is the live session and the caller is on the session thread (the uTP timer and tr_utp_init), as upstream.
unsafe fn restart_timer(session: *mut tr_session) {
//|     auto interval = std::chrono::milliseconds{};
    let mut interval: milliseconds = milliseconds(0);
//|     auto const random_percent = tr_rand_int(1000U) / 1000.0;
    let random_percent = tr_rand_int(1000u32) as f64 / 1000.0;
//|
//|     if (session->allowsUTP())
//|     {
    // [deviation: tr_utp.013] BUG-106 R1: the session lock is taken first, by the raw session (a registry lookup, no
    // reference), and allowsUTP's shared temporary is formed under it (allowsUTP re-takes it: recursive, session.605)
    // SAFETY: session is live (function note); the guard is taken before the shared temporary and ends with this block
    if unsafe {
        let _l = tr_session::unique_lock(session);
        (*session).allowsUTP()
    } {
//|         static auto constexpr MinInterval = UtpInterval * 0.5;
        // [gap: chrono duration<double>; the scaled intervals are held as f64 milliseconds]
        const MinInterval: f64 = UtpInterval.0 as f64 * 0.5;
//|         static auto constexpr MaxInterval = UtpInterval * 1.5;
        const MaxInterval: f64 = UtpInterval.0 as f64 * 1.5;
//|         auto const target = MinInterval + random_percent * (MaxInterval - MinInterval);
        let target = MinInterval + random_percent * (MaxInterval - MinInterval);
//|         interval = std::chrono::duration_cast<std::chrono::milliseconds>(target);
        interval = milliseconds(target as i64);
//|     }
    }
//|     else
//|     {
    else {
//|         // If somebody has disabled µTP, then we still want to run
//|         // utp_check_timeouts, in order to let closed sockets finish
//|         // gracefully and so on.  However, since we're not particularly
//|         // interested in that happening in a timely manner, we might as
//|         // well use a large timeout.
//|         static auto constexpr MinInterval = 2s;
        // [gap: chrono duration<double>; the scaled intervals are held as f64 milliseconds]
        const MinInterval: f64 = 2000.0;
//|         static auto constexpr MaxInterval = 3s;
        const MaxInterval: f64 = 3000.0;
//|         auto const target = MinInterval + random_percent * (MaxInterval - MinInterval);
        let target = MinInterval + random_percent * (MaxInterval - MinInterval);
//|         interval = std::chrono::duration_cast<std::chrono::milliseconds>(target);
        interval = milliseconds(target as i64);
//|     }
    }
//|
//|     session->utp_timer->start_single_shot(interval);
    // SAFETY: session is live and the caller is on the session thread (function note); only the utp_timer field is borrowed.
    unsafe { (*session).utp_timer.as_mut().unwrap().start_single_shot(interval) };
//| }
}
//|
//| void timer_callback(void* vsession)
//| {
// [deviation: tr_utp.011] BUG-43b (DHT-UDP-B4): the C-style void* path is gone; the timer closure passes the typed session pointer, and the function has a safety contract
// SAFETY: session is the live session that registered this timer.
unsafe fn timer_callback(session: *mut tr_session) {
//|     auto* session = static_cast<tr_session*>(vsession);
//|
//|     utp_check_timeouts(session->utp_context);
    // SAFETY: its utp_context is live until tr_utp_close.
    unsafe { utp_check_timeouts((*session).utp_context) };
//|     restart_timer(session);
    // SAFETY: session is the live session, per this fn's SAFETY contract above, on the session thread; no `&mut tr_session` is formed (RW-19d).
    unsafe { restart_timer(session) };
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_utp_init(tr_session* session)
//| {
// SAFETY: session is the live session that calls tr_utp_init, and it stays live while its utp_context exists.
pub unsafe fn tr_utp_init(session: *mut tr_session) {
//|     if (session->utp_context != nullptr)
//|     {
    // SAFETY: session is live, per this fn's SAFETY contract above (the caller guarantees the pointers are live).
    if unsafe { !(*session).utp_context.is_null() } {
//|         return;
        return;
//|     }
    }
//|
//|     auto* const ctx = utp_init(2);
    // SAFETY: utp_init takes no pointers; the caller's contract of this unsafe fn is that session is live.
    let ctx = unsafe { utp_init(2) };
//|
//|     if (ctx == nullptr)
//|     {
    if ctx.is_null() {
//|         return;
        return;
//|     }
    }
//|
//|     utp_context_set_userdata(ctx, session);
    // SAFETY: ctx was just returned non-null by utp_init; session is live, per this fn's SAFETY contract above.
    unsafe { utp_context_set_userdata(ctx, session as *mut c_void) };
//|     utp_set_callback(ctx, UTP_ON_ACCEPT, &utp_callback);
    // [deviation: tr_utp.006]
    // SAFETY: ctx is the live context just returned by utp_init.
    unsafe { utp_set_callback(ctx, UTP_ON_ACCEPT as i32, Some(utp_callback)) };
//|     utp_set_callback(ctx, UTP_SENDTO, &utp_callback);
    // [deviation: tr_utp.006]
    // SAFETY: ctx is the live context just returned by utp_init.
    unsafe { utp_set_callback(ctx, UTP_SENDTO as i32, Some(utp_callback)) };
//|     tr_peerIo::utp_init(ctx);
    // SAFETY: ctx is the live context just returned by utp_init.
    unsafe { tr_peerIo::utp_init(ctx) };
//|
//| #ifdef TR_UTP_TRACE
// [no-equivalent-block: inactive configuration (TR_UTP_TRACE)]
//|     utp_set_callback(ctx, UTP_LOG, &utp_callback);
//|     utp_context_set_option(ctx, UTP_LOG_NORMAL, 1);
//|     utp_context_set_option(ctx, UTP_LOG_MTU, 1);
//|     utp_context_set_option(ctx, UTP_LOG_DEBUG, 1);
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     session->utp_context = ctx;
    // SAFETY: session is live, per this fn's SAFETY contract above.
    unsafe { (*session).utp_context = ctx };
//|     session->utp_timer = session->timerMaker().create(timer_callback, session);
    // [deviation: timer.002] BUG-95: the timer closure must be Send; the session pointer travels as a SessionPtr (a bare address)
    let session_sp = crate::session::SessionPtr::new(session);
    // SAFETY: session is live, per this fn's SAFETY contract above.
    let timer = unsafe { (*session).timerMaker() }.create__2(Box::new(move || {
        // SAFETY: the session outlives its timer (the timer is dropped before the session is freed), so the pointer is valid when the closure runs; tr_utp_init runs on the session thread (initImpl) and the timer fires there
        unsafe { timer_callback(session_sp.get()) }
    }));
    // SAFETY: session is live, per this fn's SAFETY contract above.
    unsafe { (*session).utp_timer = timer };
//|     restart_timer(session);
    // SAFETY: session is live, per this fn's SAFETY contract above, on the session thread; no `&mut tr_session` is formed (RW-19d).
    unsafe { restart_timer(session) };
//| }
}
//|
//| bool tr_utp_packet(unsigned char const* buf, size_t buflen, struct sockaddr const* from, socklen_t fromlen, tr_session* ss)
//| {
// [deviation: tr_utp.008]
// SAFETY: buf and from are valid for buflen and fromlen bytes, and ss is the live session whose utp_context libutp owns; ss is not borrowed across the call, because libutp re-enters utp_callback with the same session.
pub unsafe fn tr_utp_packet(buf: *const u8, buflen: usize, from: *const libc::sockaddr, fromlen: libc::socklen_t, ss: *mut tr_session) -> bool {
//|     auto const ret = utp_process_udp(ss->utp_context, buf, buflen, from, fromlen);
    // [deviation: tr_utp.007]
    // [deviation: tr_utp.008]
    // SAFETY: ss, buf and from are valid, per this fn's SAFETY contract above.
    let ret = unsafe { utp_process_udp((*ss).utp_context, buf, buflen, from as *const tr_libutp_sys::sockaddr, fromlen) };
//|
//|     return ret != 0;
    return ret != 0;
//| }
}
//|
//| void tr_utp_issue_deferred_acks(tr_session* ss)
//| {
// [deviation: tr_utp.008]
// SAFETY: ss is the live session whose utp_context was created by tr_utp_init; ss is not borrowed across the call, because libutp re-enters utp_callback.
pub unsafe fn tr_utp_issue_deferred_acks(ss: *mut tr_session) {
//|     utp_issue_deferred_acks(ss->utp_context);
    // [deviation: tr_utp.008]
    // SAFETY: ss is live and its utp_context was created by tr_utp_init, per this fn's SAFETY contract above.
    unsafe { utp_issue_deferred_acks((*ss).utp_context) };
//| }
}
//|
//| void tr_utp_close(tr_session* session)
//| {
// [deviation: tr_utp.008]
// SAFETY: session is the live session; it is not borrowed across utp_destroy, which may re-enter utp_callback.
pub unsafe fn tr_utp_close(session: *mut tr_session) {
//|     session->utp_timer.reset();
    // [deviation: tr_utp.008]
    // SAFETY: session is live, per this fn's SAFETY contract above.
    unsafe { (*session).utp_timer = None };
//|
//|     if (session->utp_context != nullptr)
//|     {
    // SAFETY: session is live, per this fn's SAFETY contract above.
    if unsafe { !(*session).utp_context.is_null() } {
//|         utp_destroy(session->utp_context);
        // SAFETY: utp_context is the live context created by tr_utp_init, destroyed once here.
        unsafe { utp_destroy((*session).utp_context) };
//|         session->utp_context = nullptr;
        // [deviation: tr_utp.008]
        // SAFETY: session is live, per this fn's SAFETY contract above.
        unsafe { (*session).utp_context = std::ptr::null_mut() };
//|     }
    }
//| }
}
//|
//| #endif /* #ifndef WITH_UTP ... else */
// [no-equivalent: preprocessor directive]
