use crate::*;
use std::ffi::c_void;
//@ upstream: libtransmission/handshake.h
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
//| #include <algorithm> // for std::copy()
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uintX_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef> // for std::byte, size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/peer-mse.h" // tr_message_stream_encryption::DH
use crate::peer_mse::*;
//| #include "libtransmission/peer-io.h"
use crate::peer_io::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/tr-macros.h" // tr_sha1_digest_t, tr_peer_id_t
use crate::tr_macros::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
use crate::error::*;
//| struct tr_socket_address;
// [no-equivalent: forward declaration]
use crate::net::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| template<typename value_type>
//| class BufferWriter;
// [no-equivalent: forward declaration]
use crate::tr_buffer::*;
use crate::shim::milliseconds;
//| }
// [no-equivalent: namespace flattened]
//|
//| // short-term class which manages the handshake phase of a tr_peerIo
//| class tr_handshake
//| {
//| public:
// [no-equivalent: access specifier]
//|     using DH = tr_message_stream_encryption::DH;
pub type tr_handshake__DH = DH;
//|
//|     struct Result
//|     {
//|         std::shared_ptr<tr_peerIo> io;
// [no-equivalent: field; see struct tr_handshake__Result below]
//|         std::optional<tr_peer_id_t> peer_id;
// [no-equivalent: field; see struct tr_handshake__Result below]
//|         bool read_anything_from_peer = false;
// [no-equivalent: field; see struct tr_handshake__Result below]
//|         bool is_connected = false;
// [no-equivalent: field; see struct tr_handshake__Result below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_handshake__Result {
    pub io: shim::SharedPtr<tr_peerIo>,
    pub peer_id: Option<tr_peer_id_t>,
    pub read_anything_from_peer: bool,
    pub is_connected: bool,
}
//|
//|     using DoneFunc = std::function<bool(Result const&)>;
pub type tr_handshake__DoneFunc = Box<dyn FnMut(&tr_handshake__Result) -> bool>;
//|
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         struct TorrentInfo
//|         {
//|             tr_sha1_digest_t info_hash;
// [no-equivalent: field; see struct tr_handshake__Mediator__TorrentInfo below]
//|             tr_peer_id_t client_peer_id;
// [no-equivalent: field; see struct tr_handshake__Mediator__TorrentInfo below]
//|             tr_torrent_id_t id;
// [no-equivalent: field; see struct tr_handshake__Mediator__TorrentInfo below]
//|             bool is_done;
// [no-equivalent: field; see struct tr_handshake__Mediator__TorrentInfo below]
//|             bool is_running;
// [no-equivalent: field; see struct tr_handshake__Mediator__TorrentInfo below]
//|         };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_handshake__Mediator__TorrentInfo {
    pub info_hash: tr_sha1_digest_t,
    pub client_peer_id: tr_peer_id_t,
    pub id: tr_torrent_id_t,
    pub is_done: bool,
    pub is_running: bool,
}
//|
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] virtual std::optional<TorrentInfo> torrent(tr_sha1_digest_t const& info_hash) const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_handshake__Mediator below]
//|         [[nodiscard]] virtual std::optional<TorrentInfo> torrent_from_obfuscated(tr_sha1_digest_t const& info_hash) const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_handshake__Mediator below]
//|         [[nodiscard]] virtual libtransmission::TimerMaker& timer_maker() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_handshake__Mediator below]
//|         [[nodiscard]] virtual bool allows_dht() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_handshake__Mediator below]
//|         [[nodiscard]] virtual size_t pad(void* setme, size_t max_bytes) const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_handshake__Mediator below]
//|         [[nodiscard]] virtual DH::private_key_bigend_t private_key() const
//|         {
//|             return DH::randomPrivateKey();
// [no-equivalent: body emitted in trait tr_handshake__Mediator at class end]
//|         }
//|
//|         virtual void set_utp_failed(tr_sha1_digest_t const& info_hash, tr_socket_address const& socket_address) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_handshake__Mediator below]
//|     };
pub trait tr_handshake__Mediator {
    fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo>;
    fn torrent_from_obfuscated(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo>;
    fn timer_maker(&mut self) -> &mut dyn TimerMaker;
    fn allows_dht(&self) -> bool;
    fn pad(&self, setme: *mut c_void, max_bytes: usize) -> usize;
    fn private_key(&self) -> DH__private_key_bigend_t {
        return DH::randomPrivateKey();
    }
    fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address);
}
//|
//|     tr_handshake(Mediator* mediator, std::shared_ptr<tr_peerIo> peer_io, tr_encryption_mode mode_in, DoneFunc on_done);
// [no-equivalent: declaration; definition in source section]
//|
//|     ~tr_handshake()
//|     {
impl Drop for tr_handshake {
    fn drop(&mut self) {
//|         maybe_recycle_dh();
        self.maybe_recycle_dh();
//|     }
    } }
//|
//|     tr_handshake(tr_handshake const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_handshake(tr_handshake&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_handshake& operator=(tr_handshake const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_handshake& operator=(tr_handshake&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     // bittorrent handshake constants
//|     // https://www.bittorrent.org/beps/bep_0003.html#peer-protocol
//|     // https://wiki.theory.org/BitTorrentSpecification#Handshake
//|
//|     // > The handshake starts with character ninteen (decimal) followed by the string
//|     // > 'BitTorrent protocol'. The leading character is a length prefix.
//|     static auto constexpr HandshakeName = std::array<std::byte, 20>{
//|         std::byte{ 19 },  std::byte{ 'B' }, std::byte{ 'i' }, std::byte{ 't' }, std::byte{ 'T' },
//|         std::byte{ 'o' }, std::byte{ 'r' }, std::byte{ 'r' }, std::byte{ 'e' }, std::byte{ 'n' },
//|         std::byte{ 't' }, std::byte{ ' ' }, std::byte{ 'p' }, std::byte{ 'r' }, std::byte{ 'o' },
//|         std::byte{ 't' }, std::byte{ 'o' }, std::byte{ 'c' }, std::byte{ 'o' }, std::byte{ 'l' }
//|     };
impl tr_handshake {
    pub const HandshakeName: [u8; 20] = [19, b'B', b'i', b't', b'T', b'o', b'r', b'r', b'e', b'n', b't', b' ', b'p', b'r', b'o', b't', b'o', b'c', b'o', b'l'];
}
//|
//|     // [Next comes] eight reserved bytes [used for enabling ltep, dht, fext]
//|     static auto constexpr HandshakeFlagsBytes = size_t{ 8 };
impl tr_handshake {
    pub const HandshakeFlagsBytes: usize = 8;
}
//|     static auto constexpr HandshakeFlagsBits = size_t{ 64 };
impl tr_handshake {
    pub const HandshakeFlagsBits: usize = 64;
}
//|     // https://www.bittorrent.org/beps/bep_0004.html
//|     // https://wiki.theory.org/BitTorrentSpecification#Reserved_Bytes
//|     static auto constexpr LtepFlag = size_t{ 43U };
impl tr_handshake {
    pub const LtepFlag: usize = 43;
}
//|     static auto constexpr FextFlag = size_t{ 61U };
impl tr_handshake {
    pub const FextFlag: usize = 61;
}
//|     static auto constexpr DhtFlag = size_t{ 63U };
impl tr_handshake {
    pub const DhtFlag: usize = 63;
}
//|
//|     // Next comes the 20 byte sha1 info_hash and the 20-byte peer_id
//|     static auto constexpr HandshakeSize = std::size(HandshakeName) + HandshakeFlagsBytes + std::tuple_size_v<tr_sha1_digest_t> +
//|         std::tuple_size_v<tr_peer_id_t>;
// [gap: std::tuple_size_v; size_of of the [u8; 20] aliases used instead]
impl tr_handshake {
    pub const HandshakeSize: usize = Self::HandshakeName.len() + Self::HandshakeFlagsBytes + std::mem::size_of::<tr_sha1_digest_t>() + std::mem::size_of::<tr_peer_id_t>();
}
//|     static_assert(HandshakeSize == 68U);
const _: () = assert!(tr_handshake::HandshakeSize == 68);
//|
//|     // Length of handhshake up through the info_hash. From theory.org:
//|     // > The recipient may wait for the initiator's handshake... however,
//|     // > the recipient must respond as soon as it sees the info_hash part
//|     // > of the handshake (the peer id will presumably be sent after the
//|     // > recipient sends its own handshake).
//|     static auto constexpr IncomingHandshakeLen = std::size(HandshakeName) + HandshakeFlagsBytes +
//|         std::tuple_size_v<tr_sha1_digest_t>;
// [gap: std::tuple_size_v; size_of of the [u8; 20] alias used instead]
impl tr_handshake {
    pub const IncomingHandshakeLen: usize = Self::HandshakeName.len() + Self::HandshakeFlagsBytes + std::mem::size_of::<tr_sha1_digest_t>();
}
//|     static_assert(IncomingHandshakeLen == 48U);
const _: () = assert!(tr_handshake::IncomingHandshakeLen == 48);
//|
//|     // MSE constants.
//|     // http://wiki.vuze.com/w/Message_Stream_Encryption
//|     // > crypto_provide and crypto_select are a 32bit bitfields.
//|     // > As of now 0x01 means plaintext, 0x02 means RC4. (see Functions)
//|     // > The remaining bits are reserved for future use.
//|     static auto constexpr CryptoProvidePlaintext = uint32_t{ 0x01 };
impl tr_handshake {
    pub const CryptoProvidePlaintext: u32 = 0x01;
}
//|     static auto constexpr CryptoProvideRC4 = uint32_t{ 0x02 };
impl tr_handshake {
    pub const CryptoProvideRC4: u32 = 0x02;
}
//|
//|     // MSE constants.
//|     // http://wiki.vuze.com/w/Message_Stream_Encryption
//|     // > PadA, PadB: Random data with a random length of 0 to 512 bytes each
//|     // > PadC, PadD: Arbitrary data with a length of 0 to 512 bytes
//|     static auto constexpr PadaMaxlen = uint16_t{ 512U };
impl tr_handshake {
    pub const PadaMaxlen: u16 = 512;
}
//|     static auto constexpr PadbMaxlen = uint16_t{ 512U };
impl tr_handshake {
    pub const PadbMaxlen: u16 = 512;
}
//|     static auto constexpr PadcMaxlen = uint16_t{ 512U };
impl tr_handshake {
    pub const PadcMaxlen: u16 = 512;
}
//|     static auto constexpr PaddMaxlen = uint16_t{ 512U };
impl tr_handshake {
    pub const PaddMaxlen: u16 = 512;
}
//|
//|     // "VC is a verification constant that is used to verify whether the
//|     // other side knows S and SKEY and thus defeats replay attacks of the
//|     // SKEY hash. As of this version VC is a String of 8 bytes set to 0x00."
//|     // https://wiki.vuze.com/w/Message_Stream_Encryption
//|     using vc_t = std::array<std::byte, 8>;
pub type tr_handshake__vc_t = [u8; 8];
//|     static auto constexpr VC = vc_t{};
impl tr_handshake {
    pub const VC: tr_handshake__vc_t = [0; 8];
}
//|
//| private:
// [no-equivalent: access specifier]
//|     enum class State : uint8_t
//|     {
//|         // incoming and outgoing
//|         AwaitingHandshake,
impl tr_handshake__State {
    pub const AwaitingHandshake: tr_handshake__State = tr_handshake__State(0);
}
//|         AwaitingPeerId,
impl tr_handshake__State {
    pub const AwaitingPeerId: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingHandshake.0 + 1);
}
//|
//|         // incoming
//|         AwaitingYa,
impl tr_handshake__State {
    pub const AwaitingYa: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingPeerId.0 + 1);
}
//|         AwaitingPadA,
impl tr_handshake__State {
    pub const AwaitingPadA: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingYa.0 + 1);
}
//|         AwaitingCryptoProvide,
impl tr_handshake__State {
    pub const AwaitingCryptoProvide: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingPadA.0 + 1);
}
//|         AwaitingPadC,
impl tr_handshake__State {
    pub const AwaitingPadC: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingCryptoProvide.0 + 1);
}
//|         AwaitingIa,
impl tr_handshake__State {
    pub const AwaitingIa: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingPadC.0 + 1);
}
//|
//|         // outgoing
//|         AwaitingYb,
impl tr_handshake__State {
    pub const AwaitingYb: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingIa.0 + 1);
}
//|         AwaitingVc,
impl tr_handshake__State {
    pub const AwaitingVc: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingYb.0 + 1);
}
//|         AwaitingCryptoSelect,
impl tr_handshake__State {
    pub const AwaitingCryptoSelect: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingVc.0 + 1);
}
//|         AwaitingPadD
impl tr_handshake__State {
    pub const AwaitingPadD: tr_handshake__State = tr_handshake__State(tr_handshake__State::AwaitingCryptoSelect.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_handshake__State(pub u8);
//|
//|     // ---
//|
//|     ReadState read_crypto_provide(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_crypto_select(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_handshake(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_ia(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_pad_a(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_pad_c(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_pad_d(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_peer_id(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_vc(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_ya(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|     ReadState read_yb(tr_peerIo* peer_io);
// [no-equivalent: declaration; definition in source section]
//|
//|     void send_ya(tr_peerIo* io);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_peer_id(tr_peer_id_t const& id) noexcept
//|     {
impl tr_handshake {
    fn set_peer_id(&mut self, id: &tr_peer_id_t) {
//|         peer_id_ = id;
        self.peer_id_ = Some(*id);
//|     }
    }
}
//|
//|     ReadState done(bool is_connected)
//|     {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn done(this: *mut Self, is_connected: bool) -> ReadState {
//|         // The responding client of a handshake usually starts sending BT messages immediately after
//|         // the handshake, so we need to return ReadState::Break to ensure those messages are processed.
//|         return fire_done(is_connected) ? ReadState::Break : ReadState::Err;
        return if Self::fire_done(this, is_connected) { ReadState::Break } else { ReadState::Err };
//|     }
    } }
//|
//|     [[nodiscard]] auto is_incoming() const noexcept
//|     {
impl tr_handshake {
    fn is_incoming(&self) -> bool {
//|         return peer_io_->is_incoming();
        // SAFETY: peer_io_ is alive for as long as this handshake, as in upstream
        return unsafe { (*self.peer_io_.get()).is_incoming() };
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto state() const noexcept
//|     {
impl tr_handshake {
    fn state(&self) -> tr_handshake__State {
//|         return state_;
        return self.state_;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto is_state(State state) const noexcept
//|     {
impl tr_handshake {
    fn is_state(&self, state: tr_handshake__State) -> bool {
//|         return state_ == state;
        return self.state_ == state;
//|     }
    } }
//|
//|     constexpr void set_state(State state) noexcept
//|     {
impl tr_handshake {
    fn set_state(&mut self, state: tr_handshake__State) {
//|         state_ = state;
        self.state_ = state;
//|     }
    } }
//|
//|     [[nodiscard]] static std::string_view state_string(State state) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string_view state_string() const noexcept
//|     {
impl tr_handshake {
    fn state_string__2(&self) -> &[u8] {
//|         return state_string(state_);
        return Self::state_string(self.state_);
//|     }
    } }
//|
//|     static ReadState can_read(tr_peerIo* peer_io, void* vhandshake, size_t* piece);
// [no-equivalent: declaration; definition in source section]
//|
//|     static void on_error(tr_peerIo* io, tr_error const& error, void* vhandshake);
// [no-equivalent: declaration; definition in source section]
//|
//|     bool build_handshake_message(tr_peerIo* io, libtransmission::BufferWriter<std::byte>& buf) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     bool send_handshake(tr_peerIo* io);
// [no-equivalent: declaration; definition in source section]
//|
//|     template<size_t PadMax>
//|     auto send_public_key_and_pad(tr_peerIo* io)
//|     {
impl tr_handshake {
    fn send_public_key_and_pad<const PadMax: usize>(&mut self, io: &mut tr_peerIo) -> usize {
//|         auto const public_key = get_dh().publicKey();
        let public_key = self.get_dh().publicKey();
//|         auto outbuf = std::array<std::byte, std::size(public_key) + PadMax>{};
// [gap: array length is a const-generic expression; Vec used]
        let mut outbuf = vec![0u8; public_key.len() + PadMax];
//|         auto const data = std::data(outbuf);
        let data = outbuf.as_mut_ptr();
//|         auto walk = data;
        let mut walk = data;
//|         walk = std::copy(std::begin(public_key), std::end(public_key), walk);
        // SAFETY: walk has room for the whole public key, as in upstream
        walk = unsafe { shim::copy(&public_key, walk) };
//|         auto const pad_len = mediator_->pad(walk, PadMax);
        // SAFETY: the mediator outlives this handshake, as in upstream
        let pad_len = unsafe { (*self.mediator_).pad(walk as *mut c_void, PadMax) };
//|         walk += pad_len;
        // SAFETY: the padding fits in outbuf, as in upstream
        walk = unsafe { walk.add(pad_len) };
//|         io->write_bytes(data, walk - data, false);
        // SAFETY: walk and data point into outbuf
        let written = unsafe { walk.offset_from(data) } as usize;
        io.write_bytes(data as *const c_void, written, false);
//|         return pad_len;
        return pad_len;
//|     }
    } }
//|
//|     [[nodiscard]] uint32_t crypto_provide() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static uint32_t get_crypto_select(tr_encryption_mode encryption_mode, uint32_t crypto_provide) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     bool fire_done(bool is_connected);
// [no-equivalent: declaration; definition in source section]
//|     void fire_timer();
// [no-equivalent: declaration; definition in source section]
//|
//|     static constexpr auto DhPoolMaxSize = size_t{ 32 };
impl tr_handshake {
    const DhPoolMaxSize: usize = 32;
}
//|     static inline auto dh_pool = small::max_size_vector<DH, DhPoolMaxSize>{};
// [deviation: handshake.001]
static tr_handshake__dh_pool: shim::Global<Vec<tr_handshake__DH>> = shim::Global::new(|| Vec::new());
//|     static inline auto dh_pool_mutex = std::mutex{};
static tr_handshake__dh_pool_mutex: shim::Global<shim::Mutex> = shim::Global::new(|| shim::Mutex::new());
//|
//|     [[nodiscard]] static std::optional<DH> pop_dh_pool()
//|     {
impl tr_handshake {
    fn pop_dh_pool() -> Option<tr_handshake__DH> {
//|         auto lock = std::unique_lock(dh_pool_mutex);
        // SAFETY: the pool mutex is a static that lives for the whole program
        let mut lock = unsafe { tr_handshake__dh_pool_mutex.get() }.lock();
        // SAFETY: dh_pool_mutex is held by lock for the rest of this function, so no other reference to the pool exists
        let dh_pool = unsafe { tr_handshake__dh_pool.get() };
//|
//|         if (std::empty(dh_pool))
//|         {
        if dh_pool.is_empty() {
//|             return {};
            return None;
//|         }
        }
//|
//|         auto dh = std::move(dh_pool.back());
        // [deviation: handshake.002]
        let mut dh = dh_pool.pop().unwrap();
//|         dh_pool.pop_back();
// [no-equivalent: removed from the pool by the pop() on the line above]
//|         return dh;
        return Some(dh);
//|     }
    } }
//|
//|     static void push_dh_pool(DH dh)
//|     {
impl tr_handshake {
    fn push_dh_pool(dh: tr_handshake__DH) {
//|         auto lock = std::unique_lock(dh_pool_mutex);
        // SAFETY: the pool mutex is a static that lives for the whole program
        let mut lock = unsafe { tr_handshake__dh_pool_mutex.get() }.lock();
        // SAFETY: dh_pool_mutex is held by lock for the rest of this function, so no other reference to the pool exists
        let dh_pool = unsafe { tr_handshake__dh_pool.get() };
//|
//|         if (std::size(dh_pool) < dh_pool.max_size())
//|         {
        // [deviation: handshake.003]
        if dh_pool.len() < Self::DhPoolMaxSize {
//|             dh_pool.emplace_back(std::move(dh));
            // [deviation: handshake.003]
            dh_pool.push(dh);
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] DH& get_dh()
//|     {
impl tr_handshake {
    fn get_dh(&mut self) -> &mut tr_handshake__DH {
//|         if (!dh_)
//|         {
        if self.dh_.is_none() {
//|             dh_.emplace(pop_dh_pool().value_or(DH{ mediator_->private_key() }));
            let popped = Self::pop_dh_pool();
            // SAFETY: the mediator outlives this handshake, as in upstream
            let fallback = DH::new(&unsafe { (*self.mediator_).private_key() });
            self.dh_ = Some(popped.unwrap_or(fallback));
//|         }
        }
//|
//|         return *dh_;
        return self.dh_.as_mut().unwrap();
//|     }
    } }
//|
//|     void maybe_recycle_dh()
//|     {
impl tr_handshake {
    fn maybe_recycle_dh(&mut self) {
//|         // keys are expensive to make, so recycle iff the peer was unreachable
//|
//|         if (have_read_anything_from_peer_)
//|         {
        if self.have_read_anything_from_peer_ {
//|             return;
            return;
//|         }
        }
//|
//|         if (dh_)
//|         {
        if self.dh_.is_some() {
//|             push_dh_pool(std::move(*dh_));
            Self::push_dh_pool(self.dh_.take().unwrap());
//|             dh_.reset();
// [no-equivalent: dh_ was emptied by the take() on the line above]
//|         }
        }
//|     }
    } }
//|
//|     std::optional<DH> dh_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     // ---
//|
//|     static auto constexpr HandshakeTimeoutSec = std::chrono::seconds{ 30 };
impl tr_handshake {
    const HandshakeTimeoutSec: shim::seconds = shim::seconds(30);
}
//|
//|     DoneFunc on_done_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     std::optional<tr_peer_id_t> peer_id_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     std::shared_ptr<tr_peerIo> peer_io_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     std::unique_ptr<libtransmission::Timer> timeout_timer_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     Mediator* mediator_ = nullptr;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     State state_ = State::AwaitingHandshake;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     tr_encryption_mode encryption_mode_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     // Used when resynchronizing in read_vc(). This value is cached to avoid
//|     // the cost of recomputing it. MSE spec: "Since the length of [PadB is]
//|     // unknown, A will be able to resynchronize on ENCRYPT(VC)".
//|     std::optional<vc_t> encrypted_vc_;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     uint32_t crypto_select_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|     uint32_t crypto_provide_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|     uint16_t pad_a_len_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|     uint16_t pad_b_len_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|     uint16_t pad_c_len_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|     uint16_t pad_d_len_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|     uint16_t ia_len_ = {};
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     bool have_read_anything_from_peer_ = false;
// [no-equivalent: field; see struct tr_handshake below]
//|
//|     bool have_sent_bittorrent_handshake_ = false;
// [no-equivalent: field; see struct tr_handshake below]
//| };
// [gap: drop order; the destructor reads fields through maybe_recycle_dh, so fields are in reverse C++ order]
pub struct tr_handshake {
    have_sent_bittorrent_handshake_: bool,
    have_read_anything_from_peer_: bool,
    ia_len_: u16,
    pad_d_len_: u16,
    pad_c_len_: u16,
    pad_b_len_: u16,
    pad_a_len_: u16,
    crypto_provide_: u32,
    crypto_select_: u32,
    encrypted_vc_: Option<tr_handshake__vc_t>,
    encryption_mode_: tr_encryption_mode,
    state_: tr_handshake__State,
    mediator_: *mut (dyn tr_handshake__Mediator + 'static),
    timeout_timer_: Option<Box<dyn Timer>>,
    peer_io_: shim::SharedPtr<tr_peerIo>,
    peer_id_: Option<tr_peer_id_t>,
    on_done_: tr_handshake__DoneFunc,
    dh_: Option<tr_handshake__DH>,
}
//@ upstream: libtransmission/handshake.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> // ECONNREFUSED, ETIMEDOUT
use libc;
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/clients.h"
use crate::clients::*;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
// [no-equivalent: already imported]
//| #include "libtransmission/handshake.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/peer-io.h"
// [no-equivalent: already imported]
//| #include "libtransmission/peer-mse.h" // tr_message_stream_encryption::DH
// [no-equivalent: already imported]
//| #include "libtransmission/timer.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-buffer.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-macros.h" // tr_peer_id_t
// [no-equivalent: already imported]
//|
//| #define tr_logAddTraceHand(handshake, msg) \
//|     tr_logAddTrace(msg, fmt::format("handshake {}", (handshake)->peer_io_->display_name()))
// [deviation: handshake.101]
// SAFETY: the handshake's peer_io_ is alive for as long as the handshake, as in upstream
macro_rules! tr_logAddTraceHand {
    ($handshake:expr, $msg:expr) => {
        // SAFETY: display_name is read-only and the peer io outlives the log call, as upstream
        tr_logAddTrace!($msg, &bformat!("handshake {}", shim::B(&unsafe { (*($handshake).peer_io_.get()).display_name() })))
    };
}
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using key_bigend_t = tr_message_stream_encryption::DH::key_bigend_t;
pub type key_bigend_t = DH__key_bigend_t;
//|
//| // --- Outgoing Connections
//|
//| // 1 A->B: our public key (Ya) and some padding (PadA)
//| void tr_handshake::send_ya(tr_peerIo* io)
//| {
impl tr_handshake {
    fn send_ya(&mut self, io: &mut tr_peerIo) {
//|     pad_a_len_ = send_public_key_and_pad<PadaMaxlen>(io);
        self.pad_a_len_ = self.send_public_key_and_pad::<{ tr_handshake::PadaMaxlen as usize }>(io) as u16;
//|     tr_logAddTraceHand(this, fmt::format("sent MSE handshake (Ya)... len(PadA) = {}", pad_a_len_));
        // [deviation: handshake.102]
        tr_logAddTraceHand!(self, bformat!("sent MSE handshake (Ya)... len(PadA) = {}", self.pad_a_len_));
//|     set_state(tr_handshake::State::AwaitingYb);
        self.set_state(tr_handshake__State::AwaitingYb);
//| }
    }
}
//|
//| ReadState tr_handshake::read_yb(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_yb(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     if (peer_io->read_buffer_size() < std::size(HandshakeName))
//|     {
        if (*peer_io).read_buffer_size() < Self::HandshakeName.len() {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     // Jump to plain handshake
//|     if (peer_io->read_buffer_starts_with(HandshakeName))
//|     {
        if (*peer_io).read_buffer_starts_with(&Self::HandshakeName) {
//|         tr_logAddTraceHand(this, "in read_yb... got a plain incoming handshake");
            tr_logAddTraceHand!(&*this, b"in read_yb... got a plain incoming handshake".to_vec());
//|         set_state(tr_handshake::State::AwaitingHandshake);
            (*this).set_state(tr_handshake__State::AwaitingHandshake);
//|         return ReadState::Now;
            return ReadState::Now;
//|     }
        }
//|
//|     auto peer_public_key = key_bigend_t{};
        let mut peer_public_key: key_bigend_t = [0; DH::KeySize];
//|     tr_logAddTraceHand(
//|         this,
//|         fmt::format("in read_yb... need {}, have {}", std::size(peer_public_key), peer_io->read_buffer_size()));
        // [deviation: handshake.103]
        tr_logAddTraceHand!(&*this, bformat!("in read_yb... need {}, have {}", peer_public_key.len(), (*peer_io).read_buffer_size()));
//|     if (peer_io->read_buffer_size() < std::size(peer_public_key))
//|     {
        if (*peer_io).read_buffer_size() < peer_public_key.len() {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     have_read_anything_from_peer_ = true;
        (*this).have_read_anything_from_peer_ = true;
//|
//|     // get the peer's public key
//|     peer_io->read_bytes(std::data(peer_public_key), std::size(peer_public_key));
        (*peer_io).read_bytes(peer_public_key.as_mut_ptr() as *mut c_void, peer_public_key.len());
//|     get_dh().setPeerPublicKey(peer_public_key);
        (*this).get_dh().setPeerPublicKey(&peer_public_key);
//|
//|     // everything received so far is Yb+PadB; peer has not yet sent VC for resync.
//|     // so throw away buffer, and do early exit check: we know it's not legit MSE if > max PadB
//|     pad_b_len_ = peer_io->read_buffer_size();
        // [upstream-bug: UB-handshake-101]
        (*this).pad_b_len_ = (*peer_io).read_buffer_size() as u16;
//|     if (pad_b_len_ > PadbMaxlen)
//|     {
        if (*this).pad_b_len_ > tr_handshake::PadbMaxlen {
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|     peer_io->read_buffer_discard(pad_b_len_);
        (*peer_io).read_buffer_discard((*this).pad_b_len_ as usize);
//|
//|     /* now send these: HASH('req1', S), HASH('req2', SKEY) xor HASH('req3', S),
//|      * ENCRYPT(VC, crypto_provide, len(PadC), PadC, len(IA)), ENCRYPT(IA) */
//|     static auto constexpr BufSize = (std::tuple_size_v<tr_sha1_digest_t> * 2U) + std::size(VC) + sizeof(crypto_provide_) +
//|         sizeof(pad_c_len_) + sizeof(ia_len_) + HandshakeSize;
        // [gap: std::tuple_size_v; size_of of the [u8; 20] alias used instead]
        const BufSize: usize = (std::mem::size_of::<tr_sha1_digest_t>() * 2) + std::mem::size_of::<tr_handshake__vc_t>() + std::mem::size_of::<u32>() + std::mem::size_of::<u16>() + std::mem::size_of::<u16>() + tr_handshake::HandshakeSize;
//|     auto outbuf = libtransmission::StackBuffer<BufSize, std::byte>{};
        let mut outbuf = StackBuffer::<BufSize, u8>::default();
//|
//|     /* HASH('req1', S) */
//|     outbuf.add(tr_sha1::digest("req1"sv, get_dh().secret()));
        outbuf.add__2(&tr_sha1::digest((sv!("req1"), (*this).get_dh().secret())));
//|
//|     auto const& info_hash = peer_io->torrent_hash();
        // [deviation: handshake.114]
        let info_hash: tr_sha1_digest_t = *(*peer_io).torrent_hash();
//|     TR_ASSERT_MSG(info_hash != tr_sha1_digest_t{}, "readYb requires an info_hash");
        TR_ASSERT_MSG!(info_hash != [0; 20], b"readYb requires an info_hash");
//|
//|     /* HASH('req2', SKEY) xor HASH('req3', S) */
//|     {
        {
//|         auto const req2 = tr_sha1::digest("req2"sv, info_hash);
            let req2 = tr_sha1::digest((sv!("req2"), info_hash));
//|         auto const req3 = tr_sha1::digest("req3"sv, get_dh().secret());
            let req3 = tr_sha1::digest((sv!("req3"), (*this).get_dh().secret()));
//|         auto [x_or, n_x_or] = outbuf.reserve_space(std::tuple_size_v<tr_sha1_digest_t>);
            // [gap: std::tuple_size_v; size_of of the [u8; 20] alias used instead]
            let (x_or, n_x_or) = outbuf.reserve_space(std::mem::size_of::<tr_sha1_digest_t>());
//|         for (size_t i = 0; i < n_x_or; ++i)
//|         {
            {
                let mut i: usize = 0;
                while i < n_x_or {
//|             x_or[i] = req2[i] ^ req3[i];
                    // SAFETY: x_or has room for n_x_or bytes, as in upstream
                    unsafe { *x_or.add(i) = req2[i] ^ req3[i]; }
//|         }
                    i = i.wrapping_add(1);
                } }
//|         outbuf.commit_space(n_x_or);
            outbuf.commit_space(n_x_or);
//|     }
        }
//|
//|     /* ENCRYPT(VC, crypto_provide, len(PadC), PadC
//|      * PadC is reserved for future extensions to the handshake...
//|      * standard practice at this time is for it to be zero-length */
//|     crypto_provide_ = crypto_provide();
        (*this).crypto_provide_ = (*this).crypto_provide();
//|     peer_io->write(outbuf, false);
        (*peer_io).write(&mut outbuf, false);
//|     peer_io->encrypt_init(peer_io->is_incoming(), get_dh(), info_hash);
        (*peer_io).encrypt_init((*peer_io).is_incoming(), (*this).get_dh(), &info_hash);
//|     outbuf.add(VC);
        outbuf.add__2(&tr_handshake::VC);
//|     outbuf.add_uint32(crypto_provide_);
        outbuf.add_uint32((*this).crypto_provide_);
//|     outbuf.add_uint16(0);
        outbuf.add_uint16(0);
//|
//|     /* ENCRYPT len(IA)), ENCRYPT(IA) */
//|     ia_len_ = HandshakeSize;
        (*this).ia_len_ = tr_handshake::HandshakeSize as u16;
//|     outbuf.add_uint16(HandshakeSize);
        outbuf.add_uint16(tr_handshake::HandshakeSize as u16);
//|     if (build_handshake_message(peer_io, outbuf))
//|     {
        if (*this).build_handshake_message(&mut *peer_io, &mut outbuf) {
//|         have_sent_bittorrent_handshake_ = true;
            (*this).have_sent_bittorrent_handshake_ = true;
//|     }
//|     else
//|     {
        } else {
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     /* send it */
//|     peer_io->write(outbuf, false);
        (*peer_io).write(&mut outbuf, false);
//|
//|     set_state(State::AwaitingVc);
        (*this).set_state(tr_handshake__State::AwaitingVc);
//|     // LATER, not NOW: recv buffer was just drained and peer was blocking
//|     return ReadState::Later;
        return ReadState::Later;
//| }
    }
}
//|
//| // MSE spec: "Since the length of [PadB is] unknown,
//| // A will be able to resynchronize on ENCRYPT(VC)"
//| ReadState tr_handshake::read_vc(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_vc(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     auto const info_hash = peer_io->torrent_hash();
        let info_hash: tr_sha1_digest_t = *(*peer_io).torrent_hash();
//|     TR_ASSERT_MSG(info_hash != tr_sha1_digest_t{}, "read_vc requires an info_hash");
        TR_ASSERT_MSG!(info_hash != [0; 20], b"read_vc requires an info_hash");
//|
//|     // We need to find the end of PadB by looking for `ENCRYPT(VC)`,
//|     // so calculate and cache the value of `ENCRYPT(VC)`.
//|     if (!encrypted_vc_)
//|     {
        if (*this).encrypted_vc_.is_none() {
//|         auto filter = tr_message_stream_encryption::Filter{};
            let mut filter = Filter::new();
//|         filter.encrypt_init(true, get_dh(), info_hash);
            filter.encrypt_init(true, (*this).get_dh(), &info_hash);
//|
//|         encrypted_vc_.emplace();
            (*this).encrypted_vc_ = Some([0u8; 8]);
//|         filter.encrypt(std::data(VC), std::size(VC), std::data(*encrypted_vc_));
            filter.encrypt(tr_handshake::VC.as_ptr(), tr_handshake::VC.len(), (*this).encrypted_vc_.as_mut().unwrap().as_mut_ptr());
//|     }
        }
//|
//|     for (; pad_b_len_ <= PadbMaxlen; ++pad_b_len_)
//|     {
        while (*this).pad_b_len_ <= tr_handshake::PadbMaxlen {
//|         static auto constexpr Needlen = std::size(VC);
            const Needlen: usize = std::mem::size_of::<tr_handshake__vc_t>();
//|         if (peer_io->read_buffer_size() < Needlen)
//|         {
            if (*peer_io).read_buffer_size() < Needlen {
//|             tr_logAddTraceHand(
//|                 this,
//|                 fmt::format("in read_vc... need {}, read {}, have {}", Needlen, pad_b_len_, peer_io->read_buffer_size()));
                // [deviation: handshake.104]
                tr_logAddTraceHand!(&*this, bformat!("in read_vc... need {}, read {}, have {}", Needlen, (*this).pad_b_len_, (*peer_io).read_buffer_size()));
//|             return ReadState::Later;
                return ReadState::Later;
//|         }
            }
//|
//|         if (peer_io->read_buffer_starts_with(*encrypted_vc_))
//|         {
            if (*peer_io).read_buffer_starts_with((*this).encrypted_vc_.as_ref().unwrap()) {
//|             tr_logAddTraceHand(this, "found ENCRYPT(VC)!");
                tr_logAddTraceHand!(&*this, b"found ENCRYPT(VC)!".to_vec());
//|             // We already know it's a match; now we just need to
//|             // consume it from the read buffer.
//|             peer_io->decrypt_init(peer_io->is_incoming(), get_dh(), info_hash);
                (*peer_io).decrypt_init((*peer_io).is_incoming(), (*this).get_dh(), &info_hash);
//|             peer_io->read_buffer_discard(Needlen);
                (*peer_io).read_buffer_discard(Needlen);
//|             set_state(tr_handshake::State::AwaitingCryptoSelect);
                (*this).set_state(tr_handshake__State::AwaitingCryptoSelect);
//|             return ReadState::Now;
                return ReadState::Now;
//|         }
            }
//|
//|         peer_io->read_buffer_discard(1U);
            (*peer_io).read_buffer_discard(1);
//|     }
            (*this).pad_b_len_ = (*this).pad_b_len_.wrapping_add(1);
        }
//|
//|     tr_logAddTraceHand(this, "couldn't find ENCRYPT(VC)");
        tr_logAddTraceHand!(&*this, b"couldn't find ENCRYPT(VC)".to_vec());
//|     return done(false);
        return Self::done(this, false);
//| }
    }
}
//|
//| ReadState tr_handshake::read_crypto_select(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_crypto_select(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     if (static auto constexpr NeedLen = sizeof(crypto_select_) + sizeof(pad_d_len_); peer_io->read_buffer_size() < NeedLen)
//|     {
        { const NeedLen: usize = std::mem::size_of::<u32>() + std::mem::size_of::<u16>();
            if (*peer_io).read_buffer_size() < NeedLen {
//|         return ReadState::Later;
                return ReadState::Later;
//|     }
            } }
//|
//|     peer_io->read_uint32(&crypto_select_);
        (*peer_io).read_uint32(&mut (*this).crypto_select_);
//|     tr_logAddTraceHand(this, fmt::format("crypto select is {}", crypto_select_));
        // [deviation: handshake.105]
        tr_logAddTraceHand!(&*this, bformat!("crypto select is {}", (*this).crypto_select_));
//|
//|     if ((crypto_select_ & crypto_provide_) == 0U)
//|     {
        if ((*this).crypto_select_ & (*this).crypto_provide_) == 0 {
//|         tr_logAddTraceHand(this, "peer selected an encryption option we didn't offer");
            tr_logAddTraceHand!(&*this, b"peer selected an encryption option we didn't offer".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     peer_io->read_uint16(&pad_d_len_);
        (*peer_io).read_uint16(&mut (*this).pad_d_len_);
//|     tr_logAddTraceHand(this, fmt::format("len(PadD) is {}", pad_d_len_));
        // [deviation: handshake.106]
        tr_logAddTraceHand!(&*this, bformat!("len(PadD) is {}", (*this).pad_d_len_));
//|     if (pad_d_len_ > PaddMaxlen)
//|     {
        if (*this).pad_d_len_ > tr_handshake::PaddMaxlen {
//|         tr_logAddTraceHand(this, "MSE handshake: len(PadD) is too long");
            tr_logAddTraceHand!(&*this, b"MSE handshake: len(PadD) is too long".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     set_state(tr_handshake::State::AwaitingPadD);
        (*this).set_state(tr_handshake__State::AwaitingPadD);
//|     return ReadState::Now;
        return ReadState::Now;
//| }
    }
}
//|
//| ReadState tr_handshake::read_pad_d(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_pad_d(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     tr_logAddTraceHand(this, fmt::format("PadD: need {}, got {}", pad_d_len_, peer_io->read_buffer_size()));
        // [deviation: handshake.107]
        tr_logAddTraceHand!(&*this, bformat!("PadD: need {}, got {}", (*this).pad_d_len_, (*peer_io).read_buffer_size()));
//|     if (peer_io->read_buffer_size() < pad_d_len_)
//|     {
        if (*peer_io).read_buffer_size() < (*this).pad_d_len_ as usize {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     peer_io->read_buffer_discard(pad_d_len_);
        (*peer_io).read_buffer_discard((*this).pad_d_len_ as usize);
//|
//|     /* maybe de-encrypt our connection */
//|     if (crypto_select_ == CryptoProvidePlaintext)
//|     {
        if (*this).crypto_select_ == Self::CryptoProvidePlaintext {
//|         peer_io->encrypt_disable();
            (*peer_io).encrypt_disable();
//|         peer_io->decrypt_disable();
            (*peer_io).decrypt_disable(0);
//|     }
        }
//|
//|     set_state(tr_handshake::State::AwaitingHandshake);
        (*this).set_state(tr_handshake__State::AwaitingHandshake);
//|     return ReadState::Now;
        return ReadState::Now;
//| }
    }
}
//|
//| // --- Incoming and Outgoing Connections
//|
//| ReadState tr_handshake::read_handshake(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_handshake(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     static auto constexpr Needlen = IncomingHandshakeLen;
        const Needlen: usize = tr_handshake::IncomingHandshakeLen;
//|     tr_logAddTraceHand(this, fmt::format("read_handshake: need {}, got {}", Needlen, peer_io->read_buffer_size()));
        // [deviation: handshake.108]
        tr_logAddTraceHand!(&*this, bformat!("read_handshake: need {}, got {}", Needlen, (*peer_io).read_buffer_size()));
//|     if (peer_io->read_buffer_size() < Needlen)
//|     {
        if (*peer_io).read_buffer_size() < Needlen {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     if (is_incoming() && ia_len_ > 0U)
//|     {
        if (*this).is_incoming() && (*this).ia_len_ > 0 {
//|         // do nothing, the check below won't work correctly
//|     }
//|     else if (peer_io->read_buffer_starts_with(HandshakeName)) // unencrypted
//|     {
        } else if (*peer_io).read_buffer_starts_with(&Self::HandshakeName) {
//|         if (encryption_mode_ == TR_ENCRYPTION_REQUIRED)
//|         {
            if (*this).encryption_mode_ == TR_ENCRYPTION_REQUIRED {
//|             tr_logAddTraceHand(this, "peer is unencrypted, and we're disallowing that");
                tr_logAddTraceHand!(&*this, b"peer is unencrypted, and we're disallowing that".to_vec());
//|             return done(false);
                return Self::done(this, false);
//|         }
            }
//|         if (crypto_select_ == CryptoProvideRC4)
//|         {
            if (*this).crypto_select_ == Self::CryptoProvideRC4 {
//|             tr_logAddTraceHand(this, "peer is unencrypted, and that does not agree with our handshake");
                tr_logAddTraceHand!(&*this, b"peer is unencrypted, and that does not agree with our handshake".to_vec());
//|             return done(false);
                return Self::done(this, false);
//|         }
            }
//|     }
//|     else if (crypto_select_ == CryptoProvidePlaintext) // encrypted
//|     {
        } else if (*this).crypto_select_ == Self::CryptoProvidePlaintext {
//|         tr_logAddTraceHand(this, "peer is encrypted, and that does not agree with our handshake");
            tr_logAddTraceHand!(&*this, b"peer is encrypted, and that does not agree with our handshake".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     have_read_anything_from_peer_ = true;
        (*this).have_read_anything_from_peer_ = true;
//|
//|     auto name = decltype(HandshakeName){};
        let mut name: [u8; 20] = [0; 20];
//|     peer_io->read_bytes(std::data(name), std::size(name));
        (*peer_io).read_bytes(name.as_mut_ptr() as *mut c_void, name.len());
//|     if (name != HandshakeName)
//|     {
        if name != Self::HandshakeName {
//|         tr_logAddTraceHand(this, "handshake prefix not correct");
            tr_logAddTraceHand!(&*this, b"handshake prefix not correct".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     // reserved bytes / flags
//|     auto reserved = std::array<uint8_t, HandshakeFlagsBytes>{};
        let mut reserved = [0u8; Self::HandshakeFlagsBytes];
//|     auto flags = tr_bitfield{ HandshakeFlagsBits };
        let mut flags = tr_bitfield::new(Self::HandshakeFlagsBits);
//|     peer_io->read_bytes(std::data(reserved), std::size(reserved));
        (*peer_io).read_bytes(reserved.as_mut_ptr() as *mut c_void, reserved.len());
//|     flags.set_raw(std::data(reserved), std::size(reserved));
        flags.set_raw(reserved.as_ptr(), reserved.len());
//|     peer_io->set_supports_dht(flags.test(DhtFlag));
        (*peer_io).set_supports_dht(flags.test(Self::DhtFlag));
//|     peer_io->set_supports_ltep(flags.test(LtepFlag));
        (*peer_io).set_supports_ltep(flags.test(Self::LtepFlag));
//|     peer_io->set_supports_fext(flags.test(FextFlag));
        (*peer_io).set_supports_fext(flags.test(Self::FextFlag));
//|
//|     /* torrent hash */
//|     auto hash = tr_sha1_digest_t{};
        let mut hash: tr_sha1_digest_t = [0; 20];
//|     peer_io->read_bytes(std::data(hash), std::size(hash));
        (*peer_io).read_bytes(hash.as_mut_ptr() as *mut c_void, hash.len());
//|
//|     if (auto const& info = mediator_->torrent(hash); !info || !info->is_running)
//|     {
        {
            // SAFETY: the mediator outlives this handshake, as in upstream
            let info = unsafe { (*(*this).mediator_).torrent(&hash) };
            if info.as_ref().map_or(true, |info| !info.is_running) {
//|         tr_logAddTraceHand(this, "peer is trying to connect to us for a torrent we aren't running.");
                tr_logAddTraceHand!(&*this, b"peer is trying to connect to us for a torrent we aren't running.".to_vec());
//|         return done(false);
                return Self::done(this, false);
//|     }
            } }
//|
//|     if (is_incoming() && peer_io->torrent_hash() == tr_sha1_digest_t{}) // incoming plain handshake
//|     {
        if (*this).is_incoming() && *(*peer_io).torrent_hash() == [0; 20] {
//|         peer_io->set_torrent_hash(hash);
            (*peer_io).set_torrent_hash(&hash);
//|     }
//|     else // outgoing, or incoming MSE handshake
//|     {
        } else {
//|         if (peer_io->torrent_hash() != hash)
//|         {
            if *(*peer_io).torrent_hash() != hash {
//|             tr_logAddTraceHand(this, "peer returned the wrong hash. wtf?");
                tr_logAddTraceHand!(&*this, b"peer returned the wrong hash. wtf?".to_vec());
//|             return done(false);
                return Self::done(this, false);
//|         }
            }
//|     }
        }
//|
//|     // If it's an incoming message, we need to send a response handshake
//|     if (!have_sent_bittorrent_handshake_)
//|     {
        if !(*this).have_sent_bittorrent_handshake_ {
//|         tr_logAddTraceHand(this, "sending handshake in reply");
            tr_logAddTraceHand!(&*this, b"sending handshake in reply".to_vec());
//|         if (!send_handshake(peer_io))
//|         {
            if !(*this).send_handshake(&mut *peer_io) {
//|             return done(false);
                return Self::done(this, false);
//|         }
            }
//|     }
        }
//|
//|     set_state(State::AwaitingPeerId);
        (*this).set_state(tr_handshake__State::AwaitingPeerId);
//|     return ReadState::Now;
        return ReadState::Now;
//| }
    }
}
//|
//| ReadState tr_handshake::read_peer_id(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_peer_id(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     // read the peer_id
//|     auto peer_id = tr_peer_id_t{};
        let mut peer_id: tr_peer_id_t = [0; 20];
//|     static auto constexpr Needlen = std::size(peer_id);
        const Needlen: usize = std::mem::size_of::<tr_peer_id_t>();
//|     tr_logAddTraceHand(this, fmt::format("read_peer_id: need {}, got {}", Needlen, peer_io->read_buffer_size()));
        // [deviation: handshake.109]
        tr_logAddTraceHand!(&*this, bformat!("read_peer_id: need {}, got {}", Needlen, (*peer_io).read_buffer_size()));
//|     if (peer_io->read_buffer_size() < Needlen)
//|     {
        if (*peer_io).read_buffer_size() < Needlen {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|     peer_io->read_bytes(std::data(peer_id), Needlen);
        (*peer_io).read_bytes(peer_id.as_mut_ptr() as *mut c_void, Needlen);
//|     set_peer_id(peer_id);
        (*this).set_peer_id(&peer_id);
//|
//|     auto client = std::array<char, 128>{};
        let mut client = [0u8; 128];
//|     tr_clientForId(std::data(client), std::size(client), peer_id);
        tr_clientForId(client.as_mut_ptr() as *mut std::ffi::c_char, client.len(), peer_id);
//|     tr_logAddTraceHand(this, fmt::format("peer-id is '{}' ... isIncoming is {}", std::data(client), is_incoming()));
        // SAFETY: tr_clientForId NUL-terminates client, as upstream
        let client_name = unsafe { shim::cstr_to_sv(client.as_ptr() as *const std::ffi::c_char) };
        // [deviation: handshake.110]
        tr_logAddTraceHand!(&*this, bformat!("peer-id is '{}' ... isIncoming is {}", shim::B(client_name), (*this).is_incoming()));
//|
//|     // if we've somehow connected to ourselves, don't keep the connection
//|     auto const info_hash = peer_io_->torrent_hash();
        // SAFETY: peer_io_ is alive for as long as this handshake, as in upstream
        let info_hash: tr_sha1_digest_t = unsafe { *(*(*this).peer_io_.get()).torrent_hash() };
//|     auto const info = mediator_->torrent(info_hash);
        // SAFETY: the mediator outlives this handshake, as in upstream
        let info = unsafe { (*(*this).mediator_).torrent(&info_hash) };
//|     auto const connected_to_self = info && info->client_peer_id == peer_id;
        let connected_to_self = info.as_ref().map_or(false, |info| info.client_peer_id == peer_id);
//|
//|     return done(!connected_to_self);
        return Self::done(this, !connected_to_self);
//| }
    }
}
//|
//| // --- Incoming Connections
//|
//| ReadState tr_handshake::read_ya(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_ya(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     if (peer_io->read_buffer_size() < std::size(HandshakeName))
//|     {
        if (*peer_io).read_buffer_size() < Self::HandshakeName.len() {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     // Jump to plain handshake
//|     if (peer_io->read_buffer_starts_with(HandshakeName))
//|     {
        if (*peer_io).read_buffer_starts_with(&Self::HandshakeName) {
//|         tr_logAddTraceHand(this, "in read_ya... got a plain incoming handshake");
            tr_logAddTraceHand!(&*this, b"in read_ya... got a plain incoming handshake".to_vec());
//|         set_state(tr_handshake::State::AwaitingHandshake);
            (*this).set_state(tr_handshake__State::AwaitingHandshake);
//|         return ReadState::Now;
            return ReadState::Now;
//|     }
        }
//|
//|     auto peer_public_key = key_bigend_t{};
        let mut peer_public_key: key_bigend_t = [0; DH::KeySize];
//|     tr_logAddTraceHand(
//|         this,
//|         fmt::format("in read_ya... need {}, have {}", std::size(peer_public_key), peer_io->read_buffer_size()));
        // [deviation: handshake.111]
        tr_logAddTraceHand!(&*this, bformat!("in read_ya... need {}, have {}", peer_public_key.len(), (*peer_io).read_buffer_size()));
//|     if (peer_io->read_buffer_size() < std::size(peer_public_key))
//|     {
        if (*peer_io).read_buffer_size() < peer_public_key.len() {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     have_read_anything_from_peer_ = true;
        (*this).have_read_anything_from_peer_ = true;
//|
//|     /* read the incoming peer's public key */
//|     peer_io->read_bytes(std::data(peer_public_key), std::size(peer_public_key));
        (*peer_io).read_bytes(peer_public_key.as_mut_ptr() as *mut c_void, peer_public_key.len());
//|     get_dh().setPeerPublicKey(peer_public_key);
        (*this).get_dh().setPeerPublicKey(&peer_public_key);
//|
//|     // everything received so far is Ya+PadA; haven't sent Yb and peer has not yet sent HASH('req1').
//|     // so throw away buffer, and do early exit check: we know it's not legit MSE if > max PadA
//|     pad_a_len_ = peer_io->read_buffer_size();
        // [upstream-bug: UB-handshake-102]
        (*this).pad_a_len_ = (*peer_io).read_buffer_size() as u16;
//|     if (pad_a_len_ > PadaMaxlen)
//|     {
        if (*this).pad_a_len_ > tr_handshake::PadaMaxlen {
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|     peer_io->read_buffer_discard(pad_a_len_);
        (*peer_io).read_buffer_discard((*this).pad_a_len_ as usize);
//|
//|     // send our public key to the peer
//|     pad_b_len_ = send_public_key_and_pad<PadbMaxlen>(peer_io);
        (*this).pad_b_len_ = (*this).send_public_key_and_pad::<{ tr_handshake::PadbMaxlen as usize }>(&mut *peer_io) as u16;
//|     tr_logAddTraceHand(this, fmt::format("sent B->A: Diffie Hellman Yb, PadB... len(PadB) = {}", pad_b_len_));
        // [deviation: handshake.112]
        tr_logAddTraceHand!(&*this, bformat!("sent B->A: Diffie Hellman Yb, PadB... len(PadB) = {}", (*this).pad_b_len_));
//|
//|     set_state(State::AwaitingPadA);
        (*this).set_state(tr_handshake__State::AwaitingPadA);
//|     // LATER, not NOW: recv buffer was just drained and peer was blocking
//|     return ReadState::Later;
        return ReadState::Later;
//| }
    }
}
//|
//| ReadState tr_handshake::read_pad_a(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_pad_a(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     // find the end of PadA by looking for HASH('req1', S)
//|     auto const needle = tr_sha1::digest("req1"sv, get_dh().secret());
        let needle = tr_sha1::digest((sv!("req1"), (*this).get_dh().secret()));
//|
//|     for (; pad_a_len_ <= PadaMaxlen; ++pad_a_len_)
//|     {
        while (*this).pad_a_len_ <= tr_handshake::PadaMaxlen {
//|         static auto constexpr Needlen = std::size(needle);
            const Needlen: usize = std::mem::size_of::<tr_sha1_digest_t>();
//|         if (peer_io->read_buffer_size() < Needlen)
//|         {
            if (*peer_io).read_buffer_size() < Needlen {
//|             tr_logAddTraceHand(
//|                 this,
//|                 fmt::format("in read_pad_a... need {}, read {}, have {}", Needlen, pad_a_len_, peer_io->read_buffer_size()));
                // [deviation: handshake.113]
                tr_logAddTraceHand!(&*this, bformat!("in read_pad_a... need {}, read {}, have {}", Needlen, (*this).pad_a_len_, (*peer_io).read_buffer_size()));
//|             return ReadState::Later;
                return ReadState::Later;
//|         }
            }
//|
//|         if (peer_io->read_buffer_starts_with(needle))
//|         {
            if (*peer_io).read_buffer_starts_with(&needle) {
//|             tr_logAddTraceHand(this, "found HASH('req1', S)!");
                tr_logAddTraceHand!(&*this, b"found HASH('req1', S)!".to_vec());
//|             peer_io->read_buffer_discard(Needlen);
                (*peer_io).read_buffer_discard(Needlen);
//|             set_state(State::AwaitingCryptoProvide);
                (*this).set_state(tr_handshake__State::AwaitingCryptoProvide);
//|             return ReadState::Now;
                return ReadState::Now;
//|         }
            }
//|
//|         peer_io->read_buffer_discard(1U);
            (*peer_io).read_buffer_discard(1);
//|     }
            (*this).pad_a_len_ = (*this).pad_a_len_.wrapping_add(1);
        }
//|
//|     tr_logAddTraceHand(this, "couldn't find HASH('req1', S)");
        tr_logAddTraceHand!(&*this, b"couldn't find HASH('req1', S)".to_vec());
//|     return done(false);
        return Self::done(this, false);
//| }
    }
}

//|
//| ReadState tr_handshake::read_crypto_provide(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_crypto_provide(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     /* HASH('req2', SKEY) xor HASH('req3', S), ENCRYPT(VC, crypto_provide, len(PadC)) */
//|     auto x_or = tr_sha1_digest_t{};
        let mut x_or = tr_sha1_digest_t::default();
//|     static auto constexpr Needlen = std::size(x_or) + /* HASH('req2', SKEY) xor HASH('req3', S) */
//|         std::size(VC) + sizeof(crypto_provide_) + sizeof(pad_c_len_);
        // [no-equivalent: static constexpr is a const item; std::size(x_or) is the array length]
        const Needlen: usize = std::mem::size_of::<tr_sha1_digest_t>() + tr_handshake::VC.len() + std::mem::size_of::<u32>() + std::mem::size_of::<u16>();
//|
//|     if (peer_io->read_buffer_size() < Needlen)
//|     {
        if (*peer_io).read_buffer_size() < Needlen {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     /* This next piece is HASH('req2', SKEY) xor HASH('req3', S) ...
//|      * we can get the first half of that (the obfuscatedTorrentHash)
//|      * by building the latter and xor'ing it with what the peer sent us */
//|     tr_logAddTraceHand(this, "reading obfuscated torrent hash...");
        tr_logAddTraceHand!(&*this, b"reading obfuscated torrent hash...".to_vec());
//|     peer_io->read_bytes(std::data(x_or), std::size(x_or));
        (*peer_io).read_bytes(x_or.as_mut_ptr() as *mut c_void, x_or.len());
//|
//|     auto obfuscated_hash = tr_sha1_digest_t{};
        let mut obfuscated_hash = tr_sha1_digest_t::default();
//|     auto const req3 = tr_sha1::digest("req3"sv, get_dh().secret());
        let req3 = tr_sha1::digest((sv!("req3"), (*this).get_dh().secret()));
//|     for (size_t i = 0; i < std::size(obfuscated_hash); ++i)
//|     {
        for i in 0..obfuscated_hash.len() {
//|         obfuscated_hash[i] = x_or[i] ^ req3[i];
            obfuscated_hash[i] = x_or[i] ^ req3[i];
//|     }
        }
//|
//|     if (auto const info = mediator_->torrent_from_obfuscated(obfuscated_hash); info && info->is_running)
//|     {
        // SAFETY: the mediator outlives this handshake, as in upstream
        let info = unsafe { (*(*this).mediator_).torrent_from_obfuscated(&obfuscated_hash) };
        if info.is_some() && info.as_ref().unwrap().is_running {
            let info = info.unwrap();
//|         tr_logAddTraceHand(this, fmt::format("got INCOMING connection's MSE handshake for torrent [{}]", info->id));
            // [deviation: handshake.151]
            tr_logAddTraceHand!(&*this, bformat!("got INCOMING connection's MSE handshake for torrent [{}]", info.id));
//|         peer_io->set_torrent_hash(info->info_hash);
            (*peer_io).set_torrent_hash(&info.info_hash);
//|     }
//|     else
//|     {
        } else {
//|         tr_logAddTraceHand(this, "we are not running that torrent...");
            tr_logAddTraceHand!(&*this, b"we are not running that torrent...".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     /* next part: ENCRYPT(VC, crypto_provide, len(PadC), */
//|     auto const& info_hash = peer_io->torrent_hash();
        // [deviation: handshake.152]
        let info_hash: tr_sha1_digest_t = *(*peer_io).torrent_hash();
//|     TR_ASSERT_MSG(info_hash != tr_sha1_digest_t{}, "read_crypto_provide requires an info_hash");
        TR_ASSERT_MSG!(info_hash != tr_sha1_digest_t::default(), b"read_crypto_provide requires an info_hash");
//|     peer_io->decrypt_init(peer_io->is_incoming(), get_dh(), info_hash);
        (*peer_io).decrypt_init((*peer_io).is_incoming(), (*this).get_dh(), &info_hash);
//|
//|     auto vc_in = vc_t{};
        let mut vc_in = tr_handshake__vc_t::default();
//|     peer_io->read_bytes(std::data(vc_in), std::size(vc_in));
        (*peer_io).read_bytes(vc_in.as_mut_ptr() as *mut c_void, vc_in.len());
//|     if (vc_in != VC)
//|     {
        if vc_in != tr_handshake::VC {
//|         tr_logAddTraceHand(this, "peer's VC is not all 0");
            tr_logAddTraceHand!(&*this, b"peer's VC is not all 0".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     peer_io->read_uint32(&crypto_provide_);
        (*peer_io).read_uint32(&mut (*this).crypto_provide_);
//|     tr_logAddTraceHand(this, fmt::format("crypto_provide is {}", crypto_provide_));
        // [deviation: handshake.151]
        tr_logAddTraceHand!(&*this, bformat!("crypto_provide is {}", (*this).crypto_provide_));
//|
//|     peer_io->read_uint16(&pad_c_len_);
        (*peer_io).read_uint16(&mut (*this).pad_c_len_);
//|     tr_logAddTraceHand(this, fmt::format("len(PadC) is {}", pad_c_len_));
        // [deviation: handshake.151]
        tr_logAddTraceHand!(&*this, bformat!("len(PadC) is {}", (*this).pad_c_len_));
//|     if (pad_c_len_ > PadcMaxlen)
//|     {
        if (*this).pad_c_len_ > tr_handshake::PadcMaxlen {
//|         tr_logAddTraceHand(this, "peer's PadC is too big");
            tr_logAddTraceHand!(&*this, b"peer's PadC is too big".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     set_state(State::AwaitingPadC);
        (*this).set_state(tr_handshake__State::AwaitingPadC);
//|     return ReadState::Now;
        return ReadState::Now;
//| }
    } }
//|
//| ReadState tr_handshake::read_pad_c(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_pad_c(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     if (auto const needlen = pad_c_len_ + sizeof(ia_len_); peer_io->read_buffer_size() < needlen)
        let needlen = (*this).pad_c_len_ as usize + std::mem::size_of::<u16>();
        if (*peer_io).read_buffer_size() < needlen {
//|     {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     // read the throwaway padc
//|     peer_io->read_buffer_discard(pad_c_len_);
        (*peer_io).read_buffer_discard((*this).pad_c_len_ as usize);
//|
//|     /* read ia_len */
//|     peer_io->read_uint16(&ia_len_);
        (*peer_io).read_uint16(&mut (*this).ia_len_);
//|     tr_logAddTraceHand(this, fmt::format("len(IA) is {}", ia_len_));
        // [deviation: handshake.151]
        tr_logAddTraceHand!(&*this, bformat!("len(IA) is {}", (*this).ia_len_));
//|     set_state(State::AwaitingIa);
        (*this).set_state(tr_handshake__State::AwaitingIa);
//|     return ReadState::Now;
        return ReadState::Now;
//| }
    } }
//|
//| ReadState tr_handshake::read_ia(tr_peerIo* peer_io)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn read_ia(this: *mut Self, peer_io: *mut tr_peerIo) -> ReadState {
//|     size_t const needlen = ia_len_;
        let needlen: usize = (*this).ia_len_ as usize;
//|
//|     tr_logAddTraceHand(this, fmt::format("reading IA... have {}, need {}", peer_io->read_buffer_size(), needlen));
        // [deviation: handshake.151]
        tr_logAddTraceHand!(&*this, bformat!("reading IA... have {}, need {}", (*peer_io).read_buffer_size(), needlen));
//|
//|     if (peer_io->read_buffer_size() < needlen)
//|     {
        if (*peer_io).read_buffer_size() < needlen {
//|         return ReadState::Later;
            return ReadState::Later;
//|     }
        }
//|
//|     // B->A: ENCRYPT(VC, crypto_select, len(padD), padD), ENCRYPT2(Payload Stream)
//|     auto const& info_hash = peer_io->torrent_hash();
        // [deviation: handshake.152]
        let info_hash: tr_sha1_digest_t = *(*peer_io).torrent_hash();
//|     TR_ASSERT_MSG(info_hash != tr_sha1_digest_t{}, "read_ia requires an info_hash");
        TR_ASSERT_MSG!(info_hash != tr_sha1_digest_t::default(), b"read_ia requires an info_hash");
//|
//|     static auto constexpr BufSize = std::size(VC) + sizeof(crypto_select_) + sizeof(pad_d_len_) + HandshakeSize;
        const BufSize: usize = tr_handshake::VC.len() + std::mem::size_of::<u32>() + std::mem::size_of::<u16>() + tr_handshake::HandshakeSize;
//|     auto outbuf = libtransmission::StackBuffer<BufSize, std::byte>{};
        let mut outbuf = StackBuffer::<BufSize, u8>::default();
//|     peer_io->encrypt_init(peer_io->is_incoming(), get_dh(), info_hash);
        (*peer_io).encrypt_init((*peer_io).is_incoming(), (*this).get_dh(), &info_hash);
//|
//|     // send VC
//|     tr_logAddTraceHand(this, "sending vc");
        tr_logAddTraceHand!(&*this, b"sending vc".to_vec());
//|     outbuf.add(VC);
        outbuf.add__2(&tr_handshake::VC);
//|
//|     /* send crypto_select */
//|     crypto_select_ = get_crypto_select(encryption_mode_, crypto_provide_);
        (*this).crypto_select_ = Self::get_crypto_select((*this).encryption_mode_, (*this).crypto_provide_);
//|     if (crypto_select_ != 0U)
//|     {
        if (*this).crypto_select_ != 0 {
//|         tr_logAddTraceHand(this, fmt::format("selecting crypto mode '{}'", crypto_select_));
            // [deviation: handshake.151]
            tr_logAddTraceHand!(&*this, bformat!("selecting crypto mode '{}'", (*this).crypto_select_));
//|         outbuf.add_uint32(crypto_select_);
            outbuf.add_uint32((*this).crypto_select_);
//|     }
//|     else
        } else {
//|     {
//|         tr_logAddTraceHand(this, "peer didn't offer an encryption mode we like.");
            tr_logAddTraceHand!(&*this, b"peer didn't offer an encryption mode we like.".to_vec());
//|         return done(false);
            return Self::done(this, false);
//|     }
        }
//|
//|     tr_logAddTraceHand(this, "sending pad d");
        tr_logAddTraceHand!(&*this, b"sending pad d".to_vec());
//|
//|     /* ENCRYPT(VC, crypto_select, len(PadD), PadD
//|      * PadD is reserved for future extensions to the handshake...
//|      * standard practice at this time is for it to be zero-length */
//|     outbuf.add_uint16(0U);
        outbuf.add_uint16(0);
//|
//|     // send it
//|     peer_io->write(outbuf, false);
        (*peer_io).write::<u8>(&mut outbuf, false);
//|
//|     /* maybe de-encrypt our connection */
//|     if (crypto_select_ == CryptoProvidePlaintext)
//|     {
        if (*this).crypto_select_ == tr_handshake::CryptoProvidePlaintext {
//|         TR_ASSERT(std::empty(outbuf));
            TR_ASSERT!(outbuf.empty());
//|
//|         // All future communications will use ENCRYPT2()
//|         peer_io->encrypt_disable();
            (*peer_io).encrypt_disable();
//|         peer_io->decrypt_disable(ia_len_);
            (*peer_io).decrypt_disable((*this).ia_len_ as usize);
//|     }
        }
//|
//|     /* now await the handshake */
//|     set_state(State::AwaitingHandshake);
        (*this).set_state(tr_handshake__State::AwaitingHandshake);
//|     return ReadState::Now;
        return ReadState::Now;
//| }
    } }
//|
//| // ---
//|
//| ReadState tr_handshake::can_read(tr_peerIo* peer_io, void* vhandshake, size_t* piece)
impl tr_handshake {
//| {
    fn can_read(peer_io: *mut tr_peerIo, vhandshake: *mut c_void, piece: &mut usize) -> ReadState {
//|     auto* handshake = static_cast<tr_handshake*>(vhandshake);
        let mut handshake: *mut tr_handshake = vhandshake as *mut tr_handshake;
//|
//|     /* no piece data in handshake */
//|     *piece = 0;
        *piece = 0;
//|
//|     tr_logAddTraceHand(handshake, fmt::format("handling can_read; state is [{}]", handshake->state_string()));
        // [deviation: handshake.151]
        // SAFETY: vhandshake is the handshake registered by the ctor, alive while the callbacks are set; peer_io is the live io calling us
        unsafe { tr_logAddTraceHand!(&*handshake, bformat!("handling can_read; state is [{}]", shim::B((*handshake).state_string__2()))); }
//|
//|     auto ret = ReadState::Now;
        let mut ret = ReadState::Now;
//|     while (ret == ReadState::Now)
//|     {
        while ret == ReadState::Now {
//|         switch (handshake->state())
//|         {
            // SAFETY: as above; each call re-derives its references from the raw pointers
            match unsafe { (*handshake).state() } {
//|         case State::AwaitingHandshake:
                tr_handshake__State::AwaitingHandshake => {
//|             ret = handshake->read_handshake(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_handshake(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingPeerId:
                tr_handshake__State::AwaitingPeerId => {
//|             ret = handshake->read_peer_id(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_peer_id(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingYa:
                tr_handshake__State::AwaitingYa => {
//|             ret = handshake->read_ya(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_ya(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingPadA:
                tr_handshake__State::AwaitingPadA => {
//|             ret = handshake->read_pad_a(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_pad_a(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingCryptoProvide:
                tr_handshake__State::AwaitingCryptoProvide => {
//|             ret = handshake->read_crypto_provide(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_crypto_provide(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingPadC:
                tr_handshake__State::AwaitingPadC => {
//|             ret = handshake->read_pad_c(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_pad_c(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingIa:
                tr_handshake__State::AwaitingIa => {
//|             ret = handshake->read_ia(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_ia(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingYb:
                tr_handshake__State::AwaitingYb => {
//|             ret = handshake->read_yb(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_yb(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingVc:
                tr_handshake__State::AwaitingVc => {
//|             ret = handshake->read_vc(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_vc(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingCryptoSelect:
                tr_handshake__State::AwaitingCryptoSelect => {
//|             ret = handshake->read_crypto_select(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_crypto_select(handshake, peer_io) };
//|             break;
                }
//|
//|         case State::AwaitingPadD:
                tr_handshake__State::AwaitingPadD => {
//|             ret = handshake->read_pad_d(peer_io);
                    // SAFETY: handshake is the live handshake from the callback, and peer_io is the live io; both outlive this call, as upstream
                    ret = unsafe { Self::read_pad_d(handshake, peer_io) };
//|             break;
                }
//|
//|         default:
                _ => {
//|             TR_ASSERT_MSG(false, fmt::format("unhandled handshake state {:d}", static_cast<int>(handshake->state())));
                    // [deviation: handshake.151]
                    // SAFETY: as above
                    TR_ASSERT_MSG!(false, &bformat!("unhandled handshake state {}", unsafe { (*handshake).state() }.0 as i32));
//|             return ReadState::Err;
                    return ReadState::Err;
                }
//|         }
            }
//|     }
        }
//|
//|     return ret;
        return ret;
//| }
    } }
//|
//| void tr_handshake::on_error(tr_peerIo* io, tr_error const& error, void* vhandshake)
impl tr_handshake {
//| {
    fn on_error(io: *mut tr_peerIo, error: &tr_error, vhandshake: *mut c_void) {
//|     auto* handshake = static_cast<tr_handshake*>(vhandshake);
        let mut handshake: *mut tr_handshake = vhandshake as *mut tr_handshake;
        // SAFETY: vhandshake is the handshake registered by the ctor and io is the live io calling us; every use re-derives a short-lived reference from the raw pointers (D-080)
        unsafe {
//|
//|     auto const retry_plain = [&]()
        let retry_plain = || {
//|     {
//|         handshake->send_handshake(io);
            (*handshake).send_handshake(&mut *io);
//|         handshake->set_state(State::AwaitingHandshake);
            (*handshake).set_state(tr_handshake__State::AwaitingHandshake);
//|     };
        };
//|     auto const fail = [&]()
//|     {
        let fail = || {
//|         tr_logAddTraceHand(handshake, fmt::format("handshake socket err: {:s} ({:d})", error.message(), error.code()));
            // [deviation: handshake.151]
            tr_logAddTraceHand!(&*handshake, bformat!("handshake socket err: {} ({})", shim::B(error.message()), error.code()));
//|         handshake->done(false);
            Self::done(handshake, false);
//|     };
        };
//|
//|     handshake->maybe_recycle_dh();
        (*handshake).maybe_recycle_dh();
//|
//|     if (io->is_utp() && !io->is_incoming() && handshake->is_state(State::AwaitingYb))
//|     {
        if (*io).is_utp() && !(*io).is_incoming() && (*handshake).is_state(tr_handshake__State::AwaitingYb) {
//|         // the peer probably doesn't speak µTP.
//|
//|         auto const info_hash = io->torrent_hash();
            let info_hash: tr_sha1_digest_t = *(*io).torrent_hash();
//|         auto const info = handshake->mediator_->torrent(info_hash);
            let info = (*(*handshake).mediator_).torrent(&info_hash);
//|
//|         /* Don't mark a peer as non-µTP unless it's really a connect failure. */
//|         if ((error.code() == ETIMEDOUT || error.code() == ECONNREFUSED) && info)
            if (error.code() == libc::ETIMEDOUT || error.code() == libc::ECONNREFUSED) && info.is_some() {
//|         {
//|             handshake->mediator_->set_utp_failed(info_hash, io->socket_address());
                (*(*handshake).mediator_).set_utp_failed(&info_hash, (*io).socket_address());
//|         }
            }
//|
//|         if (io->reconnect())
//|         {
            if (*io).reconnect() {
//|             tr_logAddTraceHand(handshake, "uTP connection failed, trying TCP...");
                tr_logAddTraceHand!(&*handshake, b"uTP connection failed, trying TCP...".to_vec());
//|             if (handshake->encryption_mode_ != TR_CLEAR_PREFERRED)
//|             {
                if (*handshake).encryption_mode_ != TR_CLEAR_PREFERRED {
//|                 handshake->send_ya(io);
                    (*handshake).send_ya(&mut *io);
//|             }
//|             else
                } else {
//|             {
//|                 retry_plain();
                    retry_plain();
//|             }
                }
//|             return;
                return;
//|         }
            }
//|
//|         fail();
            fail();
//|         return;
            return;
//|     }
        }
//|
//|     /* if the error happened while we were sending a public key, we might
//|      * have encountered a peer that doesn't do encryption... reconnect and
//|      * try a plaintext handshake */
//|     if (handshake->is_state(State::AwaitingYb) && handshake->encryption_mode_ != TR_ENCRYPTION_REQUIRED && io->reconnect())
//|     {
        if (*handshake).is_state(tr_handshake__State::AwaitingYb) && (*handshake).encryption_mode_ != TR_ENCRYPTION_REQUIRED && (*io).reconnect() {
//|         tr_logAddTraceHand(handshake, "MSE handshake failed, trying plaintext...");
            tr_logAddTraceHand!(&*handshake, b"MSE handshake failed, trying plaintext...".to_vec());
//|         retry_plain();
            retry_plain();
//|         return;
            return;
//|     }
        }
//|
//|     fail();
        fail();
        }
//| }
    } }
//|
//| // ---
//|
//| bool tr_handshake::build_handshake_message(tr_peerIo* io, libtransmission::BufferWriter<std::byte>& buf) const
impl tr_handshake {
//| {
    fn build_handshake_message(&self, io: &mut tr_peerIo, buf: &mut dyn BufferWriter<u8>) -> bool {
//|     auto const& info_hash = io->torrent_hash();
        // [deviation: handshake.152]
        let info_hash: tr_sha1_digest_t = *io.torrent_hash();
//|     TR_ASSERT_MSG(info_hash != tr_sha1_digest_t{}, "build_handshake_message requires an info_hash");
        TR_ASSERT_MSG!(info_hash != tr_sha1_digest_t::default(), b"build_handshake_message requires an info_hash");
//|
//|     auto const info = mediator_->torrent(info_hash);
        // SAFETY: the mediator outlives this handshake, as in upstream
        let info = unsafe { (*self.mediator_).torrent(&info_hash) };
//|     if (!info || !info->is_running)
//|     {
        if info.is_none() || !info.as_ref().unwrap().is_running {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto flags = tr_bitfield{ HandshakeFlagsBits };
        let info = info.unwrap();
        let mut flags = tr_bitfield::new(tr_handshake::HandshakeFlagsBits);
//|     flags.set(LtepFlag);
        flags.set(tr_handshake::LtepFlag, true);
//|     flags.set(FextFlag);
        flags.set(tr_handshake::FextFlag, true);
//|     if (mediator_->allows_dht())
//|     {
        // SAFETY: the mediator outlives this handshake, as in upstream
        if unsafe { (*self.mediator_).allows_dht() } {
//|         flags.set(DhtFlag);
            flags.set(tr_handshake::DhtFlag, true);
//|     }
        }
//|     auto const flag_bytes = flags.raw();
        let flag_bytes = flags.raw();
//|
//|     buf.add(HandshakeName);
        // [deviation: handshake.153]
        buf.add(tr_handshake::HandshakeName.as_ptr() as *const c_void, tr_handshake::HandshakeName.len());
//|     buf.add(flag_bytes);
        // [deviation: handshake.153]
        buf.add(flag_bytes.as_ptr() as *const c_void, flag_bytes.len());
//|     buf.add(info_hash);
        // [deviation: handshake.153]
        buf.add(info_hash.as_ptr() as *const c_void, info_hash.len());
//|     buf.add(info->client_peer_id);
        // [deviation: handshake.153]
        buf.add(info.client_peer_id.as_ptr() as *const c_void, info.client_peer_id.len());
//|
//|     return true;
        return true;
//| }
    } }
//|
//| bool tr_handshake::send_handshake(tr_peerIo* io)
//| {
impl tr_handshake {
    fn send_handshake(&mut self, io: &mut tr_peerIo) -> bool {
//|     auto msg = libtransmission::StackBuffer<HandshakeSize, std::byte>{};
        let mut msg = StackBuffer::<{ tr_handshake::HandshakeSize }, u8>::default();
//|     if (!build_handshake_message(io, msg))
        if !self.build_handshake_message(io, &mut msg) {
//|     {
//|         return false;
            return false;
//|     }
        }
//|     TR_ASSERT(std::size(msg) == HandshakeSize);
        TR_ASSERT!(msg.size() == tr_handshake::HandshakeSize);
//|     io->write(msg, false);
        io.write::<u8>(&mut msg, false);
//|     have_sent_bittorrent_handshake_ = true;
        self.have_sent_bittorrent_handshake_ = true;
//|     return true;
        return true;
//| }
    } }
//|
//| uint32_t tr_handshake::crypto_provide() const noexcept
//| {
impl tr_handshake {
    fn crypto_provide(&self) -> u32 {
//|     auto provide = uint32_t{};
        let mut provide: u32 = 0;
//|
//|     switch (encryption_mode_)
//|     {
        match self.encryption_mode_ {
//|     case TR_ENCRYPTION_REQUIRED:
            TR_ENCRYPTION_REQUIRED | TR_ENCRYPTION_PREFERRED => {
//|     case TR_ENCRYPTION_PREFERRED:
//|         provide |= CryptoProvideRC4;
                provide |= tr_handshake::CryptoProvideRC4;
//|         break;
            }
//|
//|     case TR_CLEAR_PREFERRED:
            TR_CLEAR_PREFERRED => {
//|         provide |= CryptoProvideRC4 | CryptoProvidePlaintext;
                provide |= tr_handshake::CryptoProvideRC4 | tr_handshake::CryptoProvidePlaintext;
//|         break;
            }
            _ => {}
//|     }
        }
//|
//|     return provide;
        return provide;
//| }
    } }
//|
//| [[nodiscard]] uint32_t tr_handshake::get_crypto_select(tr_encryption_mode encryption_mode, uint32_t crypto_provide) noexcept
//| {
impl tr_handshake {
    fn get_crypto_select(encryption_mode: tr_encryption_mode, crypto_provide: u32) -> u32 {
//|     auto choices = std::array<uint32_t, 2>{};
        let mut choices: [u32; 2] = [0; 2];
//|     int n_choices = 0;
        let mut n_choices: i32 = 0;
//|
//|     switch (encryption_mode)
//|     {
        match encryption_mode {
//|     case TR_ENCRYPTION_REQUIRED:
            TR_ENCRYPTION_REQUIRED => {
//|         choices[n_choices++] = CryptoProvideRC4;
                choices[n_choices as usize] = tr_handshake::CryptoProvideRC4; n_choices += 1;
//|         break;
            }
//|
//|     case TR_ENCRYPTION_PREFERRED:
            TR_ENCRYPTION_PREFERRED => {
//|         choices[n_choices++] = CryptoProvideRC4;
                choices[n_choices as usize] = tr_handshake::CryptoProvideRC4; n_choices += 1;
//|         choices[n_choices++] = CryptoProvidePlaintext;
                choices[n_choices as usize] = tr_handshake::CryptoProvidePlaintext; n_choices += 1;
//|         break;
            }
//|
//|     case TR_CLEAR_PREFERRED:
            TR_CLEAR_PREFERRED => {
//|         choices[n_choices++] = CryptoProvidePlaintext;
                choices[n_choices as usize] = tr_handshake::CryptoProvidePlaintext; n_choices += 1;
//|         choices[n_choices++] = CryptoProvideRC4;
                choices[n_choices as usize] = tr_handshake::CryptoProvideRC4; n_choices += 1;
//|         break;
            }
            _ => {}
//|     }
        }
//|
//|     for (auto const& choice : choices)
        for choice in choices.iter() {
//|     {
//|         if ((crypto_provide & choice) != 0)
            if (crypto_provide & *choice) != 0 {
//|         {
//|             return choice;
                return *choice;
//|         }
            }
//|     }
        }
//|
//|     return 0;
        return 0;
//| }
    } }
//|
//| bool tr_handshake::fire_done(bool is_connected)
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn fire_done(this: *mut Self, is_connected: bool) -> bool {
//|     peer_io_->clear_callbacks();
        // SAFETY: this is the live handshake and peer_io_ is alive for as long as it; no reference to either is held across the on_done call (D-075(e))
        unsafe { (*(*this).peer_io_.get()).clear_callbacks(); }
//|     maybe_recycle_dh();
        (*this).maybe_recycle_dh();
//|
//|     if (!on_done_)
//|     {
        // [deviation: handshake.154]
        // [no-equivalent: DoneFunc is never empty; after the swap below on_done_ is a no-op closure returning false, which gives the same result as the upstream early return]
//|         return false;
//|     }
//|
//|     // handshake could get destroyed inside on_done,
//|     // so handle all our housekeeping *before* calling it
//|
//|     auto cb = DoneFunc{};
        // [deviation: handshake.154]
        let mut cb: tr_handshake__DoneFunc = Box::new(|_: &tr_handshake__Result| false);
//|     std::swap(cb, on_done_);
        std::mem::swap(&mut cb, &mut (*this).on_done_);
//|
//|     return (cb)(Result{ peer_io_, peer_id_, have_read_anything_from_peer_, is_connected });
        return (cb)(&tr_handshake__Result { io: (*this).peer_io_.clone(), peer_id: (*this).peer_id_, read_anything_from_peer: (*this).have_read_anything_from_peer_, is_connected: is_connected });
//| }
    } }
//|
//| void tr_handshake::fire_timer()
//| {
impl tr_handshake {
    // [deviation: handshake.201]
    // SAFETY: caller passes the live handshake (and io) from the can_read/on_error/timer callbacks; no `&mut` to them is held across the on_done callback (D-075(e), handshake.201)
    unsafe fn fire_timer(this: *mut Self) {
//|     tr_logAddTraceHand(this, "timer expired");
        tr_logAddTraceHand!(&*this, b"timer expired".to_vec());
//|     fire_done(false);
        Self::fire_done(this, false);
//| }
    } }
//|
//| std::string_view tr_handshake::state_string(State state) noexcept
//| {
impl tr_handshake {
    fn state_string(state: tr_handshake__State) -> &'static [u8] {
//|     switch (state)
        match state {
//|     {
//|     case State::AwaitingHandshake:
            tr_handshake__State::AwaitingHandshake => {
//|         return "awaiting handshake";
                return b"awaiting handshake";
            }
//|     case State::AwaitingPeerId:
            tr_handshake__State::AwaitingPeerId => {
//|         return "awaiting peer id";
                return b"awaiting peer id";
            }
//|     case State::AwaitingYa:
            tr_handshake__State::AwaitingYa => {
//|         return "awaiting ya";
                return b"awaiting ya";
            }
//|     case State::AwaitingPadA:
            tr_handshake__State::AwaitingPadA => {
//|         return "awaiting pad a";
                return b"awaiting pad a";
            }
//|     case State::AwaitingCryptoProvide:
            tr_handshake__State::AwaitingCryptoProvide => {
//|         return "awaiting crypto provide";
                return b"awaiting crypto provide";
            }
//|     case State::AwaitingPadC:
            tr_handshake__State::AwaitingPadC => {
//|         return "awaiting pad c";
                return b"awaiting pad c";
            }
//|     case State::AwaitingIa:
            tr_handshake__State::AwaitingIa => {
//|         return "awaiting ia";
                return b"awaiting ia";
            }
//|
//|     // outgoing
//|     case State::AwaitingYb:
            tr_handshake__State::AwaitingYb => {
//|         return "awaiting yb";
                return b"awaiting yb";
            }
//|     case State::AwaitingVc:
            tr_handshake__State::AwaitingVc => {
//|         return "awaiting vc";
                return b"awaiting vc";
            }
//|     case State::AwaitingCryptoSelect:
            tr_handshake__State::AwaitingCryptoSelect => {
//|         return "awaiting crypto select";
                return b"awaiting crypto select";
            }
//|     case State::AwaitingPadD:
            tr_handshake__State::AwaitingPadD => {
//|         return "awaiting pad d";
                return b"awaiting pad d";
            }
            _ => {}
//|     }
        }
//|
//|     return "unknown state";
        return b"unknown state";
//| }
    } }
//|
//| tr_handshake::tr_handshake(Mediator* mediator, std::shared_ptr<tr_peerIo> peer_io, tr_encryption_mode mode, DoneFunc on_done)
impl tr_handshake {
    pub fn new(mediator: *mut (dyn tr_handshake__Mediator + 'static), peer_io: shim::SharedPtr<tr_peerIo>, mode_in: tr_encryption_mode, on_done: tr_handshake__DoneFunc) -> Box<Self> {
        // [deviation: handshake.155]
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            dh_: None,
            peer_id_: None,
            state_: tr_handshake__State::AwaitingHandshake,
            encrypted_vc_: None,
            crypto_select_: 0,
            crypto_provide_: 0,
            pad_a_len_: 0,
            pad_b_len_: 0,
            pad_c_len_: 0,
            pad_d_len_: 0,
            ia_len_: 0,
            have_read_anything_from_peer_: false,
            have_sent_bittorrent_handshake_: false,
//|     : on_done_{ std::move(on_done) }
            on_done_: on_done,
//|     , peer_io_{ std::move(peer_io) }
            peer_io_: peer_io,
//|     , timeout_timer_{ mediator->timer_maker().create([this]() { fire_timer(); }) }
            timeout_timer_: None,
//|     , mediator_{ mediator }
            mediator_: mediator,
//|     , encryption_mode_{ mode }
            encryption_mode_: mode_in,
        }));
//| {
        // SAFETY: this_ptr comes from Box::into_raw above and stays valid until the Box::from_raw at the end; mediator and the peer io outlive the handshake, as in upstream
        unsafe {
            // [deviation: handshake.155]
            (*this_ptr).timeout_timer_ = (*mediator).timer_maker().create__2(Box::new(move || {
                // SAFETY: the timer is owned by the handshake, so the handshake is alive whenever it fires
                unsafe { tr_handshake::fire_timer(this_ptr); }
            }));
//|     timeout_timer_->start_single_shot(HandshakeTimeoutSec);
            (*this_ptr).timeout_timer_.as_mut().unwrap().start_single_shot(milliseconds::from(Self::HandshakeTimeoutSec));
//|
//|     peer_io_->set_callbacks(&tr_handshake::can_read, nullptr, &tr_handshake::on_error, this);
            (*(*this_ptr).peer_io_.get()).set_callbacks(Some(Self::can_read), None, Some(Self::on_error), this_ptr as *mut c_void);
//|
//|     if (is_incoming())
            let io_ptr: *mut tr_peerIo = (*this_ptr).peer_io_.get();
//|     {
            if (*this_ptr).is_incoming() {
//|         set_state(State::AwaitingYa);
                (*this_ptr).set_state(tr_handshake__State::AwaitingYa);
//|     }
            }
//|     else if (encryption_mode_ != TR_CLEAR_PREFERRED)
            else if (*this_ptr).encryption_mode_ != TR_CLEAR_PREFERRED {
//|     {
//|         send_ya(peer_io_.get());
                (*this_ptr).send_ya(&mut *io_ptr);
//|     }
            }
//|     else
            else {
//|     {
//|         tr_logAddTraceHand(this, "sending plain handshake");
                tr_logAddTraceHand!(&*this_ptr, b"sending plain handshake".to_vec());
//|         send_handshake(peer_io_.get());
                (*this_ptr).send_handshake(&mut *io_ptr);
//|         set_state(State::AwaitingHandshake);
                (*this_ptr).set_state(tr_handshake__State::AwaitingHandshake);
//|     }
            }
//| }
        }
        // SAFETY: this_ptr came from Box::into_raw in this constructor and is consumed exactly once here
        return unsafe { Box::from_raw(this_ptr) };
    } }
