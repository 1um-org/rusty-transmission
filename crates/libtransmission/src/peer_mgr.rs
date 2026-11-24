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
        let mut this = Self::base(socket_address.clone(), client_external_address, from, get_client_advertised_port);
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
        let mut this = Self::base(tr_socket_address::new__2(&address, tr_port::new()), tr_address::new(), from, get_client_advertised_port);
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
        return tr_compare_3way(&self.num_consecutive_fruitless_, &that.num_consecutive_fruitless_) as i32;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto compare_by_piece_data_time(tr_peer_info const& that) const noexcept
//|     {
impl tr_peer_info {
    pub fn compare_by_piece_data_time(&self, that: &tr_peer_info) -> i32 {
//|         return tr_compare_3way(piece_data_at_, that.piece_data_at_);
        return tr_compare_3way(&self.piece_data_at_, &that.piece_data_at_) as i32;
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
        TR_ASSERT!(!$this.borrow().has_handshake());
//|         if (!outgoing_handshake_)
//|         {
        if !$this.borrow().has_handshake() {
//|             outgoing_handshake_ = std::make_unique<tr_handshake>(std::forward<Args>(args)...);
            // [deviation: peer_mgr.604] UNS-04: `$this` is a `PeerInfoPtr`; the handshake is built before the cell is borrowed, so no borrow spans a call back into the peer manager
            let handshake = tr_handshake::new($($args),*);
            $this.borrow_mut().outgoing_handshake_ = Some(handshake);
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
    } }
impl tr_peer_info {
    /// [deviation: peer_mgr.604] UNS-04: `outgoing_handshake_.reset()` for a `PeerInfoPtr`: the handshake is taken out under the borrow and dropped after it is released.
    pub fn destroy_handshake_of(this: &PeerInfoPtr) {
        let handshake = this.borrow_mut().outgoing_handshake_.take();
        drop(handshake);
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
        if (pex_flags & ADDED_F_CONNECTABLE) != 0 {
//|             set_connectable();
            self.set_connectable(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_UTP_FLAGS) != 0U)
//|         {
        if (pex_flags & ADDED_F_UTP_FLAGS) != 0 {
//|             set_utp_supported();
            self.set_utp_supported(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_ENCRYPTION_FLAG) != 0U)
//|         {
        if (pex_flags & ADDED_F_ENCRYPTION_FLAG) != 0 {
//|             set_encryption_preferred();
            self.set_encryption_preferred(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_HOLEPUNCH) != 0U)
//|         {
        if (pex_flags & ADDED_F_HOLEPUNCH) != 0 {
//|             set_holepunch_supported();
            self.set_holepunch_supported(true);
//|         }
        }
//|
//|         if ((pex_flags & ADDED_F_UPLOAD_ONLY_FLAG) != 0U)
//|         {
        if (pex_flags & ADDED_F_UPLOAD_ONLY_FLAG) != 0 {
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
        if let Some(value) = self.is_connectable_ {
//|             if (*is_connectable_)
//|             {
            if value {
//|                 ret |= ADDED_F_CONNECTABLE;
                ret |= ADDED_F_CONNECTABLE;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_CONNECTABLE;
                ret &= !ADDED_F_CONNECTABLE;
//|             }
            }
//|         }
        }
//|
//|         if (is_utp_supported_)
//|         {
        if let Some(value) = self.is_utp_supported_ {
//|             if (*is_utp_supported_)
//|             {
            if value {
//|                 ret |= ADDED_F_UTP_FLAGS;
                ret |= ADDED_F_UTP_FLAGS;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_UTP_FLAGS;
                ret &= !ADDED_F_UTP_FLAGS;
//|             }
            }
//|         }
        }
//|
//|         if (is_encryption_preferred_)
//|         {
        if let Some(value) = self.is_encryption_preferred_ {
//|             if (*is_encryption_preferred_)
//|             {
            if value {
//|                 ret |= ADDED_F_ENCRYPTION_FLAG;
                ret |= ADDED_F_ENCRYPTION_FLAG;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_ENCRYPTION_FLAG;
                ret &= !ADDED_F_ENCRYPTION_FLAG;
//|             }
            }
//|         }
        }
//|
//|         if (is_holepunch_supported_)
//|         {
        if let Some(value) = self.is_holepunch_supported_ {
//|             if (*is_holepunch_supported_)
//|             {
            if value {
//|                 ret |= ADDED_F_HOLEPUNCH;
                ret |= ADDED_F_HOLEPUNCH;
//|             }
//|             else
//|             {
            } else {
//|                 ret &= ~ADDED_F_HOLEPUNCH;
                ret &= !ADDED_F_HOLEPUNCH;
//|             }
            }
//|         }
        }
//|
//|         if (is_upload_only())
//|         {
        if self.is_upload_only() {
//|             ret |= ADDED_F_UPLOAD_ONLY_FLAG;
            ret |= ADDED_F_UPLOAD_ONLY_FLAG;
//|         }
//|         else
//|         {
        } else {
//|             ret &= ~ADDED_F_UPLOAD_ONLY_FLAG;
            ret &= !ADDED_F_UPLOAD_ONLY_FLAG;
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
        let unreachable: bool = self.is_connectable_ == Some(false);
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
impl tr_peer_info {
    // RS-02: the field literal both constructors below start from (every field upstream default-initialises).
    fn base(listen_socket_address_: tr_socket_address, client_external_address_: tr_address, from: tr_peer_from, get_client_advertised_port_: Box<dyn FnMut() -> tr_port>) -> Self {
        Self {
            listen_socket_address_,
            client_external_address_,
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
            get_client_advertised_port_,
        }
    }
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
impl Eq for tr_pex {}
impl Ord for tr_pex {
    fn cmp(&self, other: &tr_pex) -> std::cmp::Ordering {
        self.compare(other).cmp(&0)
    }
}
impl PartialOrd for tr_pex {
    fn partial_cmp(&self, other: &tr_pex) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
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
    return pex.is_some_and(|pex| pex.socket_address.is_valid());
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
// INVARIANT: session, timer_maker and torrents are the ones tr_peerMgr::new received from the session that owns the manager; they outlive the returned mediator.
pub unsafe fn new(session: *mut tr_session, timer_maker: *const (dyn TimerMaker + 'static), torrents: *mut tr_torrents) -> Self {
let mut this = Self {
session_: std::ptr::NonNull::new(session).expect("session is non-null"),
timer_maker_: if timer_maker.is_null() { panic!("timer_maker is non-null") } else { timer_maker },
torrents_: std::ptr::NonNull::new(torrents).expect("torrents is non-null"),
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
return Self::torrent(self.torrents().get__2(info_hash));
//|     }
} }
//|
//|     [[nodiscard]] std::optional<TorrentInfo> torrent_from_obfuscated(
//|         tr_sha1_digest_t const& obfuscated_info_hash) const override
//|     {
impl HandshakeMediator {
pub fn torrent_from_obfuscated(&self, obfuscated_info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
//|         return torrent(torrents_.find_from_obfuscated_hash(obfuscated_info_hash));
return Self::torrent(self.torrents().find_from_obfuscated_hash(obfuscated_info_hash));
//|     }
} }
//|
//|     [[nodiscard]] bool allows_dht() const override
//|     {
impl HandshakeMediator {
pub fn allows_dht(&self) -> bool {
//|         return session_.allowsDHT();
return self.session().allowsDHT();
//|     }
} }
//|
//|     void set_utp_failed(tr_sha1_digest_t const& info_hash, tr_socket_address const& socket_address) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] libtransmission::TimerMaker& timer_maker() override
//|     {
impl HandshakeMediator {
// [deviation: timer.001] RW-19 S5 (RW-17b): `&self`, shared access only; the stored pointer comes from `&dyn TimerMaker` (tr_peerMgrNew)
pub fn timer_maker(&self) -> &dyn TimerMaker {
//|         return timer_maker_;
// SAFETY: timer_maker_ is non-null (checked in `new`) and outlives the mediator, as upstream; only shared access (TimerMaker::create takes &self)
return unsafe { &*self.timer_maker_ };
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
tr_rand_buffer_slice(&mut setme[..len]);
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
struct HandshakeMediator {
// INVARIANT: session, its torrents_ table and timer_maker_ outlive the manager that owns this mediator (they are session fields dropped after peer_mgr_).
session_: std::ptr::NonNull<tr_session>,
// RW-19b L2: a `*const` pointer (read only, made from `&dyn TimerMaker` in tr_peerMgrNew), not a `NonNull` built by `cast_mut`
timer_maker_: *const (dyn TimerMaker + 'static),
torrents_: std::ptr::NonNull<tr_torrents>,
}
impl HandshakeMediator {
// The one place the session and the torrent table are reached from the mediator (both outlive it, as upstream holds references).
fn session(&self) -> &tr_session {
// SAFETY: session_ is the session that owns the peer manager and outlives the mediator, as upstream
unsafe { self.session_.as_ref() }
}
fn torrents(&self) -> &tr_torrents {
// SAFETY: torrents_ is the session's torrent table and outlives the mediator, as upstream
unsafe { self.torrents_.as_ref() }
}
}
impl tr_handshake__Mediator for HandshakeMediator {
fn torrent(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
self.torrent__2(info_hash)
}
fn torrent_from_obfuscated(&self, info_hash: &tr_sha1_digest_t) -> Option<tr_handshake__Mediator__TorrentInfo> {
self.torrent_from_obfuscated(info_hash)
}
fn timer_maker(&self) -> &dyn TimerMaker {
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
let conn_this = self.is_connectable_ == Some(true);
//|         auto const conn_that = that.is_connectable_ && *that.is_connectable_;
let conn_that = that.is_connectable_ == Some(true);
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
buf = buf.map(|p| p.to_be());
//|         canonical_priority_ = tr_crc32c(reinterpret_cast<uint8_t*>(std::data(buf)), std::size(buf) * sizeof(uint16_t));
self.canonical_priority_ = tr_crc32c_slice(&[buf[0].to_ne_bytes(), buf[1].to_ne_bytes()].concat());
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
let mismatch_idx: usize = (0..second_minus_first).find(|&k| buf[k] != buf[second_minus_first + k]).unwrap_or(second_minus_first);
//|     for (auto i = mismatch_idx >= base_idx ? mismatch_idx + 1 : base_idx; i < address_size; ++i)
//|     {
{ for i in (if mismatch_idx >= base_idx as usize { mismatch_idx + 1 } else { base_idx as usize })..address_size as usize {
//|         first[i] &= std::byte{ 0x55 };
buf[i] &= 0x55;
//|         second[i] &= std::byte{ 0x55 };
buf[second_minus_first + i] &= 0x55;
//|     }
} }
//|
//|     canonical_priority_ = tr_crc32c(reinterpret_cast<uint8_t*>(std::data(buf)), address_size * 2U);
self.canonical_priority_ = tr_crc32c_slice(&buf[..address_size.wrapping_mul(2) as usize]);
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
// RS-02: `std::partial_sort` as a select of the `n` smallest plus a sort of that prefix (`[gap: stl partial_sort]`, D-097(e)): the
// first `n` entries are the `n` smallest in order; the rest are in unspecified order, as in C++.
fn partial_sort_by<T>(v: &mut [T], n: usize, mut cmp: impl FnMut(&T, &T) -> std::cmp::Ordering) {
    if n == 0 {
        return;
    }
    if n < v.len() {
        v.select_nth_unstable_by(n - 1, &mut cmp);
        v[..n].sort_unstable_by(cmp);
    } else {
        v.sort_unstable_by(cmp);
    }
}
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
if val.is_ne() {
//|             return -val;
return val.reverse() as i32;
//|         }
} }
//|
//|         if (auto const val = tr_compare_3way(a.from_best(), b.from_best()); val != 0)
//|         {
{ let val = tr_compare_3way(&a.from_best(), &b.from_best());
if val.is_ne() {
//|             return val;
return val as i32;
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
/// [deviation: peer_mgr.100] UNS-04: a peer info is owned by the session thread only (pool and peers hold clones), so `Rc<RefCell<_>>` replaces the shared pointer; every borrow is scoped so it never spans a callback.
pub type PeerInfoPtr = std::rc::Rc<RefCell<tr_peer_info>>;
pub type tr_swarm__Peers = Vec<shim::SharedPtr<dyn tr_peerMsgs__virtual>>;
//|     using Pool = small::map<tr_socket_address, std::shared_ptr<tr_peer_info>>;
// [deviation: peer_mgr.100]
pub type tr_swarm__Pool = BTreeMap<tr_socket_address, PeerInfoPtr>;
//|
//|     class WishlistMediator final : public Wishlist::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit WishlistMediator(tr_swarm& swarm)
impl tr_swarm__WishlistMediator<'_> {
// [deviation: peer_mgr.602] RW-15a: the mediator is a short-lived view built from the swarm's fields (BUG-11c rest): it holds `&tr_torrent` and shared borrows of the peers and webseeds, no raw pointers
pub fn new(swarm: &tr_swarm) -> tr_swarm__WishlistMediator<'_> {
let this = tr_swarm__WishlistMediator {
//|             : tor_{ *swarm.tor }
tor_: tr_swarm::tor_of(&swarm.tor),
//|             , swarm_{ swarm }
peers_: &swarm.peers,
webseeds_: &swarm.webseeds,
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
#[derive(Clone, Copy)]
pub struct tr_swarm__WishlistMediator<'a> {
    tor_: &'a tr_torrent,
    peers_: &'a tr_swarm__Peers,
    webseeds_: &'a Vec<Option<Box<dyn tr_webseed__virtual>>>,
}
impl Wishlist__Mediator for tr_swarm__WishlistMediator<'_> {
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
}
//|
//|     [[nodiscard]] auto unique_lock() const
//|     {
impl tr_swarm {
// [deviation: peer_mgr.104]
// SAFETY: `this` is a raw pointer to the live swarm and tor is live for the swarm's lifetime, as upstream (D-081, D-097(c)); the guard holds no borrow of the swarm
pub unsafe fn unique_lock(this: *const tr_swarm) -> shim::RecursiveRawGuard {
//|         return tor->unique_lock();
// SAFETY: `this` is a live swarm whose `tor` is live, per this fn's caller contract (see the SAFETY note on the fn)
return unsafe { tr_torrent::unique_lock((*this).tor) };
//|     }
} }
impl tr_swarm {
// UNS-02: the safe form of `unique_lock` for a swarm reached through a reference; the guard owns an `Arc` of the session mutex, so it holds no borrow of the swarm
pub fn session_lock(&self) -> shim::RecursiveRawGuard {
    // SAFETY: self is the live swarm and its torrent is live for the swarm's lifetime, as upstream; only the mutex's `Arc` is cloned
    unsafe { tr_swarm::unique_lock(self) }
}
}
//|
//|     tr_swarm(tr_peerMgr* manager_in, tr_torrent* tor_in) noexcept
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
// INVARIANT: manager_in/tor_in are live; the caller (tr_peerMgrAddTorrent) hands the returned root to add_swarm, which owns it.
pub unsafe fn new(manager_in: *mut tr_peerMgr, tor_in: *mut tr_torrent) -> *mut Self {
let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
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
wishlist: None,
connectable_pool: BTreeMap::new(),
// [deviation: peer_mgr.500]
optimistic: null_peer_msgs(),
get_client_advertised_port: Box::new(|| tr_port::default()),
tags_: std::array::from_fn(|_| ObserverTag::new()),
pool_is_all_upload_only_: Cell::new(None),
// RW-15f item 6: the allocation root, written below once the Box is in place
self_root: std::ptr::NonNull::dangling(),
}));
//|               tor_in->done_.observe([this](tr_torrent*, bool) { on_torrent_done(); }),
// SAFETY: this_ptr comes from Box::into_raw above and stays valid until Box::from_raw at the end; tor outlives the swarm, as in upstream
unsafe {
// RW-15f item 6: a copy of the Box::into_raw root, the webseeds' event sink (never `self as *mut` of a `&mut self`)
(*this_ptr).self_root = std::ptr::NonNull::new(this_ptr).expect("Box::into_raw is non-null");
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
// RW-14: the wishlist follows the torrent's signals through the swarm (it observed them itself before)
// [deviation: peer_mgr.667] RW-14: wishlist reached by direct wishlist_notify calls; its four torrent-signal handlers are registered here, at swarm construction
(*this_ptr).tags_[8] = (*tor_in).files_wanted_changed_.observe(Box::new(move |_: (*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, bool)| (*this_ptr).wishlist_notify(|w, med| w.on_files_wanted_changed(med))));
(*this_ptr).tags_[9] = (*tor_in).priority_changed_.observe(Box::new(move |_: (*mut tr_torrent, *const tr_file_index_t, tr_file_index_t, tr_priority_t)| (*this_ptr).wishlist_notify(|w, med| w.on_priority_changed(med))));
(*this_ptr).tags_[10] = (*tor_in).sequential_download_changed_.observe(Box::new(move |_: (*mut tr_torrent, bool)| (*this_ptr).wishlist_notify(|w, med| w.on_sequential_download_changed(med))));
(*this_ptr).tags_[11] = (*tor_in).sequential_download_from_piece_changed_.observe(Box::new(move |_: (*mut tr_torrent, tr_piece_index_t)| (*this_ptr).wishlist_notify(|w, med| w.on_sequential_download_from_piece_changed(med))));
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
let lock = self.session_lock();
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
/// RW-15a: the torrent as a shared reference tied to the borrow of the `tor` field (it outlives the swarm; one `unsafe` for all mediator reads). A free fn over the field so the borrow stays disjoint from `wishlist`.
fn tor_of(tor: &*mut tr_torrent) -> &tr_torrent {
    // SAFETY: tor is live for the swarm's lifetime, as in upstream (the swarm is removed from the manager when the torrent is freed)
    unsafe { &**tor }
} }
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
let lock = self.session_lock();
//|
//|         peer_disconnect.emit(tor, peer->has(), peer->active_requests);
// SAFETY: peer is a live peer of this swarm, as in upstream
unsafe { self.wishlist_notify(|w, _| w.on_peer_disconnect(&*((*peer.get_unsized()).has() as *const tr_bitfield), &(*peer.get_unsized()).base_peer_msgs_mut().base.active_requests)); }
//|
//|         auto const& peer_info = peer->peer_info;
// SAFETY: peer is a live peer of this swarm, as in upstream
let peer_info = unsafe { &(*peer.get_unsized()).base_peer_msgs_mut().peer_info };
//|         TR_ASSERT(peer_info);
//|
//|         --stats.peer_count;
{
let n = self.stats.borrow().peer_count;
self.stats.borrow_mut().peer_count = n.wrapping_sub(1);
}
//|         --stats.peer_from_count[peer_info->from_first()];
let from_first = peer_info.borrow().from_first();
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
self.pool_is_all_upload_only_.set(Some(self.connectable_pool.values().all(|key_val| key_val.borrow().is_upload_only())));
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
pub fn get_existing_peer_info(&self, socket_address: &tr_socket_address) -> Option<PeerInfoPtr> {
//|         if (auto it = connectable_pool.find(socket_address); it != std::end(connectable_pool))
//|         {
{
let it = self.connectable_pool.get(socket_address);
if it.is_some() {
//|             return it->second;
return Some(it.unwrap().clone());
//|         }
} }
//|
//|         return {};
return None;
//|     }
} }
//|
//|     std::shared_ptr<tr_peer_info> ensure_info_exists(
//|         tr_socket_address const& socket_address,
//|         uint8_t const flags,
//|         tr_peer_from const from)
//|     {
impl tr_swarm {
// [deviation: peer_mgr.673] RW-19b item 25: the torrent's session comes from the caller (tr_peerMgrAddPex reads it from its `tor` argument), so no torrent byte is read through `self.tor` on the pex path
pub(crate) fn ensure_info_exists(&mut self, session: *mut tr_session, socket_address: &tr_socket_address, flags: u8, from: tr_peer_from) -> PeerInfoPtr {
//|         TR_ASSERT(socket_address.is_valid());
TR_ASSERT!(socket_address.is_valid());
//|         TR_ASSERT(from < TR_PEER_FROM_N_TYPES);
TR_ASSERT!(from < TR_PEER_FROM_N_TYPES);
//|
//|         auto peer_info = get_existing_peer_info(socket_address);
let mut peer_info: Option<PeerInfoPtr> = self.get_existing_peer_info(socket_address);
//|         if (peer_info)
//|         {
if let Some(existing) = &peer_info {
//|             peer_info->found_at(from);
existing.borrow_mut().found_at(from);
//|             peer_info->set_pex_flags(flags);
existing.borrow_mut().set_pex_flags(flags);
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
// SAFETY: the session outlives the swarm and so this closure, as in upstream
let advertised_port: Box<dyn FnMut() -> tr_port> = Box::new(move || unsafe { (*session).advertisedPeerPort() });
// SAFETY: session is the live session of this swarm's torrent (the caller passes `tor.session`), as in upstream
let global_address = unsafe { (*session).global_address(socket_address.address().r#type) };
let new_info = std::rc::Rc::new(RefCell::new(tr_peer_info::new(socket_address.clone(), flags, from, global_address.unwrap_or(tr_address::new()), advertised_port)));
peer_info = Some(self.connectable_pool.entry(socket_address.clone()).or_insert(new_info).clone());
//|             ++stats.known_peer_from_count[from];
self.known_peer_from_count_update(from.0 as usize, |n| n.saturating_add(1));
//|         }
}
//|
//|         mark_all_upload_only_flag_dirty();
self.mark_all_upload_only_flag_dirty();
//|
//|         return peer_info;
return peer_info.unwrap();
//|     }
} }
//|
//|     static void peer_callback_bt(tr_peerMsgs* const msgs, tr_peer_event const& event, void* const vs)
//|     {
impl tr_swarm {
/// # Safety
/// `msgs` must be the live peer and `vs` the live swarm that peer-msgs hands to its callback; the caller is on the session thread.
// SAFETY: the contract is the `# Safety` section above; peer-msgs passes its own peer and the swarm registered with it
pub unsafe fn peer_callback_bt(msgs: *mut dyn tr_peerMsgs__virtual, event: &tr_peer_event, vs: *mut c_void) {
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
// RW-15d: typed swarm-local dispatch (tr_swarm::handle); the three upstream lines are its SentCancel arm
//|                 auto const loc = tor->piece_loc(event.pieceIndex, event.offset);
//|                 s->sent_cancel.emit(tor, msgs, loc.block);
(*s).handle(None, event);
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
tr_announcerAddBytes(&*tor, TR_ANN_UP as i32, event.length);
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
//|             s->mark_all_upload_only_flag_dirty();
// RW-15d: both lines are tr_swarm::handle's GotHave arm
(*s).handle(None, event);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotHaveAll:
tr_peer_event__Type::ClientGotHaveAll => {
//|             s->got_have_all.emit(s->tor);
//|             s->mark_all_upload_only_flag_dirty();
// RW-15d: both lines are tr_swarm::handle's GotHaveAll arm
(*s).handle(None, event);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotHaveNone:
tr_peer_event__Type::ClientGotHaveNone => {
//|             s->mark_all_upload_only_flag_dirty();
// RW-15d: tr_swarm::handle's GotHaveNone arm
(*s).handle(None, event);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotBitfield:
tr_peer_event__Type::ClientGotBitfield => {
//|             s->got_bitfield.emit(s->tor, msgs->has());
//|             s->mark_all_upload_only_flag_dirty();
// RW-15d: both lines are tr_swarm::handle's GotBitfield arm; the publisher is read through a shared reference
(*s).handle(Some(&*msgs), event);
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotChoke:
tr_peer_event__Type::ClientGotChoke => {
//|             s->got_choke.emit(s->tor, msgs->active_requests);
// RW-15d: tr_swarm::handle's GotChoke arm; the publisher is read through a shared reference (was a `&mut`)
(*s).handle(Some(&*msgs), event);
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
if !event.port.empty() && (info.borrow().listen_port().empty() || info.borrow().listen_port() != event.port) {
//|                 s->on_got_port(msgs, event);
// RW-15c: the publishing peer by `&mut`: its trampoline holds it raw, and the `info` borrow above has ended
(*s).on_got_port(&mut *msgs, event);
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
for i in 0..n {
//|             webseeds.emplace_back(tr_webseed::create(*tor, tor->webseed(i), &tr_swarm::peer_callback_webseed, this));
    // SAFETY: self.tor is the torrent that owns this swarm and outlives it, as upstream.
    let url: &[u8] = unsafe { (*self.tor).webseed(i) };
    // [deviation: peer_mgr.664] the raw torrent pointer is passed to webseed create, not a &mut reborrow (BUG-42)
    // [deviation: peer_mgr.682] RW-15f item 6: the webseed's sink is this swarm by its allocation root (self_root), not
    // `self as *mut` of this `&mut self` (provenance); create_for_swarm pairs it with peer_callback_webseed
    // SAFETY: self.tor is the live torrent that owns this swarm; create initialises through the raw pointer, as upstream
    let webseed = tr_webseed::create_for_swarm(self.tor, url, self.self_root);
    self.webseeds.push(webseed);
//|         }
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
let lock = self.session_lock();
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
    tr_peer_info::destroy_handshake_of(peer_info);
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
// RW-15b: the peer writes its Cancel and hands back its SentCancel event instead of publishing it; the swarm handles the
// event once it is done walking its peers (`cancel_all_requests_for_block`).
pub unsafe fn maybe_send_cancel_request(peer: Option<&mut dyn tr_peerMsgs__virtual>, block: tr_block_index_t, muted: *const dyn tr_peer__virtual) -> Option<tr_peer_event> {
//|         if (peer != nullptr && peer != muted)
//|         {
if let Some(peer) = peer {
    // [deviation: peer_mgr.501]
    if !std::ptr::addr_eq(peer as *const dyn tr_peerMsgs__virtual, muted) {
//|             peer->maybe_cancel_block_request(block);
        return peer.maybe_cancel_block_request_event(block);
//|         }
} }
//|     }
None
} }
//|
//|     void cancel_all_requests_for_block(tr_block_index_t block, tr_peer const* no_notify)
//|     {
impl tr_swarm {
/// # Safety
/// Every raw-pointer argument must be non-null, aligned and point at a live object of its type (swarm, torrent, peer manager, session, peer or message handler) for the whole call, with no other reference to it live; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
// RW-15b: raw receiver and event drain. The peers do not publish their SentCancel while the swarm walks them (that
// re-entered `peer_callback_bt`, which takes the swarm again, under the walk's borrow); their events are collected and
// the swarm handles them after the walk, in peer order, as their callback would. Nothing reads the wishlist between
// the cancels, so it gets the same calls in the same order, still before the caller's `on_got_block`.
pub unsafe fn cancel_all_requests_for_block(s: *mut tr_swarm, block: tr_block_index_t, no_notify: *const dyn tr_peer__virtual) {
let mut events: Vec<(*mut dyn tr_peerMsgs__virtual, tr_peer_event)> = Vec::new();
//|         for (auto const& peer : peers)
//|         {
// s is the live swarm (caller contract); the shared borrow of its peer list ends with the loop, and the peer calls in it
// no longer reach the swarm
// SAFETY: `s` is the live swarm, per the caller contract of this `unsafe fn` (see the comment above the loop)
for peer in unsafe { (*s).peers.iter() } {
//|             maybe_send_cancel_request(peer.get(), block, no_notify);
    let peer_ptr: *mut dyn tr_peerMsgs__virtual = peer.get_unsized();
    // SAFETY: peer_ptr is a live peer of this swarm, as in upstream; a null pointer is passed on as None
    let peer_ref: Option<&mut dyn tr_peerMsgs__virtual> = if peer_ptr.is_null() { None } else { Some(unsafe { &mut *peer_ptr }) };
    // the peer reference is live for the call and muted is only compared by address (caller contract)
    // SAFETY: peer_ref is the live peer of this swarm and `no_notify` is only compared by address, per the caller contract of this `unsafe fn`
    if let Some(event) = unsafe { Self::maybe_send_cancel_request(peer_ref, block, no_notify) } {
        events.push((peer_ptr, event));
    }
//|         }
}
//|     }
for (peer, event) in events {
    // the swarm is this peer's callback data, as `create_bit_torrent_peer` set it; no peer left the swarm since the walk
    // SAFETY: `peer` is a live peer of this swarm and `s` is the swarm (see the comment above); moved unsafe: the callee became `unsafe fn` (RS-18)
    unsafe { Self::peer_callback_bt(peer, &event, s as *mut c_void) };
}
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
let lock = self.session_lock();
//|         stop();
self.stop();
//|         tor->swarm = nullptr;
// RW-15a: the swarm leaves the manager's lookup (it stays alive until remove_swarm after the emit)
// SAFETY: tor and manager are live for the swarm's lifetime, as in upstream (manager owns this swarm and outlives it)
unsafe { (*self.manager).detach_swarm((*self.tor).id()); }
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
let lock = self.session_lock();
//|
//|         for (auto const& [socket_address, peer_info] : connectable_pool)
//|         {
for peer_info in self.connectable_pool.values() {
//|             peer_info->set_upload_only();
    peer_info.borrow_mut().set_upload_only(true);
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
    unsafe { tr_announcerAddBytes(&*self.tor, TR_ANN_DOWN as i32, (*self.tor).piece_size__2(piece)); }
//|         }
}
// RW-14: the wishlist saw this signal after the swarm's own handler, as when it observed it
self.wishlist_notify(|w, _| w.on_piece_completed(piece));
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
// RW-14: the wishlist saw this signal after the swarm's own strikes, as when it observed it
// SAFETY: this is the live swarm; the loops above hold no borrow of it any more
unsafe { (*this).wishlist_notify(|w, med| w.on_got_bad_piece(med, piece)); }
//|
//|         tr_announcerAddBytes(tor, TR_ANN_CORRUPT, byte_count);
// SAFETY: tor is live for the swarm's lifetime, as in upstream
unsafe { tr_announcerAddBytes(&*(*this).tor, TR_ANN_CORRUPT as i32, byte_count); }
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
/// # Safety
/// `peer` must be the live webseed peer and `vs` the live swarm that the webseed hands to its callback; the caller is on the session thread.
// SAFETY: the contract is the `# Safety` section above; the webseed passes itself and the swarm registered with it
pub unsafe fn peer_callback_webseed(peer: *mut dyn tr_peer__virtual, event: &tr_peer_event, vs: *mut c_void) {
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
// RW-15d: typed dispatch of the swarm-local peer events (rest item 2 of RW-15c). Each arm is the body of one upstream
// case of peer_callback_bt / peer_callback_common, in the upstream order; the arms touch only the swarm (wishlist, upload-only
// flags) and read the publishing peer through a shared reference. GotBlock, SentPieceData, GotPieceData, GotPort and Error
// stay in the callbacks (torrent signals, session counters, the cancel walk, the publisher by `&mut`).
impl tr_swarm {
pub fn handle(&mut self, peer: Option<&dyn tr_peerMsgs__virtual>, event: &tr_peer_event) {
match event.r#type {
    tr_peer_event__Type::ClientSentCancel => {
        let loc = tr_swarm::tor_of(&self.tor).piece_loc(event.pieceIndex, event.offset, 0);
        self.wishlist_notify(|w, _| w.on_sent_cancel(loc.block));
    }
    tr_peer_event__Type::ClientGotHave => {
        self.wishlist_notify(|w, _| w.on_got_have(event.pieceIndex));
        self.mark_all_upload_only_flag_dirty();
    }
    tr_peer_event__Type::ClientGotHaveAll => {
        self.wishlist_notify(|w, _| w.on_got_have_all());
        self.mark_all_upload_only_flag_dirty();
    }
    tr_peer_event__Type::ClientGotHaveNone => {
        self.mark_all_upload_only_flag_dirty();
    }
    tr_peer_event__Type::ClientGotBitfield => {
        let peer = peer.expect("GotBitfield comes from a peer");
        self.wishlist_notify(|w, _| w.on_got_bitfield(peer.has()));
        self.mark_all_upload_only_flag_dirty();
    }
    tr_peer_event__Type::ClientGotChoke => {
        let peer = peer.expect("GotChoke comes from a peer");
        self.wishlist_notify(|w, _| w.on_got_choke(&peer.base_peer_msgs().base.active_requests));
    }
    tr_peer_event__Type::ClientSentRequest => {
        let tor = tr_swarm::tor_of(&self.tor);
        let loc_begin = tor.piece_loc(event.pieceIndex, event.offset, 0);
        let loc_end = tor.piece_loc(event.pieceIndex, event.offset, event.length);
        self.wishlist_notify(|w, _| w.on_sent_request(tr_block_span_t { begin: loc_begin.block, end: loc_end.block }));
    }
    tr_peer_event__Type::ClientGotRej => {
        let loc = tr_swarm::tor_of(&self.tor).piece_loc(event.pieceIndex, event.offset, 0);
        self.wishlist_notify(|w, _| w.on_got_reject(loc.block));
    }
    _ => {
        TR_ASSERT_MSG!(false, b"not a swarm-local event");
    }
}
} }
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
// RW-15d: the four upstream lines are tr_swarm::handle's SentRequest arm
//|                 auto const loc_begin = tor->piece_loc(event.pieceIndex, event.offset);
//|                 auto const loc_end = tor->piece_loc(event.pieceIndex, event.offset, event.length);
//|                 s->sent_request.emit(tor, peer, { loc_begin.block, loc_end.block });
(*s).handle(None, event);
//|             }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case tr_peer_event::Type::ClientGotRej:
tr_peer_event__Type::ClientGotRej => {
//|             {
//|                 auto* const tor = s->tor;
// RW-15d: the three upstream lines are tr_swarm::handle's GotRej arm
//|                 auto const loc = tor->piece_loc(event.pieceIndex, event.offset);
//|                 s->got_reject.emit(tor, peer, loc.block);
(*s).handle(None, event);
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
Self::cancel_all_requests_for_block(s, loc.block, peer);
//|                 peer->blocks_sent_to_client.add(tr_time(), 1);
(*peer).base_mut().blocks_sent_to_client.add(tr_time(), 1);
//|                 peer->blame.set(loc.piece);
(*peer).base_mut().blame.set(loc.piece as usize, true);
//|                 s->got_block.emit(tor, loc.block); // put this line before calling tr_torrent callback
(*s).wishlist_notify(|w, _| w.on_got_block(loc.block));
//|                 tor->on_block_received(loc.block);
tr_torrent::on_block_received_queued((*tor).session, (*tor).id(), loc.block);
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
// RW-15c: safe; the publishing peer comes by `&mut` (peer_callback_bt holds no other reference to it: its trampoline is a
// raw receiver) and nothing called here reaches a peer callback, the torrent or the manager
pub fn on_got_port(&mut self, msgs: &mut dyn tr_peerMsgs__virtual, event: &tr_peer_event) {
'exit: {
{
//|         auto info_this = msgs->peer_info;
//|         TR_ASSERT(info_this->is_connected());
//|         TR_ASSERT(info_this->listen_port() != event.port);
let info_this: PeerInfoPtr = msgs.base_peer_msgs_mut().peer_info.clone();
TR_ASSERT!(info_this.borrow().is_connected());
TR_ASSERT!(info_this.borrow().listen_port() != event.port);
//|
//|         // we already know about this peer
//|         if (auto it_that = connectable_pool.find({ info_this->listen_address(), event.port });
//|             it_that != std::end(connectable_pool))
// we already know about this peer
let key: tr_socket_address = tr_socket_address::new__2(info_this.borrow().listen_address(), event.port);
if let Some(it_that) = self.connectable_pool.get(&key) {
//|         {
//|             auto const info_that = it_that->second;
//|             TR_ASSERT(it_that->first == info_that->listen_socket_address());
//|             TR_ASSERT(it_that->first.address() == info_this->listen_address());
//|             TR_ASSERT(it_that->first.port() != info_this->listen_port());
//|
//|             // if there is an existing connection to this peer, keep the better one
//|             if (info_that->is_connected() && on_got_port_duplicate_connection(msgs, info_that))
//|             {
let info_that: PeerInfoPtr = it_that.clone();
TR_ASSERT!(key.operator_eq(info_that.borrow().listen_socket_address()));
TR_ASSERT!(key.address() == info_this.borrow().listen_address());
TR_ASSERT!(key.port() != info_this.borrow().listen_port());
let that_connected = info_that.borrow().is_connected();
if that_connected && self.on_got_port_duplicate_connection(&mut *msgs, info_that.clone()) {
//|                 goto EXIT; // NOLINT cppcoreguidelines-avoid-goto
break 'exit;
//|             }
}
//|
//|             // merge the peer info objects
//|             info_this->merge(*info_that);
//|
//|             // info_that will be replaced by info_this later, so decrement stat
//|             --stats.known_peer_from_count[info_that->from_first()];
// the two infos are distinct pool entries (different listen ports), so the two borrows cannot collide
info_this.borrow_mut().merge(&mut info_that.borrow_mut());
self.known_peer_from_count_update(info_that.borrow().from_first().0 as usize, |n| n.wrapping_sub(1));
//|         }
}
//|
//|         // erase the old peer info entry
//|         stats.known_peer_from_count[info_this->from_first()] -= connectable_pool.erase(info_this->listen_socket_address());
//|
//|         // set new listen port
//|         info_this->set_listen_port(event.port);
//|
//|         // insert or replace the peer info ptr at the target location
//|         ++stats.known_peer_from_count[info_this->from_first()];
//|         connectable_pool.insert_or_assign(info_this->listen_socket_address(), std::move(info_this));
self.erase_pool_entry(&info_this);
info_this.borrow_mut().set_listen_port(event.port);
self.known_peer_from_count_update(info_this.borrow().from_first().0 as usize, |n| n.saturating_add(1));
let new_key = info_this.borrow().listen_socket_address().clone();
self.connectable_pool.insert(new_key, info_this);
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
// RW-15c: safe; the publishing peer comes by `&mut`. The other peers of the walk are reached through their raw handles,
// and the publishing peer is never reached through its handle (it is compared by address and used through `msgs`), so no
// second reference to it is formed while `msgs` is live.
pub fn on_got_port_duplicate_connection(&mut self, msgs: &mut dyn tr_peerMsgs__virtual, info_that: PeerInfoPtr) -> bool {
{
//|         auto const info_this = msgs->peer_info;
//|
//|         TR_ASSERT(info_that->is_connected());
//|
//|         if (CompareAtomsByUsefulness(*info_this, *info_that))
//|         {
//|             auto const it = std::find_if(
//|                 std::begin(peers),
//|                 std::end(peers),
//|                 [&info_that](auto const& peer) { return peer->peer_info == info_that; });
let info_this: PeerInfoPtr = msgs.base_peer_msgs_mut().peer_info.clone();
TR_ASSERT!(info_that.borrow().is_connected());
let this_is_more_useful = CompareAtomsByUsefulness.operator_call(&info_this.borrow(), &info_that.borrow());
if this_is_more_useful {
let msgs_addr: *const dyn tr_peerMsgs__virtual = &*msgs;
let it: Option<*mut dyn tr_peerMsgs__virtual> = self.peers.iter().map(|peer| peer.get_unsized()).find(|&p| {
    if std::ptr::addr_eq(p, msgs_addr) {
        std::rc::Rc::ptr_eq(&msgs.base_peer_msgs().peer_info, &info_that)
    } else {
        // SAFETY: p is a live peer of this swarm other than the publishing one (checked by address above), as in upstream
        std::rc::Rc::ptr_eq(unsafe { &(*p).base_peer_msgs().peer_info }, &info_that)
    }
});
//|             TR_ASSERT(it != std::end(peers));
TR_ASSERT!(it.is_some());
//|             (*it)->disconnect_soon();
let that = it.unwrap();
if std::ptr::addr_eq(that, msgs_addr) {
    msgs.base_peer_msgs_mut().disconnect_soon();
} else {
    // SAFETY: that is a live peer of this swarm other than the publishing one (checked by address above), as in upstream
    unsafe { (*that).base_peer_msgs_mut().disconnect_soon() };
}
//|
//|             return false;
return false;
//|         }
}
//|
//|         info_that->merge(*info_this);
//|         msgs->disconnect_soon();
//|         stats.known_peer_from_count[info_this->from_first()] -= connectable_pool.erase(info_this->listen_socket_address());
info_that.borrow_mut().merge(&mut info_this.borrow_mut());
msgs.base_peer_msgs_mut().disconnect_soon();
self.erase_pool_entry(&info_this);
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
    tags_: [ObserverTag; 12],
    // C++ std::function const (R4.16)
    get_client_advertised_port: Box<dyn FnMut() -> tr_port>,
    optimistic: *mut dyn tr_peerMsgs__virtual,
    connectable_pool: tr_swarm__Pool,
    wishlist: Option<Box<Wishlist>>,
    peers: tr_swarm__Peers,
    webseeds: Vec<Option<Box<dyn tr_webseed__virtual>>>,
    // INVARIANT: the torrent this swarm belongs to; freeTorrent frees the swarm (remove_swarm) before it frees the torrent.
    tor: *mut tr_torrent,
    // INVARIANT: the tr_peerMgr that owns this swarm in swarms_/doomed_swarms_; it frees its swarms in its own drop.
    manager: *mut tr_peerMgr,
    is_running: bool,
    optimistic_unchoke_time_scaler: u8,
    // [deviation: peer_mgr.103]
    stats: RefCell<tr_swarm_stats>,
    // RW-14: the nine peer observables are gone; the swarm calls `wishlist_notify` where it emitted them
    // RW-15f item 6: copy of the swarm's Box::into_raw root (written once in `new`), handed to its webseeds as their sink
    self_root: std::ptr::NonNull<tr_swarm>,
}
impl tr_swarm {
    // RS-02: one borrow for the `stats.known_peer_from_count[from]` read-modify-write.
    fn known_peer_from_count_update(&self, from: usize, f: impl FnOnce(u16) -> u16) {
        let mut stats = self.stats.borrow_mut();
        stats.known_peer_from_count[from] = f(stats.known_peer_from_count[from]);
    }
    // RS-02: `stats.known_peer_from_count[info->from_first()] -= connectable_pool.erase(info->listen_socket_address())`.
    fn erase_pool_entry(&mut self, info: &PeerInfoPtr) {
        let erased: u16 = self.connectable_pool.remove(info.borrow().listen_socket_address()).is_some() as u16;
        self.known_peer_from_count_update(info.borrow().from_first().0 as usize, |n| n.wrapping_sub(erased));
    }
}
//|
//| bool tr_swarm::WishlistMediator::client_has_block(tr_block_index_t block) const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn client_has_block(&self, block: tr_block_index_t) -> bool {
//|     return tor_.has_block(block);
self.tor_.has_block(block)
//| }
} }
//|
//| bool tr_swarm::WishlistMediator::client_has_piece(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn client_has_piece(&self, piece: tr_piece_index_t) -> bool {
//|     return tor_.has_blocks(block_span(piece));
self.tor_.has_blocks(self.block_span(piece))
//| }
} }
//|
//| bool tr_swarm::WishlistMediator::client_wants_piece(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn client_wants_piece(&self, piece: tr_piece_index_t) -> bool {
//|     return tor_.piece_is_wanted(piece);
self.tor_.piece_is_wanted(piece)
//| }
} }
//|
//| bool tr_swarm::WishlistMediator::is_sequential_download() const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn is_sequential_download(&self) -> bool {
//|     return tor_.is_sequential_download();
self.tor_.is_sequential_download()
//| }
} }
//|
//| tr_piece_index_t tr_swarm::WishlistMediator::sequential_download_from_piece() const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn sequential_download_from_piece(&self) -> tr_piece_index_t {
//|     return tor_.sequential_download_from_piece();
self.tor_.sequential_download_from_piece()
//| }
} }
//|
//| size_t tr_swarm::WishlistMediator::count_piece_replication(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn count_piece_replication(&self, piece: tr_piece_index_t) -> usize {
//|     auto const op = [piece](size_t acc, auto const& peer)
//|     {
//|         return acc + (peer->has_piece(piece) ? 1U : 0U);
//|     };
//|     return std::accumulate(std::begin(swarm_.peers), std::end(swarm_.peers), size_t{}, op) +
//|         std::accumulate(std::begin(swarm_.webseeds), std::end(swarm_.webseeds), size_t{}, op);
// SAFETY: the peers are live peer objects of the swarm this view borrows from, as in upstream
unsafe {
let from_peers: usize = self.peers_.iter().fold(0usize, |acc, peer| acc.wrapping_add(usize::from((*(peer.get_unsized() as *mut dyn tr_peer__virtual)).has_piece(piece))));
let from_webseeds: usize = self.webseeds_.iter().fold(0usize, |acc, webseed| acc.wrapping_add(usize::from((&**webseed.as_ref().unwrap() as &dyn tr_peer__virtual).has_piece(piece))));
from_peers.wrapping_add(from_webseeds)
//| }
} } }
//|
//| tr_block_span_t tr_swarm::WishlistMediator::block_span(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn block_span(&self, piece: tr_piece_index_t) -> tr_block_span_t {
//|     return tor_.block_span_for_piece(piece);
self.tor_.block_span_for_piece(piece)
//| }
} }
//|
//| tr_piece_index_t tr_swarm::WishlistMediator::piece_count() const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn piece_count(&self) -> tr_piece_index_t {
//|     return tor_.piece_count();
self.tor_.piece_count()
//| }
} }
//|
//| tr_priority_t tr_swarm::WishlistMediator::priority(tr_piece_index_t piece) const
//| {
impl tr_swarm__WishlistMediator<'_> {
pub fn priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
//|     return tor_.piece_priority(piece);
self.tor_.piece_priority(piece)
//| }
} }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_files_wanted_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return tor_.files_wanted_changed_.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_peer_disconnect(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&, tr_bitfield const&>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.peer_disconnect.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_bad_piece(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return tor_.got_bad_piece_.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_bitfield(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.got_bitfield.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_block(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_block_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.got_block.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_choke(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_bitfield const&>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.got_choke.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_have(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.got_have.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_have_all(
//|     libtransmission::SimpleObservable<tr_torrent*>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.got_have_all.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_got_reject(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.got_reject.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_piece_completed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return tor_.piece_completed_.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_priority_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return tor_.priority_changed_.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sent_cancel(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.sent_cancel.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sent_request(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_peer*, tr_block_span_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return swarm_.sent_request.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sequential_download_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, bool>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return tor_.sequential_download_changed_.observe(std::move(observer));
//| }
//|
//| libtransmission::ObserverTag tr_swarm::WishlistMediator::observe_sequential_download_from_piece_changed(
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t>::Observer observer)
//| {
// [no-equivalent: observer registration; the swarm calls the wishlist's on_* methods directly (RW-14)]
//|     return tor_.sequential_download_from_piece_changed_.observe(std::move(observer));
//| }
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
    // INVARIANT: session_in is the live session; torrents/blocklist point at that session's fields (addr_of_mut!).
    pub unsafe fn new(session_in: *mut tr_session, timer_maker: *const (dyn TimerMaker + 'static), torrents: *mut tr_torrents, blocklist: *mut Blocklists) -> *mut Self {
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
//|         : session{ session_in }
            session: session_in,
//|         , torrents_{ torrents }
            torrents_: torrents as *mut tr_torrents,
//|         , blocklists_{ blocklist }
            blocklists_: blocklist as *mut Blocklists,
            incoming_handshakes: Handshakes::new(),
//|         , handshake_mediator_{ *session, timer_maker, torrents }
            // [deviation: peer_mgr.669] RW-15f item 1: the mediator is its own heap object (MediatorBox), freed after the handshakes and the swarms
            // SAFETY: this `unsafe fn`'s own `# Safety` contract requires session_in, timer_maker and torrents to be live for the call, which is HandshakeMediator::new's contract
            handshake_mediator_: MediatorBox::new(unsafe { HandshakeMediator::new(session_in, timer_maker, torrents) }),
            // RW-15f item 2: the allocation root, written below once the Box is in place
            root_: std::ptr::NonNull::dangling(),
            outbound_candidates_: Vec::new(),
//|         , bandwidth_timer_{ timer_maker.create([this]() { bandwidth_pulse(); }) }
            bandwidth_timer_: None,
//|         , peer_info_timer_{ timer_maker.create([this]() { peer_info_pulse(); }) }
            peer_info_timer_: None,
//|         , rechoke_timer_{ timer_maker.create([this]() { rechoke_pulse_marshall(); }) }
            rechoke_timer_: None,
//|         , blocklists_tag_{ blocklist.observe_changes([this]() { on_blocklists_changed(); }) }
            blocklists_tag_: ObserverTag::new(),
            swarms_: HashMap::new(),
            doomed_swarms_: HashMap::new(),
        }));
//|     {
        // SAFETY: this_ptr comes from Box::into_raw above and stays valid until the Box::from_raw at the end; the timers and the blocklist observer only call back while the manager lives, as upstream
        unsafe {
            // RW-15f item 2: a copy of the Box::into_raw root, captured by the handshakes' on_done closures (never `self as *mut`)
            (*this_ptr).root_ = std::ptr::NonNull::new(this_ptr).expect("Box::into_raw is non-null");
            // [deviation: timer.002] BUG-95: the timer callbacks must be Send; the root pointer travels as a SendPtr (a bare address)
            let this_sp = shim::SendPtr::new(this_ptr);
            (*this_ptr).bandwidth_timer_ = (*timer_maker).create__2(Box::new(move || {
                // SAFETY: the timer is owned by the manager, so the manager is alive whenever it fires. The manager is built on the tr_sessionInit caller thread and the timers fire on the session thread: the writes before start_repeating happen-before the first fire (arming takes the loop's state lock, which the loop takes before a turn). The construction window after the arm is not ordered by anything but the interval. BUG-98 made the timer's own state safe to share with the loop thread, so that part is closed; what stays open is the owner object's construction window (F-1).
                unsafe { tr_peerMgr::bandwidth_pulse(this_sp.get()); }
            }));
            (*this_ptr).peer_info_timer_ = (*timer_maker).create__2(Box::new(move || {
                // RW-15d: the pulse takes the manager by `&mut` and the session's torrent list through `Ctx` (re-entrancy table in
                // docs/audit/batches/A78/RW-15d-fixer-note.md: nothing it calls reaches the manager, a torrent callback or a timer).
                // SAFETY: the timer is owned by the manager, so the manager is alive whenever it fires; no other reference to the
                // manager is live in a timer callback (the event loop calls it from its own frame); torrents_ is the session's live list.
                // The timer is armed on the tr_sessionInit caller thread and fires on the session thread (see the bandwidth timer above).
                unsafe { (*this_sp.get()).pulse_peer_info(); }
            }));
            (*this_ptr).rechoke_timer_ = (*timer_maker).create__2(Box::new(move || {
                // SAFETY: the timer is owned by the manager, so the manager is alive whenever it fires. Armed on the tr_sessionInit caller thread, fires on the session thread (see the bandwidth timer above).
                unsafe { tr_peerMgr::rechoke_pulse_marshall(this_sp.get()); }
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
        // SAFETY: this_ptr is the single Box::into_raw pointer; the manager is freed only by Box::from_raw in the Drop of tr_session__peer_mgr_unique_ptr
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
        // RW-15a: looked up in the manager's own table
        // SAFETY: tor is non-null here and points at a live torrent, as upstream requires
        return if tor.is_null() { std::ptr::null_mut() } else { unsafe { self.swarm_of((*tor).id()) } };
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
        // SAFETY: `this` is the live manager per this fn's SAFETY note, as rechoke_pulse requires
        unsafe { Self::rechoke_pulse(this) };
//|         rechoke_timer_->set_interval(RechokePeriod);
        // SAFETY: `this` is the live manager per this fn's SAFETY note, no `&mut` to it is live
        unsafe { (*this).rechoke_timer_.as_mut().unwrap().set_interval(shim::milliseconds::from(Self::RechokePeriod)) };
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
            for (socket_address, peer_info) in unsafe { (*(*tor).swarm_ptr()).connectable_pool.iter() } {
//|                 peer_info->set_blocklisted_dirty();
                peer_info.borrow_mut().set_blocklisted_dirty();
//|             }
            }
//|
//|             for (auto const& peer : tor->swarm->peers)
//|             {
            // SAFETY: tor is a live torrent and its swarm is live, as upstream requires
            for peer in unsafe { (*(*tor).swarm_ptr()).peers.iter() } {
//|                 peer->peer_info->set_blocklisted_dirty();
//|                 if (peer->peer_info->is_blocklisted(blocklists_))
//|                 {
                // SAFETY: peer is a live peer message object, as upstream requires
                let peer_info: PeerInfoPtr = unsafe { (*peer.get_unsized()).base_peer_msgs().peer_info.clone() };
                peer_info.borrow_mut().set_blocklisted_dirty();
                // SAFETY: the blocklists outlive the manager, as upstream requires
                if unsafe { peer_info.borrow().is_blocklisted(&*self.blocklists_) } {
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
// RW-15f item 1: the handshake mediator is the last field, so it is freed after `incoming_handshakes` and after every swarm (whose peer infos own the outgoing handshakes); upstream destroys it before `incoming_handshakes`.
// Not observable: a handshake's Drop does not use the mediator.
pub struct tr_peerMgr {
    blocklists_tag_: ObserverTag,
    rechoke_timer_: Option<Box<dyn Timer>>,
    peer_info_timer_: Option<Box<dyn Timer>>,
    bandwidth_timer_: Option<Box<dyn Timer>>,
    outbound_candidates_: tr_peerMgr__OutboundCandidates,
    pub incoming_handshakes: Handshakes,
    pub blocklists_: *mut Blocklists,
    pub torrents_: *mut tr_torrents,
    // INVARIANT: the session (and its torrents_/blocklists_ fields) that owns this manager in peer_mgr_; they are declared after peer_mgr_ and so dropped after it.
    pub session: *mut tr_session,
    // RW-15a: the manager owns the swarms, keyed by torrent id; a torrent finds its swarm through `tr_torrent::swarm_ptr`
    swarms_: HashMap<tr_torrent_id_t, SwarmBox>,
    // RW-15a: swarms of doomed torrents: out of the lookup (as `tor->swarm = nullptr` was) but alive until `remove_swarm`, which `freeTorrent` calls after the doomed_ emit (BUG-01)
    doomed_swarms_: HashMap<tr_torrent_id_t, SwarmBox>,
    // RW-15f item 2: copy of the manager's Box::into_raw root (written once in `new`); the handshakes' on_done closures
    // capture it, so a `&mut self` method never hands out a pointer derived from its own borrow
    root_: std::ptr::NonNull<tr_peerMgr>,
    // RW-15f item 1: last field, freed last (see the drop-order note above)
    handshake_mediator_: MediatorBox,
}
// RW-15f item 1: owner of the handshake mediator. Every handshake keeps a raw pointer to the mediator for its whole life,
// so it lives at its own stable heap address (not inside the manager, whose `&mut` retags would invalidate that pointer).
struct MediatorBox(std::ptr::NonNull<HandshakeMediator>);
impl MediatorBox {
    fn new(mediator: HandshakeMediator) -> Self {
        Self(std::ptr::NonNull::new(Box::into_raw(Box::new(mediator))).expect("Box::into_raw is non-null"))
    }
    /// The mediator as handshakes take it: a copy of the allocation root.
    fn as_mediator_ptr(&self) -> *mut dyn tr_handshake__Mediator {
        self.0.as_ptr() as *mut dyn tr_handshake__Mediator
    }
}
impl Drop for MediatorBox {
    fn drop(&mut self) {
        // SAFETY: the pointer came from Box::into_raw in MediatorBox::new, is owned by exactly this MediatorBox and freed exactly once, here; the manager drops it last, after every handshake that points at it
        drop(unsafe { Box::from_raw(self.0.as_ptr()) });
    }
}
/// RW-15d: what a manager pulse borrows from the session besides the manager (RW-15c design line): the session's torrent
/// list for the pulse. Built by the timer callback; a pulse taking `&mut self, &mut Ctx` reaches the torrents only through it.
pub struct Ctx<'a> {
    pub torrents: &'a tr_torrents,
}
// RW-15a: owner of one swarm. The swarm lives at a stable heap address (its observers and peers hold raw pointers to it), so it is held
// by pointer and freed with `Box::from_raw` here, not moved around inside a `Box` (which would invalidate those pointers under Stacked Borrows).
struct SwarmBox(std::ptr::NonNull<tr_swarm>);
impl Drop for SwarmBox {
    fn drop(&mut self) {
        // SAFETY: the pointer came from Box::into_raw in tr_swarm::new, is owned by exactly this SwarmBox and freed exactly once, here
        drop(unsafe { Box::from_raw(self.0.as_ptr()) });
    }
}
impl tr_peerMgr {
    /// Takes ownership of `swarm` (a `tr_swarm::new` result) as the swarm of torrent `id`.
    fn add_swarm(&mut self, id: tr_torrent_id_t, swarm: *mut tr_swarm) {
        let swarm = std::ptr::NonNull::new(swarm).expect("tr_swarm::new returned null");
        let old = self.swarms_.insert(id, SwarmBox(swarm));
        TR_ASSERT!(old.is_none());
    }
    /// The live swarm of torrent `id`, or null (none yet, doomed, or removed).
    pub fn swarm_of(&self, id: tr_torrent_id_t) -> *mut tr_swarm {
        Self::swarm_in(&self.swarms_, id)
    }
    /// RW-15f item 2: `swarm_of` over the swarm map alone, for a caller that holds `&self.swarms_` beside a `&mut` of
    /// another manager field (get_peer_candidates). The result is a copy of the SwarmBox root, or null.
    fn swarm_in(swarms: &HashMap<tr_torrent_id_t, SwarmBox>, id: tr_torrent_id_t) -> *mut tr_swarm {
        swarms.get(&id).map_or(std::ptr::null_mut(), |b| b.0.as_ptr())
    }
    /// RW-15d: the live swarm of torrent `id` by `&mut`, tied to the `&mut` of the manager that owns it (None: none, doomed
    /// or removed). Only for manager methods that hold `&mut self` and call nothing that reaches a swarm by another path.
    fn swarm_mut(&mut self, id: tr_torrent_id_t) -> Option<&mut tr_swarm> {
        // SAFETY: the SwarmBox owns the swarm (from Box::into_raw) and frees it only on drop, which needs `&mut self`; the
        // returned borrow is tied to this `&mut self`, so the swarm cannot be freed or reached through the manager meanwhile
        self.swarms_.get_mut(&id).map(|b| unsafe { b.0.as_mut() })
    }
    /// The swarm of torrent `id` leaves the lookup (on_torrent_doomed) but stays alive until `remove_swarm`.
    fn detach_swarm(&mut self, id: tr_torrent_id_t) {
        if let Some(b) = self.swarms_.remove(&id) {
            self.doomed_swarms_.insert(id, b);
        }
    }
    /// Frees the swarm of torrent `id` (live or doomed), after the doomed_ emit. No-op for an unknown id.
    pub fn remove_swarm(&mut self, id: tr_torrent_id_t) {
        let live = self.swarms_.remove(&id);
        let doomed = self.doomed_swarms_.remove(&id);
        drop(live);
        drop(doomed);
    }
}
impl tr_torrent {
    /// RW-15a: the torrent's swarm, found by its id in the session's peer manager; null when it has none (not added, doomed, freed, or no manager).
    pub fn swarm_ptr(&self) -> *mut tr_swarm {
        if self.session.is_null() {
            return std::ptr::null_mut();
        }
        // SAFETY: self.session is the live session that owns this torrent; its peer manager pointer is null or the live manager, used on the session thread
        let mgr: *const tr_peerMgr = unsafe { (*self.session).peer_mgr_.ptr_ };
        if mgr.is_null() {
            return std::ptr::null_mut();
        }
        // SAFETY: mgr is non-null, so it is the live peer manager of the session
        unsafe { (*mgr).swarm_of(self.id()) }
    }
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
            swarm: tor.swarm_ptr(),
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
    // [deviation: peer_mgr.684] the torrents_/blocklists_ pointers are taken with addr_of_mut! on the session root, not through the accessors' references
    // SAFETY: session is the live session the manager belongs to, as upstream requires; addr_of_mut! forms no reference
    return unsafe { tr_peerMgr::new(session, (*session).timerMaker() as *const dyn TimerMaker, std::ptr::addr_of_mut!((*session).torrents_), std::ptr::addr_of_mut!((*session).blocklists_)) };
//| }
}
//|
//| void tr_peerMgrFree(tr_peerMgr* manager)
//| {
// [deviation: peer_mgr.683] no tr_peerMgrFree: the deleter of session.peer_mgr_ is the Drop of tr_session__peer_mgr_unique_ptr (session.rs), which frees the manager by Box::from_raw
//|     delete manager;
//| }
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
// [deviation: peer_mgr.670] RW-15f item 5: the body is `tr_peerMgrGetNextRequests_raw` (torrent and peer raw, the
// webseed path); this safe form takes the torrent and the peer by reference (peer-msgs path)
pub fn tr_peerMgrGetNextRequests(torrent: &tr_torrent, peer: &(dyn tr_peer__virtual + 'static), numwant: usize) -> Vec<tr_block_span_t> {
    // RW-15f review L2: an always-on guard (the TR_ASSERT is compiled out in release); valid input behaves the same
    assert!(!torrent.swarm_ptr().is_null(), "the torrent has a swarm");
    // SAFETY: torrent and peer are live references for the whole call; the torrent has a live swarm (checked above:
    // the torrent was added to the peer manager and is not doomed), as upstream requires
    unsafe { tr_peerMgrGetNextRequests_raw(torrent, peer, numwant) }
}
/// RW-15f item 5: tr_peerMgrGetNextRequests with the torrent and the peer raw (the webseed path keeps no reference to
/// either across the wishlist walk).
/// # Safety
/// `torrent` must point at a live torrent that has a live swarm (added to the peer manager, not doomed) and `peer` at a
/// live peer, both for the whole call; the caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn tr_peerMgrGetNextRequests_raw(torrent: *const tr_torrent, peer: *const dyn tr_peer__virtual, numwant: usize) -> Vec<tr_block_span_t> {
    // SAFETY: torrent is a live torrent with a live swarm (the swarm is a SwarmBox root copy), as upstream requires; the
    // references to the torrent and the swarm are formed here and end with this block
    unsafe {
//|     TR_ASSERT(!torrent->is_done());
        TR_ASSERT!(!(*torrent).is_done());
//|     tr_swarm const& swarm = *torrent->swarm;
        let swarm: *mut tr_swarm = (*torrent).swarm_ptr();
        TR_ASSERT!(!swarm.is_null());
//|     TR_ASSERT(swarm.wishlist);
        TR_ASSERT!((*swarm).wishlist.is_some());
//|     if (!swarm.wishlist)
//|     {
        if (*swarm).wishlist.is_none() {
//|         return {};
            return Vec::new();
//|     }
        }
//|     return swarm.wishlist->next(numwant, [peer](tr_piece_index_t p) { return peer->has_piece(p); });
        // RW-15a: the view is built from disjoint field borrows (as `wishlist_notify`), so no shared borrow of the whole swarm overlaps the `&mut` into `wishlist`
        let sw: &mut tr_swarm = &mut *swarm;
        let med = tr_swarm__WishlistMediator { tor_: tr_swarm::tor_of(&sw.tor), peers_: &sw.peers, webseeds_: &sw.webseeds };
        return sw.wishlist.as_mut().unwrap().next(&med, numwant, &mut |p: tr_piece_index_t| -> bool {
            // SAFETY: peer is a live peer for the duration of the call, as upstream requires
            unsafe { (*peer).has_piece(p) }
        });
    }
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
// [deviation: peer_mgr.685] RW-19b S7a (16-C3): the torrent comes as `&tr_torrent` (upstream `tr_torrent&`): the peer reads it only while it is built, and keeps the table's pointer (tr_peerMsgsImpl::new), so no `&mut` of the torrent is protected across the build.
pub fn create_bit_torrent_peer(tor: &tr_torrent,
//|     TR_ASSERT(peer_info);
io: shim::SharedPtr<tr_peerIo>, peer_info: PeerInfoPtr, peer_id: tr_peer_id_t) {
//|     TR_ASSERT(tor.swarm != nullptr);
    TR_ASSERT!(!tor.swarm_ptr().is_null());
//|
//|     tr_swarm* swarm = tor.swarm;
    let swarm: *mut tr_swarm = tor.swarm_ptr();
//|
//|     auto const
//|         msgs = tr_peerMsgs::create(tor, std::move(peer_info), std::move(io), peer_id, &tr_swarm::peer_callback_bt, swarm);
    // [deviation: peer_mgr.671] RW-15f item 6: the swarm is the peer's event sink (PeerSink::Swarm, a copy of the SwarmBox root from swarm_ptr), not a fn pointer and a void*
    let msgs: shim::SharedPtr<dyn tr_peerMsgs__virtual> = <dyn tr_peerMsgs__virtual>::create_for_swarm(tor, peer_info, io, peer_id, std::ptr::NonNull::new(swarm).expect("the torrent has a swarm"));
//|     swarm->peers.emplace_back(msgs);
    // SAFETY: swarm is the live swarm of tor (non-null, asserted above); no other reference to it is live here
    let swarm: &mut tr_swarm = unsafe { &mut *swarm };
    swarm.peers.push(msgs.clone());
//|
//|     ++swarm->stats.peer_count;
    // SAFETY: msgs was just created and is a live peer, as upstream requires
    let from_idx: usize = unsafe { (*msgs.get_unsized()).base_peer_msgs().peer_info.borrow().from_first().0 as usize };
    // [deviation: peer_mgr.502]
    let mut stats = swarm.stats.borrow_mut();
    stats.peer_count = (stats.peer_count as i32 + 1) as u16;
//|     ++swarm->stats.peer_from_count[msgs->peer_info->from_first()];
    stats.peer_from_count[from_idx] = (stats.peer_from_count[from_idx] as i32 + 1) as u16;
//|
//|     TR_ASSERT(swarm->stats.peer_count == swarm->peerCount());
    TR_ASSERT!((stats.peer_count as usize) == swarm.peerCount());
//|     TR_ASSERT(swarm->stats.peer_from_count[msgs->peer_info->from_first()] <= swarm->stats.peer_count);
    TR_ASSERT!(stats.peer_from_count[from_idx] <= stats.peer_count);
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
    let mut info: Option<PeerInfoPtr> = if swarm.is_null() { None } else { unsafe { (*swarm).get_existing_peer_info(socket_address) } };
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
//|         info->destroy_handshake();
//|     }
    else if let Some(info) = &info {
        tr_peer_info::destroy_handshake_of(info);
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
//|             info->on_fruitless_connection();
//|
//|             if (!result.read_anything_from_peer)
//|             {
//|                 tr_logAddTraceSwarm(
//|                     swarm,
//|                     fmt::format(
//|                         "marking peer {} as unreachable... num_fruitless is {}",
//|                         info->display_name(),
//|                         info->fruitless_connection_count()));
//|                 info->set_connectable(false);
//|             }
//|         }
        if let Some(info) = info.as_ref().filter(|i| !i.borrow().is_connected()) {
            info.borrow_mut().on_fruitless_connection();
            if !result.read_anything_from_peer {
                tr_logAddTraceSwarm!(swarm, bformat!("marking peer {} as unreachable... num_fruitless is {}", shim::B(&info.borrow().display_name()), info.borrow().fruitless_connection_count()));
                info.borrow_mut().set_connectable(false);
            }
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
//|     }
//|
//|     if (!info)
//|     {
//|         return false;
//|     }
        info = Some(std::rc::Rc::new(RefCell::new(tr_peer_info::new__2(
            socket_address.address().clone(),
            0,
            TR_PEER_FROM_INCOMING,
            Box::new(move || {
                // SAFETY: swarm outlives the peer info that calls this, and the callback is the swarm's own, as the copy would be
                unsafe { ((*swarm).get_client_advertised_port)() }
            }),
        ))));
    }
    let Some(info) = info else {
        return false;
    };
//|
//|     if (!result.io->is_incoming())
//|     {
    // SAFETY: result.io is a live peer io, as upstream requires
    if !unsafe { (*result.io.get()).is_incoming() } {
//|         info->set_connectable();
        info.borrow_mut().set_connectable(true);
//|     }
    }
//|
//|     // If we're connected via µTP, then we know the peer supports µTP...
//|     if (result.io->is_utp())
//|     {
    // SAFETY: result.io is a live peer io, as upstream requires
    if unsafe { (*result.io.get()).is_utp() } {
//|         info->set_utp_supported();
        info.borrow_mut().set_utp_supported(true);
//|     }
    }
//|
//|     if (info->is_banned())
//|     {
//|         tr_logAddTraceSwarm(swarm, fmt::format("banned peer {} tried to reconnect", info->display_name()));
    if info.borrow().is_banned() {
        tr_logAddTraceSwarm!(swarm, bformat!("banned peer {} tried to reconnect", shim::B(&info.borrow().display_name())));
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
//|         return false;
    if info.borrow().is_connected() {
        return false;
//|     }
    }
//|
//|     result.io->set_bandwidth(&swarm->tor->bandwidth());
    // SAFETY: result.io and swarm->tor are live, as upstream requires
    unsafe { (*result.io.get()).set_bandwidth(Some((*(*swarm).tor).bandwidth__2())); }
//|     create_bit_torrent_peer(*swarm->tor, result.io, std::move(info), result.peer_id.value_or(tr_peer_id_t{}));
    // SAFETY: swarm->tor is the live torrent of the swarm, as upstream requires
    create_bit_torrent_peer(unsafe { &*(*swarm).tor }, result.io.clone(), info, result.peer_id.unwrap_or_default());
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
// [deviation: peer_mgr.672] RW-15f item 2: a `&mut self` method of the manager (caller tr_session::addIncoming)
impl tr_peerMgr {
pub fn add_incoming(&mut self, mut socket: tr_peer_socket) {
//|     using namespace handshake_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = manager->unique_lock();
    let lock = self.unique_lock();
//|
//|     if (manager->blocklists_.contains(socket.address()))
//|     {
    // SAFETY: the blocklists are the session's and outlive the manager, as upstream requires (a raw read, no manager memory)
    if unsafe { (*self.blocklists_).contains(socket.address()) } {
//|         tr_logAddTrace(fmt::format("Banned IP address '{}' tried to connect to us", socket.display_name()));
        tr_logAddTrace!(bformat!("Banned IP address '{}' tried to connect to us", shim::B(&socket.display_name())));
//|         socket.close();
        socket.close();
//|     }
    }
//|     else if (manager->incoming_handshakes.count(socket.socket_address()) != 0U)
//|     {
    else if self.incoming_handshakes.contains_key(socket.socket_address()) {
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
        let session: *mut tr_session = self.session;
        // the on_done closure captures the manager root, never a pointer derived from `&mut self`
        let manager: std::ptr::NonNull<tr_peerMgr> = self.root_;
//|         manager->incoming_handshakes.try_emplace(
//|             socket_address,
//|             &manager->handshake_mediator_,
//|             tr_peerIo::new_incoming(session, &session->top_bandwidth_, std::move(socket)),
//|             session->encryptionMode(),
//|             [manager](tr_handshake::Result const& result) { return on_handshake_done(manager, result); });
        // SAFETY: the session is live and outlives the manager, as upstream requires; the mediator is its own allocation
        // (MediatorBox), and on_done runs later from an event-loop frame, where no reference to the manager is live
        unsafe {
            if !self.incoming_handshakes.contains_key(&socket_address) {
                self.incoming_handshakes.insert(
                    socket_address,
                    tr_handshake::new(
                        self.handshake_mediator_.as_mediator_ptr(),
                        tr_peerIo::new_incoming(session, Some(&(*session).top_bandwidth_), socket),
                        (*session).encryptionMode(),
                        Box::new(move |result: &tr_handshake__Result| -> bool {
                            handshake_helpers::on_handshake_done(manager.as_ptr(), result)
                        }),
                    ),
                );
            }
        }
//|     }
    }
//| }
} }
//|
//| size_t tr_peerMgrAddPex(tr_torrent* tor, tr_peer_from from, tr_pex const* pex, size_t n_pex)
//| {
// [deviation: peer_mgr.673] RW-15f item 4: the torrent by `&tr_torrent` (safe fn); RW-19b item 25: the lock is the torrent's session lock read from `tor` (the same session mutex as the manager's), and the session is passed to ensure_info_exists
pub fn tr_peerMgrAddPex(tor: &tr_torrent, from: tr_peer_from, pex: &[tr_pex]) -> usize {
// BUG-55b: the pointer and count are one slice now (an empty slice has a dangling non-null pointer and adds nothing).
//|     size_t n_used = 0;
    let mut n_used: usize = 0;
//|     tr_swarm* s = tor->swarm;
    // RW-15f review L2: an always-on guard (the TR_ASSERT is compiled out in release); valid input behaves the same
    let swarm = std::ptr::NonNull::new(tor.swarm_ptr()).expect("the torrent has a swarm");
    // SAFETY: tor is a live torrent that has a live swarm (added to the peer manager, not doomed; checked above), as
    // upstream requires; the pointer is a copy of the SwarmBox root and no other reference to the swarm is live here
    let s: &mut tr_swarm = unsafe { &mut *swarm.as_ptr() };
    let manager: *mut tr_peerMgr = s.manager;
//|     auto const lock = s->manager->unique_lock();
    // RW-19b item 25: the lock is read from the `tor` argument (the same session mutex), not through `s.tor`
    let lock = tor.session_lock();
//|
//|     for (tr_pex const* const end = pex + n_pex; pex != end; ++pex)
//|     {
    for pex in pex {
//|         if (tr_isPex(pex) && /* safeguard against corrupt data */
//|             !s->manager->blocklists_.contains(pex->socket_address.address()) && pex->is_valid_for_peers(from) &&
//|             from != TR_PEER_FROM_INCOMING)
//|         {
        // SAFETY: the manager's blocklists_ is the live blocklists of the session, as upstream requires
        if tr_isPex(Some(pex)) && !unsafe { &*(*manager).blocklists_ }.contains(pex.socket_address.address()) && pex.is_valid_for_peers(from) && from != TR_PEER_FROM_INCOMING {
//|             s->ensure_info_exists(pex->socket_address, pex->flags, from);
            s.ensure_info_exists(tor.session, &pex.socket_address, pex.flags, from);
//|             ++n_used;
            n_used = n_used.wrapping_add(1);
//|         }
        }
//|     }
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
        for i in 0..n_var {
            {
//|         auto* const map = var[i].get_if<tr_variant::Map>();
                let map = var[i].get_if__2::<tr_variant__Map>();
//|         if (map == nullptr)
//|         {
                if map.is_none() {
//|             continue;
                    continue;
//|         }
                }
//|
//|         auto sockaddr = map->value_if<std::string_view>(TR_KEY_socket_address);
                let sockaddr = map.unwrap().value_if::<&[u8]>(TR_KEY_socket_address);
//|         if (!sockaddr)
//|         {
                if sockaddr.is_none() {
//|             continue;
                    continue;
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
                        continue;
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
let s: *const tr_swarm = (*tor).swarm_ptr();
//|
//|     // build a list of peer info objects
//|
//|     auto infos = std::vector<tr_peer_info const*>{};
let mut infos: Vec<PeerInfoPtr> = Vec::new();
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
infos.push((*peer.get_unsized()).base_peer_msgs().peer_info.clone());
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
//|             if (socket_address.address().type == address_type && is_peer_interesting(tor, *peer_info))
//|             {
//|                 infos.emplace_back(peer_info.get());
TR_ASSERT!(socket_address.operator_eq(peer_info.borrow().listen_socket_address()));
if socket_address.address().r#type.0 == address_type && get_peers_helpers::is_peer_interesting(&*tor, &peer_info.borrow()) {
infos.push(peer_info.clone());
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
partial_sort_by(&mut infos, n, |a, b| CompareAtomsByUsefulness__Type::compare(&a.borrow(), &b.borrow()).cmp(&0));
//|     infos.resize(n);
infos.truncate(n);
//|
//|     for (auto const* const info : infos)
//|     {
//|         auto const& socket_address = info->listen_socket_address();
for info in infos.iter() {
let info = info.borrow();
let socket_address = info.listen_socket_address();
//|         [[maybe_unused]] auto const& addr = socket_address.address();
let addr = socket_address.address();
//|
//|         TR_ASSERT(addr.is_valid());
TR_ASSERT!(addr.is_valid__2());
//|         TR_ASSERT(addr.type == address_type);
TR_ASSERT!(addr.r#type.0 == address_type);
//|         pex.emplace_back(socket_address, info->pex_flags());
pex.push(tr_pex::new__2(socket_address.clone(), info.pex_flags()));
//|     }
}
//|
//|     std::sort(std::begin(pex), std::end(pex));
pex.sort_unstable();
//|     return pex;
return pex;
//| }
}
}
//|
//| void tr_swarm::on_torrent_started()
//| {
impl tr_swarm {
/// Runs `f` on the wishlist and a copy of its mediator when the swarm has a wishlist (running, not done).
fn wishlist_notify(&mut self, f: impl FnOnce(&mut Wishlist, &tr_swarm__WishlistMediator)) {
    // RW-15a: the mediator borrows the swarm's peers and webseeds and the torrent, disjoint from the wishlist
    // [deviation: peer_mgr.667] RW-19b S8c (D1): built only when there is a wishlist, so no torrent byte is read without
    // one (the bootstrapping drains run under the caller's `&mut tr_torrent`); the mediator has no side effect
    if let Some(w) = self.wishlist.as_mut() {
        let med = tr_swarm__WishlistMediator { tor_: tr_swarm::tor_of(&self.tor), peers_: &self.peers, webseeds_: &self.webseeds };
        f(w, &med);
    }
}
}
impl tr_swarm {
pub fn on_torrent_started(&mut self) {
//|     auto const lock = unique_lock();
// [deviation: peer_mgr.601]
let lock = self.session_lock();
//|     is_running = true;
self.is_running = true;
//|     manager->rechokeSoon();
// SAFETY: manager is the peer manager that owns this swarm, and it outlives the swarm, as upstream requires
unsafe { (*self.manager).rechokeSoon() };
//|     wishlist = std::make_unique<Wishlist>(wishlist_mediator);
// RW-15a: view from disjoint field borrows, not a borrow of the whole swarm
let med = tr_swarm__WishlistMediator { tor_: tr_swarm::tor_of(&self.tor), peers_: &self.peers, webseeds_: &self.webseeds };
self.wishlist = Some(Box::new(Wishlist::new(&med)));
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
// RW-15f item 3: one statement each, so no manager reference is live while tr_swarm::new runs (webseed creation reads
// the manager's swarm table through tr_peer::new -> swarm_ptr): the assert's `&tr_peerMgr` ends with its statement,
// the swarm is built with only the raw root live, and the `&mut tr_peerMgr` exists only inside add_swarm
let id = (*tor).id();
//|     TR_ASSERT(tor->swarm == nullptr);
TR_ASSERT!((*manager).swarm_of(id).is_null());
//|
//|     tor->swarm = new tr_swarm{ manager, tor };
let sw = tr_swarm::new(manager, tor);
(*manager).add_swarm(id, sw);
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
let peers = &(*(*tor).swarm_ptr()).peers;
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
{ for i in 0..n_tabs {
//|         auto const piece = static_cast<tr_piece_index_t>(i * interval);
let piece = (i as f32 * interval) as tr_piece_index_t;
//|         tab[i] = tr_peerMgrPieceAvailability(tor, piece);
tab[i as usize] = tr_peerMgrPieceAvailability(&*tor, piece);
//|     }
} }
//| }
}
}
//|
//| tr_swarm_stats tr_swarmGetStats(tr_swarm const* const swarm)
//| {
// [deviation: peer_mgr.674] RW-15f item 8: the swarm by `&tr_swarm` (safe fn); the stats are a RefCell, written through the shared reference
pub fn tr_swarmGetStats(swarm: &tr_swarm) -> tr_swarm_stats {
let swarm: *const tr_swarm = swarm;
// SAFETY: swarm comes from a live reference; its peers are live peer message objects of the swarm, as upstream requires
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
stats.borrow_mut().active_peer_count[TR_UP as usize] = count_active_peers(TR_UP);
//|     stats.active_peer_count[TR_DOWN] = count_active_peers(TR_DOWN);
stats.borrow_mut().active_peer_count[TR_DOWN as usize] = count_active_peers(TR_DOWN);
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
let swarm: *const tr_swarm = (*tor).swarm_ptr();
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
{ let n = (*tor).piece_count(); for i in 0..n {
//|         if (tor->piece_is_wanted(i) && available.test(i))
//|         {
if (*tor).piece_is_wanted(i) && available.test(i as usize) {
//|             desired_available += tor->count_missing_bytes_in_piece(i);
desired_available = desired_available.wrapping_add((*tor).count_missing_bytes_in_piece(i) as u64);
//|         }
}
//|     }
} }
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
TR_ASSERT!(!(*tor).swarm_ptr().is_null());
//|     size_t const n = std::size(tor->swarm->webseeds);
let swarm_p = (*tor).swarm_ptr();
let n = (*swarm_p).webseeds.len();
//|     TR_ASSERT(i < n);
TR_ASSERT!(i < n);
//|
//|     return i >= n ? tr_webseed_view{} : tor->swarm->webseeds[i]->get_view();
// [deviation: peer_mgr.503]
return if i >= n { tr_webseed_view::default() } else { (&(*swarm_p).webseeds)[i].as_ref().unwrap().get_view() };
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
stats.from = (*peer).base_peer_msgs().peer_info.borrow().from_first().0;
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
let mut n_flags: usize = 0;
// RS-02: `*pch++ = c`
fn push_flag(flag_str: &mut [u8], n_flags: &mut usize, c: u8) {
    flag_str[*n_flags] = c;
    *n_flags += 1;
}
//|
//|     if (stats.isUTP)
//|     {
if stats.isUTP {
//|         *pch++ = 'T';
push_flag(&mut stats.flagStr, &mut n_flags, b'T');
//|     }
}
//|
//|     if (peer->swarm->optimistic == peer)
//|     {
// [deviation: peer_mgr.501]
if std::ptr::addr_eq((*(*peer).base_peer_msgs().base.swarm).optimistic, peer) {
//|         *pch++ = 'O';
push_flag(&mut stats.flagStr, &mut n_flags, b'O');
//|     }
}
//|
//|     if (stats.isDownloadingFrom)
//|     {
if stats.isDownloadingFrom {
//|         *pch++ = 'D';
push_flag(&mut stats.flagStr, &mut n_flags, b'D');
//|     }
//|     else if (stats.clientIsInterested)
//|     {
} else if stats.clientIsInterested {
//|         *pch++ = 'd';
push_flag(&mut stats.flagStr, &mut n_flags, b'd');
//|     }
}
//|
//|     if (stats.isUploadingTo)
//|     {
if stats.isUploadingTo {
//|         *pch++ = 'U';
push_flag(&mut stats.flagStr, &mut n_flags, b'U');
//|     }
//|     else if (stats.peerIsInterested)
//|     {
} else if stats.peerIsInterested {
//|         *pch++ = 'u';
push_flag(&mut stats.flagStr, &mut n_flags, b'u');
//|     }
}
//|
//|     if (!stats.clientIsChoked && !stats.clientIsInterested)
//|     {
if !stats.clientIsChoked && !stats.clientIsInterested {
//|         *pch++ = 'K';
push_flag(&mut stats.flagStr, &mut n_flags, b'K');
//|     }
}
//|
//|     if (!stats.peerIsChoked && !stats.peerIsInterested)
//|     {
if !stats.peerIsChoked && !stats.peerIsInterested {
//|         *pch++ = '?';
push_flag(&mut stats.flagStr, &mut n_flags, b'?');
//|     }
}
//|
//|     if (stats.isEncrypted)
//|     {
if stats.isEncrypted {
//|         *pch++ = 'E';
push_flag(&mut stats.flagStr, &mut n_flags, b'E');
//|     }
}
//|
//|     if (stats.from == TR_PEER_FROM_DHT)
//|     {
if stats.from == TR_PEER_FROM_DHT.0 {
//|         *pch++ = 'H';
push_flag(&mut stats.flagStr, &mut n_flags, b'H');
//|     }
//|     else if (stats.from == TR_PEER_FROM_PEX)
//|     {
} else if stats.from == TR_PEER_FROM_PEX.0 {
//|         *pch++ = 'X';
push_flag(&mut stats.flagStr, &mut n_flags, b'X');
//|     }
}
//|
//|     if (stats.isIncoming)
//|     {
if stats.isIncoming {
//|         *pch++ = 'I';
push_flag(&mut stats.flagStr, &mut n_flags, b'I');
//|     }
}
//|
//|     *pch = '\0';
stats.flagStr[n_flags] = 0;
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
TR_ASSERT!(!(*(*tor).swarm_ptr()).manager.is_null());
//|
//|     auto const peers = tor->swarm->peers;
// [deviation: peer_mgr.662] the lock is taken before the peer snapshot (BUG-02); the //| lines below keep upstream order
let lock = tr_torrent::unique_lock(tor);
let peers = (*(*tor).swarm_ptr()).peers.clone();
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
ret.extend(peers.iter().map(|peer| peer_stat_helpers::get_peer_stats(peer.get_unsized(), now, now_msec)));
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
{ for i in 0..(*tor).piece_count() {
//|         if (piece_is_interesting[i] && peer->has_piece(i))
//|         {
if piece_is_interesting[i as usize] && (*(peer as *const dyn tr_peer__virtual)).has_piece(i) {
//|             return true;
return true;
//|         }
}
//|     }
} }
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
// RW-15e: a safe fn; the swarm comes by `&mut` from the rechoke P phase (rechoke_pulse builds it from the SwarmBox root,
// with no peer-manager reference live), so the session thread and a live swarm are given by the caller.
pub fn updateInterest(swarm: &mut tr_swarm) {
//|     // sometimes this function isn't necessary
//|     auto const* const tor = swarm->tor;
// SAFETY: swarm.tor is the live torrent of this swarm (the swarm leaves the lookup in on_torrent_doomed, before its
// torrent is freed), as upstream. This shared borrow stays live across set_interested below, which only reads the torrent
// (`tor_ref()` in protocol_send_message, peer_msgs.rs:2528; calculate_active, :1559-1576; logtrace).
let tor: &tr_torrent = unsafe { &*swarm.tor };
//|     if (tor->is_done() || !tor->client_can_download())
//|     {
if tor.is_done() || !tor.client_can_download() {
//|         return;
return;
//|     }
}
//|
//|     if (auto const& peers = swarm->peers; !std::empty(peers))
//|     {
{ let peers = &swarm.peers; if !peers.is_empty() {
//|         auto const n = tor->piece_count();
let n = tor.piece_count();
//|
//|         // build a bitfield of interesting pieces...
//|         auto piece_is_interesting = std::vector<bool>(n);
let mut piece_is_interesting: Vec<bool> = vec![false; n as usize];
//|         for (tr_piece_index_t i = 0U; i < n; ++i)
//|         {
{ for i in 0..n {
//|             piece_is_interesting[i] = tor->piece_is_wanted(i) && !tor->has_piece(i);
piece_is_interesting[i as usize] = tor.piece_is_wanted(i) && !tor.has_piece(i);
//|         }
} }
//|
//|         for (auto const& peer : peers)
//|         {
for peer in peers.iter() {
//|             peer->set_interested(isPeerInteresting(tor, piece_is_interesting, peer.get()));
// SAFETY: the peer is a live peer of this swarm (a stored pointer to its own allocation) and tor is live, as upstream
unsafe { (*peer.get_unsized()).set_interested(isPeerInteresting(tor, &piece_is_interesting, peer.get_unsized())) };
//|         }
}
//|     }
} }
//| }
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
if val.is_ne() {
//|             return -val;
            return val.reverse() as i32;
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
        return tr_compare_3way(&self.salt_, &that.salt_) as i32;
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
#[derive(Clone, Copy)]
pub struct ChokeData {
    // INVARIANT: transient: a peer of the swarm being rechoked, valid only for the rechokeUploads call that builds this value.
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
// RW-15e: a safe fn; the swarm comes by `&mut` from the rechoke P phase (rechoke_pulse builds it from the SwarmBox root,
// with no peer-manager reference live). Nothing called below reaches this swarm's memory by another path (set_choke
// buffers its sends and defers the flush; no peer event, signal or torrent callback runs).
pub fn rechokeUploads(s: &mut tr_swarm, now: u64) {
//|     auto const lock = s->unique_lock();
    // [deviation: peer_mgr.601]
    let lock = s.session_lock();
//|
//|     auto& peers = s->peers;
// [no-equivalent: reference alias; the Rust code below names s.peers directly]
//|     auto const peer_count = std::size(peers);
    let peer_count = s.peers.len();
//|     auto choked = std::vector<ChokeData>{};
    let mut choked: Vec<ChokeData> = Vec::new();
//|     choked.reserve(peer_count);
    choked.reserve(peer_count);
    // SAFETY: s.tor is the live torrent of this swarm (the swarm leaves the lookup in on_torrent_doomed, before its
    // torrent is freed), as upstream. This shared borrow stays live across set_choke below, which only reads the torrent
    // (`tor_ref()` in protocol_send_message, peer_msgs.rs:2528; calculate_active, :1559-1576; logtrace).
    let tor: &tr_torrent = unsafe { &*s.tor };
//|     auto const* const session = s->manager->session;
    // [deviation: peer_mgr.675] RW-15f item 10: the session is read from the swarm's torrent (the same session as the
    // manager's), so the rechoke pass reads no manager memory
    let session: *mut tr_session = tor.session;
//|     bool const choke_all = !s->tor->client_can_upload();
    let choke_all = !tor.client_can_upload();
//|     bool const is_maxed_out = s->tor->bandwidth().is_maxed_out(TR_UP, now);
    // the const overload of bandwidth() (same member; is_maxed_out is a const read)
    let is_maxed_out = tor.bandwidth__2().is_maxed_out(TR_UP, now);
//|
//|     /* an optimistic unchoke peer's "optimistic"
//|      * state lasts for N calls to rechokeUploads(). */
    // an optimistic unchoke peer's "optimistic" state lasts for N calls to rechokeUploads().
//|     if (s->optimistic_unchoke_time_scaler > 0)
//|     {
    if s.optimistic_unchoke_time_scaler > 0 {
//|         --s->optimistic_unchoke_time_scaler;
        s.optimistic_unchoke_time_scaler = s.optimistic_unchoke_time_scaler.wrapping_sub(1);
//|     }
    }
//|     else
//|     {
    else {
//|         s->optimistic = nullptr;
        // [deviation: peer_mgr.500]
        s.optimistic = null_peer_msgs();
//|     }
    }
//|
//|     /* sort the peers by preference and rate */
//|     auto salter = tr_salt_shaker{};
    let mut salter = tr_salt_shaker::<u8, 1024>::default();
//|     for (auto const& peer : peers)
//|     {
    for peer in s.peers.iter() {
    // SAFETY: the peer is a live peer of this swarm for the pulse (a stored pointer to its own allocation) and tor is live,
    // as upstream; one block for the loop body (RW-15e)
    unsafe {
//|         if (peer->peer_info->is_upload_only())
//|         {
        if (*peer.get_unsized()).base_peer_msgs_mut().peer_info.borrow().is_upload_only() {
//|             /* choke seeds and partial seeds */
//|             peer->set_choke(true);
            (*peer.get_unsized()).set_choke(true);
//|         }
        }
//|         else if (choke_all)
//|         {
        else if choke_all {
//|             /* choke everyone if we're not uploading */
//|             peer->set_choke(true);
            (*peer.get_unsized()).set_choke(true);
//|         }
        }
//|         else if (peer.get() != s->optimistic)
//|         {
        // [deviation: peer_mgr.501]
        else if !std::ptr::addr_eq(peer.get_unsized(), s.optimistic) {
//|             choked.emplace_back(
//|                 peer.get(),
//|                 get_rate(s->tor, peer.get(), now),
//|                 salter(),
//|                 peer->peer_is_interested(),
//|                 peer->peer_is_choked(),
//|                 true);
            choked.push(ChokeData::new(
                peer.get_unsized(),
                get_rate(tor, &*(peer.get_unsized() as *const dyn tr_peer__virtual), now),
                salter.operator_call(),
                (*peer.get_unsized()).base_peer_msgs().peer_is_interested(),
                (*peer.get_unsized()).base_peer_msgs().peer_is_choked(),
                true,
            ));
//|         }
        }
    }
//|     }
    }
//|
//|     std::sort(std::begin(choked), std::end(choked));
    choked.sort_unstable_by(|a, b| a.compare(b).cmp(&0));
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
    if s.optimistic.is_null() && !is_maxed_out && checked_choke_count < choked.len() {
//|         auto rand_pool = std::vector<ChokeData*>{};
        let mut rand_pool: Vec<usize> = Vec::new();
//|
//|         for (auto i = checked_choke_count, n = std::size(choked); i < n; ++i)
//|         {
{ let n = choked.len(); for i in checked_choke_count..n {
//|             if (choked[i].is_interested_)
//|             {
            if choked[i].is_interested_ {
//|                 rand_pool.push_back(&choked[i]);
                rand_pool.push(i);
//|             }
            }
//|         }
        } }
//|
//|         if (auto const n = std::size(rand_pool); n != 0)
//|         {
{ let n = rand_pool.len(); if n != 0 {
//|             auto* c = rand_pool[tr_rand_int(n)];
            // rand_pool holds indices into `choked`, which is not resized after it was built
            let c: usize = rand_pool[tr_rand_int(n)];
//|             c->is_choked_ = false;
            choked[c].is_choked_ = false;
//|             s->optimistic = c->msgs_;
//|             s->optimistic_unchoke_time_scaler = OptimisticUnchokeMultiplier;
            s.optimistic = choked[c].msgs_;
            s.optimistic_unchoke_time_scaler = OptimisticUnchokeMultiplier;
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
        // SAFETY: the caller of this `unsafe fn` guarantees `this` is a live manager reached only through this raw pointer, per the fn's safety contract
        let lock = unsafe { (*this).unique_lock() };
//|     auto const now = tr_time_msec();
        let now = tr_time_msec();
//|
//|     for (auto* const tor : torrents_)
//|     {
        // RW-15e: an owned id snapshot in list order, taken where upstream's range-for begins; each torrent is
        // re-resolved by id after a possible callback (null once removed; ids are never reused). Same order as upstream
        // in every execution where upstream is defined; when a callback removes a torrent, upstream reads it after free
        // and walks an invalidated vector (torrents.cc:86-87), the port skips it (BUG-86, proposed).
        // SAFETY: torrents_ is the live torrent table of the session and every listed torrent is live, as upstream
        // requires; the table borrow of `iter` ends with this statement, so none is live across the callbacks below
        // [deviation: peer_mgr.668]
        let ids: Vec<tr_torrent_id_t> = unsafe { (*(*this).torrents_).iter().map(|&t| (*t).id()).collect() };
        for id in ids {
            // SAFETY: torrents_ is the live torrent table of the session; `get` borrows it for the call only
            let tor: *mut tr_torrent = unsafe { (*(*this).torrents_).get(id) };
            if tor.is_null() {
                continue;
            }
//|         if (tor->is_running())
//|         {
            // SAFETY: tor is a live torrent of the session's list (just resolved by id), as upstream.
            if unsafe { (*tor).is_running() } {
//|             // possibly stop torrents that have seeded enough
                // possibly stop torrents that have seeded enough
//|             tor->stop_if_seed_limit_reached();
                // [deviation: torrent.557] raw-receiver form, no `&mut tr_torrent` across the session callbacks.
                // R step: no peer-manager, swarm or torrent-table reference is live; the ratio/idle-limit callback may stop
                // or remove the torrent (the torrent's own receiver re-borrows it after the callback: torrent.rs:3916,
                // BUG-86, proposed).
                // SAFETY: tor is a live torrent of the session's list (just resolved by id), as upstream.
                unsafe { tr_torrent::stop_if_seed_limit_reached(tor) };
//|         }
            }
            // RW-15e: the callback above may have removed the torrent; re-resolve it by id.
            // SAFETY: torrents_ is the live torrent table of the session; `get` borrows it for the call only
            let tor: *mut tr_torrent = unsafe { (*(*this).torrents_).get(id) };
            if tor.is_null() {
                continue;
            }
//|
//|         if (tor->is_running())
//|         {
            // SAFETY: tor is a live torrent of the session's list (just re-resolved by id), as upstream.
            if unsafe { (*tor).is_running() } {
//|             if (auto* const swarm = tor->swarm; swarm->stats.peer_count > 0)
//|             {
                // SAFETY: tor is a live torrent of the session's list, as upstream.
{ let swarm: *mut tr_swarm = unsafe { (*tor).swarm_ptr() };
                // SAFETY: swarm is non-null: a running torrent's swarm leaves the lookup only in on_torrent_doomed, which
                // runs after the stop (upstream dereferences tor->swarm under the same precondition); the stats cell is
                // only borrowed for this condition, as upstream.
                if unsafe { (*swarm).stats.borrow().peer_count } > 0 {
                    // P phase: one `&mut tr_swarm` made from the SwarmBox root (swarm_ptr copies `swarms_[id].0`), with no
                    // peer-manager or torrent-table reference live; rechokeUploads and updateInterest call nothing that
                    // reaches this swarm by another path. `s` ends with this block, before the next id.
                    // SAFETY: swarm is the live swarm of tor, as upstream requires; it is non-null because a running
                    // torrent's swarm is detached only in on_torrent_doomed (:2842), which runs after the stop
                    let s: &mut tr_swarm = unsafe { &mut *swarm };
//|                 rechokeUploads(swarm, now);
                    rechoke_uploads_helpers::rechokeUploads(s, now);
//|                 updateInterest(swarm);
                    update_interest_helpers::updateInterest(s);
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
        let info = peer.base_peer_msgs().peer_info.borrow();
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
{ let val = a.base_peer_msgs().peer_info.borrow().compare_by_piece_data_time(&b.base_peer_msgs().peer_info.borrow());
                if val != 0 {
//|             return -val;
                    return -val;
//|         }
                } }
//|
//|         return tr_compare_3way(a->swarm->tor->is_done(), b->swarm->tor->is_done());
                let a_done = (*(*a.base_peer_msgs().base.swarm).tor).is_done();
                let b_done = (*(*b.base_peer_msgs().base.swarm).tor).is_done();
                return tr_compare_3way(&a_done, &b_done) as i32;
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
    // [deviation: peer_mgr.676] RW-15f item 7: the swarm by `&mut` (decide with a shared borrow that ends, then close);
    // a bad peer is closed through `s` itself, which is its swarm (asserted), not through the peer's back-pointer
    pub fn close_bad_peers(s: &mut tr_swarm, now_sec: i64, bad_peers_buf: &mut bad_peers_t) {
//|     for (auto const& peer : get_peers_to_close(s, now_sec, bad_peers_buf))
//|     {
        for peer in get_peers_to_close(s, now_sec, bad_peers_buf).iter() {
//|         tr_logAddTraceSwarm(peer->swarm, fmt::format("removing bad peer {}", peer->display_name()));
            // SAFETY: peer is a live peer message object of s (held by bad_peers_buf), as upstream requires; this shared
            // borrow (its own allocation, not swarm memory) is last used before remove_peer below
            let p: &dyn tr_peerMsgs__virtual = unsafe { &*peer.get_unsized() };
            TR_ASSERT!(std::ptr::eq(p.base_peer_msgs().base.swarm, &*s));
            tr_logAddTraceSwarm!(&*s, bformat!("removing bad peer {}", shim::B(&p.display_name())));
//|         close_peer(peer);
            // close_peer(peer), with its swarm reached through `s`
            TR_ASSERT!(peer.is_some());
            s.remove_peer(peer);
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
        // ComparePeerByLeastActive(a, b) is ComparePeerByMostActive(b, a)
        partial_sort_by(&mut sorted, n.wrapping_sub(max), |a, b| ComparePeerByMostActive::compare(b, a).cmp(&0));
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
    // [deviation: peer_mgr.677] RW-15f item 7: the swarms are looked up by `swarm_of` (the caller's own swarm table), not
    // through each torrent's session hop (swarm_ptr)
    pub fn enforceSessionPeerLimit(global_peer_limit: usize, torrents: &tr_torrents, swarm_of: impl Fn(tr_torrent_id_t) -> *mut tr_swarm) {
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
            peers.extend(unsafe { (*swarm_of((*tor).id())).peers.iter().cloned() });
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
            partial_sort_by(&mut peers, global_peer_limit, |a, b| ComparePeerByMostActive::compare(a, b).cmp(&0));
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
        // SAFETY: the caller of this `unsafe fn` guarantees `this` is a live manager reached only through this raw pointer, per the fn's safety contract
        let lock = unsafe { (*this).unique_lock() };
//|     auto const now_sec = tr_time();
        let now_sec = tr_time();
        // RW-15f item 7: the close/cull part runs as `close_and_cull(&mut self)`, which ends before
        // make_new_peer_connections; its body (upstream lines in order) is the impl right below
        // SAFETY: the caller of this `unsafe fn` guarantees `this` is a live manager reached only through this raw pointer, per the fn's safety contract
        unsafe { (*this).close_and_cull(now_sec) };
        // [deviation: peer_mgr.678] RW-15f item 7: reconnect_pulse's close/cull part as a `&mut self` method
        impl tr_peerMgr {
            fn close_and_cull(&mut self, now_sec: i64) {
//|
//|     // remove crappy peers
        // remove crappy peers
//|     auto bad_peers_buf = bad_peers_t{};
        let mut bad_peers_buf: disconnect_helpers::bad_peers_t = Vec::new();
//|     for (auto* const tor : torrents_)
//|     {
        // SAFETY: torrents_ is the session's live torrent list (session memory, not the manager's), as upstream.
        for tor in unsafe { (*self.torrents_).iter().copied() } {
            // one per-torrent step: decide and close inside it, so the per-torrent interleave of upstream is kept
            // SAFETY: tor is a live torrent of the list and its swarm (a copy of the SwarmBox root, looked up in this
            // manager's own table) is live for this pulse, as upstream; the swarm is its own allocation, and no other
            // reference to it is live during this step
            unsafe {
//|         auto* const swarm = tor->swarm;
            let swarm: *mut tr_swarm = self.swarm_of((*tor).id());
//|
//|         if (!swarm->is_running)
//|         {
            if !(*swarm).is_running {
//|             swarm->remove_all_peers();
                (*swarm).remove_all_peers();
//|         }
            }
//|         else
//|         {
            else {
//|             close_bad_peers(swarm, now_sec, bad_peers_buf);
                disconnect_helpers::close_bad_peers(&mut *swarm, now_sec, &mut bad_peers_buf);
//|         }
            }
            }
//|     }
        }
//|
//|     // if we're over the per-torrent peer limits, cull some peers
//|     for (auto* const tor : torrents_)
//|     {
        // SAFETY: torrents_ is the session's live torrent list (session memory, not the manager's), as upstream.
        for tor in unsafe { (*self.torrents_).iter().copied() } {
            // SAFETY: tor is a live torrent of the list and its swarm (looked up in this manager's own table) is live
            // for this pulse, as upstream; no reference to the swarm is live while enforceSwarmPeerLimit runs
            unsafe {
//|         if (tor->is_running())
//|         {
            if (*tor).is_running() {
//|             enforceSwarmPeerLimit(tor->swarm, tor->peer_limit());
                disconnect_helpers::enforceSwarmPeerLimit(self.swarm_of((*tor).id()), (*tor).peer_limit() as usize);
//|         }
            }
            }
//|     }
        }
//|
//|     // if we're over the per-session peer limits, cull some peers
//|     enforceSessionPeerLimit(session->peerLimit(), torrents_);
        // SAFETY: the session and its torrent list outlive the manager, as upstream.
        unsafe { disconnect_helpers::enforceSessionPeerLimit((*self.session).peerLimit() as usize, &*self.torrents_, |id| self.swarm_of(id)) };
            }
        }
//|
//|     // try to make new peer connections
//|     make_new_peer_connections();
        // SAFETY: the caller of this `unsafe fn` guarantees `this` is a live manager reached only through this raw pointer, per the fn's safety contract
        unsafe { (*this).make_new_peer_connections() };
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
//|         return compare(*a, *b) < 0;
    pub fn operator_call(&self, a: &PeerInfoPtr, b: &PeerInfoPtr) -> bool {
return self.compare(&a.borrow(), &b.borrow()) < 0;
//|     }
} }
//|     // NOLINTEND(readability-redundant-casting)
//|
//|     time_t const now_ = tr_time();
// [no-equivalent: field; see struct ComparePeerInfo below]
// [gap: default member initialiser]
//| };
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
    // RW-15d: `&mut self` + `Ctx` (was a raw receiver): the pulse reads each torrent and edits only its swarm's pool and stats;
    // nothing in it calls out (no torrent callback, peer io, wishlist or timer), so the borrow cannot be re-entered.
    /// RW-15d: the peer-info timer's entry: the pulse with its `Ctx` (the session's torrent list).
    pub fn pulse_peer_info(&mut self) {
        // SAFETY: torrents_ is the session's live torrent list, a separate object from the manager (not covered by `&mut self`);
        // the pulse only reads it and adds or removes no torrent
        let torrents = unsafe { &*self.torrents_ };
        self.peer_info_pulse(&mut Ctx { torrents });
    }
    pub fn peer_info_pulse(&mut self, ctx: &mut Ctx<'_>) {
//|     using namespace peer_info_pulse_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
let lock = self.unique_lock();
//|     for (auto const* tor : torrents_)
//|     {
for tor in ctx.torrents.iter().copied() {
// SAFETY: tor is a live torrent of the session's list for the pulse, as upstream; only read here
let tor: &tr_torrent = unsafe { &*tor };
let Some(swarm) = self.swarm_mut(tor.id()) else { continue };
//|         auto& pool = tor->swarm->connectable_pool;
let pool = &mut swarm.connectable_pool;
//|         auto const max = get_max_peer_info_count(*tor);
let max = peer_info_pulse_helpers::get_max_peer_info_count(tor);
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
let mut infos: Vec<PeerInfoPtr> = Vec::new();
//|         infos.reserve(pool_size);
infos.reserve(pool_size);
//|         std::transform(
//|             std::begin(pool),
//|             std::end(pool),
//|             std::back_inserter(infos),
//|             [](auto const& keyval) { return keyval.second; });
infos.extend(pool.values().cloned());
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
let (in_use, rest): (Vec<PeerInfoPtr>, Vec<PeerInfoPtr>) = infos.into_iter().partition(|info| info.borrow().is_in_use());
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
partial_sort_by(&mut infos[test_begin..], iter_max - test_begin, |a, b| cmp.compare(&a.borrow(), &b.borrow()).cmp(&0));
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
let key: tr_socket_address = info.borrow().listen_socket_address().clone();
if !pool.contains_key(&key) { pool.insert(key, info); }
//|         }
}
//|
//|         tr_logAddTraceSwarm(
//|             tor->swarm,
//|             fmt::format("max peer info count is {}... pruned from {} to {}", max, pool_size, std::size(pool)));
// [deviation: peer_mgr.663] known_peer_from_count is recomputed from the pruned pool (BUG-02)
{
    let mut counts = [0u16; TR_PEER_FROM_N_TYPES.0 as usize];
    for info in pool.values() {
        let from = info.borrow().from_first().0 as usize;
        counts[from] = counts[from].saturating_add(1);
    }
    swarm.stats.borrow_mut().known_peer_from_count = counts;
}
tr_logAddTraceSwarm!(&*swarm, bformat!("max peer info count is {}... pruned from {} to {}", max, pool_size, pool.len()));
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
            // SAFETY: tor and its swarm are live, as upstream.
            peers.extend(unsafe { (*(*tor).swarm_ptr()).peers.iter().map(|p| p.get_unsized()) });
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
            // SAFETY: the peer is live in the swarm for this pulse, as upstream; RW-15b: `pulse` takes the raw object, so no
            // `&mut` of the peer is live while it reaches peer-mgr (the `&mut` of `as_msgs_impl` ends with that call).
            unsafe { tr_peerMsgsImpl::pulse((*peer).as_msgs_impl()) };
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
// SAFETY: the caller of this `unsafe fn` guarantees `this` is a live manager reached only through this raw pointer, per the fn's safety contract
let lock = unsafe { (*this).unique_lock() };
//|
//|     pumpAllPeers(this);
// SAFETY: `this` is the live manager per this fn's SAFETY note, as pumpAllPeers requires
unsafe { bandwidth_helpers::pumpAllPeers(this) };
//|
//|     // allocate bandwidth to the peers
//|     static auto constexpr Msec = std::chrono::duration_cast<std::chrono::milliseconds>(BandwidthTimerPeriod).count();
// duration_cast<milliseconds> of a milliseconds period is the identity, so the count is a const (UNS-01)
const BANDWIDTH_MSEC: i64 = tr_peerMgr::BandwidthTimerPeriod.count();
//|     session->top_bandwidth_.allocate(Msec);
        // SAFETY: the session outlives the manager.
        unsafe { (*(*this).session).top_bandwidth_.allocate(BANDWIDTH_MSEC as u64) };
//|
//|     // torrent upkeep
//|     for (auto* const tor : torrents_)
//|     {
        // RW-15e: an owned id snapshot in list order, taken after allocate where upstream's range-for begins; each torrent
        // is re-resolved by id before its idle work and again before its emit (an earlier torrent's callback, or its own
        // idle work, may have removed it; ids are never reused). Same order as upstream in every defined execution.
        // SAFETY: torrents_ is the manager's live torrent list and every listed torrent is live, as upstream; the table
        // borrow of `iter` ends with this statement, so none is live across the callbacks below
        // [deviation: peer_mgr.668]
        let ids: Vec<tr_torrent_id_t> = unsafe { (*(*this).torrents_).iter().map(|&t| (*t).id()).collect() };
        for id in ids {
            // SAFETY: torrents_ is the manager's live torrent list; `get` borrows it for the call only
            let tor: *mut tr_torrent = unsafe { (*(*this).torrents_).get(id) };
            if tor.is_null() {
                continue;
            }
//|         tor->do_idle_work();
            // R step: no peer-manager, swarm or torrent-table reference is live; the torrent's receiver is raw (RW-27 add),
            // so no `&mut tr_torrent` is live across this re-entry.
            // SAFETY: tor is a live torrent of the list (just resolved by id), as upstream.
            unsafe { tr_torrent::do_idle_work_queued(tor) };
            // RW-15e: the completeness callback inside the idle work may have removed the torrent; re-resolve it by id so
            // that emit_pending_signals never gets a freed pointer from this caller.
            // SAFETY: torrents_ is the manager's live torrent list; `get` borrows it for the call only
            let tor: *mut tr_torrent = unsafe { (*(*this).torrents_).get(id) };
            if tor.is_null() {
                continue;
            }
            // [deviation: torrent.590] BUG-11c: the call-scoped `&mut` is gone; the torrent's queued signals are emitted now (hunk outside the subscribers: named in the fixer note)
            tr_torrent::emit_pending_signals(tor);
//|     }
        }
//|
//|     reconnect_pulse();
        // SAFETY: `this` is the live manager per this fn's SAFETY note, as reconnect_pulse requires
        unsafe { Self::reconnect_pulse(this) };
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
// [deviation: peer_mgr.679] RW-15f item 2: the manager's swarm map is an argument, so a torrent's swarm is looked up
// there (tr_peerMgr::swarm_in) and not through the torrent's session hop (swarm_ptr)
pub fn get_peer_candidates(global_peer_limit: usize, torrents: &tr_torrents, swarms: &HashMap<tr_torrent_id_t, SwarmBox>, setme: &mut tr_peerMgr__OutboundCandidates) {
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
    fn new(score_in: u64, tor_in: *const tr_torrent, peer_info_in: PeerInfoPtr) -> Self {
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
#[derive(Clone)]
struct peer_candidate {
    score: u64,
    // INVARIANT: transient: a live torrent of the session, valid only for the get_peer_candidates call.
    tor: *const tr_torrent,
    peer_info: PeerInfoPtr,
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
        let swarm: *mut tr_swarm = tr_peerMgr::swarm_in(swarms, unsafe { (*tor).id() });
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
//|                 candidates.emplace_back(getPeerCandidateScore(tor, *peer_info, salter()), tor, peer_info.get());
            // SAFETY: tor is live for this call, as upstream.
            if is_peer_candidate(unsafe { &*tor }, &peer_info.borrow(), now) {
                // SAFETY: tor is live for this call, as upstream.
                candidates.push(peer_candidate::new(getPeerCandidateScore(unsafe { &*tor }, &peer_info.borrow(), salter.operator_call()), tor, peer_info.clone()));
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
    partial_sort_by(&mut candidates, n_keep, |a, b| a.score.cmp(&b.score));
//|     candidates.resize(n_keep);
    candidates.truncate(n_keep);
//|
//|     // put the best candidates at the end of the list
//|     for (auto it = std::crbegin(candidates), end = std::crend(candidates); it != end; ++it)
//|     {
    for c in candidates.iter().rev() {
//|         setme.emplace_back(it->tor->id(), it->peer_info->listen_socket_address());
        // SAFETY: the candidate's torrent and peer info are live, as upstream.
        setme.push((unsafe { (*c.tor).id() }, c.peer_info.borrow().listen_socket_address().clone()));
//|     }
    }
//| }
}
//|
//| void initiate_connection(tr_peerMgr* mgr, tr_swarm* s, tr_peer_info& peer_info)
//| {
// [deviation: peer_mgr.680] RW-15f item 2: the manager by shared reference (from make_new_peer_connections' `&mut self`);
// the on_done closure captures the manager root (`root_`), never a pointer derived from that reference
/// # Safety
/// `s` must point at the live swarm of `peer_info`'s torrent for the whole call, with no other reference to it live; the
/// caller holds the session thread, as upstream requires (BUG-55b, PM-B9).
// SAFETY: the caller upholds the `# Safety` contract above (BUG-55b, PM-B9)
pub unsafe fn initiate_connection(mgr: &tr_peerMgr, s: *mut tr_swarm, peer_info: &PeerInfoPtr) {
//|     using namespace handshake_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const now = tr_time();
let now = tr_time();
//|     auto* const session = mgr->session;
let session: *mut tr_session = mgr.session;
//|     auto const peer_supports_utp = peer_info.supports_utp().value_or(true);
let peer_supports_utp: bool = peer_info.borrow().supports_utp().unwrap_or(true);
// the address is copied so no borrow of the peer info spans the io creation or the handshake
let listen_socket_address: tr_socket_address = peer_info.borrow().listen_socket_address().clone();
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
// SAFETY: session and the torrent are live for this call, as upstream.
let peer_io = unsafe { tr_peerIo::new_outgoing(session, Some(&(*session).top_bandwidth_), &listen_socket_address, (*(*s).tor).info_hash(), (*(*s).tor).is_seed(), peer_supports_utp) };
//|
//|     if (!peer_io)
//|     {
if peer_io.is_null() {
//|         tr_logAddTraceSwarm(s, fmt::format("peerIo not created; marking peer {} as unreachable", peer_info.display_name()));
tr_logAddTraceSwarm!(s, bformat!("peerIo not created; marking peer {} as unreachable",
//|         peer_info.set_connectable(false);
//|         peer_info.on_fruitless_connection();
shim::B(&peer_info.borrow().display_name())));
peer_info.borrow_mut().set_connectable(false);
peer_info.borrow_mut().on_fruitless_connection();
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
// the mediator is its own allocation (MediatorBox), owned by the manager, which outlives the handshake, as upstream
let mediator: *mut dyn tr_handshake__Mediator = mgr.handshake_mediator_.as_mediator_ptr();
// SAFETY: the session outlives the manager, as upstream.
let encryption_mode = unsafe { (*session).encryptionMode() };
let mgr: *mut tr_peerMgr = mgr.root_.as_ptr();
// SAFETY: mgr is the live manager root and outlives the handshake, as on_handshake_done requires
start_handshake!(peer_info, mediator, peer_io, encryption_mode, Box::new(move |result: &tr_handshake__Result| -> bool { unsafe { handshake_helpers::on_handshake_done(mgr, result) } }));
//|     }
    }
//|
//|     peer_info.set_connection_attempt_time(now);
//| }
peer_info.borrow_mut().set_connection_attempt_time(now);
}
//| } // namespace connect_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_peerMgr::make_new_peer_connections()
//| {
impl tr_peerMgr {
    // [deviation: peer_mgr.681] RW-15f item 2: a `&mut self` method (caller reconnect_pulse); swarms are looked up in the
    // manager's own table (swarm_of), and the handshakes' on_done closures capture the manager root (initiate_connection)
    pub fn make_new_peer_connections(&mut self) {
//|     using namespace connect_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const lock = unique_lock();
        let lock = self.unique_lock();
//|
//|     // get the candidates if we need to
//|     auto& candidates = outbound_candidates_;
// [no-equivalent: reference alias; the Rust code below names self.outbound_candidates_ directly]
//|     if (std::empty(candidates))
//|     {
    if self.outbound_candidates_.is_empty() {
//|         get_peer_candidates(session->peerLimit(), torrents_, candidates);
        // SAFETY: the session and its torrent list are live for this call, as upstream; `&self.swarms_` and
        // `&mut self.outbound_candidates_` are disjoint field borrows
        unsafe { connect_helpers::get_peer_candidates((*self.session).peerLimit() as usize, &*self.torrents_, &self.swarms_, &mut self.outbound_candidates_) };
//|     }
    }
//|
//|     // initiate connections to the last N candidates
//|     auto const n_this_pass = std::min(std::size(candidates), MaxConnectionsPerPulse);
    let n_this_pass = std::cmp::min(self.outbound_candidates_.len(), Self::MaxConnectionsPerPulse);
//|     for (auto it = std::crbegin(candidates), end = std::crbegin(candidates) + n_this_pass; it != end; ++it)
//|     {
// [deviation: peer_mgr.404]
{ let picks: Vec<(tr_torrent_id_t, tr_socket_address)> = self.outbound_candidates_.iter().rev().take(n_this_pass).cloned().collect(); for (tor_id, sock_addr) in picks {
//|         auto const& [tor_id, sock_addr] = *it;
// [no-equivalent: structured binding; bound by the loop pattern above]
//|
//|         if (auto* const tor = torrents_.get(tor_id); tor != nullptr)
//|         {
            // SAFETY: torrents_ is the session's live torrent list, as upstream.
{ let tor: *mut tr_torrent = unsafe { (*self.torrents_).get(tor_id) }; if !tor.is_null() {
//|             if (auto const& peer_info = tor->swarm->get_existing_peer_info(sock_addr))
//|             {
                let swarm: *mut tr_swarm = self.swarm_of(tor_id);
                // SAFETY: the torrent's swarm (a copy of the SwarmBox root from this manager's table) is live for this lookup, as upstream.
//|                 initiate_connection(this, tor->swarm, *peer_info);
{ let peer_info = unsafe { (*swarm).get_existing_peer_info(&sock_addr) }; if let Some(peer_info) = peer_info {
                // SAFETY: the swarm is live while the connection is initiated, as upstream; peer_info is a pool entry held by this clone.
                unsafe { connect_helpers::initiate_connection(self, swarm, &peer_info) };
//|             }
} }
//|         }
} }
//|     }
} }
//|
//|     // remove the N candidates that we just consumed
//|     candidates.resize(std::size(candidates) - n_this_pass);
    self.outbound_candidates_.truncate(self.outbound_candidates_.len().wrapping_sub(n_this_pass));
//| }
} }
//|
//| void HandshakeMediator::set_utp_failed(tr_sha1_digest_t const& info_hash, tr_socket_address const& socket_address)
//| {
impl HandshakeMediator {
    pub fn set_utp_failed(&mut self, info_hash: &tr_sha1_digest_t, socket_address: &tr_socket_address) {
//|     if (auto* const tor = torrents_.get(info_hash); tor != nullptr)
//|     {
{ let tor: *mut tr_torrent = self.torrents().get__2(info_hash); if !tor.is_null() {
//|         if (auto const& peer_info = tor->swarm->get_existing_peer_info(socket_address))
//|         {
// SAFETY: the torrent and its swarm are live for this lookup, as upstream.
//|             peer_info->set_utp_supported(false);
{ let peer_info = unsafe { (*(*tor).swarm_ptr()).get_existing_peer_info(socket_address) }; if let Some(peer_info) = peer_info {
peer_info.borrow_mut().set_utp_supported(false);
//|         }
} }
//|     }
} }
//| }
} }

// Test seam (A98-S8a, BUG-93): the swarm's peers as raw pointers, as pumpAllPeers collects them (no strong reference).
#[cfg(test)]
impl tr_swarm {
    pub(crate) fn test_peer_ptrs(&self) -> Vec<*mut dyn tr_peerMsgs__virtual> {
        self.peers.iter().map(|p| p.get_unsized()).collect()
    }
    /// A98-S8c (G27d): replaces the swarm's torrent pointer, returning the old one; whether it has a wishlist.
    pub(crate) fn test_swap_tor(&mut self, tor: *mut tr_torrent) -> (*mut tr_torrent, bool) {
        (std::mem::replace(&mut self.tor, tor), self.wishlist.is_some())
    }
}
/// Test seam (A98-S8a, BUG-93): adds a peer to the torrent's swarm as a finished handshake does.
#[cfg(test)]
pub(crate) fn test_create_bit_torrent_peer(tor: &tr_torrent, io: shim::SharedPtr<tr_peerIo>, peer_info: PeerInfoPtr, peer_id: tr_peer_id_t) {
    handshake_helpers::create_bit_torrent_peer(tor, io, peer_info, peer_id);
}
