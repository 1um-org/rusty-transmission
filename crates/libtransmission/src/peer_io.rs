use crate::*;
use std::ffi::c_void;
//@ upstream: libtransmission/peer-io.h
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
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uintX_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
use std::collections::VecDeque;
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::pair
// [no-equivalent: #include of C++ standard library]
//|
//| #include <event2/util.h> // for evutil_socket_t
use crate::ev_loop::evcompat::*;
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/bandwidth.h"
use crate::bandwidth::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/peer-mse.h"
use crate::peer_mse::*;
//| #include "libtransmission/peer-socket.h"
use crate::peer_socket::*;
//| #include "libtransmission/tr-buffer.h"
use crate::tr_buffer::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t, TR_CONSTEXPR20
use crate::tr_macros::*;
//| #include "libtransmission/utils-ev.h"
use crate::utils_ev::*;
//|
//| struct struct_utp_context;
// [no-equivalent: forward declaration]
//| struct tr_error;
// [no-equivalent: forward declaration]
use crate::error::*;
//| struct tr_session;
// [no-equivalent: forward declaration]
use crate::session::*;
//| struct tr_socket_address;
// [no-equivalent: forward declaration]
use crate::net::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| class Timer;
// [no-equivalent: forward declaration]
use crate::timer::*;
//|
//| namespace test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| class HandshakeTest;
// [no-equivalent: forward declaration]
//| }
// [no-equivalent: namespace flattened]
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]
//|
//| enum class ReadState : uint8_t
//| {
//|     Now,
//|     Later,
//|     Break,
//|     Err
//| };
// RS-03: a real enum (was a u8 newtype with associated constants); the variants keep their names and order.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum ReadState {
    #[default]
    Now,
    Later,
    Break,
    Err,
}
//|
//| enum tr_preferred_transport : uint8_t
//| {
//|     TR_PREFER_UTP,
pub const TR_PREFER_UTP: tr_preferred_transport = tr_preferred_transport(0);
//|     TR_PREFER_TCP,
pub const TR_PREFER_TCP: tr_preferred_transport = tr_preferred_transport(TR_PREFER_UTP.0 + 1);
//|     TR_NUM_PREFERRED_TRANSPORT
pub const TR_NUM_PREFERRED_TRANSPORT: tr_preferred_transport = tr_preferred_transport(TR_PREFER_TCP.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_preferred_transport(pub u8);
//|
//| class tr_peerIo final : public std::enable_shared_from_this<tr_peerIo>
//| {
//|     using DH = tr_message_stream_encryption::DH;
pub type tr_peerIo__DH = DH;
//|     using Filter = tr_message_stream_encryption::Filter;
pub type tr_peerIo__Filter = Filter;
//|     using CanRead = ReadState (*)(tr_peerIo* io, void* user_data, size_t* setme_piece_byte_count);
// SAFETY: an `unsafe fn` pointer type: the callee (can_read) needs the live io and the user data registered with it
pub type tr_peerIo__CanRead = Option<unsafe fn(*mut tr_peerIo, *mut c_void, &mut usize) -> ReadState>;
//|     using DidWrite = void (*)(tr_peerIo* io, size_t bytes_written, bool was_piece_data, void* user_data);
pub type tr_peerIo__DidWrite = Option<fn(*mut tr_peerIo, usize, bool, *mut c_void)>;
//|     using GotError = void (*)(tr_peerIo* io, tr_error const& error, void* user_data);
pub type tr_peerIo__GotError = Option<fn(*mut tr_peerIo, &tr_error, *mut c_void)>;
//|
//| public:
// [no-equivalent: access specifier]
//|     ~tr_peerIo();
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_peerIo(tr_peerIo const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerIo(tr_peerIo&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerIo& operator=(tr_peerIo const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerIo& operator=(tr_peerIo&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     static std::shared_ptr<tr_peerIo> new_outgoing(
//|         tr_session* session,
//|         tr_bandwidth* parent,
//|         tr_socket_address const& socket_address,
//|         tr_sha1_digest_t const& info_hash,
//|         bool client_is_seed,
//|         bool utp);
// [no-equivalent: declaration; definition in source section]
//|
//|     static std::shared_ptr<tr_peerIo> new_incoming(tr_session* session, tr_bandwidth* parent, tr_peer_socket socket);
// [no-equivalent: declaration; definition in source section]
//|
//|     constexpr void set_callbacks(CanRead can_read, DidWrite did_write, GotError got_error, void* user_data)
//|     {
impl tr_peerIo {
    pub fn set_callbacks(&mut self, can_read: tr_peerIo__CanRead, did_write: tr_peerIo__DidWrite, got_error: tr_peerIo__GotError, user_data: *mut c_void) {
//|         can_read_ = can_read;
self.can_read_ = can_read;
//|         did_write_ = did_write;
self.did_write_ = did_write;
//|         got_error_ = got_error;
self.got_error_ = got_error;
//|         user_data_ = user_data;
self.user_data_ = user_data;
//|     }
    }
}
//|
//|     constexpr void clear_callbacks()
//|     {
impl tr_peerIo {
    pub fn clear_callbacks(&mut self) {
//|         set_callbacks(nullptr, nullptr, nullptr, nullptr);
self.set_callbacks(None, None, None, std::ptr::null_mut());
//|     }
    }
}
//|
//|     void set_socket(tr_peer_socket socket_in);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto is_utp() const noexcept
//|     {
impl tr_peerIo {
    pub fn is_utp(&self) -> bool {
//|         return socket_.is_utp();
return self.socket_.is_utp();
//|     }
    }
}
//|
//|     void clear();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool reconnect();
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_enabled(tr_direction dir, bool is_enabled);
// [no-equivalent: declaration; definition in source section]
//|
//|     ///
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto read_buffer_size() const noexcept
//|     {
impl tr_peerIo {
    pub fn read_buffer_size(&self) -> usize {
//|         return std::size(inbuf_);
return self.inbuf_.size();
//|     }
    }
}
//|
//|     template<typename T>
//|     [[nodiscard]] auto read_buffer_starts_with(T const& t) const noexcept
//|     {
impl tr_peerIo {
    pub fn read_buffer_starts_with<T: AsRef<[u8]> + ?Sized>(&self, t: &T) -> bool {
//|         return inbuf_.starts_with(t);
return self.inbuf_.starts_with(t);
//|     }
    }
}
//|
//|     void read_buffer_discard(size_t n_bytes)
//|     {
impl tr_peerIo {
    pub fn read_buffer_discard(&mut self, n_bytes: usize) {
//|         read_bytes(nullptr, n_bytes);
self.drain(n_bytes);
//|     }
    }
}
//|
//|     void read_bytes(void* bytes, size_t n_bytes);
// [no-equivalent: declaration; definition in source section]
//|
//|     void read_uint8(uint8_t* setme)
//|     {
impl tr_peerIo {
    pub fn read_uint8(&mut self, setme: &mut u8) {
//|         read_bytes(setme, sizeof(uint8_t));
self.read_bytes(std::slice::from_mut(setme));
//|     }
    }
}
//|
//|     void read_uint16(uint16_t* setme);
// [no-equivalent: declaration; definition in source section]
//|
//|     void read_uint32(uint32_t* setme);
// [no-equivalent: declaration; definition in source section]
//|
//|     ///
//|
//|     [[nodiscard]] size_t get_write_buffer_space(uint64_t now) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     void write_bytes(void const* bytes, size_t n_bytes, bool is_piece_data);
// [no-equivalent: declaration; definition in source section]
//|
//|     // Write all the data from `buf`.
//|     // This is a destructive add: `buf` is empty after this call.
//|     template<typename T>
//|     void write(libtransmission::BufferReader<T>& buf, bool is_piece_data)
//|     {
impl tr_peerIo {
    // [deviation: peer_io.122]
    // UNS-09a: (tag restored after the first cut).
    pub fn write(&mut self, buf: &mut dyn BufferReader<u8>, is_piece_data: bool) {
//|         auto const n_bytes = std::size(buf);
let n_bytes = buf.size();
//|         write_bytes(std::data(buf), n_bytes, is_piece_data);
        self.write_bytes(buf.as_slice(), is_piece_data);
//|         buf.drain(n_bytes);
buf.drain(n_bytes);
//|     }
    }
}
//|
//|     size_t flush_outgoing_protocol_msgs();
// [no-equivalent: declaration; definition in source section]
//|
//|     size_t flush(tr_direction dir, size_t byte_limit);
// [no-equivalent: declaration; definition in source section]
//|
//|     ///
//|
//|     [[nodiscard]] auto has_bandwidth_left(tr_direction dir) const noexcept
//|     {
impl tr_peerIo {
    pub fn has_bandwidth_left(&self, dir: tr_direction) -> bool {
//|         return bandwidth_.clamp(dir, 1024) > 0;
return self.bandwidth_.clamp(dir, 1024) > 0;
//|     }
    }
}
//|
//|     [[nodiscard]] auto get_piece_speed(uint64_t now, tr_direction dir) const noexcept
//|     {
impl tr_peerIo {
    pub fn get_piece_speed(&self, now: u64, dir: tr_direction) -> tr_bandwidth__Speed {
//|         return bandwidth_.get_piece_speed(now, dir);
return self.bandwidth_.get_piece_speed(now, dir);
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto supports_fext() const noexcept
//|     {
impl tr_peerIo {
    pub fn supports_fext(&self) -> bool {
//|         return fast_extension_supported_;
return self.fast_extension_supported_;
//|     }
    }
}
//|
//|     constexpr void set_supports_fext(bool flag) noexcept
//|     {
impl tr_peerIo {
    pub fn set_supports_fext(&mut self, flag: bool) {
//|         fast_extension_supported_ = flag;
self.fast_extension_supported_ = flag;
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto supports_ltep() const noexcept
//|     {
impl tr_peerIo {
    pub fn supports_ltep(&self) -> bool {
//|         return extended_protocol_supported_;
return self.extended_protocol_supported_;
//|     }
    }
}
//|
//|     constexpr void set_supports_ltep(bool flag) noexcept
//|     {
impl tr_peerIo {
    pub fn set_supports_ltep(&mut self, flag: bool) {
//|         extended_protocol_supported_ = flag;
self.extended_protocol_supported_ = flag;
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto supports_dht() const noexcept
//|     {
impl tr_peerIo {
    pub fn supports_dht(&self) -> bool {
//|         return dht_supported_;
return self.dht_supported_;
//|     }
    }
}
//|
//|     constexpr void set_supports_dht(bool flag) noexcept
//|     {
impl tr_peerIo {
    pub fn set_supports_dht(&mut self, flag: bool) {
//|         dht_supported_ = flag;
self.dht_supported_ = flag;
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto const& bandwidth() const noexcept
//|     {
impl tr_peerIo {
    pub fn bandwidth(&self) -> &tr_bandwidth {
//|         return bandwidth_;
return &self.bandwidth_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto& bandwidth() noexcept
//|     {
impl tr_peerIo {
    pub fn bandwidth__2(&mut self) -> &mut tr_bandwidth {
//|         return bandwidth_;
return &mut self.bandwidth_;
//|     }
    }
}
//|
//|     void set_bandwidth(tr_bandwidth* parent)
//|     {
impl tr_peerIo {
    pub fn set_bandwidth(&mut self, parent: Option<&tr_bandwidth>) {
//|         bandwidth_.set_parent(parent);
self.bandwidth_.set_parent_shared(parent);
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto const& torrent_hash() const noexcept
//|     {
impl tr_peerIo {
    pub fn torrent_hash(&self) -> &tr_sha1_digest_t {
//|         return info_hash_;
return &self.info_hash_;
//|     }
    }
}
//|
//|     void set_torrent_hash(tr_sha1_digest_t const& hash) noexcept
//|     {
impl tr_peerIo {
    pub fn set_torrent_hash(&mut self, hash: &tr_sha1_digest_t) {
//|         info_hash_ = hash;
self.info_hash_ = *hash;
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto priority() const noexcept
//|     {
impl tr_peerIo {
    pub fn priority(&self) -> tr_priority_t {
//|         return priority_;
return self.priority_;
//|     }
    }
}
//|
//|     constexpr void set_priority(tr_priority_t priority)
//|     {
impl tr_peerIo {
    pub fn set_priority(&mut self, priority: tr_priority_t) {
//|         priority_ = priority;
self.priority_ = priority;
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto is_incoming() const noexcept
//|     {
impl tr_peerIo {
    pub fn is_incoming(&self) -> bool {
//|         return is_incoming_;
return self.is_incoming_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& address() const noexcept
//|     {
impl tr_peerIo {
    pub fn address(&self) -> &tr_address {
//|         return socket_.address();
return self.socket_.address();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& socket_address() const noexcept
//|     {
impl tr_peerIo {
    pub fn socket_address(&self) -> &tr_socket_address {
//|         return socket_.socket_address();
return self.socket_.socket_address();
//|     }
    }
}
//|
//|     [[nodiscard]] auto display_name() const
//|     {
impl tr_peerIo {
    pub fn display_name(&self) -> Vec<u8> {
//|         return socket_.display_name();
return self.socket_.display_name();
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] constexpr auto is_encrypted() const noexcept
//|     {
impl tr_peerIo {
    pub fn is_encrypted(&self) -> bool {
//|         return filter_.is_active();
return self.filter_.is_active();
//|     }
    }
}
//|
//|     void decrypt_init(bool is_incoming, DH const& dh, tr_sha1_digest_t const& info_hash)
//|     {
impl tr_peerIo {
    pub fn decrypt_init(&mut self, is_incoming: bool, dh: &tr_peerIo__DH, info_hash: &tr_sha1_digest_t) {
//|         n_decrypt_remain_.reset();
self.n_decrypt_remain_ = None;
//|         filter_.decrypt_init(is_incoming, dh, info_hash);
self.filter_.decrypt_init(is_incoming, dh, info_hash);
//|     }
    }
}
//|
//|     TR_CONSTEXPR20 void decrypt_disable(size_t decrypt_len = 0U) noexcept
//|     {
impl tr_peerIo {
    pub fn decrypt_disable(&mut self, decrypt_len: usize) {
//|         // optionally decrypt decrypt_len more bytes before disabling decryption
//|         n_decrypt_remain_ = decrypt_len;
self.n_decrypt_remain_ = Some(decrypt_len);
//|     }
    }
}
//|
//|     void encrypt_init(bool is_incoming, DH const& dh, tr_sha1_digest_t const& info_hash)
//|     {
impl tr_peerIo {
    pub fn encrypt_init(&mut self, is_incoming: bool, dh: &tr_peerIo__DH, info_hash: &tr_sha1_digest_t) {
//|         filter_.encrypt_init(is_incoming, dh, info_hash);
self.filter_.encrypt_init(is_incoming, dh, info_hash);
//|     }
    }
}
//|
//|     constexpr void encrypt_disable() noexcept
//|     {
impl tr_peerIo {
    pub fn encrypt_disable(&mut self) {
//|         // unlike the read buffer, we don't need to "encrypt xxx
//|         // more bytes before disabling encryption" since we control
//|         // whether we add data before or after calling encrypt_disable()
//|         filter_.encrypt_disable();
self.filter_.encrypt_disable();
//|     }
    }
}
//|
//|     ///
//|
//|     static void utp_init(struct_utp_context* ctx);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     // Our target socket receive buffer size.
//|     // Gets read from the socket buffer into the PeerBuffer inbuf_.
//|     static constexpr auto RcvBuf = size_t{ 256 * 1024 };
impl tr_peerIo {
    const RcvBuf: usize = 256 * 1024;
}
//|
//|     // The buffer size for incoming & outgoing peer messages.
//|     // Starts off with enough capacity to read a single BT Piece message,
//|     // but has a 5x GrowthFactor so that it can quickly to high volume.
//|     using PeerBuffer = libtransmission::StackBuffer<tr_block_info::BlockSize + 16U, std::byte, std::ratio<5, 1>>;
// [deviation: peer_io.115]
pub type tr_peerIo__PeerBuffer = StackBuffer<{ (tr_block_info::BlockSize + 16) as usize }, u8>;
//|
//|     friend class libtransmission::test::HandshakeTest;
// [no-equivalent: friend]
//|
//|     tr_peerIo(
//|         tr_session* session,
//|         tr_peer_socket&& socket,
//|         tr_bandwidth* parent_bandwidth,
//|         tr_sha1_digest_t const* info_hash,
//|         bool is_incoming,
//|         bool client_is_seed);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto client_is_seed() const noexcept
//|     {
impl tr_peerIo {
    fn client_is_seed(&self) -> bool {
//|         return client_is_seed_;
return self.client_is_seed_;
//|     }
    }
}
//|
//|     void call_error_callback(tr_error const& error)
//|     {
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across got_error_, which may re-enter or free it (D-075(e))
    unsafe fn call_error_callback(this: *mut tr_peerIo, error: &tr_error) {
//|         if (got_error_ != nullptr)
//|         {
        // SAFETY: `(*this).got_error_.is_some()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        if unsafe { (*this).got_error_.is_some() } {
//|             got_error_(this, error, user_data_);
            // SAFETY: [1/2] `(*this).got_error_.unwrap()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            // SAFETY: [2/2] `(*this).user_data_`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            (unsafe { (*this).got_error_.unwrap() })(this, error, unsafe { (*this).user_data_ });
//|         }
        }
//|     }
    }
}
//|
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     void on_utp_state_change(int new_state);
// [no-equivalent: declaration; definition in source section]
//|     void on_utp_error(int errcode);
// [no-equivalent: declaration; definition in source section]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     void close();
// [no-equivalent: declaration; definition in source section]
//|
//|     void flush_outbuf_soon();
// [no-equivalent: declaration; definition in source section]
//|
//|     static void event_read_cb(evutil_socket_t fd, short /*event*/, void* vio);
// [no-equivalent: declaration; definition in source section]
//|     static void event_write_cb(evutil_socket_t fd, short /*event*/, void* vio);
// [no-equivalent: declaration; definition in source section]
//|
//|     void event_enable(short event);
// [no-equivalent: declaration; definition in source section]
//|     void event_disable(short event);
// [no-equivalent: declaration; definition in source section]
//|
//|     void can_read_wrapper(size_t bytes_transferred);
// [no-equivalent: declaration; definition in source section]
//|     void did_write_wrapper(size_t bytes_transferred);
// [no-equivalent: declaration; definition in source section]
//|
//|     size_t try_read(size_t max);
// [no-equivalent: declaration; definition in source section]
//|     size_t try_write(size_t max);
// [no-equivalent: declaration; definition in source section]
//|
//|     // this is only public for testing purposes.
//|     // production code should use new_outgoing() or new_incoming()
//|     static std::shared_ptr<tr_peerIo> create(
//|         tr_session* session,
//|         tr_peer_socket&& socket,
//|         tr_bandwidth* parent,
//|         tr_sha1_digest_t const* info_hash,
//|         bool is_incoming,
//|         bool is_seed);
// [no-equivalent: declaration; definition in source section]
//|
//|     Filter filter_;
// [no-equivalent: field; see struct tr_peerIo below]
//|     std::optional<size_t> n_decrypt_remain_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     std::deque<std::pair<size_t /*n_bytes*/, bool /*is_piece_data*/>> outbuf_info_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     tr_peer_socket socket_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     tr_bandwidth bandwidth_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     tr_sha1_digest_t info_hash_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     PeerBuffer inbuf_;
// [no-equivalent: field; see struct tr_peerIo below]
//|     PeerBuffer outbuf_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     tr_session* const session_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     CanRead can_read_ = nullptr;
// [no-equivalent: field; see struct tr_peerIo below]
//|     DidWrite did_write_ = nullptr;
// [no-equivalent: field; see struct tr_peerIo below]
//|     GotError got_error_ = nullptr;
// [no-equivalent: field; see struct tr_peerIo below]
//|     void* user_data_ = nullptr;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     std::unique_ptr<libtransmission::Timer> const flush_outbuf_trigger_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     libtransmission::evhelpers::event_unique_ptr event_read_;
// [no-equivalent: field; see struct tr_peerIo below]
//|     libtransmission::evhelpers::event_unique_ptr event_write_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     short int pending_events_ = 0;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     tr_priority_t priority_ = TR_PRI_NORMAL;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     bool const client_is_seed_;
// [no-equivalent: field; see struct tr_peerIo below]
//|     bool const is_incoming_;
// [no-equivalent: field; see struct tr_peerIo below]
//|
//|     bool dht_supported_ = false;
// [no-equivalent: field; see struct tr_peerIo below]
//|     bool extended_protocol_supported_ = false;
// [no-equivalent: field; see struct tr_peerIo below]
//|     bool fast_extension_supported_ = false;
// [no-equivalent: field; see struct tr_peerIo below]
//| };
// [gap: drop order]
#[repr(C)]
pub struct tr_peerIo {
    fast_extension_supported_: bool,
    extended_protocol_supported_: bool,
    dht_supported_: bool,
    is_incoming_: bool,
    client_is_seed_: bool,
    priority_: tr_priority_t,
    pending_events_: i16,
    // [deviation: peer_io.123] event_write_ and event_read_ are one bridge io source, armed per direction (RW-31c W3)
    io_watch_: Option<crate::timer_ev::IoWatch>,
    flush_outbuf_trigger_: Box<dyn Timer>,
    user_data_: *mut c_void,
    got_error_: tr_peerIo__GotError,
    did_write_: tr_peerIo__DidWrite,
    can_read_: tr_peerIo__CanRead,
    // INVARIANT: the session of the peer manager that owns every holder of this io (handshake, peer msgs); all holders are dropped before the session is freed, and session_mutex_ outlives them.
    session_: *mut tr_session,
    outbuf_: tr_peerIo__PeerBuffer,
    inbuf_: tr_peerIo__PeerBuffer,
    info_hash_: tr_sha1_digest_t,
    bandwidth_: Box<tr_bandwidth>,
    socket_: tr_peer_socket,
    outbuf_info_: VecDeque<(usize, bool)>,
    n_decrypt_remain_: Option<usize>,
    filter_: tr_peerIo__Filter,
    // base std::enable_shared_from_this<tr_peerIo> (R4.14): last, as C++ bases are destroyed after members
    weak_this: shim::WeakPtr<tr_peerIo>,
}
//@ upstream: libtransmission/peer-io.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cerrno>
use libc;
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits> // std::underlying_type_t
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::move
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <arpa/inet.h> // ntohl, ntohs
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
// [no-equivalent: already imported]
//|
//| #include <libutp/utp.h>
use tr_libutp_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/bandwidth.h"
// [no-equivalent: already imported]
//| #include "libtransmission/block-info.h" // tr_block_info
// [no-equivalent: already imported]
//| #include "libtransmission/error.h"
// [no-equivalent: already imported]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/peer-io.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/peer-socket.h" // tr_peer_socket, tr_netOpen...
// [no-equivalent: already imported]
//| #include "libtransmission/session.h"
// [no-equivalent: already imported]
//| #include "libtransmission/timer.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h" // for _()
use crate::utils::*;
//|
//| struct sockaddr;
// [no-equivalent: forward declaration]
//|
//| #define tr_logAddErrorIo(io, msg) tr_logAddError(msg, (io)->display_name())
macro_rules! tr_logAddErrorIo {
    ($io:expr, $msg:expr) => { tr_logAddError!($msg, &($io).display_name()) };
}
//| #define tr_logAddWarnIo(io, msg) tr_logAddWarn(msg, (io)->display_name())
macro_rules! tr_logAddWarnIo {
    ($io:expr, $msg:expr) => { tr_logAddWarn!($msg, &($io).display_name()) };
}
//| #define tr_logAddDebugIo(io, msg) tr_logAddDebug(msg, (io)->display_name())
macro_rules! tr_logAddDebugIo {
    ($io:expr, $msg:expr) => { tr_logAddDebug!($msg, &($io).display_name()) };
}
//| #define tr_logAddTraceIo(io, msg) tr_logAddTrace(msg, (io)->display_name())
macro_rules! tr_logAddTraceIo {
    ($io:expr, $msg:expr) => { tr_logAddTrace!($msg, &($io).display_name()) };
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| // Helps us to ignore errors that say "try again later"
//| // since that's what peer-io does by default anyway.
//| [[nodiscard]] constexpr auto can_retry_from_error(int error_code) noexcept
//| {
fn can_retry_from_error(error_code: i32) -> bool {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     return error_code == 0 || error_code == WSAEWOULDBLOCK || error_code == WSAEINTR || error_code == WSAEINPROGRESS;
//| #else
// [no-equivalent: preprocessor directive]
//|     return error_code == 0 || error_code == EAGAIN || error_code == EWOULDBLOCK || error_code == EINTR ||
//|         error_code == EINPROGRESS;
    return error_code == 0 || error_code == libc::EAGAIN || error_code == libc::EWOULDBLOCK || error_code == libc::EINTR || error_code == libc::EINPROGRESS;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| size_t get_desired_output_buffer_size(tr_peerIo const* io, uint64_t now)
//| {
fn get_desired_output_buffer_size(io: &tr_peerIo, now: u64) -> usize {
//|     // this is all kind of arbitrary, but what seems to work well is
//|     // being large enough to hold the next 20 seconds' worth of input,
//|     // or a few blocks, whichever is bigger. OK to tweak this as needed.
//|     static auto constexpr PeriodSecs = uint64_t{ 15U };
    const PeriodSecs: u64 = 15;
//|
//|     // the 3 is an arbitrary number of blocks;
//|     // the .5 is to leave room for protocol messages
//|     static auto constexpr Floor = static_cast<uint64_t>(tr_block_info::BlockSize * 3.5);
    const Floor: u64 = (tr_block_info::BlockSize as f64 * 3.5) as u64;
//|
//|     auto const current_speed = io->get_piece_speed(now, TR_UP);
    let current_speed = io.get_piece_speed(now, TR_UP);
//|     return std::max(Floor, current_speed.base_quantity() * PeriodSecs);
    return std::cmp::max(Floor, current_speed.base_quantity().wrapping_mul(PeriodSecs)) as usize;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| tr_peerIo::tr_peerIo(
//|     tr_session* session,
//|     tr_peer_socket&& socket,
//|     tr_bandwidth* parent_bandwidth,
//|     tr_sha1_digest_t const* info_hash,
//|     bool is_incoming,
//|     bool client_is_seed)
//|     : bandwidth_{ parent_bandwidth }
//|     , info_hash_{ info_hash != nullptr ? *info_hash : tr_sha1_digest_t{} }
//|     , session_{ session }
//|     , flush_outbuf_trigger_{ session->timerMaker().create() }
//|     , client_is_seed_{ client_is_seed }
//|     , is_incoming_{ is_incoming }
//| {
impl tr_peerIo {
    // [deviation: peer_io.128] the weak self-handle comes in here, so the io closures that set_socket builds capture it
    fn new(session: *mut tr_session, socket: tr_peer_socket, parent_bandwidth: Option<&tr_bandwidth>, info_hash: Option<&tr_sha1_digest_t>, is_incoming: bool, client_is_seed: bool, weak_this: &shim::WeakPtr<tr_peerIo>) -> Box<Self> {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            weak_this: weak_this.clone(),
            filter_: Default::default(),
            n_decrypt_remain_: None,
            outbuf_info_: Default::default(),
            socket_: tr_peer_socket::new(),
            bandwidth_: tr_bandwidth::new_shared(parent_bandwidth, false),
            info_hash_: if info_hash.is_some() { *info_hash.unwrap() } else { tr_sha1_digest_t::default() },
            inbuf_: Default::default(),
            outbuf_: Default::default(),
            session_: session,
            can_read_: None,
            did_write_: None,
            got_error_: None,
            user_data_: std::ptr::null_mut(),
            // every TimerMaker (libevent and the test mocks) returns a timer, so the Option of `create` is resolved here, once
            // SAFETY: the caller passes a live session, as upstream.
            flush_outbuf_trigger_: unsafe { (*session).timerMaker().create() }.expect("the timer maker returns a timer"),
            io_watch_: None,
            pending_events_: 0,
            priority_: TR_PRI_NORMAL,
            client_is_seed_: client_is_seed,
            is_incoming_: is_incoming,
            dht_supported_: false,
            extended_protocol_supported_: false,
            fast_extension_supported_: false,
        }));
//|     set_socket(std::move(socket));
        // SAFETY: this_ptr was just allocated by Box::into_raw and is not freed before the end of this constructor; the pointer registered with libevent/libutp is derived from the final allocation (no Box move after set_socket).
        unsafe { (*this_ptr).set_socket(socket); }
//| }
        // SAFETY: this_ptr came from Box::into_raw above and is turned back into the returned Box exactly once.
        unsafe { Box::from_raw(this_ptr) }
    }
}
//|
//| std::shared_ptr<tr_peerIo> tr_peerIo::create(
//|     tr_session* session,
//|     tr_peer_socket&& socket,
//|     tr_bandwidth* parent,
//|     tr_sha1_digest_t const* info_hash,
//|     bool is_incoming,
//|     bool is_seed)
//| {
impl tr_peerIo {
    // INVARIANT: session is live and is locked (unique_lock) for the duration of create().
    pub(crate) fn create(session: *mut tr_session, socket: tr_peer_socket, parent: Option<&tr_bandwidth>, info_hash: Option<&tr_sha1_digest_t>, is_incoming: bool, is_seed: bool) -> shim::SharedPtr<tr_peerIo> {
//|     TR_ASSERT(session != nullptr);
        TR_ASSERT!(!session.is_null());
//|     auto lock = session->unique_lock();
        // [deviation: peer_io.118]
        // SAFETY: the caller passes a live session raw pointer; the mutex pointer is derived from it (not from a reference), so the `&tr_session` call in `new` (`timerMaker`) does not invalidate the guard; the guard is dropped at the end of this function, as upstream (D-081).
        let mut lock = unsafe { tr_session::unique_lock(session) };
//|
//|     auto const io = std::shared_ptr<tr_peerIo>{
//|         new tr_peerIo{ session, std::move(socket), parent, info_hash, is_incoming, is_seed }
//|     };
        // [deviation: peer_io.101]
        // weak_this, the bandwidth's peer link and the flush callback are set while the object is built
        // (`Arc::new_cyclic`; UNS-04), so none of them needs a raw write into the finished pointer.
        let mut bandwidth_ptr: *mut tr_bandwidth = std::ptr::null_mut();
        let io = shim::SharedPtr::from_box_cyclic(|weak_this| {
            // [deviation: peer_io.128] weak_this is stored by `new`, before its set_socket
            let mut b = tr_peerIo::new(session, socket, parent, info_hash, is_incoming, is_seed, weak_this);
//|     io->bandwidth().set_peer(io);
            b.bandwidth__2().set_peer(weak_this.clone());
//|     io->flush_outbuf_trigger_->set_callback(
//|         [weak = io->weak_from_this()]
            // SAFETY: AssertSend of a weak handle, the argument of the IoWatch pair in `open_socket` (AssertSend of self.weak_this): a WeakPtr's operations are the atomic counts of Arc/Weak, the flush closure runs on the loop thread only and every deref of the io goes through a successful lock() there, and a drop on any thread is an atomic decrement that frees only the Arc block. WeakPtr<tr_peerIo> is not Send by itself (tr_peerIo is not Send + Sync), hence the wrapper. [deviation: timer.002] BUG-95
            let weak = unsafe { shim::AssertSend::new(weak_this.clone()) };
//|         {
            let flush_cb: Box<dyn FnMut() + Send> = Box::new(move || {
//|             // https://github.com/transmission/transmission/issues/7307
//|             static auto constexpr MinPayloadSize = 128U;
                const MinPayloadSize: u32 = 128;
//|
//|             if (auto const ptr = weak.lock())
//|             {
                { let ptr = (*weak).lock(); if ptr.is_some() {
//|                 if (ptr->outbuf_.size() >= MinPayloadSize)
//|                 {
                    // SAFETY: ptr keeps the object alive for the duration of the call, as upstream.
                    if unsafe { (*ptr.get()).outbuf_.size() } >= MinPayloadSize as usize {
//|                     ptr->try_write(SIZE_MAX);
                        // SAFETY: ptr keeps the object alive for the duration of the call, as upstream (re-entrant: stays raw, UNS-04).
                        unsafe { tr_peerIo::try_write(ptr.get(), usize::MAX); }
//|                 }
                    }
//|             }
                } }
//|         });
            });
            b.flush_outbuf_trigger_.set_callback(flush_cb);
            bandwidth_ptr = b.bandwidth__2();
            b
        });
//|     tr_logAddTraceIo(io, fmt::format("bandwidth is {}; its parent is {}", fmt::ptr(&io->bandwidth()), fmt::ptr(parent)));
        // SAFETY: io owns the live object built above.
        let io_ref = unsafe { &*io.get() };
        // [deviation: peer_io.102]
        tr_logAddTraceIo!(io_ref, bformat!("bandwidth is {:p}; its parent is {:p}", bandwidth_ptr, parent.map_or(std::ptr::null(), |p| p as *const tr_bandwidth)));
//|     return io;
        return io;
//| }
    }
}
//|
//| std::shared_ptr<tr_peerIo> tr_peerIo::new_incoming(tr_session* session, tr_bandwidth* parent, tr_peer_socket socket)
//| {
impl tr_peerIo {
    pub fn new_incoming(session: *mut tr_session, parent: Option<&tr_bandwidth>, socket: tr_peer_socket) -> shim::SharedPtr<tr_peerIo> {
//|     TR_ASSERT(session != nullptr);
        TR_ASSERT!(!session.is_null());
//|     return tr_peerIo::create(session, std::move(socket), parent, nullptr, true, false);
        return tr_peerIo::create(session, socket, parent, None, true, false);
//| }
    }
}
//|
//| std::shared_ptr<tr_peerIo> tr_peerIo::new_outgoing(
//|     tr_session* session,
//|     tr_bandwidth* parent,
//|     tr_socket_address const& socket_address,
//|     tr_sha1_digest_t const& info_hash,
//|     bool client_is_seed,
//|     bool utp)
//| {
impl tr_peerIo {
    /// # Safety
    /// `session` must point to a live `tr_session` for the call (and the io's life, as upstream).
    // SAFETY: the contract is the `# Safety` section above
    pub unsafe fn new_outgoing(session: *mut tr_session, parent: Option<&tr_bandwidth>, socket_address: &tr_socket_address, info_hash: &tr_sha1_digest_t, client_is_seed: bool, utp: bool) -> shim::SharedPtr<tr_peerIo> {
//|     TR_ASSERT(session != nullptr);
        TR_ASSERT!(!session.is_null());
//|     TR_ASSERT(socket_address.is_valid());
        TR_ASSERT!(socket_address.is_valid());
//|     TR_ASSERT(!std::empty(session->preferred_transports()));
        // SAFETY: the caller passes a live session; the list is copied out once, so no reference into the session is held across the get_socket calls below, which make `&mut tr_session` (R4.16).
        let preferred_transports: Vec<tr_preferred_transport> = unsafe { (*session).preferred_transports().clone() };
        TR_ASSERT!(!preferred_transports.is_empty());
//|
//|     // N.B. This array needs to be kept in the same order as
//|     // the tr_preferred_transport enum.
//|     auto const get_socket = std::array<std::function<tr_peer_socket()>, TR_NUM_PREFERRED_TRANSPORT>{
//|         [&]() -> tr_peer_socket
//|         {
        let get_socket__0: Box<dyn FnMut() -> tr_peer_socket + '_> = Box::new(|| -> tr_peer_socket {
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|             if (utp)
//|             {
            if utp {
//|                 auto* const sock = utp_create_socket(session->utp_context);
                // SAFETY: session is a live tr_session and utp_context is its libutp context.
                let sock = unsafe { utp_create_socket((*session).utp_context) };
//|                 auto const [ss, sslen] = socket_address.to_sockaddr();
                let (ss, sslen) = socket_address.to_sockaddr__2();
//|                 if (utp_connect(sock, reinterpret_cast<sockaddr const*>(&ss), sslen) == 0)
//|                 {
                // [deviation: peer_io.104]
                // SAFETY: sock is the live socket just created and ss/sslen describe the address; the cast only changes the pointer type.
                if unsafe { utp_connect(sock, &ss as *const libc::sockaddr_storage as *const tr_libutp_sys::sockaddr, sslen) } == 0 {
//|                     return { socket_address, sock };
                    return tr_peer_socket::new__3(socket_address, sock);
//|                 }
                }
//|             }
            }
//| #endif
// [no-equivalent: preprocessor directive]
//|             return {};
            return tr_peer_socket::new();
//|         },
        });
//|         [&]() -> tr_peer_socket
//|         {
        let get_socket__1: Box<dyn FnMut() -> tr_peer_socket + '_> = Box::new(|| -> tr_peer_socket {
//|             if (auto sock = tr_net_open_peer_socket(session, socket_address, client_is_seed); is_valid_socket(sock))
//|             {
            // SAFETY: session is a live tr_session, as upstream; this one shared reference serves both calls (both only read the session; RW-19d).
            let session = unsafe { &*session };
            { let sock = tr_net_open_peer_socket(session, socket_address, client_is_seed); if is_valid_socket(sock) {
//|                 return { session, socket_address, sock };
                return tr_peer_socket::new__2(session, socket_address, sock);
//|             }
            } }
//|             return {};
            return tr_peer_socket::new();
//|         }
        });
//|     };
        // [deviation: peer_io.103]
        let mut get_socket: [Box<dyn FnMut() -> tr_peer_socket + '_>; TR_NUM_PREFERRED_TRANSPORT.0 as usize] = [get_socket__0, get_socket__1];
//|
//|     for (auto const& transport : session->preferred_transports())
//|     {
        // [deviation: peer_io.117]
        // UNS-09a: iterates the copy taken above (no unsafe re-read of the session per element).
        for transport in preferred_transports.iter().copied() {
//|         if (auto sock = get_socket[transport](); sock.is_valid())
//|         {
            { let mut sock = (get_socket[transport.0 as usize])(); if sock.is_valid() {
//|             return tr_peerIo::create(session, std::move(sock), parent, &info_hash, false, client_is_seed);
                return tr_peerIo::create(session, sock, parent, Some(info_hash), false, client_is_seed);
//|         }
            } }
//|     }
        }
//|
//|     return {};
        return shim::SharedPtr::null();
//| }
    }
}
//|
//| tr_peerIo::~tr_peerIo()
//| {
impl Drop for tr_peerIo {
    fn drop(&mut self) {
//|     auto const lock = session_->unique_lock();
        // [deviation: peer_io.119]
        // SAFETY: session_ is the live session raw pointer that outlives this object, as upstream; the mutex pointer is derived from it, not from a reference (D-081).
        // [deviation: peer_io.129]
        let lock = unsafe { tr_session::unique_lock(self.session_) };
//|
//|     clear_callbacks();
        self.clear_callbacks();
//|     tr_logAddTraceIo(this, "in tr_peerIo destructor");
        // [deviation: peer_io.113]
        tr_logAddTraceIo!(self, b"in tr_peerIo destructor".to_vec());
//|     event_disable(EV_READ | EV_WRITE);
        self.event_disable((EV_READ | EV_WRITE) as i16);
//|     close();
        self.close();
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerIo::set_socket(tr_peer_socket socket_in)
//| {
impl tr_peerIo {
    pub fn set_socket(&mut self, socket_in: tr_peer_socket) {
//|     close(); // tear down the previous socket, if any
        self.close();
//|
//|     socket_ = std::move(socket_in);
        // UNS-09a: a plain move: the old socket (already closed above) drops here.
        self.socket_ = socket_in;
//|
//|     if (socket_.is_tcp())
//|     {
        if let Some(tcp) = self.socket_.handle.tcp() {
//|         event_read_.reset(event_new(session_->event_base(), socket_.handle.tcp, EV_READ, &tr_peerIo::event_read_cb, this));
//|         event_write_.reset(event_new(session_->event_base(), socket_.handle.tcp, EV_WRITE, &tr_peerIo::event_write_cb, this));
            // [deviation: peer_io.123] the two non-persistent libevent events are one io source on the base's mio bridge,
            // armed per direction by event_enable / event_disable; nothing is armed here, as event_new adds nothing
            // [deviation: peer_io.127] the closures capture the weak self-handle (not `this`) and hold a strong reference
            // for the whole callback (io_closure_call): a drop on another thread and a running callback never overlap
            // (UB-peer_io-002). close() and so this function's own close() run on the loop thread only (callers: peer_mgr,
            // handshake, the io's own callbacks; RW-31c design sec. 3.3.3 and 3.3.5), so the wait in IoWatch's drop is
            // never reached there; a drop on another thread (handshake_test) waits only for a short lock-free closure.
            // RW-31f S4c (design r4 sec. 2.7): the session's base by the session loop registry; null on a miss (no watch)
            let base = crate::session_thread::SessionLoops::event_base(self.session_ as usize);
            // SAFETY: AssertSend of the two weak handles: a WeakPtr's operations are the atomic counts of Arc/Weak; the
            // closures run on the loop thread only and every deref of the io goes through a successful upgrade there
            // (io_closure_call); a closure may be dropped on any thread (dispatch's clone or remove_io), and dropping a
            // Weak is an atomic decrement that frees only the Arc block, whose io was dropped when the strong count reached
            // 0. WeakPtr<tr_peerIo> is not Send by itself (tr_peerIo is not Send + Sync), hence the wrapper.
            let (weak_r, weak_w) = unsafe { (shim::AssertSend::new(self.weak_this.clone()), shim::AssertSend::new(self.weak_this.clone())) };
            self.io_watch_ = crate::timer_ev::IoWatch::new(
                base,
                tcp,
                Box::new(move |fd| tr_peerIo::io_closure_call(&weak_r, fd, true)),
                Box::new(move |fd| tr_peerIo::io_closure_call(&weak_w, fd, false)),
            );
//|     }
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     else if (socket_.is_utp())
//|     {
        } else if let Some(utp) = self.socket_.handle.utp() {
//|         utp_set_userdata(socket_.handle.utp, this);
            // SAFETY: utp is the live UTP socket just stored; the libutp callbacks only read the userdata back while this object is alive.
            unsafe { utp_set_userdata(utp.as_ptr(), self as *mut Self as *mut c_void) };
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//|     else
//|     {
        } else {
//|         TR_ASSERT_MSG(false, "unsupported peer socket type");
            TR_ASSERT_MSG!(false, b"unsupported peer socket type");
//|     }
        }
//| }
    }
}
// [deviation: peer_io.127] the body of the two bridge io closures of set_socket: upgrade the weak self-handle before any
// deref; a failed upgrade (the io is being dropped, on any thread) returns without touching it. The strong reference is
// held across the callback and dropped as the last step, so when it is the last one the io's Drop runs here, on the loop
// thread, inside the running window of its own closure (remove_io then does not wait). The upstream keep_alive of
// can_read_wrapper / did_write_wrapper (shared_from_this) stays; on the TCP path this one is the outer reference.
impl tr_peerIo {
    fn io_closure_call(weak: &shim::WeakPtr<tr_peerIo>, fd: crate::shim::sys::evutil_socket_t, is_read: bool) {
        let strong = weak.lock();
        if strong.is_null() {
            #[cfg(test)]
            RW31C_IO_CLOSURE_BRANCHES.with(|c| c.set([c.get()[0] + 1, c.get()[1]]));
            return;
        }
        // SAFETY: strong keeps the io alive for the whole call; the callee may free it only by dropping other references
        // (this one stays until the drop below), and it runs on the loop thread, as libevent's callback did.
        unsafe {
            if is_read {
                tr_peerIo::event_read_cb(fd, strong.get());
            } else {
                tr_peerIo::event_write_cb(fd, strong.get());
            }
        }
        #[cfg(test)]
        let last = strong.use_count() == 1;
        drop(strong);
        // only a counter of this thread is touched after the drop, never the io
        #[cfg(test)]
        if last {
            RW31C_IO_CLOSURE_BRANCHES.with(|c| c.set([c.get()[0], c.get()[1] + 1]));
        }
    }
    // test hook (RW-31c design r4, sec. 3.3.6): per loop thread, how often an io closure found the io gone (failed upgrade,
    // [0]) and how often it held the last reference across the callback, so the io's Drop ran inside it ([1])
    #[cfg(test)]
    pub(crate) fn rw31c_io_closure_branches_for_test() -> [usize; 2] {
        RW31C_IO_CLOSURE_BRANCHES.with(|c| c.get())
    }
    // test hook: the bridge io source of a TCP io (None for uTP or after close)
    #[cfg(test)]
    pub(crate) fn io_watch_for_test(&self) -> Option<&crate::timer_ev::IoWatch> {
        self.io_watch_.as_ref()
    }
}
#[cfg(test)]
thread_local! {
    static RW31C_IO_CLOSURE_BRANCHES: std::cell::Cell<[usize; 2]> = const { std::cell::Cell::new([0, 0]) };
}
//|
//| void tr_peerIo::close()
//| {
impl tr_peerIo {
    fn close(&mut self) {
//|     socket_.close();
//|     event_write_.reset();
//|     event_read_.reset();
        // [deviation: peer_io.126] the bridge watch is dropped (deregistered) BEFORE the socket is closed, so the epoll DEL
        // runs while the fd number still names this file (a duplicate held by a spawned child would keep a stale entry)
        self.io_watch_ = None;
        self.socket_.close();
//|     inbuf_.clear();
        self.inbuf_.clear();
//|     outbuf_.clear();
        self.outbuf_.clear();
//|     outbuf_info_.clear();
        self.outbuf_info_.clear();
//|     encrypt_disable();
        self.encrypt_disable();
//|     decrypt_disable();
        self.decrypt_disable(0);
//| }
    }
}
//|
//| void tr_peerIo::clear()
//| {
impl tr_peerIo {
    pub fn clear(&mut self) {
//|     clear_callbacks();
        self.clear_callbacks();
//|     set_enabled(TR_UP, false);
        self.set_enabled(TR_UP, false);
//|     set_enabled(TR_DOWN, false);
        self.set_enabled(TR_DOWN, false);
//|     close();
        self.close();
//| }
    }
}
//|
//| bool tr_peerIo::reconnect()
//| {
impl tr_peerIo {
    pub fn reconnect(&mut self) -> bool {
//|     TR_ASSERT(!is_incoming());
        TR_ASSERT!(!self.is_incoming());
//|     if (!session_->allowsTCP())
//|     {
        // SAFETY: session_ is the live session.
        if !(unsafe { (*self.session_).allowsTCP() }) {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto const pending_events = pending_events_;
        let pending_events = self.pending_events_;
//|     event_disable(EV_READ | EV_WRITE);
        self.event_disable((EV_READ | EV_WRITE) as i16);
//|
//|     close();
        self.close();
//|
//|     auto const s = tr_net_open_peer_socket(session_, socket_address(), client_is_seed());
        // SAFETY: session_ is the live session; this one shared reference serves the open and the new socket below (both only read the session; RW-19d).
        let session = unsafe { &*self.session_ };
        let s = tr_net_open_peer_socket(session, self.socket_address(), self.client_is_seed());
//|     if (!is_valid_socket(s))
//|     {
        if !is_valid_socket(s) {
//|         return false;
            return false;
//|     }
        }
//|     set_socket({ session_, socket_address(), s });
        let socket = tr_peer_socket::new__2(session, self.socket_address(), s);
        self.set_socket(socket);
//|
//|     event_enable(pending_events);
        self.event_enable(pending_events);
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerIo::did_write_wrapper(size_t bytes_transferred)
//| {
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across did_write_, which may re-enter it and change outbuf_info_ (D-075(e))
    unsafe fn did_write_wrapper(this: *mut tr_peerIo, mut bytes_transferred: usize) {
//|     auto const keep_alive = shared_from_this();
        // [deviation: peer_io.127] on the TCP write callback path the bridge io closure already holds the outer reference
        // SAFETY: `(*this).weak_this.lock()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        let keep_alive = unsafe { (*this).weak_this.lock() };
//|     auto const now = tr_time_msec();
        let now = tr_time_msec();
//|
//|     if (bytes_transferred > 0U)
//|     {
        if bytes_transferred > 0 {
//|         bandwidth().notify_bandwidth_consumed(TR_UP, bytes_transferred, false, now);
            // SAFETY: `(*this).bandwidth__2().notify_bandwidth_consumed(TR_UP, bytes_trans...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
            unsafe { (*this).bandwidth__2().notify_bandwidth_consumed(TR_UP, bytes_transferred, false, now) };
//|     }
        }
//|
//|     while (bytes_transferred > 0U && !std::empty(outbuf_info_))
//|     {
        // SAFETY: `(*this).outbuf_info_.is_empty()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        while bytes_transferred > 0 && !unsafe { (*this).outbuf_info_.is_empty() } {
//|         auto& [n_bytes_left, is_piece_data] = outbuf_info_.front();
// [no-equivalent: alias of outbuf_info_.front(); each use reads (*this).outbuf_info_.front()]
//|         auto const payload = std::min(n_bytes_left, bytes_transferred);
            // SAFETY: `(*this).outbuf_info_.front().unwrap().0`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            let payload = std::cmp::min(unsafe { (*this).outbuf_info_.front().unwrap().0 }, bytes_transferred);
//|
//|         if (is_piece_data)
//|         {
            // SAFETY: `(*this).outbuf_info_.front().unwrap().1`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            if unsafe { (*this).outbuf_info_.front().unwrap().1 } {
//|             bandwidth().notify_bandwidth_consumed(TR_UP, payload, true, now);
                // SAFETY: `(*this).bandwidth__2().notify_bandwidth_consumed(TR_UP, payload, tr...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
                unsafe { (*this).bandwidth__2().notify_bandwidth_consumed(TR_UP, payload, true, now) };
//|         }
            }
//|
//|         if (did_write_ != nullptr)
//|         {
            // SAFETY: `(*this).did_write_.is_some()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            if unsafe { (*this).did_write_.is_some() } {
//|             did_write_(this, payload, is_piece_data, user_data_);
                // SAFETY: [1/3] `(*this).did_write_.unwrap()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
                // SAFETY: [2/3] `(*this).outbuf_info_.front().unwrap().1`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
                // SAFETY: [3/3] `(*this).user_data_`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
                (unsafe { (*this).did_write_.unwrap() })(this, payload, unsafe { (*this).outbuf_info_.front().unwrap().1 }, unsafe { (*this).user_data_ });
//|         }
            }
//|
//|         bytes_transferred -= payload;
            bytes_transferred = bytes_transferred.wrapping_sub(payload);
//|         n_bytes_left -= payload;
            // [deviation: peer_io.130] did_write_ may have emptied outbuf_info_ (upstream's `n_bytes_left` reference would dangle: UB, BUG-97); the front is read again and the loop ends when it is gone
            // SAFETY: `(*this).outbuf_info_.front_mut()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held; the `&mut` to the front element ends with the next line, before any callback.
            let Some(front) = (unsafe { (*this).outbuf_info_.front_mut() }) else { break; };
            front.0 = front.0.wrapping_sub(payload);
//|         if (n_bytes_left == 0U)
//|         {
            // SAFETY: `(*this).outbuf_info_.front().unwrap().0`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            if unsafe { (*this).outbuf_info_.front().unwrap().0 } == 0 {
//|             outbuf_info_.pop_front();
                // SAFETY: `(*this).outbuf_info_.pop_front()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
                unsafe { (*this).outbuf_info_.pop_front() };
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| size_t tr_peerIo::try_write(size_t max)
//| {
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across call_error_callback and did_write_wrapper, whose owner callbacks can re-enter or free it (D-075(e))
    unsafe fn try_write(this: *mut tr_peerIo, mut max: usize) -> usize {
//|     static auto constexpr Dir = TR_UP;
        const Dir: tr_direction = TR_UP;
//|
//|     if (max == 0U)
//|     {
        if max == 0 {
//|         return {};
            return 0usize;
//|     }
        }
//|
//|     auto& buf = outbuf_;
// [no-equivalent: alias of outbuf_; each use reads (*this).outbuf_]
//|     max = std::min(max, std::size(buf));
        // SAFETY: `(*this).outbuf_.size()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        max = std::cmp::min(max, unsafe { (*this).outbuf_.size() });
//|     max = bandwidth().clamp(Dir, max);
        // SAFETY: `(*this).bandwidth__2().clamp(Dir, max)`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
        max = unsafe { (*this).bandwidth__2().clamp(Dir, max) };
//|     if (max == 0U)
//|     {
        if max == 0 {
//|         set_enabled(Dir, false);
            // SAFETY: `(*this).set_enabled(Dir, false)`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
            unsafe { (*this).set_enabled(Dir, false) };
//|         return {};
            return 0usize;
//|     }
        }
//|
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     auto const n_written = socket_.try_write(buf, max, &error);
        // UNS-09a: try_write returns Result (see peer_socket.rs); Err carries the error and a count of 0.
        // SAFETY: `(*this).socket_.try_write(&mut (*this).outbuf_, max)`: `this` is live (fn contract); socket_ and outbuf_ are disjoint fields of the live io; no reference to the whole object.
        let n_written = match unsafe { (*this).socket_.try_write(&mut (*this).outbuf_, max) } { Ok(n) => n, Err(e) => { error = e; 0 } };
//|     // enable further writes if there's more data to write
//|     set_enabled(Dir, !std::empty(buf) && (!error || can_retry_from_error(error.code())));
        // SAFETY: `(*this).set_enabled(Dir, !(*this).outbuf_.empty() && (!error.operat...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
        unsafe { (*this).set_enabled(Dir, !(*this).outbuf_.empty() && (!error.operator_bool() || can_retry_from_error(error.code()))) };
//|
//|     if (error)
//|     {
        if error.operator_bool() {
//|         if (!can_retry_from_error(error.code()))
//|         {
            if !can_retry_from_error(error.code()) {
//|             tr_logAddTraceIo(
//|                 this,
//|                 fmt::format("try_write err: wrote:{}, errno:{} ({})", n_written, error.code(), error.message()));
                // [deviation: peer_io.105]
                // SAFETY: `tr_logAddTraceIo!((*this), bformat!("try_write err: wrote:{}, errno...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
                unsafe { tr_logAddTraceIo!((*this), bformat!("try_write err: wrote:{}, errno:{} ({})", n_written, error.code(), shim::B(error.message()))) };
//|             call_error_callback(error);
                // SAFETY: `Self::call_error_callback(this, &error)`: call_error_callback needs a live tr_peerIo and no `&mut` to the whole object across the owner callback; `this` is live (fn contract) and only field places of it are used.
                unsafe { Self::call_error_callback(this, &error) };
//|         }
            }
//|     }
//|     else if (n_written > 0U)
//|     {
        } else if n_written > 0 {
//|         did_write_wrapper(n_written);
            // SAFETY: `Self::did_write_wrapper(this, n_written)`: did_write_wrapper needs a live tr_peerIo and no `&mut` to the whole object held across did_write_; `this` is live (fn contract) and only field places of it are used.
            unsafe { Self::did_write_wrapper(this, n_written) };
//|     }
        }
//|
//|     return n_written;
        return n_written;
//| }
    }
}
//|
//| void tr_peerIo::event_write_cb([[maybe_unused]] evutil_socket_t fd, short /*event*/, void* vio)
//| {
impl tr_peerIo {
    // [deviation: peer_io.125] called by the bridge io closure (io_closure_call), not by libevent: no `short` argument, and
    // vio is typed
    // SAFETY: the closure passes the io it holds a strong reference to for the whole call, a live tr_peerIo.
    pub unsafe fn event_write_cb(fd: crate::shim::sys::evutil_socket_t, vio: *mut tr_peerIo) {
//|     auto* const io = static_cast<tr_peerIo*>(vio);
        let io = vio;
//|     tr_logAddTraceIo(io, "libevent says this peer socket is ready for writing");
        // [deviation: peer_io.113]
        // SAFETY: `tr_logAddTraceIo!((*io), b"libevent says this peer socket is ready ...`: `io` is live (the bridge closure holds a strong reference, fn contract above); the display_name call takes a short `&tr_peerIo`; no `&mut` to it is live.
        unsafe { tr_logAddTraceIo!((*io), b"libevent says this peer socket is ready for writing".to_vec()) };
//|
//|     TR_ASSERT(io->socket_.is_tcp());
        // SAFETY: `(*io).socket_.is_tcp()`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        TR_ASSERT!(unsafe { (*io).socket_.is_tcp() });
//|     TR_ASSERT(io->socket_.handle.tcp == fd);
        // SAFETY: `(*io).socket_.handle.tcp()`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        TR_ASSERT!(unsafe { (*io).socket_.handle.tcp() } == Some(fd));
//|
//|     io->pending_events_ &= ~EV_WRITE;
        // SAFETY: `(*io).pending_events_ = (((*io).pending_events_ as i32) & !(EV_WRIT...`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        unsafe { (*io).pending_events_ = (((*io).pending_events_ as i32) & !(EV_WRITE as i32)) as i16 };
//|
//|     // Write as much as possible. Since the socket is non-blocking,
//|     // write() will return if it can't write any more without blocking
//|     io->try_write(SIZE_MAX);
        // SAFETY: `tr_peerIo::try_write(io, usize::MAX)`: try_write needs a live tr_peerIo and no `&mut` to the whole object held; `io` is live (the bridge closure holds a strong reference, fn contract).
        unsafe { tr_peerIo::try_write(io, usize::MAX) };
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerIo::can_read_wrapper(size_t bytes_transferred)
//| {
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across can_read_, the parser, which re-enters the object through its own pointer and may free it (D-075(e))
    unsafe fn can_read_wrapper(this: *mut tr_peerIo, bytes_transferred: usize) {
//|     // try to consume the input buffer
//|
//|     if (can_read_ == nullptr)
//|     {
        // SAFETY: `(*this).can_read_.is_none()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        if unsafe { (*this).can_read_.is_none() } {
//|         return;
            return;
//|     }
        }
//|
//|     auto const lock = session_->unique_lock();
        // [deviation: peer_io.120]
        // SAFETY: session_ is the live session raw pointer and outlives the guard; the mutex pointer is derived from it (not from a reference), so the can_read_ callbacks below may reach the session through `&mut` receivers derived from the same raw pointer while it lives (D-080, D-081).
        let lock = unsafe { tr_session::unique_lock((*this).session_) };
//|     auto const keep_alive = shared_from_this();
        // SAFETY: `(*this).weak_this.lock()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        let keep_alive = unsafe { (*this).weak_this.lock() };
//|
//|     auto const now = tr_time_msec();
        let now = tr_time_msec();
//|     auto done = false;
        let mut done = false;
//|     auto err = false;
        let mut err = false;
//|
//|     if (socket_.is_tcp() && bytes_transferred > 0U)
//|     {
        // SAFETY: `(*this).socket_.is_tcp()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        if unsafe { (*this).socket_.is_tcp() } && bytes_transferred > 0 {
//|         bandwidth().notify_bandwidth_consumed(TR_DOWN, bytes_transferred, false, now);
            // SAFETY: `(*this).bandwidth__2().notify_bandwidth_consumed(TR_DOWN, bytes_tra...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
            unsafe { (*this).bandwidth__2().notify_bandwidth_consumed(TR_DOWN, bytes_transferred, false, now) };
//|     }
        }
//|
//|     // In normal conditions, only continue processing if we still have bandwidth
//|     // quota for it.
//|     //
//|     // The read buffer will grow indefinitely if libutp keeps buffering data faster
//|     // than the bandwidth limit allows. To safeguard against that, we keep
//|     // processing if the read buffer is more than twice as large as the target size.
//|     while (!done && !err &&
//|            (socket_.is_tcp() || read_buffer_size() > RcvBuf * 2U || bandwidth().clamp(TR_DOWN, read_buffer_size()) != 0U))
//|     {
        // [deviation: peer_io.106]
        // SAFETY: [1/3] `(*this).socket_.is_tcp()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        // SAFETY: [2/3] `(*this).read_buffer_size()`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
        // SAFETY: [3/3] `(*this).bandwidth().clamp(TR_DOWN, (*this).read_buffer_size())`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
        while !done && !err && (unsafe { (*this).socket_.is_tcp() } || unsafe { (*this).read_buffer_size() } > tr_peerIo::RcvBuf.wrapping_mul(2) || unsafe { (*this).bandwidth().clamp(TR_DOWN, (*this).read_buffer_size()) } != 0) {
//|         auto piece = size_t{};
            let mut piece: usize = 0;
//|         auto const old_size = read_buffer_size();
            // SAFETY: `(*this).read_buffer_size()`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
            let old_size = unsafe { (*this).read_buffer_size() };
//|         auto const read_state = can_read_ != nullptr ? can_read_(this, user_data_, &piece) : ReadState::Err;
            // SAFETY: [1/3] `(*this).can_read_.is_some()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            // SAFETY: [2/3] `(*this).can_read_.unwrap()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            // SAFETY: [3/3] `(*this).user_data_`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            let read_state = if unsafe { (*this).can_read_.is_some() } { unsafe { ((*this).can_read_.unwrap())(this, (*this).user_data_, &mut piece) } } else { ReadState::Err };
//|         auto const used = old_size - read_buffer_size();
            // SAFETY: `(*this).read_buffer_size()`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
            let used = old_size.wrapping_sub(unsafe { (*this).read_buffer_size() });
//|
//|         if (piece > 0U)
//|         {
            if piece > 0 {
//|             bandwidth().notify_bandwidth_consumed(TR_DOWN, piece, true, now);
                // SAFETY: `(*this).bandwidth__2().notify_bandwidth_consumed(TR_DOWN, piece, tr...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
                unsafe { (*this).bandwidth__2().notify_bandwidth_consumed(TR_DOWN, piece, true, now) };
//|         }
            }
//|
//|         if (socket_.is_utp() && used > 0U)
//|         {
            // SAFETY: `(*this).socket_.is_utp()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            if unsafe { (*this).socket_.is_utp() } && used > 0 {
//|             bandwidth().notify_bandwidth_consumed(TR_DOWN, used, false, now);
                // SAFETY: `(*this).bandwidth__2().notify_bandwidth_consumed(TR_DOWN, used, fal...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
                unsafe { (*this).bandwidth__2().notify_bandwidth_consumed(TR_DOWN, used, false, now) };
//|         }
            }
//|
//|         switch (read_state)
//|         {
            match read_state {
//|         case ReadState::Now:
//|         case ReadState::Break:
                ReadState::Now | ReadState::Break => {
//|             if (std::empty(inbuf_))
//|             {
                    // SAFETY: `(*this).inbuf_.empty()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
                    if unsafe { (*this).inbuf_.empty() } {
//|                 done = true;
                        done = true;
//|             }
                    }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|         case ReadState::Later:
                ReadState::Later => {
//|             done = true;
                    done = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|
//|         case ReadState::Err:
                ReadState::Err => {
//|             err = true;
                    err = true;
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
                }
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| size_t tr_peerIo::try_read(size_t max)
//| {
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across call_error_callback and can_read_wrapper, whose owner callbacks can re-enter or free it (D-075(e))
    unsafe fn try_read(this: *mut tr_peerIo, mut max: usize) -> usize {
//|     static auto constexpr Dir = TR_DOWN;
        const Dir: tr_direction = TR_DOWN;
//|
//|     if (max == 0U)
//|     {
        if max == 0 {
//|         return {};
            return 0usize;
//|     }
        }
//|
//|     // Do not write more than the bandwidth allows.
//|     // If there is no bandwidth left available, disable writes.
//|     max = bandwidth().clamp(Dir, max);
        // SAFETY: `(*this).bandwidth__2().clamp(Dir, max)`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
        max = unsafe { (*this).bandwidth__2().clamp(Dir, max) };
//|     if (max == 0U)
//|     {
        if max == 0 {
//|         set_enabled(Dir, false);
            // SAFETY: `(*this).set_enabled(Dir, false)`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
            unsafe { (*this).set_enabled(Dir, false) };
//|         return {};
            return 0usize;
//|     }
        }
//|
//|     auto& buf = inbuf_;
// [no-equivalent: alias of inbuf_; each use reads (*this).inbuf_]
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     auto const n_read = socket_.try_read(buf, max, std::empty(buf), &error);
        // [deviation: peer_io.108]
        // SAFETY: `(*this).inbuf_.empty()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        let buf_is_empty = unsafe { (*this).inbuf_.empty() };
        // UNS-09a: try_read returns Result (see peer_socket.rs); Err carries the error and a count of 0.
        // SAFETY: `(*this).socket_.try_read(&mut (*this).inbuf_, max, buf_is_empty)`: `this` is live (fn contract); socket_ and inbuf_ are disjoint fields of the live io; no reference to the whole object.
        let n_read = match unsafe { (*this).socket_.try_read(&mut (*this).inbuf_, max, buf_is_empty) } { Ok(n) => n, Err(e) => { error = e; 0 } };
//|     set_enabled(Dir, !error || can_retry_from_error(error.code()));
        // SAFETY: `(*this).set_enabled(Dir, !error.operator_bool() || can_retry_from_e...`: `this` is live (fn contract); the call takes a short `&mut tr_peerIo`: no other reference to *this is live and the callee runs no owner callback, so it cannot re-enter through `this`.
        unsafe { (*this).set_enabled(Dir, !error.operator_bool() || can_retry_from_error(error.code())) };
//|
//|     if (error)
//|     {
        if error.operator_bool() {
//|         if (!can_retry_from_error(error.code()))
//|         {
            if !can_retry_from_error(error.code()) {
//|             tr_logAddTraceIo(this, fmt::format("try_read err: n_read:{} errno:{} ({})", n_read, error.code(), error.message()));
                // [deviation: peer_io.107]
                // SAFETY: `tr_logAddTraceIo!((*this), bformat!("try_read err: n_read:{} errno:...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
                unsafe { tr_logAddTraceIo!((*this), bformat!("try_read err: n_read:{} errno:{} ({})", n_read, error.code(), shim::B(error.message()))) };
//|             call_error_callback(error);
                // SAFETY: `Self::call_error_callback(this, &error)`: call_error_callback needs a live tr_peerIo and no `&mut` to the whole object across the owner callback; `this` is live (fn contract) and only field places of it are used.
                unsafe { Self::call_error_callback(this, &error) };
//|         }
            }
//|     }
//|     else if (!std::empty(buf))
//|     {
        // SAFETY: `(*this).inbuf_.empty()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        } else if !unsafe { (*this).inbuf_.empty() } {
//|         can_read_wrapper(n_read);
            // [deviation: peer_io.121]
            // [p6-fix: UB-peer_io-001] decide before the call: for a TCP io (event_read_cb holds no ref, and upstream never touches `this` after can_read_wrapper because the io can destruct inside it) `this` is not read afterwards
            // [deviation: peer_io.127] since RW-31c W3 the bridge io closure around event_read_cb holds a strong reference, so a TCP io stays alive here too; the code is kept unchanged
            // SAFETY: `(*this).socket_.is_utp()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            let utp_io = unsafe { (*this).socket_.is_utp() };
            // [p6-fix: UB-peer_io-001] a uTP io is reached from the bandwidth pulse only; take a ref as utp_on_read does so that `this` stays valid for the call below
            // SAFETY: `(*this).weak_this.lock()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            let keep_alive = if utp_io { unsafe { (*this).weak_this.lock() } } else { shim::SharedPtr::null() };
            // SAFETY: `Self::can_read_wrapper(this, n_read)`: can_read_wrapper needs a live tr_peerIo and no `&mut` to the whole object held across can_read_; `this` is live.
            unsafe { Self::can_read_wrapper(this, n_read) };
            // [p6-fix: UB-peer_io-001] a bandwidth-pulse read of a uTP io consumed inbuf_; tell libutp, as utp_on_read does (otherwise the sender waits out its 15 s zero-window timer); is_utp() is re-checked because can_read_ may have closed the socket
            // utp_io holds, so keep_alive keeps the io alive; is_utp() holds, so handle.utp is the live UTP socket.
            // [p6-fix: BUG-74] test `utp_io` BEFORE reading `*this`: on the TCP path the io may already be freed by can_read_ (the old `.utp().filter(|_| utp_io)` read the handle first: heap-use-after-free)
            // SAFETY: [1/2] `(*this).socket_.handle.utp()`: utp_io holds, so keep_alive keeps this io alive across can_read_wrapper; only a field place of it is used and no `&mut` to the whole object is held.
            // SAFETY: [2/2] `Self::utp_read_drained_after_pulse(utp.as_ptr())`: utp is the live UTP socket just taken from this io's socket handle (`utp.as_ptr()`), as the callee requires.
            if utp_io { if let Some(utp) = unsafe { (*this).socket_.handle.utp() } { unsafe { Self::utp_read_drained_after_pulse(utp.as_ptr()) }; } }
            // [p6-fix: UB-peer_io-001]
            drop(keep_alive);
//|     }
        }
//|
//|     return n_read;
        return n_read;
//| }
    }
}
// [deviation: peer_io.121]
// [p6-fix: UB-peer_io-001] seam for the fix above: the libutp call, or (unit tests only) a per-thread record of the call
impl tr_peerIo {
    // [p6-fix: UB-peer_io-001]
    // SAFETY: `utp` is the live UTP socket of a tr_peerIo (fn contract); test builds only record the pointer.
    unsafe fn utp_read_drained_after_pulse(utp: *mut UTPSocket) {
        #[cfg(test)]
        P6_UTP_READ_DRAINED_AFTER_PULSE.with(|v| v.borrow_mut().push(utp));
        #[cfg(not(test))]
        // SAFETY: `utp_read_drained(utp)`: `utp` is the live UTP socket (given by libutp for this callback, or the fn contract).
        unsafe { utp_read_drained(utp) };
    }
}
// [p6-fix: UB-peer_io-001]
#[cfg(test)]
thread_local! {
    static P6_UTP_READ_DRAINED_AFTER_PULSE: std::cell::RefCell<Vec<*mut UTPSocket>> = const { std::cell::RefCell::new(Vec::new()) };
}
//|
//| void tr_peerIo::event_read_cb([[maybe_unused]] evutil_socket_t fd, short /*event*/, void* vio)
//| {
impl tr_peerIo {
    // [deviation: peer_io.125] called by the bridge io closure (io_closure_call), not by libevent: no `short` argument, and
    // vio is typed
    // SAFETY: the closure passes the io it holds a strong reference to for the whole call, a live tr_peerIo.
    pub unsafe fn event_read_cb(fd: crate::shim::sys::evutil_socket_t, vio: *mut tr_peerIo) {
//|     static auto constexpr MaxLen = RcvBuf;
        const MaxLen: usize = tr_peerIo::RcvBuf;
//|
//|     auto* const io = static_cast<tr_peerIo*>(vio);
        let io = vio;
//|     tr_logAddTraceIo(io, "libevent says this peer socket is ready for reading");
        // [deviation: peer_io.113]
        // SAFETY: `tr_logAddTraceIo!((*io), b"libevent says this peer socket is ready ...`: `io` is live (the bridge closure holds a strong reference, fn contract above); the display_name call takes a short `&tr_peerIo`; no `&mut` to it is live.
        unsafe { tr_logAddTraceIo!((*io), b"libevent says this peer socket is ready for reading".to_vec()) };
//|
//|     TR_ASSERT(io->socket_.is_tcp());
        // SAFETY: `(*io).socket_.is_tcp()`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        TR_ASSERT!(unsafe { (*io).socket_.is_tcp() });
//|     TR_ASSERT(io->socket_.handle.tcp == fd);
        // SAFETY: `(*io).socket_.handle.tcp()`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        TR_ASSERT!(unsafe { (*io).socket_.handle.tcp() } == Some(fd));
//|
//|     io->pending_events_ &= ~EV_READ;
        // SAFETY: `(*io).pending_events_ = (((*io).pending_events_ as i32) & !(EV_READ...`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        unsafe { (*io).pending_events_ = (((*io).pending_events_ as i32) & !(EV_READ as i32)) as i16 };
//|
//|     // if we don't have any bandwidth left, stop reading
//|     auto const n_used = std::size(io->inbuf_);
        // SAFETY: `(*io).inbuf_.size()`: `io` is live (the bridge closure holds a strong reference, fn contract above); only a field place of it is used.
        let n_used = unsafe { (*io).inbuf_.size() };
//|     auto const n_left = n_used >= MaxLen ? 0U : MaxLen - n_used;
        let n_left = if n_used >= MaxLen { 0 } else { MaxLen.wrapping_sub(n_used) };
//|     io->try_read(n_left);
        // SAFETY: `tr_peerIo::try_read(io, n_left)`: try_read needs a live tr_peerIo and no `&mut` to the whole object held; `io` is live (the bridge closure holds a strong reference, fn contract).
        unsafe { tr_peerIo::try_read(io, n_left) };
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerIo::event_enable(short event)
//| {
impl tr_peerIo {
    fn event_enable(&mut self, event: i16) {
//|     TR_ASSERT(session_ != nullptr);
        TR_ASSERT!(!self.session_.is_null());
//|
//|     bool const need_events = socket_.is_tcp();
        let need_events: bool = self.socket_.is_tcp();
//|     TR_ASSERT(!need_events || event_read_);
        // [deviation: peer_io.123]
        TR_ASSERT!(!need_events || self.io_watch_.is_some());
//|     TR_ASSERT(!need_events || event_write_);
        // [deviation: peer_io.123]
        TR_ASSERT!(!need_events || self.io_watch_.is_some());
//|
//|     if ((event & EV_READ) != 0 && (pending_events_ & EV_READ) == 0)
//|     {
        self.poll_event(event, EV_READ as i16, true, need_events);
//|         tr_logAddTraceIo(this, "enabling ready-to-read polling");
//|
//|         if (need_events)
//|         {
//|             event_add(event_read_.get(), nullptr);
//|         }
//|
//|         pending_events_ |= EV_READ;
//|     }
//|
//|     if ((event & EV_WRITE) != 0 && (pending_events_ & EV_WRITE) == 0)
//|     {
        self.poll_event(event, EV_WRITE as i16, true, need_events);
//|         tr_logAddTraceIo(this, "enabling ready-to-write polling");
//|
//|         if (need_events)
//|         {
//|             event_add(event_write_.get(), nullptr);
//|         }
//|
//|         pending_events_ |= EV_WRITE;
//|     }
//| }
    }
}
//|
//| void tr_peerIo::event_disable(short event)
//| {
impl tr_peerIo {
    fn event_disable(&mut self, event: i16) {
//|     bool const need_events = socket_.is_tcp();
        let need_events: bool = self.socket_.is_tcp();
//|     TR_ASSERT(!need_events || event_read_);
        // [deviation: peer_io.123]
        TR_ASSERT!(!need_events || self.io_watch_.is_some());
//|     TR_ASSERT(!need_events || event_write_);
        // [deviation: peer_io.123]
        TR_ASSERT!(!need_events || self.io_watch_.is_some());
//|
//|     if ((event & EV_READ) != 0 && (pending_events_ & EV_READ) != 0)
//|     {
        self.poll_event(event, EV_READ as i16, false, need_events);
//|         tr_logAddTraceIo(this, "disabling ready-to-read polling");
//|
//|         if (need_events)
//|         {
//|             event_del(event_read_.get());
//|         }
//|
//|         pending_events_ &= ~EV_READ;
//|     }
//|
//|     if ((event & EV_WRITE) != 0 && (pending_events_ & EV_WRITE) != 0)
//|     {
        self.poll_event(event, EV_WRITE as i16, false, need_events);
//|         tr_logAddTraceIo(this, "disabling ready-to-write polling");
//|
//|         if (need_events)
//|         {
//|             event_del(event_write_.get());
//|         }
//|
//|         pending_events_ &= ~EV_WRITE;
//|     }
//| }
    }
}
// RS-03: the one body of the four read/write enable/disable blocks above. Starts (`enable`) or stops polling for `flag`
// (EV_READ or EV_WRITE) when `event` names it and the pending state differs, and logs the change.
impl tr_peerIo {
    #[cfg(test)]
    pub fn pending_events(&self) -> i16 {
        self.pending_events_
    }
    fn poll_event(&mut self, event: i16, flag: i16, enable: bool, need_events: bool) {
        let is_pending = (self.pending_events_ & flag) != 0;
        if (event & flag) == 0 || is_pending == enable {
            return;
        }
        let is_read = flag == EV_READ as i16;
        // [deviation: peer_io.113]
        tr_logAddTraceIo!(self, bformat!("{} ready-to-{} polling", if enable { "enabling" } else { "disabling" }, if is_read { "read" } else { "write" }));
        if need_events {
            // [deviation: peer_io.124] event_add / event_del of the direction's event is set_armed of the io source; it
            // never waits (libevent's event_del could block on another thread's running callback of that event)
            if let Some(w) = &self.io_watch_ {
                w.set_armed(if is_read { crate::timer_ev::IO_READ } else { crate::timer_ev::IO_WRITE }, enable);
            }
        }
        if enable {
            self.pending_events_ |= flag;
        } else {
            self.pending_events_ &= !flag;
        }
    }
}
//|
//| void tr_peerIo::set_enabled(tr_direction dir, bool is_enabled)
//| {
impl tr_peerIo {
    pub fn set_enabled(&mut self, dir: tr_direction, is_enabled: bool) {
//|     TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|     short const event = dir == TR_UP ? EV_WRITE : EV_READ;
        let event: i16 = (if dir == TR_UP { EV_WRITE } else { EV_READ }) as i16;
//|
//|     if (is_enabled)
//|     {
        if is_enabled {
//|         event_enable(event);
            self.event_enable(event);
//|     }
//|     else
//|     {
        } else {
//|         event_disable(event);
            self.event_disable(event);
//|     }
        }
//| }
    }
}
//|
//| size_t tr_peerIo::flush(tr_direction dir, size_t limit)
//| {
impl tr_peerIo {
    pub fn flush(&mut self, dir: tr_direction, limit: usize) -> usize {
//|     TR_ASSERT(tr_isDirection(dir));
        TR_ASSERT!(tr_isDirection(dir));
//|
//|     return dir == TR_DOWN ? try_read(limit) : try_write(limit);
        let this: *mut Self = self;
        // [deviation: peer_io.116]
        // SAFETY: `this` is the live object behind `self`; `self` is not used again after this call (D-075(e))
        return unsafe { if dir == TR_DOWN { Self::try_read(this, limit) } else { Self::try_write(this, limit) } };
//| }
    }
}
//|
//| size_t tr_peerIo::flush_outgoing_protocol_msgs()
//| {
impl tr_peerIo {
    pub fn flush_outgoing_protocol_msgs(&mut self) -> usize {
//|     size_t byte_count = 0U;
        let mut byte_count: usize = 0;
//|
//|     /* count up how many bytes are used by non-piece-data messages
//|        at the front of our outbound queue */
//|     for (auto const& [n_bytes, is_piece_data] : outbuf_info_)
//|     {
        for &(n_bytes, is_piece_data) in self.outbuf_info_.iter() {
//|         if (is_piece_data)
//|         {
            if is_piece_data {
//|             break;
                break;
//|         }
            }
//|
//|         byte_count += n_bytes;
            byte_count = byte_count.wrapping_add(n_bytes);
//|     }
        }
//|
//|     return flush(TR_UP, byte_count);
        return self.flush(TR_UP, byte_count);
//| }
    }
}
//|
//| void tr_peerIo::flush_outbuf_soon()
//| {
impl tr_peerIo {
    fn flush_outbuf_soon(&mut self) {
//|     flush_outbuf_trigger_->start_single_shot(std::chrono::milliseconds::zero());
        self.flush_outbuf_trigger_.start_single_shot(milliseconds::zero());
//| }
    }
}
//|
//| void tr_peerIo::write_bytes(void const* bytes, size_t n_bytes, bool is_piece_data)
//| {
impl tr_peerIo {
    pub fn write_bytes(&mut self, bytes: &[u8], is_piece_data: bool) {
        let n_bytes = bytes.len();
//|     if (n_bytes == 0U)
//|     {
        if n_bytes == 0 {
//|         return;
            return;
//|     }
        }
//|
//|     outbuf_info_.emplace_back(n_bytes, is_piece_data);
        self.outbuf_info_.push_back((n_bytes, is_piece_data));
//|
//|     auto [resbuf, reslen] = outbuf_.reserve_space(n_bytes);
        let resbuf = self.outbuf_.reserve_slice(n_bytes);
//|     filter_.encrypt(reinterpret_cast<std::byte const*>(bytes), n_bytes, resbuf);
        self.filter_.encrypt(bytes, resbuf);
//|     outbuf_.commit_space(n_bytes);
        self.outbuf_.commit_space(n_bytes);
//|
//|     flush_outbuf_soon();
        self.flush_outbuf_soon();
//| }
    }
}
//|
//| // ---
//|
//| size_t tr_peerIo::get_write_buffer_space(uint64_t now) const noexcept
//| {
impl tr_peerIo {
    pub fn get_write_buffer_space(&self, now: u64) -> usize {
//|     size_t const desired_len = get_desired_output_buffer_size(this, now);
        let desired_len: usize = get_desired_output_buffer_size(self, now);
//|     size_t const current_len = std::size(outbuf_);
        let current_len: usize = self.outbuf_.size();
//|     return desired_len > current_len ? desired_len - current_len : 0U;
        return if desired_len > current_len { desired_len.wrapping_sub(current_len) } else { 0 };
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerIo::read_bytes(void* bytes, size_t n_bytes)
//| {
impl tr_peerIo {
    // Slice API (BUG-08): reads min(bytes.len(), buffered) bytes into the front of `bytes`.
    pub fn read_bytes(&mut self, bytes: &mut [u8]) {
        let n_bytes = bytes.len();
        self.read_bytes_impl(Some(bytes), n_bytes);
    }
    // The upstream read_bytes(nullptr, n): consume n bytes without keeping them.
    pub fn drain(&mut self, n_bytes: usize) {
        self.read_bytes_impl(None, n_bytes);
    }
    // Decrypts the first n bytes of inbuf_ into the front of `walk` (or skips the keystream for None) and drains them.
    fn decrypt_front(&mut self, walk: &mut Option<&mut [u8]>, n: usize) {
        match walk.take() {
            Some(out) => {
                let (head, tail) = out.split_at_mut(n);
                self.filter_.decrypt(&self.inbuf_.to_string_view()[..n], head);
                *walk = Some(tail);
            }
            None => self.filter_.decrypt_skip(n),
        }
        self.inbuf_.drain(n);
    }
    fn read_bytes_impl(&mut self, mut walk: Option<&mut [u8]>, mut n_bytes: usize) {
//|     auto walk = reinterpret_cast<std::byte*>(bytes);
//|     n_bytes = std::min(n_bytes, std::size(inbuf_));
        n_bytes = std::cmp::min(n_bytes, self.inbuf_.size());
//|     if (n_decrypt_remain_)
//|     {
        if self.n_decrypt_remain_.is_some() {
//|         if (auto& n_remain = *n_decrypt_remain_; n_remain <= n_bytes)
//|         {
            { if self.n_decrypt_remain_.unwrap() <= n_bytes {
//|             filter_.decrypt(std::data(inbuf_), n_remain, walk);
                self.decrypt_front(&mut walk, self.n_decrypt_remain_.unwrap());
//|             inbuf_.drain(n_remain);
//|             if (walk != nullptr)
//|             {
//|                 walk += n_remain;
                // walk is advanced past the n_remain bytes inside decrypt_front
//|             }
//|             n_bytes -= n_remain;
                n_bytes = n_bytes.wrapping_sub(self.n_decrypt_remain_.unwrap());
//|             filter_.decrypt_disable();
                self.filter_.decrypt_disable();
//|             n_decrypt_remain_.reset();
                self.n_decrypt_remain_ = None;
//|         }
//|         else
//|         {
            } else {
//|             n_remain -= n_bytes;
                *self.n_decrypt_remain_.as_mut().unwrap() = self.n_decrypt_remain_.unwrap().wrapping_sub(n_bytes);
//|         }
            } }
//|     }
        }
//|     filter_.decrypt(std::data(inbuf_), n_bytes, walk);
        self.decrypt_front(&mut walk, n_bytes);
//|     inbuf_.drain(n_bytes);
//| }
    }
}
// RS-03: the Option forms of read_uint8/16/32 (network byte order). `None` and nothing consumed when fewer than N bytes are buffered
// (the callers all check read_buffer_size() first, so this is the guarded path of the C++).
impl tr_peerIo {
    fn read_be<const N: usize>(&mut self) -> Option<[u8; N]> {
        if self.read_buffer_size() < N {
            return None;
        }
        let mut raw = [0u8; N];
        self.read_bytes(&mut raw);
        Some(raw)
    }
    pub fn read_u8(&mut self) -> Option<u8> {
        self.read_be::<1>().map(|b| b[0])
    }
    pub fn read_u16(&mut self) -> Option<u16> {
        self.read_be::<2>().map(u16::from_be_bytes)
    }
    pub fn read_u32(&mut self) -> Option<u32> {
        self.read_be::<4>().map(u32::from_be_bytes)
    }
}
//|
//| void tr_peerIo::read_uint16(uint16_t* setme)
//| {
impl tr_peerIo {
    pub fn read_uint16(&mut self, setme: &mut u16) {
//|     auto tmp = uint16_t{};
        let mut raw = [0u8; 2];
//|     read_bytes(&tmp, sizeof(tmp));
        self.read_bytes(&mut raw);
//|     *setme = ntohs(tmp);
        // the bytes read are the network-order value; a short buffer consumes what is there and zero-pads (as before RS-03)
        *setme = u16::from_be_bytes(raw);
//| }
    }
}
//|
//| void tr_peerIo::read_uint32(uint32_t* setme)
//| {
impl tr_peerIo {
    pub fn read_uint32(&mut self, setme: &mut u32) {
//|     auto tmp = uint32_t{};
        let mut raw = [0u8; 4];
//|     read_bytes(&tmp, sizeof(tmp));
        self.read_bytes(&mut raw);
//|     *setme = ntohl(tmp);
        // the bytes read are the network-order value; a short buffer consumes what is there and zero-pads (as before RS-03)
        *setme = u32::from_be_bytes(raw);
//| }
    }
}
//|
//| // --- UTP
//|
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|
//| void tr_peerIo::on_utp_state_change(int state)
//| {
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across try_write and call_error_callback, whose owner callbacks can re-enter or free it (D-075(e))
    unsafe fn on_utp_state_change(this: *mut tr_peerIo, state: i32) {
//|     if (state == UTP_STATE_CONNECT)
//|     {
        if state == UTP_STATE_CONNECT as i32 {
//|         tr_logAddTraceIo(this, "utp_on_state_change -- changed to connected");
            // [deviation: peer_io.113]
            // SAFETY: `tr_logAddTraceIo!((*this), b"utp_on_state_change -- changed to conn...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
            unsafe { tr_logAddTraceIo!((*this), b"utp_on_state_change -- changed to connected".to_vec()) };
//|     }
//|     else if (state == UTP_STATE_WRITABLE)
//|     {
        } else if state == UTP_STATE_WRITABLE as i32 {
//|         tr_logAddTraceIo(this, "utp_on_state_change -- changed to writable");
            // [deviation: peer_io.113]
            // SAFETY: `tr_logAddTraceIo!((*this), b"utp_on_state_change -- changed to writ...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
            unsafe { tr_logAddTraceIo!((*this), b"utp_on_state_change -- changed to writable".to_vec()) };
//|
//|         if ((pending_events_ & EV_WRITE) != 0)
//|         {
            // SAFETY: `(*this).pending_events_`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
            if ((unsafe { (*this).pending_events_ } as i32) & (EV_WRITE as i32)) != 0 {
//|             try_write(SIZE_MAX);
                // SAFETY: `Self::try_write(this, usize::MAX)`: try_write needs a live tr_peerIo and no `&mut` to the whole object held; `this` is live.
                unsafe { Self::try_write(this, usize::MAX) };
//|         }
            }
//|     }
//|     else if (state == UTP_STATE_EOF)
//|     {
        } else if state == UTP_STATE_EOF as i32 {
//|         auto error = tr_error{};
            let mut error = tr_error::new();
//|         error.set_from_errno(ENOTCONN);
            error.set_from_errno(libc::ENOTCONN);
//|         call_error_callback(error);
            // SAFETY: `Self::call_error_callback(this, &error)`: call_error_callback needs a live tr_peerIo and no `&mut` to the whole object across the owner callback; `this` is live (fn contract) and only field places of it are used.
            unsafe { Self::call_error_callback(this, &error) };
//|     }
//|     else if (state == UTP_STATE_DESTROYING)
//|     {
        } else if state == UTP_STATE_DESTROYING as i32 {
//|         tr_logAddErrorIo(this, "Impossible state UTP_STATE_DESTROYING");
            // [deviation: peer_io.113]
            // SAFETY: `tr_logAddErrorIo!((*this), b"Impossible state UTP_STATE_DESTROYING"...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
            unsafe { tr_logAddErrorIo!((*this), b"Impossible state UTP_STATE_DESTROYING".to_vec()) };
//|     }
//|     else
//|     {
        } else {
//|         tr_logAddErrorIo(this, fmt::format(fmt::runtime(_("Unknown state: {state}")), fmt::arg("state", state)));
            // [deviation: peer_io.109]
            // SAFETY: `tr_logAddErrorIo!((*this), shim::fmt_runtime(__!(b"Unknown state: {...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
            unsafe { tr_logAddErrorIo!((*this), shim::fmt_runtime(__!(b"Unknown state: {state}"), &[("state", &state)])) };
//|     }
        }
//| }
    }
}
//|
//| void tr_peerIo::on_utp_error(int errcode)
//| {
// [deviation: peer_io.111] `utp_error_code_names[errcode]` as a checked lookup: an out-of-range code gives an empty name instead of reading past the table.
fn utp_error_name(errcode: i32) -> &'static [u8] {
    // SAFETY: utp_error_code_names is libutp's immutable table of NUL-terminated names; the binding declares the static with libutp's length (3, tr-libutp-sys lib.rs), `.get` bounds-checks the index, and the entries are static strings (RF4b-3, R-P3).
    unsafe {
        match usize::try_from(errcode).ok().and_then(|i| (*std::ptr::addr_of!(utp_error_code_names)).get(i)) {
            Some(&p) => shim::cstr_to_sv(p),
            None => b"",
        }
    }
}
impl tr_peerIo {
    // [deviation: peer_io.116]
    // SAFETY: callers pass a pointer to a live object; field places and short whole-object borrows (set_enabled, bandwidth__2, display_name, read_buffer_size, bandwidth) are used; no reference to *this outlives one call, so none is live across call_error_callback, whose owner callback can re-enter or free it (D-075(e))
    unsafe fn on_utp_error(this: *mut tr_peerIo, errcode: i32) {
//|     tr_logAddTraceIo(this, fmt::format("utp_on_error -- {}", utp_error_code_names[errcode]));
        // [deviation: peer_io.111]
        let error_name = utp_error_name(errcode);
        // [deviation: peer_io.110]
        // SAFETY: `tr_logAddTraceIo!((*this), bformat!("utp_on_error -- {}", shim::B(e...`: `this` is live (fn contract); the call takes a short `&tr_peerIo`; no `&mut` to it is live.
        unsafe { tr_logAddTraceIo!((*this), bformat!("utp_on_error -- {}", shim::B(error_name))) };
//|
//|     if (got_error_ == nullptr)
//|     {
        // SAFETY: `(*this).got_error_.is_none()`: this is the live tr_peerIo the caller passed (fn contract above), only a field place of it is used and no `&mut` to the whole object is held.
        if unsafe { (*this).got_error_.is_none() } {
//|         return;
            return;
//|     }
        }
//|
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     switch (errcode)
//|     {
        // [deviation: peer_io.114]
        match errcode as u32 {
//|     case UTP_ECONNREFUSED:
            UTP_ECONNREFUSED => {
//|         error.set_from_errno(ECONNREFUSED);
                error.set_from_errno(libc::ECONNREFUSED);
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|     case UTP_ECONNRESET:
            UTP_ECONNRESET => {
//|         error.set_from_errno(ECONNRESET);
                error.set_from_errno(libc::ECONNRESET);
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|     case UTP_ETIMEDOUT:
            UTP_ETIMEDOUT => {
//|         error.set_from_errno(ETIMEDOUT);
                error.set_from_errno(libc::ETIMEDOUT);
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|     default:
            _ => {
//|         error.set(errcode, utp_error_code_names[errcode]);
                // [deviation: peer_io.111]
                error.set(errcode, utp_error_name(errcode).to_vec());
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|     }
        }
//|
//|     call_error_callback(error);
        // SAFETY: `Self::call_error_callback(this, &error)`: call_error_callback needs a live tr_peerIo and no `&mut` to the whole object across the owner callback; `this` is live (fn contract) and only field places of it are used.
        unsafe { Self::call_error_callback(this, &error) };
//| }
    }
}
//|
//| #endif /* #ifdef WITH_UTP */
// [no-equivalent: preprocessor directive]
//|
//| void tr_peerIo::utp_init([[maybe_unused]] struct_utp_context* ctx)
//| {
impl tr_peerIo {
    // SAFETY: the caller passes a live libutp context that outlives the callbacks installed here.
    pub unsafe fn utp_init(ctx: *mut struct_utp_context) {
//| #ifdef WITH_UTP
// [no-equivalent: preprocessor directive]
//|     utp_context_set_option(ctx, UTP_RCVBUF, RcvBuf);
        // SAFETY: ctx is the live libutp context passed by tr_utpInit().
        unsafe { utp_context_set_option(ctx, UTP_RCVBUF as i32, tr_peerIo::RcvBuf as i32) };
//|
//|     // note: all the callback handlers here need to check `userdata` for nullptr
//|     // because libutp can fire callbacks on a socket after utp_close() is called
//|
//|     utp_set_callback(
//|         ctx,
//|         UTP_ON_READ,
//|         [](utp_callback_arguments* args) -> uint64
//|         {
        // SAFETY: libutp passes live callback arguments; the userdata is null or the tr_peerIo registered in set_socket().
        unsafe extern "C" fn utp_on_read(args: *mut utp_callback_arguments) -> u64 {
//|             if (auto* const io = static_cast<tr_peerIo*>(utp_get_userdata(args->socket)); io != nullptr)
//|             {
            // SAFETY: `utp_get_userdata((*args).socket)`: libutp returns the userdata registered for the live socket args->socket, either null or the tr_peerIo from set_socket() (null is checked next); args is the live callback argument block libutp passes (fn contract above).
            { let io = unsafe { utp_get_userdata((*args).socket) } as *mut tr_peerIo; if !io.is_null() {
//|                 // The peer io object can destruct inside can_read_wrapper(), so keep
//|                 // it alive for the duration of this code block. This can happen when
//|                 // a BT handshake did not complete successfully for example.
//|                 auto const keep_alive = io->shared_from_this();
                // SAFETY: `(*io).weak_this.lock()`: io is non-null (checked just above) and is the live tr_peerIo registered as userdata (fn contract above).
                let keep_alive = unsafe { (*io).weak_this.lock() };
//|
//|                 io->inbuf_.add(args->buf, args->len);
                // SAFETY: `(*io).inbuf_.add_slice(shim::slice_from_raw_parts((*args).buf as *c...`: for UTP_ON_READ libutp gives a readable buf of len bytes that outlives this call; args is the live callback argument block libutp passes (fn contract above); io is non-null (checked just above) and is the live tr_peerIo registered as userdata (fn contract above).
                unsafe { (*io).inbuf_.add_slice(shim::slice_from_raw_parts((*args).buf as *const u8, (*args).len)) };
//|                 io->set_enabled(TR_DOWN, true);
                // SAFETY: `(*io).set_enabled(TR_DOWN, true)`: io is non-null (checked just above) and is the live tr_peerIo registered as userdata (fn contract above).
                unsafe { (*io).set_enabled(TR_DOWN, true) };
//|                 io->can_read_wrapper(args->len);
                // SAFETY: `tr_peerIo::can_read_wrapper(io, (*args).len)`: can_read_wrapper needs a live tr_peerIo and no `&mut` to the whole object held across can_read_; ``args`` is live; args is the live callback argument block libutp passes (fn contract above).
                unsafe { tr_peerIo::can_read_wrapper(io, (*args).len) };
//|
//|                 // utp_read_drained() notifies libutp that we read a packet from them.
//|                 // It opens up the congestion window by sending an ACK (soonish) if
//|                 // one was not going to be sent.
//|                 utp_read_drained(args->socket);
                // SAFETY: `utp_read_drained((*args).socket)`: `args->socket` is the live UTP socket (given by libutp for this callback, or the fn contract); args is the live callback argument block libutp passes (fn contract above).
                unsafe { utp_read_drained((*args).socket) };
//|             }
            } }
//|             return {};
            return 0;
//|         });
        }
        // SAFETY: ctx is the live libutp context and the callback has the signature libutp expects.
        unsafe { utp_set_callback(ctx, UTP_ON_READ as i32, Some(utp_on_read)) };
//|
//|     utp_set_callback(
//|         ctx,
//|         UTP_GET_READ_BUFFER_SIZE,
//|         [](utp_callback_arguments* args) -> uint64
//|         {
        // SAFETY: libutp passes live callback arguments; the userdata is null or the tr_peerIo registered in set_socket().
        unsafe extern "C" fn utp_get_read_buffer_size(args: *mut utp_callback_arguments) -> u64 {
//|             if (auto const* const io = static_cast<tr_peerIo*>(utp_get_userdata(args->socket)); io != nullptr)
//|             {
            // SAFETY: `utp_get_userdata((*args).socket)`: libutp returns the userdata registered for the live socket args->socket, either null or the tr_peerIo from set_socket() (null is checked next); args is the live callback argument block libutp passes (fn contract above).
            { let io = unsafe { utp_get_userdata((*args).socket) } as *const tr_peerIo; if !io.is_null() {
//|                 return io->read_buffer_size();
                // SAFETY: `(*io).read_buffer_size()`: io is non-null (checked just above) and is the live tr_peerIo registered as userdata (fn contract above).
                return unsafe { (*io).read_buffer_size() } as u64;
//|             }
            } }
//|             return {};
            return 0;
//|         });
        }
        // SAFETY: ctx is the live libutp context and the callback has the signature libutp expects.
        unsafe { utp_set_callback(ctx, UTP_GET_READ_BUFFER_SIZE as i32, Some(utp_get_read_buffer_size)) };
//|
//|     utp_set_callback(
//|         ctx,
//|         UTP_ON_ERROR,
//|         [](utp_callback_arguments* args) -> uint64
//|         {
        // SAFETY: libutp passes live callback arguments; the userdata is null or the tr_peerIo registered in set_socket().
        unsafe extern "C" fn utp_on_error(args: *mut utp_callback_arguments) -> u64 {
//|             if (auto* const io = static_cast<tr_peerIo*>(utp_get_userdata(args->socket)); io != nullptr)
//|             {
            // SAFETY: `utp_get_userdata((*args).socket)`: libutp returns the userdata registered for the live socket args->socket, either null or the tr_peerIo from set_socket() (null is checked next); args is the live callback argument block libutp passes (fn contract above).
            { let io = unsafe { utp_get_userdata((*args).socket) } as *mut tr_peerIo; if !io.is_null() {
//|                 io->on_utp_error(args->error_code);
                // SAFETY: `tr_peerIo::on_utp_error(io, (*args).__bindgen_anon_1.error_code)`: on_utp_error needs a live tr_peerIo; `io` is non-null (checked just above) and is the tr_peerIo registered as the socket userdata; args is the live callback argument block libutp passes (fn contract above); the union field read is the one valid for this callback type.
                unsafe { tr_peerIo::on_utp_error(io, (*args).__bindgen_anon_1.error_code) };
//|             }
            } }
//|             return {};
            return 0;
//|         });
        }
        // SAFETY: ctx is the live libutp context and the callback has the signature libutp expects.
        unsafe { utp_set_callback(ctx, UTP_ON_ERROR as i32, Some(utp_on_error)) };
//|
//|     utp_set_callback(
//|         ctx,
//|         UTP_ON_STATE_CHANGE,
//|         [](utp_callback_arguments* args) -> uint64
//|         {
        // SAFETY: libutp passes live callback arguments; the userdata is null or the tr_peerIo registered in set_socket().
        unsafe extern "C" fn utp_on_state_change(args: *mut utp_callback_arguments) -> u64 {
//|             if (auto* const io = static_cast<tr_peerIo*>(utp_get_userdata(args->socket)); io != nullptr)
//|             {
            // SAFETY: `utp_get_userdata((*args).socket)`: libutp returns the userdata registered for the live socket args->socket, either null or the tr_peerIo from set_socket() (null is checked next); args is the live callback argument block libutp passes (fn contract above).
            { let io = unsafe { utp_get_userdata((*args).socket) } as *mut tr_peerIo; if !io.is_null() {
//|                 io->on_utp_state_change(args->state);
                // SAFETY: `tr_peerIo::on_utp_state_change(io, (*args).__bindgen_anon_1.state)`: on_utp_state_change needs a live tr_peerIo; `io` is non-null (checked just above) and is the tr_peerIo registered as the socket userdata; args is the live callback argument block libutp passes (fn contract above); the union field read is the one valid for this callback type.
                unsafe { tr_peerIo::on_utp_state_change(io, (*args).__bindgen_anon_1.state) };
//|             }
            } }
//|             return {};
            return 0;
//|         });
        }
        // SAFETY: ctx is the live libutp context and the callback has the signature libutp expects.
        unsafe { utp_set_callback(ctx, UTP_ON_STATE_CHANGE as i32, Some(utp_on_state_change)) };
//| #endif
// [no-equivalent: preprocessor directive]
//| }
    }
}

// [p6-fix: UB-peer_io-001] Rust-only regression test (Phase 6 U5), not translated from upstream.
// A uTP io whose inbuf_ holds data is read by the bandwidth pulse (`flush(TR_DOWN, ..)` -> `try_read`).
// Before the fix nothing told libutp that inbuf_ drained, so the sender stalled on its 15 s zero-window
// timer; the test asserts that `utp_read_drained` is requested for the io's socket on that path. The
// "socket" is zeroed heap memory: libutp is never entered (the seam records the call instead) and the
// fake socket is detached from the io before the io is dropped, so libutp's utp_close is not reached.
#[cfg(test)]
mod p6_utp_drained_tests {
    use super::*;
    use crate::tests::test_fixtures::*;
    use std::sync::mpsc;

    // The socket addresses cross back as plain `usize` (they are only compared, never dereferenced off the session thread).
    fn pulse_read_with_utp_socket(this: &mut SessionTest, inbuf_bytes: usize) -> (usize, Vec<usize>, usize) {
        let session_ptr = crate::session::SessionPtr::new(this.session_);
        let (tx, rx) = mpsc::channel::<(usize, Vec<usize>, usize)>();
        // SAFETY: session is live for the whole test; the closure runs on its session thread, as the daemon's io code does.
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let session = session_ptr.get();
                    let mut fake_utp = vec![0u64; 8192];
                    let utp = fake_utp.as_mut_ptr() as *mut UTPSocket;
                    let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                    // SAFETY: session is live; utp points at zeroed memory that outlives the io (libutp only writes the userdata field of it).
                    unsafe {
                        let socket = tr_peer_socket::new__3(&addr, utp);
                        let io = tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket);
                        assert!((*io.get()).is_utp());
                        let data = vec![0xABu8; inbuf_bytes];
                        if !data.is_empty() {
                            (*io.get()).inbuf_.add_slice(&data);
                        }
                        P6_UTP_READ_DRAINED_AFTER_PULSE.with(|v| v.borrow_mut().clear());
                        // the bandwidth pulse's read path (tr_bandwidth::allocate -> flush)
                        let n = (*io.get()).flush(TR_DOWN, 3000);
                        let calls: Vec<usize> = P6_UTP_READ_DRAINED_AFTER_PULSE.with(|v| v.borrow().iter().map(|&p| p as usize).collect());
                        // detach the fake socket so that dropping the io does not call utp_close on it
                        let fake = std::mem::replace(&mut (*io.get()).socket_, tr_peer_socket::new());
                        std::mem::forget(fake);
                        drop(io);
                        tx.send((n, calls, utp as usize)).unwrap();
                    }
                },
                (),
            );
        }
        rx.recv_timeout(std::time::Duration::from_secs(10)).expect("pulse read ran on the session thread")
    }

    TEST_F!(SessionTest, p6_ub_peer_io_001_pulse_read_calls_utp_read_drained, |this| {
        let (n_read, calls, utp) = pulse_read_with_utp_socket(this, 100);
        EXPECT_EQ!(0usize, n_read);
        // exactly one utp_read_drained(), for this io's socket (fails before the fix: no call)
        EXPECT_EQ!(vec![utp], calls);
    });

    TEST_F!(SessionTest, p6_ub_peer_io_001_pulse_read_with_empty_inbuf_does_not_call_utp_read_drained, |this| {
        let (_n_read, calls, _utp) = pulse_read_with_utp_socket(this, 0);
        EXPECT_EQ!(0usize, calls.len());
    });

    // [p6-fix: UB-peer_io-001] U5-1: try_read has a second caller, event_read_cb (TCP), that holds no ref; the io
    // can be freed inside can_read_wrapper (here: can_read_ drops the last external ref, so the keep_alive inside
    // can_read_wrapper is the last one). try_read must not touch `this` afterwards. A use-after-free here is
    // only reliably caught by a sanitizer or Miri; the test pins the sequence and checks the io is gone.
    fn drop_last_ref_can_read(_io: *mut tr_peerIo, user_data: *mut c_void, _piece: &mut usize) -> ReadState {
        // SAFETY: user_data is the Box<SharedPtr<tr_peerIo>> leaked by the test below, taken exactly once.
        let stash = unsafe { Box::from_raw(user_data as *mut shim::SharedPtr<tr_peerIo>) };
        drop(stash);
        // Later ends the can_read_wrapper loop at once (Break would call back with the unread byte still queued)
        ReadState::Later
    }

    TEST_F!(SessionTest, p6_ub_peer_io_001_tcp_try_read_survives_io_freed_in_can_read, |this| {
        use std::io::Write;
        use std::os::fd::IntoRawFd;
        let (ours, mut peer_end) = std::os::unix::net::UnixStream::pair().unwrap();
        let session_ptr = crate::session::SessionPtr::new(this.session_);
        let (tx, rx) = mpsc::channel::<(bool, usize)>();
        // the io owns this end from here on (the socket closes it)
        let fd = ours.into_raw_fd();
        // SAFETY: session is live for the whole test; the closure runs on its session thread.
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let session = session_ptr.get();
                    let addr = tr_socket_address::from_string(b"127.0.0.1:51413").unwrap();
                    // SAFETY: session is live; fd is our end of the socket pair, owned by the io from here on.
                    unsafe {
                        let socket = tr_peer_socket::new__2(&*session, &addr, fd);
                        let io = tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket);
                        let ptr = io.get();
                        let weak = io.downgrade();
                        let n_strong = io.use_count();
                        (*ptr).set_callbacks(Some(drop_last_ref_can_read), None, None, Box::into_raw(Box::new(io)) as *mut c_void);
                        // the io's only strong ref is now in the stash; the callback drops it inside can_read_wrapper
                        let n = tr_peerIo::try_read(ptr, 3000);
                        let _ = n;
                        tx.send((weak.lock().is_some(), n_strong)).unwrap();
                    }
                },
                (),
            );
        }
        // the peer end writes one byte so that try_read has data to hand to can_read_
        peer_end.write_all(&[0u8]).unwrap();
        let (still_alive, n_strong) = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("try_read ran on the session thread");
        drop(peer_end);
        EXPECT_FALSE!(still_alive);
        EXPECT_EQ!(1usize, n_strong);
    });
}
