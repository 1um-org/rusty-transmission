use crate::*;
// [deviation: peer_msgs.400]
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};
// [deviation: peer_msgs.400]
use crate::error::*;
use crate::sv;

// [deviation: peer_msgs.401]
// std::set_difference over sorted slices (C++ operator< on T); shim has no set_difference.
fn set_difference<T: PartialOrd + Copy>(a: &[T], b: &[T], out: &mut Vec<T>) {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] < b[j] {
            out.push(a[i]);
            i += 1;
        } else if b[j] < a[i] {
            j += 1;
        } else {
            i += 1;
            j += 1;
        }
    }
    out.extend_from_slice(&a[i..]);
}
//@ upstream: libtransmission/peer-msgs.h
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
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h" // for tr_direction, tr_block_ind...
use crate::transmission::*;
//|
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/net.h" // tr_socket_address
use crate::net::*;
//| #include "libtransmission/peer-common.h" // for tr_peer
use crate::peer_common::*;
//|
//| class tr_peerIo;
// [no-equivalent: forward declaration]
//| class tr_peerMsgs;
// [no-equivalent: forward declaration]
//| class tr_peer_info;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//|
//| /**
//|  * @addtogroup peers Peers
//|  * @{
//|  */
//|
//| using tr_peer_callback_bt = void (*)(tr_peerMsgs* peer, tr_peer_event const& event, void* client_data);
// SAFETY: an `unsafe fn` pointer type: the callee (peer_callback_bt) needs the live peer and swarm that the caller holds
pub type tr_peer_callback_bt = Option<unsafe fn(*mut (dyn tr_peerMsgs__virtual + 'static), &tr_peer_event, *mut c_void)>;
// [deviation: peer_msgs.477] RW-15f item 6: where a peer's events go. `Swarm` is the swarm that owns the peer (a copy of
// its allocation root; `tr_swarm::peer_callback_bt` is the handler), `Raw` the upstream fn pointer and void* (tests,
// difftest). One field replaces the callback_ / callback_data_ pair, so the swarm handler cannot get the wrong data.
#[derive(Clone, Copy)]
pub enum PeerSink {
    Swarm(std::ptr::NonNull<crate::peer_mgr::tr_swarm>),
    Raw(tr_peer_callback_bt, *mut c_void),
}
//|
//| class tr_peerMsgs : public tr_peer
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_peerMsgs(
// [no-equivalent: declaration; definition in source section]
//|         tr_torrent const& tor,
//|         std::shared_ptr<tr_peer_info> peer_info_in,
//|         tr_peer_id_t peer_id,
//|         bool connection_is_encrypted,
//|         bool connection_is_incoming,
//|         bool connection_is_utp);
// [no-equivalent: declaration; definition in source section]
//|
//|     ~tr_peerMsgs() override;
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_peerMsgs(tr_peerMsgs const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMsgs(tr_peerMsgs&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMsgs& operator=(tr_peerMsgs const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMsgs& operator=(tr_peerMsgs&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     [[nodiscard]] static auto size() noexcept
//|     {
impl tr_peerMsgs {
    pub fn size() -> usize {
//|         return n_peers.load();
        return tr_peerMsgs__n_peers.load(Ordering::SeqCst);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto client_is_choked() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn client_is_choked(&self) -> bool {
//|         return client_is_choked_;
        return self.client_is_choked_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto client_is_interested() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn client_is_interested(&self) -> bool {
//|         return client_is_interested_;
        return self.client_is_interested_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto peer_is_choked() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn peer_is_choked(&self) -> bool {
//|         return peer_is_choked_;
        return self.peer_is_choked_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto peer_is_interested() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn peer_is_interested(&self) -> bool {
//|         return peer_is_interested_;
        return self.peer_is_interested_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_encrypted() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn is_encrypted(&self) -> bool {
//|         return connection_is_encrypted_;
        return self.connection_is_encrypted_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_incoming_connection() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn is_incoming_connection(&self) -> bool {
//|         return connection_is_incoming_;
        return self.connection_is_incoming_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_utp_connection() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn is_utp_connection(&self) -> bool {
//|         return connection_is_utp_;
        return self.connection_is_utp_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& user_agent() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn user_agent(&self) -> &tr_interned_string {
//|         return user_agent_;
        return &self.user_agent_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& peer_id() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn peer_id(&self) -> &tr_peer_id_t {
//|         return peer_id_;
        return &self.peer_id_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_active(tr_direction direction) const noexcept
//|     {
impl tr_peerMsgs {
    pub fn is_active(&self, direction: tr_direction) -> bool {
//|         return is_active_[direction];
        return self.is_active_[direction as usize];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_disconnecting() const noexcept
//|     {
impl tr_peerMsgs {
    pub fn is_disconnecting(&self) -> bool {
//|         return is_disconnecting_;
        return self.is_disconnecting_;
//|     }
    }
}
//|
//|     constexpr void disconnect_soon() noexcept
//|     {
impl tr_peerMsgs {
    pub fn disconnect_soon(&mut self) {
//|         is_disconnecting_ = true;
        self.is_disconnecting_ = true;
//|     }
    }
}
//|
//|     [[nodiscard]] virtual tr_socket_address socket_address() const = 0;
// [no-equivalent: pure virtual; required method of trait tr_peerMsgs__virtual below]
//|
//|     virtual void set_choke(bool peer_is_choked) = 0;
// [no-equivalent: pure virtual; required method of trait tr_peerMsgs__virtual below]
//|     virtual void set_interested(bool client_is_interested) = 0;
// [no-equivalent: pure virtual; required method of trait tr_peerMsgs__virtual below]
//|
//|     virtual void pulse() = 0;
// [no-equivalent: pure virtual; required method of trait tr_peerMsgs__virtual below]
//|
//|     virtual void on_torrent_got_metainfo() noexcept = 0;
// [no-equivalent: pure virtual; required method of trait tr_peerMsgs__virtual below]
//|
//|     virtual void on_piece_completed(tr_piece_index_t) = 0;
// [no-equivalent: pure virtual; required method of trait tr_peerMsgs__virtual below]
//|
//|     static std::shared_ptr<tr_peerMsgs> create(
//|         tr_torrent& torrent,
//|         std::shared_ptr<tr_peer_info> peer_info,
//|         std::shared_ptr<tr_peerIo> io,
//|         tr_peer_id_t peer_id,
//|         tr_peer_callback_bt callback,
//|         void* callback_data);
// [no-equivalent: declaration; definition in source section]
//|
//| protected:
// [no-equivalent: access specifier]
//|     constexpr void set_client_choked(bool val) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_client_choked(&mut self, val: bool) {
//|         client_is_choked_ = val;
        self.client_is_choked_ = val;
//|     }
    }
}
//|
//|     constexpr void set_client_interested(bool val) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_client_interested(&mut self, val: bool) {
//|         client_is_interested_ = val;
        self.client_is_interested_ = val;
//|     }
    }
}
//|
//|     constexpr void set_peer_choked(bool val) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_peer_choked(&mut self, val: bool) {
//|         peer_is_choked_ = val;
        self.peer_is_choked_ = val;
//|     }
    }
}
//|
//|     constexpr void set_peer_interested(bool val) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_peer_interested(&mut self, val: bool) {
//|         peer_is_interested_ = val;
        self.peer_is_interested_ = val;
//|     }
    }
}
//|
//|     constexpr void set_active(tr_direction direction, bool active) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_active(&mut self, direction: tr_direction, active: bool) {
//|         is_active_[direction] = active;
        self.is_active_[direction as usize] = active;
//|     }
    }
}
//|
//|     constexpr void set_user_agent(tr_interned_string val) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_user_agent(&mut self, val: tr_interned_string) {
//|         user_agent_ = val;
        self.user_agent_ = val;
//|     }
    }
}
//|
//|     constexpr void set_peer_id(tr_peer_id_t val) noexcept
//|     {
impl tr_peerMsgs {
    pub(crate) fn set_peer_id(&mut self, val: tr_peer_id_t) {
//|         peer_id_ = val;
        self.peer_id_ = val;
//|     }
    }
}
//|
//| public:
// [no-equivalent: access specifier]
//|     std::shared_ptr<tr_peer_info> const peer_info;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//| private:
// [no-equivalent: access specifier]
//|     static inline auto n_peers = std::atomic<size_t>{};
static tr_peerMsgs__n_peers: AtomicUsize = AtomicUsize::new(0);
//|
//|     // What software the peer is running.
//|     // Derived from the `v` string in LTEP's handshake dictionary, when available.
//|     tr_interned_string user_agent_;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     tr_peer_id_t peer_id_;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     bool const connection_is_encrypted_;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|     bool const connection_is_incoming_;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|     bool const connection_is_utp_;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     std::array<bool, 2> is_active_ = {};
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     // whether or not the peer is choking us.
//|     bool client_is_choked_ = true;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     // whether or not we've indicated to the peer that we would download from them if unchoked
//|     bool client_is_interested_ = false;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     // whether or not we've choked this peer
//|     bool peer_is_choked_ = true;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     // whether or not the peer has indicated it will download from us
//|     bool peer_is_interested_ = false;
// [no-equivalent: field; see struct tr_peerMsgs below]
//|
//|     // whether or not we should free this peer soon.
//|     bool is_disconnecting_ = false;
// [no-equivalent: field; see struct tr_peerMsgs below]
//| };
#[repr(C)]
pub struct tr_peerMsgs {
    pub base: tr_peer,
    pub peer_info: PeerInfoPtr,
    user_agent_: tr_interned_string,
    peer_id_: tr_peer_id_t,
    connection_is_encrypted_: bool,
    connection_is_incoming_: bool,
    connection_is_utp_: bool,
    is_active_: [bool; 2],
    client_is_choked_: bool,
    client_is_interested_: bool,
    peer_is_choked_: bool,
    peer_is_interested_: bool,
    is_disconnecting_: bool,
}
// Trait of the abstract class tr_peerMsgs (pure virtuals of the class body above). Supertrait tr_peer__virtual is the base class's virtuals.
pub trait tr_peerMsgs__virtual: tr_peer__virtual {
    // [deviation: peer_msgs.420]
    fn base_peer_msgs(&self) -> &tr_peerMsgs;
    // [deviation: peer_msgs.420]
    fn base_peer_msgs_mut(&mut self) -> &mut tr_peerMsgs;
    fn socket_address(&self) -> tr_socket_address;
    fn set_choke(&mut self, peer_is_choked: bool);
    fn set_interested(&mut self, client_is_interested: bool);
    // RW-15b: `pulse` is the raw entry `tr_peerMsgsImpl::pulse(this)` (it reaches peer-mgr, so no `&mut` of the peer may be
    // live across it); the swarm reaches it through `as_msgs_impl`.
    fn on_torrent_got_metainfo(&mut self);
    fn on_piece_completed(&mut self, piece: tr_piece_index_t);
    /// RW-15b: the object behind this handle, for the raw entries (`tr_peerMsgsImpl` is the only implementor; `create`
    /// builds every peer). The `&mut` taken for the call ends when it returns.
    fn as_msgs_impl(&mut self) -> *mut tr_peerMsgsImpl;
    /// RW-15b: `maybe_cancel_block_request` for the swarm: writes the Cancel and returns the SentCancel event instead of
    /// publishing it; the swarm handles the event once it is done walking its peers.
    fn maybe_cancel_block_request_event(&mut self, block: tr_block_index_t) -> Option<tr_peer_event>;
}
//|
//| /* @} */
use crate::*;
//@ upstream: libtransmission/peer-msgs.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <bitset>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint8_t, uint32_t, int64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <memory> // std::unique_ptr
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <queue>
// [no-equivalent: #include of C++ standard library]
//| #include <ratio>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <unordered_map>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/cache.h"
use crate::cache::*;
//| #include "libtransmission/clients.h"
use crate::clients::*;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/peer-common.h"
use crate::peer_common::*;
//| #include "libtransmission/peer-io.h"
use crate::peer_io::*;
//| #include "libtransmission/peer-mgr.h"
use crate::peer_mgr::*;
//| #include "libtransmission/peer-msgs.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/torrent-magnet.h"
use crate::torrent_magnet::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-buffer.h"
use crate::tr_buffer::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/version.h"
use crate::version::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//|
//| #ifndef EBADMSG
// [no-equivalent-block: inactive configuration (EBADMSG)]
//| #define EBADMSG EINVAL
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| // initial capacity is big enough to hold a BtPeerMsgs::Piece message
//| using MessageBuffer = libtransmission::StackBuffer<tr_block_info::BlockSize + 16U, std::byte, std::ratio<5, 1>>;
// [deviation: peer_msgs.450]
type MessageBuffer = StackBuffer<{ (tr_block_info::BlockSize + 16) as usize }, u8>;
//| using MessageReader = libtransmission::BufferReader<std::byte>;
type MessageReader = dyn BufferReader<u8>;
//| using MessageWriter = libtransmission::BufferWriter<std::byte>;
type MessageWriter = dyn BufferWriter<u8>;
//|
//| // these values are hardcoded by various BEPs as noted
//| namespace BtPeerMsgs
//| {
mod BtPeerMsgs {
    use crate::sv;
//| // https://www.bittorrent.org/beps/bep_0003.html#peer-messages
//| auto constexpr Choke = uint8_t{ 0 };
pub const Choke: u8 = 0;
//| auto constexpr Unchoke = uint8_t{ 1 };
pub const Unchoke: u8 = 1;
//| auto constexpr Interested = uint8_t{ 2 };
pub const Interested: u8 = 2;
//| auto constexpr NotInterested = uint8_t{ 3 };
pub const NotInterested: u8 = 3;
//| auto constexpr Have = uint8_t{ 4 };
pub const Have: u8 = 4;
//| auto constexpr Bitfield = uint8_t{ 5 };
pub const Bitfield: u8 = 5;
//| auto constexpr Request = uint8_t{ 6 };
pub const Request: u8 = 6;
//| auto constexpr Piece = uint8_t{ 7 };
pub const Piece: u8 = 7;
//| auto constexpr Cancel = uint8_t{ 8 };
pub const Cancel: u8 = 8;
//|
//| // https://www.bittorrent.org/beps/bep_0005.html#bittorrent-protocol-extension
//| auto constexpr DhtPort = uint8_t{ 9 };
pub const DhtPort: u8 = 9;
//|
//| // https://www.bittorrent.org/beps/bep_0006.html
//| auto constexpr FextSuggest = uint8_t{ 13 };
pub const FextSuggest: u8 = 13;
//| auto constexpr FextHaveAll = uint8_t{ 14 };
pub const FextHaveAll: u8 = 14;
//| auto constexpr FextHaveNone = uint8_t{ 15 };
pub const FextHaveNone: u8 = 15;
//| auto constexpr FextReject = uint8_t{ 16 };
pub const FextReject: u8 = 16;
//| auto constexpr FextAllowedFast = uint8_t{ 17 };
pub const FextAllowedFast: u8 = 17;
//|
//| // https://www.bittorrent.org/beps/bep_0010.html
//| // see also LtepMessageIds below
//| auto constexpr Ltep = uint8_t{ 20 };
pub const Ltep: u8 = 20;
//|
//| [[nodiscard]] constexpr std::string_view debug_name(uint8_t type) noexcept
//| {
pub fn debug_name(r#type: u8) -> &'static [u8] {
//|     switch (type)
//|     {
    match r#type {
//|     case Bitfield:
            Bitfield => {
//|         return "bitfield"sv;
                return sv!("bitfield");
            }
//|     case Cancel:
            Cancel => {
//|         return "cancel"sv;
                return sv!("cancel");
            }
//|     case Choke:
            Choke => {
//|         return "choke"sv;
                return sv!("choke");
            }
//|     case FextAllowedFast:
            FextAllowedFast => {
//|         return "fext-allow-fast"sv;
                return sv!("fext-allow-fast");
            }
//|     case FextHaveAll:
            FextHaveAll => {
//|         return "fext-have-all"sv;
                return sv!("fext-have-all");
            }
//|     case FextHaveNone:
            FextHaveNone => {
//|         return "fext-have-none"sv;
                return sv!("fext-have-none");
            }
//|     case FextReject:
            FextReject => {
//|         return "fext-reject"sv;
                return sv!("fext-reject");
            }
//|     case FextSuggest:
            FextSuggest => {
//|         return "fext-suggest"sv;
                return sv!("fext-suggest");
            }
//|     case Have:
            Have => {
//|         return "have"sv;
                return sv!("have");
            }
//|     case Interested:
            Interested => {
//|         return "interested"sv;
                return sv!("interested");
            }
//|     case Ltep:
            Ltep => {
//|         return "ltep"sv;
                return sv!("ltep");
            }
//|     case NotInterested:
            NotInterested => {
//|         return "not-interested"sv;
                return sv!("not-interested");
            }
//|     case Piece:
            Piece => {
//|         return "piece"sv;
                return sv!("piece");
            }
//|     case DhtPort:
            DhtPort => {
//|         return "dht-port"sv;
                return sv!("dht-port");
            }
//|     case Request:
            Request => {
//|         return "request"sv;
                return sv!("request");
            }
//|     case Unchoke:
            Unchoke => {
//|         return "unchoke"sv;
                return sv!("unchoke");
            }
//|     default:
            _ => {
//|         return "unknown"sv;
                return sv!("unknown");
            }
//|     }
        }
//| }
}
//|
//| } // namespace BtPeerMsgs
}
//|
//| namespace LtepMessages
//| {
mod LtepMessages {
//|
//| // https://www.bittorrent.org/beps/bep_0010.html
//| auto constexpr Handshake = uint8_t{ 0 };
pub const Handshake: u8 = 0;
//|
//| } // namespace LtepMessages
}
//|
//| // https://www.bittorrent.org/beps/bep_0010.html
//| // Client-defined extension message IDs that we tell peers about
//| // in the LTEP handshake and will respond to when sent in an LTEP
//| // message.
//| enum LtepMessageIds : uint8_t
//| {
//|     // we support peer exchange (bep 11)
//|     // https://www.bittorrent.org/beps/bep_0011.html
//|     UT_PEX_ID = 1,
const UT_PEX_ID: LtepMessageIds = LtepMessageIds(1);
//|
//|     // we support sending metadata files (bep 9)
//|     // https://www.bittorrent.org/beps/bep_0009.html
//|     // see also MetadataMsgType below
//|     UT_METADATA_ID = 3,
const UT_METADATA_ID: LtepMessageIds = LtepMessageIds(3);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct LtepMessageIds(pub u8);
//|
//| // https://www.bittorrent.org/beps/bep_0009.html
//| namespace MetadataMsgType
//| {
mod MetadataMsgType {
//|
//| auto constexpr Request = 0;
pub const Request: i32 = 0;
//| auto constexpr Data = 1;
pub const Data: i32 = 1;
//| auto constexpr Reject = 2;
pub const Reject: i32 = 2;
//|
//| } // namespace MetadataMsgType
}
// Typed ids (RW-13a): the id spaces above as #[repr(u8)] enums; TryFrom<u8> gives the unknown id back as the error.
// BtPeerMsgs, LtepMessages, LtepMessageIds and MetadataMsgType keep the C++ names and values for the 1:1 text.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtMsg {
    Choke = BtPeerMsgs::Choke,
    Unchoke = BtPeerMsgs::Unchoke,
    Interested = BtPeerMsgs::Interested,
    NotInterested = BtPeerMsgs::NotInterested,
    Have = BtPeerMsgs::Have,
    Bitfield = BtPeerMsgs::Bitfield,
    Request = BtPeerMsgs::Request,
    Piece = BtPeerMsgs::Piece,
    Cancel = BtPeerMsgs::Cancel,
    DhtPort = BtPeerMsgs::DhtPort,
    FextSuggest = BtPeerMsgs::FextSuggest,
    FextHaveAll = BtPeerMsgs::FextHaveAll,
    FextHaveNone = BtPeerMsgs::FextHaveNone,
    FextReject = BtPeerMsgs::FextReject,
    FextAllowedFast = BtPeerMsgs::FextAllowedFast,
    Ltep = BtPeerMsgs::Ltep,
}
impl TryFrom<u8> for BtMsg {
    type Error = u8;
    fn try_from(id: u8) -> Result<Self, u8> {
        Ok(match id {
            BtPeerMsgs::Choke => BtMsg::Choke,
            BtPeerMsgs::Unchoke => BtMsg::Unchoke,
            BtPeerMsgs::Interested => BtMsg::Interested,
            BtPeerMsgs::NotInterested => BtMsg::NotInterested,
            BtPeerMsgs::Have => BtMsg::Have,
            BtPeerMsgs::Bitfield => BtMsg::Bitfield,
            BtPeerMsgs::Request => BtMsg::Request,
            BtPeerMsgs::Piece => BtMsg::Piece,
            BtPeerMsgs::Cancel => BtMsg::Cancel,
            BtPeerMsgs::DhtPort => BtMsg::DhtPort,
            BtPeerMsgs::FextSuggest => BtMsg::FextSuggest,
            BtPeerMsgs::FextHaveAll => BtMsg::FextHaveAll,
            BtPeerMsgs::FextHaveNone => BtMsg::FextHaveNone,
            BtPeerMsgs::FextReject => BtMsg::FextReject,
            BtPeerMsgs::FextAllowedFast => BtMsg::FextAllowedFast,
            BtPeerMsgs::Ltep => BtMsg::Ltep,
            other => return Err(other),
        })
    }
}
/// The extended message ids of BEP 10: 0 is the handshake, the others are the ids we advertise in it.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LtepMsg {
    Handshake = LtepMessages::Handshake,
    UtPex = UT_PEX_ID.0,
    UtMetadata = UT_METADATA_ID.0,
}
impl TryFrom<u8> for LtepMsg {
    type Error = u8;
    fn try_from(id: u8) -> Result<Self, u8> {
        match id {
            x if x == LtepMsg::Handshake as u8 => Ok(LtepMsg::Handshake),
            x if x == LtepMsg::UtPex as u8 => Ok(LtepMsg::UtPex),
            x if x == LtepMsg::UtMetadata as u8 => Ok(LtepMsg::UtMetadata),
            other => Err(other),
        }
    }
}
/// The `msg_type` of a ut_metadata message (BEP 9). The wire carries it as a bencoded integer, so the error is an i64.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MetadataMsg {
    Request = MetadataMsgType::Request as u8,
    Data = MetadataMsgType::Data as u8,
    Reject = MetadataMsgType::Reject as u8,
}
impl TryFrom<i64> for MetadataMsg {
    type Error = i64;
    fn try_from(v: i64) -> Result<Self, i64> {
        match v {
            0 => Ok(MetadataMsg::Request),
            1 => Ok(MetadataMsg::Data),
            2 => Ok(MetadataMsg::Reject),
            other => Err(other),
        }
    }
}
//|
//| auto constexpr MinChokePeriodSec = time_t{ 10 };
const MinChokePeriodSec: i64 = 10;
//|
//| // idle seconds before we send a keepalive
//| auto constexpr KeepaliveIntervalSecs = time_t{ 100 };
const KeepaliveIntervalSecs: i64 = 100;
//|
//| auto constexpr MetadataReqQ = size_t{ 64U };
const MetadataReqQ: usize = 64;
//|
//| auto constexpr PeerReqQDefault = 500U;
const PeerReqQDefault: u32 = 500;
//|
//| // when we're making requests from another peer,
//| // batch them together to send enough requests to
//| // meet our bandwidth goals for the next N seconds
//| auto constexpr RequestBufSecs = time_t{ 10 };
const RequestBufSecs: i64 = 10;

// BUG-09 (UB-peer_io-001 residual, not upstream behaviour): under a download limit the request queue (at least 32 blocks) can need
// longer than the fixed 25 s timeout to drain, so late blocks were cancelled and re-requested, which stalled limited uTP downloads.
// Scale the timeout by the time the whole queue needs at the allowed rate; without a limit it stays RequestTimeoutSecs.
const RequestTimeoutMaxSecs: i64 = 600;
pub(crate) fn request_timeout_secs_for(allowed_bytes_per_sec: Option<u64>, queue_depth: usize) -> i64 {
    let base = tr_peerMsgsImpl::RequestTimeoutSecs;
    match allowed_bytes_per_sec {
        Some(rate) if rate > 0 => {
            let queue_bytes = (queue_depth as u64).saturating_mul(tr_block_info::BlockSize as u64);
            let drain_secs = i64::try_from(queue_bytes.div_ceil(rate)).unwrap_or(i64::MAX);
            base.saturating_add(drain_secs).min(RequestTimeoutMaxSecs.max(base))
        }
        _ => base,
    }
}
//|
//| // ---
//|
//| auto constexpr MaxPexPeerCount = size_t{ 50U };
const MaxPexPeerCount: usize = 50;
//|
//| // ---
//|
//| struct peer_request
//| {
//|     uint32_t index = 0;
// [no-equivalent: field; see struct peer_request below]
//|     uint32_t offset = 0;
// [no-equivalent: field; see struct peer_request below]
//|     uint32_t length = 0;
// [no-equivalent: field; see struct peer_request below]
//|
//|     [[nodiscard]] auto constexpr operator==(peer_request const& that) const noexcept
//|     {
impl peer_request {
    pub fn operator_eq(&self, that: &peer_request) -> bool {
//|         return this->index == that.index && this->offset == that.offset && this->length == that.length;
        return self == that;
//|     }
    }
}
//|
//|     [[nodiscard]] static auto from_block(tr_torrent const& tor, tr_block_index_t block) noexcept
//|     {
impl peer_request {
    pub fn from_block(tor: &tr_torrent, block: tr_block_index_t) -> peer_request {
//|         auto const loc = tor.block_loc(block);
        let loc = tor.block_loc(block);
//|         return peer_request{ loc.piece, loc.piece_offset, tor.block_size(block) };
        return peer_request { index: loc.piece, offset: loc.piece_offset, length: tor.block_size(block) };
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) struct peer_request {
    pub(crate) index: u32,
    pub(crate) offset: u32,
    pub(crate) length: u32,
}
impl peer_request {
    /// <index><begin><length>, the body of Request, Cancel and FextReject.
    pub(crate) fn from_wire(payload: &mut MessageReader) -> Self {
        let index = payload.to_uint32();
        let offset = payload.to_uint32();
        let length = payload.to_uint32();
        peer_request { index, offset, length }
    }
}
impl peer_request {
    pub fn new() -> Self {
        Self::default()
    }
}
//|
//| // ---
//|
//| /* this is raw, unchanged data from the peer regarding
//|  * the current message that it's sending us. */
//| struct tr_incoming
//| {
//|     std::optional<uint32_t> length; // the full message payload length. Includes the +1 for id length
// [no-equivalent: field; see struct tr_incoming below]
//|     std::optional<uint8_t> id; // the protocol message, e.g. BtPeerMsgs::Piece
// [no-equivalent: field; see struct tr_incoming below]
//|     MessageBuffer payload;
// [no-equivalent: field; see struct tr_incoming below]
//|
//|     struct incoming_piece_data
//|     {
//|         explicit incoming_piece_data(uint32_t block_size)
impl tr_incoming__incoming_piece_data {
    pub fn new(block_size: u32) -> Self {
        let mut this = Self {
            have_: tr_bitfield::new(tr_block_info::BlockSize as usize),
//|             : buf{ std::make_unique<Cache::BlockData>(block_size) }
            // [deviation: peer_msgs.052]
            buf: Some(Box::new(vec![0u8; block_size as usize])),
//|             , block_size_{ block_size }
            block_size_: block_size,
        };
//|         {
        this
//|         }
    }
}
//|
//|         [[nodiscard]] bool add_span(size_t begin, size_t end)
//|         {
impl tr_incoming__incoming_piece_data {
    pub fn add_span(&mut self, mut begin: usize, mut end: usize) -> bool {
//|             if (begin > end || end > block_size_)
//|             {
            if begin > end || end > self.block_size_ as usize {
//|                 return false;
                return false;
//|             }
            }
//|
//|             for (; begin < end; ++begin)
//|             {
            while begin < end {
//|                 have_.set(begin);
                self.have_.set(begin, true);
//|             }
                begin = begin.wrapping_add(1);
            }
//|
//|             return true;
            return true;
//|         }
    }
}
//|
//|         [[nodiscard]] auto has_all() const noexcept
//|         {
impl tr_incoming__incoming_piece_data {
    pub fn has_all(&self) -> bool {
//|             return have_.count() >= block_size_;
            return self.have_.count() >= self.block_size_ as usize;
//|         }
    }
}
//|
//|         std::unique_ptr<Cache::BlockData> buf;
// [no-equivalent: field; see struct tr_incoming__incoming_piece_data below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         std::bitset<tr_block_info::BlockSize> have_;
// [no-equivalent: field; see struct tr_incoming__incoming_piece_data below]
//|         uint32_t const block_size_;
// [no-equivalent: field; see struct tr_incoming__incoming_piece_data below]
//|     };
// [gap: std::bitset; tr_bitfield holds the bits of have_]
#[repr(C)]
struct tr_incoming__incoming_piece_data {
    pub buf: Option<Box<Cache__BlockData>>,
    have_: tr_bitfield,
    block_size_: u32,
}
//|
//|     std::unordered_map<tr_block_index_t, incoming_piece_data> blocks;
// [no-equivalent: field; see struct tr_incoming below]
//| };
#[repr(C)]
#[derive(Default)]
struct tr_incoming {
    pub length: Option<u32>,
    pub id: Option<u8>,
    pub payload: MessageBuffer,
    pub blocks: std::collections::HashMap<tr_block_index_t, tr_incoming__incoming_piece_data>,
}
impl tr_incoming {
    pub fn new() -> Self {
        Self::default()
    }
}
//|
//| #define myLogMacro(msgs, level, text) \
//|     do \
//|     { \
//|         if (tr_logLevelIsActive(level)) \
//|         { \
//|             tr_logAddMessage( \
//|                 __FILE__, \
//|                 __LINE__, \
//|                 (level), \
//|                 fmt::format("{:s} [{:s}]: {:s}", (msgs)->display_name(), (msgs)->user_agent().sv(), text), \
//|                 (msgs)->tor_.name()); \
//|         } \
//|     } while (0)
// [deviation: peer_msgs.050]
macro_rules! myLogMacro {
    ($msgs:expr, $level:expr, $text:expr) => {
        if tr_logLevelIsActive($level) {
            // SAFETY: the torrent outlives the peer messages object that logs through it, as upstream
            let tor_name = unsafe { (*($msgs).tor_).name() };
            tr_logAddMessage_str(
                file!(),
                line!() as i64,
                $level,
                // [deviation: peer_msgs.417]
                bformat!("{} [{}]: {}", shim::B(&($msgs).display_name()), shim::B(($msgs).base.user_agent().sv()), shim::B(AsRef::<[u8]>::as_ref(&$text))),
                tor_name,
            );
        }
    };
}
//|
//| #define logdbg(msgs, text) myLogMacro(msgs, TR_LOG_DEBUG, text)
macro_rules! logdbg {
    ($msgs:expr, $text:expr) => {
        myLogMacro!($msgs, TR_LOG_DEBUG, $text)
    };
}
//| #define logtrace(msgs, text) myLogMacro(msgs, TR_LOG_TRACE, text)
macro_rules! logtrace {
    ($msgs:expr, $text:expr) => {
        myLogMacro!($msgs, TR_LOG_TRACE, $text)
    };
}
//| #define logwarn(msgs, text) myLogMacro(msgs, TR_LOG_WARN, text)
macro_rules! logwarn {
    ($msgs:expr, $text:expr) => {
        myLogMacro!($msgs, TR_LOG_WARN, $text)
    };
}
//|
//| using ReadResult = std::pair<ReadState, size_t /*n_piece_data_bytes_read*/>;
type ReadResult = (ReadState, usize);
//|
//| /**
//|  * Low-level communication state information about a connected peer.
//|  *
//|  * This structure remembers the low-level protocol states that we're
//|  * in with this peer, such as active requests, pex messages, and so on.
//|  * Its fields are all private to peer-msgs.c.
//|  *
//|  * Data not directly involved with sending & receiving messages is
//|  * stored in tr_peer, where it can be accessed by both peermsgs and
//|  * the peer manager.
//|  *
//|  * @see tr_peer
//|  * @see tr_peer_info
//|  */
//| class tr_peerMsgsImpl final
//|     : public tr_peerMsgs
//|     , public std::enable_shared_from_this<tr_peerMsgsImpl>
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_peerMsgsImpl(
//|         tr_torrent& torrent_in,
//|         std::shared_ptr<tr_peer_info> peer_info_in,
//|         std::shared_ptr<tr_peerIo> io_in,
//|         tr_peer_id_t peer_id,
//|         tr_peer_callback_bt callback,
//|         void* callback_data)
impl tr_peerMsgsImpl {
    // [deviation: peer_msgs.477] RW-15f item 6: the callback and its data come as one PeerSink
    // [deviation: peer_msgs.479] RW-19b S7a (16-C3): the torrent comes as `&tr_torrent` (upstream `tr_torrent&`); `tor_` is the session table's pointer to it (its Box root, S5), looked up by id, not a pointer derived from the parameter, so the peer's later writes through `tor_` do not go through a shared (read-only) borrow.
    // INVARIANT: torrent_in is live; tor_ is the session table's pointer to it, looked up by id.
    pub fn new(torrent_in: &tr_torrent, peer_info_in: PeerInfoPtr, io_in: shim::SharedPtr<tr_peerIo>, peer_id: tr_peer_id_t, sink: PeerSink, weak_this: shim::WeakPtr<dyn tr_peerMsgs__virtual>) -> Self {
//|         : tr_peerMsgs{ torrent_in,           std::move(peer_info_in), peer_id, io_in->is_encrypted(),
//|                        io_in->is_incoming(), io_in->is_utp() }
//|         , tor_{ torrent_in }
        // SAFETY: io_in is the live peer io passed to this constructor; it is only read here and then moved into io_. The
        // torrent's session is live and its table holds the torrent (registered) under its id; the read ends here.
        let (base, tor_) = unsafe {
            let io = &*io_in.get();
            (
                tr_peerMsgs::new(torrent_in, peer_info_in, peer_id, io.is_encrypted(), io.is_incoming(), io.is_utp()),
                (*torrent_in.session).torrents_.get(torrent_in.id()),
            )
        };
        let this = Self {
            client_sent_ltep_handshake_: false,
            desired_request_count_: 0,
            ut_pex_id_: 0,
            ut_metadata_id_: 0,
            dht_port_: Default::default(),
            peer_requested_: VecDeque::new(),
            pex_: std::array::from_fn(|_| Vec::new()),
            peer_requested_metadata_pieces_: VecDeque::new(),
            client_sent_at_: 0,
            choke_changed_at_: 0,
            request_timeouts_: Vec::new(),
            incoming_: tr_incoming::new(),
            peer_reqq_: None,
            pex_timer_: None,
            base,
            tor_,
//|         , io_{ std::move(io_in) }
            io_: io_in,
//|         , have_{ torrent_in.piece_count() }
            have_: tr_bitfield::new(torrent_in.piece_count() as usize),
//|         , callback_{ callback }
//|         , callback_data_{ callback_data }
            sink_: sink,
            weak_this,
        };
//|     {
//|         if (io_->supports_ltep())
//|         {
//|             send_ltep_handshake();
//|         }
//|
//|         protocol_send_bitfield();
//|
//|         if (session->allowsDHT() && io_->supports_dht())
//|         {
//|             protocol_send_dht_port(session->udpPort());
//|         }
//|
//|         io_->set_callbacks(can_read, did_write, got_error, this);
//|         update_desired_request_count();
//|
//|         update_active();
//|     }
        // the constructor body runs in create_with_sink, on the pointer derived from the final heap allocation (UNS-09b)
        return this;
    }
}
//|
//|     tr_peerMsgsImpl(tr_peerMsgsImpl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMsgsImpl(tr_peerMsgsImpl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMsgsImpl& operator=(tr_peerMsgsImpl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMsgsImpl& operator=(tr_peerMsgsImpl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_peerMsgsImpl() override
//|     {
impl Drop for tr_peerMsgsImpl {
    fn drop(&mut self) {
//|         set_active(TR_UP, false);
        self.base.set_active(TR_UP, false);
//|         set_active(TR_DOWN, false);
        self.base.set_active(TR_DOWN, false);
//|
//|         if (io_)
//|         {
        if !self.io_.is_null() {
//|             io_->clear();
            // SAFETY: io_ is non-null here and owned by this object
            unsafe { (*self.io_.get()).clear() };
//|         }
        }
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] Speed get_piece_speed(uint64_t now, tr_direction dir) const override
//|     {
impl tr_peerMsgsImpl {
    pub fn get_piece_speed(&self, now: u64, dir: tr_direction) -> tr_peer__Speed {
//|         return io_->get_piece_speed(now, dir);
        return self.io_ref().get_piece_speed(now, dir);
//|     }
    }
}
//|
//|     [[nodiscard]] size_t active_req_count(tr_direction dir) const noexcept override
//|     {
impl tr_peerMsgsImpl {
    pub fn active_req_count(&self, dir: tr_direction) -> usize {
//|         switch (dir)
//|         {
        match dir {
//|         case TR_CLIENT_TO_PEER: // requests we sent
            TR_CLIENT_TO_PEER => {
//|             return active_requests.count();
                return self.base.base.active_requests.count();
            }
//|
//|         case TR_PEER_TO_CLIENT: // requests they sent
            TR_PEER_TO_CLIENT => {
//|             return std::size(peer_requested_);
                return self.peer_requested_.len();
            }
//|
//|         default:
            _ => {
//|             TR_ASSERT(0);
                TR_ASSERT!(false);
//|             return {};
                return 0;
            }
//|         }
        }
//|     }
    }
}
//|
//|     [[nodiscard]] tr_socket_address socket_address() const override
//|     {
impl tr_peerMsgsImpl {
    pub fn socket_address(&self) -> tr_socket_address {
//|         return io_->socket_address();
        return self.io_ref().socket_address().clone();
//|     }
    }
}
//|
//|     [[nodiscard]] std::string display_name() const override
//|     {
impl tr_peerMsgsImpl {
    pub fn display_name(&self) -> Vec<u8> {
//|         return socket_address().display_name();
        return self.socket_address().display_name__2();
//|     }
    }
}
//|
//|     [[nodiscard]] tr_bitfield const& has() const noexcept override
//|     {
impl tr_peerMsgsImpl {
    pub fn has(&self) -> &tr_bitfield {
//|         return have_;
        return &self.have_;
//|     }
    }
}
//|
//|     // ---
//|
//|     void ban() override
//|     {
impl tr_peerMsgsImpl {
    pub fn ban(&mut self) {
//|         peer_info->ban();
        // SAFETY: the peer info is kept alive by this object's base, as upstream
        self.base.peer_info.borrow_mut().ban();
//|         disconnect_soon();
        self.base.disconnect_soon();
//|     }
    }
}
//|
//|     void on_torrent_got_metainfo() noexcept override
//|     {
impl tr_peerMsgsImpl {
    pub fn on_torrent_got_metainfo(&mut self) {
//|         // A peer may not be interesting to us anymore after
//|         // sending us metadata, so do a status update
//|         update_active();
        self.update_active();
//|     }
    }
}
//|
//|     void cancel_block_request(tr_block_index_t block)
//|     {
impl tr_peerMsgsImpl {
    // RW-13b, RW-15b: returns the SentCancel event; the caller publishes it (or hands it to the swarm) once this borrow has ended.
    fn cancel_block_request(&mut self, block: tr_block_index_t) -> tr_peer_event {
//|         cancels_sent_to_peer.add(tr_time(), 1);
        self.base.base.cancels_sent_to_peer.add(tr_time(), 1);
//|         active_requests.unset(block);
        self.base.base.active_requests.unset(block as usize);
//|         publish(tr_peer_event::SentCancel(tor_.block_info(), block));
        let event = tr_peer_event::SentCancel(self.tor_ref().block_info(), block);
//|         protocol_send_cancel(peer_request::from_block(tor_, block));
        self.protocol_send_cancel(&peer_request::from_block(self.tor_ref(), block));
        event
//|     }
    }
}
//|
//|     void maybe_cancel_block_request(tr_block_index_t block) override
//|     {
impl tr_peerMsgsImpl {
    pub fn maybe_cancel_block_request(&mut self, block: tr_block_index_t) {
//|         if (active_requests.test(block))
//|         {
//|             cancel_block_request(block);
        // RW-15b: one body with the swarm's form (`maybe_cancel_block_request_event`), published here
        if let Some(event) = self.maybe_cancel_block_request_event(block) {
            self.flush(vec![Step::Event(event)]);
//|         }
        }
//|     }
    }
}
impl tr_peerMsgsImpl {
    /// `maybe_cancel_block_request` without the publish: the SentCancel of the cancelled request is returned (RW-15b).
    pub fn maybe_cancel_block_request_event(&mut self, block: tr_block_index_t) -> Option<tr_peer_event> {
        if self.base.base.active_requests.test(block as usize) {
            Some(self.cancel_block_request(block))
        } else {
            None
        }
    }
}
//|
//|     void set_choke(bool peer_is_choked) override
//|     {
impl tr_peerMsgsImpl {
    pub fn set_choke(&mut self, peer_is_choked: bool) {
//|         auto const now = tr_time();
        let now = tr_time();
//|         auto const fibrillation_time = now - MinChokePeriodSec;
        let fibrillation_time = now - MinChokePeriodSec;
//|
//|         if (choke_changed_at_ > fibrillation_time)
//|         {
        if self.choke_changed_at_ > fibrillation_time {
//|             logtrace(this, fmt::format("Not changing choke to {} to avoid fibrillation", peer_is_choked));
            // [deviation: peer_msgs.051]
            logtrace!(self, bformat!("Not changing choke to {} to avoid fibrillation", peer_is_choked));
//|         }
        }
//|         else if (this->peer_is_choked() != peer_is_choked)
//|         {
        else if self.base.peer_is_choked() != peer_is_choked {
//|             set_peer_choked(peer_is_choked);
            self.base.set_peer_choked(peer_is_choked);
//|
//|             // https://www.bittorrent.org/beps/bep_0006.html#reject-request
//|             // A peer SHOULD choke first and then reject requests so that
//|             // the peer receiving the choke does not re-request the pieces.
//|             protocol_send_choke(peer_is_choked);
            self.protocol_send_choke(peer_is_choked);
//|             if (peer_is_choked)
//|             {
            if peer_is_choked {
//|                 reject_all_requests();
                self.reject_all_requests();
//|             }
            }
//|
//|             choke_changed_at_ = now;
            self.choke_changed_at_ = now;
//|             update_active(TR_CLIENT_TO_PEER);
            self.update_active__2(TR_CLIENT_TO_PEER);
//|         }
        }
//|     }
    }
}
//|
//|     void pulse() override;
// [no-equivalent: declaration; definition in source section]
//|
//|     void on_piece_completed(tr_piece_index_t piece) override
//|     {
impl tr_peerMsgsImpl {
    pub fn on_piece_completed(&mut self, piece: tr_piece_index_t) {
//|         protocol_send_have(piece);
        self.protocol_send_have(piece);
//|
//|         // since we have more pieces now, we might not be interested in this peer
//|         update_interest();
        self.update_interest();
//|     }
    }
}
//|
//|     void set_interested(bool interested) override
//|     {
impl tr_peerMsgsImpl {
    pub fn set_interested(&mut self, interested: bool) {
//|         if (client_is_interested() != interested)
//|         {
        if self.base.client_is_interested() != interested {
//|             set_client_interested(interested);
            self.base.set_client_interested(interested);
//|             protocol_send_interest(interested);
            self.protocol_send_interest(interested);
//|             update_active(TR_PEER_TO_CLIENT);
            self.update_active__2(TR_PEER_TO_CLIENT);
//|         }
        }
//|     }
    }
}
//|
//|     // ---
//|
//|     void request_blocks(tr_block_span_t const* block_spans, size_t n_spans) override
//|     {
impl tr_peerMsgsImpl {
    // RW-13b: the SentRequest events go to `q`, in span order; the caller publishes them once this borrow has ended.
    fn queue_request_blocks(&mut self, block_spans: &[tr_block_span_t], q: &mut Steps) {
        let tor = self.tor_detached();
//|         TR_ASSERT(tor_.client_can_download());
        TR_ASSERT!(tor.client_can_download());
//|         TR_ASSERT(client_is_interested());
        TR_ASSERT!(self.base.client_is_interested());
//|         TR_ASSERT(!client_is_choked());
        TR_ASSERT!(!self.base.client_is_choked());
//|
//|         auto const timeout = tr_time() + RequestTimeoutSecs;
        // BUG-09 (UB-peer_io-001 residual): the timeout scales with the download limit
        // the download limit that applies to this peer (torrent limit, session limit), if any; the derefs sit in this fn's own unchecked-pointer context
        let mut allowed_rate: Option<u64> = None;
        if tor.uses_speed_limit(TR_PEER_TO_CLIENT) {
            allowed_rate = Some(tor.speed_limit(TR_PEER_TO_CLIENT).base_quantity());
        }
        if tor.uses_session_limits() {
            if let Some(session_limit) = self.session_ref().active_speed_limit(TR_PEER_TO_CLIENT) {
                let v = session_limit.base_quantity();
                allowed_rate = Some(allowed_rate.map_or(v, |l| l.min(v)));
            }
        }
        // [deviation: peer_msgs.475]
        let timeout = tr_time() + request_timeout_secs_for(allowed_rate, self.desired_request_count_);
//|         for (auto const *span = block_spans, *span_end = span + n_spans; span != span_end; ++span)
//|         {
        { for span in block_spans.iter() {
//|             auto const [block_begin, block_end] = *span;
            let tr_block_span_t { begin: block_begin, end: block_end } = *span;
// [gap: structured binding over a struct (tr_block_span_t); fields bound by name]
//|             for (auto block = block_begin; block < block_end; ++block)
//|             {
            { let mut block = block_begin; while block < block_end {
//|                 // Note that requests can't cross over a piece boundary.
//|                 // So if a piece isn't evenly divisible by the block size,
//|                 // we need to split our block request info per-piece chunks.
//|                 auto const byte_begin = tor_.block_loc(block).byte;
                let byte_begin = tor.block_loc(block).byte;
//|                 auto const block_size = tor_.block_size(block);
                let block_size = tor.block_size(block);
//|                 auto const byte_end = byte_begin + block_size;
                let byte_end = byte_begin.wrapping_add(block_size as u64);
//|                 for (auto offset = byte_begin; offset < byte_end;)
//|                 {
                { let mut offset = byte_begin; while offset < byte_end {
//|                     auto const loc = tor_.byte_loc(offset);
                    let loc = tor.byte_loc(offset);
//|                     auto const left_in_block = block_size - loc.block_offset;
                    let left_in_block = block_size.wrapping_sub(loc.block_offset);
//|                     auto const left_in_piece = tor_.piece_size(loc.piece) - loc.piece_offset;
                    let left_in_piece = tor.piece_size__2(loc.piece).wrapping_sub(loc.piece_offset);
//|                     auto const req_len = std::min(left_in_block, left_in_piece);
                    let req_len = left_in_block.min(left_in_piece);
//|                     protocol_send_request({ loc.piece, loc.piece_offset, req_len });
                    // [deviation: peer_msgs.409]
                    self.protocol_send_request(&peer_request { index: loc.piece, offset: loc.piece_offset, length: req_len });
//|                     offset += req_len;
                    offset = offset.wrapping_add(req_len as u64);
//|                 }
                } }
//|
//|                 request_timeouts_.emplace_back(block, timeout);
                self.request_timeouts_.push((block, timeout));
//|             }
                block = block.wrapping_add(1); } }
//|
//|             active_requests.set_span(block_begin, block_end);
            self.base.base.active_requests.set_span(block_begin as usize, block_end as usize, true);
//|             publish(tr_peer_event::SentRequest(tor_.block_info(), *span));
            q.push(Step::Event(tr_peer_event::SentRequest(tor.block_info(), *span)));
//|         }
            } }
//|     }
    }
}
//|
//|     void update_active()
//|     {
impl tr_peerMsgsImpl {
    pub fn update_active(&mut self) {
//|         update_active(TR_CLIENT_TO_PEER);
        self.update_active__2(TR_CLIENT_TO_PEER);
//|         update_active(TR_PEER_TO_CLIENT);
        self.update_active__2(TR_PEER_TO_CLIENT);
//|     }
    }
}
//|
//|     void update_active(tr_direction direction)
//|     {
impl tr_peerMsgsImpl {
    pub fn update_active__2(&mut self, direction: tr_direction) {
//|         TR_ASSERT(tr_isDirection(direction));
        TR_ASSERT!(tr_isDirection(direction));
//|         set_active(direction, calculate_active(direction));
        self.base.set_active(direction, self.calculate_active(direction));
//|     }
    }
}
//|
//|     [[nodiscard]] bool calculate_active(tr_direction direction) const
//|     {
impl tr_peerMsgsImpl {
    pub fn calculate_active(&self, direction: tr_direction) -> bool {
        let tor = self.tor_ref();
//|         if (direction == TR_CLIENT_TO_PEER)
//|         {
        if direction == TR_CLIENT_TO_PEER {
//|             return peer_is_interested() && !peer_is_choked();
            return self.base.peer_is_interested() && !self.base.peer_is_choked();
//|         }
        }
//|
//|         // TR_PEER_TO_CLIENT
//|
//|         if (!tor_.has_metainfo())
//|         {
        if !tor.has_metainfo() {
//|             return true;
            return true;
//|         }
        }
//|
//|         auto const active = client_is_interested() && !client_is_choked();
        let active = self.base.client_is_interested() && !self.base.client_is_choked();
//|         TR_ASSERT(!active || !tor_.is_done());
        TR_ASSERT!(!active || !tor.is_done());
//|         return active;
        return active;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     // ---
//|
//|     void update_interest()
//|     {
impl tr_peerMsgsImpl {
    // INTENTIONALLY EMPTY, as upstream (peer-msgs.cc:537-544 is a TODO there too): the interest of the peer is recomputed by peer_mgr's periodic
    // `update_interest` pulse (peer-mgr.cc:1955-2010), so this hook has nothing to do. The calls to it (on_piece_completed and others) stay,
    // as the hook where an immediate `set_interested(isPeerInteresting(..))` would go (RS-03 review: document, do not delete the call).
    pub fn update_interest(&mut self) {
//|         // TODO(ckerr) -- might need to poke the mgr on startup
//|
//|         // additional note (tearfur)
//|         // by "poke the mgr", Charles probably meant calling isPeerInteresting(),
//|         // then pass the result to set_interesting()
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] bool is_valid_request(peer_request const& req) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void reject_all_requests()
//|     {
impl tr_peerMsgsImpl {
    pub fn reject_all_requests(&mut self) {
//|         auto& queue = peer_requested_;
//|
//|         if (auto const must_send_rej = io_->supports_fext(); must_send_rej)
//|         {
        { let must_send_rej = self.io_ref().supports_fext(); if must_send_rej {
//|             std::for_each(std::begin(queue), std::end(queue), [this](peer_request const& req) { protocol_send_reject(req); });
                // protocol_send_reject takes &self and does not touch peer_requested_: both borrows are shared.
                for req in self.peer_requested_.iter() {
                    self.protocol_send_reject(req);
                }
//|         }
        } }
//|
//|         queue.clear();
        self.peer_requested_.clear();
//|     }
    }
}
//|
//|     [[nodiscard]] bool can_add_request_from_peer(peer_request const& req);
// [no-equivalent: declaration; definition in source section]
//|
//|     void on_peer_made_request(peer_request const& req)
//|     {
impl tr_peerMsgsImpl {
    pub fn on_peer_made_request(&mut self, req: &peer_request) {
//|         if (can_add_request_from_peer(req))
//|         {
        if self.can_add_request_from_peer(req) {
//|             peer_requested_.emplace_back(req);
            self.peer_requested_.push_back(*req);
//|
//|             fill_output_buffer(tr_time(), tr_time_msec());
            self.fill_output_buffer(tr_time(), tr_time_msec());
//|         }
//|         else if (io_->supports_fext())
//|         {
        } else if self.io_ref().supports_fext() {
//|             protocol_send_reject(req);
            self.protocol_send_reject(req);
//|         }
        }
//|     }
    }
}
//|
//|     // how many blocks could we request from this peer right now?
//|     [[nodiscard]] size_t max_available_reqs() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void update_desired_request_count()
//|     {
impl tr_peerMsgsImpl {
    pub fn update_desired_request_count(&mut self) {
//|         desired_request_count_ = max_available_reqs();
        self.desired_request_count_ = self.max_available_reqs();
//|     }
    }
}
//|
//|     void maybe_send_block_requests();
// [no-equivalent: declaration; definition in source section]
//|
//|     void check_request_timeout(time_t now);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto client_reqq() const noexcept
//|     {
impl tr_peerMsgsImpl {
    pub fn client_reqq(&self) -> usize {
//|         return session->reqq();
        return self.session_ref().reqq();
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr bool can_xfer_metadata() const noexcept
//|     {
impl tr_peerMsgsImpl {
    pub fn can_xfer_metadata(&self) -> bool {
        let tor = self.tor_ref();
//|         return tor_.is_public() && ut_metadata_id_ != 0U;
        return tor.is_public() && self.ut_metadata_id_ != 0;
//|     }
    }
}
//|
//|     [[nodiscard]] std::optional<int64_t> pop_next_metadata_request()
//|     {
impl tr_peerMsgsImpl {
    pub fn pop_next_metadata_request(&mut self) -> Option<i64> {
//|         auto& reqs = peer_requested_metadata_pieces_;
        let reqs = &mut self.peer_requested_metadata_pieces_;
//|
//|         if (std::empty(reqs))
//|         {
        if reqs.is_empty() {
//|             return {};
            return None;
//|         }
        }
//|
//|         auto next = reqs.front();
        let next = *reqs.front().unwrap();
//|         reqs.pop();
        reqs.pop_front();
//|         return next;
        return Some(next);
//|     }
    }
}
//|
//|     void maybe_send_metadata_requests(time_t now) const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] size_t add_next_metadata_piece();
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] size_t add_next_block(time_t now_sec, uint64_t now_msec);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] size_t fill_output_buffer_impl(time_t now_sec, uint64_t now_msec);
// [no-equivalent: declaration; definition in source section]
//|     void fill_output_buffer(time_t now_sec, uint64_t now_msec)
//|     {
impl tr_peerMsgsImpl {
    pub fn fill_output_buffer(&mut self, now_sec: i64, now_msec: u64) {
//|         while (fill_output_buffer_impl(now_sec, now_msec) != 0U)
//|         {
        while self.fill_output_buffer_impl(now_sec, now_msec) != 0 {
//|         }
        }
//|     }
    }
}
//|
//|     // ---
//|
//|     void send_ltep_handshake();
// [no-equivalent: declaration; definition in source section]
//|     void parse_ltep_handshake(MessageReader& payload);
// [no-equivalent: declaration; definition in source section]
//|     void parse_ut_metadata(MessageReader& payload_in);
// [no-equivalent: declaration; definition in source section]
//|     void parse_ut_pex(MessageReader& payload);
// [no-equivalent: declaration; definition in source section]
//|     void parse_ltep(MessageReader& payload);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr bool can_send_ut_pex() const noexcept
//|     {
impl tr_peerMsgsImpl {
    pub fn can_send_ut_pex(&self) -> bool {
        let tor = self.tor_ref();
//|         // only send pex if both the torrent and peer support it
//|         return tor_.allows_pex() && ut_pex_id_ != 0U;
        return tor.allows_pex() && self.ut_pex_id_ != 0;
//|     }
    }
}
//|
//|     void send_ut_pex();
// [no-equivalent: declaration; definition in source section]
//|
//|     int client_got_block(std::unique_ptr<Cache::BlockData> block_data, tr_block_index_t block);
// [no-equivalent: declaration; definition in source section]
//|     ReadResult read_piece_data(MessageReader& payload);
// [no-equivalent: declaration; definition in source section]
//|     ReadResult process_peer_message(uint8_t id, MessageReader& payload);
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     size_t protocol_send_keepalive() const; // NOLINT(modernize-use-nodiscard)
// [no-equivalent: declaration; definition in source section]
//|
//|     template<typename... Args>
//|     size_t protocol_send_message(uint8_t type, Args const&... args) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     size_t protocol_send_reject(peer_request const& req) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_reject(&self, req: &peer_request) -> usize {
        let io = self.io_ref();
//|         TR_ASSERT(io_->supports_fext());
        TR_ASSERT!(io.supports_fext());
//|         return protocol_send_message(BtPeerMsgs::FextReject, req.index, req.offset, req.length);
        return self.protocol_send_message(MsgWriter::new(BtMsg::FextReject).request(req));
//|     }
    }
}
//|
//|     size_t protocol_send_cancel(peer_request const& req) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_cancel(&self, req: &peer_request) -> usize {
//|         return protocol_send_message(BtPeerMsgs::Cancel, req.index, req.offset, req.length);
        return self.protocol_send_message(MsgWriter::new(BtMsg::Cancel).request(req));
//|     }
    }
}
//|
//|     size_t protocol_send_request(peer_request const& req) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_request(&self, req: &peer_request) -> usize {
//|         TR_ASSERT(is_valid_request(req));
        TR_ASSERT!(self.is_valid_request(req));
//|         return protocol_send_message(BtPeerMsgs::Request, req.index, req.offset, req.length);
        return self.protocol_send_message(MsgWriter::new(BtMsg::Request).request(req));
//|     }
    }
}
//|
//|     size_t protocol_send_dht_port(tr_port const port) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_dht_port(&self, port: tr_port) -> usize {
//|         return protocol_send_message(BtPeerMsgs::DhtPort, port.host());
        return self.protocol_send_message(MsgWriter::new(BtMsg::DhtPort).u16(port.host()));
//|     }
    }
}
//|
//|     size_t protocol_send_have(tr_piece_index_t const index) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_have(&self, index: tr_piece_index_t) -> usize {
//|         static_assert(sizeof(tr_piece_index_t) == sizeof(uint32_t));
        const _: () = assert!(std::mem::size_of::<tr_piece_index_t>() == std::mem::size_of::<u32>());
//|         return protocol_send_message(BtPeerMsgs::Have, index);
        return self.protocol_send_message(MsgWriter::new(BtMsg::Have).u32(index));
//|     }
    }
}
//|
//|     size_t protocol_send_choke(bool const choke) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_choke(&self, choke: bool) -> usize {
//|         return protocol_send_message(choke ? BtPeerMsgs::Choke : BtPeerMsgs::Unchoke);
        return self.protocol_send_message(MsgWriter::new(if choke { BtMsg::Choke } else { BtMsg::Unchoke }));
//|     }
    }
}
//|
//|     void protocol_send_interest(bool const b) const
//|     {
impl tr_peerMsgsImpl {
    pub fn protocol_send_interest(&self, b: bool) {
//|         protocol_send_message(b ? BtPeerMsgs::Interested : BtPeerMsgs::NotInterested);
        self.protocol_send_message(MsgWriter::new(if b { BtMsg::Interested } else { BtMsg::NotInterested }));
//|     }
    }
}
//|
//|     void protocol_send_bitfield();
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     void publish(tr_peer_event const& peer_event)
//|     {
impl tr_peerMsgsImpl {
    // SAFETY: `this` is the live tr_peerMsgsImpl; raw receiver so the re-entrant callback never meets a live `&mut self` (D-088, D-081).
    pub unsafe fn publish(this: *mut Self, peer_event: &tr_peer_event) {
//|         if (callback_ != nullptr)
//|         {
        // [deviation: peer_msgs.477] RW-15f item 6: the sink decides the handler (the swarm's, or the raw callback)
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        let (callback, callback_data): (tr_peer_callback_bt, *mut c_void) = match unsafe { (*this).sink_ } {
            PeerSink::Swarm(swarm) => (Some(crate::peer_mgr::tr_swarm::peer_callback_bt), swarm.as_ptr().cast::<c_void>()),
            PeerSink::Raw(callback, callback_data) => (callback, callback_data),
        };
        if let Some(callback) = callback {
//|             (*callback_)(this, peer_event, callback_data_);
            // [deviation: peer_msgs.421]
            // SAFETY: `this` is the live peer and `callback_data` the swarm registered with it; moved unsafe: the callback type became `unsafe fn` (RS-18)
            unsafe { callback(this as *mut (dyn tr_peerMsgs__virtual + 'static), peer_event, callback_data) };
//|         }
        }
//|     }
    }
}
//|
//|     // ---
//|
//|     static void did_write(tr_peerIo* /*io*/, size_t bytes_written, bool was_piece_data, void* vmsgs);
// [no-equivalent: declaration; definition in source section]
//|     static ReadState can_read(tr_peerIo* io, void* vmsgs, size_t* piece);
// [no-equivalent: declaration; definition in source section]
//|     static void got_error(tr_peerIo* /*io*/, tr_error const& /*error*/, void* vmsgs);
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     bool client_sent_ltep_handshake_ = false;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     size_t desired_request_count_ = 0;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     uint8_t ut_pex_id_ = 0;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|     uint8_t ut_metadata_id_ = 0;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     tr_port dht_port_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     tr_torrent& tor_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     std::shared_ptr<tr_peerIo> const io_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     std::deque<peer_request> peer_requested_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     std::array<std::vector<tr_pex>, NUM_TR_AF_INET_TYPES> pex_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     std::queue<int64_t> peer_requested_metadata_pieces_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     time_t client_sent_at_ = 0;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     time_t choke_changed_at_ = 0;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     std::vector<std::pair<tr_block_index_t, time_t>> request_timeouts_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     tr_incoming incoming_ = {};
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     // if the peer supports the Extension Protocol in BEP 10 and
//|     // supplied a reqq argument, it's stored here.
//|     std::optional<size_t> peer_reqq_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     std::unique_ptr<libtransmission::Timer> pex_timer_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     tr_bitfield have_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     tr_peer_callback_bt const callback_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|     void* const callback_data_;
// [no-equivalent: field; see struct tr_peerMsgsImpl below]
//|
//|     // seconds between periodic send_ut_pex() calls
//|     static auto constexpr SendPexInterval = 90s;
impl tr_peerMsgsImpl {
    pub const SendPexInterval: shim::seconds = shim::seconds(90);
}
//|
//|     // how many seconds we expect the next piece block to arrive
//|     static auto constexpr RequestTimeoutSecs = time_t{ 25 };
impl tr_peerMsgsImpl {
    pub const RequestTimeoutSecs: i64 = 25;
}
//| };
#[repr(C)]
pub struct tr_peerMsgsImpl {
    pub base: tr_peerMsgs,
    client_sent_ltep_handshake_: bool,
    desired_request_count_: usize,
    ut_pex_id_: u8,
    ut_metadata_id_: u8,
    dht_port_: tr_port,
    // INVARIANT: the torrent of this peer's swarm; peers are closed (swarm stop/doomed) before freeTorrent frees the torrent.
    tor_: *mut tr_torrent,
    io_: shim::SharedPtr<tr_peerIo>,
    peer_requested_: VecDeque<peer_request>,
    pex_: [Vec<tr_pex>; NUM_TR_AF_INET_TYPES.0 as usize],
    peer_requested_metadata_pieces_: VecDeque<i64>,
    client_sent_at_: i64,
    choke_changed_at_: i64,
    request_timeouts_: Vec<(tr_block_index_t, i64)>,
    incoming_: tr_incoming,
    peer_reqq_: Option<usize>,
    pex_timer_: Option<Box<dyn Timer>>,
    have_: tr_bitfield,
    sink_: PeerSink,
    weak_this: shim::WeakPtr<dyn tr_peerMsgs__virtual>,
}
impl tr_peerMsgs__virtual for tr_peerMsgsImpl {
    // [deviation: peer_msgs.420]
    fn base_peer_msgs(&self) -> &tr_peerMsgs {
        &self.base
    }
    // [deviation: peer_msgs.420]
    fn base_peer_msgs_mut(&mut self) -> &mut tr_peerMsgs {
        &mut self.base
    }
    fn socket_address(&self) -> tr_socket_address {
        tr_peerMsgsImpl::socket_address(self)
    }
    fn set_choke(&mut self, peer_is_choked: bool) {
        tr_peerMsgsImpl::set_choke(self, peer_is_choked)
    }
    fn set_interested(&mut self, client_is_interested: bool) {
        tr_peerMsgsImpl::set_interested(self, client_is_interested)
    }
    fn on_torrent_got_metainfo(&mut self) {
        tr_peerMsgsImpl::on_torrent_got_metainfo(self)
    }
    fn on_piece_completed(&mut self, piece: tr_piece_index_t) {
        tr_peerMsgsImpl::on_piece_completed(self, piece)
    }
    fn as_msgs_impl(&mut self) -> *mut tr_peerMsgsImpl {
        self
    }
    fn maybe_cancel_block_request_event(&mut self, block: tr_block_index_t) -> Option<tr_peer_event> {
        tr_peerMsgsImpl::maybe_cancel_block_request_event(self, block)
    }
}
impl tr_peer__virtual for tr_peerMsgsImpl {
    fn base(&self) -> &tr_peer {
        &self.base.base
    }
    fn base_mut(&mut self) -> &mut tr_peer {
        &mut self.base.base
    }
    fn get_piece_speed(&self, now: u64, direction: tr_direction) -> tr_peer__Speed {
        tr_peerMsgsImpl::get_piece_speed(self, now, direction)
    }
    fn display_name(&self) -> Vec<u8> {
        tr_peerMsgsImpl::display_name(self)
    }
    fn has(&self) -> &tr_bitfield {
        tr_peerMsgsImpl::has(self)
    }
    fn active_req_count(&self, dir: tr_direction) -> usize {
        tr_peerMsgsImpl::active_req_count(self, dir)
    }
    fn request_blocks(&mut self, block_spans: &[tr_block_span_t]) {
        let mut q = Steps::new();
        self.queue_request_blocks(block_spans, &mut q);
        self.flush(q);
    }
    fn maybe_cancel_block_request(&mut self, block: tr_block_index_t) {
        tr_peerMsgsImpl::maybe_cancel_block_request(self, block)
    }
    fn ban(&mut self) {
        tr_peerMsgsImpl::ban(self)
    }
}
//|
//| // ---
//|
//| [[nodiscard]] constexpr bool is_message_length_correct(tr_torrent const& tor, uint8_t id, uint32_t len)
//| {
// [deviation: peer_msgs.463] remote-input bounds (BUG-04, PW-B1/B2/B5/B6/B7/B8): pure checks used by the handlers below
/// Most pieces a Have or Bitfield may name before metainfo arrives (PW-B1).
pub(crate) const MAX_PIECES_WITHOUT_METAINFO: u32 = 1 << 20;
/// Ceiling for LTEP and unknown message ids, including the id byte (PW-B2).
pub(crate) const MAX_LTEP_MESSAGE_LEN: u32 = 1 << 20;

/// Largest total message length (id byte included) accepted for `id`, checked before the payload is buffered (PW-B2).
pub(crate) fn max_message_len(piece_count: Option<u32>, id: u8) -> u32 {
    match id {
        BtPeerMsgs::Piece => 1 + 4 + 4 + tr_block_info::BlockSize,
        BtPeerMsgs::Bitfield => 1 + piece_count.unwrap_or(MAX_PIECES_WITHOUT_METAINFO).div_ceil(8),
        _ => MAX_LTEP_MESSAGE_LEN,
    }
}

/// Whether a Have index is accepted; without metainfo only indices below the cap are (PW-B1).
pub(crate) fn have_index_accepted(index: u32, metainfo_piece_count: Option<u32>) -> bool {
    match metainfo_piece_count {
        Some(n) => index < n,
        None => index < MAX_PIECES_WITHOUT_METAINFO,
    }
}

/// Whether a peer-supplied piece index names a real piece (PW-B8).
pub(crate) fn piece_index_in_range(index: u32, piece_count: u32) -> bool {
    index < piece_count
}

/// Whether `offset` starts inside a piece of `piece_size` bytes and `offset + length` does not pass its end (PW-B8).
pub(crate) fn block_range_in_piece(offset: u32, length: u64, piece_size: u32) -> bool {
    offset < piece_size && u64::from(offset) + length <= u64::from(piece_size)
}

/// Whether a request's offset and length stay inside its piece, without wrapping (PW-B6).
pub(crate) fn request_fits_in_piece(offset: u32, length: u32, piece_size: u32) -> bool {
    u64::from(offset) + u64::from(length) <= u64::from(piece_size)
}

/// Whether a ut_metadata Data piece lies inside the advertised metadata size, without overflow (PW-B5).
pub(crate) fn metadata_piece_fits(piece: i64, piece_len: usize, total_size: i64) -> bool {
    piece >= 0 && piece.checked_mul(MetadataPieceSize as i64).and_then(|b| b.checked_add(piece_len as i64)).is_some_and(|e| e <= total_size)
}

/// An LTEP port is accepted only in 1..=65535 (PW-B7).
pub(crate) fn ltep_port(p: i64) -> Option<u16> {
    u16::try_from(p).ok().filter(|&port| port > 0)
}

/// An LTEP extension id is accepted only in 0..=255 (PW-B7).
pub(crate) fn ltep_ext_id(v: i64) -> Option<u8> {
    u8::try_from(v).ok()
}

fn is_message_length_correct(tor: &tr_torrent, id: u8, mut len: u32) -> bool {
//|     switch (id)
//|     {
    match id {
//|     case BtPeerMsgs::Choke:
//|     case BtPeerMsgs::Unchoke:
//|     case BtPeerMsgs::Interested:
//|     case BtPeerMsgs::NotInterested:
//|     case BtPeerMsgs::FextHaveAll:
//|     case BtPeerMsgs::FextHaveNone:
//|         return len == 1U;
        BtPeerMsgs::Choke | BtPeerMsgs::Unchoke | BtPeerMsgs::Interested | BtPeerMsgs::NotInterested | BtPeerMsgs::FextHaveAll | BtPeerMsgs::FextHaveNone => return len == 1,
//|
//|     case BtPeerMsgs::Have:
//|     case BtPeerMsgs::FextSuggest:
//|     case BtPeerMsgs::FextAllowedFast:
//|         return len == 5U;
        BtPeerMsgs::Have | BtPeerMsgs::FextSuggest | BtPeerMsgs::FextAllowedFast => return len == 5,
//|
//|     case BtPeerMsgs::Bitfield:
//|         return !tor.has_metainfo() || len == 1 + ((tor.piece_count() + 7U) / 8U);
        BtPeerMsgs::Bitfield => return !tor.has_metainfo() || len == 1 + (tor.piece_count().wrapping_add(7) / 8),
//|
//|     case BtPeerMsgs::Request:
//|     case BtPeerMsgs::Cancel:
//|     case BtPeerMsgs::FextReject:
//|         return len == 13U;
        BtPeerMsgs::Request | BtPeerMsgs::Cancel | BtPeerMsgs::FextReject => return len == 13,
//|
//|     case BtPeerMsgs::Piece:
//|         len -= sizeof(id) + sizeof(uint32_t /*piece*/) + sizeof(uint32_t /*offset*/);
        BtPeerMsgs::Piece => {
            len = len.wrapping_sub(1 + 4 + 4);
//|         return len <= tr_block_info::BlockSize;
            return len <= tr_block_info::BlockSize;
        }
//|
//|     case BtPeerMsgs::DhtPort:
//|         return len == 3U;
        BtPeerMsgs::DhtPort => return len == 3,
//|
//|     case BtPeerMsgs::Ltep:
//|         return len >= 2U;
        BtPeerMsgs::Ltep => return len >= 2,
//|
//|     default: // unrecognized message
//|         return false;
        _ => return false,
//|     }
    }
//| }
}
//|
// [no-equivalent: Rust-only typed writer replacing the variadic protocol_send_message, RW-13a]
// The overloads of get_param_length, add_param and log_param below are the methods of MsgWriter (defined after the
// namespace): u8 / u16 / u32 append big-endian and log " {n}", a byte container appends as is and logs " []".
//| namespace protocol_send_message_helpers
//| {
pub mod protocol_send_message_helpers {
    use super::*;
//| [[nodiscard]] constexpr auto get_param_length(uint8_t param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return sizeof(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| [[nodiscard]] constexpr auto get_param_length(uint16_t param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return sizeof(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| [[nodiscard]] constexpr auto get_param_length(uint32_t param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return sizeof(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| template<typename T>
//| [[nodiscard]] TR_CONSTEXPR20 auto get_param_length(T const& param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return std::size(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| // ---
//|
//| void add_param(MessageWriter& buffer, uint8_t param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     buffer.add_uint8(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| void add_param(MessageWriter& buffer, uint16_t param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     buffer.add_uint16(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| void add_param(MessageWriter& buffer, uint32_t param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     buffer.add_uint32(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| template<typename T>
//| void add_param(MessageWriter& buffer, T const& param) noexcept
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     buffer.add(param);
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| // ---
//|
//| [[nodiscard]] std::string log_param(uint8_t param)
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return fmt::format(" {:d}", static_cast<int>(param));
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| [[nodiscard]] std::string log_param(uint16_t param)
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return fmt::format(" {:d}", static_cast<int>(param));
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| [[nodiscard]] std::string log_param(uint32_t param)
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return fmt::format(" {:d}", static_cast<int>(param));
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| template<typename T>
//| [[nodiscard]] std::string log_param(T const& /*unused*/)
//| {
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|     return " []";
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//| }
// [no-equivalent: member of MsgWriter; body at the end of the namespace]
//|
//| template<typename... Args>
//| [[nodiscard]] std::string build_log_message(uint8_t type, Args const&... args)
//| {
    pub fn build_log_message(w: &MsgWriter) -> Vec<u8> {
//|     auto text = fmt::format("sending '{:s}'", BtPeerMsgs::debug_name(type));
        let mut text = bformat!("sending '{}'", shim::B(BtPeerMsgs::debug_name(w.id as u8)));
//|     (text.append(log_param(args)), ...);
        text.extend_from_slice(&w.log);
//|     return text;
        return text;
//| }
    }
//|
//| template<typename... Args>
//| size_t build_peer_message(MessageWriter& out, uint8_t type, Args const&... args)
//| {
    pub fn build_peer_message(out: &mut MessageWriter, w: &MsgWriter) -> usize {
//|     auto msg_len = sizeof(type);
//|     ((msg_len += get_param_length(args)), ...);
        let msg_len = w.body_len() + std::mem::size_of::<u8>();
//|     out.add_uint32(msg_len);
        out.add_uint32(msg_len as u32);
//|     out.add_uint8(type);
        out.add_uint8(w.id as u8);
//|     (add_param(out, args), ...);
        // the byte containers are copied once, straight from where the caller holds them to the wire buffer
        out.add_slice(&w.head);
        for tail in &w.tails {
            out.add_slice(tail);
        }
//|
//|     return msg_len;
        return msg_len;
//| }
    }
//| } // namespace protocol_send_message_helpers
}
//|

// Shared views of what a peer points at (RW-13a): one unsafe each instead of one at every use. tor_ is the torrent that
// owns this peer, io_ its connection and session the session; all three outlive the peer, as upstream assumes.
impl tr_peerMsgsImpl {
    fn tor_ref(&self) -> &tr_torrent {
        // SAFETY: tor_ is the torrent that owns this peer and outlives it.
        unsafe { &*self.tor_ }
    }
    fn io_ref(&self) -> &tr_peerIo {
        // SAFETY: io_ is this peer's connection, owned for the peer's whole life.
        unsafe { &*self.io_.get() }
    }
    fn session_ref(&self) -> &tr_session {
        // SAFETY: the session outlives every peer it owns.
        unsafe { &*self.base.base.session }
    }
    /// This peer's connection as a shared reference that is not tied to the borrow of `self`.
    fn io_detached<'a>(&self) -> &'a tr_peerIo {
        // SAFETY: io_ is this peer's connection, owned for the peer's whole life; the reference is shared and short-lived.
        unsafe { &*self.io_.get() }
    }
    /// The torrent as a shared reference that is not tied to the borrow of `self`, for handlers that read the torrent
    /// while they change this peer.
    fn tor_detached<'a>(&self) -> &'a tr_torrent {
        // SAFETY: tor_ is the torrent that owns this peer and outlives it; the reference is shared and short-lived.
        unsafe { &*self.tor_ }
    }
}

// Event queue (RW-13b). The handlers below take `&mut self` and do not call out of this object while they run: what
// upstream does in the middle of a handler that can re-enter this object (publish an event, add pex peers, hand a
// metadata piece to the torrent, start a metadata transfer) is pushed to a `Steps` queue instead. The trampoline that
// called the handler (`can_read`, `did_write`, the public entry points that peer-mgr calls) runs the steps, in the
// order they were pushed and after the handler's borrow has ended, so the effects and the events keep upstream's order.
// SmallVec is not a dependency of this crate, so the queue is a Vec.
pub(crate) enum Step {
    /// publish this event
    Event(tr_peer_event),
    /// publish GotBitfield over the bitfield this peer has at that moment
    GotBitfield,
    /// the rest of a Choke without the fast extension, which runs after GotChoke (the wishlist reads the requests then)
    ChokeTail,
    /// the part of the LTEP handshake that runs after GotPort (the pex entry of an incoming peer uses its listen port)
    LtepTail(LtepTail),
    /// answer a peer's LTEP handshake with ours and start ut_pex
    LtepReply,
    /// tr_peerMgrAddPex(TR_PEER_FROM_PEX, ...)
    AddPex(Vec<tr_pex>),
    /// tor_.maybe_start_metadata_transfer(size)
    StartMetadata(i64),
    /// tor_.set_metadata_piece(piece, data)
    MetadataPiece { piece: i64, data: Vec<u8> },
}
pub(crate) type Steps = Vec<Step>;

/// What an LTEP handshake of a peer that connected to us leaves for after GotPort: the compact addresses it announced
/// (4 and 16 bytes) and its request queue size.
pub(crate) struct LtepTail {
    ipv4: Option<Vec<u8>>,
    ipv6: Option<Vec<u8>>,
    reqq: Option<usize>,
}

impl tr_peerMsgsImpl {
    // SAFETY: `this` is the live tr_peerMsgsImpl and the caller holds it alive (keep-alive); it stays raw so no `&mut self`
    // is live across a call that can re-enter this object (D-088, D-075(e)); each step takes its own short `&mut` borrow.
    unsafe fn run_steps(this: *mut Self, steps: Steps) {
        for step in steps {
            match step {
                // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                Step::Event(event) => unsafe { Self::publish(this, &event) },
                Step::GotBitfield => {
                    // [deviation: peer_msgs.414]
                    // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                    let have = unsafe { std::ptr::addr_of_mut!((*this).have_) };
                    // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                    unsafe { Self::publish(this, &tr_peer_event::GotBitfield(have)); }
                }
                // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                Step::ChokeTail => unsafe { (*this).finish_choke() },
                Step::LtepTail(tail) => {
                    if let Some(compact) = tail.ipv4 {
                        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                        let pex = unsafe { (*this).ltep_pex(&compact, false) };
                        // SAFETY: `this` is live per the caller's contract of this `unsafe fn` (SAFETY note on the fn); tor_ is the torrent that owns this peer and outlives it.
                        tr_peerMgrAddPex(unsafe { &*(*this).tor_ }, TR_PEER_FROM_LTEP, std::slice::from_ref(&pex));
                    }
                    if let Some(compact) = tail.ipv6 {
                        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                        let pex = unsafe { (*this).ltep_pex(&compact, true) };
                        // SAFETY: `this` is live per the caller's contract of this `unsafe fn` (SAFETY note on the fn); tor_ is the torrent that owns this peer and outlives it.
                        tr_peerMgrAddPex(unsafe { &*(*this).tor_ }, TR_PEER_FROM_LTEP, std::slice::from_ref(&pex));
                    }
                    if let Some(reqq) = tail.reqq {
                        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                        unsafe { (*this).peer_reqq_ = Some(reqq); }
                    }
                }
                // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                Step::LtepReply => unsafe { Self::reply_to_ltep_handshake(this) },
                Step::AddPex(pex) => {
                    // SAFETY: `this` is live per the caller's contract of this `unsafe fn` (SAFETY note on the fn); tor_ is the torrent that owns this peer and outlives it.
                    tr_peerMgrAddPex(unsafe { &*(*this).tor_ }, TR_PEER_FROM_PEX, &pex);
                }
                // SAFETY: `this` is live per the caller's contract of this `unsafe fn` (SAFETY note on the fn); tor_ is the torrent that owns this peer and outlives it.
                Step::StartMetadata(size) => unsafe { (*(*this).tor_).maybe_start_metadata_transfer(size) },
                // SAFETY: `this` is live per the caller's contract of this `unsafe fn` (SAFETY note on the fn); tor_ is the torrent that owns this peer and outlives it.
                Step::MetadataPiece { piece, data } => unsafe { (*(*this).tor_).set_metadata_piece(piece, data.as_ptr().cast(), data.len()) },
            }
        }
    }

    /// Runs the steps a `&mut self` entry point collected, once its own work is done and nothing of `self` is used after.
    /// RW-15b: peer-mgr no longer reaches it (its pulse and its cancels use the raw `pulse` and
    /// `maybe_cancel_block_request_event`); it serves the `&mut self` entries `request_blocks`, `maybe_cancel_block_request`
    /// and `check_request_timeout` for a caller that holds the peer by `&mut` (the peer_msgs tests).
    fn flush(&mut self, steps: Steps) {
        if steps.is_empty() {
            return;
        }
        let this = self as *mut Self;
        // SAFETY: self is live and its caller keeps it alive; no use of `self` follows, so the raw receiver is the only
        // way into the object while the steps run (D-088).
        unsafe { Self::run_steps(this, steps) }
    }

    /// The pex entry for an address an incoming peer announced in its LTEP handshake: its listen address (which GotPort
    /// may just have changed) with the announced IP.
    fn ltep_pex(&self, compact: &[u8], ipv6: bool) -> tr_pex {
        let peer_info = self.base.peer_info.borrow();
        let mut pex = tr_pex { socket_address: peer_info.listen_socket_address().clone(), flags: peer_info.pex_flags() };
        // the length was checked when the tail was built, so the read succeeds
        let addr = if ipv6 { tr_address::from_compact_ipv6(compact) } else { tr_address::from_compact_ipv4(compact) };
        pex.socket_address.address_ = addr.map(|(addr, _)| addr).unwrap_or_default();
        pex
    }

    fn finish_choke(&mut self) {
        self.base.base.active_requests.set_has_none();
        self.request_timeouts_.clear();
        self.update_active__2(TR_PEER_TO_CLIENT);
    }
}

// Test seam (RW-13b): lets a test queue a request the peer made, without the unchoke-and-throttle dance that would keep
// fill_output_buffer from answering it at once.
#[cfg(test)]
impl tr_peerMsgsImpl {
    pub(crate) fn test_push_peer_request(&mut self, req: peer_request) {
        self.peer_requested_.push_back(req);
    }
}

// Typed message writer (RW-13a, RW-13b): one message described as its id, the fixed-size arguments (`head`, written big-endian),
// the byte containers that follow them (`tails`, borrowed: a piece or a bencoded payload is copied once, into the wire buffer,
// not into the writer first) and `log`, the trace text of the arguments. The 4-byte length prefix and the id are added by
// protocol_send_message_helpers::build_peer_message. Every message puts its fixed-size arguments before its containers.
pub struct MsgWriter<'a> {
    pub id: BtMsg,
    pub head: Vec<u8>,
    pub tails: Vec<&'a [u8]>,
    pub log: Vec<u8>,
}
impl<'a> MsgWriter<'a> {
    pub fn new(id: BtMsg) -> Self {
        MsgWriter { id, head: Vec::new(), tails: Vec::new(), log: Vec::new() }
    }
    /// The length of the arguments on the wire (without the id).
    pub fn body_len(&self) -> usize {
        self.head.len() + self.tails.iter().map(|t| t.len()).sum::<usize>()
    }
    pub fn u8(mut self, v: u8) -> Self {
        TR_ASSERT!(self.tails.is_empty());
        self.head.push(v);
        self.log.extend(bformat!(" {}", v as i32));
        self
    }
    pub fn u16(mut self, v: u16) -> Self {
        TR_ASSERT!(self.tails.is_empty());
        self.head.extend_from_slice(&v.to_be_bytes());
        self.log.extend(bformat!(" {}", v as i32));
        self
    }
    pub fn u32(mut self, v: u32) -> Self {
        TR_ASSERT!(self.tails.is_empty());
        self.head.extend_from_slice(&v.to_be_bytes());
        self.log.extend(bformat!(" {}", v as i32));
        self
    }
    // Container overload (T const&): byte containers such as a bitfield or a bencoded payload.
    // [deviation: peer_msgs.406]
    pub fn bytes(mut self, v: &'a [u8]) -> Self {
        self.tails.push(v);
        self.log.extend_from_slice(b" []");
        self
    }
    /// index, offset, length: the body of Request, Cancel and FextReject.
    pub fn request(self, req: &peer_request) -> Self {
        self.u32(req.index).u32(req.offset).u32(req.length)
    }
    /// An LTEP message: extended id, then the bencoded dictionary (ut_metadata Data appends its piece with `bytes`).
    pub fn ltep(ext_id: u8, dict: &'a [u8]) -> Self {
        MsgWriter::new(BtMsg::Ltep).u8(ext_id).bytes(dict)
    }
}

//| template<typename... Args>
//| size_t tr_peerMsgsImpl::protocol_send_message(uint8_t type, Args const&... args) const
//| {
impl tr_peerMsgsImpl {
    pub fn protocol_send_message(&self, w: MsgWriter<'_>) -> usize {
//|     using namespace protocol_send_message_helpers;
// [no-equivalent: using-directive]
//|
//|     logtrace(this, build_log_message(type, args...));
        logtrace!(self, protocol_send_message_helpers::build_log_message(&w));
//|
//|     auto out = MessageBuffer{};
        let mut out = MessageBuffer::default();
//|     [[maybe_unused]] auto const msg_len = build_peer_message(out, type, args...);
        let msg_len = protocol_send_message_helpers::build_peer_message(&mut out, &w);
//|     TR_ASSERT(is_message_length_correct(tor_, type, msg_len));
        TR_ASSERT!(is_message_length_correct(self.tor_ref(), w.id as u8, msg_len as u32));
//|     auto const n_bytes_added = std::size(out);
        let n_bytes_added = out.size();
//|     io_->write(out, type == BtPeerMsgs::Piece);
        // SAFETY: io_ is this peer's connection, owned for the peer's whole life.
        unsafe { &mut *self.io_.get() }.write(&mut out, w.id == BtMsg::Piece);
//|     return n_bytes_added;
        return n_bytes_added;
//| }
    }
}
//|
//| void tr_peerMsgsImpl::protocol_send_bitfield()
//| {
impl tr_peerMsgsImpl {
    pub fn protocol_send_bitfield(&self) {
//|     bool const fext = io_->supports_fext();
        let fext = self.io_ref().supports_fext();
//|
//|     if (fext && tor_.has_all())
//|     {
        let tor = self.tor_ref();
        if fext && tor.has_all() {
//|         protocol_send_message(BtPeerMsgs::FextHaveAll);
            self.protocol_send_message(MsgWriter::new(BtMsg::FextHaveAll));
//|     }
//|     else if (fext && tor_.has_none())
//|     {
        } else if fext && tor.has_none() {
//|         protocol_send_message(BtPeerMsgs::FextHaveNone);
            self.protocol_send_message(MsgWriter::new(BtMsg::FextHaveNone));
//|     }
//|     else if (!tor_.has_none())
//|     {
        } else if !tor.has_none() {
//|         // https://www.bittorrent.org/beps/bep_0003.html#peer-messages
//|         // Downloaders which don't have anything yet may skip the 'bitfield' message.
//|         protocol_send_message(BtPeerMsgs::Bitfield, tor_.create_piece_bitfield());
            self.protocol_send_message(MsgWriter::new(BtMsg::Bitfield).bytes(&tor.create_piece_bitfield()));
//|     }
        }
//| }
    }
}
//|
//| size_t tr_peerMsgsImpl::protocol_send_keepalive() const
//| {
impl tr_peerMsgsImpl {
    pub fn protocol_send_keepalive(&self) -> usize {
//|     logtrace(this, "sending 'keepalive'");
        logtrace!(self, b"sending 'keepalive'".to_vec());
//|
//|     auto out = MessageBuffer{};
        let mut out = MessageBuffer::default();
//|     out.add_uint32(0);
        out.add_uint32(0);
//|
//|     auto const n_bytes_added = std::size(out);
        let n_bytes_added = out.size();
//|     io_->write(out, false);
        // SAFETY: io_ is this peer's connection, owned for the peer's whole life.
        unsafe { &mut *self.io_.get() }.write(&mut out, false);
//|     return n_bytes_added;
        return n_bytes_added;
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerMsgsImpl::parse_ltep(MessageReader& payload)
//| {
impl tr_peerMsgsImpl {
    fn parse_ltep(&mut self, payload: &mut MessageReader, q: &mut Steps) {
//|     TR_ASSERT(!std::empty(payload));
        TR_ASSERT!(payload.size() != 0);
//|
//|     auto const ltep_msgid = payload.to_uint8();
        let ltep_msgid = payload.to_uint8();
        let ltep_msg = LtepMsg::try_from(ltep_msgid);
//|
//|     if (ltep_msgid == LtepMessages::Handshake)
//|     {
        if ltep_msg == Ok(LtepMsg::Handshake) {
//|         parse_ltep_handshake(payload);
            self.parse_ltep_handshake(payload, q);
//|
//|         // The peer most likely supports LTEP, so send our LTEP handshake in
//|         // case we haven't yet. Usually we would have sent our LTEP handshake
//|         // by this point, unless the peer didn't set the "extended" bit (20)
//|         // in the reserved bytes of the BT handshake.
//|         send_ltep_handshake();
//|
//|         if (can_send_ut_pex())
//|         {
//|             pex_timer_ = session->timerMaker().create([this]() { send_ut_pex(); });
//|             pex_timer_->start_repeating(SendPexInterval);
//|             send_ut_pex();
//|         }
            // runs after the steps above it: see reply_to_ltep_handshake
            q.push(Step::LtepReply);
//|     }
//|     else if (ltep_msgid == UT_PEX_ID)
//|     {
        } else if ltep_msg == Ok(LtepMsg::UtPex) {
//|         parse_ut_pex(payload);
            self.parse_ut_pex(payload, q);
//|     }
//|     else if (ltep_msgid == UT_METADATA_ID)
//|     {
        } else if ltep_msg == Ok(LtepMsg::UtMetadata) {
//|         parse_ut_metadata(payload);
            self.parse_ut_metadata(payload, q);
//|     }
//|     else
//|     {
        } else {
//|         logtrace(this, fmt::format("skipping unknown ltep message ({:d})", static_cast<int>(ltep_msgid)));
            logtrace!(self, bformat!("skipping unknown ltep message ({})", ltep_msgid as i32));
//|     }
        }
//| }
    }

    // The tail of parse_ltep's Handshake branch (the C++ text sits in parse_ltep above), run as a step after the events and
    // calls the handshake queued.
    // SAFETY: `this` is the live tr_peerMsgsImpl and the caller keeps it alive; it is raw because send_ut_pex walks the swarm
    // (this peer included) and no `&mut self` may be live then (D-088/D-089).
    unsafe fn reply_to_ltep_handshake(this: *mut Self) {
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { (*this).send_ltep_handshake(); }
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        if unsafe { (*this).can_send_ut_pex() } {
            // UNS-09b: the timer holds a weak handle (no raw pointer outlives the peer); the call stays unsafe because
            // send_ut_pex is a raw receiver.
            // [deviation: peer_msgs.478] UNS-09b r2: the pex timer captures a weak_this clone and locks it per tick, not the raw peer pointer
            // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn). The AssertSend wraps a weak handle: a WeakPtr's operations are the atomic counts of Arc/Weak, the closure runs on the loop thread only and every deref of the peer goes through a successful lock() there, and a drop on any thread is an atomic decrement that frees only the Arc block (as the IoWatch pair of tr_peerIo::open_socket). The WeakPtr is not Send by itself (the peer is not Send + Sync), hence the wrapper. [deviation: timer.002] BUG-95
            let weak_this = unsafe { shim::AssertSend::new((*this).weak_this.clone()) };
            // SAFETY: `this` is live per the caller's contract of this `unsafe fn`; the session outlives every peer it owns.
            let session = unsafe { &*(*this).base.base.session };
            let timer = session
                .timerMaker()
                .create__2(Box::new(move || {
                    let strong = (*weak_this).lock();
                    if !strong.is_null() {
                        // SAFETY: strong keeps the peer alive for this call; send_ut_pex is a raw receiver (D-088/D-089).
                        unsafe { Self::send_ut_pex(strong.get_unsized() as *mut tr_peerMsgsImpl) }
                    }
                }));
            // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
            unsafe {
                (*this).pex_timer_ = timer;
                (*this).pex_timer_.as_mut().unwrap().start_repeating(Self::SendPexInterval.into());
            }
            // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
            unsafe { Self::send_ut_pex(this); }
        }
    }
}
//|
//| void tr_peerMsgsImpl::parse_ut_pex(MessageReader& payload)
//| {
impl tr_peerMsgsImpl {
    // RW-13b: the peers to add go to `q` as AddPex steps (tr_peerMgrAddPex can re-enter this object).
    fn parse_ut_pex(&mut self, payload: &mut MessageReader, q: &mut Steps) {
//|     if (!tor_.allows_pex())
//|     {
        if !self.tor_ref().allows_pex() {
//|         if (tor_.is_private())
//|         {
            if self.tor_ref().is_private() {
//|             logwarn(this, "got ut pex in private torrent, rejecting");
                logwarn!(self, b"got ut pex in private torrent, rejecting".to_vec());
//|         }
            }
//|         return;
            return;
//|     }
        }
//|
//|     if (auto var = tr_variant_serde::benc().inplace().parse(payload.to_string_view()); var)
//|     {
        if let Some(mut var) = tr_variant_serde::benc().inplace().parse(payload.to_string_view()) {
//|         logtrace(this, "got ut pex");
            logtrace!(self, b"got ut pex".to_vec());
//|
//|         uint8_t const* added = nullptr;
//|         auto added_len = size_t{};
//|         if (tr_variantDictFindRaw(&*var, TR_KEY_added, &added, &added_len))
//|         {
            if let Some(added) = tr_variantDictGet::<&[u8]>(&var, TR_KEY_added) {
//|             uint8_t const* added_f = nullptr;
//|             auto added_f_len = size_t{};
//|             if (!tr_variantDictFindRaw(&*var, TR_KEY_added_f, &added_f, &added_f_len))
//|             {
//|                 added_f_len = 0;
//|                 added_f = nullptr;
//|             }
                // (absent flags are the empty slice: the C++ resets length and pointer to 0/nullptr)
                let added_f: &[u8] = tr_variantDictGet::<&[u8]>(&var, TR_KEY_added_f).unwrap_or(&[]);
//|
//|             auto pex = tr_pex::from_compact_ipv4(added, added_len, added_f, added_f_len);
                // [deviation: peer_msgs.476] the compact peers and flags are passed as slices of the parsed message
                let mut pex = tr_pex::from_compact_ipv4(added, added_f);
//|             pex.resize(std::min(MaxPexPeerCount, std::size(pex)));
                pex.truncate(MaxPexPeerCount.min(pex.len()));
//|             tr_peerMgrAddPex(&tor_, TR_PEER_FROM_PEX, std::data(pex), std::size(pex));
                q.push(Step::AddPex(pex));
//|         }
            }
//|
//|         if (tr_variantDictFindRaw(&*var, TR_KEY_added6, &added, &added_len))
//|         {
            if let Some(added) = tr_variantDictGet::<&[u8]>(&var, TR_KEY_added6) {
//|             uint8_t const* added_f = nullptr;
//|             auto added_f_len = size_t{};
//|             if (!tr_variantDictFindRaw(&*var, TR_KEY_added6_f, &added_f, &added_f_len))
//|             {
//|                 added_f_len = 0;
//|                 added_f = nullptr;
//|             }
                let added_f: &[u8] = tr_variantDictGet::<&[u8]>(&var, TR_KEY_added6_f).unwrap_or(&[]);
//|
//|             auto pex = tr_pex::from_compact_ipv6(added, added_len, added_f, added_f_len);
                // [deviation: peer_msgs.476] the compact peers and flags are passed as slices of the parsed message
                let mut pex = tr_pex::from_compact_ipv6(added, added_f);
//|             pex.resize(std::min(MaxPexPeerCount, std::size(pex)));
                pex.truncate(MaxPexPeerCount.min(pex.len()));
//|             tr_peerMgrAddPex(&tor_, TR_PEER_FROM_PEX, std::data(pex), std::size(pex));
                q.push(Step::AddPex(pex));
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| void tr_peerMsgsImpl::send_ut_pex()
//| {
impl tr_peerMsgsImpl {
    // RW-13b: raw receiver. tr_peerMgrGetPeers walks every peer of the swarm, this one included, so both lists are fetched
    // here before any `&mut self` exists; `send_ut_pex_with` then runs the C++ body on them (same order, same result).
    // SAFETY: `this` is the live tr_peerMsgsImpl and the caller keeps it alive; it stays raw while the swarm is walked (D-088/D-089).
    pub unsafe fn send_ut_pex(this: *mut Self) {
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        if !unsafe { (*this).can_send_ut_pex() } {
            return;
        }
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        let tor = unsafe { (*this).tor_detached() };
        let mut new_pex: [Vec<tr_pex>; 2] = Default::default();
        for i in 0..NUM_TR_AF_INET_TYPES.0 {
            new_pex[i as usize] = tr_peerMgrGetPeers(tor, tr_address_type(i).0, TR_PEERS_CONNECTED, MaxPexPeerCount);
        }
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { (*this).send_ut_pex_with(new_pex); }
    }

    // The body of send_ut_pex; `new_pex_all[i]` is what tr_peerMgrGetPeers returned for address type i.
    fn send_ut_pex_with(&mut self, mut new_pex_all: [Vec<tr_pex>; 2]) {
//|     if (!can_send_ut_pex())
//|     {
        if !self.can_send_ut_pex() {
//|         return;
            return;
//|     }
        }
//|
//|     static auto constexpr MaxPexAdded = size_t{ 50U };
        const MaxPexAdded: usize = 50;
//|     static auto constexpr MaxPexDropped = size_t{ 50U };
        const MaxPexDropped: usize = 50;
//|
//|     auto map = tr_variant::Map{ 4U };
        let mut map = tr_variant__Map::new__2(4);
//|     auto tmpbuf = small::vector<std::byte, std::max(MaxPexAdded, MaxPexDropped) * tr_socket_address::CompactSockAddrMaxBytes>{};
        // [deviation: peer_msgs.150]
        let mut tmpbuf: Vec<u8> = Vec::with_capacity(std::cmp::max(MaxPexAdded, MaxPexDropped) * tr_socket_address::CompactSockAddrMaxBytes as usize);
//|     for (uint8_t i = 0; i < NUM_TR_AF_INET_TYPES; ++i)
//|     {
        { let mut i: u8 = 0; while i < NUM_TR_AF_INET_TYPES.0 {
            'cont: {
//|         static auto constexpr AddedMap = std::array{ TR_KEY_added, TR_KEY_added6 };
            const AddedMap: [tr_quark; 2] = [TR_KEY_added, TR_KEY_added6];
//|         static auto constexpr AddedFMap = std::array{ TR_KEY_added_f, TR_KEY_added6_f };
            const AddedFMap: [tr_quark; 2] = [TR_KEY_added_f, TR_KEY_added6_f];
//|         static auto constexpr DroppedMap = std::array{ TR_KEY_dropped, TR_KEY_dropped6 };
            const DroppedMap: [tr_quark; 2] = [TR_KEY_dropped, TR_KEY_dropped6];
//|         auto const ip_type = static_cast<tr_address_type>(i);
            let ip_type = tr_address_type(i);
//|
//|         auto& old_pex = pex_[i];
//|         auto new_pex = tr_peerMgrGetPeers(&tor_, ip_type, TR_PEERS_CONNECTED, MaxPexPeerCount);
            let mut new_pex = std::mem::take(&mut new_pex_all[i as usize]);
//|         auto added = std::vector<tr_pex>{};
            let mut added: Vec<tr_pex> = Vec::new();
//|         added.reserve(std::size(new_pex));
            added.reserve(new_pex.len());
//|         std::set_difference(
//|             std::begin(new_pex),
//|             std::end(new_pex),
//|             std::begin(old_pex),
//|             std::end(old_pex),
//|             std::back_inserter(added));
// [gap: std::set_difference has no shim function; local helper set_difference below]
            // [deviation: peer_msgs.401]
            set_difference(&new_pex[..], &self.pex_[i as usize][..], &mut added);
//|         auto dropped = std::vector<tr_pex>{};
            let mut dropped: Vec<tr_pex> = Vec::new();
//|         dropped.reserve(std::size(old_pex));
            dropped.reserve(self.pex_[i as usize].len());
//|         std::set_difference(
//|             std::begin(old_pex),
//|             std::end(old_pex),
//|             std::begin(new_pex),
//|             std::end(new_pex),
//|             std::back_inserter(dropped));
// [gap: std::set_difference has no shim function; local helper set_difference below]
            // [deviation: peer_msgs.401]
            set_difference(&self.pex_[i as usize][..], &new_pex[..], &mut dropped);
//|
//|         // Some peers give us error messages if we send
//|         // more than this many peers in a single pex message.
//|         // https://wiki.theory.org/BitTorrentPeerExchangeConventions
//|         added.resize(std::min(std::size(added), MaxPexAdded));
            added.truncate(MaxPexAdded.min(added.len()));
//|         dropped.resize(std::min(std::size(dropped), MaxPexDropped));
            dropped.truncate(MaxPexDropped.min(dropped.len()));
//|
//|         logtrace(
//|             this,
//|             fmt::format(
//|                 "pex: old {:s} peer count {:d}, new peer count {:d}, added {:d}, dropped {:d}",
//|                 tr_ip_protocol_to_sv(ip_type),
//|                 std::size(old_pex),
//|                 std::size(new_pex),
//|                 std::size(added),
//|                 std::size(dropped)));
            logtrace!(
                self,
                bformat!(
                    "pex: old {} peer count {}, new peer count {}, added {}, dropped {}",
                    shim::B(&tr_ip_protocol_to_sv(ip_type)),
                    self.pex_[i as usize].len(),
                    new_pex.len(),
                    added.len(),
                    dropped.len()
                )
            );
//|
//|         // if there's nothing to send, then we're done
//|         if (std::empty(added) && std::empty(dropped))
//|         {
//|             continue;
//|         }
            if added.is_empty() && dropped.is_empty() {
                break 'cont;
            }
//|
//|         // update msgs
//|         std::swap(old_pex, new_pex);
            std::mem::swap(&mut self.pex_[i as usize], &mut new_pex);
//|
//|         // build the pex payload
//|         if (!std::empty(added))
//|         {
            if !added.is_empty() {
//|             // "added"
//|             tmpbuf.clear();
                tmpbuf.clear();
//|             tmpbuf.reserve(std::size(added) * tr_socket_address::CompactSockAddrBytes[i]);
                tmpbuf.reserve(added.len() * tr_socket_address::CompactSockAddrBytes[i as usize] as usize);
//|             tr_pex::to_compact(std::back_inserter(tmpbuf), std::data(added), std::size(added));
                // [deviation: peer_msgs.416]
                tr_pex::to_compact__2(&mut tmpbuf, &added);
//|             TR_ASSERT(std::size(tmpbuf) == std::size(added) * tr_socket_address::CompactSockAddrBytes[i]);
                TR_ASSERT!(tmpbuf.len() == added.len() * tr_socket_address::CompactSockAddrBytes[i as usize] as usize);
//|             map.try_emplace(AddedMap[i], std::string_view{ reinterpret_cast<char*>(std::data(tmpbuf)), std::size(tmpbuf) });
                map.try_emplace(AddedMap[i as usize], &tmpbuf[..]);
//|
//|             // "added.f"
//|             tmpbuf.resize(std::size(added));
                tmpbuf.resize(added.len(), 0);
//|             auto* begin = std::data(tmpbuf);
                let begin: usize = 0;
//|             auto* walk = begin;
                let mut walk: usize = begin;
//|             for (auto const& p : added)
//|             {
                for p in added.iter() {
//|                 *walk++ = std::byte{ p.flags };
                    tmpbuf[walk] = p.flags;
                    walk += 1;
//|             }
                }
//|
//|             auto const f_len = static_cast<size_t>(walk - begin);
                let f_len = walk - begin;
//|             TR_ASSERT(f_len == std::size(added));
                TR_ASSERT!(f_len == added.len());
//|             map.try_emplace(AddedFMap[i], std::string_view{ reinterpret_cast<char*>(begin), f_len });
                map.try_emplace(AddedFMap[i as usize], &tmpbuf[begin..begin + f_len]);
//|         }
            }
//|
//|         if (!std::empty(dropped))
//|         {
            if !dropped.is_empty() {
//|             // "dropped"
//|             tmpbuf.clear();
                tmpbuf.clear();
//|             tmpbuf.reserve(std::size(dropped) * tr_socket_address::CompactSockAddrBytes[i]);
                tmpbuf.reserve(dropped.len() * tr_socket_address::CompactSockAddrBytes[i as usize] as usize);
//|             tr_pex::to_compact(std::back_inserter(tmpbuf), std::data(dropped), std::size(dropped));
                // [deviation: peer_msgs.416]
                tr_pex::to_compact__2(&mut tmpbuf, &dropped);
//|             TR_ASSERT(std::size(tmpbuf) == std::size(dropped) * tr_socket_address::CompactSockAddrBytes[i]);
                TR_ASSERT!(tmpbuf.len() == dropped.len() * tr_socket_address::CompactSockAddrBytes[i as usize] as usize);
//|             map.try_emplace(DroppedMap[i], std::string_view{ reinterpret_cast<char*>(std::data(tmpbuf)), std::size(tmpbuf) });
                map.try_emplace(DroppedMap[i as usize], &tmpbuf[..]);
//|         }
            }
//|     }
            }
            i += 1; } }
//|
//|     protocol_send_message(BtPeerMsgs::Ltep, ut_pex_id_, tr_variant_serde::benc().to_string(tr_variant{ std::move(map) }));
        self.protocol_send_message(MsgWriter::ltep(self.ut_pex_id_, &tr_variant_serde::benc().to_string(&tr_variant::new__2(map))));
//| }
    }
}
//|
//| void tr_peerMsgsImpl::send_ltep_handshake()
//| {
impl tr_peerMsgsImpl {
    pub fn send_ltep_handshake(&mut self) {
//|     if (client_sent_ltep_handshake_)
//|     {
        if self.client_sent_ltep_handshake_ {
//|         return;
            return;
//|     }
        }
//|
//|     logtrace(this, "sending an ltep handshake");
        logtrace!(self, bformat!("sending an ltep handshake"));
//|     client_sent_ltep_handshake_ = true;
        self.client_sent_ltep_handshake_ = true;
//|
//|     /* decide if we want to advertise metadata xfer support (BEP 9) */
//|     bool const allow_metadata_xfer = tor_.is_public();
        let tor = self.tor_ref();
        let io = self.io_ref();
        let session = self.session_ref();
        let allow_metadata_xfer = tor.is_public();
//|
//|     /* decide if we want to advertise pex support */
//|     bool const allow_pex = tor_.allows_pex();
        let allow_pex = tor.allows_pex();
//|
//|     auto val = tr_variant{};
        let mut val = tr_variant::default();
//|     tr_variantInitDict(&val, 8);
        tr_variantInitDict(&mut val, 8);
//|     tr_variantDictAddBool(&val, TR_KEY_e, session->encryptionMode() != TR_CLEAR_PREFERRED);
        tr_variantDictAddBool(Some(&mut val), TR_KEY_e, session.encryptionMode() != TR_CLEAR_PREFERRED);
//|
//|     // If connecting to global peer, then use global address
//|     // Otherwise we are connecting to local peer, use bind address directly
//|     if (auto const addr = io_->address().is_global_unicast() ? session->global_address(TR_AF_INET) :
//|                                                                session->bind_address(TR_AF_INET);
//|         addr && !addr->is_any())
//|     {
        {
            let addr = if io.address().is_global_unicast() {
                session.global_address(TR_AF_INET)
            } else {
                Some(session.bind_address(TR_AF_INET))
            };
            if let Some(addr) = addr.filter(|addr| !addr.is_any()) {
//|         TR_ASSERT(addr->is_ipv4());
                TR_ASSERT!(addr.is_ipv4());
//|         tr_variantDictAddRaw(&val, TR_KEY_ipv4, &addr->addr.addr4, sizeof(addr->addr.addr4));
                let mut compact = Vec::with_capacity(4);
                addr.to_compact(&mut compact);
                tr_variantDictAddRaw(Some(&mut val), TR_KEY_ipv4, &compact);
//|     }
            }
        }
//|     if (auto const addr = io_->address().is_global_unicast() ? session->global_address(TR_AF_INET6) :
//|                                                                session->bind_address(TR_AF_INET6);
//|         addr && !addr->is_any())
//|     {
        {
            let addr = if io.address().is_global_unicast() {
                session.global_address(TR_AF_INET6)
            } else {
                Some(session.bind_address(TR_AF_INET6))
            };
            if let Some(addr) = addr.filter(|addr| !addr.is_any()) {
//|         TR_ASSERT(addr->is_ipv6());
                TR_ASSERT!(addr.is_ipv6());
//|         tr_variantDictAddRaw(&val, TR_KEY_ipv6, &addr->addr.addr6, sizeof(addr->addr.addr6));
                let mut compact = Vec::with_capacity(16);
                addr.to_compact(&mut compact);
                tr_variantDictAddRaw(Some(&mut val), TR_KEY_ipv6, &compact);
//|     }
            }
        }
//|
//|     // https://www.bittorrent.org/beps/bep_0009.html
//|     // It also adds "metadata_size" to the handshake message (not the
//|     // "m" dictionary) specifying an integer value of the number of
//|     // bytes of the metadata.
//|     if (auto const info_dict_size = tor_.info_dict_size(); allow_metadata_xfer && tor_.has_metainfo() && info_dict_size > 0)
//|     {
        {
            let info_dict_size = tor.info_dict_size();
            if allow_metadata_xfer && tor.has_metainfo() && info_dict_size > 0 {
//|         tr_variantDictAddInt(&val, TR_KEY_metadata_size, info_dict_size);
                tr_variantDictAddInt(Some(&mut val), TR_KEY_metadata_size, info_dict_size as i64);
//|     }
            }
        }
//|
//|     // https://www.bittorrent.org/beps/bep_0010.html
//|     // Local TCP listen port. Allows each side to learn about the TCP
//|     // port number of the other side. Note that there is no need for the
//|     // receiving side of the connection to send this extension message,
//|     // since its port number is already known.
//|     tr_variantDictAddInt(&val, TR_KEY_p, session->advertisedPeerPort().host());
        tr_variantDictAddInt(Some(&mut val), TR_KEY_p, session.advertisedPeerPort().host() as i64);
//|
//|     // https://www.bittorrent.org/beps/bep_0010.html
//|     // An integer, the number of outstanding request messages this
//|     // client supports without dropping any.
//|     tr_variantDictAddInt(&val, TR_KEY_reqq, client_reqq());
        tr_variantDictAddInt(Some(&mut val), TR_KEY_reqq, self.client_reqq() as i64);
//|
//|     // https://www.bittorrent.org/beps/bep_0010.html
//|     // A string containing the compact representation of the ip address this peer sees
//|     // you as. i.e. this is the receiver's external ip address (no port is included).
//|     // This may be either an IPv4 (4 bytes) or an IPv6 (16 bytes) address.
//|     {
        {
//|         auto buf = std::array<std::byte, TrAddrStrlen>{};
            // [deviation: peer_msgs.476]
            let mut buf: Vec<u8> = Vec::with_capacity(TrAddrStrlen as usize);
//|         auto const begin = std::data(buf);
//|         auto const end = io_->address().to_compact(begin);
            io.address().to_compact(&mut buf);
//|         auto const len = end - begin;
            let len = buf.len();
//|         TR_ASSERT(len == tr_address::CompactAddrBytes[0] || len == tr_address::CompactAddrBytes[1]);
            TR_ASSERT!(len == tr_address::CompactAddrBytes[0] as usize || len == tr_address::CompactAddrBytes[1] as usize);
//|         tr_variantDictAddRaw(&val, TR_KEY_yourip, begin, len);
            tr_variantDictAddRaw(Some(&mut val), TR_KEY_yourip, &buf[..len]);
//|     }
        }
//|
//|     // https://www.bittorrent.org/beps/bep_0010.html
//|     // Client name and version (as a utf-8 string). This is a much more
//|     // reliable way of identifying the client than relying on the
//|     // peer id encoding.
//|     tr_variantDictAddStrView(&val, TR_KEY_v, TR_NAME " " USERAGENT_PREFIX);
        // [deviation: peer_msgs.462]
        static LTEP_V: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
        tr_variantDictAddStrView(Some(&mut val), TR_KEY_v, LTEP_V.get_or_init(|| [TR_NAME, &b" "[..], USERAGENT_PREFIX].concat()));
//|
//|     // https://www.bittorrent.org/beps/bep_0021.html
//|     // A peer that is a partial seed SHOULD include an extra header in
//|     // the extension handshake 'upload_only'. Setting the value of this
//|     // key to 1 indicates that this peer is not interested in downloading
//|     // anything.
//|     tr_variantDictAddBool(&val, TR_KEY_upload_only, tor_.is_done());
        tr_variantDictAddBool(Some(&mut val), TR_KEY_upload_only, tor.is_done());
//|
//|     if (allow_metadata_xfer || allow_pex)
//|     {
        if allow_metadata_xfer || allow_pex {
//|         tr_variant* m = tr_variantDictAddDict(&val, TR_KEY_m, 2);
            tr_variantDictAddDict(Some(&mut val), TR_KEY_m, 2);
            let m = tr_variantDictFind(Some(&mut val), TR_KEY_m).expect("m was just added");
//|
//|         if (allow_metadata_xfer)
//|         {
            if allow_metadata_xfer {
//|             tr_variantDictAddInt(m, TR_KEY_ut_metadata, UT_METADATA_ID);
                tr_variantDictAddInt(Some(&mut *m), TR_KEY_ut_metadata, UT_METADATA_ID.0 as i64);
//|         }
            }
//|
//|         if (allow_pex)
//|         {
            if allow_pex {
//|             tr_variantDictAddInt(m, TR_KEY_ut_pex, UT_PEX_ID);
                tr_variantDictAddInt(Some(&mut *m), TR_KEY_ut_pex, UT_PEX_ID.0 as i64);
//|         }
            }
//|     }
        }
//|
//|     protocol_send_message(BtPeerMsgs::Ltep, LtepMessages::Handshake, tr_variant_serde::benc().to_string(val));
        self.protocol_send_message(MsgWriter::ltep(LtepMsg::Handshake as u8, &tr_variant_serde::benc().to_string(&val)));
//| }
    }
}
//|
//| void tr_peerMsgsImpl::parse_ltep_handshake(MessageReader& payload)
//| {
// RS-03: the integer `key` of the dictionary `var`, if it has one (tr_variantDictFindInt without the out-parameter).
fn dict_int(var: &mut tr_variant, key: tr_quark) -> Option<i64> {
    let mut value = 0i64;
    tr_variantDictFindInt(Some(var), key, Some(&mut value)).then_some(value)
}
// RS-03: the compact address of `key` (ipv4 or ipv6 of the LTEP handshake), kept only for an incoming peer and when it has the length of `family`.
fn incoming_compact_addr(var: &tr_variant, is_incoming: bool, key: tr_quark, family: tr_address_type) -> Option<Vec<u8>> {
    is_incoming
        .then(|| tr_variantDictGet::<&[u8]>(var, key))
        .flatten()
        .filter(|compact| compact.len() == tr_address::CompactAddrBytes[family.0 as usize] as usize)
        .map(|compact| compact.to_vec())
}
impl tr_peerMsgsImpl {
    // RW-13b: GotPort, the metadata transfer start and the pex entries of an incoming peer go to `q` (they call out of this object).
    fn parse_ltep_handshake(&mut self, payload: &mut MessageReader, q: &mut Steps) {
//|     auto const handshake_sv = payload.to_string_view();
        let handshake_sv = payload.to_string_view();
//|
//|     auto var = tr_variant_serde::benc().inplace().parse(handshake_sv);
        let var = tr_variant_serde::benc().inplace().parse(handshake_sv);
//|     if (!var || !var->holds_alternative<tr_variant::Map>())
//|     {
        let peer_info: PeerInfoPtr = self.base.peer_info.clone();
        let tor = self.tor_detached();
        let io = self.io_detached();
        let mut var = match var {
            Some(var) if var.holds_alternative::<tr_variant__Map>() => var,
            _ => {
//|         logtrace(this, "got ltep handshake, couldn't get dictionary");
                logtrace!(self, bformat!("got ltep handshake, couldn't get dictionary"));
//|         return;
                return;
//|     }
            }
        };
//|
//|     logtrace(this, fmt::format("got ltep handshake, base64-encoded body: [{:s}]", tr_base64_encode(handshake_sv)));
        logtrace!(self, bformat!("got ltep handshake, base64-encoded body: [{}]", shim::B(&tr_base64_encode(handshake_sv))));
//|
//|     if (!io_->supports_ltep())
//|     {
        if !io.supports_ltep() {
//|         logwarn(this, "got ltep handshake, but peer did not advertise support in reserved bytes");
            logwarn!(self, bformat!("got ltep handshake, but peer did not advertise support in reserved bytes"));
//|     }
        }
//|
//|     // does the peer prefer encrypted connections?
//|     if (auto e = int64_t{}; tr_variantDictFindInt(&*var, TR_KEY_e, &e))
//|     {
        {
            if let Some(e) = dict_int(&mut var, TR_KEY_e) {
//|         peer_info->set_encryption_preferred(e != 0);
                peer_info.borrow_mut().set_encryption_preferred(e != 0);
//|     }
            }
        }
//|
//|     // check supported messages for utorrent pex
//|     auto holepunch_supported = false;
        let mut holepunch_supported = false;
//|
//|     if (tr_variant* sub = nullptr; tr_variantDictFindDict(&*var, TR_KEY_m, &sub))
//|     {
        {
            if let Some(sub) = tr_variantDictFind(Some(&mut var), TR_KEY_m).filter(|sub| sub.holds_alternative::<tr_variant__Map>()) {
//|         auto const tor_is_public = tor_.is_public();
                let tor_is_public = tor.is_public();
//|
//|         if (auto ut_pex = int64_t{}; tor_is_public && tr_variantDictFindInt(sub, TR_KEY_ut_pex, &ut_pex))
//|         {
                {
                    if let Some(ut_pex) = tor_is_public.then(|| dict_int(sub, TR_KEY_ut_pex)).flatten() {
//|             ut_pex_id_ = static_cast<uint8_t>(ut_pex);
                        // [deviation: peer_msgs.468] extension ids outside 0..=255 are treated as absent (PW-B7)
                        if let Some(id) = ltep_ext_id(ut_pex) {
                            self.ut_pex_id_ = id;
                        }
//|             logtrace(this, fmt::format("msgs->ut_pex is {:d}", ut_pex_id_));
                        logtrace!(self, bformat!("msgs->ut_pex is {}", self.ut_pex_id_));
//|         }
                    }
                }
//|
//|         if (auto ut_metadata = int64_t{}; tor_is_public && tr_variantDictFindInt(sub, TR_KEY_ut_metadata, &ut_metadata))
//|         {
                {
                    if let Some(ut_metadata) = tor_is_public.then(|| dict_int(sub, TR_KEY_ut_metadata)).flatten() {
//|             ut_metadata_id_ = static_cast<uint8_t>(ut_metadata);
                        // [deviation: peer_msgs.469] extension ids outside 0..=255 are treated as absent (PW-B7)
                        if let Some(id) = ltep_ext_id(ut_metadata) {
                            self.ut_metadata_id_ = id;
                        }
//|             logtrace(this, fmt::format("msgs->ut_metadata_id_ is {:d}", ut_metadata_id_));
                        logtrace!(self, bformat!("msgs->ut_metadata_id_ is {}", self.ut_metadata_id_));
//|         }
                    }
                }
//|
//|         if (auto ut_holepunch = int64_t{}; tr_variantDictFindInt(sub, TR_KEY_ut_holepunch, &ut_holepunch))
//|         {
                {
                    if let Some(ut_holepunch) = dict_int(sub, TR_KEY_ut_holepunch) {
//|             holepunch_supported = ut_holepunch != 0;
                        holepunch_supported = ut_holepunch != 0;
//|         }
                    }
                }
//|     }
            }
        }
//|
//|     // Transmission doesn't support this extension yet.
//|     // But its presence does indicate µTP support,
//|     // which we do care about...
//|     if (holepunch_supported)
//|     {
        if holepunch_supported {
//|         peer_info->set_utp_supported();
            peer_info.borrow_mut().set_utp_supported(true);
//|     }
        }
//|     // Even though we don't support it, no reason not to
//|     // help pass this flag to other peers who do.
//|     peer_info->set_holepunch_supported(holepunch_supported);
        peer_info.borrow_mut().set_holepunch_supported(holepunch_supported);
//|
//|     // look for metainfo size (BEP 9)
//|     if (auto metadata_size = int64_t{};
//|         can_xfer_metadata() && tr_variantDictFindInt(&*var, TR_KEY_metadata_size, &metadata_size))
//|     {
        {
            if let Some(metadata_size) = self.can_xfer_metadata().then(|| dict_int(&mut var, TR_KEY_metadata_size)).flatten() {
//|         if (!tr_metadata_download::is_valid_metadata_size(metadata_size))
//|         {
                if !tr_metadata_download::is_valid_metadata_size(metadata_size) {
//|             ut_metadata_id_ = 0U;
                    self.ut_metadata_id_ = 0;
//|         }
                } else {
//|         else
//|         {
//|             tor_.maybe_start_metadata_transfer(metadata_size);
                    q.push(Step::StartMetadata(metadata_size));
//|         }
                }
//|     }
            }
        }
//|
//|     // look for upload_only (BEP 21)
//|     if (auto upload_only = int64_t{}; tr_variantDictFindInt(&*var, TR_KEY_upload_only, &upload_only))
//|     {
        {
            if let Some(upload_only) = dict_int(&mut var, TR_KEY_upload_only) {
//|         peer_info->set_upload_only(upload_only != 0);
                peer_info.borrow_mut().set_upload_only(upload_only != 0);
//|     }
            }
        }
//|
//|     // https://www.bittorrent.org/beps/bep_0010.html
//|     // Client name and version (as a utf-8 string). This is a much more
//|     // reliable way of identifying the client than relying on the
//|     // peer id encoding.
//|     if (auto sv = std::string_view{}; tr_variantDictFindStrView(&*var, TR_KEY_v, &sv))
//|     {
        {
            let mut sv: &[u8] = &[];
            if tr_variantDictFindStrView(Some(&mut var), TR_KEY_v, Some(&mut sv)) {
//|         set_user_agent(tr_interned_string{ tr_strv_convert_utf8(sv) });
                self.base.set_user_agent(tr_interned_string::new__3(&tr_strv_convert_utf8(sv)));
//|     }
            }
        }
//|
//|     // https://www.bittorrent.org/beps/bep_0010.html
//|     // A string containing the compact representation of the ip address
//|     // this peer sees you as. i.e. this is the receiver's external ip
//|     // address (no port is included). This may be either an IPv4 (4 bytes)
//|     // or an IPv6 (16 bytes) address.
//|     if (auto sv = std::string_view{}; tr_variantDictFindStrView(&*var, TR_KEY_yourip, &sv))
//|     {
        {
            let mut sv: &[u8] = &[];
            if tr_variantDictFindStrView(Some(&mut var), TR_KEY_yourip, Some(&mut sv)) {
//|         auto const* const bytes = reinterpret_cast<std::byte const*>(std::data(sv));
                let bytes = sv;
//|         switch (std::size(sv))
//|         {
//|         case tr_address::CompactAddrBytes[TR_AF_INET]:
//|             peer_info->maybe_update_canonical_priority(tr_address::from_compact_ipv4(bytes).first);
//|             break;
//|         case tr_address::CompactAddrBytes[TR_AF_INET6]:
//|             peer_info->maybe_update_canonical_priority(tr_address::from_compact_ipv6(bytes).first);
//|             break;
//|         default:
//|             break;
//|         }
                const INET4_LEN: usize = tr_address::CompactAddrBytes[TR_AF_INET.0 as usize] as usize;
                const INET6_LEN: usize = tr_address::CompactAddrBytes[TR_AF_INET6.0 as usize] as usize;
                match sv.len() {
                    INET4_LEN => {
                        if let Some((addr, _)) = tr_address::from_compact_ipv4(bytes) {
                            peer_info.borrow_mut().maybe_update_canonical_priority(addr);
                        }
                    }
                    INET6_LEN => {
                        if let Some((addr, _)) = tr_address::from_compact_ipv6(bytes) {
                            peer_info.borrow_mut().maybe_update_canonical_priority(addr);
                        }
                    }
                    _ => {}
                }
//|     }
            }
        }
//|
//|     /* get peer's listening port */
//|     if (auto p = int64_t{}; tr_variantDictFindInt(&*var, TR_KEY_p, &p) && p > 0)
//|     {
        {
            // [deviation: peer_msgs.470] a port outside 1..=65535 is ignored instead of truncated (PW-B7)
            if let Some(p) = dict_int(&mut var, TR_KEY_p) {
                if let Some(port) = ltep_port(p) {
//|         publish(tr_peer_event::GotPort(tr_port::from_host(p)));
                q.push(Step::Event(tr_peer_event::GotPort(tr_port::from_host(port))));
//|         logtrace(this, fmt::format("peer's port is now {:d}", p));
                logtrace!(self, bformat!("peer's port is now {}", p));
                }
            }
//|     }
        }
//|
//|     std::byte const* addr_compact = nullptr;
//|     auto addr_len = size_t{};
//|     if (io_->is_incoming() && tr_variantDictFindRaw(&*var, TR_KEY_ipv4, &addr_compact, &addr_len) &&
//|         addr_len == tr_address::CompactAddrBytes[TR_AF_INET])
//|     {
        let ipv4 = incoming_compact_addr(&var, io.is_incoming(), TR_KEY_ipv4, TR_AF_INET);
//|         auto pex = tr_pex{ peer_info->listen_socket_address(), peer_info->pex_flags() };
//|         pex.socket_address.address_ = tr_address::from_compact_ipv4(addr_compact).first;
//|         tr_peerMgrAddPex(&tor_, TR_PEER_FROM_LTEP, &pex, 1);
//|     }
//|
//|     if (io_->is_incoming() && tr_variantDictFindRaw(&*var, TR_KEY_ipv6, &addr_compact, &addr_len) &&
//|         addr_len == tr_address::CompactAddrBytes[TR_AF_INET6])
//|     {
        let ipv6 = incoming_compact_addr(&var, io.is_incoming(), TR_KEY_ipv6, TR_AF_INET6);
//|         auto pex = tr_pex{ peer_info->listen_socket_address(), peer_info->pex_flags() };
//|         pex.socket_address.address_ = tr_address::from_compact_ipv6(addr_compact).first;
//|         tr_peerMgrAddPex(&tor_, TR_PEER_FROM_LTEP, &pex, 1);
//|     }
//|
//|     /* get peer's maximum request queue size */
//|     if (auto reqq_in = int64_t{}; tr_variantDictFindInt(&*var, TR_KEY_reqq, &reqq_in) && reqq_in > 0)
//|     {
        let mut reqq: Option<usize> = None;
        {
            if let Some(reqq_in) = dict_int(&mut var, TR_KEY_reqq).filter(|&n| n > 0) {
//|         peer_reqq_ = reqq_in;
                reqq = Some(reqq_in as usize);
//|     }
            }
        }
        // the pex entries (which use the listen port GotPort may set) and peer_reqq_ run after the steps above: finish_ltep_handshake
        q.push(Step::LtepTail(LtepTail { ipv4, ipv6, reqq }));
//| }
    }
}
//|
//| void tr_peerMsgsImpl::parse_ut_metadata(MessageReader& payload_in)
//| {
impl tr_peerMsgsImpl {
    // RW-13b: the piece for the torrent goes to `q` (set_metadata_piece can re-enter this object).
    fn parse_ut_metadata(&mut self, payload_in: &mut MessageReader, q: &mut Steps) {
//|     int64_t msg_type = -1;
        let mut msg_type: i64 = -1;
//|     int64_t piece = -1;
        let mut piece: i64 = -1;
//|     int64_t total_size = 0;
        let mut total_size: i64 = 0;
//|
//|     auto const tmp = payload_in.to_string_view();
        let tmp = payload_in.to_string_view();
//|     auto const* const msg_end = std::data(tmp) + std::size(tmp);
//|
//|     auto serde = tr_variant_serde::benc();
        let mut serde = tr_variant_serde::benc();
//|     if (auto var = serde.inplace().parse(tmp); var)
//|     {
        if let Some(mut var) = serde.inplace().parse(tmp) {
//|         (void)tr_variantDictFindInt(&*var, TR_KEY_msg_type, &msg_type);
            let _ = tr_variantDictFindInt(Some(&mut var), TR_KEY_msg_type, Some(&mut msg_type));
//|         (void)tr_variantDictFindInt(&*var, TR_KEY_piece, &piece);
            let _ = tr_variantDictFindInt(Some(&mut var), TR_KEY_piece, Some(&mut piece));
//|         (void)tr_variantDictFindInt(&*var, TR_KEY_total_size, &total_size);
            let _ = tr_variantDictFindInt(Some(&mut var), TR_KEY_total_size, Some(&mut total_size));
//|     }
        }
//|
//|     logtrace(this, fmt::format("got ut_metadata msg: type {:d}, piece {:d}, total_size {:d}", msg_type, piece, total_size));
        logtrace!(self, bformat!("got ut_metadata msg: type {}, piece {}, total_size {}", msg_type, piece, total_size));
//|     if (tor_.is_private())
//|     {
        if self.tor_ref().is_private() {
//|         logwarn(this, "got ut metadata in private torrent, rejecting");
            logwarn!(self, bformat!("got ut metadata in private torrent, rejecting"));
//|     }
        }
//|
//|     if (msg_type == MetadataMsgType::Reject)
//|     {
        let kind = MetadataMsg::try_from(msg_type).ok();
        // a Reject from the peer is a no-op (the C++ branch is empty)
//|         // no-op
//|     }
//|
//|     if (auto const piece_len = msg_end - serde.end();
//|         msg_type == MetadataMsgType::Data && piece * MetadataPieceSize + piece_len <= total_size)
//|     {
        {
            // offset of the bytes not consumed by the bencoded dictionary
            let consumed = serde.end() as usize - tmp.as_ptr() as usize;
            let piece_len = tmp.len() - consumed;
            // [deviation: peer_msgs.466] overflow-free bounds check on the peer-supplied piece index (PW-B5)
            if kind == Some(MetadataMsg::Data) && metadata_piece_fits(piece, piece_len, total_size) {
//|         tor_.set_metadata_piece(piece, serde.end(), piece_len);
                // the payload is released when this message is done, so the torrent gets its own copy of the piece
                q.push(Step::MetadataPiece { piece, data: tmp[consumed..].to_vec() });
//|     }
            }
        }
//|
//|     if (msg_type == MetadataMsgType::Request)
//|     {
        if kind == Some(MetadataMsg::Request) {
//|         auto& reqs = peer_requested_metadata_pieces_;
//|         if (piece >= 0 && tor_.has_metainfo() && can_xfer_metadata() && std::size(reqs) < MetadataReqQ)
//|         {
            if piece >= 0 && self.tor_ref().has_metainfo() && self.can_xfer_metadata() && self.peer_requested_metadata_pieces_.len() < MetadataReqQ {
//|             reqs.push(piece);
                self.peer_requested_metadata_pieces_.push_back(piece);
//|         }
            }
//|         else
//|         {
            else {
//|             /* send a rejection message */
                // send a rejection message
//|             auto v = tr_variant{};
                let mut v = tr_variant::default();
//|             tr_variantInitDict(&v, 2);
                tr_variantInitDict(&mut v, 2);
//|             tr_variantDictAddInt(&v, TR_KEY_msg_type, MetadataMsgType::Reject);
                tr_variantDictAddInt(Some(&mut v), TR_KEY_msg_type, MetadataMsg::Reject as i64);
//|             tr_variantDictAddInt(&v, TR_KEY_piece, piece);
                tr_variantDictAddInt(Some(&mut v), TR_KEY_piece, piece);
//|             protocol_send_message(BtPeerMsgs::Ltep, ut_metadata_id_, serde.to_string(v));
                self.protocol_send_message(MsgWriter::ltep(self.ut_metadata_id_, &serde.to_string(&v)));
//|         }
            }
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| ReadResult tr_peerMsgsImpl::process_peer_message(uint8_t id, MessageReader& payload)
//| {
//|     bool const fext = io_->supports_fext();
impl tr_peerMsgsImpl {
    // RW-13b: the handlers take `&mut self` and queue what calls out of this object in `q`; `process_peer_message` below
    // is the trampoline that runs the queue (the dispatcher's result is `Handled`).
    fn handle_peer_message(&mut self, id: u8, payload: &mut MessageReader, q: &mut Steps) -> Handled {
        let fext = self.io_ref().supports_fext();
        let tor = self.tor_detached();

//|
//|     auto ui32 = uint32_t{};
//|
//|     logtrace(
//|         this,
//|         fmt::format(
//|             "got peer msg '{:s}' ({:d}) with payload len {:d}",
//|             BtPeerMsgs::debug_name(id),
//|             static_cast<int>(id),
//|             std::size(payload)));
        logtrace!(
            self,
            bformat!(
                "got peer msg '{}' ({}) with payload len {}",
                shim::B(BtPeerMsgs::debug_name(id)),
                id,
                payload.size()
            )
        );

//|
//|     if (!is_message_length_correct(tor_, id, sizeof(id) + std::size(payload)))
//|     {
//|         logdbg(
//|             this,
//|             fmt::format(
//|                 "bad msg: '{:s}' ({:d}) with payload len {:d}",
//|                 BtPeerMsgs::debug_name(id),
//|                 static_cast<int>(id),
//|                 std::size(payload)));
//|         publish(tr_peer_event::GotError(EMSGSIZE));
//|         return { ReadState::Err, {} };
//|     }
        if !is_message_length_correct(tor, id, (std::mem::size_of::<u8>() + payload.size()) as u32) {
            logdbg!(
                self,
                bformat!(
                    "bad msg: '{}' ({}) with payload len {}",
                    shim::B(BtPeerMsgs::debug_name(id)),
                    id,
                    payload.size()
                )
            );
            q.push(Step::Event(tr_peer_event::GotError(libc::EMSGSIZE)));
            return Handled::Done((ReadState::Err, 0));
        }

//|
//|     switch (id)
//|     {
        match BtMsg::try_from(id) {
//|     case BtPeerMsgs::Choke:
//|         logtrace(this, "got Choke");
//|         set_client_choked(true);
//|
//|         if (!fext)
//|         {
//|             publish(tr_peer_event::GotChoke());
//|             active_requests.set_has_none();
//|             request_timeouts_.clear();
//|         }
//|
//|         update_active(TR_PEER_TO_CLIENT);
//|         break;
            Ok(BtMsg::Choke) => {
                return Handled::Done(self.on_choke(fext, q));
            }

//|
//|     case BtPeerMsgs::Unchoke:
//|         logtrace(this, "got Unchoke");
//|         set_client_choked(false);
//|         update_active(TR_PEER_TO_CLIENT);
//|         update_desired_request_count();
//|         break;
            Ok(BtMsg::Unchoke) => {
                return Handled::Done(self.on_unchoke(q));
            }

//|
//|     case BtPeerMsgs::Interested:
//|         logtrace(this, "got Interested");
//|         set_peer_interested(true);
//|         update_active(TR_CLIENT_TO_PEER);
//|         break;
            Ok(BtMsg::Interested) => {
                return Handled::Done(self.on_interested(true, q));
            }

//|
//|     case BtPeerMsgs::NotInterested:
//|         logtrace(this, "got Not Interested");
//|         set_peer_interested(false);
//|         update_active(TR_CLIENT_TO_PEER);
//|         break;
            Ok(BtMsg::NotInterested) => {
                return Handled::Done(self.on_interested(false, q));
            }

//|
//|     case BtPeerMsgs::Have:
//|         ui32 = payload.to_uint32();
//|         logtrace(this, fmt::format("got Have: {:d}", ui32));
//|
//|         if (tor_.has_metainfo() && ui32 >= tor_.piece_count())
//|         {
//|             publish(tr_peer_event::GotError(ERANGE));
//|             return { ReadState::Err, {} };
//|         }
//|
//|         /* a peer can send the same HAVE message twice... */
//|         if (!have_.test(ui32))
//|         {
//|             have_.set(ui32);
//|             peer_info->set_seed(is_seed());
//|             publish(tr_peer_event::GotHave(ui32));
//|         }
//|
//|         break;
            Ok(BtMsg::Have) => {
                return Handled::Done(self.on_have(payload, q));
            }

//|
//|     case BtPeerMsgs::Bitfield:
//|         logtrace(this, "got a bitfield");
//|         have_ = tr_bitfield{ tor_.has_metainfo() ? tor_.piece_count() : std::size(payload) * 8 };
//|         have_.set_raw(reinterpret_cast<uint8_t const*>(std::data(payload)), std::size(payload));
//|         peer_info->set_seed(is_seed());
//|         publish(tr_peer_event::GotBitfield(&have_));
//|         break;
            Ok(BtMsg::Bitfield) => {
                return Handled::Done(self.on_bitfield(payload, q));
            }

//|
//|     case BtPeerMsgs::Request:
//|         {
//|             struct peer_request r;
//|             r.index = payload.to_uint32();
//|             r.offset = payload.to_uint32();
//|             r.length = payload.to_uint32();
//|             logtrace(this, fmt::format("got Request: {:d}:{:d}->{:d}", r.index, r.offset, r.length));
//|             on_peer_made_request(r);
//|             break;
//|         }
            Ok(BtMsg::Request) => {
                return Handled::Done(self.on_request(payload, q));
            }

//|
//|     case BtPeerMsgs::Cancel:
//|         {
//|             struct peer_request r;
//|             r.index = payload.to_uint32();
//|             r.offset = payload.to_uint32();
//|             r.length = payload.to_uint32();
//|             cancels_sent_to_client.add(tr_time(), 1);
//|             logtrace(this, fmt::format("got a Cancel {:d}:{:d}->{:d}", r.index, r.offset, r.length));
//|
//|             auto& requests = peer_requested_;
//|             if (auto iter = std::find(std::begin(requests), std::end(requests), r); iter != std::end(requests))
//|             {
//|                 requests.erase(iter);
//|
//|                 // bep6: "Even when a request is cancelled, the peer
//|                 // receiving the cancel should respond with either the
//|                 // corresponding reject or the corresponding piece"
//|                 if (fext)
//|                 {
//|                     protocol_send_reject(r);
//|                 }
//|             }
//|             break;
//|         }
            Ok(BtMsg::Cancel) => {
                return Handled::Done(self.on_cancel(fext, payload, q));
            }

//|
//|     case BtPeerMsgs::Piece:
//|         return read_piece_data(payload);
            Ok(BtMsg::Piece) => return self.read_piece_data(payload, q),

//|
//|     case BtPeerMsgs::DhtPort:
//|         // https://www.bittorrent.org/beps/bep_0005.html
//|         // Peers supporting the DHT set the last bit of the 8-byte reserved flags
//|         // exchanged in the BitTorrent protocol handshake. Peer receiving a handshake
//|         // indicating the remote peer supports the DHT should send a PORT message.
//|         // It begins with byte 0x09 and has a two byte payload containing the UDP
//|         // port of the DHT node in network byte order.
//|         {
//|             logtrace(this, "Got a BtPeerMsgs::DhtPort");
//|
//|             auto const hport = payload.to_uint16();
//|             if (auto const dht_port = tr_port::from_host(hport); !std::empty(dht_port))
//|             {
//|                 dht_port_ = dht_port;
//|                 session->maybe_add_dht_node(io_->address(), dht_port_);
//|             }
//|         }
//|         break;
            Ok(BtMsg::DhtPort) => {
                return Handled::Done(self.on_dht_port(payload, q));
            }

//|
//|     case BtPeerMsgs::FextSuggest:
//|         logtrace(this, "Got a BtPeerMsgs::FextSuggest");
//|
//|         if (fext)
//|         {
//|             auto const piece = payload.to_uint32();
//|             publish(tr_peer_event::GotSuggest(piece));
//|         }
//|         else
//|         {
//|             publish(tr_peer_event::GotError(EMSGSIZE));
//|             return { ReadState::Err, {} };
//|         }
//|
//|         break;
            Ok(BtMsg::FextSuggest) => {
                return Handled::Done(self.on_fext_suggest(fext, payload, q));
            }

//|
//|     case BtPeerMsgs::FextAllowedFast:
//|         logtrace(this, "Got a BtPeerMsgs::FextAllowedFast");
//|
//|         if (fext)
//|         {
//|             auto const piece = payload.to_uint32();
//|             publish(tr_peer_event::GotAllowedFast(piece));
//|         }
//|         else
//|         {
//|             publish(tr_peer_event::GotError(EMSGSIZE));
//|             return { ReadState::Err, {} };
//|         }
//|
//|         break;
            Ok(BtMsg::FextAllowedFast) => {
                return Handled::Done(self.on_fext_allowed_fast(fext, payload, q));
            }

//|
//|     case BtPeerMsgs::FextHaveAll:
//|         logtrace(this, "Got a BtPeerMsgs::FextHaveAll");
//|
//|         if (fext)
//|         {
//|             have_.set_has_all();
//|             peer_info->set_seed();
//|             publish(tr_peer_event::GotHaveAll());
//|         }
//|         else
//|         {
//|             publish(tr_peer_event::GotError(EMSGSIZE));
//|             return { ReadState::Err, {} };
//|         }
//|
//|         break;
            Ok(BtMsg::FextHaveAll) => {
                return Handled::Done(self.on_fext_have_all(fext, q));
            }

//|
//|     case BtPeerMsgs::FextHaveNone:
//|         logtrace(this, "Got a BtPeerMsgs::FextHaveNone");
//|
//|         if (fext)
//|         {
//|             have_.set_has_none();
//|             peer_info->set_seed(false);
//|             publish(tr_peer_event::GotHaveNone());
//|         }
//|         else
//|         {
//|             publish(tr_peer_event::GotError(EMSGSIZE));
//|             return { ReadState::Err, {} };
//|         }
//|
//|         break;
            Ok(BtMsg::FextHaveNone) => {
                return Handled::Done(self.on_fext_have_none(fext, q));
            }

//|
//|     case BtPeerMsgs::FextReject:
//|         {
//|             struct peer_request r;
//|             r.index = payload.to_uint32();
//|             r.offset = payload.to_uint32();
//|             r.length = payload.to_uint32();
//|
//|             if (fext)
//|             {
//|                 if (auto const block = tor_.piece_loc(r.index, r.offset).block; active_requests.test(block))
//|                 {
//|                     active_requests.unset(block);
//|                     publish(tr_peer_event::GotRejected(tor_.block_info(), block));
//|                 }
//|             }
//|             else
//|             {
//|                 publish(tr_peer_event::GotError(EMSGSIZE));
//|                 return { ReadState::Err, {} };
//|             }
//|
//|             break;
//|         }
            Ok(BtMsg::FextReject) => {
                return Handled::Done(self.on_fext_reject(fext, payload, q));
            }

//|
//|     case BtPeerMsgs::Ltep:
//|         logtrace(this, "Got a BtPeerMsgs::Ltep");
//|         parse_ltep(payload);
//|         break;
            Ok(BtMsg::Ltep) => {
                logtrace!(self, "Got a BtPeerMsgs::Ltep");
                self.parse_ltep(payload, q);
            }

//|
//|     default:
//|         logtrace(this, fmt::format("peer sent us an UNKNOWN: {:d}", static_cast<int>(id)));
//|         break;
//|     }
//|
//|     return { ReadState::Now, {} };
//| }
            Err(_) => {
                logtrace!(self, bformat!("peer sent us an UNKNOWN: {}", id));
            }
        }

        Handled::Done((ReadState::Now, 0))
    }
}

// What the dispatcher decided for one message: its result, or a whole block that is to be written to the cache.
enum Handled {
    Done(ReadResult),
    /// the cache write of a complete block (it can remove this peer, so it runs with no borrow of it live) and its result
    Block { buf: Option<Box<Cache__BlockData>>, block: tr_block_index_t, len: usize },
}

impl tr_peerMsgsImpl {
    // The trampoline of the message handlers (RW-13b): the handlers run under a short `&mut` borrow and queue the events
    // and the calls out of this object; the queue runs once the borrow has ended, then the cache write of a complete block.
    // SAFETY: `this` is the live tr_peerMsgsImpl and the caller (can_read) holds it alive; it stays raw so no `&mut self` is
    // live across a call that can re-enter this object (D-084 C1, D-088, D-089). `payload` is not a field of the object.
    pub unsafe fn process_peer_message(this: *mut Self, id: u8, payload: &mut MessageReader) -> ReadResult {
        let mut q = Steps::new();
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        let handled = unsafe { (*this).handle_peer_message(id, payload, &mut q) };
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { Self::run_steps(this, q); }
        match handled {
            Handled::Done(result) => result,
            Handled::Block { buf, block, len } => {
                // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
                let ok = unsafe { Self::client_got_block(this, buf, block) } == 0;
                (if ok { ReadState::Now } else { ReadState::Err }, len)
            }
        }
    }
}

// Per-id handlers of handle_peer_message (RW-13a, RW-13b). Each takes `&mut self` and the event queue and returns what
// handle_peer_message returns for that id; the C++ `switch` text stays in the dispatcher.
impl tr_peerMsgsImpl {
    fn on_choke(&mut self, fext: bool, q: &mut Steps) -> ReadResult {
        logtrace!(self, "got Choke");
        self.base.set_client_choked(true);

        if !fext {
            // GotChoke first (the wishlist reads the outstanding requests from the callback), then the requests are dropped
            q.push(Step::Event(tr_peer_event::GotChoke()));
            q.push(Step::ChokeTail);
        } else {
            self.update_active__2(TR_PEER_TO_CLIENT);
        }
        (ReadState::Now, 0)
    }

    fn on_unchoke(&mut self, _q: &mut Steps) -> ReadResult {
        logtrace!(self, "got Unchoke");
        self.base.set_client_choked(false);
        self.update_active__2(TR_PEER_TO_CLIENT);
        self.update_desired_request_count();
        (ReadState::Now, 0)
    }

    fn on_interested(&mut self, interested: bool, _q: &mut Steps) -> ReadResult {
        logtrace!(self, if interested { "got Interested" } else { "got Not Interested" });
        self.base.set_peer_interested(interested);
        self.update_active__2(TR_CLIENT_TO_PEER);
        (ReadState::Now, 0)
    }

    fn on_have(&mut self, payload: &mut MessageReader, q: &mut Steps) -> ReadResult {
        let tor = self.tor_detached();
        let ui32 = payload.to_uint32();
        logtrace!(self, bformat!("got Have: {}", ui32));

        let metainfo_pieces = if tor.has_metainfo() { Some(tor.piece_count()) } else { None };
        // [deviation: peer_msgs.464] without metainfo, a Have above the cap is ignored instead of growing have_ (PW-B1)
        if !have_index_accepted(ui32, metainfo_pieces) {
            if metainfo_pieces.is_some() {
                q.push(Step::Event(tr_peer_event::GotError(libc::ERANGE)));
                return (ReadState::Err, 0);
            }
        } else if !self.have_.test(ui32 as usize) {
            self.have_.set(ui32 as usize, true);
            let seed = self.has().has_all();
            self.base.peer_info.borrow_mut().set_seed(seed);
            q.push(Step::Event(tr_peer_event::GotHave(ui32)));
        }
        (ReadState::Now, 0)
    }

    fn on_bitfield(&mut self, payload: &mut MessageReader, q: &mut Steps) -> ReadResult {
        let tor = self.tor_detached();
        logtrace!(self, "got a bitfield");
        self.have_ = tr_bitfield::new(if tor.has_metainfo() { tor.piece_count() as usize } else { payload.size() * 8 });
        self.have_.set_raw_slice(payload.as_slice());
        let seed = self.has().has_all();
        self.base.peer_info.borrow_mut().set_seed(seed);
        q.push(Step::GotBitfield);
        (ReadState::Now, 0)
    }

    fn on_request(&mut self, payload: &mut MessageReader, _q: &mut Steps) -> ReadResult {
        let r = peer_request::from_wire(payload);
        logtrace!(self, bformat!("got Request: {}:{}->{}", r.index, r.offset, r.length));
        self.on_peer_made_request(&r);
        (ReadState::Now, 0)
    }

    fn on_cancel(&mut self, fext: bool, payload: &mut MessageReader, _q: &mut Steps) -> ReadResult {
        let r = peer_request::from_wire(payload);
        self.base.base.cancels_sent_to_client.add(tr_time(), 1);
        logtrace!(self, bformat!("got a Cancel {}:{}->{}", r.index, r.offset, r.length));

        if let Some(iter) = self.peer_requested_.iter().position(|x| x.operator_eq(&r)) {
            self.peer_requested_.remove(iter);

            if fext {
                self.protocol_send_reject(&r);
            }
        }
        (ReadState::Now, 0)
    }

    fn on_dht_port(&mut self, payload: &mut MessageReader, _q: &mut Steps) -> ReadResult {
        logtrace!(self, "Got a BtPeerMsgs::DhtPort");

        let hport = payload.to_uint16();
        let dht_port = tr_port::from_host(hport);
        if !dht_port.empty() {
            self.dht_port_ = dht_port;
            // SAFETY: the session outlives every peer it owns.
            let session = unsafe { &mut *self.base.base.session };
            session.maybe_add_dht_node(self.io_ref().address(), self.dht_port_);
        }
        (ReadState::Now, 0)
    }

    /// The fast-extension ids are an error on a connection that did not negotiate the extension: EMSGSIZE and a read error.
    fn fext_only(&mut self, fext: bool, q: &mut Steps, f: impl FnOnce(&mut Self, &mut Steps)) -> ReadResult {
        if fext {
            f(self, q);
            (ReadState::Now, 0)
        } else {
            q.push(Step::Event(tr_peer_event::GotError(libc::EMSGSIZE)));
            (ReadState::Err, 0)
        }
    }

    fn on_fext_suggest(&mut self, fext: bool, payload: &mut MessageReader, q: &mut Steps) -> ReadResult {
        logtrace!(self, "Got a BtPeerMsgs::FextSuggest");
        self.fext_only(fext, q, |_, q| {
            let piece = payload.to_uint32();
            q.push(Step::Event(tr_peer_event::GotSuggest(piece)));
        })
    }

    fn on_fext_allowed_fast(&mut self, fext: bool, payload: &mut MessageReader, q: &mut Steps) -> ReadResult {
        logtrace!(self, "Got a BtPeerMsgs::FextAllowedFast");
        self.fext_only(fext, q, |_, q| {
            let piece = payload.to_uint32();
            q.push(Step::Event(tr_peer_event::GotAllowedFast(piece)));
        })
    }

    fn on_fext_have_all(&mut self, fext: bool, q: &mut Steps) -> ReadResult {
        logtrace!(self, "Got a BtPeerMsgs::FextHaveAll");
        self.fext_only(fext, q, |me, q| {
            me.have_.set_has_all();
            me.base.peer_info.borrow_mut().set_seed(true);
            q.push(Step::Event(tr_peer_event::GotHaveAll()));
        })
    }

    fn on_fext_have_none(&mut self, fext: bool, q: &mut Steps) -> ReadResult {
        logtrace!(self, "Got a BtPeerMsgs::FextHaveNone");
        self.fext_only(fext, q, |me, q| {
            me.have_.set_has_none();
            me.base.peer_info.borrow_mut().set_seed(false);
            q.push(Step::Event(tr_peer_event::GotHaveNone()));
        })
    }

    fn on_fext_reject(&mut self, fext: bool, payload: &mut MessageReader, q: &mut Steps) -> ReadResult {
        let tor = self.tor_detached();
        let r = peer_request::from_wire(payload);
        self.fext_only(fext, q, |me, q| {
            // [deviation: peer_msgs.471] an index past the last piece is ignored, so it cannot alias a real block (PW-B8)
            // [deviation: peer_msgs.473] the offset and length must also lie inside that piece, so a large offset cannot alias a block of a later piece (PW-B8)
            if piece_index_in_range(r.index, tor.piece_count()) && block_range_in_piece(r.offset, u64::from(r.length), tor.piece_size__2(r.index)) {
                let block = tor.piece_loc(r.index, r.offset, 0).block;
                if me.base.base.active_requests.test(block as usize) {
                    me.base.base.active_requests.unset(block as usize);
                    q.push(Step::Event(tr_peer_event::GotRejected(tor.block_info(), block)));
                }
            }
        })
    }
}

//|
//| ReadResult tr_peerMsgsImpl::read_piece_data(MessageReader& payload)
//| {
impl tr_peerMsgsImpl {
    // RW-13b: GotPieceData goes to `q`; a complete block is returned for the trampoline to write (that call can remove this peer).
    /// Piece data whose index, offset or length lies outside the torrent: a GotError(ERANGE) and a read error, nothing consumed.
    fn piece_data_out_of_range(q: &mut Steps) -> Handled {
        q.push(Step::Event(tr_peer_event::GotError(libc::ERANGE)));
        Handled::Done((ReadState::Err, 0))
    }
    /// True if neither the piece of `block` nor (when the block straddles two pieces) the piece of its last byte is wanted.
    fn is_unwanted_block(tor: &tr_torrent, block: tr_block_index_t) -> bool {
        let block_loc = tor.block_loc(block);
        if tor.piece_is_wanted(block_loc.piece) {
            return false;
        }
        let block_last_loc = tor.block_last_loc(block);
        block_loc.piece == block_last_loc.piece || !tor.piece_is_wanted(block_last_loc.piece)
    }
    fn read_piece_data(&mut self, payload: &mut MessageReader, q: &mut Steps) -> Handled {
//|     // <index><begin><block>
//|     auto const piece = payload.to_uint32();
//|     auto const offset = payload.to_uint32();
//|     auto const len = std::size(payload);
        let piece = payload.to_uint32();
        let offset = payload.to_uint32();
        let len = payload.size();

//|
//|     auto const loc = tor_.piece_loc(piece, offset);
//|     auto const block = loc.block;
//|     auto const block_size = tor_.block_size(block);
        let tor = self.tor_detached();
        // [deviation: peer_msgs.472] a piece index past the last piece is refused before piece_loc (PW-B8)
        if !piece_index_in_range(piece, tor.piece_count()) {
            return Self::piece_data_out_of_range(q);
        }
        // [deviation: peer_msgs.474] the offset and the data must lie inside that piece, so a large offset cannot alias a block of a later piece (PW-B8)
        if !block_range_in_piece(offset, len as u64, tor.piece_size__2(piece)) {
            return Self::piece_data_out_of_range(q);
        }
        let loc = tor.piece_loc(piece, offset, 0);
        let block = loc.block;
        let block_size = tor.block_size(block);

//|
//|     logtrace(this, fmt::format("got {:d} bytes for req {:d}:{:d}->{:d}", len, piece, offset, len));
        logtrace!(self, bformat!("got {} bytes for req {}:{}->{}", len, piece, offset, len));

//|
//|     if (loc.block_offset + len > block_size)
//|     {
//|         logwarn(this, fmt::format("got unaligned block {:d} ({:d}:{:d}->{:d})", block, piece, offset, len));
//|         return { ReadState::Err, len };
//|     }
        if loc.block_offset as usize + len > block_size as usize {
            logwarn!(self, bformat!("got unaligned block {} ({}:{}->{})", block, piece, offset, len));
            return Handled::Done((ReadState::Err, len));
        }

//|
//|     if (tor_.has_block(block))
//|     {
//|         logtrace(this, fmt::format("got completed block {:d} ({:d}:{:d}->{:d})", block, piece, offset, len));
//|         return { ReadState::Err, len };
//|     }
        if tor.has_block(block) {
            logtrace!(self, bformat!("got completed block {} ({}:{}->{})", block, piece, offset, len));
            return Handled::Done((ReadState::Err, len));
        }

//|
//|     if (auto const block_loc = tor_.block_loc(block); !tor_.piece_is_wanted(block_loc.piece))
//|     {
//|         if (auto const block_last_loc = tor_.block_last_loc(block);
//|             block_loc.piece == block_last_loc.piece || !tor_.piece_is_wanted(block_last_loc.piece))
//|         {
//|             logwarn(this, fmt::format("got unwanted block {:d} ({:d}:{:d}->{:d})", block, piece, offset, len));
//|             return { ReadState::Err, len };
//|         }
//|     }
        if Self::is_unwanted_block(tor, block) {
            logwarn!(self, bformat!("got unwanted block {} ({}:{}->{})", block, piece, offset, len));
            return Handled::Done((ReadState::Err, len));
        }

//|
//|     peer_info->set_latest_piece_data_time(tr_time());
//|     bytes_sent_to_client.add(tr_time(), len);
//|     publish(tr_peer_event::GotPieceData(len));
        self.base.peer_info.borrow_mut().set_latest_piece_data_time(tr_time());
        self.base.base.bytes_sent_to_client.add(tr_time(), len);
        q.push(Step::Event(tr_peer_event::GotPieceData(len as u32)));

//|
//|     if (loc.block_offset == 0U && len == block_size) // simple case: one message has entire block
//|     {
//|         auto buf = std::make_unique<Cache::BlockData>(block_size);
//|         payload.to_buf(std::data(*buf), len);
//|         auto const ok = client_got_block(std::move(buf), block) == 0;
//|         return { ok ? ReadState::Now : ReadState::Err, len };
//|     }
        if loc.block_offset == 0 && len == block_size as usize {
            // simple case: one message has the entire block
            let mut buf: Box<Cache__BlockData> = Box::new(vec![0u8; block_size as usize]);
            payload.to_slice(&mut buf[..len]);
            return Handled::Block { buf: Some(buf), block, len };
        }

//|
//|     auto& blocks = incoming_.blocks;
//|     auto& incoming_block = blocks.try_emplace(block, block_size).first->second;
//|     payload.to_buf(std::data(*incoming_block.buf) + loc.block_offset, len);
        let blocks = &mut self.incoming_.blocks;
        let incoming_block = blocks
            .entry(block)
            .or_insert_with(|| tr_incoming__incoming_piece_data::new(block_size));
        let dst = incoming_block.buf.as_mut().unwrap().as_mut_slice();
        let off = loc.block_offset as usize;
        // loc.block_offset + len <= block_size (checked above), so the slice stays inside the block buffer.
        payload.to_slice(&mut dst[off..off + len]);

//|
//|     if (!incoming_block.add_span(loc.block_offset, loc.block_offset + len))
//|     {
//|         return { ReadState::Err, len }; // invalid span
//|     }
        if !incoming_block.add_span(loc.block_offset as usize, loc.block_offset as usize + len) {
            return Handled::Done((ReadState::Err, len)); // invalid span
        }

//|
//|     if (!incoming_block.has_all())
//|     {
//|         return { ReadState::Later, len }; // we don't have the full block yet
//|     }
        if !incoming_block.has_all() {
            return Handled::Done((ReadState::Later, len)); // we don't have the full block yet
        }

//|
//|     auto block_buf = std::move(incoming_block.buf);
//|     blocks.erase(block); // note: invalidates `incoming_block` local
//|     auto const ok = client_got_block(std::move(block_buf), block) == 0;
//|     return { ok ? ReadState::Now : ReadState::Err, len };
        let block_buf = incoming_block.buf.take();
        blocks.remove(&block); // note: invalidates `incoming_block` local
        Handled::Block { buf: block_buf, block, len }
    }
}

//| }
//|
//| // returns 0 on success, or an errno on failure
//| int tr_peerMsgsImpl::client_got_block(std::unique_ptr<Cache::BlockData> block_data, tr_block_index_t const block)
impl tr_peerMsgsImpl {
    // [deviation: peer_msgs.480]
    // SAFETY: `this` is the live tr_peerMsgsImpl; it stays raw so no `&mut self` is live across a call that can re-enter this object (D-088, D-075(e)).
    pub unsafe fn client_got_block(this: *mut Self, block_data: Option<Box<Cache__BlockData>>, block: tr_block_index_t) -> i32 {
//| {
//|     if (auto const n_bytes = block_data ? std::size(*block_data) : 0U; n_bytes != tor_.block_size(block))
//|     {
//|         auto const n_expected = tor_.block_size(block);
//|         logdbg(this, fmt::format("wrong block size: expected {:d}, got {:d}", n_expected, n_bytes));
//|         return EMSGSIZE;
//|     }
        // SAFETY: `this` is live per the caller's contract; tor_ outlives this peer.
        let tor: *const tr_torrent = unsafe { (*this).tor_ };
        let n_bytes = block_data.as_ref().map_or(0, |d| d.len());
        // SAFETY: tor_ is the torrent that owns this peer and outlives it, as upstream assumes.
        if n_bytes != unsafe { (*tor).block_size(block) } as usize {
            // SAFETY: tor_ is the torrent that owns this peer and outlives it, as upstream assumes.
            let n_expected = unsafe { (*tor).block_size(block) };
            // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
            logdbg!(unsafe { &*this }, bformat!("wrong block size: expected {}, got {}", n_expected, n_bytes));
            return libc::EMSGSIZE;
        }

//|
//|     logtrace(this, fmt::format("got block {:d}", block));
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        logtrace!(unsafe { &*this }, bformat!("got block {}", block));

//|
//|     // NB: if writeBlock() fails the torrent may be paused.
//|     // If this happens, this object will be destructed and must no longer be used.
//|     if (auto const err = session->cache->write_block(tor_.id(), block, std::move(block_data)); err != 0)
//|     {
//|         return err;
//|     }
//|
        // SAFETY: the session outlives every peer it owns; only its pointer is read (no `&mut tr_session`, RW-19b S8a, item 26d).
        let session = unsafe { (*this).base.base.session };
        // SAFETY: tor_ is the torrent that owns this peer and outlives it, as upstream assumes.
        let err = tr_session::cache_write_block(session, unsafe { (*tor).id() }, block, block_data);
        if err != 0 {
            return err;
        }

//|     active_requests.unset(block);
//|     publish(tr_peer_event::GotBlock(tor_.block_info(), block));
//|
//|     return 0;
//| }
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn); tor_ outlives this peer.
        unsafe {
            (*this).base.base.active_requests.unset(block as usize);
            Self::publish(this, &tr_peer_event::GotBlock((*tor).block_info(), block));
        }

        0
    }
}

//|
//| // ---
//|

//| void tr_peerMsgsImpl::did_write(tr_peerIo* /*io*/, size_t bytes_written, bool was_piece_data, void* vmsgs)
//| {
impl tr_peerMsgsImpl {
    pub fn did_write(_io: *mut tr_peerIo, bytes_written: usize, was_piece_data: bool, vmsgs: *mut c_void) {
        // SAFETY: vmsgs is the tr_peerMsgsImpl that registered this callback, alive while its io is.
        // The strong handle keeps it alive across the publish below, as upstream's shared_from_this() does.
        let msgs_strong = unsafe { (*std::ptr::addr_of!((*(vmsgs as *const tr_peerMsgsImpl)).weak_this)).lock() };
        // [deviation: peer_msgs.413]
        let msgs: *mut tr_peerMsgsImpl = vmsgs as *mut tr_peerMsgsImpl;

//|     auto const msgs = static_cast<tr_peerMsgsImpl*>(vmsgs)->shared_from_this();
//|
//|     if (was_piece_data)
//|     {
//|         msgs->peer_info->set_latest_piece_data_time(tr_time());
//|         msgs->publish(tr_peer_event::SentPieceData(bytes_written));
//|         msgs->bytes_sent_to_peer.add(tr_time(), bytes_written);
        if was_piece_data {
            // SAFETY: msgs is alive (held by msgs_strong); the raw form avoids a &mut live across the re-entrant publish.
            unsafe {
                (*msgs).base.peer_info.borrow_mut().set_latest_piece_data_time(tr_time());
                Self::publish(msgs, &tr_peer_event::SentPieceData(bytes_written as u32));
                (*msgs).base.base.bytes_sent_to_peer.add(tr_time(), bytes_written);
            }
        }
    }
}

//|     }
//| }
//|
//| ReadState tr_peerMsgsImpl::can_read(tr_peerIo* io, void* vmsgs, size_t* piece)
//| {
impl tr_peerMsgsImpl {
    /// # Safety
    /// `io` must be the live peer io calling back and `vmsgs` the `tr_peerMsgsImpl` registered with it by the ctor.
    // SAFETY: the contract is the `# Safety` section above; peer-io calls it with the pair registered by the ctor
    pub unsafe fn can_read(io: *mut tr_peerIo, vmsgs: *mut c_void, piece: &mut usize) -> ReadState {
        // SAFETY: vmsgs is the tr_peerMsgsImpl registered by the ctor and io is the live peer io calling us; both stay raw so no `&mut self`/`&mut tr_peerIo` is live across process_peer_message, which can re-enter and remove this peer (D-084 C1, D-075(e), D-088); process_peer_message takes the raw receiver `msgs` and the payload as a local `&mut` (`mem::take`n out of `incoming_.payload` and put back after), so no `&mut` into the object is live across its `publish` calls (D-089 R3); the keep-alive below owns the object until return
        unsafe {
//|     // Some errors (e.g. disk IO error) can immediately remove this peer from the peer mgr,
//|     // which will destroy this object if we don't keep it alive
//|     auto const msgs = static_cast<tr_peerMsgsImpl*>(vmsgs)->shared_from_this();
            // [deviation: peer_msgs.300]
            let msgs_keep_alive: shim::SharedPtr<dyn tr_peerMsgs__virtual> = (*std::ptr::addr_of!((*(vmsgs as *mut tr_peerMsgsImpl)).weak_this)).lock();
            let msgs: *mut tr_peerMsgsImpl = vmsgs as *mut tr_peerMsgsImpl;
//|
//|     // https://www.bittorrent.org/beps/bep_0003.html
//|     // Next comes an alternating stream of length prefixes and messages.
//|     // Messages of length zero are keepalives, and ignored.
//|     // All non-keepalive messages start with a single byte which gives their type.
//|     //
//|     // https://wiki.theory.org/BitTorrentSpecification
//|     // All of the remaining messages in the protocol take the form of
//|     // <length prefix><message ID><payload>. The length prefix is a four byte
//|     // big-endian value. The message ID is a single decimal byte.
//|     // The payload is message dependent.
//|
//|     // read <length prefix>
//|     auto& current_message_len = msgs->incoming_.length; // the full message payload length. Includes the +1 for id length
            let current_message_len: *mut Option<u32> = std::ptr::addr_of_mut!((*msgs).incoming_.length);
//|     if (!current_message_len)
            if (*current_message_len).is_none() {
//|     {
//|         auto message_len = uint32_t{};
//|         if (io->read_buffer_size() < sizeof(message_len))
                if (*io).read_buffer_size() < std::mem::size_of::<u32>() {
//|         {
//|             return ReadState::Later;
                    return ReadState::Later;
//|         }
                }
//|
//|         io->read_uint32(&message_len);
                // the size was checked above, so the read always succeeds
                let Some(message_len) = (*io).read_u32() else { return ReadState::Later };
//|
//|         // The keep-alive message is a message with zero bytes,
//|         // specified with the length prefix set to zero.
//|         // There is no message ID and no payload.
//|         if (message_len == 0U)
                if message_len == 0 {
//|         {
//|             logtrace(msgs, "got KeepAlive");
                    logtrace!(&*msgs, b"got KeepAlive".to_vec());
//|             return ReadState::Now;
                    return ReadState::Now;
//|         }
                }
//|
//|         current_message_len = message_len;
                *current_message_len = Some(message_len);
//|     }
            }
//|
//|     // read <message ID>
//|     auto& current_message_type = msgs->incoming_.id;
            let current_message_type: *mut Option<u8> = std::ptr::addr_of_mut!((*msgs).incoming_.id);
//|     if (!current_message_type)
            if (*current_message_type).is_none() {
//|     {
//|         auto message_type = uint8_t{};
                let mut message_type: u8 = 0;
//|         if (io->read_buffer_size() < sizeof(message_type))
                if (*io).read_buffer_size() < std::mem::size_of::<u8>() {
//|         {
//|             return ReadState::Later;
                    return ReadState::Later;
//|         }
                }
//|
//|         io->read_uint8(&message_type);
                (*io).read_uint8(&mut message_type);
//|         current_message_type = message_type;
                *current_message_type = Some(message_type);
//|     }
            }
            // [deviation: peer_msgs.465] reject an oversize length as soon as id and length are known, before buffering (PW-B2)
            let tor_pieces = if (*(*msgs).tor_).has_metainfo() { Some((*(*msgs).tor_).piece_count()) } else { None };
            if (*current_message_len).unwrap() > max_message_len(tor_pieces, (*current_message_type).unwrap()) {
                Self::publish(msgs, &tr_peer_event::GotError(libc::EMSGSIZE));
                return ReadState::Err;
            }
//|
//|     // read <payload>
//|     auto& current_payload = msgs->incoming_.payload;
            let current_payload: *mut MessageBuffer = std::ptr::addr_of_mut!((*msgs).incoming_.payload);
//|     auto const full_payload_len = *current_message_len - sizeof(*current_message_type);
            let full_payload_len: usize = (*current_message_len).unwrap() as usize - std::mem::size_of::<u8>();
//|     auto n_left = full_payload_len - std::size(current_payload);
            let mut n_left: usize = full_payload_len - (*current_payload).size();
//|     auto const [buf, n_this_pass] = current_payload.reserve_space(std::min(n_left, io->read_buffer_size()));
            let n_this_pass = std::cmp::min(n_left, (*io).read_buffer_size());
            let buf = (*current_payload).reserve_slice(n_this_pass);
//|     io->read_bytes(buf, n_this_pass);
            (*io).read_bytes(buf);
//|     current_payload.commit_space(n_this_pass);
            (*current_payload).commit_space(n_this_pass);
//|     n_left -= n_this_pass;
            n_left -= n_this_pass;
//|     logtrace(msgs, fmt::format("read {:d} payload bytes; {:d} left to go", n_this_pass, n_left));
            // [deviation: peer_msgs.305]
            logtrace!(&*msgs, bformat!("read {} payload bytes; {} left to go", n_this_pass, n_left));
//|
//|     if (n_left > 0U)
            if n_left > 0 {
//|     {
//|         return ReadState::Later;
                return ReadState::Later;
//|     }
            }
//|
//|     // The incoming message is now complete. After processing the message
//|     // with `process_peer_message()`, reset the peerMsgs' incoming
//|     // field so it's ready to receive the next message.
//|
//|     auto const [read_state, n_piece_bytes_read] = msgs->process_peer_message(*current_message_type, current_payload);
            // [deviation: peer_msgs.301]
            // RW-13b: the payload is taken out of the object for the call (the handlers hold `&mut` of the object), then put back
            // so its allocation is kept for the next message
            let mut payload = std::mem::take(&mut *current_payload);
            let (read_state, n_piece_bytes_read) = tr_peerMsgsImpl::process_peer_message(msgs, (*current_message_type).unwrap(), &mut payload);
//|     *piece = n_piece_bytes_read;
            *piece = n_piece_bytes_read;
//|
//|     current_message_len.reset();
            *current_message_len = None;
//|     current_message_type.reset();
            *current_message_type = None;
//|     current_payload.clear();
            payload.clear();
            *current_payload = payload;
//|
//|     return read_state;
            return read_state;
//| }
        }
    }
}
//|
//| void tr_peerMsgsImpl::got_error(tr_peerIo* /*io*/, tr_error const& /*error*/, void* vmsgs)
//| {
impl tr_peerMsgsImpl {
    pub fn got_error(_io: *mut tr_peerIo, _error: &tr_error, vmsgs: *mut c_void) {
//|     static_cast<tr_peerMsgsImpl*>(vmsgs)->publish(tr_peer_event::GotError(ENOTCONN));
        // SAFETY: vmsgs is the tr_peerMsgsImpl registered by the ctor; it stays raw until the call and the receiver is taken from the raw pointer only for publish (D-084 C1)
        unsafe { Self::publish(vmsgs as *mut tr_peerMsgsImpl, &tr_peer_event::GotError(libc::ENOTCONN)); }
//| }
    }
}
//|
//| // ---
//|
//| void tr_peerMsgsImpl::pulse()
//| {
impl tr_peerMsgsImpl {
    // RW-15b: raw receiver (was `&mut self` turned into a raw pointer for maybe_send_block_requests): the pulse reaches
    // peer-mgr (the swarm handles the SentCancel events of timed-out requests, the wishlist walks every peer of the swarm
    // for the next requests), so no `&mut` of this peer is live across those calls; each own step takes a short `&mut`.
    // SAFETY: `this` is a live tr_peerMsgsImpl that its swarm keeps alive for the call, with no reference to it live (D-088).
    pub unsafe fn pulse(this: *mut Self) {
//|     auto const now_sec = tr_time();
        let now_sec = tr_time();
//|     auto const now_msec = tr_time_msec();
        let now_msec = tr_time_msec();
//|
//|     check_request_timeout(now_sec);
        // the SentCancel events are published here, before the next requests are picked, as before
        let mut q = Steps::new();
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe {
            (*this).queue_check_request_timeout(now_sec, &mut q);
            Self::run_steps(this, q);
        }
//|     update_desired_request_count();
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { (*this).update_desired_request_count(); }
//|     maybe_send_block_requests();
        // [deviation: peer_msgs.460]
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { Self::maybe_send_block_requests(this); }
//|     maybe_send_metadata_requests(now_sec);
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { (*this).maybe_send_metadata_requests(now_sec); }
//|     fill_output_buffer(now_sec, now_msec);
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        unsafe { (*this).fill_output_buffer(now_sec, now_msec); }
//| }
    }
}
//|
//| void tr_peerMsgsImpl::maybe_send_metadata_requests(time_t now) const
//| {
impl tr_peerMsgsImpl {
    pub fn maybe_send_metadata_requests(&self, now: i64) {
//|     if (!can_xfer_metadata())
        if !self.can_xfer_metadata() {
//|     {
//|         return;
            return;
//|     }
        }
//|
//|     if (auto const piece = tor_.get_next_metadata_request(now); piece)
        {
        // SAFETY: tor_ is the torrent that owns this peer and outlives it.
        let piece = unsafe { (*self.tor_).get_next_metadata_request(now) };
        if piece.is_some() {
//|     {
//|         auto tmp = tr_variant{};
            let mut tmp = tr_variant::new();
//|         tr_variantInitDict(&tmp, 3);
            tr_variantInitDict(&mut tmp, 3);
//|         tr_variantDictAddInt(&tmp, TR_KEY_msg_type, MetadataMsgType::Request);
            tr_variantDictAddInt(Some(&mut tmp), TR_KEY_msg_type, MetadataMsg::Request as i64);
//|         tr_variantDictAddInt(&tmp, TR_KEY_piece, *piece);
            tr_variantDictAddInt(Some(&mut tmp), TR_KEY_piece, piece.unwrap());
//|         protocol_send_message(BtPeerMsgs::Ltep, ut_metadata_id_, tr_variant_serde::benc().to_string(tmp));
            self.protocol_send_message(MsgWriter::ltep(self.ut_metadata_id_, &tr_variant_serde::benc().to_string(&tmp)));
//|     }
        }
        }
//| }
    }
}
//|
//| void tr_peerMsgsImpl::maybe_send_block_requests()
//| {
impl tr_peerMsgsImpl {
    // SAFETY: the caller passes a live object (and a live payload reader); the raw receiver keeps `&mut self` out of the calls into peer-mgr/torrent (D-089, D-075(e)).
    pub unsafe fn maybe_send_block_requests(this: *mut Self) {
//|     if (!tor_.client_can_download())
        // SAFETY: tor_ is the torrent that owns this peer and outlives it, as upstream assumes.
        if !unsafe { (*(*this).tor_).client_can_download() } {
//|     {
//|         return;
            return;
//|     }
        }
//|
//|     auto const n_active = active_req_count(TR_CLIENT_TO_PEER);
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        let n_active = unsafe { (*this).active_req_count(TR_CLIENT_TO_PEER) };
//|     if (n_active >= desired_request_count_)
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        if n_active >= unsafe { (*this).desired_request_count_ } {
//|     {
//|         return;
            return;
//|     }
        }
//|
//|     TR_ASSERT(client_is_interested());
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        TR_ASSERT!(unsafe { (*this).base.client_is_interested() });
//|     TR_ASSERT(!client_is_choked());
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        TR_ASSERT!(!unsafe { (*this).base.client_is_choked() });
//|
//|     auto const n_wanted = desired_request_count_ - n_active;
        // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
        let n_wanted = unsafe { (*this).desired_request_count_ } - n_active;
//|     if (auto const requests = tr_peerMgrGetNextRequests(&tor_, this, n_wanted); !std::empty(requests))
        {
        // [deviation: peer_msgs.461]
        // SAFETY: tor_ outlives this peer and `this` is live; no `&mut` to the torrent or the peer object is live across the call (D-089 R1, D-075(e)). RW-15f item 5: both go as shared references; the wishlist walk only reads them (has_piece, the wishlist mediator's torrent reads), and nothing on this path (peer pulse) writes them.
        let requests = unsafe { tr_peerMgrGetNextRequests(&*(*this).tor_, &*this, n_wanted) };
        if !requests.is_empty() {
//|     {
//|         request_blocks(std::data(requests), std::size(requests));
            // RW-13b: the Requests are written under a short `&mut` borrow, then the SentRequest events are published
            let mut q = Steps::new();
            // SAFETY: `this` is live and kept alive by the caller, per the caller's contract of this `unsafe fn` (SAFETY note on the fn).
            unsafe {
                (*this).queue_request_blocks(&requests, &mut q);
                Self::run_steps(this, q);
            }
//|     }
        }
        }
//| }
    }
}
//|
//| void tr_peerMsgsImpl::check_request_timeout(time_t const now)
//| {
impl tr_peerMsgsImpl {
    // RW-13b: the SentCancel events are queued and published once the loop is done; RW-15b: by the caller (`pulse` runs
    // them before it picks the next requests, `check_request_timeout` right after the loop)
    fn queue_check_request_timeout(&mut self, now: i64, q: &mut Steps) {
//|     std::sort(std::begin(request_timeouts_), std::end(request_timeouts_));
        self.request_timeouts_.sort_unstable_by(|a, b| a.cmp(b));
//|
//|     for (auto it = std::begin(request_timeouts_); it != std::end(request_timeouts_);)
        { let mut it: usize = 0; while it != self.request_timeouts_.len() {
//|     {
//|         auto const [block, timeout] = *it;
            let (block, timeout) = self.request_timeouts_[it];
//|
//|         if (auto const next = std::next(it); next != std::end(request_timeouts_) && block == next->first)
            let next = it + 1;
            if next != self.request_timeouts_.len() && block == self.request_timeouts_[next].0 {
//|         {
//|             // A new request superseded this request, discard
//|             it = request_timeouts_.erase(it);
                self.request_timeouts_.remove(it);
//|             continue;
                continue;
//|         }
            }
//|
//|         if (!active_requests.test(block))
            if !self.base.base.active_requests.test(block as usize) {
//|         {
//|             // request no longer active, discard
//|             it = request_timeouts_.erase(it);
                self.request_timeouts_.remove(it);
//|             continue;
                continue;
//|         }
            }
//|
//|         if (now >= timeout)
            if now >= timeout {
//|         {
//|             // request timed out, discard
//|             cancel_block_request(block);
                q.push(Step::Event(self.cancel_block_request(block)));
//|             it = request_timeouts_.erase(it);
                self.request_timeouts_.remove(it);
//|             continue;
                continue;
//|         }
            }
//|
//|         ++it;
            it += 1;
//|     }
        } }
//| }
    }
}
impl tr_peerMsgsImpl {
    /// The timeout check for a caller that holds `&mut self` (tests); the swarm's pulse uses the queued form (RW-15b).
    pub fn check_request_timeout(&mut self, now: i64) {
        let mut q = Steps::new();
        self.queue_check_request_timeout(now, &mut q);
        self.flush(q);
    }
}
//|
//| [[nodiscard]] size_t tr_peerMsgsImpl::fill_output_buffer_impl(time_t now_sec, uint64_t now_msec)
//| {
impl tr_peerMsgsImpl {
    pub fn fill_output_buffer_impl(&mut self, now_sec: i64, now_msec: u64) -> usize {
//|     auto n_bytes_written = size_t{};
        let mut n_bytes_written: usize = 0;
//|
//|     // fulfill metadata requests
//|     for (;;)
        loop {
//|     {
//|         auto const old_len = n_bytes_written;
            let old_len = n_bytes_written;
//|         n_bytes_written += add_next_metadata_piece();
            n_bytes_written += self.add_next_metadata_piece();
//|         if (old_len == n_bytes_written)
            if old_len == n_bytes_written {
//|         {
//|             break;
                break;
//|         }
            }
//|     }
        }
//|
//|     // fulfill piece requests
//|     for (;;)
        loop {
//|     {
//|         auto const old_len = n_bytes_written;
            let old_len = n_bytes_written;
//|         n_bytes_written += add_next_block(now_sec, now_msec);
            n_bytes_written += self.add_next_block(now_sec, now_msec);
//|         if (old_len == n_bytes_written)
            if old_len == n_bytes_written {
//|         {
//|             break;
                break;
//|         }
            }
//|     }
        }
//|
//|     if (client_sent_at_ != 0 && now_sec - client_sent_at_ > KeepaliveIntervalSecs)
        if self.client_sent_at_ != 0 && now_sec - self.client_sent_at_ > KeepaliveIntervalSecs {
//|     {
//|         n_bytes_written += protocol_send_keepalive();
            n_bytes_written += self.protocol_send_keepalive();
//|     }
        }
//|
//|     return n_bytes_written;
        return n_bytes_written;
//| }
    }
}
//|
//| [[nodiscard]] size_t tr_peerMsgsImpl::add_next_metadata_piece()
//| {
impl tr_peerMsgsImpl {
    pub fn add_next_metadata_piece(&mut self) -> usize {
//|     auto const piece = pop_next_metadata_request();
        let piece = self.pop_next_metadata_request();
//|
//|     if (!piece.has_value()) // no pending requests
        if piece.is_none() {
//|     {
//|         return {};
            return 0;
//|     }
        }
//|
//|     auto data = tor_.get_metadata_piece(*piece);
        let data = self.tor_ref().get_metadata_piece(piece.unwrap());
//|     if (!data)
        if data.is_none() {
//|     {
//|         // send a reject
//|         auto tmp = tr_variant{};
            let mut tmp = tr_variant::new();
//|         tr_variantInitDict(&tmp, 2);
            tr_variantInitDict(&mut tmp, 2);
//|         tr_variantDictAddInt(&tmp, TR_KEY_msg_type, MetadataMsgType::Reject);
            tr_variantDictAddInt(Some(&mut tmp), TR_KEY_msg_type, MetadataMsg::Reject as i64);
//|         tr_variantDictAddInt(&tmp, TR_KEY_piece, *piece);
            tr_variantDictAddInt(Some(&mut tmp), TR_KEY_piece, piece.unwrap());
//|         return protocol_send_message(BtPeerMsgs::Ltep, ut_metadata_id_, tr_variant_serde::benc().to_string(tmp));
            return self.protocol_send_message(MsgWriter::ltep(self.ut_metadata_id_, &tr_variant_serde::benc().to_string(&tmp)));
//|     }
        }
//|
//|     // send the metadata
//|     auto tmp = tr_variant{};
        let mut tmp = tr_variant::new();
//|     tr_variantInitDict(&tmp, 3);
        tr_variantInitDict(&mut tmp, 3);
//|     tr_variantDictAddInt(&tmp, TR_KEY_msg_type, MetadataMsgType::Data);
        tr_variantDictAddInt(Some(&mut tmp), TR_KEY_msg_type, MetadataMsg::Data as i64);
//|     tr_variantDictAddInt(&tmp, TR_KEY_piece, *piece);
        tr_variantDictAddInt(Some(&mut tmp), TR_KEY_piece, piece.unwrap());
//|     tr_variantDictAddInt(&tmp, TR_KEY_total_size, tor_.info_dict_size());
        tr_variantDictAddInt(Some(&mut tmp), TR_KEY_total_size, self.tor_ref().info_dict_size() as i64);
//|     return protocol_send_message(BtPeerMsgs::Ltep, ut_metadata_id_, tr_variant_serde::benc().to_string(tmp), *data);
        return self.protocol_send_message(MsgWriter::ltep(self.ut_metadata_id_, &tr_variant_serde::benc().to_string(&tmp)).bytes(data.as_ref().unwrap().as_slice()));
//| }
    }
}
//|
//| [[nodiscard]] size_t tr_peerMsgsImpl::add_next_block(time_t now_sec, uint64_t now_msec)
//| {
impl tr_peerMsgsImpl {
    // [deviation: peer_msgs.480]
    pub fn add_next_block(&mut self, now_sec: i64, now_msec: u64) -> usize {
        let tor: *mut tr_torrent = self.tor_;
//|     if (std::empty(peer_requested_) || io_->get_write_buffer_space(now_msec) == 0U)
        if self.peer_requested_.is_empty() || self.io_ref().get_write_buffer_space(now_msec) == 0 {
//|     {
//|         return {};
            return 0;
//|     }
        }
//|
//|     auto const req = peer_requested_.front();
        let req = *self.peer_requested_.front().unwrap();
//|     peer_requested_.pop_front();
        self.peer_requested_.pop_front();
//|
//|     auto buf = std::array<uint8_t, tr_block_info::BlockSize>{};
        let mut buf = [0u8; tr_block_info::BlockSize as usize];
//|     auto ok = is_valid_request(req) && tor_.has_piece(req.index);
        // UNS-09b rest: has_piece takes `&self`, so the shared view tor_ref() reads it (no unsafe here).
        let mut ok = self.is_valid_request(&req) && self.tor_ref().has_piece(req.index);
//|
//|     if (ok)
        if ok {
//|     {
//|         ok = tor_.ensure_piece_is_checked(req.index);
            // SAFETY: tor_ is the torrent that owns this peer and outlives it.
            ok = unsafe { (*tor).ensure_piece_is_checked(req.index) };
//|
//|         if (!ok)
            if !ok {
//|         {
//|             tor_.error().set_local_error(fmt::format("Please Verify Local Data! Piece #{:d} is corrupt.", req.index));
                // [deviation: peer_msgs.306]
                // SAFETY: tor_ is the torrent that owns this peer and outlives it.
                unsafe { (*tor).error().set_local_error(&bformat!("Please Verify Local Data! Piece #{} is corrupt.", req.index)); }
//|         }
            }
//|     }
        }
//|
//|     if (ok)
        if ok {
//|     {
//|         ok = session->cache->read_block(tor_, tor_.piece_loc(req.index, req.offset), req.length, std::data(buf)) == 0;
            let s = self.base.base.session;
            // UNS-09b rest: a shared view of the torrent, not tied to the borrow of self (tor_detached).
            let tor_ref = self.tor_detached();
            // RW-19b S8a, BUG-93: a failed flush on this read queues its error step (the stop would free this peer here)
            ok = tr_session::cache_read(s, tor_ref, &tor_ref.piece_loc(req.index, req.offset, 0), &mut buf[..req.length as usize]) == 0;
//|     }
        }
//|
//|     if (ok)
        if ok {
//|     {
//|         blocks_sent_to_peer.add(now_sec, 1);
            self.base.base.blocks_sent_to_peer.add(now_sec, 1);
//|         auto const piece_data = std::string_view{ reinterpret_cast<char const*>(std::data(buf)), req.length };
            let piece_data: &[u8] = &buf[..req.length as usize];
//|         return protocol_send_message(BtPeerMsgs::Piece, req.index, req.offset, piece_data);
            return self.protocol_send_message(MsgWriter::new(BtMsg::Piece).u32(req.index).u32(req.offset).bytes(piece_data));
//|     }
        }
//|
//|     if (io_->supports_fext())
        if self.io_ref().supports_fext() {
//|     {
//|         return protocol_send_reject(req);
            return self.protocol_send_reject(&req);
//|     }
        }
//|
//|     return {};
        return 0;
//| }
    }
}
//|
//| // ---
//|
//| bool tr_peerMsgsImpl::is_valid_request(peer_request const& req) const
//| {
impl tr_peerMsgsImpl {
    pub fn is_valid_request(&self, req: &peer_request) -> bool {
        let tor: &tr_torrent = self.tor_ref();
//|     int err = 0;
        let mut err: i32 = 0;
//|
//|     if (req.index >= tor_.piece_count())
        if req.index >= tor.piece_count() {
//|     {
//|         err = 1;
            err = 1;
//|     }
        }
//|     else if (req.length < 1)
        else if req.length < 1 {
//|     {
//|         err = 2;
            err = 2;
//|     }
        }
//|     else if (req.offset + req.length > tor_.piece_size(req.index))
        // [deviation: peer_msgs.467] request end is compared in u64 so it cannot wrap (PW-B6)
        else if !request_fits_in_piece(req.offset, req.length, tor.piece_size__2(req.index)) {
//|     {
//|         err = 3;
            err = 3;
//|     }
        }
//|     else if (req.length > tr_block_info::BlockSize)
        else if req.length > tr_block_info::BlockSize {
//|     {
//|         err = 4;
            err = 4;
//|     }
        }
//|     else if (tor_.piece_loc(req.index, req.offset, req.length).byte > tor_.total_size())
        else if tor.piece_loc(req.index, req.offset, req.length).byte > tor.total_size() {
//|     {
//|         err = 5;
            err = 5;
//|     }
        }
//|
//|     if (err != 0)
        if err != 0 {
//|     {
//|         tr_logAddTraceTor(&tor_, fmt::format("index {} offset {} length {} err {}", req.index, req.offset, req.length, err));
            // [deviation: peer_msgs.306]
            tr_logAddTraceTor!(tor, bformat!("index {} offset {} length {} err {}", req.index, req.offset, req.length, err));
//|     }
        }
//|
//|     return err == 0;
        return err == 0;
//| }
    }
}
//|
//| [[nodiscard]] bool tr_peerMsgsImpl::can_add_request_from_peer(peer_request const& req)
//| {
impl tr_peerMsgsImpl {
    pub fn can_add_request_from_peer(&mut self, req: &peer_request) -> bool {
//|     if (peer_is_choked())
        if self.base.peer_is_choked() {
//|     {
//|         logtrace(this, "rejecting request from choked peer");
            logtrace!(self, b"rejecting request from choked peer".to_vec());
//|         return false;
            return false;
//|     }
        }
//|
//|     if (std::size(peer_requested_) >= client_reqq())
        if self.peer_requested_.len() >= self.client_reqq() {
//|     {
//|         logtrace(this, "rejecting request ... reqq is full");
            logtrace!(self, b"rejecting request ... reqq is full".to_vec());
//|         return false;
            return false;
//|     }
        }
//|
//|     if (!is_valid_request(req))
        if !self.is_valid_request(req) {
//|     {
//|         logtrace(this, "rejecting an invalid request.");
            logtrace!(self, b"rejecting an invalid request.".to_vec());
//|         return false;
            return false;
//|     }
        }
//|
//|     if (!tor_.has_piece(req.index))
        if !self.tor_ref().has_piece(req.index) {
//|     {
//|         logtrace(this, "rejecting request for a piece we don't have.");
            logtrace!(self, b"rejecting request for a piece we don't have.".to_vec());
//|         return false;
            return false;
//|     }
        }
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| size_t tr_peerMsgsImpl::max_available_reqs() const
//| {
impl tr_peerMsgsImpl {
    pub fn max_available_reqs(&self) -> usize {
        let tor: &tr_torrent = self.tor_ref();
//|     if (tor_.is_done() || !tor_.has_metainfo() || client_is_choked() || !client_is_interested())
        if tor.is_done() || !tor.has_metainfo() || self.base.client_is_choked() || !self.base.client_is_interested() {
//|     {
//|         return 0;
            return 0;
//|     }
        }
//|
//|     // Get the rate limit we should use.
//|     // TODO: this needs to consider all the other peers as well...
//|     uint64_t const now = tr_time_msec();
        let now: u64 = tr_time_msec();
//|     auto rate = get_piece_speed(now, TR_PEER_TO_CLIENT);
        let mut rate = self.get_piece_speed(now, TR_PEER_TO_CLIENT);
//|     if (tor_.uses_speed_limit(TR_PEER_TO_CLIENT))
        if tor.uses_speed_limit(TR_PEER_TO_CLIENT) {
//|     {
//|         rate = std::min(rate, tor_.speed_limit(TR_PEER_TO_CLIENT));
            rate = rate.min(tor.speed_limit(TR_PEER_TO_CLIENT));
//|     }
        }
//|
//|     // honor the session limits, if enabled
//|     if (tor_.uses_session_limits())
        if tor.uses_session_limits() {
//|     {
//|         if (auto const limit = session->active_speed_limit(TR_PEER_TO_CLIENT))
            // SAFETY: the session outlives every torrent and peer, as upstream assumes.
            {
            let limit = self.session_ref().active_speed_limit(TR_PEER_TO_CLIENT);
            if let Some(other) = limit {
//|         {
//|             rate = std::min(rate, *limit);
                rate = rate.min(other);
//|         }
            }
            }
//|     }
        }
//|
//|     // use this desired rate to figure out how
//|     // many requests we should send to this peer
//|     static auto constexpr Floor = size_t{ 32 };
        const Floor: usize = 32;
//|     static size_t constexpr Seconds = RequestBufSecs;
        const Seconds: usize = RequestBufSecs as usize;
//|     size_t const estimated_blocks_in_period = (rate.base_quantity() * Seconds) / tr_block_info::BlockSize;
        let estimated_blocks_in_period: usize = (rate.base_quantity() as usize * Seconds) / tr_block_info::BlockSize as usize;
//|     auto const ceil = peer_reqq_.value_or(PeerReqQDefault);
        let ceil: usize = self.peer_reqq_.unwrap_or(PeerReqQDefault as usize);
//|
//|     // - Don't use std::clamp as `ceil` can be smaller than `Floor`
//|     // - Peer-supplied ReqQ should take the highest priority
//|     return std::min(ceil, std::max(estimated_blocks_in_period, Floor));
        return std::cmp::min(ceil, std::cmp::max(estimated_blocks_in_period, Floor));
//| }
    }
}
//|
//| } // namespace
// [no-equivalent: end of anonymous namespace; items are private]
//|
//| tr_peerMsgs::tr_peerMsgs(
//|     tr_torrent const& tor,
//|     std::shared_ptr<tr_peer_info> peer_info_in,
//|     tr_peer_id_t peer_id,
//|     bool connection_is_encrypted,
//|     bool connection_is_incoming,
//|     bool connection_is_utp)
impl tr_peerMsgs {
    pub fn new(tor: &tr_torrent, peer_info_in: PeerInfoPtr, peer_id: tr_peer_id_t, connection_is_encrypted: bool, connection_is_incoming: bool, connection_is_utp: bool) -> Self {
        let mut this = Self {
//|     : tr_peer{ tor }
            base: tr_peer::new(tor),
//|     , peer_info{ std::move(peer_info_in) }
            peer_info: peer_info_in,
//|     , peer_id_{ peer_id }
            peer_id_: peer_id,
//|     , connection_is_encrypted_{ connection_is_encrypted }
            connection_is_encrypted_: connection_is_encrypted,
//|     , connection_is_incoming_{ connection_is_incoming }
            connection_is_incoming_: connection_is_incoming,
//|     , connection_is_utp_{ connection_is_utp }
            connection_is_utp_: connection_is_utp,
            user_agent_: tr_interned_string::new(),
            is_active_: [false; 2],
            client_is_choked_: true,
            client_is_interested_: false,
            peer_is_choked_: true,
            peer_is_interested_: false,
            is_disconnecting_: false,
        };
//| {
//|     auto client = tr_interned_string{};
        let mut client = tr_interned_string::new();
//|     if (peer_id != tr_peer_id_t{})
        // [deviation: peer_msgs.415]
        if peer_id != [0u8; 20] {
//|     {
//|         auto buf = std::array<char, 128>{};
            let mut buf = [0u8; 128];
//|         tr_clientForId(std::data(buf), sizeof(buf), peer_id);
            crate::clients::tr_clientForId_buf(&mut buf, peer_id);
//|         client = tr_interned_string{ tr_strv_convert_utf8(std::data(buf)) };
            // tr_clientForId NUL-terminates buf; without a NUL the whole buffer is taken
            let name = std::ffi::CStr::from_bytes_until_nul(&buf).map_or(&buf[..], |name| name.to_bytes());
            client = tr_interned_string::new__3(&tr_strv_convert_utf8(name));
//|     }
        }
//|     set_user_agent(client);
        this.set_user_agent(client);
//|     peer_info->set_connected(tr_time());
        // SAFETY: peer_info was just moved into this and is non-null as upstream assumes.
        this.peer_info.borrow_mut().set_connected(tr_time(), true, false);
//|     ++n_peers;
        tr_peerMsgs__n_peers.fetch_add(1, Ordering::SeqCst);
        return this;
//| }
    }
}
//|
//| tr_peerMsgs::~tr_peerMsgs()
//| {
impl Drop for tr_peerMsgs {
    fn drop(&mut self) {
//|     peer_info->set_connected(tr_time(), false, is_disconnecting());
        // SAFETY: peer_info is non-null as upstream assumes and still owned by self here.
        { let disconnecting = self.is_disconnecting(); self.peer_info.borrow_mut().set_connected(tr_time(), false, disconnecting); }
//|     TR_ASSERT(n_peers > 0U);
        TR_ASSERT!(tr_peerMsgs__n_peers.load(Ordering::SeqCst) > 0);
//|     --n_peers;
        tr_peerMsgs__n_peers.fetch_sub(1, Ordering::SeqCst);
//| }
    }
}
//|
//| std::shared_ptr<tr_peerMsgs> tr_peerMsgs::create(
//|     tr_torrent& torrent,
//|     std::shared_ptr<tr_peer_info> peer_info,
//|     std::shared_ptr<tr_peerIo> io,
//|     tr_peer_id_t peer_id,
//|     tr_peer_callback_bt callback,
//|     void* callback_data)
//| {
impl dyn tr_peerMsgs__virtual {
    // [deviation: peer_msgs.479] RW-19b S7a (16-C3): `&tr_torrent` along create / create_for_swarm / create_with_sink / tr_peerMsgsImpl::new
    pub fn create(torrent: &tr_torrent, peer_info: PeerInfoPtr, io: shim::SharedPtr<tr_peerIo>, peer_id: tr_peer_id_t, callback: tr_peer_callback_bt, callback_data: *mut c_void) -> shim::SharedPtr<dyn tr_peerMsgs__virtual> {
//|     return std::make_shared<tr_peerMsgsImpl>(torrent, std::move(peer_info), std::move(io), peer_id, callback, callback_data);
        // [deviation: peer_msgs.303]
        // RW-15f item 6: the body is create_with_sink (shared with create_for_swarm)
        return Self::create_with_sink(torrent, peer_info, io, peer_id, PeerSink::Raw(callback, callback_data));
//| }
    }
    /// RW-15f item 6: `create` for a peer of `swarm` (a copy of the swarm's allocation root): its events go to
    /// `tr_swarm::peer_callback_bt` with that swarm (PeerSink::Swarm).
    pub fn create_for_swarm(torrent: &tr_torrent, peer_info: PeerInfoPtr, io: shim::SharedPtr<tr_peerIo>, peer_id: tr_peer_id_t, swarm: std::ptr::NonNull<crate::peer_mgr::tr_swarm>) -> shim::SharedPtr<dyn tr_peerMsgs__virtual> {
        Self::create_with_sink(torrent, peer_info, io, peer_id, PeerSink::Swarm(swarm))
    }
    /// RW-15f item 6: the body of `create` (moved here, for either sink), plus the tr_peerMsgsImpl ctor body (UNS-09b).
    fn create_with_sink(torrent: &tr_torrent, peer_info: PeerInfoPtr, io: shim::SharedPtr<tr_peerIo>, peer_id: tr_peer_id_t, sink: PeerSink) -> shim::SharedPtr<dyn tr_peerMsgs__virtual> {
        // weak_this is set while the object is built (`Arc::new_cyclic`, as peer_io.rs create; UNS-09b)
        let ret: shim::SharedPtr<dyn tr_peerMsgs__virtual> = shim::SharedPtr::from_box_cyclic(|weak_this| {
            let msgs = tr_peerMsgsImpl::new(torrent, peer_info, io, peer_id, sink, weak_this.clone());
            Box::new(msgs) as Box<dyn tr_peerMsgs__virtual>
        });
        // The raw pointer is derived from ret only after the object is at its final heap location (D-088, R4d-3 3).
        let this_ptr: *mut tr_peerMsgsImpl = ret.get_unsized() as *mut tr_peerMsgsImpl;
        // SAFETY: this_ptr is ret's pointee at its final heap address, kept alive by ret; nothing else references the object yet
        unsafe {
        // C++: if (io_->supports_ltep())
            if (*(*this_ptr).io_.get()).supports_ltep() {
        // C++: {
        // C++: send_ltep_handshake();
                (*this_ptr).send_ltep_handshake();
        // C++: }
            }

        // C++: protocol_send_bitfield();
            (*this_ptr).protocol_send_bitfield();

        // C++: if (session->allowsDHT() && io_->supports_dht())
            if (*(*this_ptr).base.base.session).allowsDHT() && (*(*this_ptr).io_.get()).supports_dht() {
        // C++: {
        // C++: protocol_send_dht_port(session->udpPort());
                (*this_ptr).protocol_send_dht_port((*(*this_ptr).base.base.session).udpPort());
        // C++: }
            }

        // C++: io_->set_callbacks(can_read, did_write, got_error, this);
            (*(*this_ptr).io_.get()).set_callbacks(Some(tr_peerMsgsImpl::can_read), Some(tr_peerMsgsImpl::did_write), Some(tr_peerMsgsImpl::got_error), this_ptr as *mut c_void);
        // C++: update_desired_request_count();
            (*this_ptr).update_desired_request_count();

        // C++: update_active();
            (*this_ptr).update_active();
        // C++: }
        }
        return ret;
    }
}
