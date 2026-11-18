use crate::*;
//@ upstream: libtransmission/peer-mgr.h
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
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint8_t, uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h" // tr_block_span_t (ptr only)
use crate::transmission::*;
//|
//| #include "libtransmission/blocklist.h"
use crate::blocklist::*;
//| #include "libtransmission/handshake.h"
use crate::handshake::*;
//| #include "libtransmission/net.h" /* tr_address */
use crate::net::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h" /* tr_compare_3way */
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//|
//| /**
//|  * @addtogroup peers Peers
//|  * @{
//|  */
//|
//| class tr_peer_socket;
// [no-equivalent: forward declaration]
//| struct tr_peer;
// [no-equivalent: forward declaration]
//| struct tr_peerMgr;
// [no-equivalent: forward declaration]
//| struct tr_peer_stat;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//|
//| /* added_f's bitwise-or'ed flags */
//| enum : uint8_t
//| {
//|     /* true if the peer supports encryption */
//|     ADDED_F_ENCRYPTION_FLAG = 1,
pub const ADDED_F_ENCRYPTION_FLAG: u8 = 1;
//|     /* true if the peer is a seed or partial seed */
//|     ADDED_F_UPLOAD_ONLY_FLAG = 2,
pub const ADDED_F_UPLOAD_ONLY_FLAG: u8 = 2;
//|     /* true if the peer supports µTP */
//|     ADDED_F_UTP_FLAGS = 4,
pub const ADDED_F_UTP_FLAGS: u8 = 4;
//|     /* true if the peer has holepunch support */
//|     ADDED_F_HOLEPUNCH = 8,
pub const ADDED_F_HOLEPUNCH: u8 = 8;
//|     /* true if the peer telling us about this peer
//|      * initiated the connection (implying that it is connectible) */
//|     ADDED_F_CONNECTABLE = 16
pub const ADDED_F_CONNECTABLE: u8 = 16;
//| };
//|
//| /**
//|  * Peer information that should be retained even when not connected,
//|  * e.g. to help us decide which peers to connect to.
//|  */
//| class tr_peer_info
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_peer_info(
//|         tr_socket_address socket_address,
//|         uint8_t pex_flags,
//|         tr_peer_from from,
//|         tr_address client_external_address,
//|         std::function<tr_port()> get_client_advertised_port)
//|         : listen_socket_address_{ socket_address }
//|         , client_external_address_{ std::move(client_external_address) }
//|         , from_first_{ from }
//|         , from_best_{ from }
//|         , get_client_advertised_port_{ std::move(get_client_advertised_port) }
//|     {
impl tr_peer_info {
    pub fn new(socket_address: tr_socket_address, pex_flags: u8, from: tr_peer_from, client_external_address: tr_address, get_client_advertised_port: Box<dyn FnMut() -> tr_port>) -> Self {
        let mut this = Self {
            listen_socket_address_: socket_address.clone(),
            client_external_address_: client_external_address,
            connection_attempted_at_: 0,
            connection_changed_at_: 0,
            piece_data_at_: 0,
            blocklisted_: std::cell::Cell::new(None),
            is_connectable_: None,
            is_utp_supported_: None,
            is_encryption_preferred_: None,
            is_holepunch_supported_: None,
            from_first_: from,
            from_best_: from,
            num_consecutive_fruitless_: 0,
            pex_flags_: 0,
            canonical_priority_: 0,
            is_banned_: false,
            is_connected_: false,
            is_seed_: false,
            is_upload_only_: false,
            outgoing_handshake_: None,
            get_client_advertised_port_: get_client_advertised_port,
        };
//|         TR_ASSERT(!std::empty(socket_address.port()));
        TR_ASSERT!(!socket_address.port().empty());
//|         ++n_known_connectable;
        N_KNOWN_CONNECTABLE.fetch_add(1, Ordering::Relaxed);
//|         set_pex_flags(pex_flags);
        this.set_pex_flags(pex_flags);
//|         update_canonical_priority();
        this.update_canonical_priority();
//|     }
        this
    } }
//|
//|     tr_peer_info(tr_address address, uint8_t pex_flags, tr_peer_from from, std::function<tr_port()> get_client_advertised_port)
//|         : listen_socket_address_{ address, tr_port{} }
//|         , from_first_{ from }
//|         , from_best_{ from }
//|         , get_client_advertised_port_{ std::move(get_client_advertised_port) }
//|     {
impl tr_peer_info {
    pub fn new__2(address: tr_address, pex_flags: u8, from: tr_peer_from, get_client_advertised_port: Box<dyn FnMut() -> tr_port>) -> Self {
        let mut this = Self {
            listen_socket_address_: tr_socket_address::new__2(&address, tr_port::new()),
            client_external_address_: tr_address::new(),
            connection_attempted_at_: 0,
            connection_changed_at_: 0,
            piece_data_at_: 0,
            blocklisted_: std::cell::Cell::new(None),
            is_connectable_: None,
            is_utp_supported_: None,
            is_encryption_preferred_: None,
            is_holepunch_supported_: None,
            from_first_: from,
            from_best_: from,
            num_consecutive_fruitless_: 0,
            pex_flags_: 0,
            canonical_priority_: 0,
            is_banned_: false,
            is_connected_: false,
            is_seed_: false,
            is_upload_only_: false,
            outgoing_handshake_: None,
            get_client_advertised_port_: get_client_advertised_port,
        };
//|         set_pex_flags(pex_flags);
        this.set_pex_flags(pex_flags);
//|     }
        this
    } }
//|
//|     tr_peer_info(tr_peer_info&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peer_info(tr_peer_info const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peer_info& operator=(tr_peer_info&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peer_info& operator=(tr_peer_info const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_peer_info()
//|     {
// [gap: drop order]
impl Drop for tr_peer_info {
    fn drop(&mut self) {
//|         if (!std::empty(listen_socket_address_.port()))
//|         {
        if !self.listen_socket_address_.port().empty() {
//|             [[maybe_unused]] auto const n_prev = n_known_connectable--;
            let n_prev = N_KNOWN_CONNECTABLE.fetch_sub(1, Ordering::Relaxed);
//|             TR_ASSERT(n_prev > 0U);
            TR_ASSERT!(n_prev > 0);
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] static auto known_connectable_count() noexcept
//|     {
impl tr_peer_info {
    pub fn known_connectable_count() -> usize {
//|         return n_known_connectable;
        return N_KNOWN_CONNECTABLE.load(Ordering::Relaxed);
//|     }
    } }
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto const& listen_socket_address() const noexcept
//|     {
impl tr_peer_info {
    pub fn listen_socket_address(&self) -> &tr_socket_address {
//|         return listen_socket_address_;
        return &self.listen_socket_address_;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto const& listen_address() const noexcept
//|     {
impl tr_peer_info {
    pub fn listen_address(&self) -> &tr_address {
//|         return listen_socket_address_.address();
        return self.listen_socket_address_.address();
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto listen_port() const noexcept
//|     {
impl tr_peer_info {
    pub fn listen_port(&self) -> tr_port {
//|         return listen_socket_address_.port();
        return self.listen_socket_address_.port();
//|     }
    } }
//|
//|     void set_listen_port(tr_port port_in) noexcept
//|     {
impl tr_peer_info {
    pub fn set_listen_port(&mut self, port_in: tr_port) {
//|         if (auto& port = listen_socket_address_.port_; !std::empty(port_in) && port_in != port)
//|         {
        if !port_in.empty() && port_in != self.listen_socket_address_.port_ {
//|             if (std::empty(port))
//|             {
            if self.listen_socket_address_.port_.empty() {
//|                 // increment known connectable peers if we did not know the listening port of this peer before
//|                 ++n_known_connectable;
                N_KNOWN_CONNECTABLE.fetch_add(1, Ordering::Relaxed);
//|             }
            }
//|             port = port_in;
            self.listen_socket_address_.port_ = port_in;
//|             update_canonical_priority();
            self.update_canonical_priority();
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] auto display_name() const
//|     {
impl tr_peer_info {
    pub fn display_name(&self) -> Vec<u8> {
//|         return listen_socket_address_.display_name();
        return self.listen_socket_address_.display_name__2();
//|     }
    } }
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto from_first() const noexcept
//|     {
impl tr_peer_info {
    pub fn from_first(&self) -> tr_peer_from {
//|         return from_first_;
        return self.from_first_;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto from_best() const noexcept
//|     {
impl tr_peer_info {
    pub fn from_best(&self) -> tr_peer_from {
//|         return from_best_;
        return self.from_best_;
//|     }
    } }
//|
//|     constexpr void found_at(tr_peer_from from) noexcept
//|     {
impl tr_peer_info {
    pub fn found_at(&mut self, from: tr_peer_from) {
//|         from_best_ = std::min(from_best_, from);
        self.from_best_ = std::cmp::min(self.from_best_, from);
//|     }
    } }
//|
//|     // ---
//|
//|     constexpr void set_seed(bool seed = true) noexcept
//|     {
impl tr_peer_info {
    pub fn set_seed(&mut self, seed: bool) {
//|         is_seed_ = seed;
        self.is_seed_ = seed;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto is_seed() const noexcept
//|     {
impl tr_peer_info {
    pub fn is_seed(&self) -> bool {
//|         return is_seed_;
        return self.is_seed_;
//|     }
    } }
//|
//|     constexpr void set_upload_only(bool value = true) noexcept
//|     {
impl tr_peer_info {
    pub fn set_upload_only(&mut self, value: bool) {
//|         is_upload_only_ = value;
        self.is_upload_only_ = value;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto is_upload_only() const noexcept
//|     {
impl tr_peer_info {
    pub fn is_upload_only(&self) -> bool {
//|         return is_upload_only_ || is_seed();
        return self.is_upload_only_ || self.is_seed();
//|     }
    } }
//|
//|     // ---
//|
//|     void set_connectable(bool value = true) noexcept
//|     {
impl tr_peer_info {
    pub fn set_connectable(&mut self, value: bool) {
//|         is_connectable_ = value;
        self.is_connectable_ = Some(value);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto const& is_connectable() const noexcept
//|     {
impl tr_peer_info {
    pub fn is_connectable(&self) -> &Option<bool> {
//|         return is_connectable_;
        return &self.is_connectable_;
//|     }
    } }
//|
//|     // ---
//|
//|     void set_utp_supported(bool value = true) noexcept
//|     {
impl tr_peer_info {
    pub fn set_utp_supported(&mut self, value: bool) {
//|         is_utp_supported_ = value;
        self.is_utp_supported_ = Some(value);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto supports_utp() const noexcept
//|     {
impl tr_peer_info {
    pub fn supports_utp(&self) -> Option<bool> {
//|         return is_utp_supported_;
        return self.is_utp_supported_;
//|     }
    } }
//|
//|     // ---
//|
//|     void set_encryption_preferred(bool value = true) noexcept
//|     {
impl tr_peer_info {
    pub fn set_encryption_preferred(&mut self, value: bool) {
//|         is_encryption_preferred_ = value;
        self.is_encryption_preferred_ = Some(value);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto const& prefers_encryption() const noexcept
//|     {
impl tr_peer_info {
    pub fn prefers_encryption(&self) -> &Option<bool> {
//|         return is_encryption_preferred_;
        return &self.is_encryption_preferred_;
//|     }
    } }
//|
//|     // ---
//|
//|     void set_holepunch_supported(bool value = true) noexcept
//|     {
impl tr_peer_info {
    pub fn set_holepunch_supported(&mut self, value: bool) {
//|         is_holepunch_supported_ = value;
        self.is_holepunch_supported_ = Some(value);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto const& supports_holepunch() const noexcept
//|     {
impl tr_peer_info {
    pub fn supports_holepunch(&self) -> &Option<bool> {
//|         return is_holepunch_supported_;
        return &self.is_holepunch_supported_;
//|     }
    } }
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto compare_by_fruitless_count(tr_peer_info const& that) const noexcept
//|     {
impl tr_peer_info {
    pub fn compare_by_fruitless_count(&self, that: &tr_peer_info) -> i32 {
//|         return tr_compare_3way(num_consecutive_fruitless_, that.num_consecutive_fruitless_);
        return tr_compare_3way(&self.num_consecutive_fruitless_, &that.num_consecutive_fruitless_);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto compare_by_piece_data_time(tr_peer_info const& that) const noexcept
//|     {
impl tr_peer_info {
    pub fn compare_by_piece_data_time(&self, that: &tr_peer_info) -> i32 {
//|         return tr_compare_3way(piece_data_at_, that.piece_data_at_);
        return tr_compare_3way(&self.piece_data_at_, &that.piece_data_at_);
//|     }
    } }
//|
//|     // ---
//|
//|     constexpr auto set_connected(time_t now, bool is_connected = true, bool is_disconnecting = false) noexcept
//|     {
impl tr_peer_info {
    pub fn set_connected(&mut self, now: i64, is_connected: bool, is_disconnecting: bool) {
//|         if (is_connected_ == is_connected)
//|         {
        if self.is_connected_ == is_connected {
//|             return;
            return;
//|         }
        }
//|
//|         connection_changed_at_ = now;
        self.connection_changed_at_ = now;
//|
//|         is_connected_ = is_connected;
        self.is_connected_ = is_connected;
//|
//|         if (is_connected_)
//|         {
        if self.is_connected_ {
//|             piece_data_at_ = {};
            self.piece_data_at_ = 0;
//|         }
//|         else if (has_transferred_piece_data())
//|         {
        } else if self.has_transferred_piece_data() {
//|             num_consecutive_fruitless_ = {};
            self.num_consecutive_fruitless_ = 0;
//|         }
//|         else if (is_disconnecting)
//|         {
        } else if is_disconnecting {
//|             on_fruitless_connection();
            self.on_fruitless_connection();
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto is_connected() const noexcept
//|     {
impl tr_peer_info {
    pub fn is_connected(&self) -> bool {
//|         return is_connected_;
        return self.is_connected_;
//|     }
    } }
//|
//|     [[nodiscard]] auto has_handshake() const noexcept
//|     {
impl tr_peer_info {
    pub fn has_handshake(&self) -> bool {
//|         return static_cast<bool>(outgoing_handshake_);
        return self.outgoing_handshake_.is_some();
//|     }
    } }
//|
//|     template<typename... Args>
//|     void start_handshake(Args&&... args)
//|     {
macro_rules! start_handshake {
    ($this:expr $(, $args:expr)* $(,)?) => {{
//|         TR_ASSERT(!outgoing_handshake_);
        TR_ASSERT!($this.outgoing_handshake_.is_none());
//|         if (!outgoing_handshake_)
//|         {
        if $this.outgoing_handshake_.is_none() {
//|             outgoing_handshake_ = std::make_unique<tr_handshake>(std::forward<Args>(args)...);
            $this.outgoing_handshake_ = Some(tr_handshake::new($($args),*));
//|         }
        }
//|     }
    }};
}
//|
//|     void destroy_handshake() noexcept
//|     {
impl tr_peer_info {
    pub fn destroy_handshake(&mut self) {
//|         outgoing_handshake_.reset();
        self.outgoing_handshake_ = None;
//|     }
    } }
//|
//|     [[nodiscard]] auto is_in_use() const noexcept
//|     {
impl tr_peer_info {
    pub fn is_in_use(&self) -> bool {
//|         return is_connected() || has_handshake();
        return self.is_connected() || self.has_handshake();
//|     }
    } }
//|
//|     // ---
//|
//|     [[nodiscard]] bool is_blocklisted(libtransmission::Blocklists const& blocklist) const
//|     {
impl tr_peer_info {
    pub fn is_blocklisted(&self, blocklist: &Blocklists) -> bool {
//|         if (!blocklisted_.has_value())
//|         {
        if self.blocklisted_.get().is_none() {
//|             blocklisted_ = blocklist.contains(listen_address());
            self.blocklisted_.set(Some(blocklist.contains(self.listen_address())));
//|         }
        }
//|
//|         return *blocklisted_;
        return self.blocklisted_.get().unwrap();
//|     }
    } }
//|
//|     void set_blocklisted_dirty()
//|     {
impl tr_peer_info {
    pub fn set_blocklisted_dirty(&mut self) {
//|         blocklisted_.reset();
        self.blocklisted_.set(None);
//|     }
    } }
//|
//|     // ---
//|
//|     constexpr void ban() noexcept
//|     {
impl tr_peer_info {
    pub fn ban(&mut self) {
//|         is_banned_ = true;
        self.is_banned_ = true;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto is_banned() const noexcept
//|     {
impl tr_peer_info {
    pub fn is_banned(&self) -> bool {
//|         return is_banned_;
        return self.is_banned_;
//|     }
    } }
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto connection_attempt_time() const noexcept
//|     {
impl tr_peer_info {
    pub fn connection_attempt_time(&self) -> i64 {
//|         return connection_attempted_at_;
        return self.connection_attempted_at_;
//|     }
    } }
//|
//|     constexpr void set_connection_attempt_time(time_t value) noexcept
//|     {
impl tr_peer_info {
    pub fn set_connection_attempt_time(&mut self, value: i64) {
//|         connection_attempted_at_ = value;
        self.connection_attempted_at_ = value;
//|     }
    } }
//|
//|     constexpr void set_latest_piece_data_time(time_t value) noexcept
//|     {
impl tr_peer_info {
    pub fn set_latest_piece_data_time(&mut self, value: i64) {
//|         piece_data_at_ = value;
        self.piece_data_at_ = value;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr bool has_transferred_piece_data() const noexcept
//|     {
impl tr_peer_info {
    pub fn has_transferred_piece_data(&self) -> bool {
//|         return piece_data_at_ != time_t{};
        return self.piece_data_at_ != 0;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto reconnect_interval_has_passed(time_t const now) const noexcept
//|     {
impl tr_peer_info {
    pub fn reconnect_interval_has_passed(&self, now: i64) -> bool {
//|         auto const interval = now - std::max(connection_attempted_at_, connection_changed_at_);
        let interval = now - std::cmp::max(self.connection_attempted_at_, self.connection_changed_at_);
//|         return interval >= get_reconnect_interval_secs(now);
        return interval >= self.get_reconnect_interval_secs(now);
//|     }
    } }
//|
//|     [[nodiscard]] constexpr std::optional<time_t> idle_secs(time_t now) const noexcept
//|     {
impl tr_peer_info {
    pub fn idle_secs(&self, now: i64) -> Option<i64> {
//|         if (!is_connected_)
//|         {
        if !self.is_connected_ {
//|             return {};
            return None;
//|         }
        }
//|
//|         return now - std::max(piece_data_at_, connection_changed_at_);
        return Some(now - std::cmp::max(self.piece_data_at_, self.connection_changed_at_));
//|     }
    } }
//|
//|     [[nodiscard]] auto is_inactive(time_t const now) const noexcept
//|     {
impl tr_peer_info {
    pub fn is_inactive(&self, now: i64) -> bool {
//|         return !is_in_use() && now > 0 && connection_changed_at_ > 0 && now - connection_changed_at_ >= InactiveThresSecs;
        return !self.is_in_use() && now > 0 && self.connection_changed_at_ > 0 && now - self.connection_changed_at_ >= Self::InactiveThresSecs;
//|     }
    } }
//|
//|     // ---
//|
//|     constexpr void on_fruitless_connection() noexcept
//|     {
impl tr_peer_info {
    pub fn on_fruitless_connection(&mut self) {
//|         if (num_consecutive_fruitless_ != std::numeric_limits<decltype(num_consecutive_fruitless_)>::max())
//|         {
        if self.num_consecutive_fruitless_ != u8::MAX {
//|             ++num_consecutive_fruitless_;
            self.num_consecutive_fruitless_ = ((self.num_consecutive_fruitless_ as i32) + 1) as u8;
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto fruitless_connection_count() const noexcept
//|     {
impl tr_peer_info {
    pub fn fruitless_connection_count(&self) -> u8 {
//|         return num_consecutive_fruitless_;
        return self.num_consecutive_fruitless_;
//|     }
    } }
//|
//|     // ---
//|
//|     constexpr void set_pex_flags(uint8_t pex_flags) noexcept
//|     {
impl tr_peer_info {
    pub fn set_pex_flags(&mut self, pex_flags: u8) {
//|         pex_flags_ = pex_flags;
        self.pex_flags_ = pex_flags;
//|
//|         if ((pex_flags & ADDED_F_CONNECTABLE) != 0U)
//|         {
        if ((pex_flags as i32) & (ADDED_F_CONNECTABLE as i32)) != 0 {
//|             set_connectable();
            self.set_connectable(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_UTP_FLAGS) != 0U)
//|         {
        if ((pex_flags as i32) & (ADDED_F_UTP_FLAGS as i32)) != 0 {
//|             set_utp_supported();
            self.set_utp_supported(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_ENCRYPTION_FLAG) != 0U)
//|         {
        if ((pex_flags as i32) & (ADDED_F_ENCRYPTION_FLAG as i32)) != 0 {
//|             set_encryption_preferred();
            self.set_encryption_preferred(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_HOLEPUNCH) != 0U)
//|         {
        if ((pex_flags as i32) & (ADDED_F_HOLEPUNCH as i32)) != 0 {
//|             set_holepunch_supported();
            self.set_holepunch_supported(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_UPLOAD_ONLY_FLAG) != 0U)
//|         {
        if ((pex_flags as i32) & (ADDED_F_UPLOAD_ONLY_FLAG as i32)) != 0 {
//|             set_upload_only();
            self.set_upload_only(true);
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] constexpr uint8_t pex_flags() const noexcept
//|     {
impl tr_peer_info {
    pub fn pex_flags(&self) -> u8 {
//|         auto ret = pex_flags_;
        let mut ret: u8 = self.pex_flags_;
//|
//|         if (is_connectable_)
//|         {
        if self.is_connectable_.is_some() {
//|             if (*is_connectable_)
//|             {
            if self.is_connectable_.unwrap() {
//|                 ret |= ADDED_F_CONNECTABLE;
                ret = ((ret as i32) | (ADDED_F_CONNECTABLE as i32)) as u8;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_CONNECTABLE;
                ret = ((ret as i32) & !(ADDED_F_CONNECTABLE as i32)) as u8;
//|             }
            }
//|         }
        }
//|
//|         if (is_utp_supported_)
//|         {
        if self.is_utp_supported_.is_some() {
//|             if (*is_utp_supported_)
//|             {
            if self.is_utp_supported_.unwrap() {
//|                 ret |= ADDED_F_UTP_FLAGS;
                ret = ((ret as i32) | (ADDED_F_UTP_FLAGS as i32)) as u8;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_UTP_FLAGS;
                ret = ((ret as i32) & !(ADDED_F_UTP_FLAGS as i32)) as u8;
//|             }
            }
//|         }
        }
//|
//|         if (is_encryption_preferred_)
//|         {
        if self.is_encryption_preferred_.is_some() {
//|             if (*is_encryption_preferred_)
//|             {
            if self.is_encryption_preferred_.unwrap() {
//|                 ret |= ADDED_F_ENCRYPTION_FLAG;
                ret = ((ret as i32) | (ADDED_F_ENCRYPTION_FLAG as i32)) as u8;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_ENCRYPTION_FLAG;
                ret = ((ret as i32) & !(ADDED_F_ENCRYPTION_FLAG as i32)) as u8;
//|             }
            }
//|         }
        }
//|
//|         if (is_holepunch_supported_)
//|         {
        if self.is_holepunch_supported_.is_some() {
//|             if (*is_holepunch_supported_)
//|             {
            if self.is_holepunch_supported_.unwrap() {
//|                 ret |= ADDED_F_HOLEPUNCH;
                ret = ((ret as i32) | (ADDED_F_HOLEPUNCH as i32)) as u8;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_HOLEPUNCH;
                ret = ((ret as i32) & !(ADDED_F_HOLEPUNCH as i32)) as u8;
//|             }
            }
//|         }
        }
//|
//|         if (is_upload_only())
//|         {
        if self.is_upload_only() {
//|             ret |= ADDED_F_UPLOAD_ONLY_FLAG;
            ret = ((ret as i32) | (ADDED_F_UPLOAD_ONLY_FLAG as i32)) as u8;
//|         }
//|         else
//|         {
        } else {
//|             ret &= ~ADDED_F_UPLOAD_ONLY_FLAG;
            ret = ((ret as i32) & !(ADDED_F_UPLOAD_ONLY_FLAG as i32)) as u8;
//|         }
        }
//|
//|         return ret;
        return ret;
//|     }
    } }
//|
//|     // ---
//|
//|     void maybe_update_canonical_priority(tr_address client_external_address)
//|     {
impl tr_peer_info {
    pub fn maybe_update_canonical_priority(&mut self, client_external_address: tr_address) {
//|         if (!client_external_address.is_valid() || client_external_address.type != listen_address().type)
//|         {
        if !client_external_address.is_valid__2() || client_external_address.r#type != self.listen_address().r#type {
//|             return;
            return;
//|         }
        }
//|
//|         if (client_external_address == client_external_address_)
//|         {
        if client_external_address == self.client_external_address_ {
//|             return;
            return;
//|         }
        }
//|
//|         client_external_address_ = client_external_address;
        self.client_external_address_ = client_external_address;
//|
//|         update_canonical_priority();
        self.update_canonical_priority();
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto get_canonical_priority() const noexcept
//|     {
impl tr_peer_info {
    pub fn get_canonical_priority(&self) -> u32 {
//|         return canonical_priority_;
        return self.canonical_priority_;
//|     }
    } }
//|
//|     // ---
//|
//|     // merge two peer info objects that supposedly describes the same peer
//|     void merge(tr_peer_info& that) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] constexpr time_t get_reconnect_interval_secs(time_t const now) const noexcept
//|     {
impl tr_peer_info {
    fn get_reconnect_interval_secs(&self, now: i64) -> i64 {
//|         // if we were recently connected to this peer and transferring piece
//|         // data, try to reconnect to them sooner rather that later -- we don't
//|         // want network troubles to get in the way of a good peer.
//|         auto const unreachable = is_connectable_ && !*is_connectable_;
        let unreachable: bool = self.is_connectable_.is_some() && !self.is_connectable_.unwrap();
//|         if (!unreachable && now - piece_data_at_ <= MinimumReconnectIntervalSecs * 2)
//|         {
        if !unreachable && now - self.piece_data_at_ <= Self::MinimumReconnectIntervalSecs * 2 {
//|             return MinimumReconnectIntervalSecs;
            return Self::MinimumReconnectIntervalSecs;
//|         }
        }
//|
//|         // otherwise, the interval depends on how many times we've tried
//|         // and failed to connect to the peer. Penalize peers that were
//|         // unreachable the last time we tried
//|         auto step = num_consecutive_fruitless_;
        let mut step: u8 = self.num_consecutive_fruitless_;
//|         if (unreachable)
//|         {
        if unreachable {
//|             step += 2;
            step = ((step as i32) + 2) as u8;
//|         }
        }
//|
//|         switch (step)
//|         {
        match step {
//|         case 0:
            0 => {
//|             return 0U;
                return 0;
            }
//|         case 1:
            1 => {
//|             return 10U;
                return 10;
            }
//|         case 2:
            2 => {
//|             return 60U * 2U;
                return 60 * 2;
            }
//|         case 3:
            3 => {
//|             return 60U * 15U;
                return 60 * 15;
            }
//|         case 4:
            4 => {
//|             return 60U * 30U;
                return 60 * 30;
            }
//|         case 5:
            5 => {
//|             return 60U * 60U;
                return 60 * 60;
            }
//|         default:
            _ => {
//|             return 60U * 120U;
                return 60 * 120;
            }
//|         }
        }
//|     }
    } }
//|
//|     void update_canonical_priority();
// [no-equivalent: declaration; definition in source section]
//|
//|     // the minimum we'll wait before attempting to reconnect to a peer
//|     static auto constexpr MinimumReconnectIntervalSecs = time_t{ 5U };
impl tr_peer_info {
    const MinimumReconnectIntervalSecs: i64 = 5;
}
//|     static auto constexpr InactiveThresSecs = time_t{ 60 * 60 };
impl tr_peer_info {
    const InactiveThresSecs: i64 = 60 * 60;
}
//|
//|     static auto inline n_known_connectable = size_t{};
static N_KNOWN_CONNECTABLE: AtomicUsize = AtomicUsize::new(0);
//|
//|     // if the port is 0, it SHOULD mean we don't know this peer's listen socket address
//|     tr_socket_address listen_socket_address_;
// [no-equivalent: field; see struct tr_peer_info below]
//|     tr_address client_external_address_;
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     time_t connection_attempted_at_ = {};
// [no-equivalent: field; see struct tr_peer_info below]
//|     time_t connection_changed_at_ = {};
// [no-equivalent: field; see struct tr_peer_info below]
//|     time_t piece_data_at_ = {};
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     mutable std::optional<bool> blocklisted_;
// [no-equivalent: field; see struct tr_peer_info below]
//|     std::optional<bool> is_connectable_;
// [no-equivalent: field; see struct tr_peer_info below]
//|     std::optional<bool> is_utp_supported_;
// [no-equivalent: field; see struct tr_peer_info below]
//|     std::optional<bool> is_encryption_preferred_;
// [no-equivalent: field; see struct tr_peer_info below]
//|     std::optional<bool> is_holepunch_supported_;
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     tr_peer_from const from_first_; // where the peer was first found
// [no-equivalent: field; see struct tr_peer_info below]
//|     tr_peer_from from_best_; // the "best" place where this peer was found
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     uint8_t num_consecutive_fruitless_ = {};
// [no-equivalent: field; see struct tr_peer_info below]
//|     uint8_t pex_flags_ = {};
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     // https://www.bittorrent.org/beps/bep_0040.html
//|     uint32_t canonical_priority_ = {};
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     bool is_banned_ = false;
// [no-equivalent: field; see struct tr_peer_info below]
//|     bool is_connected_ = false;
// [no-equivalent: field; see struct tr_peer_info below]
//|     bool is_seed_ = false;
// [no-equivalent: field; see struct tr_peer_info below]
//|     bool is_upload_only_ = false;
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     std::unique_ptr<tr_handshake> outgoing_handshake_;
// [no-equivalent: field; see struct tr_peer_info below]
//|
//|     std::function<tr_port()> const get_client_advertised_port_;
// [no-equivalent: field; see struct tr_peer_info below]
//| };
#[repr(C)]
pub struct tr_peer_info {
    listen_socket_address_: tr_socket_address,
    client_external_address_: tr_address,
    connection_attempted_at_: i64,
    connection_changed_at_: i64,
    piece_data_at_: i64,
    // [deviation: peer_mgr.050]
    blocklisted_: std::cell::Cell<Option<bool>>,
    is_connectable_: Option<bool>,
    is_utp_supported_: Option<bool>,
    is_encryption_preferred_: Option<bool>,
    is_holepunch_supported_: Option<bool>,
    from_first_: tr_peer_from,
    from_best_: tr_peer_from,
    num_consecutive_fruitless_: u8,
    pex_flags_: u8,
    canonical_priority_: u32,
    is_banned_: bool,
    is_connected_: bool,
    is_seed_: bool,
    is_upload_only_: bool,
    outgoing_handshake_: Option<Box<tr_handshake>>,
    get_client_advertised_port_: Box<dyn FnMut() -> tr_port>,
}
//|
//| struct tr_pex
//| {
//|     tr_pex() = default;
impl tr_pex {
    pub fn new() -> Self {
        let mut this = Self { socket_address: Default::default(), flags: 0 };
        this
    }
}
impl Default for tr_pex {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     explicit tr_pex(tr_socket_address socket_address_in, uint8_t flags_in = {})
//|         : socket_address{ socket_address_in }
//|         , flags{ flags_in }
//|     {
impl tr_pex {
    pub fn new__2(socket_address_in: tr_socket_address, flags_in: u8) -> Self {
        let mut this = Self { socket_address: socket_address_in, flags: flags_in };
//|     }
        this
    } }
//|
//|     template<typename OutputIt>
//|     OutputIt to_compact(OutputIt out) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_pex {
    // [deviation: peer_mgr.665] the compact codecs append to a Vec<u8> and take slices, not raw pointers
    pub fn to_compact(&self, out: &mut Vec<u8>) {
//|         return socket_address.to_compact(out);
        self.socket_address.to_compact__2(out)
//|     }
    } }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, tr_pex const* pex, size_t n_pex)
//|     {
impl tr_pex {
    // [deviation: peer_mgr.665]
    pub fn to_compact__2(out: &mut Vec<u8>, pex: &[tr_pex]) {
//|         for (size_t i = 0; i < n_pex; ++i)
//|         {
        for p in pex {
//|             out = pex[i].to_compact(out);
            p.to_compact(out);
//|         }
        }
//|         return out;
//|     }
    } }
//|
//|     [[nodiscard]] static std::vector<tr_pex> from_compact_ipv4(
//|         void const* compact,
//|         size_t compact_len,
//|         uint8_t const* added_f,
//|         size_t added_f_len);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static std::vector<tr_pex> from_compact_ipv6(
//|         void const* compact,
//|         size_t compact_len,
//|         uint8_t const* added_f,
//|         size_t added_f_len);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] tr_variant::Map to_variant() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static tr_variant::Vector to_variant(tr_pex const* pex, size_t n_pex)
//|     {
impl tr_pex {
    // [deviation: peer_mgr.665]
    pub fn to_variant__2(pex: &[tr_pex]) -> tr_variant__Vector {
//|         auto ret = tr_variant::Vector{};
        let mut ret: tr_variant__Vector = Vec::new();
//|         ret.reserve(n_pex);
        ret.reserve(pex.len());
//|         for (size_t i = 0; i < n_pex; ++i)
//|         {
        for p in pex {
//|             ret.emplace_back(pex[i].to_variant());
            ret.push(tr_variant::new__2(p.to_variant()));
//|         }
        }
//|         return ret;
        return ret;
//|     }
    } }
//|
//|     [[nodiscard]] static std::vector<tr_pex> from_variant(tr_variant const* var, size_t n_var);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string display_name() const
//|     {
impl tr_pex {
    pub fn display_name(&self) -> Vec<u8> {
//|         return socket_address.display_name();
        return self.socket_address.display_name__2();
//|     }
    } }
//|
//|     [[nodiscard]] int compare(tr_pex const& that) const noexcept // <=>
//|     {
impl tr_pex {
    pub fn compare(&self, that: &tr_pex) -> i32 {
//|         return socket_address.compare(that.socket_address);
        return self.socket_address.compare(&that.socket_address);
//|     }
    } }
//|
//|     [[nodiscard]] bool operator==(tr_pex const& that) const noexcept
//|     {
impl tr_pex {
    pub fn operator_eq(&self, that: &tr_pex) -> bool {
//|         return compare(that) == 0;
        return self.compare(that) == 0;
//|     }
    } }
impl PartialEq for tr_pex {
    fn eq(&self, other: &tr_pex) -> bool {
        self.operator_eq(other)
    }
}
//|
//|     [[nodiscard]] bool operator<(tr_pex const& that) const noexcept
//|     {
impl tr_pex {
    pub fn operator_lt(&self, that: &tr_pex) -> bool {
//|         return compare(that) < 0;
        return self.compare(that) < 0;
//|     }
    } }
impl PartialOrd for tr_pex {
    fn partial_cmp(&self, other: &tr_pex) -> Option<std::cmp::Ordering> {
        Some(self.compare(other).cmp(&0))
    }
}
//|
//|     [[nodiscard]] bool is_valid() const noexcept
//|     {
impl tr_pex {
    pub fn is_valid(&self) -> bool {
//|         return socket_address.is_valid();
        return self.socket_address.is_valid();
//|     }
    } }
//|
//|     [[nodiscard]] bool is_valid_for_peers(tr_peer_from from) const noexcept
//|     {
impl tr_pex {
    pub fn is_valid_for_peers(&self, from: tr_peer_from) -> bool {
//|         return socket_address.is_valid_for_peers(from);
        return self.socket_address.is_valid_for_peers(from);
//|     }
    } }
//|
//|     tr_socket_address socket_address;
// [no-equivalent: field; see struct tr_pex below]
//|
//|     uint8_t flags = 0;
// [no-equivalent: field; see struct tr_pex below]
//| };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct tr_pex {
    pub socket_address: tr_socket_address,
    pub flags: u8,
}
//|
//| constexpr bool tr_isPex(tr_pex const* pex)
//| {
pub fn tr_isPex(pex: Option<&tr_pex>) -> bool {
//|     return pex != nullptr && pex->socket_address.is_valid();
    return pex.is_some() && pex.as_ref().unwrap().socket_address.is_valid();
//| }
}
//|
//| [[nodiscard]] tr_peerMgr* tr_peerMgrNew(tr_session* session);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_peerMgrFree(tr_peerMgr* manager);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] std::vector<tr_block_span_t> tr_peerMgrGetNextRequests(tr_torrent* torrent, tr_peer const* peer, size_t numwant);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_peerMgrAddIncoming(tr_peerMgr* manager, tr_peer_socket&& socket);
// [no-equivalent: declaration; definition in source section]
//|
//| size_t tr_peerMgrAddPex(tr_torrent* tor, tr_peer_from from, tr_pex const* pex, size_t n_pex);
// [no-equivalent: declaration; definition in source section]
//|
//| enum : uint8_t
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//| {
// [no-equivalent: anonymous enum; enumerators are module-level consts]
//|     TR_PEERS_CONNECTED,
pub const TR_PEERS_CONNECTED: u8 = 0;
//|     TR_PEERS_INTERESTING
pub const TR_PEERS_INTERESTING: u8 = TR_PEERS_CONNECTED + 1;
//| };
//|
//| [[nodiscard]] std::vector<tr_pex> tr_peerMgrGetPeers(
//|     tr_torrent const* tor,
//|     uint8_t address_type,
//|     uint8_t peer_list_mode,
//|     size_t max_peer_count);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_peerMgrAddTorrent(tr_peerMgr* manager, struct tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| // return the number of connected peers that have `piece`, or -1 if we already have it
//| [[nodiscard]] int8_t tr_peerMgrPieceAvailability(tr_torrent const* tor, tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_peerMgrTorrentAvailability(tr_torrent const* tor, int8_t* tab, unsigned int n_tabs);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] uint64_t tr_peerMgrGetDesiredAvailable(tr_torrent const* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] struct tr_peer_stat* tr_peerMgrPeerStats(tr_torrent const* tor, size_t* setme_count);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] tr_webseed_view tr_peerMgrWebseed(tr_torrent const* tor, size_t i);
// [no-equivalent: declaration; definition in source section]
//|
//| /* @} */
//@ upstream: libtransmission/peer-mgr.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::ffi::c_void;
use std::ptr::null_mut;
use libc;
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> // error codes ERANGE, ...
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cmath>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <iterator> // std::back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple> // std::tie
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <unordered_map>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/map.hpp>
// [no-equivalent: replaced library small]
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #define LIBTRANSMISSION_PEER_MODULE
// [no-equivalent: preprocessor directive]
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/announcer.h"
use crate::announcer::*;
//| #include "libtransmission/block-info.h" // tr_block_info
use crate::block_info::*;
//| #include "libtransmission/clients.h"
use crate::clients::*;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/handshake.h"
// [no-equivalent: already imported]
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: already imported]
//| #include "libtransmission/observable.h"
use crate::observable::*;
//| #include "libtransmission/peer-common.h"
use crate::peer_common::*;
//| #include "libtransmission/peer-io.h"
use crate::peer_io::*;
//| #include "libtransmission/peer-mgr-wishlist.h"
use crate::peer_mgr_wishlist::*;
use std::sync::atomic::{AtomicUsize, Ordering};
//| #include "libtransmission/peer-mgr.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/peer-msgs.h"
use crate::peer_msgs::*;
//| #include "libtransmission/peer-socket.h"
use crate::peer_socket::*;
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
//| #include "libtransmission/torrents.h"
use crate::torrents::*;
//| #include "libtransmission/tr-assert.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/utils.h"
// [no-equivalent: already imported]
//| #include "libtransmission/values.h"
use crate::values::*;
//| #include "libtransmission/webseed.h"
use crate::webseed::*;
use crate::bandwidth::*;
use crate::bitfield::*;
use crate::history::*;

// D-022/D-089 build-fix (BF4f): a null `*mut dyn tr_peerMsgs__virtual` (C++ `tr_peerMsgs*` nullptr); only the data address is null, which is what `is_null` tests.
// [deviation: peer_mgr.500]
fn null_peer_msgs() -> *mut dyn tr_peerMsgs__virtual {
    std::ptr::null_mut::<tr_peerMsgsImpl>() as *mut dyn tr_peerMsgs__virtual
}

// D-088 glue (BF4f): std maps and sets need Ord; tr_socket_address has operator< (net.rs PartialOrd), which is total.
impl Ord for tr_socket_address {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap_or(std::cmp::Ordering::Equal)
    }
}
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| static auto constexpr CancelHistorySec = 60;
const CancelHistorySec: i32 = 60;
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| class HandshakeMediator final : public tr_handshake::Mediator
//| {
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static std::optional<TorrentInfo> torrent(tr_torrent* tor)
//|     {
impl HandshakeMediator {
fn torrent(tor: *mut tr_torrent) -> Option<tr_handshake__Mediator__TorrentInfo> {
//|         if (tor == nullptr)
//|         {
if tor.is_null() {
//|             return {};
return None;
//|         }
}
//|
//|         return TorrentInfo{
//|             tor->info_hash(), // info_hash
//|             tor->peer_id(), // client_peer_id
//|             tor->id(), // id
//|             tor->is_done(), // is_done
//|             tor->is_running() // is_running
//|         };
// SAFETY: tor is non-null here and points to a live torrent, as upstream dereferences it
return unsafe {
    Some(tr_handshake__Mediator__TorrentInfo {
        info_hash: *(*tor).info_hash(),
        client_peer_id: *(*tor).peer_id(),
        id: (*tor).id(),
        is_done: (*tor).is_done(),
        is_running: (*tor).is_running(),
    })
};
//|     }
} }
//|
//| public:
// [no-equivalent: access specifier]
//|     explicit HandshakeMediator(
//|         tr_session const& session,
//|         libtransmission::TimerMaker& timer_maker,
//|         tr_torrents& torrents) noexcept
//|         : session_{ session }
//|         , timer_maker_{ timer_maker }
//|         , torrents_{ torrents }
//|     {
impl HandshakeMediator {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn new(session: *mut tr_session, timer_maker: *mut (dyn TimerMaker + 'static), torrents: *mut tr_torrents) -> Self {
let mut this = Self {
session_: session,
timer_maker_: timer_maker,
torrents_: torrents,
};
//|     }
this
} }
//|
//|     [[nodiscard]] std::optional<TorrentInfo> torrent(tr_sha1_digest_t const& info_hash) const override
//|     {
impl HandshakeMediator {
pub fn torrent__2(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
//|         return torrent(torrents_.get(info_hash));
// SAFETY: torrents_ outlives the mediator, as upstream
return unsafe { Self::torrent((*self.torrents_).get__2(info_hash)) };
//|     }
} }
//|
//|     [[nodiscard]] std::optional<TorrentInfo> torrent_from_obfuscated(
//|         tr_sha1_digest_t const& obfuscated_info_hash) const override
//|     {
impl HandshakeMediator {
pub fn torrent_from_obfuscated(&self, obfuscated_info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
//|         return torrent(torrents_.find_from_obfuscated_hash(obfuscated_info_hash));
// SAFETY: torrents_ outlives the mediator, as upstream
return unsafe { Self::torrent((*self.torrents_).find_from_obfuscated_hash(obfuscated_info_hash)) };
//|     }
} }
//|
//|     [[nodiscard]] bool allows_dht() const override
//|     {
impl HandshakeMediator {
pub fn allows_dht(&self) -> bool {
//|         return session_.allowsDHT();
// SAFETY: session_ outlives the mediator, as upstream
return unsafe { (*self.session_).allowsDHT() };
//|     }
} }
//|
//|     void set_utp_failed(tr_sha1_digest_t const& info_hash, tr_socket_address const& socket_address) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|     {
impl HandshakeMediator {
pub fn timer_maker(&mut self) -> &mut dyn TimerMaker {
//|         return timer_maker_;
// SAFETY: timer_maker_ outlives the mediator, as upstream
return unsafe { &mut *self.timer_maker_ };
//|     }
} }
//|
//|     [[nodiscard]] size_t pad(void* setme, size_t maxlen) const override
//|     {
impl HandshakeMediator {
pub fn pad(&self, setme: &mut [u8]) -> usize {
//|         auto const len = tr_rand_int(maxlen);
let len = tr_rand_int(setme.len());
//|         tr_rand_buffer(setme, len);
tr_rand_buffer(setme.as_mut_ptr() as *mut c_void, len);
//|         return len;
return len;
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_session const& session_;
// [no-equivalent: field; see struct HandshakeMediator below]
//|     libtransmission::TimerMaker& timer_maker_;
// [no-equivalent: field; see struct HandshakeMediator below]
//|     tr_torrents& torrents_;
// [no-equivalent: field; see struct HandshakeMediator below]
//| };
#[repr(C)]
struct HandshakeMediator {
session_: *mut tr_session,
timer_maker_: *mut (dyn TimerMaker + 'static),
torrents_: *mut tr_torrents,
}
impl tr_handshake__Mediator for HandshakeMediator {
fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
self.torrent__2(info_hash)
}
fn torrent_from_obfuscated(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
self.torrent_from_obfuscated(info_hash)
}
fn timer_maker(&mut self) -> &mut dyn TimerMaker {
self.timer_maker()
}
fn allows_dht(&self) -> bool {
self.allows_dht()
}
fn pad(&self, setme: &mut [u8]) -> usize {
self.pad(setme)
}
fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address) {
self.set_utp_failed(info_hash, socket_address)
}
}
//|
//| using Handshakes = std::unordered_map<tr_socket_address, tr_handshake>;
type Handshakes = HashMap<tr_socket_address, Box<tr_handshake>>;
//|
//| } // anonymous namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peer_info::merge(tr_peer_info& that) noexcept
//| {
impl tr_peer_info {
pub fn merge(&mut self, that: &mut tr_peer_info) {
//|     TR_ASSERT(is_connectable_.value_or(true) || !is_connected());
TR_ASSERT!(self.is_connectable_.unwrap_or(true) || !self.is_connected());
//|     TR_ASSERT(that.is_connectable_.value_or(true) || !that.is_connected());
TR_ASSERT!(that.is_connectable_.unwrap_or(true) || !that.is_connected());
//|
//|     connection_attempted_at_ = std::max(connection_attempted_at_, that.connection_attempted_at_);
self.connection_attempted_at_ = std::cmp::max(self.connection_attempted_at_, that.connection_attempted_at_);
//|     connection_changed_at_ = std::max(connection_changed_at_, that.connection_changed_at_);
self.connection_changed_at_ = std::cmp::max(self.connection_changed_at_, that.connection_changed_at_);
//|     piece_data_at_ = std::max(piece_data_at_, that.piece_data_at_);
self.piece_data_at_ = std::cmp::max(self.piece_data_at_, that.piece_data_at_);
//|
//|     /* no need to merge blocklist since it gets updated elsewhere */
//|
//|     {
{
//|         // This part is frankly convoluted and confusing, but the idea is:
//|         // 1. If the two peer info objects agree that this peer is connectable/non-connectable,
//|         //    then the answer is straightforward: We keep the agreed value.
//|         // 2. If the two peer info objects disagrees as to whether this peer is connectable,
//|         //    then we reset the flag to an empty value, so that we can try for ourselves when
//|         //    initiating outgoing connections.
//|         // 3. If one object has knowledge and the other doesn't, then we take the word of the
//|         //    peer info object with knowledge with one exception:
//|         //    - If the object with knowledge says the peer is not connectable, but we are
//|         //      currently connected to the peer, then we give it the benefit of the doubt.
//|         //      The connectable flag will be reset to an empty value.
//|         // 4. In case both objects have no knowledge about whether this peer is connectable,
//|         //    we shall not make any assumptions: We keep the flag empty.
//|         //
//|         // Truth table:
//|         //   +-----------------+---------------+----------------------+--------------------+---------+
//|         //   | is_connectable_ | is_connected_ | that.is_connectable_ | that.is_connected_ | Result  |
//|         //   +=================+===============+======================+====================+=========+
//|         //   | T               | T             | T                    | T                  | T       |
//|         //   | T               | T             | T                    | F                  | T       |
//|         //   | T               | T             | F                    | F                  | ?       |
//|         //   | T               | T             | ?                    | T                  | T       |
//|         //   | T               | T             | ?                    | F                  | T       |
//|         //   | T               | F             | T                    | T                  | T       |
//|         //   | T               | F             | T                    | F                  | T       |
//|         //   | T               | F             | F                    | F                  | ?       |
//|         //   | T               | F             | ?                    | T                  | T       |
//|         //   | T               | F             | ?                    | F                  | T       |
//|         //   | F               | F             | T                    | T                  | ?       |
//|         //   | F               | F             | T                    | F                  | ?       |
//|         //   | F               | F             | F                    | F                  | F       |
//|         //   | F               | F             | ?                    | T                  | ?       |
//|         //   | F               | F             | ?                    | F                  | F       |
//|         //   | ?               | T             | T                    | T                  | T       |
//|         //   | ?               | T             | T                    | F                  | T       |
//|         //   | ?               | T             | F                    | F                  | ?       |
//|         //   | ?               | T             | ?                    | T                  | ?       |
//|         //   | ?               | T             | ?                    | F                  | ?       |
//|         //   | ?               | F             | T                    | T                  | T       |
//|         //   | ?               | F             | T                    | F                  | T       |
//|         //   | ?               | F             | F                    | F                  | F       |
//|         //   | ?               | F             | ?                    | T                  | ?       |
//|         //   | ?               | F             | ?                    | F                  | ?       |
//|         //   | N/A             | N/A           | F                    | T                  | Invalid |
//|         //   | F               | T             | N/A                  | N/A                | Invalid |
//|         //   +-----------------+---------------+----------------------+--------------------+---------+
//|
//|         auto const conn_this = is_connectable_ && *is_connectable_;
let conn_this = self.is_connectable_.is_some() && self.is_connectable_.unwrap();
//|         auto const conn_that = that.is_connectable_ && *that.is_connectable_;
let conn_that = that.is_connectable_.is_some() && that.is_connectable_.unwrap();
//|
//|         if ((!is_connectable_ && !that.is_connectable_) ||
//|             is_connectable_.value_or(conn_that || is_connected()) !=
//|                 that.is_connectable_.value_or(conn_this || that.is_connected()))
//|         {
if (self.is_connectable_.is_none() && that.is_connectable_.is_none())
|| self.is_connectable_.unwrap_or(conn_that || self.is_connected())
!= that.is_connectable_.unwrap_or(conn_this || that.is_connected()) {
//|             is_connectable_.reset();
self.is_connectable_ = None;
//|         }
}
//|         else
//|         {
else {
//|             set_connectable(conn_this || conn_that);
self.set_connectable(conn_this || conn_that);
//|         }
}
//|     }
}
//|
//|     if (auto const& other = that.supports_utp(); !supports_utp().has_value() && other)
//|     {
{ let other = that.supports_utp();
if self.supports_utp().is_none() && other.is_some() {
//|         set_utp_supported(*other);
self.set_utp_supported(other.unwrap());
//|     }
} }
//|
//|     if (auto const& other = that.prefers_encryption(); !prefers_encryption().has_value() && other)
//|     {
{ let other = that.prefers_encryption();
if self.prefers_encryption().is_none() && other.is_some() {
//|         set_encryption_preferred(*other);
self.set_encryption_preferred(other.unwrap());
//|     }
} }
//|
//|     if (auto const& other = that.supports_holepunch(); !supports_holepunch().has_value() && other)
//|     {
{ let other = that.supports_holepunch();
if self.supports_holepunch().is_none() && other.is_some() {
//|         set_holepunch_supported(*other);
self.set_holepunch_supported(other.unwrap());
//|     }
} }
//|
//|     /* from_first_ should never be modified */
//|     found_at(that.from_best());
self.found_at(that.from_best());
//|
//|     /* num_consecutive_fruitless_ is already the latest */
//|     pex_flags_ |= that.pex_flags_;
self.pex_flags_ |= that.pex_flags_;
//|
//|     if (that.is_banned())
//|     {
if that.is_banned() {
//|         ban();
self.ban();
//|     }
}
//|     /* is_connected_ should already be set */
//|     /* keep is_seed_ as-is */
//|     /* preserve upload_only_ when peer is still connected */
//|     if (that.is_connected())
//|     {
if that.is_connected() {
//|         set_upload_only(that.is_upload_only());
self.set_upload_only(that.is_upload_only());
//|     }
}
//|
//|     if (that.outgoing_handshake_)
//|     {
if that.outgoing_handshake_.is_some() {
//|         if (outgoing_handshake_)
//|         {
if self.outgoing_handshake_.is_some() {
//|             that.destroy_handshake();
that.destroy_handshake();
//|         }
}
//|         else
//|         {
else {
//|             outgoing_handshake_ = std::move(that.outgoing_handshake_);
self.outgoing_handshake_ = std::mem::take(&mut that.outgoing_handshake_);
//|         }
}
//|     }
}
//| }
} }
//|
//| void tr_peer_info::update_canonical_priority()
//| {
impl tr_peer_info {
fn update_canonical_priority(&mut self) {
//|     if (!client_external_address_.is_valid())
//|     {
if !self.client_external_address_.is_valid__2() {
//|         return;
return;
//|     }
}
//|
//|     // https://www.bittorrent.org/beps/bep_0040.html
//|     // If the IP addresses are the same, the port numbers (16-bit integers) should be used instead:
//|     //    priority = crc32-c(sort(client_port, peer_port))
//|     // N.B. Although not specified in BEP-40, in libtorrent's implementation, the port numbers are
//|     // in network byte order when calculating the crc32-c result.
//|     if (client_external_address_ == listen_address())
//|     {
if self.client_external_address_.operator_eq(self.listen_address()) {
//|         auto buf = std::array{ get_client_advertised_port_().host(), listen_port().host() };
let mut buf = [(self.get_client_advertised_port_)().host(), self.listen_port().host()];
//|         static_assert(std::is_same_v<std::remove_reference_t<decltype(buf[0])>, uint16_t>);
// [no-equivalent: static_assert]
//|         std::sort(std::begin(buf), std::end(buf));
buf.sort_unstable_by(|a, b| a.cmp(b));
//|         std::transform(std::begin(buf), std::end(buf), std::begin(buf), [](uint16_t p) { return htons(p); });
// [deviation: peer_mgr.600]
let buf_src = buf;
// SAFETY: buf has two elements, so the output pointer is valid for both writes.
unsafe { shim::transform(&buf_src, buf.as_mut_ptr(), |p| libc::htons(*p)) };
//|         canonical_priority_ = tr_crc32c(reinterpret_cast<uint8_t*>(std::data(buf)), std::size(buf) * sizeof(uint16_t));
self.canonical_priority_ = tr_crc32c(buf.as_ptr() as *const c_void, buf.len().wrapping_mul(std::mem::size_of::<u16>()));
//|         return;
return;
//|     }
}
//|
//|     auto const type = client_external_address_.type;
let r#type = self.client_external_address_.r#type;
//|
//|     // https://www.bittorrent.org/beps/bep_0040.html
//|     // The formula to be used in prioritizing peers is this:
//|     //    priority = crc32-c(sort(masked_client_ip, masked_peer_ip))
//|     // N.B. Although not specified in BEP-40, in libtorrent's implementation,
//|     // smaller IP addresses go first.
//|     auto const address_size = tr_address::CompactAddrBytes[type];
let address_size = tr_address::CompactAddrBytes[r#type.0 as usize];
//|     auto addresses = std::array{ client_external_address_, listen_address() };
let mut addresses = [self.client_external_address_, *self.listen_address()];
//|     std::sort(std::begin(addresses), std::end(addresses));
addresses.sort_unstable_by(|a, b| if a < b { std::cmp::Ordering::Less }
else if b < a { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal });
//|
//|     auto buf = std::array<std::byte, tr_address::CompactAddrMaxBytes * 2U>{};
// [deviation: peer_mgr.665]
let mut buf: Vec<u8> = Vec::with_capacity(tr_address::CompactAddrMaxBytes.wrapping_mul(2) as usize);
//|     auto const first = std::begin(buf);
//|     auto const second = addresses[0].to_compact(first);
addresses[0].to_compact(&mut buf);
let second_minus_first = buf.len();
//|     addresses[1].to_compact(second);
addresses[1].to_compact(&mut buf);
//|     TR_ASSERT(second - first == address_size);
TR_ASSERT!(second_minus_first == address_size as usize);
//|
//|     // https://www.bittorrent.org/beps/bep_0040.html
//|     // For an IPv4 address, the mask to be used should be FF.FF.55.55
//|     // unless the IP addresses are in the same /16. In that case, the
//|     // mask to be used should be FF.FF.FF.55. If the IP addresses are
//|     // in the same /24, the entire address should be used (mask FF.FF.FF.FF).
//|     //
//|     // For an IPv6 address, the mask should be derived in the same way,
//|     // beginning with FFFF:FFFF:FFFF:5555:5555:5555:5555:5555. If the
//|     // IP addresses are in the same /48, the mask to be used should be
//|     // FFFF:FFFF:FFFF:FF55:5555:5555:5555:5555. If the IP addresses are
//|     // in the same /56, the mask to be used should be
//|     // FFFF:FFFF:FFFF:FFFF:5555:5555:5555:5555, etc...
//|     static auto constexpr MaskStartBaseOffset = std::array{ 2U, 6U };
const MaskStartBaseOffset: [u32; 2] = [2, 6];
//|     auto const base_idx = MaskStartBaseOffset[type];
let base_idx: u32 = MaskStartBaseOffset[r#type.0 as usize];
//|     auto const mismatch_idx = std::mismatch(first, second, second).first - first;
// [gap: std::mismatch]
// first is buf[0..], second is buf[second_minus_first..]
let mismatch_idx: usize = {
let mut k: usize = 0;
while k < second_minus_first {
if buf[k] != buf[second_minus_first + k] {
break;
}
k += 1;
}
k
};
//|     for (auto i = mismatch_idx >= base_idx ? mismatch_idx + 1 : base_idx; i < address_size; ++i)
//|     {
{ let mut i: usize = if mismatch_idx >= base_idx as usize { mismatch_idx + 1 } else { base_idx as usize };
while i < address_size as usize {
//|         first[i] &= std::byte{ 0x55 };
buf[i] &= 0x55;
//|         second[i] &= std::byte{ 0x55 };
buf[second_minus_first + i] &= 0x55;
//|     }
i += 1;
} }
//|
//|     canonical_priority_ = tr_crc32c(reinterpret_cast<uint8_t*>(std::data(buf)), address_size * 2U);
self.canonical_priority_ = tr_crc32c(buf.as_ptr() as *const c_void, address_size.wrapping_mul(2) as usize);
//| }
} }
//|
//| #define tr_logAddDebugSwarm(swarm, msg) tr_logAddDebugTor((swarm)->tor, msg)
//| #define tr_logAddTraceSwarm(swarm, msg) tr_logAddTraceTor((swarm)->tor, msg)
macro_rules! tr_logAddDebugSwarm {
    ($swarm:expr, $msg:expr) => {
        // SAFETY: the swarm and its torrent outlive the log call, as upstream
        unsafe { tr_logAddDebugTor!(&*(*($swarm)).tor, $msg) }
    };
}
macro_rules! tr_logAddTraceSwarm {
    ($swarm:expr, $msg:expr) => {
        // SAFETY: the swarm and its torrent outlive the log call, as upstream
        unsafe { tr_logAddTraceTor!(&*(*($swarm)).tor, $msg) }
    };
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| /* better goes first */
//| constexpr struct
//| {
//|     [[nodiscard]] constexpr static int compare(tr_peer_info const& a, tr_peer_info const& b) noexcept // <=>
//|     {
impl CompareAtomsByUsefulness__Type {
pub fn compare(a: &tr_peer_info, b: &tr_peer_info) -> i32 {
//|         if (auto const val = a.compare_by_piece_data_time(b); val != 0)
//|         {
{ let val = a.compare_by_piece_data_time(b);
if val != 0 {
//|             return -val;
return -val;
//|         }
} }
//|
//|         // According to libtorrent, larger values has higher priority. Not specified in BEP-40.
//|         if (auto const val = tr_compare_3way(a.get_canonical_priority(), b.get_canonical_priority()); val != 0)
//|         {
{ let val = tr_compare_3way(&a.get_canonical_priority(), &b.get_canonical_priority());
if val != 0 {
//|             return -val;
return -val;
//|         }
} }
//|
//|         if (auto const val = tr_compare_3way(a.from_best(), b.from_best()); val != 0)
//|         {
{ let val = tr_compare_3way(&a.from_best(), &b.from_best());
if val != 0 {
//|             return val;
return val;
//|         }
} }
//|
//|         return a.compare_by_fruitless_count(b);
return a.compare_by_fruitless_count(b);
//|     }
} }
//|
//|     [[nodiscard]] constexpr bool operator()(tr_peer_info const& a, tr_peer_info const& b) const noexcept
//|     {
impl CompareAtomsByUsefulness__Type {
pub fn operator_call(&self, a: &tr_peer_info, b: &tr_peer_info) -> bool {
//|         return compare(a, b) < 0;
return Self::compare(a, b) < 0;
//|     }
} }
//|
//|     template<typename T>
//|     [[nodiscard]] constexpr std::enable_if_t<std::is_same_v<std::decay_t<decltype(*std::declval<T>())>, tr_peer_info>, bool>
//|     operator()(T const& a, T const& b) const noexcept
//|     {
impl CompareAtomsByUsefulness__Type {
pub fn operator_call__2<T: CompareAtomsByUsefulness__Deref>(&self, a: &T, b: &T) -> bool {
//|         return compare(*a, *b) < 0;
return Self::compare(a.deref_peer_info(), b.deref_peer_info()) < 0;
//|     }
} }
//| } CompareAtomsByUsefulness{};
// [gap: anonymous struct type named after its member]
struct CompareAtomsByUsefulness__Type;
const CompareAtomsByUsefulness: CompareAtomsByUsefulness__Type = CompareAtomsByUsefulness__Type;
pub trait CompareAtomsByUsefulness__Deref {
fn deref_peer_info(&self) -> &tr_peer_info;
}
impl CompareAtomsByUsefulness__Deref for *const tr_peer_info {
fn deref_peer_info(&self) -> &tr_peer_info {
// SAFETY: the pointer refers to a live peer info, as upstream dereferences it
unsafe { &**self }
}
}
impl CompareAtomsByUsefulness__Deref for shim::SharedPtr<tr_peer_info> {
fn deref_peer_info(&self) -> &tr_peer_info {
// SAFETY: the shared pointer refers to a live peer info, as upstream dereferences it
unsafe { &*self.get() }
}
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| /** @brief Opaque, per-torrent data structure for peer connection information */
//| class tr_swarm
//| {
//| public:
// [no-equivalent: access specifier]
//|     using Peers = std::vector<std::shared_ptr<tr_peerMsgs>>;
pub type tr_swarm__Peers = Vec<shim::SharedPtr<dyn tr_peerMsgs__virtual>>;
//|     using Pool = small::map<tr_socket_address, std::shared_ptr<tr_peer_info>>;
// [deviation: peer_mgr.100]
pub type tr_swarm__Pool = BTreeMap<tr_socket_address, shim::SharedPtr<tr_peer_info>>;
//|
//|     class WishlistMediator final : public Wishlist::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit WishlistMediator(tr_swarm& swarm)
impl tr_swarm__WishlistMediator {
// [deviation: peer_mgr.602]
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn new(swarm: *mut tr_swarm) -> Self {
let mut this = Self {
//|             : tor_{ *swarm.tor }
// SAFETY: swarm is the live swarm under construction, reached only as a place expression (D-070..D-072)
tor_: unsafe { (*swarm).tor },
//|             , swarm_{ swarm }
swarm_: swarm,
};
//|         {
//|         }
this
} }
//|
//|         [[nodiscard]] bool client_has_block(tr_block_index_t block) const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] bool client_has_piece(tr_piece_index_t piece) const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] bool client_wants_piece(tr_piece_index_t piece) const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] bool is_sequential_download() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] tr_piece_index_t sequential_download_from_piece() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] size_t count_piece_replication(tr_piece_index_t piece) const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] tr_block_span_t block_span(tr_piece_index_t piece) const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] tr_piece_index_t piece_count() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] tr_priority_t priority(tr_piece_index_t piece) const override;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] libtransmission::ObserverTag observe_files_wanted_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool>::Observer observer)
//|             override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_peer_disconnect(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_bad_piece(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_bitfield(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_block(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_choke(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_have(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_have_all(
//|             libtransmission::SimpleObservable<tr_torrent*>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_got_reject(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_piece_completed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_priority_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t>::Observer
//|                 observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_sent_cancel(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_sent_request(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_sequential_download_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, bool>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] libtransmission::ObserverTag observe_sequential_download_from_piece_changed(
//|             libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_torrent& tor_;
// [no-equivalent: field; see struct tr_swarm__WishlistMediator below]
//|         tr_swarm& swarm_;
// [no-equivalent: field; see struct tr_swarm__WishlistMediator below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_swarm__WishlistMediator {
    tor_: *mut tr_torrent,
    swarm_: *mut tr_swarm,
}
impl Wishlist__Mediator for tr_swarm__WishlistMediator {
    fn client_has_block(&self, block: tr_block_index_t) -> bool {
        tr_swarm__WishlistMediator::client_has_block(self, block)
    }
    fn client_has_piece(&self, piece: tr_piece_index_t) -> bool {
        tr_swarm__WishlistMediator::client_has_piece(self, piece)
    }
    fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool {
        tr_swarm__WishlistMediator::client_wants_piece(self, piece)
    }
    fn is_sequential_download(&self) -> bool {
        tr_swarm__WishlistMediator::is_sequential_download(self)
    }
    fn sequential_download_from_piece(&self) -> tr_piece_index_t {
        tr_swarm__WishlistMediator::sequential_download_from_piece(self)
    }
    fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize {
        tr_swarm__WishlistMediator::count_piece_replication(self, piece)
    }
    fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t {
        tr_swarm__WishlistMediator::block_span(self, piece)
    }
    fn piece_count(&self) -> tr_piece_index_t {
        tr_swarm__WishlistMediator::piece_count(self)
    }
    fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
        tr_swarm__WishlistMediator::priority(self, piece)
    }
    fn observe_files_wanted_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_files_wanted_changed(self, observer)
    }
    // [gap: observer argument by reference (tr_bitfield const&) passed as raw pointer in the Args tuple]
    fn observe_peer_disconnect(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_peer_disconnect(self, observer)
    }
    fn observe_got_bad_piece(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_bad_piece(self, observer)
    }
    // [gap: observer argument by reference (tr_bitfield const&) passed as raw pointer in the Args tuple]
    fn observe_got_bitfield(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_bitfield(self, observer)
    }
    fn observe_got_block(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_block_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_block(self, observer)
    }
    // [gap: observer argument by reference (tr_bitfield const&) passed as raw pointer in the Args tuple]
    fn observe_got_choke(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_choke(self, observer)
    }
    fn observe_got_have(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_have(self, observer)
    }
    fn observe_got_have_all(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent,)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_have_all(self, observer)
    }
    fn observe_got_reject(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_got_reject(self, observer)
    }
    fn observe_piece_completed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_piece_completed(self, observer)
    }
    fn observe_priority_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_priority_changed(self, observer)
    }
    fn observe_sent_cancel(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_sent_cancel(self, observer)
    }
    fn observe_sent_request(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_sent_request(self, observer)
    }
    fn observe_sequential_download_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, bool)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_sequential_download_changed(self, observer)
    }
    fn observe_sequential_download_from_piece_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
        tr_swarm__WishlistMediator::observe_sequential_download_from_piece_changed(self, observer)
    }
}
//|
//|     [[nodiscard]] auto unique_lock() const
//|     {
impl tr_swarm {
// [deviation: peer_mgr.104]
// SAFETY: `this` is a raw pointer to the live swarm and tor is live for the swarm's lifetime, as upstream (D-081, D-097(c)); the guard holds no borrow of the swarm
pub unsafe fn unique_lock(this: *const tr_swarm) -> shim::RecursiveRawGuard {
//|         return tor->unique_lock();
return tr_torrent::unique_lock((*this).tor);
//|     }
} }
//|
//|     tr_swarm(tr_peerMgr* manager_in, tr_torrent* tor_in) noexcept
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn new(manager_in: *mut tr_peerMgr, tor_in: *mut tr_torrent) -> *mut Self {
let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
peer_disconnect: SimpleObservable::new(),
got_bitfield: SimpleObservable::new(),
got_block: SimpleObservable::new(),
got_choke: SimpleObservable::new(),
got_have: SimpleObservable::new(),
got_have_all: SimpleObservable::new(),
got_reject: SimpleObservable::new(),
sent_cancel: SimpleObservable::new(),
sent_request: SimpleObservable::new(),
// [deviation: peer_mgr.103]
stats: RefCell::new(tr_swarm_stats::new()),
optimistic_unchoke_time_scaler: 0,
is_running: false,
//|         : manager{ manager_in }
manager: manager_in,
//|         , tor{ tor_in }
tor: tor_in,
//|         , tags_{ {
webseeds: Vec::new(),
peers: Vec::new(),
wishlist_mediator: tr_swarm__WishlistMediator { tor_: null_mut(), swarm_: null_mut() },
wishlist: None,
connectable_pool: BTreeMap::new(),
// [deviation: peer_mgr.500]
optimistic: null_peer_msgs(),
get_client_advertised_port: Box::new(|| tr_port::default()),
tags_: std::array::from_fn(|_| ObserverTag::new()),
pool_is_all_upload_only_: Cell::new(None),
}));
//|               tor_in->done_.observe([this](tr_torrent*, bool) { on_torrent_done(); }),
// SAFETY: this_ptr comes from Box::into_raw above and stays valid until Box::from_raw at the end; tor outlives the swarm, as in upstream
unsafe {
(*this_ptr).wishlist_mediator = tr_swarm__WishlistMediator::new(this_ptr);
// [deviation: peer_mgr.658] the port getter captures the session once at construction (BUG-03), not re-read through the swarm
let session: *mut tr_session = (*tor_in).session;
(*this_ptr).get_client_advertised_port = Box::new(move || (*session).advertisedPeerPort());
(*this_ptr).tags_[0] = (*tor_in).done_.observe(Box::new(move |_: (tr_torrent_id_t, bool)| (*this_ptr).on_torrent_done()));
//|               tor_in->doomed_.observe([this](tr_torrent*) { on_torrent_doomed(); }),
(*this_ptr).tags_[1] = (*tor_in).doomed_.observe(Box::new(move |_: (tr_torrent_id_t,)| (*this_ptr).on_torrent_doomed()));
//|               tor_in->got_bad_piece_.observe([this](tr_torrent*, tr_piece_index_t p) { on_got_bad_piece(p); }),
(*this_ptr).tags_[2] = (*tor_in).got_bad_piece_.observe(Box::new(move |(_, p): (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).on_got_bad_piece(p)));
//|               tor_in->got_metainfo_.observe([this](tr_torrent*) { on_got_metainfo(); }),
(*this_ptr).tags_[3] = (*tor_in).got_metainfo_.observe(Box::new(move |_: (tr_torrent_id_t,)| (*this_ptr).on_got_metainfo()));
//|               tor_in->piece_completed_.observe([this](tr_torrent*, tr_piece_index_t p) { on_piece_completed(p); }),
(*this_ptr).tags_[4] = (*tor_in).piece_completed_.observe(Box::new(move |(_, p): (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).on_piece_completed(p)));
//|               tor_in->started_.observe([this](tr_torrent*) { on_torrent_started(); }),
(*this_ptr).tags_[5] = (*tor_in).started_.observe(Box::new(move |_: (tr_torrent_id_t,)| (*this_ptr).on_torrent_started()));
//|               tor_in->stopped_.observe([this](tr_torrent*) { on_torrent_stopped(); }),
(*this_ptr).tags_[6] = (*tor_in).stopped_.observe(Box::new(move |_: (tr_torrent_id_t,)| (*this_ptr).on_torrent_stopped()));
//|               tor_in->swarm_is_all_upload_only_.observe([this](tr_torrent* /*tor*/) { on_swarm_is_all_upload_only(); }),
(*this_ptr).tags_[7] = (*tor_in).swarm_is_all_upload_only_.observe(Box::new(move |_: (tr_torrent_id_t,)| (*this_ptr).on_swarm_is_all_upload_only()));
//|           } }
//|     {
//|         rebuild_webseeds();
(*this_ptr).rebuild_webseeds();
//|     }
}
// [deviation: peer_mgr.660] tr_swarm::new returns the Box::into_raw pointer without a re-box (BUG-03)
// SAFETY: this_ptr is the single Box::into_raw pointer of this constructor; the swarm is freed only by Box::from_raw in torrent teardown
return this_ptr;
} }
//|
//|     tr_swarm(tr_swarm&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_swarm(tr_swarm const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_swarm& operator=(tr_swarm&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_swarm& operator=(tr_swarm const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_swarm()
//|     {
impl Drop for tr_swarm {
fn drop(&mut self) {
//|         auto const lock = unique_lock();
// [deviation: peer_mgr.601]
// SAFETY: self is the live swarm and the guard holds only the torrent's session mutex pointer, as upstream (D-081, D-097(c))
let lock = unsafe { tr_swarm::unique_lock(self) };
//|         TR_ASSERT(!is_running);
TR_ASSERT!(!self.is_running);
//|         TR_ASSERT(std::empty(peers));
TR_ASSERT!(self.peers.is_empty());
//|     }
} }
//|
//|     [[nodiscard]] uint16_t count_active_webseeds(uint64_t now) const noexcept
//|     {
impl tr_swarm {
pub fn count_active_webseeds(&self, now: u64) -> u16 {
//|         if (!tor->is_running() || tor->is_done())
//|         {
// SAFETY: tor is live for the swarm's lifetime, as in upstream
if unsafe { !(*self.tor).is_running() || (*self.tor).is_done() } {
//|             return {};
return 0;
//|         }
}
//|
//|         return std::count_if(
//|             std::begin(webseeds),
//|             std::end(webseeds),
//|             [&now](auto const& webseed) { return webseed->get_piece_speed(now, TR_DOWN).base_quantity() != 0U; });
return self.webseeds.iter().filter(|webseed| webseed.as_ref().unwrap().get_piece_speed(now, TR_DOWN).base_quantity() != 0).count() as u16;
//|     }
} }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto peerCount() const noexcept
// [no-equivalent: C++ language-version macro]
//|     {
impl tr_swarm {
pub fn peerCount(&self) -> usize {
//|         return std::size(peers);
return self.peers.len();
//|     }
} }
//|
//|     void remove_peer(std::shared_ptr<tr_peerMsgs> const& peer)
//|     {
impl tr_swarm {
pub fn remove_peer(&mut self, peer: &shim::SharedPtr<dyn tr_peerMsgs__virtual>) {
//|         auto const lock = unique_lock();
// [deviation: peer_mgr.601]
// SAFETY: self is the live swarm and the guard holds only the torrent's session mutex pointer, as upstream (D-081, D-097(c))
let lock = unsafe { tr_swarm::unique_lock(self) };
//|
//|         peer_disconnect.emit(tor, peer->has(), peer->active_requests);
// SAFETY: peer is a live peer of this swarm, as in upstream
unsafe { self.peer_disconnect.emit((self.tor, (*peer.get_unsized()).has() as *const tr_bitfield, &(*peer.get_unsized()).base_peer_msgs_mut().base.active_requests as *const tr_bitfield)); }
//|
//|         auto const& peer_info = peer->peer_info;
// SAFETY: peer is a live peer of this swarm, as in upstream
let peer_info = unsafe { &(*peer.get_unsized()).base_peer_msgs_mut().peer_info };
//|         TR_ASSERT(peer_info);
TR_ASSERT!(peer_info.is_some());
//|
//|         --stats.peer_count;
{
let n = self.stats.borrow().peer_count;
self.stats.borrow_mut().peer_count = n.wrapping_sub(1);
}
//|         --stats.peer_from_count[peer_info->from_first()];
// SAFETY: peer_info is a live peer info of this swarm, as in upstream
let from_first = unsafe { (*peer_info.get()).from_first() };
{
let i = from_first.0 as usize;
let n = self.stats.borrow().peer_from_count[i];
self.stats.borrow_mut().peer_from_count[i] = n.wrapping_sub(1);
}
//|
//|         if (auto iter = std::find(std::begin(peers), std::end(peers), peer); iter != std::end(peers))
//|         {
{
let iter = self.peers.iter().position(|e| *e == *peer).unwrap_or(self.peers.len());
if iter != self.peers.len() {
//|             peers.erase(iter);
self.peers.remove(iter);
//|             TR_ASSERT(stats.peer_count == peerCount());
TR_ASSERT!(self.stats.borrow().peer_count as usize == self.peerCount());
//|         }
} }
//|     }
} }
//|
//|     void remove_all_peers()
//|     {
impl tr_swarm {
pub fn remove_all_peers(&mut self) {
//|         auto tmp = Peers{};
let mut tmp: tr_swarm__Peers = Vec::new();
//|         std::swap(tmp, peers);
std::mem::swap(&mut tmp, &mut self.peers);
//|         for (auto const& peer : tmp)
//|         {
for peer in tmp.iter() {
//|             remove_peer(peer);
self.remove_peer(peer);
//|         }
}
//|
//|         TR_ASSERT(stats.peer_count == 0);
TR_ASSERT!(self.stats.borrow().peer_count == 0);
//|     }
} }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto is_all_upload_only() const noexcept
// [no-equivalent: C++ language-version macro]
//|     {
impl tr_swarm {
pub fn is_all_upload_only(&self) -> bool {
//|         if (!pool_is_all_upload_only_)
//|         {
if self.pool_is_all_upload_only_.get().is_none() {
//|             pool_is_all_upload_only_ = std::all_of(
//|                 std::begin(connectable_pool),
//|                 std::end(connectable_pool),
//|                 [](auto const& key_val) { return key_val.second->is_upload_only(); });
// SAFETY: pool entries are live peer infos owned by the pool, as in upstream
self.pool_is_all_upload_only_.set(Some(self.connectable_pool.values().all(|key_val| unsafe { (*key_val.get()).is_upload_only() })));
//|         }
}
//|
//|         return *pool_is_all_upload_only_;
return self.pool_is_all_upload_only_.get().unwrap();
//|     }
} }
//|
//|     [[nodiscard]] std::shared_ptr<tr_peer_info> get_existing_peer_info(tr_socket_address const& socket_address) const noexcept
//|     {
impl tr_swarm {
pub fn get_existing_peer_info(&self, socket_address: &tr_socket_address) -> shim::SharedPtr<tr_peer_info> {
//|         if (auto it = connectable_pool.find(socket_address); it != std::end(connectable_pool))
//|         {
{
let it = self.connectable_pool.get(socket_address);
if it.is_some() {
//|             return it->second;
return it.unwrap().clone();
//|         }
} }
//|
//|         return {};
return shim::SharedPtr::null();
//|     }
} }
//|
//|     std::shared_ptr<tr_peer_info> ensure_info_exists(
//|         tr_socket_address const& socket_address,
//|         uint8_t const flags,
//|         tr_peer_from const from)
//|     {
impl tr_swarm {
pub fn ensure_info_exists(&mut self, socket_address: &tr_socket_address, flags: u8, from: tr_peer_from) -> shim::SharedPtr<tr_peer_info> {
//|         TR_ASSERT(socket_address.is_valid());
TR_ASSERT!(socket_address.is_valid());
//|         TR_ASSERT(from < TR_PEER_FROM_N_TYPES);
TR_ASSERT!(from < TR_PEER_FROM_N_TYPES);
//|
//|         auto peer_info = get_existing_peer_info(socket_address);
let mut peer_info = self.get_existing_peer_info(socket_address);
//|         if (peer_info)
//|         {
if peer_info.is_some() {
//|             peer_info->found_at(from);
// SAFETY: peer_info is a live peer info of this swarm, as in upstream
unsafe { (*peer_info.get()).found_at(from); }
//|             peer_info->set_pex_flags(flags);
// SAFETY: peer_info is a live peer info of this swarm, as in upstream
unsafe { (*peer_info.get()).set_pex_flags(flags); }
//|         }
}
//|         else
//|         {
else {
//|             peer_info = connectable_pool
//|                             .try_emplace(
//|                                 socket_address,
//|                                 std::make_shared<tr_peer_info>(
//|                                     socket_address,
//|                                     flags,
//|                                     from,
//|                                     tor->session->global_address(socket_address.address().type).value_or(tr_address{}),
//|                                     get_client_advertised_port))
//|                             .first->second;
// [gap: std::function copy]
// [deviation: peer_mgr.659] add_peer captures the session, not the swarm (BUG-03)
// SAFETY: tor and its session outlive this swarm, as in upstream; the session is captured once, not re-read through the swarm
let session: *mut tr_session = unsafe { (*self.tor).session };
// SAFETY: the session outlives the swarm and so this closure, as in upstream
let advertised_port: Box<dyn FnMut() -> tr_port> = Box::new(move || unsafe { (*session).advertisedPeerPort() });
// SAFETY: tor and its session outlive this call, as in upstream
let global_address = unsafe { (*(*self.tor).session).global_address(socket_address.address().r#type) };
let new_info = shim::make_shared(tr_peer_info::new(socket_address.clone(), flags, from, global_address.unwrap_or(tr_address::new()), advertised_port));
peer_info = self.connectable_pool.entry(socket_address.clone()).or_insert(new_info).clone();
//|             ++stats.known_peer_from_count[from];
{
let i = from.0 as usize;
let n = self.stats.borrow().known_peer_from_count[i];
self.stats.borrow_mut().known_peer_from_count[i] = n.saturating_add(1);
}
//|         }
}
//|
//|         mark_all_upload_only_flag_dirty();
self.mark_all_upload_only_flag_dirty();
//|
//|         return peer_info;
return peer_info;
//|     }
} }
//|
//|     static void peer_callback_bt(tr_peerMsgs* const msgs, tr_peer_event const& event, void* const vs)
//|     {
impl tr_swarm {
pub fn peer_callback_bt(msgs: *mut dyn tr_peerMsgs__virtual, event: &tr_peer_event, vs: *mut c_void) {
// SAFETY: msgs and vs are the live peer and swarm handed to this callback by peer-msgs, as in upstream
unsafe {
//|         TR_ASSERT(msgs != nullptr);
TR_ASSERT!(!msgs.is_null());
//|         auto* s = static_cast<tr_swarm*>(vs);
let s: *mut tr_swarm = vs as *mut tr_swarm;
//|         TR_ASSERT(msgs->swarm == s);
TR_ASSERT!((*msgs).base_peer_msgs_mut().base.swarm == s);
//|         auto const lock = s->unique_lock();
// [deviation: peer_mgr.601]
let lock = tr_swarm::unique_lock(s);
//|
//|         switch (event.type)
//|         {
match event.r#type {
//|         case tr_peer_event::Type::ClientSentCancel:
//|             {
tr_peer_event__Type::ClientSentCancel => {
//|                 auto* const tor = s->tor;
let tor = (*s).tor;
//|                 auto const loc = tor->piece_loc(event.pieceIndex, event.offset);
let loc = (*tor).piece_loc(event.pieceIndex, event.offset, 0);
//|                 s->sent_cancel.emit(tor, msgs, loc.block);
(*s).sent_cancel.emit((tor, &mut (*msgs).base_peer_msgs_mut().base as *mut tr_peer, loc.block));
//|             }
}
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|
//|         case tr_peer_event::Type::ClientSentPieceData:
//|             {
tr_peer_event__Type::ClientSentPieceData => {
//|                 auto* const tor = s->tor;
let tor = (*s).tor;
//|
//|                 tor->bytes_uploaded_ += event.length;
(*tor).bytes_uploaded_.operator_add_assign(event.length as u64);
//|                 tr_announcerAddBytes(tor, TR_ANN_UP, event.length);
tr_announcerAddBytes(tor, TR_ANN_UP as i32, event.length);
//|                 tor->set_date_active(tr_time());
(*tor).set_date_active(tr_time());
//|                 tor->session->add_uploaded(event.length);
(*(*tor).session).add_uploaded(event.length);
//|             }
}
//|
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
//|
//|         case tr_peer_event::Type::ClientGotPieceData:
tr_peer_event__Type::ClientGotPieceData => {
//|             on_client_got_piece_data(s->tor, event.length, tr_time());
Self::on_client_got_piece_data((*s).tor, event.length, tr_time());
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotHave:
tr_peer_event__Type::ClientGotHave => {
//|             s->got_have.emit(s->tor, event.pieceIndex);
(*s).got_have.emit(((*s).tor, event.pieceIndex));
//|             s->mark_all_upload_only_flag_dirty();
(*s).mark_all_upload_only_flag_dirty();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotHaveAll:
tr_peer_event__Type::ClientGotHaveAll => {
//|             s->got_have_all.emit(s->tor);
(*s).got_have_all.emit(((*s).tor,));
//|             s->mark_all_upload_only_flag_dirty();
(*s).mark_all_upload_only_flag_dirty();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotHaveNone:
tr_peer_event__Type::ClientGotHaveNone => {
//|             s->mark_all_upload_only_flag_dirty();
(*s).mark_all_upload_only_flag_dirty();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotBitfield:
tr_peer_event__Type::ClientGotBitfield => {
//|             s->got_bitfield.emit(s->tor, msgs->has());
(*s).got_bitfield.emit(((*s).tor, (*msgs).has() as *const tr_bitfield));
//|             s->mark_all_upload_only_flag_dirty();
(*s).mark_all_upload_only_flag_dirty();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotChoke:
tr_peer_event__Type::ClientGotChoke => {
//|             s->got_choke.emit(s->tor, msgs->active_requests);
(*s).got_choke.emit(((*s).tor, &(*msgs).base_peer_msgs_mut().base.active_requests as *const tr_bitfield));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotPort:
tr_peer_event__Type::ClientGotPort => {
//|             // We have 2 cases:
//|             // 1. We don't know the listening port of this peer (i.e. incoming connection and first time ClientGotPort)
//|             // 2. We got a new listening port from a known peer
//|             if (auto const& info = msgs->peer_info;
//|                 !std::empty(event.port) && info && (std::empty(info->listen_port()) || info->listen_port() != event.port))
//|             {
{
let info = &(*msgs).base_peer_msgs_mut().peer_info;
if !event.port.empty() && info.is_some() && ((*info.get()).listen_port().empty() || (*info.get()).listen_port() != event.port) {
//|                 s->on_got_port(msgs, event);
(*s).on_got_port(msgs, event);
//|             }
}
}
//|
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotSuggest:
//|         case tr_peer_event::Type::ClientGotAllowedFast:
tr_peer_event__Type::ClientGotSuggest | tr_peer_event__Type::ClientGotAllowedFast => {
//|             // not currently supported
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::Error:
tr_peer_event__Type::Error => {
//|             if (event.err == ERANGE || event.err == EMSGSIZE || event.err == ENOTCONN)
//|             {
if event.err == libc::ERANGE || event.err == libc::EMSGSIZE || event.err == libc::ENOTCONN {
//|                 // some protocol error from the peer
//|                 msgs->disconnect_soon();
(*msgs).base_peer_msgs_mut().disconnect_soon();
//|                 tr_logAddDebugSwarm(
//|                     s,
//|                     fmt::format(
//|                         "setting {} is_disconnecting_ flag because we got [({}) {}]",
//|                         msgs->display_name(),
//|                         event.err,
//|                         tr_strerror(event.err)));
// [deviation: peer_mgr.101]
tr_logAddDebugSwarm!(&*s, bformat!("setting {} is_disconnecting_ flag because we got [({}) {}]", shim::B(&(*msgs).display_name()), event.err, shim::B(&tr_strerror(event.err))));
//|             }
}
//|             else
//|             {
else {
//|                 tr_logAddDebugSwarm(s, fmt::format("unhandled error: ({}) {}", event.err, tr_strerror(event.err)));
// [deviation: peer_mgr.102]
tr_logAddDebugSwarm!(&*s, bformat!("unhandled error: ({}) {}", event.err, shim::B(&tr_strerror(event.err))));
//|             }
}
//|
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         default:
_ => {
//|             peer_callback_common(msgs, event, s);
Self::peer_callback_common(msgs, event, s);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
}
//|     }
} } }
//|
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const& /*bitfield*/, tr_bitfield const& /*active requests*/>
//|         peer_disconnect;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&> got_bitfield;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t> got_block;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&> got_choke;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> got_have;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*> got_have_all;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t> got_reject;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t> sent_cancel;
// [no-equivalent: field; see struct tr_swarm below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t> sent_request;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     mutable tr_swarm_stats stats = {};
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     uint8_t optimistic_unchoke_time_scaler = 0;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     bool is_running = false;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     tr_peerMgr* const manager;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     tr_torrent* const tor;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     std::vector<std::unique_ptr<tr_webseed>> webseeds;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     Peers peers;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     // depends-on: tor
//|     WishlistMediator wishlist_mediator{ *this };
// [no-equivalent: field; see struct tr_swarm below]
//|     std::unique_ptr<Wishlist> wishlist;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     Pool connectable_pool;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     tr_peerMsgs* optimistic = nullptr; /* the optimistic peer, or nullptr if none */
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     std::function<tr_port()> const get_client_advertised_port = [this]
//|     {
//|         return tor->session->advertisedPeerPort();
//|     };
// [no-equivalent: field; see struct tr_swarm below]
//|
//| private:
// [no-equivalent: access specifier]
//|     void rebuild_webseeds()
//|     {
impl tr_swarm {
pub fn rebuild_webseeds(&mut self) {
//|         auto const n = tor->webseed_count();
// SAFETY: tor is live for the swarm's lifetime, as in upstream
let n: usize = unsafe { (*self.tor).webseed_count() };
//|
//|         webseeds.clear();
self.webseeds.clear();
//|         webseeds.reserve(n);
self.webseeds.reserve(n);
//|         for (size_t i = 0; i < n; ++i)
//|         {
{
let mut i: usize = 0;
while i < n {
//|             webseeds.emplace_back(tr_webseed::create(*tor, tor->webseed(i), &tr_swarm::peer_callback_webseed, this));
    // SAFETY: self.tor is the torrent that owns this swarm and outlives it, as upstream.
    let url: &[u8] = unsafe { (*self.tor).webseed(i) };
    let this_ptr: *mut c_void = self as *mut Self as *mut c_void;
    // [deviation: peer_mgr.664] the raw torrent pointer is passed to webseed create, not a &mut reborrow (BUG-42)
    // SAFETY: self.tor is the live torrent that owns this swarm; create initialises through the raw pointer, as upstream
    let webseed = tr_webseed::create(self.tor, url, Some(tr_swarm::peer_callback_webseed), this_ptr);
    self.webseeds.push(webseed);
//|         }
i += 1;
} }
//|         webseeds.shrink_to_fit();
self.webseeds.shrink_to_fit();
//|
//|         stats.active_webseed_count = 0;
self.stats.borrow_mut().active_webseed_count = 0;
//|     }
} }
//|
//|     void add_strike(tr_peer* peer) const
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn add_strike(&self, peer: *mut dyn tr_peer__virtual) {
// SAFETY: peer is a live peer of this swarm, as in upstream
unsafe {
//|         tr_logAddTraceSwarm(
//|             this,
//|             fmt::format("increasing peer {} strike count to {}", peer->display_name(), peer->strikes + 1));
// [deviation: peer_mgr.150]
tr_logAddTraceSwarm!(self, bformat!("increasing peer {} strike count to {}", shim::B(&(*peer).display_name()), (*peer).base_mut().strikes as i32 + 1));
//|
//|         if (++peer->strikes >= MaxBadPiecesPerPeer)
//|         {
(*peer).base_mut().strikes = (*peer).base_mut().strikes.wrapping_add(1);
if ((*peer).base_mut().strikes as u32) >= Self::MaxBadPiecesPerPeer {
//|             peer->ban();
    (*peer).ban();
//|             tr_logAddTraceSwarm(this, fmt::format("banning peer {}", peer->display_name()));
    // [deviation: peer_mgr.151]
    tr_logAddTraceSwarm!(self, bformat!("banning peer {}", shim::B(&(*peer).display_name())));
//|         }
}
//|     }
} } }
//|
//|     void stop()
//|     {
impl tr_swarm {
pub fn stop(&mut self) {
//|         auto const lock = unique_lock();
// [deviation: peer_mgr.601]
// SAFETY: self is the live swarm and the guard holds only the torrent's session mutex pointer, as upstream (D-081, D-097(c))
let lock = unsafe { tr_swarm::unique_lock(self) };
//|
//|         is_running = false;
self.is_running = false;
//|         remove_all_peers();
self.remove_all_peers();
//|         wishlist.reset();
self.wishlist = None;
//|         for (auto& [sockaddr, peer_info] : connectable_pool)
//|         {
for peer_info in self.connectable_pool.values() {
//|             peer_info->destroy_handshake();
    // SAFETY: pool entries are live peer infos owned by the pool, as in upstream
    unsafe { (*peer_info.get()).destroy_handshake() };
//|         }
}
//|     }
} }
//|
//|     static void maybe_send_cancel_request(tr_peer* peer, tr_block_index_t block, tr_peer const* muted)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn maybe_send_cancel_request(peer: Option<&mut dyn tr_peer__virtual>, block: tr_block_index_t, muted: *const dyn tr_peer__virtual) {
//|         if (peer != nullptr && peer != muted)
//|         {
if let Some(peer) = peer {
    // [deviation: peer_mgr.501]
    if !std::ptr::addr_eq(peer as *const dyn tr_peer__virtual, muted) {
//|             peer->maybe_cancel_block_request(block);
        peer.maybe_cancel_block_request(block);
//|         }
} }
//|     }
} }
//|
//|     void cancel_all_requests_for_block(tr_block_index_t block, tr_peer const* no_notify)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn cancel_all_requests_for_block(&mut self, block: tr_block_index_t, no_notify: *const dyn tr_peer__virtual) {
//|         for (auto const& peer : peers)
//|         {
for peer in self.peers.iter() {
//|             maybe_send_cancel_request(peer.get(), block, no_notify);
    let peer_ptr: *mut dyn tr_peerMsgs__virtual = peer.get_unsized();
    // SAFETY: peer_ptr is a live peer of this swarm, as in upstream; a null pointer is passed on as None
    let peer_base: Option<&mut dyn tr_peer__virtual> = if peer_ptr.is_null() { None } else { Some(unsafe { &mut *(peer_ptr as *mut dyn tr_peer__virtual) }) };
    Self::maybe_send_cancel_request(peer_base, block, no_notify);
//|         }
}
//|     }
} }
//|
//|     void mark_all_upload_only_flag_dirty() noexcept
//|     {
impl tr_swarm {
pub fn mark_all_upload_only_flag_dirty(&self) {
//|         pool_is_all_upload_only_.reset();
self.pool_is_all_upload_only_.set(None);
//|     }
} }
//|
//|     void on_torrent_doomed()
//|     {
impl tr_swarm {
pub fn on_torrent_doomed(&mut self) {
//|         auto const lock = unique_lock();
// [deviation: peer_mgr.601]
// SAFETY: self is the live swarm and the guard holds only the torrent's session mutex pointer, as upstream (D-081, D-097(c))
let lock = unsafe { tr_swarm::unique_lock(self) };
//|         stop();
self.stop();
//|         tor->swarm = nullptr;
// SAFETY: tor is live for the swarm's lifetime, as in upstream
unsafe { (*self.tor).swarm = null_mut(); }
//|         delete this;
// [deviation: peer_mgr.153] [deviation: peer_mgr.657] the swarm is NOT freed here: it is still inside the doomed_ emit; freeTorrent drops it after the emit returns (BUG-01)
//|     }
} }
//|
//|     void on_torrent_done()
//|     {
impl tr_swarm {
pub fn on_torrent_done(&mut self) {
//|         std::for_each(std::begin(peers), std::end(peers), [](auto const& peer) { peer->set_interested(false); });
for peer in self.peers.iter() {
    // SAFETY: peer is a live peer of this swarm, as in upstream
    unsafe { (*peer.get_unsized()).set_interested(false) };
}
//|         wishlist.reset();
self.wishlist = None;
//|     }
} }
//|
//|     void on_swarm_is_all_upload_only()
//|     {
impl tr_swarm {
pub fn on_swarm_is_all_upload_only(&mut self) {
//|         auto const lock = unique_lock();
// [deviation: peer_mgr.601]
// SAFETY: self is the live swarm and the guard holds only the torrent's session mutex pointer, as upstream (D-081, D-097(c))
let lock = unsafe { tr_swarm::unique_lock(self) };
//|
//|         for (auto const& [socket_address, peer_info] : connectable_pool)
//|         {
for peer_info in self.connectable_pool.values() {
//|             peer_info->set_upload_only();
    // SAFETY: pool entries are live peer infos owned by the pool, as in upstream
    unsafe { (*peer_info.get()).set_upload_only(true) };
//|         }
}
//|
//|         mark_all_upload_only_flag_dirty();
self.mark_all_upload_only_flag_dirty();
//|     }
} }
//|
//|     void on_piece_completed(tr_piece_index_t piece)
//|     {
impl tr_swarm {
pub fn on_piece_completed(&mut self, piece: tr_piece_index_t) {
//|         bool piece_came_from_peers = false;
let mut piece_came_from_peers = false;
//|
//|         for (auto const& peer : peers)
//|         {
for peer in self.peers.iter() {
//|             // notify the peer that we now have this piece
//|             peer->on_piece_completed(piece);
    // SAFETY: peer is a live peer of this swarm, as in upstream
    unsafe { (*peer.get_unsized()).on_piece_completed(piece) };
//|
//|             if (!piece_came_from_peers)
//|             {
    if !piece_came_from_peers {
//|                 piece_came_from_peers = peer->blame.test(piece);
        // SAFETY: peer is a live peer of this swarm, as in upstream
        piece_came_from_peers = unsafe { (*peer.get_unsized()).base_peer_msgs_mut().base.blame.test(piece as usize) };
//|             }
    }
//|         }
}
//|
//|         if (piece_came_from_peers) /* webseed downloads don't belong in announce totals */
//|         {
if piece_came_from_peers {
//|             tr_announcerAddBytes(tor, TR_ANN_DOWN, tor->piece_size(piece));
    // SAFETY: tor is live for the swarm's lifetime, as in upstream
    unsafe { tr_announcerAddBytes(self.tor, TR_ANN_DOWN as i32, (*self.tor).piece_size__2(piece)); }
//|         }
}
//|     }
} }
//|
//|     void on_got_bad_piece(tr_piece_index_t piece)
//|     {
impl tr_swarm {
pub fn on_got_bad_piece(&mut self, piece: tr_piece_index_t) {
// the swarm is reached only through this raw pointer from here on, so the webseed loop's `iter_mut` does not pop it (D-070..D-072)
// [deviation: peer_mgr.155]
let this: *mut tr_swarm = self as *mut tr_swarm;
//|         auto const maybe_add_strike = [this, piece](tr_peer* const peer)
//|         {
let maybe_add_strike = move |peer: *mut dyn tr_peer__virtual| {
//|             if (peer->blame.test(piece))
//|             {
    // SAFETY: peer is a live peer or webseed of this swarm, and this is the live swarm, as in upstream
    unsafe {
    if (*peer).base_mut().blame.test(piece as usize) {
//|                 tr_logAddTraceSwarm(
//|                     this,
//|                     fmt::format(
//|                         "peer {} contributed to corrupt piece ({}); now has {} strikes",
//|                         peer->display_name(),
//|                         piece,
//|                         peer->strikes + 1));
        // [deviation: peer_mgr.152]
        tr_logAddTraceSwarm!(&*this, bformat!("peer {} contributed to corrupt piece ({}); now has {} strikes", shim::B(&(*peer).display_name()), piece, (*peer).base_mut().strikes as i32 + 1));
//|                 add_strike(peer);
        (*this).add_strike(peer);
//|             }
    }
    }
//|         };
};
//|
//|         auto const byte_count = tor->piece_size(piece);
// SAFETY: tor is live for the swarm's lifetime, as in upstream
let byte_count: u32 = unsafe { (*(*this).tor).piece_size__2(piece) };
//|
//|         for (auto const& peer : peers)
//|         {
// SAFETY: this is the live swarm and no other reference to its peers is live, as in upstream
for peer in unsafe { (*this).peers.iter() } {
//|             maybe_add_strike(peer.get());
    // SAFETY: peer is a live peer of this swarm, as in upstream
    let peer_base: *mut dyn tr_peer__virtual = unsafe { peer.get_unsized() as *mut dyn tr_peer__virtual };
    maybe_add_strike(peer_base);
//|         }
}
//|
//|         for (auto& webseed : webseeds)
//|         {
// SAFETY: this is the live swarm and its peers are not borrowed here, so the webseeds are reached through the raw pointer only, as in upstream
for webseed in unsafe { (*this).webseeds.iter_mut() } {
//|             maybe_add_strike(webseed.get());
    let webseed_base: *mut dyn tr_peer__virtual = &mut **webseed.as_mut().unwrap() as *mut dyn tr_webseed__virtual as *mut dyn tr_peer__virtual;
    maybe_add_strike(webseed_base);
//|         }
}
//|
//|         tr_announcerAddBytes(tor, TR_ANN_CORRUPT, byte_count);
// SAFETY: tor is live for the swarm's lifetime, as in upstream
unsafe { tr_announcerAddBytes((*this).tor, TR_ANN_CORRUPT as i32, byte_count); }
//|     }
} }
//|
//|     void on_got_metainfo()
//|     {
impl tr_swarm {
pub fn on_got_metainfo(&mut self) {
//|         // the webseed list may have changed...
//|         rebuild_webseeds();
self.rebuild_webseeds();
//|
//|         for (auto const& peer : peers)
//|         {
for peer in self.peers.iter() {
//|             peer->on_torrent_got_metainfo();
    // SAFETY: peer is a live peer of this swarm, as in upstream
    unsafe { (*peer.get_unsized()).on_torrent_got_metainfo() };
//|         }
}
//|     }
} }
//|
//|     void on_torrent_started();
// [no-equivalent: declaration; definition in source section]
//|     void on_torrent_stopped();
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     static void peer_callback_webseed(tr_peer* const peer, tr_peer_event const& event, void* const vs)
//|     {
//|         TR_ASSERT(peer != nullptr);
//|         auto* s = static_cast<tr_swarm*>(vs);
impl tr_swarm {
pub fn peer_callback_webseed(peer: *mut dyn tr_peer__virtual, event: &tr_peer_event, vs: *mut c_void) {
TR_ASSERT!(!peer.is_null());
// SAFETY: vs is the live swarm handed to this callback at registration, as in upstream
unsafe {
let s: *mut tr_swarm = vs as *mut tr_swarm;
//|         auto const lock = s->unique_lock();
// [deviation: peer_mgr.601]
let lock = tr_swarm::unique_lock(s);
//|
//|         switch (event.type)
//|         {
match event.r#type {
//|         case tr_peer_event::Type::ClientGotPieceData:
tr_peer_event__Type::ClientGotPieceData => {
//|             on_client_got_piece_data(s->tor, event.length, tr_time());
Self::on_client_got_piece_data((*s).tor, event.length, tr_time());
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         default:
//|             peer_callback_common(peer, event, s);
_ => {
Self::peer_callback_common(peer, event, s);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
}
//|     }
}
} }
//|
//|     static void peer_callback_common(tr_peer* const peer, tr_peer_event const& event, tr_swarm* const s)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn peer_callback_common(peer: *mut dyn tr_peer__virtual, event: &tr_peer_event, s: *mut tr_swarm) {
// SAFETY: s is the live swarm handed to this callback, and peer is a live peer of it, as in upstream
unsafe {
//|         switch (event.type)
//|         {
match event.r#type {
//|         case tr_peer_event::Type::ClientSentRequest:
tr_peer_event__Type::ClientSentRequest => {
//|             {
//|                 auto* const tor = s->tor;
let tor = (*s).tor;
//|                 auto const loc_begin = tor->piece_loc(event.pieceIndex, event.offset);
let loc_begin = (*tor).piece_loc(event.pieceIndex, event.offset, 0);
//|                 auto const loc_end = tor->piece_loc(event.pieceIndex, event.offset, event.length);
let loc_end = (*tor).piece_loc(event.pieceIndex, event.offset, event.length);
//|                 s->sent_request.emit(tor, peer, { loc_begin.block, loc_end.block });
(*s).sent_request.emit((tor, (*peer).base_mut() as *mut tr_peer, tr_block_span_t { begin: loc_begin.block, end: loc_end.block }));
//|             }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotRej:
tr_peer_event__Type::ClientGotRej => {
//|             {
//|                 auto* const tor = s->tor;
let tor = (*s).tor;
//|                 auto const loc = tor->piece_loc(event.pieceIndex, event.offset);
let loc = (*tor).piece_loc(event.pieceIndex, event.offset, 0);
//|                 s->got_reject.emit(tor, peer, loc.block);
(*s).got_reject.emit((tor, (*peer).base_mut() as *mut tr_peer, loc.block));
//|             }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotBlock:
tr_peer_event__Type::ClientGotBlock => {
//|             {
//|                 auto* const tor = s->tor;
let tor = (*s).tor;
//|                 auto const loc = tor->piece_loc(event.pieceIndex, event.offset);
let loc = (*tor).piece_loc(event.pieceIndex, event.offset, 0);
//|                 s->cancel_all_requests_for_block(loc.block, peer);
(*s).cancel_all_requests_for_block(loc.block, peer);
//|                 peer->blocks_sent_to_client.add(tr_time(), 1);
(*peer).base_mut().blocks_sent_to_client.add(tr_time(), 1);
//|                 peer->blame.set(loc.piece);
(*peer).base_mut().blame.set(loc.piece as usize, true);
//|                 s->got_block.emit(tor, loc.block); // put this line before calling tr_torrent callback
(*s).got_block.emit((tor, loc.block));
//|                 tor->on_block_received(loc.block);
(*tor).on_block_received_queued(loc.block);
// [deviation: torrent.590] BUG-11c: the call-scoped `&mut` is gone; the torrent's queued signals are emitted now (hunk outside the subscribers: named in the fixer note)
tr_torrent::emit_pending_signals(tor);
//|             }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         default:
_ => {
//|             TR_ASSERT_MSG(false, "This should be unreachable code");
TR_ASSERT_MSG!(false, b"This should be unreachable code");
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
}
//|     }
} } }
//|
//|     static void on_client_got_piece_data(tr_torrent* const tor, uint32_t const sent_length, time_t const now)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn on_client_got_piece_data(tor: *mut tr_torrent, sent_length: u32, now: i64) {
// SAFETY: tor is the live torrent of the swarm that raised this, as in upstream
unsafe {
//|         tor->bytes_downloaded_ += sent_length;
(*tor).bytes_downloaded_.operator_add_assign(sent_length as u64);
//|         tor->set_date_active(now);
(*tor).set_date_active(now);
//|         tor->session->add_downloaded(sent_length);
(*(*tor).session).add_downloaded(sent_length);
//|     }
} } }
//|
//|     void on_got_port(tr_peerMsgs* const msgs, tr_peer_event const& event)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn on_got_port(&mut self, msgs: *mut dyn tr_peerMsgs__virtual, event: &tr_peer_event) {
'exit: {
// SAFETY: msgs is the live peer that raised this event, as in upstream
unsafe {
//|         auto info_this = msgs->peer_info;
let info_this: shim::SharedPtr<tr_peer_info> = (*msgs).base_peer_msgs_mut().peer_info.clone();
//|         TR_ASSERT(info_this->is_connected());
TR_ASSERT!((*info_this.get()).is_connected());
//|         TR_ASSERT(info_this->listen_port() != event.port);
TR_ASSERT!((*info_this.get()).listen_port() != event.port);
//|
//|         // we already know about this peer
//|         if (auto it_that = connectable_pool.find({ info_this->listen_address(), event.port });
//|             it_that != std::end(connectable_pool))
// we already know about this peer
let key: tr_socket_address = tr_socket_address::new__2((*info_this.get()).listen_address(), event.port);
if let Some(it_that) = self.connectable_pool.get(&key) {
//|         {
//|             auto const info_that = it_that->second;
let info_that: shim::SharedPtr<tr_peer_info> = it_that.clone();
//|             TR_ASSERT(it_that->first == info_that->listen_socket_address());
TR_ASSERT!(key.operator_eq((*info_that.get()).listen_socket_address()));
//|             TR_ASSERT(it_that->first.address() == info_this->listen_address());
TR_ASSERT!(key.address() == (*info_this.get()).listen_address());
//|             TR_ASSERT(it_that->first.port() != info_this->listen_port());
TR_ASSERT!(key.port() != (*info_this.get()).listen_port());
//|
//|             // if there is an existing connection to this peer, keep the better one
//|             if (info_that->is_connected() && on_got_port_duplicate_connection(msgs, info_that))
//|             {
if (*info_that.get()).is_connected() && self.on_got_port_duplicate_connection(msgs, info_that.clone()) {
//|                 goto EXIT; // NOLINT cppcoreguidelines-avoid-goto
break 'exit;
//|             }
}
//|
//|             // merge the peer info objects
//|             info_this->merge(*info_that);
(*info_this.get()).merge(&mut *info_that.get());
//|
//|             // info_that will be replaced by info_this later, so decrement stat
//|             --stats.known_peer_from_count[info_that->from_first()];
{
let i = (*info_that.get()).from_first().0 as usize;
let n = self.stats.borrow().known_peer_from_count[i];
self.stats.borrow_mut().known_peer_from_count[i] = n.wrapping_sub(1);
}
//|         }
}
//|
//|         // erase the old peer info entry
//|         stats.known_peer_from_count[info_this->from_first()] -= connectable_pool.erase(info_this->listen_socket_address());
let erased: u16 = self.connectable_pool.remove((*info_this.get()).listen_socket_address()).is_some() as u16;
{
let i = (*info_this.get()).from_first().0 as usize;
let n = self.stats.borrow().known_peer_from_count[i];
self.stats.borrow_mut().known_peer_from_count[i] = n.wrapping_sub(erased);
}
//|
//|         // set new listen port
//|         info_this->set_listen_port(event.port);
(*info_this.get()).set_listen_port(event.port);
//|
//|         // insert or replace the peer info ptr at the target location
//|         ++stats.known_peer_from_count[info_this->from_first()];
{
let i = (*info_this.get()).from_first().0 as usize;
let n = self.stats.borrow().known_peer_from_count[i];
self.stats.borrow_mut().known_peer_from_count[i] = n.saturating_add(1);
}
//|         connectable_pool.insert_or_assign(info_this->listen_socket_address(), std::move(info_this));
self.connectable_pool.insert((*info_this.get()).listen_socket_address().clone(), info_this);
//|
//| EXIT:
// [no-equivalent: label EXIT; see labelled block 'exit above]
}
}
//|         mark_all_upload_only_flag_dirty();
self.mark_all_upload_only_flag_dirty();
//|     }
}
}
//|
//|     bool on_got_port_duplicate_connection(tr_peerMsgs* const msgs, std::shared_ptr<tr_peer_info> info_that)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn on_got_port_duplicate_connection(&mut self, msgs: *mut dyn tr_peerMsgs__virtual, info_that: shim::SharedPtr<tr_peer_info>) -> bool {
// SAFETY: msgs is the live peer that raised this event, as in upstream
unsafe {
//|         auto const info_this = msgs->peer_info;
let info_this: shim::SharedPtr<tr_peer_info> = (*msgs).base_peer_msgs_mut().peer_info.clone();
//|
//|         TR_ASSERT(info_that->is_connected());
TR_ASSERT!((*info_that.get()).is_connected());
//|
//|         if (CompareAtomsByUsefulness(*info_this, *info_that))
//|         {
if CompareAtomsByUsefulness.operator_call(&*info_this.get(), &*info_that.get()) {
//|             auto const it = std::find_if(
//|                 std::begin(peers),
//|                 std::end(peers),
//|                 [&info_that](auto const& peer) { return peer->peer_info == info_that; });
let it = self.peers.iter().find(|peer| (*peer.get_unsized()).base_peer_msgs_mut().peer_info == info_that);
//|             TR_ASSERT(it != std::end(peers));
TR_ASSERT!(it.is_some());
//|             (*it)->disconnect_soon();
(*it.unwrap().get_unsized()).base_peer_msgs_mut().disconnect_soon();
//|
//|             return false;
return false;
//|         }
}
//|
//|         info_that->merge(*info_this);
(*info_that.get()).merge(&mut *info_this.get());
//|         msgs->disconnect_soon();
(*msgs).base_peer_msgs_mut().disconnect_soon();
//|         stats.known_peer_from_count[info_this->from_first()] -= connectable_pool.erase(info_this->listen_socket_address());
let erased: u16 = self.connectable_pool.remove((*info_this.get()).listen_socket_address()).is_some() as u16;
{
let i = (*info_this.get()).from_first().0 as usize;
let n = self.stats.borrow().known_peer_from_count[i];
self.stats.borrow_mut().known_peer_from_count[i] = n.wrapping_sub(erased);
}
//|
//|         return true;
return true;
//|     }
}
} }
//|
//|     // ---
//|
//|     // number of bad pieces a peer is allowed to send before we ban them
impl tr_swarm {
//|     static auto constexpr MaxBadPiecesPerPeer = 5U;
pub const MaxBadPiecesPerPeer: u32 = 5;
}
//|
//|     std::array<libtransmission::ObserverTag, 8> const tags_;
// [no-equivalent: field; see struct tr_swarm below]
//|
//|     mutable std::optional<bool> pool_is_all_upload_only_;
// [no-equivalent: field; see struct tr_swarm below]
//| };
// [gap: drop order]
pub struct tr_swarm {
    // private (C++ 1001, 1003); const dropped (R4.16); mutable as Cell (R4.13)
    pool_is_all_upload_only_: Cell<Option<bool>>,
    tags_: [ObserverTag; 8],
    // C++ std::function const (R4.16)
    get_client_advertised_port: Box<dyn FnMut() -> tr_port>,
    optimistic: *mut dyn tr_peerMsgs__virtual,
    connectable_pool: tr_swarm__Pool,
    wishlist: Option<Box<Wishlist>>,
    wishlist_mediator: tr_swarm__WishlistMediator,
    peers: tr_swarm__Peers,
    webseeds: Vec<Option<Box<dyn tr_webseed__virtual>>>,
    tor: *mut tr_torrent,
    manager: *mut tr_peerMgr,
    is_running: bool,
    optimistic_unchoke_time_scaler: u8,
    // [deviation: peer_mgr.103]
    stats: RefCell<tr_swarm_stats>,
    sent_request: SimpleObservable<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>,
    sent_cancel: SimpleObservable<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>,
    got_reject: SimpleObservable<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>,
    got_have_all: SimpleObservable<(*mut tr_torrent,)>,
    got_have: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    got_choke: SimpleObservable<(*mut tr_torrent, *const tr_bitfield)>,
    got_block: SimpleObservable<(*mut tr_torrent, tr_block_index_t)>,
    got_bitfield: SimpleObservable<(*mut tr_torrent, *const tr_bitfield)>,
    peer_disconnect: SimpleObservable<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>,
}
//|
//| bool tr_swarm::WishlistMediator::client_has_block(tr_block_index_t block) const
//| {
impl tr_swarm__WishlistMediator {
pub fn client_has_block(&self, block: tr_block_index_t) -> bool {
//|     return tor_.has_block(block);
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).has_block(block) }
//| }
} }
//|
//| bool tr_swarm::WishlistMediator::client_has_piece(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator {
pub fn client_has_piece(&self, piece: tr_piece_index_t) -> bool {
//|     return tor_.has_blocks(block_span(piece));
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).has_blocks(self.block_span(piece)) }
//| }
} }
//|
//| bool tr_swarm::WishlistMediator::client_wants_piece(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator {
pub fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool {
//|     return tor_.piece_is_wanted(piece);
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).piece_is_wanted(piece) }
//| }
} }
//|
//| bool tr_swarm::WishlistMediator::is_sequential_download() const
//| {
impl tr_swarm__WishlistMediator {
pub fn is_sequential_download(&self) -> bool {
//|     return tor_.is_sequential_download();
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).is_sequential_download() }
//| }
} }
//|
//| tr_piece_index_t tr_swarm::WishlistMediator::sequential_download_from_piece() const
//| {
impl tr_swarm__WishlistMediator {
pub fn sequential_download_from_piece(&self) -> tr_piece_index_t {
//|     return tor_.sequential_download_from_piece();
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).sequential_download_from_piece() }
//| }
} }
//|
//| size_t tr_swarm::WishlistMediator::count_piece_replication(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator {
pub fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize {
//|     auto const op = [piece](size_t acc, auto const& peer)
//|     {
//|         return acc + (peer->has_piece(piece) ? 1U : 0U);
//|     };
//|     return std::accumulate(std::begin(swarm_.peers), std::end(swarm_.peers), size_t{}, op) +
//|         std::accumulate(std::begin(swarm_.webseeds), std::end(swarm_.webseeds), size_t{}, op);
// SAFETY: swarm_ is the live swarm that owns this mediator, as in upstream
unsafe {
let swarm: &tr_swarm = &*self.swarm_;
let from_peers: usize = swarm.peers.iter().fold(0usize, |acc, peer| acc.wrapping_add(usize::from((*(peer.get_unsized() as *mut dyn tr_peer__virtual)).has_piece(piece))));
let from_webseeds: usize = swarm.webseeds.iter().fold(0usize, |acc, webseed| acc.wrapping_add(usize::from((&**webseed.as_ref().unwrap() as &dyn tr_peer__virtual).has_piece(piece))));
from_peers.wrapping_add(from_webseeds)
//| }
} } }
//|
//| tr_block_span_t tr_swarm::WishlistMediator::block_span(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator {
pub fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t {
//|     return tor_.block_span_for_piece(piece);
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).block_span_for_piece(piece) }
//| }
} }
//|
//| tr_piece_index_t tr_swarm::WishlistMediator::piece_count() const
//| {
impl tr_swarm__WishlistMediator {
pub fn piece_count(&self) -> tr_piece_index_t {
//|     return tor_.piece_count();
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).piece_count() }
//| }
} }
//|
//| tr_priority_t tr_swarm::WishlistMediator::priority(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator {
pub fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
//|     return tor_.piece_priority(piece);
// SAFETY: tor_ is the live torrent of the swarm that owns this mediator, as in upstream
unsafe { (*self.tor_).piece_priority(piece) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_files_wanted_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_files_wanted_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)>) -> ObserverTag {
//|     return tor_.files_wanted_changed_.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.tor_).files_wanted_changed_.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_peer_disconnect(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_peer_disconnect(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield, *const tr_bitfield)>) -> ObserverTag {
//|     return swarm_.peer_disconnect.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).peer_disconnect.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_bad_piece(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_bad_piece(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|     return tor_.got_bad_piece_.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.tor_).got_bad_piece_.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_bitfield(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_bitfield(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
//|     return swarm_.got_bitfield.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).got_bitfield.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_block(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_block(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_block_index_t)>) -> ObserverTag {
//|     return swarm_.got_block.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).got_block.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_choke(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_choke(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_bitfield)>) -> ObserverTag {
//|     return swarm_.got_choke.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).got_choke.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_have(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_have(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|     return swarm_.got_have.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).got_have.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_have_all(
//|     libtransmission::SimpleObservable<tr_torrent*>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_have_all(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent,)>) -> ObserverTag {
//|     return swarm_.got_have_all.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).got_have_all.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_reject(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_got_reject(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
//|     return swarm_.got_reject.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).got_reject.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_piece_completed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_piece_completed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|     return tor_.piece_completed_.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.tor_).piece_completed_.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_priority_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_priority_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)>) -> ObserverTag {
//|     return tor_.priority_changed_.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.tor_).priority_changed_.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sent_cancel(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_sent_cancel(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_index_t)>) -> ObserverTag {
//|     return swarm_.sent_cancel.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).sent_cancel.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sent_request(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_sent_request(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, *mut tr_peer, tr_block_span_t)>) -> ObserverTag {
//|     return swarm_.sent_request.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.swarm_).sent_request.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sequential_download_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, bool>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_sequential_download_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, bool)>) -> ObserverTag {
//|     return tor_.sequential_download_changed_.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.tor_).sequential_download_changed_.observe(observer) }
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sequential_download_from_piece_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
impl tr_swarm__WishlistMediator {
pub fn observe_sequential_download_from_piece_changed(&mut self, observer: SimpleObservable__Observer<(*mut tr_torrent, tr_piece_index_t)>) -> ObserverTag {
//|     return tor_.sequential_download_from_piece_changed_.observe(std::move(observer));
// SAFETY: the torrent and swarm owning this mediator are live, as in upstream
unsafe { (*self.tor_).sequential_download_from_piece_changed_.observe(observer) }
//| }
} }
//|
//| // ---
//|
//| struct tr_peerMgr
//| {
//| private:
// [no-equivalent: access specifier]
//|     static auto constexpr BandwidthTimerPeriod = 500ms;
impl tr_peerMgr {
    const BandwidthTimerPeriod: shim::milliseconds = shim::milliseconds(500);
}
//|     static auto constexpr PeerInfoPeriod = 1min;
impl tr_peerMgr {
    const PeerInfoPeriod: shim::minutes = shim::minutes(1);
}
//|     static auto constexpr RechokePeriod = 10s;
impl tr_peerMgr {
    const RechokePeriod: shim::seconds = shim::seconds(10);
}
//|
//|     // Max number of outbound peer connections to initiate.
//|     // This throttle is an arbitrary number to avoid overloading routers.
//|     static auto constexpr MaxConnectionsPerSecond = size_t{ 18U };
impl tr_peerMgr {
    const MaxConnectionsPerSecond: usize = 18;
}
//|     static auto constexpr MaxConnectionsPerPulse = size_t(MaxConnectionsPerSecond * BandwidthTimerPeriod / 1s);
impl tr_peerMgr {
    // [deviation: peer_mgr.201]
    // 1 s = 1000 ms: BandwidthTimerPeriod.0 is in milliseconds, so divide by 1000 (not by shim::seconds(1).0, which is 1).
    const MaxConnectionsPerPulse: usize = (Self::MaxConnectionsPerSecond as i64 * Self::BandwidthTimerPeriod.0 / 1000) as usize;
}
//|
//|     // Building a peer candidate list is expensive, so cache it across pulses.
//|     // We want to cache it long enough to avoid excess CPU cycles,
//|     // but short enough that the data isn't too stale.
//|     static auto constexpr OutboundCandidatesListTtl = BandwidthTimerPeriod * 4U;
impl tr_peerMgr {
    // [deviation: peer_mgr.202]
    const OutboundCandidatesListTtl: shim::milliseconds = shim::milliseconds(Self::BandwidthTimerPeriod.0 * 4);
}
//|
//|     // How big the candidate list should be when we create it.
//|     static auto constexpr OutboundCandidateListCapacity = MaxConnectionsPerPulse * OutboundCandidatesListTtl /
//|         BandwidthTimerPeriod;
impl tr_peerMgr {
    // [deviation: peer_mgr.203]
    const OutboundCandidateListCapacity: usize = (Self::MaxConnectionsPerPulse as i64 * Self::OutboundCandidatesListTtl.0 / Self::BandwidthTimerPeriod.0) as usize;
}
//|
//| public:
// [no-equivalent: access specifier]
//|     // The peers we might try connecting to in the next few seconds.
//|     // This list is cached between pulses so use resilient keys, e.g.
//|     // a `tr_torrent_id_t` instead of a `tr_torrent*` that can be freed.
//|     using OutboundCandidates = small::
//|         max_size_vector<std::pair<tr_torrent_id_t, tr_socket_address>, OutboundCandidateListCapacity>;
pub type tr_peerMgr__OutboundCandidates = Vec<(tr_torrent_id_t, tr_socket_address)>;
//|
//|     explicit tr_peerMgr(
//|         tr_session* session_in,
//|         libtransmission::TimerMaker& timer_maker,
//|         tr_torrents& torrents,
//|         libtransmission::Blocklists& blocklist)
impl tr_peerMgr {
    /// # Safety
    /// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
    // SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
    pub unsafe fn new(session_in: *mut tr_session, timer_maker: *mut (dyn TimerMaker + 'static), torrents: *mut tr_torrents, blocklist: *mut Blocklists) -> *mut Self {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
//|         : session{ session_in }
            session: session_in,
//|         , torrents_{ torrents }
            torrents_: torrents as *mut tr_torrents,
//|         , blocklists_{ blocklist }
            blocklists_: blocklist as *mut Blocklists,
            incoming_handshakes: Handshakes::new(),
//|         , handshake_mediator_{ *session, timer_maker, torrents }
            handshake_mediator_: HandshakeMediator::new(session_in, timer_maker, torrents),
            outbound_candidates_: Vec::new(),
//|         , bandwidth_timer_{ timer_maker.create([this]() { bandwidth_pulse(); }) }
            bandwidth_timer_: None,
//|         , peer_info_timer_{ timer_maker.create([this]() { peer_info_pulse(); }) }
            peer_info_timer_: None,
//|         , rechoke_timer_{ timer_maker.create([this]() { rechoke_pulse_marshall(); }) }
            rechoke_timer_: None,
//|         , blocklists_tag_{ blocklist.observe_changes([this]() { on_blocklists_changed(); }) }
            blocklists_tag_: ObserverTag::new(),
        }));
//|     {
        // SAFETY: this_ptr comes from Box::into_raw above and stays valid until the Box::from_raw at the end; the timers and the blocklist observer only call back while the manager lives, as upstream
        unsafe {
            (*this_ptr).bandwidth_timer_ = (*timer_maker).create__2(Box::new(move || {
                // SAFETY: the timer is owned by the manager, so the manager is alive whenever it fires
                unsafe { tr_peerMgr::bandwidth_pulse(this_ptr); }
            }));
            (*this_ptr).peer_info_timer_ = (*timer_maker).create__2(Box::new(move || {
                // SAFETY: the timer is owned by the manager, so the manager is alive whenever it fires
                unsafe { tr_peerMgr::peer_info_pulse(this_ptr); }
            }));
            (*this_ptr).rechoke_timer_ = (*timer_maker).create__2(Box::new(move || {
                // SAFETY: the timer is owned by the manager, so the manager is alive whenever it fires
                unsafe { tr_peerMgr::rechoke_pulse_marshall(this_ptr); }
            }));
            (*this_ptr).blocklists_tag_ = (*blocklist).observe_changes(move |_: ()| {
                // SAFETY: the observer tag is owned by the manager, so the manager is alive whenever it fires
                unsafe { (*this_ptr).on_blocklists_changed(); }
            });
//|         bandwidth_timer_->start_repeating(BandwidthTimerPeriod);
            (*this_ptr).bandwidth_timer_.as_mut().unwrap().start_repeating(Self::BandwidthTimerPeriod);
//|         peer_info_timer_->start_repeating(PeerInfoPeriod);
            (*this_ptr).peer_info_timer_.as_mut().unwrap().start_repeating(shim::milliseconds::from(Self::PeerInfoPeriod));
//|         rechoke_timer_->start_repeating(RechokePeriod);
            (*this_ptr).rechoke_timer_.as_mut().unwrap().start_repeating(shim::milliseconds::from(Self::RechokePeriod));
//|     }
        }
        // [deviation: peer_mgr.661] tr_peerMgr::new returns the Box::into_raw pointer without a re-box (BUG-03)
        // SAFETY: this_ptr is the single Box::into_raw pointer; the manager is freed only by Box::from_raw in tr_peerMgrFree
        this_ptr
    } }
//|
//|     tr_peerMgr(tr_peerMgr&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMgr(tr_peerMgr const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMgr& operator=(tr_peerMgr&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_peerMgr& operator=(tr_peerMgr const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     [[nodiscard]] auto unique_lock() const
//|     {
impl tr_peerMgr {
    pub fn unique_lock(&self) -> crate::shim::RecursiveRawGuard {
//|         return session->unique_lock();
        // SAFETY: session is the live session that owns this manager, as upstream requires
        return unsafe { tr_session::unique_lock(self.session) };
//|     }
    } }
//|
//|     ~tr_peerMgr()
//|     {
impl Drop for tr_peerMgr {
    fn drop(&mut self) {
//|         auto const lock = unique_lock();
        let lock = self.unique_lock();
//|         incoming_handshakes.clear();
        self.incoming_handshakes.clear();
//|     }
    } }
//|
//|     void rechokeSoon() noexcept
//|     {
impl tr_peerMgr {
    pub fn rechokeSoon(&mut self) {
//|         rechoke_timer_->set_interval(100ms);
        self.rechoke_timer_.as_mut().unwrap().set_interval(shim::milliseconds(100));
//|     }
    } }
//|
//|     [[nodiscard]] tr_swarm* get_existing_swarm(tr_sha1_digest_t const& hash) const
//|     {
impl tr_peerMgr {
    pub fn get_existing_swarm(&self, hash: &tr_sha1_digest_t) -> *mut tr_swarm {
//|         auto* const tor = torrents_.get(hash);
        // SAFETY: torrents_ is the live torrent table of the session that owns this manager, as upstream requires
        let tor: *mut tr_torrent = unsafe { (*self.torrents_).get__2(hash) };
//|         return tor == nullptr ? nullptr : tor->swarm;
        // SAFETY: tor is non-null here and points at a live torrent, as upstream requires
        return if tor.is_null() { std::ptr::null_mut() } else { unsafe { (*tor).swarm } };
//|     }
    } }
//|
//|     tr_session* const session;
// [no-equivalent: field; see struct tr_peerMgr below]
//|     tr_torrents& torrents_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|     libtransmission::Blocklists const& blocklists_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|     Handshakes incoming_handshakes;
// [no-equivalent: field; see struct tr_peerMgr below]
//|
//|     HandshakeMediator handshake_mediator_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|
//| private:
// [no-equivalent: access specifier]
//|     void bandwidth_pulse();
// [no-equivalent: declaration; definition in source section]
//|     void make_new_peer_connections();
// [no-equivalent: declaration; definition in source section]
//|     void peer_info_pulse();
// [no-equivalent: declaration; definition in source section]
//|     void rechoke_pulse() const;
// [no-equivalent: declaration; definition in source section]
//|     void reconnect_pulse();
// [no-equivalent: declaration; definition in source section]
//|
//|     void rechoke_pulse_marshall()
//|     {
impl tr_peerMgr {
    // [deviation: peer_mgr.604]
    // SAFETY: the manager is live and is reached only through this raw pointer, so no `&mut` to it is live across rechoke_pulse (D-075(e), D-097(b))
    unsafe fn rechoke_pulse_marshall(this: *mut Self) {
//|         rechoke_pulse();
        Self::rechoke_pulse(this);
//|         rechoke_timer_->set_interval(RechokePeriod);
        (*this).rechoke_timer_.as_mut().unwrap().set_interval(shim::milliseconds::from(Self::RechokePeriod));
//|     }
    } }
//|
//|     void on_blocklists_changed() const
//|     {
impl tr_peerMgr {
    pub fn on_blocklists_changed(&self) {
//|         /* we cache whether or not a peer is blocklisted...
//|            since the blocklist has changed, erase that cached value */
//|         for (auto* const tor : torrents_)
//|         {
        // SAFETY: torrents_ is the live torrent table of the session, as upstream requires
        for tor in unsafe { (*self.torrents_).iter().copied() } {
//|             for (auto const& [socket_address, peer_info] : tor->swarm->connectable_pool)
//|             {
            // SAFETY: tor is a live torrent and its swarm is live, as upstream requires
            for (socket_address, peer_info) in unsafe { (*(*tor).swarm).connectable_pool.iter() } {
//|                 peer_info->set_blocklisted_dirty();
                // SAFETY: peer_info holds a live peer info, as upstream requires
                unsafe { (*peer_info.get()).set_blocklisted_dirty(); }
//|             }
            }
//|
//|             for (auto const& peer : tor->swarm->peers)
//|             {
            // SAFETY: tor is a live torrent and its swarm is live, as upstream requires
            for peer in unsafe { (*(*tor).swarm).peers.iter() } {
//|                 peer->peer_info->set_blocklisted_dirty();
                // SAFETY: peer is a live peer message object and its peer info is live, as upstream requires
                unsafe { (*(*peer.get_unsized()).base_peer_msgs().peer_info.get()).set_blocklisted_dirty(); }
//|                 if (peer->peer_info->is_blocklisted(blocklists_))
//|                 {
                // SAFETY: peer and its peer info are live, and the blocklists outlive the manager, as upstream requires
                if unsafe { (*(*peer.get_unsized()).base_peer_msgs().peer_info.get()).is_blocklisted(&*self.blocklists_) } {
//|                     peer->disconnect_soon();
                    // SAFETY: peer is a live peer message object, as upstream requires
                    unsafe { (*peer.get_unsized()).base_peer_msgs_mut().disconnect_soon(); }
//|                     tr_logAddDebugTor(tor, fmt::format("Peer {} blocked in blocklists update", peer->display_name()));
                    // SAFETY: peer and tor are live, as upstream requires
                    let peer_name: Vec<u8> = unsafe { (*peer.get_unsized()).display_name() };
                    // SAFETY: tor is a live torrent, as upstream requires
                    let tor_ref: &mut tr_torrent = unsafe { &mut *tor };
                    tr_logAddDebugTor!(tor_ref, bformat!("Peer {} blocked in blocklists update", shim::B(&peer_name)));
//|                 }
                }
//|             }
            }
//|         }
        }
//|     }
    } }
//|
//|     OutboundCandidates outbound_candidates_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|
//|     std::unique_ptr<libtransmission::Timer> const bandwidth_timer_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|     std::unique_ptr<libtransmission::Timer> const peer_info_timer_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|     std::unique_ptr<libtransmission::Timer> const rechoke_timer_;
// [no-equivalent: field; see struct tr_peerMgr below]
//|
//|     libtransmission::ObserverTag const blocklists_tag_;
// [no-equivalent: field; see struct tr_peerMgr below]
//| };
// [gap: drop order]
#[repr(C)]
pub struct tr_peerMgr {
    blocklists_tag_: ObserverTag,
    rechoke_timer_: Option<Box<dyn Timer>>,
    peer_info_timer_: Option<Box<dyn Timer>>,
    bandwidth_timer_: Option<Box<dyn Timer>>,
    outbound_candidates_: tr_peerMgr__OutboundCandidates,
    pub handshake_mediator_: HandshakeMediator,
    pub incoming_handshakes: Handshakes,
    pub blocklists_: *mut Blocklists,
    pub torrents_: *mut tr_torrents,
    pub session: *mut tr_session,
}
//|
//| // --- tr_peer virtual functions
//|
//| tr_peer::tr_peer(tr_torrent const& tor)
impl tr_peer {
    pub fn new(tor: &tr_torrent) -> Self {
        let mut this = Self {
//|     : session{ tor.session }
            session: tor.session,
//|     , swarm{ tor.swarm }
            swarm: tor.swarm,
            blocks_sent_to_peer: tr_recentHistory::new(),
            cancels_sent_to_client: tr_recentHistory::new(),
//|     , active_requests{ tor.block_count() }
            active_requests: tr_bitfield::new(tor.block_count() as usize),
//|     , blame{ tor.piece_count() }
            blame: tr_bitfield::new(tor.piece_count() as usize),
            strikes: 0,
            blocks_sent_to_client: tr_recentHistory::new(),
            cancels_sent_to_peer: tr_recentHistory::new(),
            bytes_sent_to_client: tr_recentHistory::new(),
            bytes_sent_to_peer: tr_recentHistory::new(),
        };
//| {
//| }
        this
    } }
//|
//| // ---
//|
//| tr_peerMgr* tr_peerMgrNew(tr_session* session)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrNew(session: *mut tr_session) -> *mut tr_peerMgr {
//|     return new tr_peerMgr{ session, session->timerMaker(), session->torrents(), session->blocklist() };
    // SAFETY: session is the live session the manager belongs to, as upstream requires
    return unsafe { tr_peerMgr::new(session, (*session).timerMaker() as *mut dyn TimerMaker, (*session).torrents() as *const tr_torrents as *mut tr_torrents, (*session).blocklist() as *mut Blocklists) };
//| }
}
//|
//| void tr_peerMgrFree(tr_peerMgr* manager)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrFree(manager: *mut tr_peerMgr) {
//|     delete manager;
    // SAFETY: manager was made by tr_peerMgrNew (Box::into_raw) and is freed only here
    unsafe { drop(Box::from_raw(manager)); }
//| }
}
//|
//| // ---
//|
//| /**
//|  * REQUESTS
//|  *
//|  * There are two data structures associated with managing block requests:
//|  *
//|  * 1. tr_swarm::active_requests, an opaque class that tracks what requests
//|  *    we currently have, i.e. which blocks and from which peers.
//|  *    This is used for cancelling requests that have been waiting
//|  *    for too long and avoiding duplicate requests.
//|  *
//|  * 2. tr_swarm::wishlist, a class that tracks the pieces that we want to
//|  *    request. It's used to decide which blocks to return next when
//|  *    tr_peerMgrGetNextRequests() is called.
//|  */
//|
//| std::vector<tr_block_span_t> tr_peerMgrGetNextRequests(tr_torrent* torrent, tr_peer const* peer, size_t numwant)
//| {
// [deviation: peer_mgr.002]
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrGetNextRequests(torrent: *mut tr_torrent, peer: *const dyn tr_peer__virtual, numwant: usize) -> Vec<tr_block_span_t> {
//|     TR_ASSERT(!torrent->is_done());
    // SAFETY: torrent is a live torrent, as upstream requires
    let torrent_is_done: bool = unsafe { (*torrent).is_done() };
    TR_ASSERT!(!torrent_is_done);
//|     tr_swarm const& swarm = *torrent->swarm;
    // SAFETY: torrent->swarm is the live swarm of a live torrent, as upstream requires
    let swarm: *mut tr_swarm = unsafe { (*torrent).swarm };
//|     TR_ASSERT(swarm.wishlist);
    // SAFETY: swarm is live, as above
    let has_wishlist: bool = unsafe { (*swarm).wishlist.is_some() };
    TR_ASSERT!(has_wishlist);
//|     if (!swarm.wishlist)
//|     {
    // SAFETY: swarm is live, as above
    if unsafe { (*swarm).wishlist.is_none() } {
//|         return {};
        return Vec::new();
//|     }
    }
//|     return swarm.wishlist->next(numwant, [peer](tr_piece_index_t p) { return peer->has_piece(p); });
    // SAFETY: swarm is live and its wishlist is set, as checked above
    return unsafe {
        (*swarm).wishlist.as_mut().unwrap().next(numwant, &mut |p: tr_piece_index_t| -> bool {
            // SAFETY: peer is a live peer for the duration of the call, as upstream requires
            unsafe { (*peer).has_piece(p) }
        })
    };
//| }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace handshake_helpers
//| {
mod handshake_helpers {
    use super::*;
//| void create_bit_torrent_peer(
//|     tr_torrent& tor,
//|     std::shared_ptr<tr_peerIo> io,
//|     std::shared_ptr<tr_peer_info> peer_info,
//|     tr_peer_id_t peer_id)
//| {
pub fn create_bit_torrent_peer(tor: &mut tr_torrent, io: shim::SharedPtr<tr_peerIo>, peer_info: shim::SharedPtr<tr_peer_info>, peer_id: tr_peer_id_t) {
//|     TR_ASSERT(peer_info);
    TR_ASSERT!(peer_info.is_some());
//|     TR_ASSERT(tor.swarm != nullptr);
    TR_ASSERT!(!tor.swarm.is_null());
//|
//|     tr_swarm* swarm = tor.swarm;
    let swarm: *mut tr_swarm = tor.swarm;
//|
//|     auto const
//|         msgs = tr_peerMsgs::create(tor, std::move(peer_info), std::move(io), peer_id, &tr_swarm::peer_callback_bt, swarm);
    let msgs: shim::SharedPtr<dyn tr_peerMsgs__virtual> = <dyn tr_peerMsgs__virtual>::create(tor, peer_info, io, peer_id, Some(tr_swarm::peer_callback_bt), swarm as *mut c_void);
//|     swarm->peers.emplace_back(msgs);
    // SAFETY: swarm is the live swarm of tor, and msgs is a live peer, as upstream requires
    unsafe {
        (*swarm).peers.push(msgs.clone());
//|
//|     ++swarm->stats.peer_count;
        // [deviation: peer_mgr.502]
        (*(*swarm).stats.as_ptr()).peer_count = ((*(*swarm).stats.as_ptr()).peer_count as i32 + 1) as u16;
//|     ++swarm->stats.peer_from_count[msgs->peer_info->from_first()];
        let from_idx: usize = (*(*msgs.get_unsized()).base_peer_msgs().peer_info.get()).from_first().0 as usize;
        // [deviation: peer_mgr.502]
        (*(*swarm).stats.as_ptr()).peer_from_count[from_idx] = ((*(*swarm).stats.as_ptr()).peer_from_count[from_idx] as i32 + 1) as u16;
//|
//|     TR_ASSERT(swarm->stats.peer_count == swarm->peerCount());
        // [deviation: peer_mgr.502]
        TR_ASSERT!(((*(*swarm).stats.as_ptr()).peer_count as usize) == (*swarm).peerCount());
//|     TR_ASSERT(swarm->stats.peer_from_count[msgs->peer_info->from_first()] <= swarm->stats.peer_count);
        // [deviation: peer_mgr.502]
        TR_ASSERT!((*(*swarm).stats.as_ptr()).peer_from_count[(*(*msgs.get_unsized()).base_peer_msgs().peer_info.get()).from_first().0 as usize] <= (*(*swarm).stats.as_ptr()).peer_count);
    }
//| }
}
//|
//| /* FIXME: this is kind of a mess. */
//| [[nodiscard]] bool on_handshake_done(tr_peerMgr* const manager, tr_handshake::Result const& result)
//| {
// [deviation: peer_mgr.604]
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn on_handshake_done(manager: *mut tr_peerMgr, result: &tr_handshake__Result) -> bool {
//|     auto const lock = manager->unique_lock();
    // SAFETY: manager is the live manager that owns this handshake, as upstream requires
    let lock = unsafe { (*manager).unique_lock() };
//|
//|     TR_ASSERT(result.io != nullptr);
    TR_ASSERT!(!result.io.is_null());
//|     auto const& socket_address = result.io->socket_address();
    // SAFETY: result.io is a live peer io held by result, as upstream requires
    let socket_address: &tr_socket_address = unsafe { (*result.io.get()).socket_address() };
//|     auto* const swarm = manager->get_existing_swarm(result.io->torrent_hash());
    // SAFETY: result.io is a live peer io, as upstream requires
    let swarm: *mut tr_swarm = unsafe { (*manager).get_existing_swarm((*result.io.get()).torrent_hash()) };
//|     auto info = swarm != nullptr ? swarm->get_existing_peer_info(socket_address) : std::shared_ptr<tr_peer_info>{};
    // SAFETY: swarm is non-null here and live, as upstream requires
    let mut info: shim::SharedPtr<tr_peer_info> = if swarm.is_null() { Default::default() } else { unsafe { (*swarm).get_existing_peer_info(socket_address) } };
//|
//|     if (result.io->is_incoming())
//|     {
    // SAFETY: result.io is a live peer io, as upstream requires
    if unsafe { (*result.io.get()).is_incoming() } {
//|         manager->incoming_handshakes.erase(socket_address);
        // SAFETY: manager is the live manager, reached through the raw pointer only, as upstream requires
        unsafe { (*manager).incoming_handshakes.remove(socket_address) };
//|     }
    }
//|     else if (info)
//|     {
    // SAFETY: info holds a live peer info when it is set, as upstream requires
    else if info.is_some() {
//|         info->destroy_handshake();
        // SAFETY: info is a live peer info, as above
        unsafe { (*info.get()).destroy_handshake(); }
//|     }
    }
//|
//|     if (swarm == nullptr || !swarm->is_running)
//|     {
    // SAFETY: swarm is checked for null before it is read, as upstream requires
    if swarm.is_null() || !unsafe { (*swarm).is_running } {
//|         return false;
        return false;
//|     }
    }
//|
//|     if (!result.is_connected)
//|     {
    if !result.is_connected {
//|         if (info && !info->is_connected())
//|         {
        // SAFETY: info is a live peer info when it is set, as upstream requires
        if info.is_some() && !unsafe { (*info.get()).is_connected() } {
//|             info->on_fruitless_connection();
            // SAFETY: info is a live peer info, as above
            unsafe { (*info.get()).on_fruitless_connection(); }
//|
//|             if (!result.read_anything_from_peer)
//|             {
            if !result.read_anything_from_peer {
//|                 tr_logAddTraceSwarm(
//|                     swarm,
//|                     fmt::format(
//|                         "marking peer {} as unreachable... num_fruitless is {}",
//|                         info->display_name(),
//|                         info->fruitless_connection_count()));
                tr_logAddTraceSwarm!(swarm, bformat!("marking peer {} as unreachable... num_fruitless is {}", shim::B(&(*info.get()).display_name()), (*info.get()).fruitless_connection_count()));
//|                 info->set_connectable(false);
                // SAFETY: info is a live peer info, as above
                unsafe { (*info.get()).set_connectable(false); }
//|             }
            }
//|         }
        }
//|
//|         return false;
        return false;
//|     }
    }
//|
//|     if (result.io->is_incoming())
//|     {
    // SAFETY: result.io is a live peer io, as upstream requires
    if unsafe { (*result.io.get()).is_incoming() } {
//|         info = std::make_shared<tr_peer_info>(
//|             socket_address.address(),
//|             0U,
//|             TR_PEER_FROM_INCOMING,
//|             swarm->get_client_advertised_port);
        // [gap: std::function copy]
        info = shim::make_shared(tr_peer_info::new__2(
            socket_address.address().clone(),
            0,
            TR_PEER_FROM_INCOMING,
            Box::new(move || {
                // SAFETY: swarm outlives the peer info that calls this, and the callback is the swarm's own, as the copy would be
                unsafe { ((*swarm).get_client_advertised_port)() }
            }),
        ));
//|     }
    }
//|
//|     if (!info)
//|     {
    if info.is_null() {
//|         return false;
        return false;
//|     }
    }
//|
//|     if (!result.io->is_incoming())
//|     {
    // SAFETY: result.io is a live peer io, as upstream requires
    if !unsafe { (*result.io.get()).is_incoming() } {
//|         info->set_connectable();
        // SAFETY: info is a live peer info, as above
        unsafe { (*info.get()).set_connectable(true); }
//|     }
    }
//|
//|     // If we're connected via µTP, then we know the peer supports µTP...
//|     if (result.io->is_utp())
//|     {
    // SAFETY: result.io is a live peer io, as upstream requires
    if unsafe { (*result.io.get()).is_utp() } {
//|         info->set_utp_supported();
        // SAFETY: info is a live peer info, as above
        unsafe { (*info.get()).set_utp_supported(true); }
//|     }
    }
//|
//|     if (info->is_banned())
//|     {
    // SAFETY: info is a live peer info, as above
    if unsafe { (*info.get()).is_banned() } {
//|         tr_logAddTraceSwarm(swarm, fmt::format("banned peer {} tried to reconnect", info->display_name()));
        tr_logAddTraceSwarm!(swarm, bformat!("banned peer {} tried to reconnect", shim::B(&(*info.get()).display_name())));
//|         return false;
        return false;
//|     }
    }
//|
//|     if (swarm->peerCount() >= swarm->tor->peer_limit()) // too many peers already
//|     {
    // SAFETY: swarm and its torrent are live, as upstream requires
    if unsafe { (*swarm).peerCount() >= (*(*swarm).tor).peer_limit() as usize } {
//|         return false;
        return false;
//|     }
    }
//|
//|     if (info->is_connected()) // we're already connected to this peer; do nothing
//|     {
    // SAFETY: info is a live peer info, as above
    if unsafe { (*info.get()).is_connected() } {
//|         return false;
        return false;
//|     }
    }
//|
//|     result.io->set_bandwidth(&swarm->tor->bandwidth());
    // SAFETY: result.io and swarm->tor are live, as upstream requires
    unsafe { (*result.io.get()).set_bandwidth(Some((*(*swarm).tor).bandwidth__2())); }
//|     create_bit_torrent_peer(*swarm->tor, result.io, std::move(info), result.peer_id.value_or(tr_peer_id_t{}));
    // SAFETY: swarm->tor is the live torrent of the swarm, as upstream requires
    create_bit_torrent_peer(unsafe { &mut *(*swarm).tor }, result.io.clone(), info, result.peer_id.unwrap_or_default());
//|
//|     return true;
    return true;
//| }
}
//| } // namespace handshake_helpers
}
// [no-equivalent: anonymous namespace; items are private]
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgrAddIncoming(tr_peerMgr* manager, tr_peer_socket&& socket)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrAddIncoming(manager: *mut tr_peerMgr, mut socket: tr_peer_socket) {
//|     using namespace handshake_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = manager->unique_lock();
    // SAFETY: manager is live, as upstream requires
    let lock = unsafe { (*manager).unique_lock() };
//|
//|     if (manager->blocklists_.contains(socket.address()))
//|     {
    // SAFETY: manager is live and its blocklists outlive it, as upstream requires
    if unsafe { (*(*manager).blocklists_).contains(socket.address()) } {
//|         tr_logAddTrace(fmt::format("Banned IP address '{}' tried to connect to us", socket.display_name()));
        tr_logAddTrace!(bformat!("Banned IP address '{}' tried to connect to us", shim::B(&socket.display_name())));
//|         socket.close();
        socket.close();
//|     }
    }
//|     else if (manager->incoming_handshakes.count(socket.socket_address()) != 0U)
//|     {
    // SAFETY: manager is live, as upstream requires
    else if unsafe { (*manager).incoming_handshakes.contains_key(socket.socket_address()) } {
//|         socket.close();
        socket.close();
//|     }
    }
//|     else // we don't have a connection to them yet...
//|     {
    else {
//|         auto const socket_address = socket.socket_address();
        let socket_address: tr_socket_address = socket.socket_address().clone();
//|         auto* const session = manager->session;
        // SAFETY: manager is live, as upstream requires
        let session: *mut tr_session = unsafe { (*manager).session };
//|         manager->incoming_handshakes.try_emplace(
//|             socket_address,
//|             &manager->handshake_mediator_,
//|             tr_peerIo::new_incoming(session, &session->top_bandwidth_, std::move(socket)),
//|             session->encryptionMode(),
//|             [manager](tr_handshake::Result const& result) { return on_handshake_done(manager, result); });
        // SAFETY: manager and session are live, as upstream requires
        unsafe {
            if !(*manager).incoming_handshakes.contains_key(&socket_address) {
                (*manager).incoming_handshakes.insert(
                    socket_address,
                    tr_handshake::new(
                        &mut (*manager).handshake_mediator_ as *mut dyn tr_handshake__Mediator,
                        tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket),
                        (*session).encryptionMode(),
                        Box::new(move |result: &tr_handshake__Result| -> bool {
                            handshake_helpers::on_handshake_done(manager, result)
                        }),
                    ),
                );
            }
        }
//|     }
    }
//| }
}
//|
//| size_t tr_peerMgrAddPex(tr_torrent* tor, tr_peer_from from, tr_pex const* pex, size_t n_pex)
//| {
/// # Safety
/// `tor` must be non-null, aligned and point at a live torrent with a swarm (and its peer manager) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrAddPex(tor: *mut tr_torrent, from: tr_peer_from, pex: &[tr_pex]) -> usize {
// BUG-55b: the pointer and count are one slice now (an empty slice has a dangling non-null pointer and adds nothing).
let n_pex: usize = pex.len();
let mut pex: *const tr_pex = pex.as_ptr();
//|     size_t n_used = 0;
    let mut n_used: usize = 0;
//|     tr_swarm* s = tor->swarm;
    // SAFETY: tor is a live torrent, as upstream requires
    let s: *mut tr_swarm = unsafe { (*tor).swarm };
//|     auto const lock = s->manager->unique_lock();
    // SAFETY: s and its manager are live, as upstream requires
    let lock = unsafe { (*(*s).manager).unique_lock() };
//|
//|     for (tr_pex const* const end = pex + n_pex; pex != end; ++pex)
//|     {
    // SAFETY: pex points at n_pex entries, as upstream requires
    let end: *const tr_pex = unsafe { pex.add(n_pex) };
    while pex != end {
//|         if (tr_isPex(pex) && /* safeguard against corrupt data */
//|             !s->manager->blocklists_.contains(pex->socket_address.address()) && pex->is_valid_for_peers(from) &&
//|             from != TR_PEER_FROM_INCOMING)
//|         {
        // SAFETY: pex is one of the n_pex entries, and s and its manager are live, as upstream requires
        if unsafe { tr_isPex(Some(&*pex)) && !(*(*(*s).manager).blocklists_).contains((*pex).socket_address.address()) && (*pex).is_valid_for_peers(from) } && from != TR_PEER_FROM_INCOMING {
//|             s->ensure_info_exists(pex->socket_address, pex->flags, from);
            // SAFETY: pex is one of the n_pex entries, and s is live, as above
            unsafe { (*s).ensure_info_exists(&(*pex).socket_address, (*pex).flags, from); }
//|             ++n_used;
            n_used = n_used.wrapping_add(1);
//|         }
        }
//|     }
        // SAFETY: pex stays within the n_pex entries; end is one past the last of them
        pex = unsafe { pex.add(1) };
    }
//|
//|     return n_used;
    return n_used;
//| }
}
//|
//| std::vector<tr_pex> tr_pex::from_compact_ipv4(
//|     void const* compact,
//|     size_t compact_len,
//|     uint8_t const* added_f,
//|     size_t added_f_len)
//| {
impl tr_pex {
    // [deviation: peer_mgr.665] compact and added_f are slices (an absent added_f is an empty slice)
    pub fn from_compact_ipv4(compact: &[u8], added_f: &[u8]) -> Vec<tr_pex> {
//|     size_t const n = compact_len / tr_socket_address::CompactSockAddrBytes[TR_AF_INET];
        let n: usize = compact.len() / (tr_socket_address::CompactSockAddrBytes[TR_AF_INET.0 as usize] as usize);
//|     auto const* walk = static_cast<std::byte const*>(compact);
        let mut walk: &[u8] = compact;
//|     auto pex = std::vector<tr_pex>(n);
        let mut pex: Vec<tr_pex> = vec![tr_pex::new(); n];
//|
//|     for (size_t i = 0; i < n; ++i)
//|     {
        for i in 0..n {
//|         std::tie(pex[i].socket_address, walk) = tr_socket_address::from_compact_ipv4(walk);
            // n whole records fit in compact, so each read succeeds
            let Some((socket_address, rest)) = tr_socket_address::from_compact_ipv4(walk) else { break };
            (pex[i].socket_address, walk) = (socket_address, rest);
//|
//|         if (added_f != nullptr && n == added_f_len)
//|         {
            if n == added_f.len() {
//|             pex[i].flags = added_f[i];
                pex[i].flags = added_f[i];
//|         }
            }
//|     }
        }
//|
//|     return pex;
        return pex;
//| }
    } }
//|
//| std::vector<tr_pex> tr_pex::from_compact_ipv6(
//|     void const* compact,
//|     size_t compact_len,
//|     uint8_t const* added_f,
//|     size_t added_f_len)
//| {
impl tr_pex {
    // [deviation: peer_mgr.665] compact and added_f are slices (an absent added_f is an empty slice)
    pub fn from_compact_ipv6(compact: &[u8], added_f: &[u8]) -> Vec<tr_pex> {
//|     size_t const n = compact_len / tr_socket_address::CompactSockAddrBytes[TR_AF_INET6];
        let n: usize = compact.len() / (tr_socket_address::CompactSockAddrBytes[TR_AF_INET6.0 as usize] as usize);
//|     auto const* walk = static_cast<std::byte const*>(compact);
        let mut walk: &[u8] = compact;
//|     auto pex = std::vector<tr_pex>(n);
        let mut pex: Vec<tr_pex> = vec![tr_pex::new(); n];
//|
//|     for (size_t i = 0; i < n; ++i)
//|     {
        for i in 0..n {
//|         std::tie(pex[i].socket_address, walk) = tr_socket_address::from_compact_ipv6(walk);
            // n whole records fit in compact, so each read succeeds
            let Some((socket_address, rest)) = tr_socket_address::from_compact_ipv6(walk) else { break };
            (pex[i].socket_address, walk) = (socket_address, rest);
//|
//|         if (added_f != nullptr && n == added_f_len)
//|         {
            if n == added_f.len() {
//|             pex[i].flags = added_f[i];
                pex[i].flags = added_f[i];
//|         }
            }
//|     }
        }
//|
//|     return pex;
        return pex;
//| }
    } }
//|
//| tr_variant::Map tr_pex::to_variant() const
//| {
impl tr_pex {
    pub fn to_variant(&self) -> tr_variant__Map {
//|     auto pex = tr_variant::Map{ 2 };
        let mut pex: tr_variant__Map = tr_variant__Map::new__2(2);
//|
//|     auto buf = std::array<char, tr_socket_address::CompactSockAddrMaxBytes>{};
        let mut buf: Vec<u8> = Vec::with_capacity(tr_socket_address::CompactSockAddrMaxBytes as usize);
//|     auto* const buf_data = std::data(buf);
//|     auto* const begin = reinterpret_cast<std::byte*>(buf_data);
//|     auto* const end = to_compact(begin);
        self.to_compact(&mut buf);
//|
//|     pex.try_emplace(TR_KEY_socket_address, std::string_view{ buf_data, static_cast<size_t>(end - begin) });
        pex.try_emplace(TR_KEY_socket_address, &buf[..]);
//|     pex.try_emplace(TR_KEY_flags, flags);
        pex.try_emplace(TR_KEY_flags, self.flags);
//|
//|     return pex;
        return pex;
//| }
    } }
//|
//| std::vector<tr_pex> tr_pex::from_variant(tr_variant const* const var, size_t const n_var)
//| {
impl tr_pex {
    // [deviation: peer_mgr.665]
    pub fn from_variant(var: &[tr_variant]) -> Vec<tr_pex> {
        let n_var = var.len();
//|     auto pex_vec = std::vector<tr_pex>{};
        let mut pex_vec: Vec<tr_pex> = Vec::new();
//|     pex_vec.reserve(n_var);
        pex_vec.reserve(n_var);
//|     for (size_t i = 0; i < n_var; ++i)
//|     {
        let mut i: usize = 0;
        while i < n_var {
            'cont: {
//|         auto* const map = var[i].get_if<tr_variant::Map>();
                let map = var[i].get_if__2::<tr_variant__Map>();
//|         if (map == nullptr)
//|         {
                if map.is_none() {
//|             continue;
                    break 'cont;
//|         }
                }
//|
//|         auto sockaddr = map->value_if<std::string_view>(TR_KEY_socket_address);
                let sockaddr = map.unwrap().value_if::<&[u8]>(TR_KEY_socket_address);
//|         if (!sockaddr)
//|         {
                if sockaddr.is_none() {
//|             continue;
                    break 'cont;
//|         }
                }
//|
//|         auto pex = tr_pex{};
                let mut pex = tr_pex::new();
//|         auto* const compact = reinterpret_cast<std::byte const*>(std::data(*sockaddr));
                let compact: &[u8] = sockaddr.unwrap();
//|         switch (std::size(*sockaddr))
//|         {
                // [gap: switch case labels are const array elements; written as match guards]
                // [deviation: peer_mgr.200]
                match sockaddr.unwrap().len() {
//|         case tr_socket_address::CompactSockAddrBytes[TR_AF_INET]:
                    n if n == tr_socket_address::CompactSockAddrBytes[TR_AF_INET.0 as usize] as usize => {
//|             pex.socket_address = tr_socket_address::from_compact_ipv4(compact).first;
                        // the length was matched above, so the read succeeds
                        pex.socket_address = tr_socket_address::from_compact_ipv4(compact).map(|(sa, _)| sa).unwrap_or_default();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|         case tr_socket_address::CompactSockAddrBytes[TR_AF_INET6]:
                    n if n == tr_socket_address::CompactSockAddrBytes[TR_AF_INET6.0 as usize] as usize => {
//|             pex.socket_address = tr_socket_address::from_compact_ipv6(compact).first;
                        // the length was matched above, so the read succeeds
                        pex.socket_address = tr_socket_address::from_compact_ipv6(compact).map(|(sa, _)| sa).unwrap_or_default();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
                    }
//|
//|         default:
                    _ => {
//|             TR_ASSERT(false);
                        TR_ASSERT!(false);
//|             continue;
                        break 'cont;
                    }
//|         }
                }
//|
//|         pex.flags = static_cast<uint8_t>(map->value_if<int64_t>(TR_KEY_flags).value_or(0));
                pex.flags = map.unwrap().value_if::<i64>(TR_KEY_flags).unwrap_or(0) as u8;
//|
//|         pex_vec.emplace_back(std::move(pex));
                pex_vec.push(pex);
            }
//|     }
            i = i.wrapping_add(1);
        }
//|
//|     return pex_vec;
        return pex_vec;
//| }
    } }
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace get_peers_helpers
//| {
mod get_peers_helpers {
    use super::*;
//|
//| [[nodiscard]] bool is_peer_interesting(tr_torrent const* tor, tr_peer_info const& info)
//| {
pub fn is_peer_interesting(tor: &tr_torrent, info: &tr_peer_info) -> bool {
//|     TR_ASSERT(!std::empty(info.listen_port()));
TR_ASSERT!(!info.listen_port().empty());
//|     if (std::empty(info.listen_port()))
//|     {
if info.listen_port().empty() {
//|         return false;
return false;
//|     }
}
//|
//|     if (tor->is_done() && info.is_upload_only())
//|     {
if tor.is_done() && info.is_upload_only() {
//|         return false;
return false;
//|     }
}
//|
//|     if (info.is_blocklisted(tor->session->blocklist()))
//|     {
// SAFETY: tor.session is the live session that owns the torrent, as upstream requires
if info.is_blocklisted(unsafe { (*tor.session).blocklist() }) {
//|         return false;
return false;
//|     }
}
//|
//|     if (info.is_banned())
//|     {
if info.is_banned() {
//|         return false;
return false;
//|     }
}
//|
//|     return true;
return true;
//| }
}
//|
//| } // namespace get_peers_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::vector<tr_pex> tr_peerMgrGetPeers(tr_torrent const* tor, uint8_t address_type, uint8_t list_mode, size_t max_peer_count)
//| {
pub fn tr_peerMgrGetPeers(tor: &tr_torrent, address_type: u8, list_mode: u8, max_peer_count: usize) -> Vec<tr_pex> {
// BUG-55b: the argument is a reference now; the body keeps its raw-pointer form.
let tor: *const tr_torrent = tor;
// SAFETY: tor is a live torrent, and the swarm and peers it reaches are owned by it, as upstream requires
unsafe {
//|     using namespace get_peers_helpers;
// [no-equivalent: using-directive]
//|
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     auto const lock = tor->unique_lock();
// [deviation: peer_mgr.601]
let lock = tr_torrent::unique_lock(tor);
//|
//|     TR_ASSERT(address_type == TR_AF_INET || address_type == TR_AF_INET6);
TR_ASSERT!(address_type == TR_AF_INET.0 || address_type == TR_AF_INET6.0);
//|     TR_ASSERT(list_mode == TR_PEERS_CONNECTED || list_mode == TR_PEERS_INTERESTING);
TR_ASSERT!(list_mode == TR_PEERS_CONNECTED || list_mode == TR_PEERS_INTERESTING);
//|
//|     tr_swarm const* s = tor->swarm;
let s: *const tr_swarm = (*tor).swarm;
//|
//|     // build a list of peer info objects
//|
//|     auto infos = std::vector<tr_peer_info const*>{};
let mut infos: Vec<*const tr_peer_info> = Vec::new();
//|     if (list_mode == TR_PEERS_CONNECTED) /* connected peers only */
//|     {
if list_mode == TR_PEERS_CONNECTED {
//|         auto const& peers = s->peers;
let peers = &(*s).peers;
//|         infos.reserve(std::size(peers));
infos.reserve(peers.len());
//|         for (auto const& peer : peers)
//|         {
for peer in peers.iter() {
//|             if (peer->socket_address().address().type == address_type)
//|             {
if (*peer.get_unsized()).socket_address().address().r#type.0 == address_type {
//|                 infos.emplace_back(peer->peer_info.get());
infos.push((*peer.get_unsized()).base_peer_msgs().peer_info.get() as *const tr_peer_info);
//|             }
}
//|         }
}
//|     }
//|     else /* TR_PEERS_INTERESTING */
//|     {
} else {
//|         auto const& pool = s->connectable_pool;
let pool = &(*s).connectable_pool;
//|         infos.reserve(std::size(pool));
infos.reserve(pool.len());
//|         for (auto const& [socket_address, peer_info] : pool)
//|         {
for (socket_address, peer_info) in pool.iter() {
//|             TR_ASSERT(socket_address == peer_info->listen_socket_address());
TR_ASSERT!(socket_address.operator_eq((*peer_info.get()).listen_socket_address()));
//|             if (socket_address.address().type == address_type && is_peer_interesting(tor, *peer_info))
//|             {
if socket_address.address().r#type.0 == address_type && get_peers_helpers::is_peer_interesting(&*tor, &*peer_info.get()) {
//|                 infos.emplace_back(peer_info.get());
infos.push(peer_info.get() as *const tr_peer_info);
//|             }
}
//|         }
}
//|     }
}
//|
//|     // add the N most useful peers into our return list
//|
//|     auto const n = std::min(std::size(infos), max_peer_count);
let n = std::cmp::min(infos.len(), max_peer_count);
//|     auto pex = std::vector<tr_pex>{};
let mut pex: Vec<tr_pex> = Vec::new();
//|     pex.reserve(n);
pex.reserve(n);
//|
//|     std::partial_sort(std::begin(infos), std::begin(infos) + n, std::end(infos), CompareAtomsByUsefulness);
// [gap: stl partial_sort]
infos.sort_unstable_by(|a, b| {
    if CompareAtomsByUsefulness.operator_call(&**a, &**b) {
        std::cmp::Ordering::Less
    } else if CompareAtomsByUsefulness.operator_call(&**b, &**a) {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
});
//|     infos.resize(n);
infos.truncate(n);
//|
//|     for (auto const* const info : infos)
//|     {
for info in infos.iter().copied() {
//|         auto const& socket_address = info->listen_socket_address();
let socket_address = (*info).listen_socket_address();
//|         [[maybe_unused]] auto const& addr = socket_address.address();
let addr = socket_address.address();
//|
//|         TR_ASSERT(addr.is_valid());
TR_ASSERT!(addr.is_valid__2());
//|         TR_ASSERT(addr.type == address_type);
TR_ASSERT!(addr.r#type.0 == address_type);
//|         pex.emplace_back(socket_address, info->pex_flags());
pex.push(tr_pex::new__2(socket_address.clone(), (*info).pex_flags()));
//|     }
}
//|
//|     std::sort(std::begin(pex), std::end(pex));
pex.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
//|     return pex;
return pex;
//| }
}
}
//|
//| void tr_swarm::on_torrent_started()
//| {
impl tr_swarm {
pub fn on_torrent_started(&mut self) {
//|     auto const lock = unique_lock();
// [deviation: peer_mgr.601]
// SAFETY: self is the live swarm and the guard holds only the torrent's session mutex pointer, as upstream (D-081, D-097(c))
let lock = unsafe { tr_swarm::unique_lock(self) };
//|     is_running = true;
self.is_running = true;
//|     manager->rechokeSoon();
// SAFETY: manager is the peer manager that owns this swarm, and it outlives the swarm, as upstream requires
unsafe { (*self.manager).rechokeSoon() };
//|     wishlist = std::make_unique<Wishlist>(wishlist_mediator);
self.wishlist = Some(Box::new(Wishlist::new(&mut self.wishlist_mediator)));
//| }
}
}
//|
//| void tr_swarm::on_torrent_stopped()
//| {
impl tr_swarm {
pub fn on_torrent_stopped(&mut self) {
//|     stop();
self.stop();
//| }
}
}
//|
//| void tr_peerMgrAddTorrent(tr_peerMgr* manager, tr_torrent* tor)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrAddTorrent(manager: *mut tr_peerMgr, tor: *mut tr_torrent) {
// SAFETY: tor is a live torrent that is not yet attached to a swarm, as upstream requires
unsafe {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     auto const lock = tor->unique_lock();
// [deviation: peer_mgr.601]
let lock = tr_torrent::unique_lock(tor);
//|     TR_ASSERT(tor->swarm == nullptr);
TR_ASSERT!((*tor).swarm.is_null());
//|
//|     tor->swarm = new tr_swarm{ manager, tor };
(*tor).swarm = tr_swarm::new(manager, tor);
//| }
}
}
//|
//| int8_t tr_peerMgrPieceAvailability(tr_torrent const* tor, tr_piece_index_t piece)
//| {
pub fn tr_peerMgrPieceAvailability(tor: &tr_torrent, piece: tr_piece_index_t) -> i8 {
// BUG-55b: the argument is a reference now; the body keeps its raw-pointer form.
let tor: *const tr_torrent = tor;
// SAFETY: tor is a live torrent with a swarm, as upstream requires
unsafe {
//|     if (!tor->has_metainfo())
//|     {
if !(*tor).has_metainfo() {
//|         return 0;
return 0;
//|     }
}
//|
//|     if (tor->is_seed() || tor->has_piece(piece))
//|     {
if (*tor).is_seed() || (*tor).has_piece(piece) {
//|         return -1;
return -1;
//|     }
}
//|
//|     auto const& peers = tor->swarm->peers;
let peers = &(*(*tor).swarm).peers;
//|     return std::count_if(std::begin(peers), std::end(peers), [piece](auto const& peer) { return peer->has_piece(piece); });
return peers.iter().filter(|peer| (*(peer.get_unsized() as *mut dyn tr_peer__virtual)).has_piece(piece)).count().min(i8::MAX as usize) as i8;
//| }
}
}
//|
//| void tr_peerMgrTorrentAvailability(tr_torrent const* tor, int8_t* tab, unsigned int n_tabs)
//| {
pub fn tr_peerMgrTorrentAvailability(tor: &tr_torrent, tab: &mut [i8]) {
// [deviation: peer_mgr.666] BUG-55b: a reference and a slice replace the raw pointers; an empty slice returns early (no null from_raw_parts).
if tab.is_empty() { return; }
let n_tabs: u32 = tab.len() as u32;
let tor: *const tr_torrent = tor;
// SAFETY: tab points to n_tabs writable entries, as upstream requires
unsafe {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(tab != nullptr);
TR_ASSERT!(!tab.is_empty());
//|     TR_ASSERT(n_tabs > 0);
TR_ASSERT!(n_tabs > 0);
//|
//|     std::fill_n(tab, n_tabs, int8_t{});
tab.fill(0);
//|
//|     auto const interval = tor->piece_count() / static_cast<float>(n_tabs);
let interval = (*tor).piece_count() as f32 / n_tabs as f32;
//|     for (tr_piece_index_t i = 0; i < n_tabs; ++i)
//|     {
{ let mut i: tr_piece_index_t = 0; while i < n_tabs {
//|         auto const piece = static_cast<tr_piece_index_t>(i * interval);
let piece = (i as f32 * interval) as tr_piece_index_t;
//|         tab[i] = tr_peerMgrPieceAvailability(tor, piece);
tab[i as usize] = tr_peerMgrPieceAvailability(&*tor, piece);
//|     }
i = i.wrapping_add(1); } }
//| }
}
}
//|
//| tr_swarm_stats tr_swarmGetStats(tr_swarm const* const swarm)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_swarmGetStats(swarm: *const tr_swarm) -> tr_swarm_stats {
// SAFETY: swarm is a live swarm, as upstream requires
unsafe {
//|     TR_ASSERT(swarm != nullptr);
TR_ASSERT!(!swarm.is_null());
//|
//|     auto count_active_peers = [&swarm](tr_direction dir)
//|     {
let count_active_peers = |dir: tr_direction| -> u16 {
//|         return std::count_if(
//|             std::begin(swarm->peers),
//|             std::end(swarm->peers),
//|             [dir](auto const& peer) { return peer->is_active(dir); });
(*swarm).peers.iter().filter(|peer| (*peer.get_unsized()).base_peer_msgs().is_active(dir)).count() as u16
//|     };
};
//|
//|     auto& stats = swarm->stats;
let stats = &(*swarm).stats;
//|     stats.active_peer_count[TR_UP] = count_active_peers(TR_UP);
stats.borrow_mut().active_peer_count[TR_UP.0 as usize] = count_active_peers(TR_UP);
//|     stats.active_peer_count[TR_DOWN] = count_active_peers(TR_DOWN);
stats.borrow_mut().active_peer_count[TR_DOWN.0 as usize] = count_active_peers(TR_DOWN);
//|     stats.active_webseed_count = swarm->count_active_webseeds(tr_time_msec());
stats.borrow_mut().active_webseed_count = (*swarm).count_active_webseeds(tr_time_msec());
//|     return stats;
return *stats.borrow();
//| }
}
}
//|
//| /* count how many bytes we want that connected peers have */
//| uint64_t tr_peerMgrGetDesiredAvailable(tr_torrent const* tor)
//| {
pub fn tr_peerMgrGetDesiredAvailable(tor: &tr_torrent) -> u64 {
// BUG-55b: the argument is a reference now; the body keeps its raw-pointer form.
let tor: *const tr_torrent = tor;
// SAFETY: tor is a live torrent, as upstream requires
unsafe {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|
//|     // common shortcuts...
//|
//|     if (!tor->is_running() || tor->is_stopping() || tor->is_done() || !tor->has_metainfo())
//|     {
if !(*tor).is_running() || (*tor).is_stopping() || (*tor).is_done() || !(*tor).has_metainfo() {
//|         return 0;
return 0;
//|     }
}
//|
//|     tr_swarm const* const swarm = tor->swarm;
let swarm: *const tr_swarm = (*tor).swarm;
//|     if (swarm == nullptr || std::empty(swarm->peers))
//|     {
if swarm.is_null() || (*swarm).peers.is_empty() {
//|         return 0;
return 0;
//|     }
}
//|
//|     auto available = tr_bitfield{ tor->piece_count() };
let mut available = tr_bitfield::new((*tor).piece_count() as usize);
//|     for (auto const& peer : swarm->peers)
//|     {
for peer in (*swarm).peers.iter() {
//|         available |= peer->has();
available.operator_bitor_assign((*peer.get_unsized()).has());
//|     }
}
//|
//|     if (available.has_all())
//|     {
if available.has_all() {
//|         return tor->left_until_done();
// SAFETY: tor is a live torrent (upstream contract).
return (*tor).left_until_done();
//|     }
}
//|
//|     auto desired_available = uint64_t{};
let mut desired_available: u64 = 0;
//|
//|     for (tr_piece_index_t i = 0, n = tor->piece_count(); i < n; ++i)
//|     {
{ let mut i: tr_piece_index_t = 0; let n = (*tor).piece_count(); while i < n {
//|         if (tor->piece_is_wanted(i) && available.test(i))
//|         {
if (*tor).piece_is_wanted(i) && available.test(i as usize) {
//|             desired_available += tor->count_missing_bytes_in_piece(i);
desired_available = desired_available.wrapping_add((*tor).count_missing_bytes_in_piece(i) as u64);
//|         }
}
//|     }
i = i.wrapping_add(1); } }
//|
//|     TR_ASSERT(desired_available <= tor->total_size());
TR_ASSERT!(desired_available <= (*tor).total_size());
//|     return desired_available;
return desired_available;
//| }
}
}
//|
//| tr_webseed_view tr_peerMgrWebseed(tr_torrent const* tor, size_t i)
//| {
pub fn tr_peerMgrWebseed(tor: &tr_torrent, i: usize) -> tr_webseed_view {
// BUG-55b: the argument is a reference now; the body keeps its raw-pointer form.
let tor: *const tr_torrent = tor;
// SAFETY: tor is a live torrent with a swarm, as upstream requires
unsafe {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(tor->swarm != nullptr);
TR_ASSERT!(!(*tor).swarm.is_null());
//|     size_t const n = std::size(tor->swarm->webseeds);
let n = (*(*tor).swarm).webseeds.len();
//|     TR_ASSERT(i < n);
TR_ASSERT!(i < n);
//|
//|     return i >= n ? tr_webseed_view{} : tor->swarm->webseeds[i]->get_view();
// [deviation: peer_mgr.503]
return if i >= n { tr_webseed_view::default() } else { (&(*(*tor).swarm).webseeds)[i].as_ref().unwrap().get_view() };
//| }
}
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace peer_stat_helpers
//| {
mod peer_stat_helpers {
    use super::*;
//|
//| [[nodiscard]] auto get_peer_stats(tr_peerMsgs const* peer, time_t now, uint64_t now_msec)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn get_peer_stats(peer: *const dyn tr_peerMsgs__virtual, now: i64, now_msec: u64) -> tr_peer_stat {
// SAFETY: peer is a live peer of a swarm, as upstream requires
unsafe {
//|     auto stats = tr_peer_stat{};
let mut stats = tr_peer_stat::new();
//|
//|     auto const [addr, port] = peer->socket_address();
let socket_address = (*peer).socket_address();
let addr = socket_address.address();
let port = socket_address.port();
//|
//|     addr.display_name(stats.addr, sizeof(stats.addr));
addr.display_name(&mut stats.addr);
//|     stats.client = peer->user_agent().c_str();
stats.client = (*peer).base_peer_msgs().user_agent().c_str();
//|     stats.peer_id = peer->peer_id();
stats.peer_id = *(*peer).base_peer_msgs().peer_id();
//|     stats.port = port.host();
stats.port = port.host();
//|     stats.from = peer->peer_info->from_first();
stats.from = (*(*peer).base_peer_msgs().peer_info.get()).from_first().0;
//|     stats.progress = peer->percent_done();
stats.progress = (*(peer as *const dyn tr_peer__virtual)).percent_done();
//|     stats.isUTP = peer->is_utp_connection();
stats.isUTP = (*peer).base_peer_msgs().is_utp_connection();
//|     stats.isEncrypted = peer->is_encrypted();
stats.isEncrypted = (*peer).base_peer_msgs().is_encrypted();
//|     stats.rateToPeer_KBps = peer->get_piece_speed(now_msec, TR_CLIENT_TO_PEER).count(Speed::Units::KByps);
stats.rateToPeer_KBps = (*peer).get_piece_speed(now_msec, TR_CLIENT_TO_PEER).count(SpeedUnits::KByps);
//|     stats.rateToClient_KBps = peer->get_piece_speed(now_msec, TR_PEER_TO_CLIENT).count(Speed::Units::KByps);
stats.rateToClient_KBps = (*peer).get_piece_speed(now_msec, TR_PEER_TO_CLIENT).count(SpeedUnits::KByps);
//|     stats.peerIsChoked = peer->peer_is_choked();
stats.peerIsChoked = (*peer).base_peer_msgs().peer_is_choked();
//|     stats.peerIsInterested = peer->peer_is_interested();
stats.peerIsInterested = (*peer).base_peer_msgs().peer_is_interested();
//|     stats.clientIsChoked = peer->client_is_choked();
stats.clientIsChoked = (*peer).base_peer_msgs().client_is_choked();
//|     stats.clientIsInterested = peer->client_is_interested();
stats.clientIsInterested = (*peer).base_peer_msgs().client_is_interested();
//|     stats.isIncoming = peer->is_incoming_connection();
stats.isIncoming = (*peer).base_peer_msgs().is_incoming_connection();
//|     stats.isDownloadingFrom = peer->is_active(TR_PEER_TO_CLIENT);
stats.isDownloadingFrom = (*peer).base_peer_msgs().is_active(TR_PEER_TO_CLIENT);
//|     stats.isUploadingTo = peer->is_active(TR_CLIENT_TO_PEER);
stats.isUploadingTo = (*peer).base_peer_msgs().is_active(TR_CLIENT_TO_PEER);
//|     stats.isSeed = peer->is_seed();
stats.isSeed = (*(peer as *const dyn tr_peer__virtual)).is_seed();
//|
//|     stats.blocksToPeer = peer->blocks_sent_to_peer.count(now, CancelHistorySec);
stats.blocksToPeer = (*peer).base_peer_msgs().base.blocks_sent_to_peer.count(now, CancelHistorySec as u32) as u32;
//|     stats.blocksToClient = peer->blocks_sent_to_client.count(now, CancelHistorySec);
stats.blocksToClient = (*peer).base_peer_msgs().base.blocks_sent_to_client.count(now, CancelHistorySec as u32) as u32;
//|     stats.cancelsToPeer = peer->cancels_sent_to_peer.count(now, CancelHistorySec);
stats.cancelsToPeer = (*peer).base_peer_msgs().base.cancels_sent_to_peer.count(now, CancelHistorySec as u32) as u32;
//|     stats.cancelsToClient = peer->cancels_sent_to_client.count(now, CancelHistorySec);
stats.cancelsToClient = (*peer).base_peer_msgs().base.cancels_sent_to_client.count(now, CancelHistorySec as u32) as u32;
//|
//|     stats.bytes_to_peer = peer->bytes_sent_to_peer.count(now, CancelHistorySec);
stats.bytes_to_peer = (*peer).base_peer_msgs().base.bytes_sent_to_peer.count(now, CancelHistorySec as u32) as usize;
//|     stats.bytes_to_client = peer->bytes_sent_to_client.count(now, CancelHistorySec);
stats.bytes_to_client = (*peer).base_peer_msgs().base.bytes_sent_to_client.count(now, CancelHistorySec as u32) as usize;
//|
//|     stats.activeReqsToPeer = peer->active_req_count(TR_CLIENT_TO_PEER);
stats.activeReqsToPeer = (*peer).active_req_count(TR_CLIENT_TO_PEER);
//|     stats.activeReqsToClient = peer->active_req_count(TR_PEER_TO_CLIENT);
stats.activeReqsToClient = (*peer).active_req_count(TR_PEER_TO_CLIENT);
//|
//|     char* pch = stats.flagStr;
let mut pch: *mut u8 = stats.flagStr.as_mut_ptr();
//|
//|     if (stats.isUTP)
//|     {
if stats.isUTP {
//|         *pch++ = 'T';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'T'; pch = pch.add(1); }
//|     }
}
//|
//|     if (peer->swarm->optimistic == peer)
//|     {
// [deviation: peer_mgr.501]
if std::ptr::addr_eq((*(*peer).base_peer_msgs().base.swarm).optimistic, peer) {
//|         *pch++ = 'O';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'O'; pch = pch.add(1); }
//|     }
}
//|
//|     if (stats.isDownloadingFrom)
//|     {
if stats.isDownloadingFrom {
//|         *pch++ = 'D';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'D'; pch = pch.add(1); }
//|     }
//|     else if (stats.clientIsInterested)
//|     {
} else if stats.clientIsInterested {
//|         *pch++ = 'd';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'd'; pch = pch.add(1); }
//|     }
}
//|
//|     if (stats.isUploadingTo)
//|     {
if stats.isUploadingTo {
//|         *pch++ = 'U';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'U'; pch = pch.add(1); }
//|     }
//|     else if (stats.peerIsInterested)
//|     {
} else if stats.peerIsInterested {
//|         *pch++ = 'u';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'u'; pch = pch.add(1); }
//|     }
}
//|
//|     if (!stats.clientIsChoked && !stats.clientIsInterested)
//|     {
if !stats.clientIsChoked && !stats.clientIsInterested {
//|         *pch++ = 'K';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'K'; pch = pch.add(1); }
//|     }
}
//|
//|     if (!stats.peerIsChoked && !stats.peerIsInterested)
//|     {
if !stats.peerIsChoked && !stats.peerIsInterested {
//|         *pch++ = '?';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'?'; pch = pch.add(1); }
//|     }
}
//|
//|     if (stats.isEncrypted)
//|     {
if stats.isEncrypted {
//|         *pch++ = 'E';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'E'; pch = pch.add(1); }
//|     }
}
//|
//|     if (stats.from == TR_PEER_FROM_DHT)
//|     {
if stats.from == TR_PEER_FROM_DHT.0 {
//|         *pch++ = 'H';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'H'; pch = pch.add(1); }
//|     }
//|     else if (stats.from == TR_PEER_FROM_PEX)
//|     {
} else if stats.from == TR_PEER_FROM_PEX.0 {
//|         *pch++ = 'X';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'X'; pch = pch.add(1); }
//|     }
}
//|
//|     if (stats.isIncoming)
//|     {
if stats.isIncoming {
//|         *pch++ = 'I';
// SAFETY: pch stays inside stats.flagStr (at most 12 flags and the terminator fit in its 32 bytes), as upstream
unsafe { *pch = b'I'; pch = pch.add(1); }
//|     }
}
//|
//|     *pch = '\0';
// SAFETY: pch points inside stats.flagStr, as upstream
unsafe { *pch = 0; }
//|
//|     return stats;
return stats;
//| }
}
}
//|
//| } // namespace peer_stat_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_peer_stat* tr_peerMgrPeerStats(tr_torrent const* tor, size_t* setme_count)
//| {
pub fn tr_peerMgrPeerStats(tor: &tr_torrent) -> Box<[tr_peer_stat]> {
// BUG-55b: reference argument, and the stats are returned as an owned slice instead of a leaked pointer plus out-count.
let tor: *const tr_torrent = tor;
// SAFETY: tor is a live torrent with a swarm, as upstream requires
unsafe {
//|     TR_ASSERT(tr_isTorrent(tor));
TR_ASSERT!(tr_isTorrent_ptr(tor));
//|     TR_ASSERT(tor->swarm->manager != nullptr);
TR_ASSERT!(!(*(*tor).swarm).manager.is_null());
//|
//|     auto const peers = tor->swarm->peers;
// [deviation: peer_mgr.662] the lock is taken before the peer snapshot (BUG-02); the //| lines below keep upstream order
let lock = tr_torrent::unique_lock(tor);
let peers = (*(*tor).swarm).peers.clone();
//|     auto const n = std::size(peers);
let n = peers.len();
//|     auto* const ret = new tr_peer_stat[n];
let mut ret: Vec<tr_peer_stat> = Vec::with_capacity(n);
//|
//|     auto const lock = tor->unique_lock();
//|     auto const now = tr_time();
let now = tr_time();
//|     auto const now_msec = tr_time_msec();
let now_msec = tr_time_msec();
//|     std::transform(
//|         std::begin(peers),
//|         std::end(peers),
//|         ret,
//|         [&now, &now_msec](auto const& peer) { return peer_stat_helpers::get_peer_stats(peer.get(), now, now_msec); });
// [deviation: peer_mgr.603]
shim::transform(&peers, shim::back_inserter(&mut ret), |peer| peer_stat_helpers::get_peer_stats(peer.get_unsized(), now, now_msec));
//|
//|     *setme_count = n;
// (the count is the slice length)
//|     return ret;
return ret.into_boxed_slice();
//| }
}
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace update_interest_helpers
//| {
mod update_interest_helpers {
    use super::*;
//| /* does this peer have any pieces that we want? */
//| [[nodiscard]] bool isPeerInteresting(
//|     tr_torrent const* const tor,
//|     std::vector<bool> const& piece_is_interesting,
//|     tr_peerMsgs const* const peer)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn isPeerInteresting(tor: *const tr_torrent, piece_is_interesting: &Vec<bool>, peer: *const dyn tr_peerMsgs__virtual) -> bool {
// SAFETY: tor and peer are live objects of the swarm, as upstream requires
unsafe {
//|     /* these cases should have already been handled by the calling code... */
//|     TR_ASSERT(!tor->is_done());
TR_ASSERT!(!(*tor).is_done());
//|     TR_ASSERT(tor->client_can_download());
TR_ASSERT!((*tor).client_can_download());
//|
//|     if (peer->is_seed())
//|     {
if (*(peer as *const dyn tr_peer__virtual)).is_seed() {
//|         return true;
return true;
//|     }
}
//|
//|     for (tr_piece_index_t i = 0; i < tor->piece_count(); ++i)
//|     {
{ let mut i: tr_piece_index_t = 0; while i < (*tor).piece_count() {
//|         if (piece_is_interesting[i] && peer->has_piece(i))
//|         {
if piece_is_interesting[i as usize] && (*(peer as *const dyn tr_peer__virtual)).has_piece(i) {
//|             return true;
return true;
//|         }
}
//|     }
i = i.wrapping_add(1); } }
//|
//|     return false;
return false;
//| }
}
}
//|
//| // determine which peers to show interest in
//| void updateInterest(tr_swarm* swarm)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn updateInterest(swarm: *mut tr_swarm) {
// SAFETY: swarm is the live swarm of a torrent, as upstream requires
unsafe {
//|     // sometimes this function isn't necessary
//|     auto const* const tor = swarm->tor;
let tor: *const tr_torrent = (*swarm).tor;
//|     if (tor->is_done() || !tor->client_can_download())
//|     {
if (*tor).is_done() || !(*tor).client_can_download() {
//|         return;
return;
//|     }
}
//|
//|     if (auto const& peers = swarm->peers; !std::empty(peers))
//|     {
{ let peers = &(*swarm).peers; if !peers.is_empty() {
//|         auto const n = tor->piece_count();
let n = (*tor).piece_count();
//|
//|         // build a bitfield of interesting pieces...
//|         auto piece_is_interesting = std::vector<bool>(n);
let mut piece_is_interesting: Vec<bool> = vec![false; n as usize];
//|         for (tr_piece_index_t i = 0U; i < n; ++i)
//|         {
{ let mut i: tr_piece_index_t = 0; while i < n {
//|             piece_is_interesting[i] = tor->piece_is_wanted(i) && !tor->has_piece(i);
piece_is_interesting[i as usize] = (*tor).piece_is_wanted(i) && !(*tor).has_piece(i);
//|         }
i = i.wrapping_add(1); } }
//|
//|         for (auto const& peer : peers)
//|         {
for peer in peers.iter() {
//|             peer->set_interested(isPeerInteresting(tor, piece_is_interesting, peer.get()));
(*peer.get_unsized()).set_interested(isPeerInteresting(tor, &piece_is_interesting, peer.get_unsized()));
//|         }
}
//|     }
} }
//| }
}
}
//| } // namespace update_interest_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace rechoke_uploads_helpers
//| {
// [no-equivalent: named namespace in an anonymous namespace; private mod, items pub]
mod rechoke_uploads_helpers {
    use super::*;
//| struct ChokeData
//| {
//|     ChokeData(tr_peerMsgs* msgs, Speed rate, uint8_t salt, bool is_interested, bool was_choked, bool is_choked)
//|         : msgs_{ msgs }
//|         , rate_{ rate }
//|         , salt_{ salt }
//|         , is_interested_{ is_interested }
//|         , was_choked_{ was_choked }
//|         , is_choked_{ is_choked }
//|     {
impl ChokeData {
    pub fn new(msgs: *mut dyn tr_peerMsgs__virtual, rate: tr_peer__Speed, salt: u8, is_interested: bool, was_choked: bool, is_choked: bool) -> Self {
        Self {
            msgs_: msgs,
            rate_: rate,
            salt_: salt,
            is_interested_: is_interested,
            was_choked_: was_choked,
            is_choked_: is_choked,
        }
//|     }
    }
}
//|
//|     tr_peerMsgs* msgs_;
// [no-equivalent: field; see struct ChokeData below]
//|     Speed rate_;
// [no-equivalent: field; see struct ChokeData below]
//|     uint8_t salt_;
// [no-equivalent: field; see struct ChokeData below]
//|     bool is_interested_;
// [no-equivalent: field; see struct ChokeData below]
//|     bool was_choked_;
// [no-equivalent: field; see struct ChokeData below]
//|     bool is_choked_;
// [no-equivalent: field; see struct ChokeData below]
//|
//|     [[nodiscard]] constexpr auto compare(ChokeData const& that) const noexcept // <=>
//|     {
impl ChokeData {
    pub fn compare(&self, that: &ChokeData) -> i32 {
//|         // prefer higher overall speeds
//|         if (auto const val = tr_compare_3way(rate_, that.rate_); val != 0)
//|         {
{ let val = tr_compare_3way(&self.rate_, &that.rate_);
if val != 0 {
//|             return -val;
            return -val;
//|         }
} }
//|
//|         if (was_choked_ != that.was_choked_) // prefer unchoked
//|         {
        if self.was_choked_ != that.was_choked_ {
//|             return was_choked_ ? 1 : -1;
            return if self.was_choked_ { 1 } else { -1 };
//|         }
        }
//|
//|         return tr_compare_3way(salt_, that.salt_);
        return tr_compare_3way(&self.salt_, &that.salt_);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator<(ChokeData const& that) const noexcept
//|     {
impl ChokeData {
    pub fn operator_lt(&self, that: &ChokeData) -> bool {
//|         return compare(that) < 0;
        return self.compare(that) < 0;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChokeData {
    pub msgs_: *mut dyn tr_peerMsgs__virtual,
    pub rate_: tr_peer__Speed,
    pub salt_: u8,
    pub is_interested_: bool,
    pub was_choked_: bool,
    pub is_choked_: bool,
}
//|
//| /* get a rate for deciding which peers to choke and unchoke. */
//| [[nodiscard]] auto get_rate(tr_torrent const* tor, tr_peer const* peer, uint64_t now)
//| {
pub fn get_rate(tor: &tr_torrent, peer: &dyn tr_peer__virtual, now: u64) -> tr_peer__Speed {
//|     if (tor->is_done())
//|     {
    if tor.is_done() {
//|         return peer->get_piece_speed(now, TR_CLIENT_TO_PEER);
        return peer.get_piece_speed(now, TR_CLIENT_TO_PEER);
//|     }
    }
//|
//|     // downloading a private torrent... take upload speed into account
//|     // because there may only be a small window of opportunity to share
//|     if (tor->is_private())
//|     {
    if tor.is_private() {
//|         return peer->get_piece_speed(now, TR_PEER_TO_CLIENT) + peer->get_piece_speed(now, TR_CLIENT_TO_PEER);
        return peer.get_piece_speed(now, TR_PEER_TO_CLIENT).operator_add(&peer.get_piece_speed(now, TR_CLIENT_TO_PEER));
//|     }
    }
//|
//|     // downloading a public torrent
//|     return peer->get_piece_speed(now, TR_PEER_TO_CLIENT);
    return peer.get_piece_speed(now, TR_PEER_TO_CLIENT);
//| }
}
//|
//| // an optimistically unchoked peer is immune from rechoking
//| // for this many calls to rechokeUploads().
//| auto constexpr OptimisticUnchokeMultiplier = uint8_t{ 4 };
pub const OptimisticUnchokeMultiplier: u8 = 4;
//|
//| void rechokeUploads(tr_swarm* s, uint64_t const now)
//| {
// [deviation: peer_mgr.604]
// SAFETY: s is the live swarm and is reached only through this raw pointer, so no `&mut` to it is live across set_choke (D-075(e), D-097(b))
pub unsafe fn rechokeUploads(s: *mut tr_swarm, now: u64) {
//|     auto const lock = s->unique_lock();
    // [deviation: peer_mgr.601]
    let lock = tr_swarm::unique_lock(s);
//|
//|     auto& peers = s->peers;
// [no-equivalent: reference alias; the Rust code below names (*s).peers directly]
//|     auto const peer_count = std::size(peers);
    let peer_count = (*s).peers.len();
//|     auto choked = std::vector<ChokeData>{};
    let mut choked: Vec<ChokeData> = Vec::new();
//|     choked.reserve(peer_count);
    choked.reserve(peer_count);
//|     auto const* const session = s->manager->session;
    // SAFETY: the manager owns every swarm and outlives this pulse, as upstream.
    let session: *mut tr_session = unsafe { (*(*s).manager).session };
//|     bool const choke_all = !s->tor->client_can_upload();
    // SAFETY: (*s).tor is the live torrent of this swarm, as upstream.
    let choke_all = unsafe { !(*(*s).tor).client_can_upload() };
//|     bool const is_maxed_out = s->tor->bandwidth().is_maxed_out(TR_UP, now);
    // SAFETY: (*s).tor is the live torrent of this swarm, as upstream.
    let is_maxed_out = unsafe { (*(*s).tor).bandwidth().is_maxed_out(TR_UP, now) };
//|
//|     /* an optimistic unchoke peer's "optimistic"
//|      * state lasts for N calls to rechokeUploads(). */
    // an optimistic unchoke peer's "optimistic" state lasts for N calls to rechokeUploads().
//|     if (s->optimistic_unchoke_time_scaler > 0)
//|     {
    if (*s).optimistic_unchoke_time_scaler > 0 {
//|         --s->optimistic_unchoke_time_scaler;
        (*s).optimistic_unchoke_time_scaler = (*s).optimistic_unchoke_time_scaler.wrapping_sub(1);
//|     }
    }
//|     else
//|     {
    else {
//|         s->optimistic = nullptr;
        // [deviation: peer_mgr.500]
        (*s).optimistic = null_peer_msgs();
//|     }
    }
//|
//|     /* sort the peers by preference and rate */
//|     auto salter = tr_salt_shaker{};
    let mut salter = tr_salt_shaker::<u8, 1024>::default();
//|     for (auto const& peer : peers)
//|     {
    for peer in (*s).peers.iter() {
//|         if (peer->peer_info->is_upload_only())
//|         {
        // SAFETY: the peer is live in the swarm for this pulse, as upstream.
        if unsafe { (*(*peer.get_unsized()).base_peer_msgs_mut().peer_info.get()).is_upload_only() } {
//|             /* choke seeds and partial seeds */
//|             peer->set_choke(true);
            // SAFETY: the peer is live in the swarm for this pulse, as upstream.
            unsafe { (*peer.get_unsized()).set_choke(true) };
//|         }
        }
//|         else if (choke_all)
//|         {
        else if choke_all {
//|             /* choke everyone if we're not uploading */
//|             peer->set_choke(true);
            // SAFETY: the peer is live in the swarm for this pulse, as upstream.
            unsafe { (*peer.get_unsized()).set_choke(true) };
//|         }
        }
//|         else if (peer.get() != s->optimistic)
//|         {
        // [deviation: peer_mgr.501]
        else if !std::ptr::addr_eq(peer.get_unsized(), (*s).optimistic) {
//|             choked.emplace_back(
//|                 peer.get(),
//|                 get_rate(s->tor, peer.get(), now),
//|                 salter(),
//|                 peer->peer_is_interested(),
//|                 peer->peer_is_choked(),
//|                 true);
            choked.push(ChokeData::new(
                peer.get_unsized(),
                // SAFETY: the torrent and the peer are live for this rechoke pass, as upstream.
                unsafe { get_rate(&*(*s).tor, &*(peer.get_unsized() as *const dyn tr_peer__virtual), now) },
                salter.operator_call(),
                // SAFETY: the peer is live in the swarm for this pulse, as upstream.
                unsafe { (*peer.get_unsized()).base_peer_msgs().peer_is_interested() },
                // SAFETY: the peer is live in the swarm for this pulse, as upstream.
                unsafe { (*peer.get_unsized()).base_peer_msgs().peer_is_choked() },
                true,
            ));
//|         }
        }
//|     }
    }
//|
//|     std::sort(std::begin(choked), std::end(choked));
    choked.sort_unstable_by(|a, b| {
        if a.operator_lt(b) {
            std::cmp::Ordering::Less
        } else if b.operator_lt(a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
//|
//|     /**
//|      * Reciprocation and number of uploads capping is managed by unchoking
//|      * the N peers which have the best upload rate and are interested.
//|      * This maximizes the client's download rate. These N peers are
//|      * referred to as downloaders, because they are interested in downloading
//|      * from the client.
//|      *
//|      * Peers which have a better upload rate (as compared to the downloaders)
//|      * but aren't interested get unchoked. If they become interested, the
//|      * downloader with the worst upload rate gets choked. If a client has
//|      * a complete file, it uses its upload rate rather than its download
//|      * rate to decide which peers to unchoke.
//|      *
//|      * If our bandwidth is maxed out, don't unchoke any more peers.
//|      */
//|     auto checked_choke_count = size_t{ 0U };
//|     auto unchoked_interested = size_t{ 0U };
    let mut checked_choke_count: usize = 0;
    let mut unchoked_interested: usize = 0;
//|
//|     for (auto& item : choked)
//|     {
    for item in choked.iter_mut() {
//|         if (unchoked_interested >= session->uploadSlotsPerTorrent())
//|         {
        // SAFETY: the session outlives the manager and the swarm, as upstream.
        if unchoked_interested >= unsafe { (*session).uploadSlotsPerTorrent() } as usize {
//|             break;
            break;
//|         }
        }
//|
//|         item.is_choked_ = is_maxed_out ? item.was_choked_ : false;
        item.is_choked_ = if is_maxed_out { item.was_choked_ } else { false };
//|
//|         ++checked_choke_count;
        checked_choke_count = checked_choke_count.wrapping_add(1);
//|
//|         if (item.is_interested_)
//|         {
        if item.is_interested_ {
//|             ++unchoked_interested;
            unchoked_interested = unchoked_interested.wrapping_add(1);
//|         }
        }
//|     }
    }
//|
//|     /* optimistic unchoke */
//|     if (s->optimistic == nullptr && !is_maxed_out && checked_choke_count < std::size(choked))
//|     {
    /* optimistic unchoke */
    if (*s).optimistic.is_null() && !is_maxed_out && checked_choke_count < choked.len() {
//|         auto rand_pool = std::vector<ChokeData*>{};
        let mut rand_pool: Vec<*mut ChokeData> = Vec::new();
//|
//|         for (auto i = checked_choke_count, n = std::size(choked); i < n; ++i)
//|         {
{ let mut i = checked_choke_count; let n = choked.len(); while i < n {
//|             if (choked[i].is_interested_)
//|             {
            if choked[i].is_interested_ {
//|                 rand_pool.push_back(&choked[i]);
                rand_pool.push(&mut choked[i] as *mut ChokeData);
//|             }
            }
//|         }
            i = i.wrapping_add(1); } }
//|
//|         if (auto const n = std::size(rand_pool); n != 0)
//|         {
{ let n = rand_pool.len(); if n != 0 {
//|             auto* c = rand_pool[tr_rand_int(n)];
            let c: *mut ChokeData = rand_pool[tr_rand_int(n)];
//|             c->is_choked_ = false;
            // SAFETY: c is a live connection held by the swarm's pool, as upstream.
            unsafe { (*c).is_choked_ = false };
//|             s->optimistic = c->msgs_;
//|             s->optimistic_unchoke_time_scaler = OptimisticUnchokeMultiplier;
            // SAFETY: c is a live connection held by the swarm's pool, as upstream.
            (*s).optimistic = unsafe { (*c).msgs_ };
            (*s).optimistic_unchoke_time_scaler = OptimisticUnchokeMultiplier;
//|         }
} }
//|     }
    }
//|
//|     for (auto& item : choked)
//|     {
    for item in choked.iter() {
//|         item.msgs_->set_choke(item.is_choked_);
        // SAFETY: msgs_ is a live peer of this swarm, as upstream requires
        unsafe { (*item.msgs_).set_choke(item.is_choked_) };
//|     }
    }
//| }
}
//| } // namespace rechoke_uploads_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgr::rechoke_pulse() const
//| {
impl tr_peerMgr {
    // [deviation: peer_mgr.604]
    // SAFETY: the manager is live for the whole pulse and is reached only through this raw pointer, so no `&mut` to it is live across re-entrant calls (D-075(e), D-097(b))
    pub unsafe fn rechoke_pulse(this: *const Self) {
//|     using namespace update_interest_helpers;
    // [no-equivalent: using-directive]
//|     using namespace rechoke_uploads_helpers;
    // [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
        let lock = (*this).unique_lock();
//|     auto const now = tr_time_msec();
        let now = tr_time_msec();
//|
//|     for (auto* const tor : torrents_)
//|     {
        // SAFETY: torrents_ is the live torrent table of the session, as upstream requires
        for tor in unsafe { (*(*this).torrents_).iter().copied() } {
//|         if (tor->is_running())
//|         {
            // SAFETY: tor is a live torrent of the session's list, as upstream.
            if unsafe { (*tor).is_running() } {
//|             // possibly stop torrents that have seeded enough
                // possibly stop torrents that have seeded enough
//|             tor->stop_if_seed_limit_reached();
                // [deviation: torrent.557] raw-receiver form, no `&mut tr_torrent` across the session callbacks.
                // SAFETY: tor is a live torrent of the session's list, as upstream.
                unsafe { tr_torrent::stop_if_seed_limit_reached(tor) };
//|         }
            }
//|
//|         if (tor->is_running())
//|         {
            // SAFETY: tor is a live torrent of the session's list, as upstream.
            if unsafe { (*tor).is_running() } {
//|             if (auto* const swarm = tor->swarm; swarm->stats.peer_count > 0)
//|             {
                // SAFETY: tor is a live torrent of the session's list, as upstream.
{ let swarm: *mut tr_swarm = unsafe { (*tor).swarm };
                // SAFETY: swarm is live for this pulse, and its stats cell is only borrowed here, as upstream.
                if unsafe { (*swarm).stats.borrow().peer_count } > 0 {
//|                 rechokeUploads(swarm, now);
                    // SAFETY: swarm is the live swarm of tor, as upstream requires
                    rechoke_uploads_helpers::rechokeUploads(swarm, now);
//|                 updateInterest(swarm);
                    update_interest_helpers::updateInterest(swarm);
//|             }
                } }
//|         }
            }
//|     }
        }
//| }
    } }
//|
//| // --- Life and Death
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace disconnect_helpers
//| {
// [no-equivalent: named namespace in an anonymous namespace; private mod, items pub]
mod disconnect_helpers {
    use super::*;
//| // when many peers are available, keep idle ones this long
//| auto constexpr MinUploadIdleSecs = time_t{ 60 };
    pub const MinUploadIdleSecs: i64 = 60;
//|
//| // when few peers are available, keep idle ones this long
//| auto constexpr MaxUploadIdleSecs = time_t{ 60 * 5 };
    pub const MaxUploadIdleSecs: i64 = 60 * 5;
//|
//| [[nodiscard]] bool shouldPeerBeClosed(tr_swarm const* s, tr_peerMsgs const* peer, size_t peer_count, time_t const now)
//| {
    pub fn shouldPeerBeClosed(s: &tr_swarm, peer: &dyn tr_peerMsgs__virtual, peer_count: usize, now: i64) -> bool {
//|     /* if it's marked for purging, close it */
//|     if (peer->is_disconnecting())
//|     {
        if peer.base_peer_msgs().is_disconnecting() {
//|         tr_logAddTraceSwarm(s, fmt::format("purging peer {} because its is_disconnecting_ flag is set", peer->display_name()));
            tr_logAddTraceSwarm!(s, bformat!("purging peer {} because its is_disconnecting_ flag is set", shim::B(&peer.display_name())));
//|         return true;
            return true;
//|     }
        }
//|
//|     auto const* tor = s->tor;
//|     auto const& info = peer->peer_info;
        // SAFETY: tor and the peer info are live, as upstream requires
        let tor: &tr_torrent = unsafe { &*s.tor };
        // SAFETY: the peer info is owned by the peer, which is live during this call, as upstream.
        let info: &tr_peer_info = unsafe { &*peer.base_peer_msgs().peer_info.get() };
//|
//|     /* disconnect if we're both seeds or partial seeds and enough time has passed for PEX */
//|     if (tor->is_done() && info->is_upload_only())
//|     {
        /* disconnect if we're both seeds or partial seeds and enough time has passed for PEX */
        if tor.is_done() && info.is_upload_only() {
//|         return !tor->allows_pex() || info->idle_secs(now).value_or(0U) >= 30U;
            return !tor.allows_pex() || info.idle_secs(now).unwrap_or(0) >= 30;
//|     }
        }
//|
//|     /* disconnect if it's been too long since piece data has been transferred.
//|      * this is on a sliding scale based on number of available peers... */
//|     {
        {
//|         auto const relax_strictness_if_fewer_than_n = static_cast<size_t>(std::lround(tor->peer_limit() * 0.9));
            let relax_strictness_if_fewer_than_n: usize = (tor.peer_limit() as f64 * 0.9).round() as usize;
//|         /* if we have >= relaxIfFewerThan, strictness is 100%.
//|          * if we have zero connections, strictness is 0% */
//|         float const strictness = peer_count >= relax_strictness_if_fewer_than_n ?
//|             1.0 :
//|             peer_count / (float)relax_strictness_if_fewer_than_n;
            let strictness: f32 = if peer_count >= relax_strictness_if_fewer_than_n {
                1.0
            } else {
                peer_count as f32 / relax_strictness_if_fewer_than_n as f32
            };
//|         auto const lo = MinUploadIdleSecs;
            let lo: i64 = MinUploadIdleSecs;
//|         auto const hi = MaxUploadIdleSecs;
            let hi: i64 = MaxUploadIdleSecs;
//|         time_t const limit = hi - ((hi - lo) * strictness);
            let limit: i64 = (hi as f32 - ((hi - lo) as f32 * strictness)) as i64;
//|
//|         if (auto const idle_secs = info->idle_secs(now); idle_secs && *idle_secs > limit)
//|         {
{ let idle_secs = info.idle_secs(now); if idle_secs.is_some_and(|secs| secs > limit) { let idle_secs = idle_secs.unwrap();
//|             tr_logAddTraceSwarm(
//|                 s,
//|                 fmt::format(
//|                     "purging peer {} because it's been {} secs since we shared anything",
//|                     peer->display_name(),
//|                     *idle_secs));
                tr_logAddTraceSwarm!(s, bformat!("purging peer {} because it's been {} secs since we shared anything", shim::B(&peer.display_name()), idle_secs));
//|             return true;
                return true;
//|         }
} }
//|     }
        }
//|
//|     return false;
        return false;
//| }
    }
//|
//| void close_peer(std::shared_ptr<tr_peerMsgs> const& peer)
//| {
    pub fn close_peer(peer: &shim::SharedPtr<dyn tr_peerMsgs__virtual>) {
//|     TR_ASSERT(peer);
        TR_ASSERT!(peer.is_some());
//|     peer->swarm->remove_peer(peer);
        // SAFETY: peer is a live peer of its swarm, as upstream requires
        unsafe { (*(*peer.get_unsized()).base_peer_msgs_mut().base.swarm).remove_peer(peer) };
//| }
    }
//|
//| constexpr struct
//| {
// [no-equivalent: anonymous struct type of the comparator object; a unit struct with its members]
    struct ComparePeerByMostActive;
    impl ComparePeerByMostActive {
//|     [[nodiscard]] static int compare(std::shared_ptr<tr_peerMsgs> const& a, std::shared_ptr<tr_peerMsgs> const& b) // <=>
//|     {
        pub fn compare(a: &shim::SharedPtr<dyn tr_peerMsgs__virtual>, b: &shim::SharedPtr<dyn tr_peerMsgs__virtual>) -> i32 {
            // SAFETY: a and b are live peers with live infos and swarms, as upstream requires
            unsafe {
                let a: &dyn tr_peerMsgs__virtual = &*a.get_unsized();
                let b: &dyn tr_peerMsgs__virtual = &*b.get_unsized();
//|         if (a->is_disconnecting() != b->is_disconnecting())
//|         {
                if a.base_peer_msgs().is_disconnecting() != b.base_peer_msgs().is_disconnecting() {
//|             return a->is_disconnecting() ? 1 : -1;
                    return if a.base_peer_msgs().is_disconnecting() { 1 } else { -1 };
//|         }
                }
//|
//|         if (auto val = a->peer_info->compare_by_piece_data_time(*b->peer_info); val != 0)
//|         {
{ let val = (*a.base_peer_msgs().peer_info.get()).compare_by_piece_data_time(&*b.base_peer_msgs().peer_info.get());
                if val != 0 {
//|             return -val;
                    return -val;
//|         }
                } }
//|
//|         return tr_compare_3way(a->swarm->tor->is_done(), b->swarm->tor->is_done());
                let a_done = (*(*a.base_peer_msgs().base.swarm).tor).is_done();
                let b_done = (*(*b.base_peer_msgs().base.swarm).tor).is_done();
                return tr_compare_3way(&a_done, &b_done);
            }
//|     }
        }
//|
//|     [[nodiscard]] bool operator()(std::shared_ptr<tr_peerMsgs> const& a, std::shared_ptr<tr_peerMsgs> const& b)
//|         const // less than
//|     {
        pub fn operator_call(&self, a: &shim::SharedPtr<dyn tr_peerMsgs__virtual>, b: &shim::SharedPtr<dyn tr_peerMsgs__virtual>) -> bool {
//|         return compare(a, b) < 0;
            return ComparePeerByMostActive::compare(a, b) < 0;
//|     }
        }
    }
//| } ComparePeerByMostActive{};
// [no-equivalent: object instance; the unit struct above is the value]
//|
//| constexpr auto ComparePeerByLeastActive = [](std::shared_ptr<tr_peerMsgs> const& a, std::shared_ptr<tr_peerMsgs> const& b)
//| {
const ComparePeerByLeastActive: fn(&shim::SharedPtr<dyn tr_peerMsgs__virtual>, &shim::SharedPtr<dyn tr_peerMsgs__virtual>) -> bool = |a, b| {
//|     return ComparePeerByMostActive(b, a);
        return ComparePeerByMostActive.operator_call(b, a);
//| };
};
//|
//| using bad_peers_t = small::vector<std::shared_ptr<tr_peerMsgs>, 512U>;
// [deviation: peer_mgr.650]
    pub type bad_peers_t = Vec<shim::SharedPtr<dyn tr_peerMsgs__virtual>>;
//|
//| bad_peers_t& get_peers_to_close(tr_swarm const* const swarm, time_t const now_sec, bad_peers_t& bad_peers_buf)
//| {
    pub fn get_peers_to_close<'a>(swarm: &tr_swarm, now_sec: i64, bad_peers_buf: &'a mut bad_peers_t) -> &'a mut bad_peers_t {
//|     auto const& peers = swarm->peers;
        let peers = &swarm.peers;
//|     auto const peer_count = std::size(peers);
        let peer_count = peers.len();
//|
//|     bad_peers_buf.clear();
        bad_peers_buf.clear();
//|     bad_peers_buf.reserve(peer_count);
        bad_peers_buf.reserve(peer_count);
//|     for (auto const& peer : swarm->peers)
//|     {
        for peer in swarm.peers.iter() {
//|         if (shouldPeerBeClosed(swarm, peer.get(), peer_count, now_sec))
//|         {
            // SAFETY: peer is a live peer message object of swarm, as upstream requires
            if shouldPeerBeClosed(swarm, unsafe { &*peer.get_unsized() }, peer_count, now_sec) {
//|             bad_peers_buf.emplace_back(peer);
                bad_peers_buf.push(peer.clone());
//|         }
            }
//|     }
        }
//|
//|     return bad_peers_buf;
        return bad_peers_buf;
//| }
    }
//|
//| void close_bad_peers(tr_swarm* s, time_t const now_sec, bad_peers_t& bad_peers_buf)
//| {
    /// # Safety
    /// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
    // SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
    pub unsafe fn close_bad_peers(s: *mut tr_swarm, now_sec: i64, bad_peers_buf: &mut bad_peers_t) {
//|     for (auto const& peer : get_peers_to_close(s, now_sec, bad_peers_buf))
//|     {
        // SAFETY: s is the live swarm of the caller, as upstream requires
        for peer in get_peers_to_close(unsafe { &*s }, now_sec, bad_peers_buf).iter() {
//|         tr_logAddTraceSwarm(peer->swarm, fmt::format("removing bad peer {}", peer->display_name()));
            // SAFETY: peer is live, and its swarm is live, as upstream requires
            let peer_swarm: *mut tr_swarm = unsafe { (*peer.get_unsized()).base_peer_msgs().base.swarm };
            tr_logAddTraceSwarm!(peer_swarm, bformat!("removing bad peer {}", shim::B(&(*peer.get_unsized()).display_name())));
//|         close_peer(peer);
            close_peer(peer);
//|     }
        }
//|     bad_peers_buf.clear();
        bad_peers_buf.clear();
//| }
    }
//|
//| void enforceSwarmPeerLimit(tr_swarm* swarm, size_t max)
//| {
    /// # Safety
    /// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
    // SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
    pub unsafe fn enforceSwarmPeerLimit(swarm: *mut tr_swarm, max: usize) {
//|     // do we have too many peers?
        // do we have too many peers?
//|     auto const n = swarm->peerCount();
        // SAFETY: swarm is live for this pulse, as upstream.
        let n = unsafe { (*swarm).peerCount() };
//|     if (n <= max)
//|     {
        if n <= max {
//|         return;
            return;
//|     }
        }
//|
//|     // close all but the `max` most active
        // close all but the `max` most active
//|     auto peers = std::vector<std::shared_ptr<tr_peerMsgs>>(n - max);
// [no-equivalent: declaration; its value is bound by the partial_sort_copy form below]
//|     std::partial_sort_copy(
//|         std::begin(swarm->peers),
//|         std::end(swarm->peers),
//|         std::begin(peers),
//|         std::end(peers),
//|         ComparePeerByLeastActive);
        // [gap: stl partial_sort_copy]
        // SAFETY: swarm is live for this pulse, as upstream.
        let mut sorted: bad_peers_t = unsafe { (*swarm).peers.clone() };
        sorted.sort_unstable_by(|a, b| {
            if ComparePeerByLeastActive(a, b) {
                std::cmp::Ordering::Less
            } else if ComparePeerByLeastActive(b, a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
        let peers: bad_peers_t = sorted.into_iter().take(n.wrapping_sub(max)).collect();
//|     std::for_each(std::begin(peers), std::end(peers), close_peer);
        for peer in peers.iter() {
            close_peer(peer);
        }
//| }
    }
//|
//| void enforceSessionPeerLimit(size_t global_peer_limit, tr_torrents& torrents)
//| {
    pub fn enforceSessionPeerLimit(global_peer_limit: usize, torrents: &tr_torrents) {
//|     // if we're under the limit, then no action needed
        // if we're under the limit, then no action needed
//|     auto const current_size = tr_peerMsgs::size();
        let current_size = tr_peerMsgs::size();
//|     if (current_size <= global_peer_limit)
//|     {
        if current_size <= global_peer_limit {
//|         return;
            return;
//|     }
        }
//|
//|     // make a list of all the peers
        // make a list of all the peers
//|     auto peers = std::vector<std::shared_ptr<tr_peerMsgs>>{};
//|     peers.reserve(current_size);
        let mut peers: bad_peers_t = Vec::new();
        peers.reserve(current_size);
//|     for (auto const* const tor : torrents)
//|     {
        for &tor in torrents.iter() {
//|         peers.insert(std::end(peers), std::begin(tor->swarm->peers), std::end(tor->swarm->peers));
            // [gap: stl insert]
            // SAFETY: tor and its swarm are live, as upstream requires
            peers.extend(unsafe { (*(*tor).swarm).peers.iter().cloned() });
//|     }
        }
//|
//|     TR_ASSERT(current_size == std::size(peers));
        TR_ASSERT!(current_size == peers.len());
//|     if (std::size(peers) > global_peer_limit)
//|     {
        if peers.len() > global_peer_limit {
//|         std::partial_sort(std::begin(peers), std::begin(peers) + global_peer_limit, std::end(peers), ComparePeerByMostActive);
            // [gap: stl partial_sort]
            peers.sort_unstable_by(|a, b| {
                if ComparePeerByMostActive.operator_call(a, b) {
                    std::cmp::Ordering::Less
                } else if ComparePeerByMostActive.operator_call(b, a) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
//|         std::for_each(std::begin(peers) + global_peer_limit, std::end(peers), close_peer);
            for peer in peers[global_peer_limit..].iter() {
                close_peer(peer);
            }
//|     }
        }
//| }
    }
//| } // namespace disconnect_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgr::reconnect_pulse()
//| {
impl tr_peerMgr {
    // [deviation: peer_mgr.604]
    // SAFETY: the manager is live for the whole pulse and is reached only through this raw pointer, so no `&mut` to it is live across re-entrant calls (D-075(e), D-097(b))
    pub unsafe fn reconnect_pulse(this: *mut Self) {
//|     using namespace disconnect_helpers;
        // [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
        let lock = (*this).unique_lock();
//|     auto const now_sec = tr_time();
        let now_sec = tr_time();
//|
//|     // remove crappy peers
        // remove crappy peers
//|     auto bad_peers_buf = bad_peers_t{};
        let mut bad_peers_buf: disconnect_helpers::bad_peers_t = Vec::new();
//|     for (auto* const tor : torrents_)
//|     {
        // SAFETY: torrents_ is the manager's live torrent list, as upstream.
        for tor in unsafe { (*(*this).torrents_).iter().copied() } {
//|         auto* const swarm = tor->swarm;
            // SAFETY: tor is a live torrent of the list, as upstream.
            let swarm: *mut tr_swarm = unsafe { (*tor).swarm };
//|
//|         if (!swarm->is_running)
//|         {
            // SAFETY: swarm is live for this pulse, as upstream.
            if !unsafe { (*swarm).is_running } {
//|             swarm->remove_all_peers();
                // SAFETY: swarm is live for this pulse, as upstream.
                unsafe { (*swarm).remove_all_peers() };
//|         }
            }
//|         else
//|         {
            else {
//|             close_bad_peers(swarm, now_sec, bad_peers_buf);
                disconnect_helpers::close_bad_peers(swarm, now_sec, &mut bad_peers_buf);
//|         }
            }
//|     }
        }
//|
//|     // if we're over the per-torrent peer limits, cull some peers
//|     for (auto* const tor : torrents_)
//|     {
        // SAFETY: torrents_ is the manager's live torrent list, as upstream.
        for tor in unsafe { (*(*this).torrents_).iter().copied() } {
//|         if (tor->is_running())
//|         {
            // SAFETY: tor is a live torrent of the list, as upstream.
            if unsafe { (*tor).is_running() } {
//|             enforceSwarmPeerLimit(tor->swarm, tor->peer_limit());
                // SAFETY: tor is a live torrent of the list, as upstream.
                disconnect_helpers::enforceSwarmPeerLimit(unsafe { (*tor).swarm }, unsafe { (*tor).peer_limit() } as usize);
//|         }
            }
//|     }
        }
//|
//|     // if we're over the per-session peer limits, cull some peers
//|     enforceSessionPeerLimit(session->peerLimit(), torrents_);
        // SAFETY: the session outlives the manager, as upstream.
        disconnect_helpers::enforceSessionPeerLimit(unsafe { (*(*this).session).peerLimit() } as usize, unsafe { &*(*this).torrents_ });
//|
//|     // try to make new peer connections
//|     make_new_peer_connections();
        Self::make_new_peer_connections(this);
//| }
    } }
//|
//| // --- Peer Pool Size
//|

//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace peer_info_pulse_helpers
//| {
mod peer_info_pulse_helpers {
    use super::*;
//| auto get_max_peer_info_count(tr_torrent const& tor)
//| {
pub fn get_max_peer_info_count(tor: &tr_torrent) -> usize {
//|     return tor.is_done() ? tor.peer_limit() : tor.peer_limit() * 3U;
return if tor.is_done() { tor.peer_limit() as usize } else { (tor.peer_limit() as usize).wrapping_mul(3) };
//| }
}
//|
//| struct ComparePeerInfo
//| {
//|     [[nodiscard]] int compare(tr_peer_info const& a, tr_peer_info const& b) const noexcept
//|     {
impl ComparePeerInfo {
    pub fn compare(&self, a: &tr_peer_info, b: &tr_peer_info) -> i32 {
//|         auto const is_a_inactive = a.is_inactive(now_);
let is_a_inactive = a.is_inactive(self.now_);
//|         auto const is_b_inactive = b.is_inactive(now_);
let is_b_inactive = b.is_inactive(self.now_);
//|         if (is_a_inactive != is_b_inactive)
//|         {
if is_a_inactive != is_b_inactive {
//|             return is_a_inactive ? 1 : -1;
return if is_a_inactive { 1 } else { -1 };
//|         }
}
//|
//|         return CompareAtomsByUsefulness.compare(a, b);
return CompareAtomsByUsefulness__Type::compare(a, b);
//|     }
} }
//|
//|     template<typename T>
//|     // Suppress STL-instantiation noise from MSVC xutility noexcept(bool(...)).
//|     // NOLINTBEGIN(readability-redundant-casting)
//|     [[nodiscard]] std::enable_if_t<std::is_same_v<std::decay_t<decltype(*std::declval<T>())>, tr_peer_info>, bool> operator()(
//|         T const& a,
//|         T const& b) const noexcept
//|     {
impl ComparePeerInfo {
    pub fn operator_call(&self, a: &shim::SharedPtr<tr_peer_info>, b: &shim::SharedPtr<tr_peer_info>) -> bool {
//|         return compare(*a, *b) < 0;
// SAFETY: both peers are live for the comparison, as upstream.
return self.compare(unsafe { &*a.get_unsized() }, unsafe { &*b.get_unsized() }) < 0;
//|     }
} }
//|     // NOLINTEND(readability-redundant-casting)
//|
//|     time_t const now_ = tr_time();
// [no-equivalent: field; see struct ComparePeerInfo below]
// [gap: default member initialiser]
//| };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComparePeerInfo {
    pub now_: i64,
}
//| } // namespace peer_info_pulse_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgr::peer_info_pulse()
//| {
impl tr_peerMgr {
    // [deviation: peer_mgr.604]
    // SAFETY: the manager is live for the whole pulse and is reached only through this raw pointer, so no `&mut` to it is live across re-entrant calls (D-075(e), D-097(b))
    pub unsafe fn peer_info_pulse(this: *mut Self) {
//|     using namespace peer_info_pulse_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
let lock = (*this).unique_lock();
//|     for (auto const* tor : torrents_)
//|     {
// SAFETY: torrents_ is the manager's live torrent list, as upstream.
for tor in unsafe { (*(*this).torrents_).iter().copied() } {
//|         auto& pool = tor->swarm->connectable_pool;
// SAFETY: tor is a live torrent of the list and its swarm is live, as upstream.
let pool = unsafe { &mut (*(*tor).swarm).connectable_pool };
//|         auto const max = get_max_peer_info_count(*tor);
// SAFETY: tor is a live torrent of the list, as upstream.
let max = peer_info_pulse_helpers::get_max_peer_info_count(unsafe { &*tor });
//|         auto const pool_size = std::size(pool);
let pool_size = pool.len();
//|         if (pool_size <= max)
//|         {
if pool_size <= max {
//|             continue;
continue;
//|         }
}
//|
//|         auto infos = std::vector<std::shared_ptr<tr_peer_info>>{};
let mut infos: Vec<shim::SharedPtr<tr_peer_info>> = Vec::new();
//|         infos.reserve(pool_size);
infos.reserve(pool_size);
//|         std::transform(
//|             std::begin(pool),
//|             std::end(pool),
//|             std::back_inserter(infos),
//|             [](auto const& keyval) { return keyval.second; });
let vals: Vec<shim::SharedPtr<tr_peer_info>> = pool.values().cloned().collect();
// SAFETY: infos is a Vec, so the back-inserter only pushes, as upstream.
unsafe { shim::transform(&vals, shim::back_inserter(&mut infos), |v| v.clone()) };
//|         pool.clear();
pool.clear();
//|
//|         // Keep all peer info objects before test_begin unconditionally
//|         auto const test_begin = std::partition(
//|             std::begin(infos),
//|             std::end(infos),
//|             [](auto const& info) { return info->is_in_use(); });
// [deviation: peer_mgr.400]
// SAFETY: the peer info is a live shared entry of the pool, as upstream.
let (in_use, rest): (Vec<shim::SharedPtr<tr_peer_info>>, Vec<shim::SharedPtr<tr_peer_info>>) = infos.into_iter().partition(|info| unsafe { (*info.get()).is_in_use() });
let test_begin = in_use.len();
let mut infos = in_use;
infos.extend(rest);
//|
//|         auto const iter_max = std::begin(infos) + max;
let iter_max = max;
//|         if (iter_max > test_begin)
//|         {
if iter_max > test_begin {
//|             std::partial_sort(test_begin, iter_max, std::end(infos), ComparePeerInfo{});
// [gap: stl partial_sort]
let cmp = peer_info_pulse_helpers::ComparePeerInfo { now_: tr_time() };
infos[test_begin..].sort_unstable_by(|a, b| {
    if cmp.operator_call(a, b) {
        std::cmp::Ordering::Less
    } else if cmp.operator_call(b, a) {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Equal
    }
});
//|         }
}
//|         infos.erase(std::max(test_begin, iter_max), std::end(infos));
infos.truncate(std::cmp::max(test_begin, iter_max));
//|
//|         pool.reserve(std::size(infos));
// [no-equivalent: BTreeMap has no capacity]
//|         for (auto& info : infos)
//|         {
for info in infos {
//|             pool.try_emplace(info->listen_socket_address(), std::move(info));
// SAFETY: the peer info is a live shared entry of the pool, as upstream.
let key: tr_socket_address = unsafe { (*info.get()).listen_socket_address().clone() };
if !pool.contains_key(&key) { pool.insert(key, info); }
//|         }
}
//|
//|         tr_logAddTraceSwarm(
//|             tor->swarm,
//|             fmt::format("max peer info count is {}... pruned from {} to {}", max, pool_size, std::size(pool)));
// [deviation: peer_mgr.663] known_peer_from_count is recomputed from the pruned pool (BUG-02)
// SAFETY: tor and its swarm are live for this pulse, as upstream; stats is a different field than connectable_pool
unsafe {
    let mut counts = [0u16; TR_PEER_FROM_N_TYPES.0 as usize];
    for info in pool.values() {
        let from = (*info.get()).from_first().0 as usize;
        counts[from] = counts[from].saturating_add(1);
    }
    (*(*tor).swarm).stats.borrow_mut().known_peer_from_count = counts;
}
// SAFETY: tor is live for this pulse, as upstream.
let tor_swarm: *mut tr_swarm = unsafe { (*tor).swarm };
tr_logAddTraceSwarm!(tor_swarm, bformat!("max peer info count is {}... pruned from {} to {}", max, pool_size, pool.len()));
//|     }
}
//| }
} }
//|
//| // --- Bandwidth Allocation
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace bandwidth_helpers
//| {
mod bandwidth_helpers {
    use super::*;
//| void pumpAllPeers(tr_peerMgr* mgr)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn pumpAllPeers(mgr: *const tr_peerMgr) {
//|     auto peers = small::vector<tr_peerMsgs*, TrDefaultPeerLimitGlobal>{};
// [deviation: peer_mgr.651]
let mut peers: Vec<*mut dyn tr_peerMsgs__virtual> = Vec::new();
//|     for (auto* const tor : mgr->torrents_)
//|     {
        // SAFETY: torrents_ is the manager's live torrent list, as upstream.
        for tor in unsafe { (*(*mgr).torrents_).iter().copied() } {
//|         std::transform(
//|             std::begin(tor->swarm->peers),
//|             std::end(tor->swarm->peers),
//|             std::back_inserter(peers),
//|             [](auto const& p) { return p.get(); });
            // SAFETY: tor and its swarm are live, and the back-inserter only pushes into peers, as upstream.
            unsafe { shim::transform(&(*(*tor).swarm).peers, shim::back_inserter(&mut peers), |p| p.get_unsized()) };
//|     }
        }
//|
//|     thread_local auto urbg = tr_urbg<size_t>{};
thread_local! {
    static URBG: std::cell::RefCell<tr_urbg<usize>> = std::cell::RefCell::new(tr_urbg::<usize>::default());
}
//|     std::shuffle(std::begin(peers), std::end(peers), urbg);
// [deviation: shim.random.001]
URBG.with(|urbg| shim::shuffle(&mut peers, &mut *urbg.borrow_mut()));
//|     for (auto const& peer : peers)
//|     {
for peer in peers {
//|         peer->pulse();
            // SAFETY: the peer is live in the swarm for this pulse, as upstream.
            unsafe { (*peer).pulse() };
//|     }
}
//| }
}
//| } // namespace bandwidth_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgr::bandwidth_pulse()
//| {
impl tr_peerMgr {
    // [deviation: peer_mgr.604]
    // SAFETY: the manager is live for the whole pulse and is reached only through this raw pointer, so no `&mut` to it is live across re-entrant calls (D-075(e), D-097(b))
    pub unsafe fn bandwidth_pulse(this: *mut Self) {
//|     using namespace bandwidth_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
let lock = (*this).unique_lock();
//|
//|     pumpAllPeers(this);
bandwidth_helpers::pumpAllPeers(this);
//|
//|     // allocate bandwidth to the peers
//|     static auto constexpr Msec = std::chrono::duration_cast<std::chrono::milliseconds>(BandwidthTimerPeriod).count();
// [gap: chrono duration_cast in static constexpr; D-072(2)]
static Msec: shim::UnsafeGlobal<i64> = shim::UnsafeGlobal::new(|| shim::duration_cast::<shim::milliseconds>(tr_peerMgr::BandwidthTimerPeriod).count());
//|     session->top_bandwidth_.allocate(Msec);
        // SAFETY: the session outlives the manager, and Msec is initialised once and only read here, as upstream.
        unsafe { (*(*this).session).top_bandwidth_.allocate(*Msec.get() as u64) };
//|
//|     // torrent upkeep
//|     for (auto* const tor : torrents_)
//|     {
        // SAFETY: torrents_ is the manager's live torrent list, as upstream.
        for tor in unsafe { (*(*this).torrents_).iter().copied() } {
//|         tor->do_idle_work();
            // SAFETY: tor is a live torrent of the list, as upstream.
            unsafe { (*tor).do_idle_work_queued() };
            // [deviation: torrent.590] BUG-11c: the call-scoped `&mut` is gone; the torrent's queued signals are emitted now (hunk outside the subscribers: named in the fixer note)
            tr_torrent::emit_pending_signals(tor);
//|     }
        }
//|
//|     reconnect_pulse();
        Self::reconnect_pulse(this);
//| }
    } }
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace connect_helpers
//| {
mod connect_helpers {
    use super::*;
//| /* is this atom someone that we'd want to initiate a connection to? */
//| [[nodiscard]] bool is_peer_candidate(tr_torrent const* tor, tr_peer_info const& peer_info, time_t const now)
//| {
pub fn is_peer_candidate(tor: &tr_torrent, peer_info: &tr_peer_info, now: i64) -> bool {
//|     // not if we're both upload only and pex is disabled
//|     if (tor->is_done() && peer_info.is_upload_only() && !tor->allows_pex())
//|     {
if tor.is_done() && peer_info.is_upload_only() && !tor.allows_pex() {
//|         return false;
return false;
//|     }
}
//|
//|     // not if we've already got a connection to them...
//|     if (peer_info.is_in_use())
//|     {
if peer_info.is_in_use() {
//|         return false;
return false;
//|     }
}
//|
//|     // not if we just tried them already
//|     if (!peer_info.reconnect_interval_has_passed(now))
//|     {
if !peer_info.reconnect_interval_has_passed(now) {
//|         return false;
return false;
//|     }
}
//|
//|     // not if they're blocklisted
//|     if (peer_info.is_blocklisted(tor->session->blocklist()))
//|     {
        // SAFETY: tor.session is the live session that owns the torrent, as upstream requires
if peer_info.is_blocklisted(unsafe { (*tor.session).blocklist() }) {
//|         return false;
return false;
//|     }
}
//|
//|     // not if they're banned...
//|     if (peer_info.is_banned())
//|     {
if peer_info.is_banned() {
//|         return false;
return false;
//|     }
}
//|
//|     return true;
return true;
//| }
}
//|
//| [[nodiscard]] constexpr uint64_t addValToKey(uint64_t value, unsigned int width, uint64_t addme)
//| {
pub fn addValToKey(mut value: u64, width: u32, addme: u64) -> u64 {
//|     value <<= width;
value <<= width;
//|     value |= addme;
value |= addme;
//|     return value;
return value;
//| }
}
//|
//| /* smaller value is better */
//| [[nodiscard]] uint64_t getPeerCandidateScore(tr_torrent const* tor, tr_peer_info const& peer_info, uint8_t salt)
//| {
pub fn getPeerCandidateScore(tor: &tr_torrent, peer_info: &tr_peer_info, salt: u8) -> u64 {
//|     auto i = uint64_t{};
let mut i: u64 = 0;
//|     auto score = uint64_t{};
let mut score: u64 = 0;
//|
//|     /* prefer peers we've exchanged piece data with, or never tried, over other peers. */
//|     i = peer_info.fruitless_connection_count() != 0U ? 1U : 0U;
i = if peer_info.fruitless_connection_count() != 0 { 1 } else { 0 };
//|     score = addValToKey(score, 1U, i);
score = addValToKey(score, 1, i);
//|
//|     /* prefer the one we attempted least recently (to cycle through all peers) */
//|     i = peer_info.connection_attempt_time();
i = peer_info.connection_attempt_time() as u64;
//|     score = addValToKey(score, 32U, i);
score = addValToKey(score, 32, i);
//|
//|     /* prefer peers belonging to a torrent of a higher priority */
//|     switch (tor->get_priority())
//|     {
match tor.get_priority() {
//|     case TR_PRI_HIGH:
TR_PRI_HIGH => {
//|         i = 0;
i = 0;
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|     case TR_PRI_NORMAL:
TR_PRI_NORMAL => {
//|         i = 1;
i = 1;
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|     case TR_PRI_LOW:
TR_PRI_LOW => {
//|         i = 2;
i = 2;
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|     default:
_ => {
//|         TR_ASSERT_MSG(false, "invalid priority");
TR_ASSERT_MSG!(false, b"invalid priority");
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|     }
}
//|
//|     score = addValToKey(score, 2U, i);
score = addValToKey(score, 2, i);
//|
//|     // prefer recently-started torrents
//|     i = tor->started_recently(tr_time()) ? 0 : 1;
i = if tor.started_recently(tr_time(), 120) { 0 } else { 1 };
//|     score = addValToKey(score, 1U, i);
score = addValToKey(score, 1, i);
//|
//|     /* prefer torrents we're downloading with */
//|     i = tor->is_done() ? 1 : 0;
i = if tor.is_done() { 1 } else { 0 };
//|     score = addValToKey(score, 1U, i);
score = addValToKey(score, 1, i);
//|
//|     /* prefer peers that are known to be connectible */
//|     i = peer_info.is_connectable().value_or(false) ? 0 : 1;
i = if peer_info.is_connectable().unwrap_or(false) { 0 } else { 1 };
//|     score = addValToKey(score, 1U, i);
score = addValToKey(score, 1, i);
//|
//|     /* prefer peers that we might be able to upload to */
//|     i = peer_info.is_upload_only() ? 1 : 0;
i = if peer_info.is_upload_only() { 1 } else { 0 };
//|     score = addValToKey(score, 1U, i);
score = addValToKey(score, 1, i);
//|
//|     /* Prefer peers that we got from more trusted sources.
//|      * lower `fromBest` values indicate more trusted sources */
//|     score = addValToKey(score, 4U, peer_info.from_best()); // TODO(tearfur): use std::bit_width(TR_PEER_FROM_N_TYPES - 1)
score = addValToKey(score, 4, peer_info.from_best().0 as u64);
//|
//|     /* salt */
//|     score = addValToKey(score, 8U, salt);
score = addValToKey(score, 8, salt as u64);
//|
//|     return score;
return score;
//| }
}
//|
//| void get_peer_candidates(size_t global_peer_limit, tr_torrents& torrents, tr_peerMgr::OutboundCandidates& setme)
//| {
pub fn get_peer_candidates(global_peer_limit: usize, torrents: &tr_torrents, setme: &mut tr_peerMgr__OutboundCandidates) {
//|     struct peer_candidate
//|     {
//|         peer_candidate() = default;
// [no-equivalent: defaulted constructor; a Rust struct literal needs no default]
//|
//|         peer_candidate(uint64_t score_in, tr_torrent const* const tor_in, tr_peer_info const* const peer_info_in)
//|             : score{ score_in }
//|             , tor{ tor_in }
//|             , peer_info{ peer_info_in }
//|         {
impl peer_candidate {
    fn new(score_in: u64, tor_in: *const tr_torrent, peer_info_in: *const tr_peer_info) -> Self {
        Self { score: score_in, tor: tor_in, peer_info: peer_info_in }
//|         }
} }
//|
//|         uint64_t score;
// [no-equivalent: field; see struct peer_candidate below]
//|         tr_torrent const* tor;
// [no-equivalent: field; see struct peer_candidate below]
//|         tr_peer_info const* peer_info;
// [no-equivalent: field; see struct peer_candidate below]
//|     };
#[repr(C)]
#[derive(Clone, Copy)]
struct peer_candidate {
    score: u64,
    tor: *const tr_torrent,
    peer_info: *const tr_peer_info,
}
//|
//|     setme.clear();
    setme.clear();
//|
//|     auto const now = tr_time();
    let now = tr_time();
//|     auto const now_msec = tr_time_msec();
    let now_msec = tr_time_msec();
//|
//|     // leave 5% of connection slots for incoming connections -- ticket #2609
//|     if (auto const max_candidates = static_cast<size_t>(global_peer_limit * 0.95); max_candidates <= tr_peerMsgs::size())
//|     {
{ let max_candidates = (global_peer_limit as f64 * 0.95) as usize; if max_candidates <= tr_peerMsgs::size() {
//|         return;
            return;
//|     }
} }
//|
//|     auto candidates = std::vector<peer_candidate>{};
    let mut candidates: Vec<peer_candidate> = Vec::new();
//|     candidates.reserve(tr_peer_info::known_connectable_count());
    candidates.reserve(tr_peer_info::known_connectable_count());
//|
//|     /* populate the candidate array */
//|     auto salter = tr_salt_shaker{};
    let mut salter = tr_salt_shaker::<u8, 1024>::default();
//|     for (auto* const tor : torrents)
//|     {
    for tor in torrents.iter().copied() {
//|         auto* const swarm = tor->swarm;
        // SAFETY: tor is a live torrent of the list, as upstream.
        let swarm: *mut tr_swarm = unsafe { (*tor).swarm };
//|
//|         if (!swarm->is_running)
//|         {
        // SAFETY: swarm is live for this pulse, as upstream.
        if !unsafe { (*swarm).is_running } {
//|             continue;
            continue;
//|         }
        }
//|
//|         /* if everyone in the swarm is upload only and pex is disabled,
//|          * then don't initiate connections */
//|         bool const seeding = tor->is_done();
        // SAFETY: tor is a live torrent of the list, as upstream.
        let seeding: bool = unsafe { (*tor).is_done() };
//|         if (seeding && swarm->is_all_upload_only() && !tor->allows_pex())
//|         {
        // SAFETY: swarm and tor are live for this pulse, as upstream.
        if seeding && unsafe { (*swarm).is_all_upload_only() && !(*tor).allows_pex() } {
//|             continue;
            continue;
//|         }
        }
//|
//|         /* if we've already got enough peers in this torrent... */
//|         if (tor->peer_limit() <= swarm->peerCount())
//|         {
        // SAFETY: tor and swarm are live for this pulse, as upstream.
        if (unsafe { (*tor).peer_limit() } as usize) <= unsafe { (*swarm).peerCount() } {
//|             continue;
            continue;
//|         }
        }
//|
//|         /* if we've already got enough speed in this torrent... */
//|         if (seeding && tor->bandwidth().is_maxed_out(TR_UP, now_msec))
//|         {
        // SAFETY: tor is a live torrent of the list, as upstream.
        if seeding && unsafe { (*tor).bandwidth().is_maxed_out(TR_UP, now_msec) } {
//|             continue;
            continue;
//|         }
        }
//|
//|         for (auto const& [socket_address, peer_info] : swarm->connectable_pool)
//|         {
        // SAFETY: swarm is live for this pulse, as upstream.
        for (_socket_address, peer_info) in unsafe { (*swarm).connectable_pool.iter() } {
//|             if (is_peer_candidate(tor, *peer_info, now))
//|             {
            // SAFETY: tor and the peer info are live for this call, as upstream.
            if is_peer_candidate(unsafe { &*tor }, unsafe { &*peer_info.get() }, now) {
//|                 candidates.emplace_back(getPeerCandidateScore(tor, *peer_info, salter()), tor, peer_info.get());
                // SAFETY: tor and the peer info are live for this call, as upstream.
                candidates.push(peer_candidate::new(getPeerCandidateScore(unsafe { &*tor }, unsafe { &*peer_info.get() }, salter.operator_call()), tor, peer_info.get()));
//|             }
            }
//|         }
        }
//|     }
    }
//|
//|     // only keep the best `max` candidates
//|     auto const n_keep = std::min(tr_peerMgr::OutboundCandidates::requested_inline_size, std::size(candidates));
    let n_keep = std::cmp::min(tr_peerMgr::OutboundCandidateListCapacity, candidates.len());
//|     std::partial_sort(
//|         std::begin(candidates),
//|         std::begin(candidates) + n_keep,
//|         std::end(candidates),
//|         [](auto const& a, auto const& b) { return a.score < b.score; });
// [gap: stl partial_sort]
    candidates.sort_unstable_by(|a, b| a.score.cmp(&b.score));
//|     candidates.resize(n_keep);
    candidates.truncate(n_keep);
//|
//|     // put the best candidates at the end of the list
//|     for (auto it = std::crbegin(candidates), end = std::crend(candidates); it != end; ++it)
//|     {
    for c in candidates.iter().rev() {
//|         setme.emplace_back(it->tor->id(), it->peer_info->listen_socket_address());
        // SAFETY: the candidate's torrent and peer info are live, as upstream.
        setme.push((unsafe { (*c.tor).id() }, unsafe { (*c.peer_info).listen_socket_address().clone() }));
//|     }
    }
//| }
}
//|
//| void initiate_connection(tr_peerMgr* mgr, tr_swarm* s, tr_peer_info& peer_info)
//| {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn initiate_connection(mgr: *mut tr_peerMgr, s: *mut tr_swarm, peer_info: &mut tr_peer_info) {
//|     using namespace handshake_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const now = tr_time();
let now = tr_time();
//|     auto* const session = mgr->session;
// SAFETY: the manager and its session are live, as upstream.
let session: *mut tr_session = unsafe { (*mgr).session };
//|     auto const peer_supports_utp = peer_info.supports_utp().value_or(true);
let peer_supports_utp: bool = peer_info.supports_utp().unwrap_or(true);
//|
//|     // Allow downloading torrents to "steal" connection slots
//|     if (tr_peer_socket::limit_reached(session) && s->tor->is_done())
//|     {
// SAFETY: the session and the torrent are live for this check, as upstream.
if unsafe { tr_peer_socket::limit_reached(&*session) && (*(*s).tor).is_done() } {
//|         return;
return;
//|     }
}
//|
//|     auto peer_io = tr_peerIo::new_outgoing(
//|         session,
//|         &session->top_bandwidth_,
//|         peer_info.listen_socket_address(),
//|         s->tor->info_hash(),
//|         s->tor->is_seed(),
//|         peer_supports_utp);
// SAFETY: session and the torrent are live for this call, as upstream; peer_info is a live reference.
let peer_io = unsafe { tr_peerIo::new_outgoing(session, Some(&(*session).top_bandwidth_), peer_info.listen_socket_address(), (*(*s).tor).info_hash(), (*(*s).tor).is_seed(), peer_supports_utp) };
//|
//|     if (!peer_io)
//|     {
if peer_io.is_null() {
//|         tr_logAddTraceSwarm(s, fmt::format("peerIo not created; marking peer {} as unreachable", peer_info.display_name()));
tr_logAddTraceSwarm!(s, bformat!("peerIo not created; marking peer {} as unreachable", shim::B(&peer_info.display_name())));
//|         peer_info.set_connectable(false);
peer_info.set_connectable(false);
//|         peer_info.on_fruitless_connection();
peer_info.on_fruitless_connection();
//|     }
    }
//|     else
//|     {
    else {
//|         peer_info.start_handshake(
//|             &mgr->handshake_mediator_,
//|             peer_io,
//|             session->encryptionMode(),
//|             [mgr](tr_handshake::Result const& result) { return on_handshake_done(mgr, result); });
// SAFETY: the manager owns the handshake mediator and outlives the handshake, as upstream.
let mediator: *mut dyn tr_handshake__Mediator = unsafe { &mut (*mgr).handshake_mediator_ as *mut dyn tr_handshake__Mediator };
// SAFETY: the session outlives the manager, as upstream.
let encryption_mode = unsafe { (*session).encryptionMode() };
start_handshake!(peer_info, mediator, peer_io, encryption_mode, Box::new(move |result: &tr_handshake__Result| -> bool { handshake_helpers::on_handshake_done(mgr, result) }));
//|     }
    }
//|
//|     peer_info.set_connection_attempt_time(now);
peer_info.set_connection_attempt_time(now);
//| }
}
//| } // namespace connect_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgr::make_new_peer_connections()
//| {
impl tr_peerMgr {
    // [deviation: peer_mgr.604]
    // SAFETY: the manager is live for the whole pulse and is reached only through this raw pointer, so no `&mut` to it is live across re-entrant calls (D-075(e), D-097(b))
    pub unsafe fn make_new_peer_connections(this: *mut Self) {
//|     using namespace connect_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
        let lock = (*this).unique_lock();
//|
//|     // get the candidates if we need to
//|     auto& candidates = outbound_candidates_;
// [no-equivalent: reference alias; the Rust code below names (*this).outbound_candidates_ directly]
//|     if (std::empty(candidates))
//|     {
    if (*this).outbound_candidates_.is_empty() {
//|         get_peer_candidates(session->peerLimit(), torrents_, candidates);
        // SAFETY: the session and the torrent list are live for this call, as upstream.
        connect_helpers::get_peer_candidates(unsafe { (*(*this).session).peerLimit() } as usize, unsafe { &*(*this).torrents_ }, &mut (*this).outbound_candidates_);
//|     }
    }
//|
//|     // initiate connections to the last N candidates
//|     auto const n_this_pass = std::min(std::size(candidates), MaxConnectionsPerPulse);
    let n_this_pass = std::cmp::min((*this).outbound_candidates_.len(), Self::MaxConnectionsPerPulse);
//|     for (auto it = std::crbegin(candidates), end = std::crbegin(candidates) + n_this_pass; it != end; ++it)
//|     {
// [deviation: peer_mgr.404]
{ let picks: Vec<(tr_torrent_id_t, tr_socket_address)> = (*this).outbound_candidates_.iter().rev().take(n_this_pass).cloned().collect(); for (tor_id, sock_addr) in picks {
//|         auto const& [tor_id, sock_addr] = *it;
// [no-equivalent: structured binding; bound by the loop pattern above]
//|
//|         if (auto* const tor = torrents_.get(tor_id); tor != nullptr)
//|         {
            // SAFETY: torrents_ is the manager's live torrent list, as upstream.
{ let tor: *mut tr_torrent = unsafe { (*(*this).torrents_).get(tor_id) }; if !tor.is_null() {
//|             if (auto const& peer_info = tor->swarm->get_existing_peer_info(sock_addr))
//|             {
                // SAFETY: the torrent and its swarm are live for this lookup, as upstream.
{ let peer_info = unsafe { (*(*tor).swarm).get_existing_peer_info(&sock_addr) }; if !peer_info.is_null() {
//|                 initiate_connection(this, tor->swarm, *peer_info);
                // SAFETY: the peer info is live while the connection is initiated, as upstream.
                unsafe { connect_helpers::initiate_connection(this, (*tor).swarm, &mut *peer_info.get()) };
//|             }
} }
//|         }
} }
//|     }
} }
//|
//|     // remove the N candidates that we just consumed
//|     candidates.resize(std::size(candidates) - n_this_pass);
    (*this).outbound_candidates_.truncate((*this).outbound_candidates_.len().wrapping_sub(n_this_pass));
//| }
} }
//|
//| void HandshakeMediator::set_utp_failed(tr_sha1_digest_t const& info_hash, tr_socket_address const& socket_address)
//| {
impl HandshakeMediator {
    pub fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address) {
//|     if (auto* const tor = torrents_.get(info_hash); tor != nullptr)
//|     {
// SAFETY: torrents_ is the manager's live torrent list, as upstream.
{ let tor: *mut tr_torrent = unsafe { (*self.torrents_).get__2(info_hash) }; if !tor.is_null() {
//|         if (auto const& peer_info = tor->swarm->get_existing_peer_info(socket_address))
//|         {
// SAFETY: the torrent and its swarm are live for this lookup, as upstream.
{ let peer_info = unsafe { (*(*tor).swarm).get_existing_peer_info(socket_address) }; if !peer_info.is_null() {
//|             peer_info->set_utp_supported(false);
// SAFETY: the peer info is live while uTP support is cleared, as upstream.
unsafe { (*peer_info.get()).set_utp_supported(false) };
//|         }
} }
//|     }
} }
//| }
} }
