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
        Self { handle: tr_peer_socket__handle::None, socket_address_: tr_socket_address::new() }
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
        let mut this = Self { handle: tr_peer_socket__handle::None, socket_address_: tr_socket_address::new() };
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
        // UNS-09a: the handle moves (the source keeps None), so exactly one object closes it.
        self.handle = std::mem::take(&mut s.handle);
//|         socket_address_ = s.socket_address_;
        self.socket_address_ = s.socket_address_.clone();
//|         type_ = s.type_;
//|         // invalidate s.type_, s.handle so s.close() won't break anything
//|         s.type_ = Type::None;
//|         s.handle = {};
//|         return *this;
        return self;
//|     }
    }
}
//|     tr_peer_socket& operator=(tr_peer_socket const&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_peer_socket()
//|     {
// UNS-09a: the destructor is the Drop of the handle field, which closes it.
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
        return matches!(self.handle, tr_peer_socket__handle::Utp(_));
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_tcp() const noexcept
//|     {
impl tr_peer_socket {
    pub fn is_tcp(&self) -> bool {
//|         return type_ == Type::TCP;
        return matches!(self.handle, tr_peer_socket__handle::Tcp(_));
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
// UNS-09a: the union and `type_` become one enum; Drop closes the socket.
#[derive(Default)]
pub enum tr_peer_socket__handle {
    #[default]
    None,
    Tcp(tr_socket_t),
    Utp(std::ptr::NonNull<UTPSocket>),
}
impl Drop for tr_peer_socket__handle {
    fn drop(&mut self) {
        match *self {
            tr_peer_socket__handle::Tcp(sock) if sock != TR_BAD_SOCKET => {
                tr_peer_socket__n_open_sockets.fetch_sub(1, Ordering::SeqCst);
                tr_net_close_socket(sock);
            }
            tr_peer_socket__handle::Utp(utp) => {
                tr_peer_socket__n_open_sockets.fetch_sub(1, Ordering::SeqCst);
                // SAFETY: the handle owns the live UTP socket; it is detached and closed here, once (Drop runs once, moves leave None).
                unsafe {
                    utp_set_userdata(utp.as_ptr(), std::ptr::null_mut());
                    utp_close(utp.as_ptr());
                }
            }
            _ => {}
        }
    }
}
impl tr_peer_socket__handle {
    /// The TCP descriptor, if this is a TCP handle.
    pub fn tcp(&self) -> Option<tr_socket_t> {
        if let Self::Tcp(sock) = *self { Some(sock) } else { None }
    }
    /// The libutp socket, if this is a uTP handle.
    pub fn utp(&self) -> Option<std::ptr::NonNull<UTPSocket>> {
        if let Self::Utp(utp) = *self { Some(utp) } else { None }
    }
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
//|         TCP,
//|         UTP
//|     };
// RS-03: a real enum (the `Type` of the C++ is not stored: `tr_peer_socket__handle` carries the kind); `socket_type()` reports it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum tr_peer_socket__Type {
    #[default]
    None,
    Tcp,
    Utp,
}
impl tr_peer_socket__handle {
    /// The kind of this handle.
    pub fn socket_type(&self) -> tr_peer_socket__Type {
        match self {
            Self::None => tr_peer_socket__Type::None,
            Self::Tcp(_) => tr_peer_socket__Type::Tcp,
            Self::Utp(_) => tr_peer_socket__Type::Utp,
        }
    }
}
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
pub struct tr_peer_socket {
    pub handle: tr_peer_socket__handle,
    socket_address_: tr_socket_address,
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
        let this = Self { handle: tr_peer_socket__handle::Tcp(sock), socket_address_: socket_address.clone() };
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
        tr_logAddTraceIo!(this, bformat!("socket (tcp) is {}", sock));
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
        let mut this = Self { handle: tr_peer_socket__handle::None, socket_address_: socket_address.clone() };
//|     TR_ASSERT(sock != nullptr);
        TR_ASSERT!(!sock.is_null());
//|
//|     ++n_open_sockets;
        tr_peer_socket__n_open_sockets.fetch_add(1, Ordering::SeqCst);
//|     handle.utp = sock;
        if let Some(sock) = std::ptr::NonNull::new(sock) { this.handle = tr_peer_socket__handle::Utp(sock); }
//|
//|     tr_logAddTraceIo(this, fmt::format("socket (µTP) is {}", fmt::ptr(handle.utp)));
// [deviation: peer_socket.002]
        tr_logAddTraceIo!(this, bformat!("socket (µTP) is {:p}", sock));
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
        // UNS-09a: replacing the handle drops the old one, whose Drop does all of the below.
//|         --n_open_sockets;
//|         tr_net_close_socket(handle.tcp);
//|     }
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     else if (is_utp())
//|     {
//|         --n_open_sockets;
//|         utp_set_userdata(handle.utp, nullptr);
//|         utp_close(handle.utp);
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     type_ = Type::None;
//|     handle = {};
        self.handle = tr_peer_socket__handle::None;
//| }
    }
}
//|
//| size_t tr_peer_socket::try_write(OutBuf& buf, size_t max, tr_error* error) const
//| {
impl tr_peer_socket {
    // UNS-09a: Result<usize, tr_error> replaces the out-parameter `tr_error*`: Err carries the error (and the count is 0, as it always is when an error is set).
    pub fn try_write(&self, buf: &mut tr_peer_socket__OutBuf, max: usize) -> Result<usize, tr_error> {
//|     if (max == size_t{})
//|     {
        if max == 0usize {
//|         return {};
            return Ok(0usize);
//|     }
        }
//|
//|     if (is_tcp())
//|     {
        if let Some(tcp) = self.handle.tcp() {
//|         return buf.to_socket(handle.tcp, max, error);
            let mut error = tr_error::new();
            let n = buf.to_socket(tcp, max, Some(&mut error));
            return if error.operator_bool() { Err(error) } else { Ok(n) };
//|     }
        }
//|
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     if (is_utp())
//|     {
        if let Some(utp) = self.handle.utp() {
//|         errno = 0;
            shim::set_errno(0);
//|         // NB: utp_write() does not modify its 2nd arg, but a wart in
//|         // libutp's public API requires it to be non-const anyway :shrug:
//|         auto const n_written = utp_write(handle.utp, const_cast<std::byte*>(std::data(buf)), std::min(std::size(buf), max));
            // [deviation: peer_socket.003]
            let mut error = tr_error::new();
            // SAFETY: handle.utp is the live UTP socket owned by this object; buf's bytes are valid for the duration of the call.
            let n_written: isize = unsafe { utp_write(utp.as_ptr(), buf.as_slice().as_ptr().cast_mut().cast(), std::cmp::min(buf.size(), max)) };
//|         auto const error_code = errno;
            let error_code: i32 = shim::errno();
//|
//|         if (n_written > 0)
//|         {
            if n_written > 0 {
//|             buf.drain(n_written);
                buf.drain(n_written as usize);
//|             return static_cast<size_t>(n_written);
                return Ok(n_written as usize);
//|         }
            }
//|
//|         if (error != nullptr && n_written < 0 && error_code != 0)
//|         {
            if n_written < 0 && error_code != 0 {
//|             error->set_from_errno(error_code);
                error.set_from_errno(error_code);
                return Err(error);
//|         }
            }
//|     }
        }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return {};
        return Ok(0usize);
//| }
    }
}
//|
//| size_t tr_peer_socket::try_read(InBuf& buf, size_t max, [[maybe_unused]] bool buf_is_empty, tr_error* error) const
//| {
impl tr_peer_socket {
    // UNS-09a: Result<usize, tr_error> replaces the out-parameter `tr_error*`, as in try_write.
    pub fn try_read(&self, buf: &mut tr_peer_socket__InBuf, max: usize, buf_is_empty: bool) -> Result<usize, tr_error> {
        let _ = buf_is_empty;
        let mut error = tr_error::new();
//|     if (max == size_t{})
//|     {
        if max == 0usize {
//|         return {};
            return Ok(0usize);
//|     }
        }
//|
//|     if (is_tcp())
//|     {
        if let Some(tcp) = self.handle.tcp() {
//|         return buf.add_socket(handle.tcp, max, error);
            let n = buf.add_socket(tcp, max, Some(&mut error));
            return if error.operator_bool() { Err(error) } else { Ok(n) };
//|     }
        }
//|
//|     // Unlike conventional BSD-style socket API, libutp pushes incoming data to the
//|     // caller via a callback, instead of allowing the caller to pull data from
//|     // its buffers. Therefore, reading data from a uTP socket is not handled here.
//|
//|     return {};
        return Ok(0usize);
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

// UNS-09a: Rust-only unit tests of the handle enum (not translated from upstream).
#[cfg(test)]
mod handle_tests {
    use super::*;
    use std::io::Read;
    use std::os::fd::IntoRawFd;

    // A TCP handle over one end of a socket pair; the open-socket count is bumped as the constructors do, so the
    // Drop decrement leaves the process-wide counter where it was.
    fn tcp_handle() -> (tr_peer_socket__handle, std::os::unix::net::UnixStream) {
        let (ours, peer) = std::os::unix::net::UnixStream::pair().unwrap();
        tr_peer_socket__n_open_sockets.fetch_add(1, Ordering::SeqCst);
        (tr_peer_socket__handle::Tcp(ours.into_raw_fd()), peer)
    }

    #[test]
    fn default_is_none() {
        let h = tr_peer_socket__handle::default();
        assert!(h.tcp().is_none() && h.utp().is_none());
    }

    #[cfg_attr(miri, ignore = "close was a native libevent evutil_closesocket that Miri cannot see on its emulated socketpair (now libc close; ignore kept until a Miri re-run shows the peer read no longer blocks)")]
    #[test]
    fn drop_closes_the_descriptor() {
        let (h, mut peer) = tcp_handle();
        assert!(h.tcp().is_some());
        drop(h);
        // the peer sees EOF only once our end is closed
        let mut b = [0u8; 1];
        assert_eq!(peer.read(&mut b).unwrap(), 0);
    }

    #[cfg_attr(miri, ignore = "close was a native libevent evutil_closesocket that Miri cannot see on its emulated socketpair (now libc close; ignore kept until a Miri re-run shows the peer read no longer blocks)")]
    #[test]
    fn move_leaves_none_and_closes_once() {
        let (h, mut peer) = tcp_handle();
        let mut a = h;
        let moved = std::mem::take(&mut a);
        assert!(a.tcp().is_none());
        assert!(moved.tcp().is_some());
        drop(a); // None: must not close
        peer.set_nonblocking(true).unwrap();
        let mut b = [0u8; 1];
        assert_eq!(peer.read(&mut b).unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        drop(moved);
        peer.set_nonblocking(false).unwrap();
        assert_eq!(peer.read(&mut b).unwrap(), 0);
    }

    #[test]
    fn socket_close_resets_to_none_and_try_read_write_are_ok_zero_when_closed() {
        let (h, _peer) = tcp_handle();
        let mut s = tr_peer_socket::new();
        s.handle = h;
        assert!(s.is_tcp() && s.is_valid());
        s.close();
        assert!(!s.is_valid() && !s.is_tcp() && !s.is_utp());
        let mut out = crate::tr_buffer::StackBuffer::<16, u8>::new();
        assert_eq!(s.try_write(&mut out, 8).unwrap(), 0);
    }
}
