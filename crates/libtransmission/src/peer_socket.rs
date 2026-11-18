use crate::*;
//@ upstream: libtransmission/peer-socket.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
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
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
use std::sync::atomic::{AtomicUsize, Ordering};
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::make_pair()
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/net.h"
use crate::net::*;
//| #include "libtransmission/tr-buffer.h"
use crate::tr_buffer::*;
//|
//| struct UTPSocket;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
//|
//| class tr_peer_socket
//| {
//| public:
// [no-equivalent: access specifier]
//|     using InBuf = libtransmission::BufferWriter<std::byte>;
// [deviation: peer_socket.003]
pub type tr_peer_socket__InBuf = dyn BufferWriter<u8>;
//|     using OutBuf = libtransmission::BufferReader<std::byte>;
// [deviation: peer_socket.003]
pub type tr_peer_socket__OutBuf = dyn BufferReader<u8>;
//|
//|     tr_peer_socket() = default;
impl tr_peer_socket {
    pub fn new() -> Self {
        // SAFETY: all-zero bits are a valid tr_peer_socket__handle (an integer and a null pointer), as the `= {}` initialiser gives.
        Self { handle: unsafe { std::mem::zeroed() }, socket_address_: tr_socket_address::new(), type_: tr_peer_socket__Type::None }
    }
}
//|     tr_peer_socket(tr_session const* session, tr_socket_address const& socket_address, tr_socket_t sock);
// [no-equivalent: declaration; definition in source section]
//|     tr_peer_socket(tr_socket_address const& socket_address, struct UTPSocket* sock);
// [no-equivalent: declaration; definition in source section]
//|     tr_peer_socket(tr_peer_socket&& s) noexcept
//|     {
impl tr_peer_socket {
    pub fn new_move(s: &mut Self) -> Self {
        // SAFETY: all-zero bits are a valid tr_peer_socket__handle, as the `= {}` initialiser gives; it is overwritten by the move below.
        let mut this = Self { handle: unsafe { std::mem::zeroed() }, socket_address_: tr_socket_address::new(), type_: tr_peer_socket__Type::None };
//|         *this = std::move(s);
        this.operator_move_assign(s);
//|     }
        this
    }
}
//|     tr_peer_socket(tr_peer_socket const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peer_socket& operator=(tr_peer_socket&& s) noexcept
//|     {
impl tr_peer_socket {
    pub fn operator_move_assign(&mut self, s: &mut Self) -> &mut Self {
//|         close();
        self.close();
//|         handle = s.handle;
        self.handle = s.handle;
//|         socket_address_ = s.socket_address_;
        self.socket_address_ = s.socket_address_.clone();
//|         type_ = s.type_;
        self.type_ = s.type_;
//|         // invalidate s.type_, s.handle so s.close() won't break anything
//|         s.type_ = Type::None;
        s.type_ = tr_peer_socket__Type::None;
//|         s.handle = {};
        // SAFETY: all-zero bits are a valid tr_peer_socket__handle, as the `= {}` initialiser gives.
        s.handle = unsafe { std::mem::zeroed() };
//|         return *this;
        return self;
//|     }
    }
}
//|     tr_peer_socket& operator=(tr_peer_socket const&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_peer_socket()
//|     {
impl Drop for tr_peer_socket {
    fn drop(&mut self) {
//|         close();
        self.close();
//|     }
    }
}
//|     void close();
// [no-equivalent: declaration; definition in source section]
//|
//|     size_t try_read(InBuf& buf, size_t max, bool buf_is_empty, tr_error* error) const;
// [no-equivalent: declaration; definition in source section]
//|     size_t try_write(OutBuf& buf, size_t max, tr_error* error) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& socket_address() const noexcept
//|     {
impl tr_peer_socket {
    pub fn socket_address(&self) -> &tr_socket_address {
//|         return socket_address_;
        return &self.socket_address_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& address() const noexcept
//|     {
impl tr_peer_socket {
    pub fn address(&self) -> &tr_address {
//|         return socket_address_.address();
        return self.socket_address_.address();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto port() const noexcept
//|     {
impl tr_peer_socket {
    pub fn port(&self) -> tr_port {
//|         return socket_address_.port();
        return self.socket_address_.port();
//|     }
    }
}
//|
//|     [[nodiscard]] std::string display_name() const
//|     {
impl tr_peer_socket {
    pub fn display_name(&self) -> Vec<u8> {
//|         return socket_address_.display_name();
        return self.socket_address_.display_name__2();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_utp() const noexcept
//|     {
impl tr_peer_socket {
    pub fn is_utp(&self) -> bool {
//|         return type_ == Type::UTP;
        return self.type_ == tr_peer_socket__Type::UTP;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_tcp() const noexcept
//|     {
impl tr_peer_socket {
    pub fn is_tcp(&self) -> bool {
//|         return type_ == Type::TCP;
        return self.type_ == tr_peer_socket__Type::TCP;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_valid() const noexcept
//|     {
impl tr_peer_socket {
    pub fn is_valid(&self) -> bool {
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|         return is_tcp() || is_utp();
        return self.is_tcp() || self.is_utp();
//| #else
// [no-equivalent-block: inactive configuration (WITH_UTP)]
//|         return is_tcp();
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
    }
}
//|
//|     union
//|     {
//|         tr_socket_t tcp;
// [no-equivalent: field; see union tr_peer_socket__handle below]
//|         struct UTPSocket* utp;
// [no-equivalent: field; see union tr_peer_socket__handle below]
//|     } handle = {};
#[repr(C)]
#[derive(Clone, Copy)]
pub union tr_peer_socket__handle {
    pub tcp: tr_socket_t,
    pub utp: *mut UTPSocket,
}
//|
//|     [[nodiscard]] static bool limit_reached(tr_session const* session) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     enum class Type : uint8_t
//|     {
//|         None,
impl tr_peer_socket__Type {
    pub const None: tr_peer_socket__Type = tr_peer_socket__Type(0);
}
//|         TCP,
impl tr_peer_socket__Type {
    pub const TCP: tr_peer_socket__Type = tr_peer_socket__Type(tr_peer_socket__Type::None.0 + 1);
}
//|         UTP
impl tr_peer_socket__Type {
    pub const UTP: tr_peer_socket__Type = tr_peer_socket__Type(tr_peer_socket__Type::TCP.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_peer_socket__Type(pub u8);
//|
//|     tr_socket_address socket_address_;
// [no-equivalent: field; see struct tr_peer_socket below]
//|
//|     enum Type type_ = Type::None;
// [no-equivalent: field; see struct tr_peer_socket below]
//|
//|     static inline std::atomic<size_t> n_open_sockets = {};
static tr_peer_socket__n_open_sockets: AtomicUsize = AtomicUsize::new(0);
//| };
#[repr(C)]
pub struct tr_peer_socket {
    pub handle: tr_peer_socket__handle,
    socket_address_: tr_socket_address,
    type_: tr_peer_socket__Type,
}
impl Default for tr_peer_socket {
    fn default() -> Self { Self::new() }
}

//@ upstream: libtransmission/peer-socket.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::min
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include <libutp/utp.h>
use tr_libutp_sys::*;
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/peer-socket.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//|
//| #define tr_logAddErrorIo(io, msg) tr_logAddError(msg, (io)->display_name())
macro_rules! tr_logAddErrorIo {
    ($io:expr, $msg:expr) => { tr_logAddError!($msg, &($io).display_name__2()) };
}
//| #define tr_logAddWarnIo(io, msg) tr_logAddWarn(msg, (io)->display_name())
macro_rules! tr_logAddWarnIo {
    ($io:expr, $msg:expr) => { tr_logAddWarn!($msg, &($io).display_name__2()) };
}
//| #define tr_logAddDebugIo(io, msg) tr_logAddDebug(msg, (io)->display_name())
macro_rules! tr_logAddDebugIo {
    ($io:expr, $msg:expr) => { tr_logAddDebug!($msg, &($io).display_name__2()) };
}
//| #define tr_logAddTraceIo(io, msg) tr_logAddTrace(msg, (io)->display_name())
macro_rules! tr_logAddTraceIo {
    // [deviation: peer_socket.003]
    ($io:expr, $msg:expr) => { tr_logAddTrace!($msg, &($io).display_name()) };
}
//|
//| tr_peer_socket::tr_peer_socket(tr_session const* session, tr_socket_address const& socket_address, tr_socket_t sock)
//|     : handle{ sock }
//|     , socket_address_{ socket_address }
//|     , type_{ Type::TCP }
//| {
impl tr_peer_socket {
    pub fn new__2(session: &tr_session, socket_address: &tr_socket_address, sock: tr_socket_t) -> Self {
        let mut this = Self { handle: tr_peer_socket__handle { tcp: sock }, socket_address_: socket_address.clone(), type_: tr_peer_socket__Type::TCP };
//|     TR_ASSERT(is_valid_socket(sock));
        TR_ASSERT!(is_valid_socket(sock));
//|
//|     ++n_open_sockets;
        tr_peer_socket__n_open_sockets.fetch_add(1, Ordering::SeqCst);
//|     session->setSocketDiffServ(sock, address().type);
        session.setSocketDiffServ(sock, this.address().r#type);
//|
//|     if (auto const& algo = session->peerCongestionAlgorithm(); !std::empty(algo))
//|     {
        { let algo = session.peerCongestionAlgorithm(); if !algo.is_empty() {
//|         tr_netSetCongestionControl(sock, algo.c_str());
            // algo.c_str(): cut at the first NUL, as strlen() did upstream
            let mut algo_z = algo.to_vec();
            algo_z.push(0);
            if let Ok(algo_c) = std::ffi::CStr::from_bytes_until_nul(&algo_z) {
                tr_netSetCongestionControl(sock, algo_c);
            }
//|     }
        } }
//|
//|     tr_logAddTraceIo(this, fmt::format("socket (tcp) is {}", handle.tcp));
// [deviation: peer_socket.001]
        // SAFETY: the tcp member was set by the initialiser above, so it is the active union field.
        let tcp = unsafe { this.handle.tcp };
        tr_logAddTraceIo!(this, bformat!("socket (tcp) is {}", tcp));
//| }
        this
    }
}
//|
//| tr_peer_socket::tr_peer_socket(tr_socket_address const& socket_address, struct UTPSocket* const sock)
//|     : socket_address_{ socket_address }
//|     , type_{ Type::UTP }
//| {
impl tr_peer_socket {
    pub fn new__3(socket_address: &tr_socket_address, sock: *mut UTPSocket) -> Self {
        // SAFETY: all-zero bits are a valid tr_peer_socket__handle, as the default member initialiser `handle = {}` gives; handle.utp is set below.
        let mut this = Self { handle: unsafe { std::mem::zeroed() }, socket_address_: socket_address.clone(), type_: tr_peer_socket__Type::UTP };
//|     TR_ASSERT(sock != nullptr);
        TR_ASSERT!(!sock.is_null());
//|
//|     ++n_open_sockets;
        tr_peer_socket__n_open_sockets.fetch_add(1, Ordering::SeqCst);
//|     handle.utp = sock;
        this.handle.utp = sock;
//|
//|     tr_logAddTraceIo(this, fmt::format("socket (µTP) is {}", fmt::ptr(handle.utp)));
// [deviation: peer_socket.002]
        // SAFETY: handle.utp was set just above, so it is the active union field.
        let utp = unsafe { this.handle.utp };
        tr_logAddTraceIo!(this, bformat!("socket (µTP) is {:p}", utp));
//| }
        this
    }
}
//|
//| void tr_peer_socket::close()
//| {
impl tr_peer_socket {
    pub fn close(&mut self) {
//|     if (is_tcp() && (handle.tcp != TR_BAD_SOCKET))
//|     {
        // SAFETY: the union is read only where is_tcp() says tcp is its active member.
        if self.is_tcp() && unsafe { self.handle.tcp } != TR_BAD_SOCKET {
//|         --n_open_sockets;
            tr_peer_socket__n_open_sockets.fetch_sub(1, Ordering::SeqCst);
//|         tr_net_close_socket(handle.tcp);
            // SAFETY: is_tcp() holds, so tcp is the active union member.
            tr_net_close_socket(unsafe { self.handle.tcp });
//|     }
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     else if (is_utp())
//|     {
        } else if self.is_utp() {
//|         --n_open_sockets;
            tr_peer_socket__n_open_sockets.fetch_sub(1, Ordering::SeqCst);
//|         utp_set_userdata(handle.utp, nullptr);
            // SAFETY: is_utp() holds, so handle.utp is the live UTP socket owned by this object.
            unsafe { utp_set_userdata(self.handle.utp, std::ptr::null_mut()); }
//|         utp_close(handle.utp);
            // SAFETY: as above; the socket is closed here, once.
            unsafe { utp_close(self.handle.utp); }
//|     }
        }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     type_ = Type::None;
        self.type_ = tr_peer_socket__Type::None;
//|     handle = {};
        // SAFETY: all-zero bits are a valid tr_peer_socket__handle, as the `= {}` initialiser gives.
        self.handle = unsafe { std::mem::zeroed() };
//| }
    }
}
//|
//| size_t tr_peer_socket::try_write(OutBuf& buf, size_t max, tr_error* error) const
//| {
impl tr_peer_socket {
    pub fn try_write(&self, buf: &mut tr_peer_socket__OutBuf, max: usize, mut error: Option<&mut tr_error>) -> usize {
//|     if (max == size_t{})
//|     {
        if max == 0usize {
//|         return {};
            return 0usize;
//|     }
        }
//|
//|     if (is_tcp())
//|     {
        if self.is_tcp() {
//|         return buf.to_socket(handle.tcp, max, error);
            // SAFETY: is_tcp() holds, so tcp is the active union member.
            return buf.to_socket(unsafe { self.handle.tcp }, max, error.as_deref_mut());
//|     }
        }
//|
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     if (is_utp())
//|     {
        if self.is_utp() {
//|         errno = 0;
            shim::set_errno(0);
//|         // NB: utp_write() does not modify its 2nd arg, but a wart in
//|         // libutp's public API requires it to be non-const anyway :shrug:
//|         auto const n_written = utp_write(handle.utp, const_cast<std::byte*>(std::data(buf)), std::min(std::size(buf), max));
            // [deviation: peer_socket.003]
            // SAFETY: is_utp() holds, so handle.utp is the live UTP socket; buf's bytes are valid for the duration of the call.
            let n_written: isize = unsafe { utp_write(self.handle.utp, buf.as_slice().as_ptr().cast_mut().cast(), std::cmp::min(buf.size(), max)) };
//|         auto const error_code = errno;
            let error_code: i32 = shim::errno();
//|
//|         if (n_written > 0)
//|         {
            if n_written > 0 {
//|             buf.drain(n_written);
                buf.drain(n_written as usize);
//|             return static_cast<size_t>(n_written);
                return n_written as usize;
//|         }
            }
//|
//|         if (error != nullptr && n_written < 0 && error_code != 0)
//|         {
            if error.is_some() && n_written < 0 && error_code != 0 {
//|             error->set_from_errno(error_code);
                error.as_deref_mut().unwrap().set_from_errno(error_code);
//|         }
            }
//|     }
        }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return {};
        return 0usize;
//| }
    }
}
//|
//| size_t tr_peer_socket::try_read(InBuf& buf, size_t max, [[maybe_unused]] bool buf_is_empty, tr_error* error) const
//| {
impl tr_peer_socket {
    pub fn try_read(&self, buf: &mut tr_peer_socket__InBuf, max: usize, buf_is_empty: bool, mut error: Option<&mut tr_error>) -> usize {
//|     if (max == size_t{})
//|     {
        if max == 0usize {
//|         return {};
            return 0usize;
//|     }
        }
//|
//|     if (is_tcp())
//|     {
        if self.is_tcp() {
//|         return buf.add_socket(handle.tcp, max, error);
            // SAFETY: is_tcp() holds, so tcp is the active union member.
            return buf.add_socket(unsafe { self.handle.tcp }, max, error.as_deref_mut());
//|     }
        }
//|
//|     // Unlike conventional BSD-style socket API, libutp pushes incoming data to the
//|     // caller via a callback, instead of allowing the caller to pull data from
//|     // its buffers. Therefore, reading data from a uTP socket is not handled here.
//|
//|     return {};
        return 0usize;
//| }
    }
}
//|
//| bool tr_peer_socket::limit_reached(tr_session const* const session) noexcept
//| {
impl tr_peer_socket {
    pub fn limit_reached(session: &tr_session) -> bool {
//|     return n_open_sockets.load() >= session->peerLimit();
        return tr_peer_socket__n_open_sockets.load(Ordering::SeqCst) >= session.peerLimit() as usize;
//| }
    }
}
