use crate::*;
//@ upstream: libtransmission/peer-common.h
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
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint8_t, uint32_t, uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
use std::ffi::c_void;
//|
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/history.h"
use crate::history::*;
//| #include "libtransmission/net.h" // tr_port
use crate::net::*;
//|
//| /**
//|  * @addtogroup peers Peers
//|  * @{
//|  */
//|
//| class tr_swarm;
// [no-equivalent: forward declaration]
use crate::peer_mgr::tr_swarm;
// [deviation: peer_common.001]
use crate::session::tr_session;
//| struct tr_bandwidth;
// [no-equivalent: forward declaration]
use crate::bandwidth::tr_bandwidth;
//| struct tr_peer;
// [no-equivalent: forward declaration]
//|
//| // --- Peer Publish / Subscribe
//|
//| class tr_peer_event
//| {
//|     [[nodiscard]] constexpr static auto BlockEvent(tr_block_info const& block_info, tr_block_index_t block) noexcept
//|     {
impl tr_peer_event {
    fn BlockEvent(block_info: &tr_block_info, block: tr_block_index_t) -> tr_peer_event {
//|         auto const loc = block_info.block_loc(block);
        let loc = block_info.block_loc(block);
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.pieceIndex = loc.piece;
        event.pieceIndex = loc.piece;
//|         event.offset = loc.piece_offset;
        event.offset = loc.piece_offset;
//|         event.length = block_info.block_size(block);
        event.length = block_info.block_size(block);
//|         return event;
        return event;
//|     }
    }
}
//|
//| public:
// [no-equivalent: access specifier]
//|     enum class Type : uint8_t
//|     {
//|         // Unless otherwise specified, all events are for BT peers only
//|         ClientGotBlock, // applies to webseed too
impl tr_peer_event__Type {
    pub const ClientGotBlock: tr_peer_event__Type = tr_peer_event__Type(0);
}
//|         ClientGotChoke,
impl tr_peer_event__Type {
    pub const ClientGotChoke: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotBlock.0 + 1);
}
//|         ClientGotPieceData, // applies to webseed too
impl tr_peer_event__Type {
    pub const ClientGotPieceData: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotChoke.0 + 1);
}
//|         ClientGotAllowedFast,
impl tr_peer_event__Type {
    pub const ClientGotAllowedFast: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotPieceData.0 + 1);
}
//|         ClientGotSuggest,
impl tr_peer_event__Type {
    pub const ClientGotSuggest: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotAllowedFast.0 + 1);
}
//|         ClientGotPort,
impl tr_peer_event__Type {
    pub const ClientGotPort: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotSuggest.0 + 1);
}
//|         ClientGotRej, // applies to webseed too
impl tr_peer_event__Type {
    pub const ClientGotRej: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotPort.0 + 1);
}
//|         ClientGotBitfield,
impl tr_peer_event__Type {
    pub const ClientGotBitfield: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotRej.0 + 1);
}
//|         ClientGotHave,
impl tr_peer_event__Type {
    pub const ClientGotHave: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotBitfield.0 + 1);
}
//|         ClientGotHaveAll,
impl tr_peer_event__Type {
    pub const ClientGotHaveAll: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotHave.0 + 1);
}
//|         ClientGotHaveNone,
impl tr_peer_event__Type {
    pub const ClientGotHaveNone: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotHaveAll.0 + 1);
}
//|         ClientSentCancel,
impl tr_peer_event__Type {
    pub const ClientSentCancel: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientGotHaveNone.0 + 1);
}
//|         ClientSentPieceData,
impl tr_peer_event__Type {
    pub const ClientSentPieceData: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientSentCancel.0 + 1);
}
//|         ClientSentRequest,
impl tr_peer_event__Type {
    pub const ClientSentRequest: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientSentPieceData.0 + 1);
}
//|         Error // generic
impl tr_peer_event__Type {
    pub const Error: tr_peer_event__Type = tr_peer_event__Type(tr_peer_event__Type::ClientSentRequest.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_peer_event__Type(pub u8);
//|
//|     Type type = Type::Error;
// [no-equivalent: field; see struct tr_peer_event below]
//|
//|     tr_bitfield* bitfield = nullptr; // for GotBitfield
// [no-equivalent: field; see struct tr_peer_event below]
//|     uint32_t pieceIndex = 0; // for GotBlock, GotHave, Cancel, Allowed, Suggest
// [no-equivalent: field; see struct tr_peer_event below]
//|     uint32_t offset = 0; // for GotBlock
// [no-equivalent: field; see struct tr_peer_event below]
//|     uint32_t length = 0; // for GotBlock, GotPieceData
// [no-equivalent: field; see struct tr_peer_event below]
//|     int err = 0; // errno for GotError
// [no-equivalent: field; see struct tr_peer_event below]
//|     tr_port port; // for GotPort
// [no-equivalent: field; see struct tr_peer_event below]
//|
//|     [[nodiscard]] constexpr static auto GotBlock(tr_block_info const& block_info, tr_block_index_t block) noexcept
//|     {
impl tr_peer_event {
    pub fn GotBlock(block_info: &tr_block_info, block: tr_block_index_t) -> tr_peer_event {
//|         auto event = BlockEvent(block_info, block);
        let mut event = tr_peer_event::BlockEvent(block_info, block);
//|         event.type = Type::ClientGotBlock;
        event.r#type = tr_peer_event__Type::ClientGotBlock;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotAllowedFast(tr_piece_index_t piece) noexcept
//|     {
impl tr_peer_event {
    pub fn GotAllowedFast(piece: tr_piece_index_t) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotAllowedFast;
        event.r#type = tr_peer_event__Type::ClientGotAllowedFast;
//|         event.pieceIndex = piece;
        event.pieceIndex = piece;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotBitfield(tr_bitfield* bitfield) noexcept
//|     {
impl tr_peer_event {
    pub fn GotBitfield(bitfield: *mut tr_bitfield) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotBitfield;
        event.r#type = tr_peer_event__Type::ClientGotBitfield;
//|         event.bitfield = bitfield;
        event.bitfield = bitfield;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotChoke() noexcept
//|     {
impl tr_peer_event {
    pub fn GotChoke() -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotChoke;
        event.r#type = tr_peer_event__Type::ClientGotChoke;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotError(int err) noexcept
//|     {
impl tr_peer_event {
    pub fn GotError(err: i32) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::Error;
        event.r#type = tr_peer_event__Type::Error;
//|         event.err = err;
        event.err = err;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotHave(tr_piece_index_t piece) noexcept
//|     {
impl tr_peer_event {
    pub fn GotHave(piece: tr_piece_index_t) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotHave;
        event.r#type = tr_peer_event__Type::ClientGotHave;
//|         event.pieceIndex = piece;
        event.pieceIndex = piece;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotHaveAll() noexcept
//|     {
impl tr_peer_event {
    pub fn GotHaveAll() -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotHaveAll;
        event.r#type = tr_peer_event__Type::ClientGotHaveAll;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotHaveNone() noexcept
//|     {
impl tr_peer_event {
    pub fn GotHaveNone() -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotHaveNone;
        event.r#type = tr_peer_event__Type::ClientGotHaveNone;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotPieceData(uint32_t length) noexcept
//|     {
impl tr_peer_event {
    pub fn GotPieceData(length: u32) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotPieceData;
        event.r#type = tr_peer_event__Type::ClientGotPieceData;
//|         event.length = length;
        event.length = length;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotPort(tr_port port) noexcept
//|     {
impl tr_peer_event {
    pub fn GotPort(port: tr_port) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotPort;
        event.r#type = tr_peer_event__Type::ClientGotPort;
//|         event.port = port;
        event.port = port;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotRejected(tr_block_info const& block_info, tr_block_index_t block) noexcept
//|     {
impl tr_peer_event {
    pub fn GotRejected(block_info: &tr_block_info, block: tr_block_index_t) -> tr_peer_event {
//|         auto event = BlockEvent(block_info, block);
        let mut event = tr_peer_event::BlockEvent(block_info, block);
//|         event.type = Type::ClientGotRej;
        event.r#type = tr_peer_event__Type::ClientGotRej;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto GotSuggest(tr_piece_index_t piece) noexcept
//|     {
impl tr_peer_event {
    pub fn GotSuggest(piece: tr_piece_index_t) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientGotSuggest;
        event.r#type = tr_peer_event__Type::ClientGotSuggest;
//|         event.pieceIndex = piece;
        event.pieceIndex = piece;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto SentCancel(tr_block_info const& block_info, tr_block_index_t block) noexcept
//|     {
impl tr_peer_event {
    pub fn SentCancel(block_info: &tr_block_info, block: tr_block_index_t) -> tr_peer_event {
//|         auto event = BlockEvent(block_info, block);
        let mut event = tr_peer_event::BlockEvent(block_info, block);
//|         event.type = Type::ClientSentCancel;
        event.r#type = tr_peer_event__Type::ClientSentCancel;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto SentPieceData(uint32_t length) noexcept
//|     {
impl tr_peer_event {
    pub fn SentPieceData(length: u32) -> tr_peer_event {
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientSentPieceData;
        event.r#type = tr_peer_event__Type::ClientSentPieceData;
//|         event.length = length;
        event.length = length;
//|         return event;
        return event;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr static auto SentRequest(tr_block_info const& block_info, tr_block_span_t block_span) noexcept
//|     {
impl tr_peer_event {
    pub fn SentRequest(block_info: &tr_block_info, block_span: tr_block_span_t) -> tr_peer_event {
//|         auto const loc_begin = block_info.block_loc(block_span.begin);
        let loc_begin = block_info.block_loc(block_span.begin);
//|         auto const loc_end = block_info.block_loc(block_span.end);
        let loc_end = block_info.block_loc(block_span.end);
//|         auto event = tr_peer_event{};
        let mut event = tr_peer_event::new();
//|         event.type = Type::ClientSentRequest;
        event.r#type = tr_peer_event__Type::ClientSentRequest;
//|         event.pieceIndex = loc_begin.piece;
        event.pieceIndex = loc_begin.piece;
//|         event.offset = loc_begin.piece_offset;
        event.offset = loc_begin.piece_offset;
//|         event.length = loc_end.byte - loc_begin.byte;
        event.length = loc_end.byte.wrapping_sub(loc_begin.byte) as u32;
//|         return event;
        return event;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_peer_event {
    pub r#type: tr_peer_event__Type,
    pub bitfield: *mut tr_bitfield,
    pub pieceIndex: u32,
    pub offset: u32,
    pub length: u32,
    pub err: i32,
    pub port: tr_port,
}
impl tr_peer_event {
    pub fn new() -> Self {
        Self {
            r#type: tr_peer_event__Type::Error,
            bitfield: std::ptr::null_mut(),
            pieceIndex: 0,
            offset: 0,
            length: 0,
            err: 0,
            port: tr_port::default(),
        }
    }
}
impl Default for tr_peer_event {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| using tr_peer_callback_generic = void (*)(tr_peer* peer, tr_peer_event const& event, void* client_data);
// SAFETY: an `unsafe fn` pointer type: the callee (peer_callback_bt, peer_callback_webseed) needs the live peer and swarm that the caller holds
pub type tr_peer_callback_generic = Option<unsafe fn(*mut (dyn tr_peer__virtual + 'static), &tr_peer_event, *mut c_void)>;
//|
//| /**
//|  * State information about a connected peer.
//|  *
//|  * @see tr_peer_info
//|  * @see tr_peerMsgs
//|  */
//| struct tr_peer
//| {
//|     using Speed = libtransmission::Values::Speed;
pub type tr_peer__Speed = crate::values::Speed;
//|
//|     explicit tr_peer(tr_torrent const& tor);
// [no-equivalent: member; definition in peer-mgr.cc]
//|     virtual ~tr_peer() = default;
// [no-equivalent: destructor is implicit]
//|
//|     [[nodiscard]] virtual Speed get_piece_speed(uint64_t now, tr_direction direction) const = 0;
// [no-equivalent: pure virtual; implemented in tr_peerMsgs]
//|
//|     [[nodiscard]] bool has_piece(tr_piece_index_t piece) const noexcept
//|     {
impl dyn tr_peer__virtual {
    pub fn has_piece(&self, piece: tr_piece_index_t) -> bool {
//|         return has().test(piece);
        // [deviation: peer_common.001]
        return self.has().test(piece as usize);
//|     }
    }
}
//|
//|     [[nodiscard]] float percent_done() const noexcept
//|     {
impl dyn tr_peer__virtual {
    pub fn percent_done(&self) -> f32 {
//|         return has().percent();
        return self.has().percent();
//|     }
    }
}
//|
//|     [[nodiscard]] bool is_seed() const noexcept
//|     {
impl dyn tr_peer__virtual {
    pub fn is_seed(&self) -> bool {
//|         return has().has_all();
        return self.has().has_all();
//|     }
    }
}
//|
//|     [[nodiscard]] virtual std::string display_name() const = 0;
// [no-equivalent: pure virtual; implemented in tr_peerMsgs]
//|
//|     [[nodiscard]] virtual tr_bitfield const& has() const noexcept = 0;
// [no-equivalent: pure virtual; implemented in tr_peerMsgs]
//|
//|     // requests that have been made but haven't been fulfilled yet
//|     [[nodiscard]] virtual size_t active_req_count(tr_direction) const noexcept = 0;
// [no-equivalent: pure virtual; implemented in tr_peerMsgs]
//|
//|     virtual void request_blocks(tr_block_span_t const* block_spans, size_t n_spans) = 0;
// [no-equivalent: pure virtual; implemented in tr_peerMsgs]
//|
//|     virtual void maybe_cancel_block_request(tr_block_index_t /*block*/)
// [no-equivalent: trait member; body in trait tr_peer__virtual at class end]
//|     {
//|     }
//|
//|     virtual void ban() = 0;
// [no-equivalent: pure virtual; implemented in tr_peerMsgs]
//|
//|     tr_session* const session;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     tr_swarm* const swarm;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     tr_recentHistory<uint16_t> blocks_sent_to_peer;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     tr_recentHistory<uint16_t> cancels_sent_to_client;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     tr_bitfield active_requests;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     /// The following fields are only to be used in peer-mgr.cc.
//|     /// TODO(ckerr): refactor them out of `tr_peer`
//|
//|     // whether or not this peer sent us any given block
//|     tr_bitfield blame;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     // how many bad pieces this piece has contributed to
//|     uint8_t strikes = 0;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     // how many blocks this peer has sent us
//|     tr_recentHistory<uint16_t> blocks_sent_to_client;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     // how many requests we made to this peer and then canceled
//|     tr_recentHistory<uint16_t> cancels_sent_to_peer;
// [no-equivalent: field; see struct tr_peer below]
//|
//|     tr_recentHistory<size_t> bytes_sent_to_client;
// [no-equivalent: field; see struct tr_peer below]
//|     tr_recentHistory<size_t> bytes_sent_to_peer;
// [no-equivalent: field; see struct tr_peer below]
//| };
#[repr(C)]
pub struct tr_peer {
    // INVARIANT: the session and swarm that own this peer; the swarm closes its peers before it is freed.
    pub session: *mut tr_session,
    pub swarm: *mut tr_swarm,
    pub blocks_sent_to_peer: tr_recentHistory<u16>,
    pub cancels_sent_to_client: tr_recentHistory<u16>,
    pub active_requests: tr_bitfield,
    pub blame: tr_bitfield,
    pub strikes: u8,
    pub blocks_sent_to_client: tr_recentHistory<u16>,
    pub cancels_sent_to_peer: tr_recentHistory<u16>,
    pub bytes_sent_to_client: tr_recentHistory<usize>,
    pub bytes_sent_to_peer: tr_recentHistory<usize>,
}
pub trait tr_peer__virtual {
    fn base(&self) -> &tr_peer;
    fn base_mut(&mut self) -> &mut tr_peer;
    fn get_piece_speed(&self, now: u64, direction: tr_direction) -> tr_peer__Speed;
    fn display_name(&self) -> Vec<u8>;
    fn has(&self) -> &tr_bitfield;
    fn active_req_count(&self, _: tr_direction) -> usize;
    fn request_blocks(&mut self, block_spans: &[tr_block_span_t]);
    fn maybe_cancel_block_request(&mut self, _block: tr_block_index_t) {}
    fn ban(&mut self);
}
//|
//| // ---
//|
//| struct tr_swarm_stats
//| {
//|     std::array<uint16_t, 2> active_peer_count;
// [no-equivalent: field; see struct tr_swarm_stats below]
//|     uint16_t active_webseed_count;
// [no-equivalent: field; see struct tr_swarm_stats below]
//|     // connected peers
//|     uint16_t peer_count;
// [no-equivalent: field; see struct tr_swarm_stats below]
//|     // connected peers by peer source
//|     std::array<uint16_t, TR_PEER_FROM_N_TYPES> peer_from_count;
// [no-equivalent: field; see struct tr_swarm_stats below]
//|     // known peers by peer source
//|     std::array<uint16_t, TR_PEER_FROM_N_TYPES> known_peer_from_count;
// [no-equivalent: field; see struct tr_swarm_stats below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_swarm_stats {
    pub active_peer_count: [u16; 2],
    pub active_webseed_count: u16,
    pub peer_count: u16,
    pub peer_from_count: [u16; TR_PEER_FROM_N_TYPES.0 as usize],
    pub known_peer_from_count: [u16; TR_PEER_FROM_N_TYPES.0 as usize],
}
impl tr_swarm_stats {
    pub fn new() -> Self {
        Self {
            active_peer_count: [0; 2],
            active_webseed_count: 0,
            peer_count: 0,
            peer_from_count: [0; TR_PEER_FROM_N_TYPES.0 as usize],
            known_peer_from_count: [0; TR_PEER_FROM_N_TYPES.0 as usize],
        }
    }
}
impl Default for tr_swarm_stats {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| tr_swarm_stats tr_swarmGetStats(tr_swarm const* swarm);
// [no-equivalent: free function; definition in peer-mgr.cc]
//|
//| // ---
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #undef EMSGSIZE
//| #define EMSGSIZE WSAEMSGSIZE
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @} */
