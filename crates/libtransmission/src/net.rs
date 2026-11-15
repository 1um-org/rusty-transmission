use crate::*;
//@ upstream: libtransmission/net.h
//| // This file Copyright © Transmission authors and contributors.
//| // This file is licensed under the MIT (SPDX: MIT) license,
//| // A copy of this license can be found in licenses/ .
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
//| #include <algorithm> // for std::copy_n
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint16_t, uint32_t, uint8_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::pair
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <arpa/inet.h>
use libc;
//| #include <cerrno>
// [no-equivalent: already imported]
//| #include <sys/socket.h>
// [no-equivalent: already imported]
//| #include <netinet/in.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| using tr_socket_t = SOCKET;
//| #define TR_BAD_SOCKET INVALID_SOCKET
//|
//| #undef EADDRINUSE
//| #define EADDRINUSE WSAEADDRINUSE
//| #undef ECONNREFUSED
//| #define ECONNREFUSED WSAECONNREFUSED
//| #undef ECONNRESET
//| #define ECONNRESET WSAECONNRESET
//| #undef EHOSTUNREACH
//| #define EHOSTUNREACH WSAEHOSTUNREACH
//| #undef EINPROGRESS
//| #define EINPROGRESS WSAEINPROGRESS
//| #undef ENOTCONN
//| #define ENOTCONN WSAENOTCONN
//| #undef EWOULDBLOCK
//| #define EWOULDBLOCK WSAEWOULDBLOCK
//| #undef EAFNOSUPPORT
//| #define EAFNOSUPPORT WSAEAFNOSUPPORT
//| #undef ENETUNREACH
//| #define ENETUNREACH WSAENETUNREACH
//|
//| #define sockerrno WSAGetLastError()
//| #define set_sockerrno(save)
//| #else
// [no-equivalent: preprocessor directive]
//| /** @brief Platform-specific socket descriptor type. */
//| using tr_socket_t = int;
pub type tr_socket_t = i32;
//| /** @brief Platform-specific invalid socket descriptor constant. */
//| #define TR_BAD_SOCKET (-1)
pub const TR_BAD_SOCKET: tr_socket_t = -1;
//|
//| #define sockerrno errno
#[macro_export]
macro_rules! sockerrno {
    () => { shim::errno() };
}
//| #define set_sockerrno(save) (sockerrno) = (save)
#[macro_export]
macro_rules! set_sockerrno {
    ($save:expr) => { shim::set_errno($save) };
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h" // tr_peer_from
use crate::transmission::*;
//|
//| [[nodiscard]] constexpr bool is_valid_socket(tr_socket_t s) noexcept
//| {
pub fn is_valid_socket(s: tr_socket_t) -> bool {
//|     return s != static_cast<tr_socket_t>(TR_BAD_SOCKET);
    return s != TR_BAD_SOCKET;
//| }
}
//|
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h" // for tr_compare_3way()
use crate::utils::*;
//|
//| /**
//|  * Literally just a port number.
//|  *
//|  * Exists so that you never have to wonder what byte order a port variable is in.
//|  */
//| class tr_port
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_port() noexcept = default;
impl tr_port {
    pub fn new() -> Self {
        Self { hport_: 0 }
    }
}
//|
//|     [[nodiscard]] constexpr static tr_port from_host(uint16_t hport) noexcept
//|     {
impl tr_port {
    pub fn from_host(hport: u16) -> tr_port {
//|         return tr_port{ hport };
        return tr_port::new__2(hport);
//|     }
} }
//|
//|     [[nodiscard]] static tr_port from_network(uint16_t nport) noexcept
//|     {
impl tr_port {
    pub fn from_network(nport: u16) -> tr_port {
//|         return tr_port{ ntohs(nport) };
        return tr_port::new__2(libc::ntohs(nport));
//|     }
} }
//|
//|     [[nodiscard]] constexpr uint16_t host() const noexcept
//|     {
impl tr_port {
    pub fn host(&self) -> u16 {
//|         return hport_;
        return self.hport_;
//|     }
} }
//|
//|     [[nodiscard]] uint16_t network() const noexcept
//|     {
impl tr_port {
    pub fn network(&self) -> u16 {
//|         return htons(hport_);
        return libc::htons(self.hport_);
//|     }
} }
//|
//|     constexpr void set_host(uint16_t hport) noexcept
//|     {
impl tr_port {
    pub fn set_host(&mut self, hport: u16) {
//|         hport_ = hport;
        self.hport_ = hport;
//|     }
} }
//|
//|     [[nodiscard]] static std::pair<tr_port, std::byte const*> from_compact(std::byte const* compact) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto operator<(tr_port const& that) const noexcept
//|     {
impl tr_port {
    pub fn operator_lt(&self, that: &tr_port) -> bool {
//|         return hport_ < that.hport_;
        return self.hport_ < that.hport_;
//|     }
} }
impl PartialOrd for tr_port {
    fn partial_cmp(&self, other: &tr_port) -> Option<std::cmp::Ordering> {
        if self.operator_lt(other) {
            Some(std::cmp::Ordering::Less)
        } else if other.operator_lt(self) {
            Some(std::cmp::Ordering::Greater)
        } else {
            Some(std::cmp::Ordering::Equal)
        }
    }
}
//|
//|     [[nodiscard]] constexpr auto operator==(tr_port const& that) const noexcept
//|     {
impl tr_port {
    pub fn operator_eq(&self, that: &tr_port) -> bool {
//|         return hport_ == that.hport_;
        return self.hport_ == that.hport_;
//|     }
} }
impl PartialEq for tr_port {
    fn eq(&self, other: &tr_port) -> bool {
        self.operator_eq(other)
    }
}
impl Eq for tr_port {}
//|
//|     // Can be removed once we use C++20
//|     [[nodiscard]] constexpr auto operator!=(tr_port const& that) const noexcept
//|     {
impl tr_port {
    pub fn operator_ne(&self, that: &tr_port) -> bool {
//|         return hport_ != that.hport_;
        return self.hport_ != that.hport_;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto empty() const noexcept
//|     {
impl tr_port {
    pub fn empty(&self) -> bool {
//|         return hport_ == 0;
        return self.hport_ == 0;
//|     }
} }
//|
//|     constexpr void clear() noexcept
//|     {
impl tr_port {
    pub fn clear(&mut self) {
//|         hport_ = 0;
        self.hport_ = 0;
//|     }
} }
//|
//|     static auto constexpr CompactPortBytes = 2U;
impl tr_port {
    pub const CompactPortBytes: u32 = 2;
}
//|
//| private:
// [no-equivalent: access specifier]
//|     explicit constexpr tr_port(uint16_t hport) noexcept
//|         : hport_{ hport }
//|     {
impl tr_port {
    fn new__2(hport: u16) -> Self {
        let mut this = Self { hport_: hport };
//|     }
        this
} }
//|
//|     uint16_t hport_ = 0;
// [no-equivalent: field; see struct tr_port below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_port {
    hport_: u16,
}
impl Default for tr_port {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| enum tr_address_type : uint8_t
//| {
//|     TR_AF_INET = 0,
pub const TR_AF_INET: tr_address_type = tr_address_type(0);
//|     TR_AF_INET6,
pub const TR_AF_INET6: tr_address_type = tr_address_type(TR_AF_INET.0 + 1);
//|     NUM_TR_AF_INET_TYPES,
pub const NUM_TR_AF_INET_TYPES: tr_address_type = tr_address_type(TR_AF_INET6.0 + 1);
//|     TR_AF_UNSPEC = NUM_TR_AF_INET_TYPES
pub const TR_AF_UNSPEC: tr_address_type = tr_address_type(NUM_TR_AF_INET_TYPES.0);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_address_type(pub u8);
//|
//| std::string_view tr_ip_protocol_to_sv(tr_address_type type);
// [no-equivalent: declaration; definition in source section]
//| int tr_ip_protocol_to_af(tr_address_type type);
// [no-equivalent: declaration; definition in source section]
//| tr_address_type tr_af_to_ip_protocol(int af);
// [no-equivalent: declaration; definition in source section]
//|
//| struct tr_address
//| {
//|     [[nodiscard]] static std::optional<tr_address> from_string(std::string_view address_sv);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] static std::pair<tr_address, std::byte const*> from_compact_ipv4(std::byte const* compact) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] static std::pair<tr_address, std::byte const*> from_compact_ipv6(std::byte const* compact) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // --- write the text form of the address, e.g. inet_ntop()
//|     std::string_view display_name(char* out, size_t outlen) const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::string display_name() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto is_ipv4() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4(&self) -> bool {
//|         return type == TR_AF_INET;
        return self.r#type == TR_AF_INET;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto is_ipv6() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6(&self) -> bool {
//|         return type == TR_AF_INET6;
        return self.r#type == TR_AF_INET6;
//|     }
} }
//|
//|     // --- bt protocol compact form
//|
//|     // compact addr only -- used e.g. as `yourip` value in extension protocol handshake
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact_ipv4(OutputIt out, in_addr const& addr4)
//|     {
impl tr_address {
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact_ipv4<OutputIt: shim::OutputIt<u8>>(out: OutputIt, addr4: &libc::in_addr) -> OutputIt {
//|         return std::copy_n(reinterpret_cast<std::byte const*>(&addr4.s_addr), sizeof(addr4.s_addr), out);
        // SAFETY: s_addr is a live field of addr4, so its bytes are readable.
        let src = unsafe { shim::slice_from_raw_parts(std::ptr::addr_of!(addr4.s_addr) as *const u8, std::mem::size_of_val(&addr4.s_addr)) };
        // SAFETY: forwarded from this function's contract.
        return unsafe { shim::copy_n(src, std::mem::size_of_val(&addr4.s_addr), out) };
//|     }
} }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact_ipv6(OutputIt out, in6_addr const& addr6)
//|     {
impl tr_address {
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact_ipv6<OutputIt: shim::OutputIt<u8>>(out: OutputIt, addr6: &libc::in6_addr) -> OutputIt {
//|         return std::copy_n(reinterpret_cast<std::byte const*>(&addr6.s6_addr), sizeof(addr6.s6_addr), out);
        // SAFETY: forwarded from this function's contract.
        return unsafe { shim::copy_n(&addr6.s6_addr, std::mem::size_of_val(&addr6.s6_addr), out) };
//|     }
} }
//|
//|     template<typename OutputIt>
//|     OutputIt to_compact(OutputIt out) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_address {
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact<OutputIt: shim::OutputIt<u8>>(&self, out: OutputIt) -> OutputIt {
//|         switch (type)
//|         {
        match self.r#type {
//|         case TR_AF_INET:
//|             return to_compact_ipv4(out, addr.addr4);
            TR_AF_INET => {
                // SAFETY: type is TR_AF_INET, so addr4 is the active union member
                return unsafe { tr_address::to_compact_ipv4(out, &self.addr.addr4) };
            }
//|         case TR_AF_INET6:
//|             return to_compact_ipv6(out, addr.addr6);
            TR_AF_INET6 => {
                // SAFETY: type is TR_AF_INET6, so addr6 is the active union member
                return unsafe { tr_address::to_compact_ipv6(out, &self.addr.addr6) };
            }
//|         default:
//|             TR_ASSERT_MSG(false, "invalid address type");
            _ => {
                TR_ASSERT_MSG!(false, b"invalid address type");
//|             return out;
                return out;
            }
//|         }
        }
//|     }
} }
//|
//|     // ---
//|
//|     [[nodiscard]] std::optional<unsigned> to_interface_index() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // --- comparisons
//|
//|     [[nodiscard]] int compare(tr_address const& that) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool operator==(tr_address const& that) const noexcept
//|     {
impl tr_address {
    pub fn operator_eq(&self, that: &tr_address) -> bool {
//|         return this->compare(that) == 0;
        return self.compare(that) == 0;
//|     }
} }
impl PartialEq for tr_address {
    fn eq(&self, other: &tr_address) -> bool {
        self.operator_eq(other)
    }
}
impl Eq for tr_address {}
//|
//|     [[nodiscard]] bool operator!=(tr_address const& that) const noexcept
//|     {
impl tr_address {
    pub fn operator_ne(&self, that: &tr_address) -> bool {
//|         return !(*this == that);
        return !self.operator_eq(that);
//|     }
} }
//|
//|     [[nodiscard]] bool operator<(tr_address const& that) const noexcept
//|     {
impl tr_address {
    pub fn operator_lt(&self, that: &tr_address) -> bool {
//|         return this->compare(that) < 0;
        return self.compare(that) < 0;
//|     }
} }
impl PartialOrd for tr_address {
    fn partial_cmp(&self, other: &tr_address) -> Option<std::cmp::Ordering> {
        if self.operator_lt(other) {
            Some(std::cmp::Ordering::Less)
        } else if other.operator_lt(self) {
            Some(std::cmp::Ordering::Greater)
        } else {
            Some(std::cmp::Ordering::Equal)
        }
    }
}
//|
//|     [[nodiscard]] bool operator<=(tr_address const& that) const noexcept
//|     {
impl tr_address {
    pub fn operator_le(&self, that: &tr_address) -> bool {
//|         return this->compare(that) <= 0;
        return self.compare(that) <= 0;
//|     }
} }
//|
//|     [[nodiscard]] bool operator>(tr_address const& that) const noexcept
//|     {
impl tr_address {
    pub fn operator_gt(&self, that: &tr_address) -> bool {
//|         return this->compare(that) > 0;
        return self.compare(that) > 0;
//|     }
} }
//|
//|     // ---
//|
//|     [[nodiscard]] bool is_global_unicast() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // 0.0.0.0/8
//|     [[nodiscard]] constexpr bool is_ipv4_current_network() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_current_network(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 0U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 0 };
//|     }
} }
//|
//|     // 10.0.0.0/8
//|     [[nodiscard]] constexpr bool is_ipv4_10_private() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_10_private(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 10U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 10 };
//|     }
} }
//|
//|     // 100.64.0.0/10
//|     [[nodiscard]] constexpr bool is_ipv4_carrier_grade_nat() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_carrier_grade_nat(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 100U &&
//|             (reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] & 0xC0U) == 64U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 100 && ((*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 & 0xC0) == 64 };
//|     }
} }
//|
//|     // 127.0.0.0/8
//|     [[nodiscard]] constexpr bool is_ipv4_loopback() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_loopback(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 127U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 127 };
//|     }
} }
//|
//|     // 169.254.0.0/16
//|     [[nodiscard]] constexpr bool is_ipv4_link_local() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_link_local(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 169U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 254U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 169 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 254 };
//|     }
} }
//|
//|     // 172.16.0.0/12
//|     [[nodiscard]] constexpr bool is_ipv4_172_private() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_172_private(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 172U &&
//|             (reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] & 0xF0U) == 16U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 172 && ((*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 & 0xF0) == 16 };
//|     }
} }
//|
//|     // 192.0.0.0/24
//|     [[nodiscard]] constexpr bool is_ipv4_ietf_protocol_assignment() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_ietf_protocol_assignment(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 192U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 0U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[2] == 0U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 192 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 0 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(2)) as i32 as u32 == 0 };
//|     }
} }
//|
//|     // 192.0.2.0/24
//|     [[nodiscard]] constexpr bool is_ipv4_test_net_1() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_test_net_1(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 192U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 0U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[2] == 2U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 192 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 0 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(2)) as i32 as u32 == 2 };
//|     }
} }
//|
//|     // 192.88.99.0/24
//|     [[nodiscard]] constexpr bool is_ipv4_6to4_relay() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_6to4_relay(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 192U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 88U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[2] == 99U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 192 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 88 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(2)) as i32 as u32 == 99 };
//|     }
} }
//|
//|     // 192.168.0.0/16
//|     [[nodiscard]] constexpr bool is_ipv4_192_168_private() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_192_168_private(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 192U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 168U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 192 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 168 };
//|     }
} }
//|
//|     // 198.18.0.0/15
//|     [[nodiscard]] constexpr bool is_ipv4_benchmark() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_benchmark(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 198U &&
//|             (reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] & 0xFEU) == 18U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 198 && ((*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 & 0xFE) == 18 };
//|     }
} }
//|
//|     // 198.51.100.0/24
//|     [[nodiscard]] constexpr bool is_ipv4_test_net_2() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_test_net_2(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 198U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 51U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[2] == 100U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 198 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 51 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(2)) as i32 as u32 == 100 };
//|     }
} }
//|
//|     // 203.0.113.0/24
//|     [[nodiscard]] constexpr bool is_ipv4_test_net_3() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_test_net_3(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 203U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 0U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[2] == 113U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 203 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 0 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(2)) as i32 as u32 == 113 };
//|     }
} }
//|
//|     // 224.0.0.0/4
//|     [[nodiscard]] constexpr bool is_ipv4_multicast() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_multicast(&self) -> bool {
//|         return is_ipv4() && (reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] & 0xF0U) == 224U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { ((*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 & 0xF0) == 224 };
//|     }
} }
//|
//|     // 233.252.0.0/24
//|     [[nodiscard]] constexpr bool is_ipv4_mcast_test_net() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_mcast_test_net(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 233U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[1] == 252U &&
//|             reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[2] == 0U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 == 233 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(1)) as i32 as u32 == 252 && (*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(2)) as i32 as u32 == 0 };
//|     }
} }
//|
//|     // 240.0.0.0/4 -255.255.255.255/32
//|     [[nodiscard]] constexpr bool is_ipv4_reserved_class_e() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_reserved_class_e(&self) -> bool {
//|         return is_ipv4() && !is_ipv4_limited_broadcast() &&
//|             (reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] & 0xF0U) == 240U;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && !self.is_ipv4_limited_broadcast() && unsafe { ((*(std::ptr::addr_of!(self.addr.addr4.s_addr) as *const u8).add(0)) as i32 as u32 & 0xF0) == 240 };
//|     }
} }
//|
//|     // 255.255.255.255/32
//|     [[nodiscard]] constexpr bool is_ipv4_limited_broadcast() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_limited_broadcast(&self) -> bool {
//|         return is_ipv4() && addr.addr4.s_addr == 0xFFFFFFFFU;
        // SAFETY: addr4 is the active union member whenever is_ipv4() holds
        return self.is_ipv4() && unsafe { self.addr.addr4.s_addr == 0xFFFF_FFFF };
//|     }
} }
//|
//|     // ::/128
//|     [[nodiscard]] constexpr bool is_ipv6_unspecified() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_unspecified(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_UNSPECIFIED(&addr.addr6);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { shim::sys::IN6_IS_ADDR_UNSPECIFIED(&self.addr.addr6) };
//|     }
} }
//|
//|     // ::1/128
//|     [[nodiscard]] constexpr bool is_ipv6_loopback() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_loopback(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_LOOPBACK(&addr.addr6);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { shim::sys::IN6_IS_ADDR_LOOPBACK(&self.addr.addr6) };
//|     }
} }
//|
//|     // ::ffff:0:0/96
//|     [[nodiscard]] constexpr bool is_ipv6_ipv4_mapped() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_ipv4_mapped(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_V4MAPPED(&addr.addr6);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { shim::sys::IN6_IS_ADDR_V4MAPPED(&self.addr.addr6) };
//|     }
} }
//|
//|     // 2001::/32
//|     [[nodiscard]] constexpr bool is_ipv6_teredo() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_teredo(&self) -> bool {
//|         return is_ipv6() && reinterpret_cast<uint32_t const*>(&addr.addr6)[0] == htonl(0x20010000U);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { *(std::ptr::addr_of!(self.addr.addr6) as *const u32).add(0) == libc::htonl(0x2001_0000) };
//|     }
} }
//|
//|     // 2002::/16
//|     [[nodiscard]] constexpr bool is_ipv6_6to4() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_6to4(&self) -> bool {
//|         return is_ipv6() && reinterpret_cast<uint16_t const*>(&addr.addr6)[0] == htons(0x2002U);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { *(std::ptr::addr_of!(self.addr.addr6) as *const u16).add(0) == libc::htons(0x2002) };
//|     }
} }
//|
//|     // fe80::/64 from fe80::/10
//|     [[nodiscard]] constexpr bool is_ipv6_link_local() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_link_local(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_LINKLOCAL(&addr.addr6);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { shim::sys::IN6_IS_ADDR_LINKLOCAL(&self.addr.addr6) };
//|     }
} }
//|
//|     // ff00::/8
//|     [[nodiscard]] constexpr bool is_ipv6_multicast() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_multicast(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_MULTICAST(&addr.addr6);
        // SAFETY: addr6 is the active union member whenever is_ipv6() holds
        return self.is_ipv6() && unsafe { shim::sys::IN6_IS_ADDR_MULTICAST(&self.addr.addr6) };
//|     }
} }
//|
//|     [[nodiscard]] std::optional<tr_address> from_ipv4_mapped() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_address_type type = NUM_TR_AF_INET_TYPES;
// [no-equivalent: field; see struct tr_address below]
//|     union
//|     {
//|         struct in6_addr addr6;
// [no-equivalent: field; see struct tr_address below]
//|         struct in_addr addr4;
// [no-equivalent: field; see struct tr_address below]
//|     } addr = {};
#[repr(C)]
#[derive(Clone, Copy)]
pub union tr_address__addr {
    pub addr6: libc::in6_addr,
    pub addr4: libc::in_addr,
}
//|
//|     static auto constexpr CompactAddrBytes = std::array{ 4U, 16U };
impl tr_address {
    pub const CompactAddrBytes: [u32; 2] = [4, 16];
}
//|     static auto constexpr CompactAddrMaxBytes = *std::max_element(std::begin(CompactAddrBytes), std::end(CompactAddrBytes));
impl tr_address {
    pub const CompactAddrMaxBytes: u32 = if tr_address::CompactAddrBytes[1] > tr_address::CompactAddrBytes[0] { tr_address::CompactAddrBytes[1] } else { tr_address::CompactAddrBytes[0] };
}
//|     static_assert(std::size(CompactAddrBytes) == NUM_TR_AF_INET_TYPES);
const _: () = assert!(tr_address::CompactAddrBytes.len() == NUM_TR_AF_INET_TYPES.0 as usize);
//|
//|     [[nodiscard]] static auto any(tr_address_type type) noexcept
//|     {
impl tr_address {
    pub fn any(r#type: tr_address_type) -> tr_address {
//|         switch (type)
//|         {
        match r#type {
//|         case TR_AF_INET:
//|             return tr_address{ TR_AF_INET, { { { { INADDR_ANY } } } } };
            TR_AF_INET => {
                return tr_address { r#type: TR_AF_INET, addr: tr_address__addr { addr4: libc::in_addr { s_addr: libc::INADDR_ANY } } };
            }
//|         case TR_AF_INET6:
//|             return tr_address{ TR_AF_INET6, { IN6ADDR_ANY_INIT } };
            TR_AF_INET6 => {
                return tr_address { r#type: TR_AF_INET6, addr: tr_address__addr { addr6: libc::in6_addr { s6_addr: [0; 16] } } };
            }
//|         default:
//|             TR_ASSERT_MSG(false, "invalid type");
            _ => {
                TR_ASSERT_MSG!(false, b"invalid type");
//|             return tr_address{};
                return tr_address::new();
            }
//|         }
        }
//|     }
} }
//|
//|     [[nodiscard]] static constexpr auto is_valid(tr_address_type type) noexcept
//|     {
impl tr_address {
    pub fn is_valid(r#type: tr_address_type) -> bool {
//|         return type == TR_AF_INET || type == TR_AF_INET6;
        return r#type == TR_AF_INET || r#type == TR_AF_INET6;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto is_valid() const noexcept
//|     {
impl tr_address {
    pub fn is_valid__2(&self) -> bool {
//|         return is_valid(type);
        return tr_address::is_valid(self.r#type);
//|     }
} }
//|
//|     [[nodiscard]] auto is_any() const noexcept
//|     {
impl tr_address {
    pub fn is_any(&self) -> bool {
//|         return is_valid() && *this == any(type);
        return self.is_valid__2() && self.operator_eq(&tr_address::any(self.r#type));
//|     }
} }
//| };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct tr_address {
    pub r#type: tr_address_type,
    pub addr: tr_address__addr,
}
impl tr_address {
    pub fn new() -> Self {
        Self {
            r#type: NUM_TR_AF_INET_TYPES,
            // SAFETY: all-zero bytes are the value of `{}` for this plain union
            addr: unsafe { std::mem::zeroed() },
        }
    }
}
impl Default for tr_address {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| struct tr_socket_address
//| {
//|     tr_socket_address() = default;
impl tr_socket_address {
    pub fn new() -> Self {
        Self { address_: Default::default(), port_: Default::default() }
    }
}
//|
//|     tr_socket_address(tr_address const& address, tr_port port)
//|         : address_{ address }
//|         , port_{ port }
//|     {
impl tr_socket_address {
    pub fn new__2(address: &tr_address, port: tr_port) -> Self {
        let mut this = Self { address_: address.clone(), port_: port };
//|     }
        this
} }
//|
//|     [[nodiscard]] constexpr auto const& address() const noexcept
//|     {
impl tr_socket_address {
    pub fn address(&self) -> &tr_address {
//|         return address_;
        return &self.address_;
//|     }
} }
//|
//|     [[nodiscard]] constexpr auto port() const noexcept
//|     {
impl tr_socket_address {
    pub fn port(&self) -> tr_port {
//|         return port_;
        return self.port_;
//|     }
} }
//|
//|     [[nodiscard]] static std::string display_name(tr_address const& address, tr_port port) noexcept;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] auto display_name() const noexcept
//|     {
impl tr_socket_address {
    pub fn display_name__2(&self) -> Vec<u8> {
//|         return display_name(address_, port_);
        return tr_socket_address::display_name(&self.address_, self.port_);
//|     }
} }
//|
//|     [[nodiscard]] auto is_valid() const noexcept
//|     {
impl tr_socket_address {
    pub fn is_valid(&self) -> bool {
//|         return address_.is_valid();
        return self.address_.is_valid__2();
//|     }
} }
//|
//|     [[nodiscard]] bool is_valid_for_peers(tr_peer_from from) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] int compare(tr_socket_address const& that) const noexcept
//|     {
impl tr_socket_address {
    pub fn compare(&self, that: &tr_socket_address) -> i32 {
//|         if (auto const val = tr_compare_3way(address_, that.address_); val != 0)
//|         {
        { let val = tr_compare_3way(&self.address_, &that.address_);
            if val != 0 {
//|             return val;
                return val;
//|         }
            } }
//|
//|         return tr_compare_3way(port_, that.port_);
        return tr_compare_3way(&self.port_, &that.port_);
//|     }
} }
//|
//|     // --- compact addr + port -- very common format used for peer exchange, dht, tracker announce responses
//|
//|     [[nodiscard]] static std::pair<tr_socket_address, std::byte const*> from_compact_ipv4(std::byte const* compact) noexcept
//|     {
impl tr_socket_address {
    pub fn from_compact_ipv4(mut compact: *const u8) -> (tr_socket_address, *const u8) {
//|         auto socket_address = tr_socket_address{};
        let mut socket_address = tr_socket_address::new();
//|         std::tie(socket_address.address_, compact) = tr_address::from_compact_ipv4(compact);
        (socket_address.address_, compact) = tr_address::from_compact_ipv4(compact);
//|         std::tie(socket_address.port_, compact) = tr_port::from_compact(compact);
        (socket_address.port_, compact) = tr_port::from_compact(compact);
//|         return { socket_address, compact };
        return (socket_address, compact);
//|     }
} }
//|
//|     [[nodiscard]] static std::pair<tr_socket_address, std::byte const*> from_compact_ipv6(std::byte const* compact) noexcept
//|     {
impl tr_socket_address {
    pub fn from_compact_ipv6(mut compact: *const u8) -> (tr_socket_address, *const u8) {
//|         auto socket_address = tr_socket_address{};
        let mut socket_address = tr_socket_address::new();
//|         std::tie(socket_address.address_, compact) = tr_address::from_compact_ipv6(compact);
        (socket_address.address_, compact) = tr_address::from_compact_ipv6(compact);
//|         std::tie(socket_address.port_, compact) = tr_port::from_compact(compact);
        (socket_address.port_, compact) = tr_port::from_compact(compact);
//|         return { socket_address, compact };
        return (socket_address, compact);
//|     }
} }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, tr_address const& addr, tr_port const port)
//|     {
impl tr_socket_address {
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact<OutputIt: shim::OutputIt<u8>>(mut out: OutputIt, addr: &tr_address, port: tr_port) -> OutputIt {
//|         out = addr.to_compact(out);
        // SAFETY: forwarded from this function's contract.
        out = unsafe { addr.to_compact(out) };
//|
//|         auto const nport = port.network();
        let nport = port.network();
//|         return std::copy_n(reinterpret_cast<std::byte const*>(&nport), sizeof(nport), out);
        // SAFETY: nport is a live local, so its bytes are readable.
        let src = unsafe { shim::slice_from_raw_parts(std::ptr::addr_of!(nport) as *const u8, std::mem::size_of_val(&nport)) };
        // SAFETY: forwarded from this function's contract.
        return unsafe { shim::copy_n(src, std::mem::size_of_val(&nport), out) };
//|     }
} }
//|
//|     template<typename OutputIt>
//|     OutputIt to_compact(OutputIt out) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_socket_address {
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact__2<OutputIt: shim::OutputIt<u8>>(&self, out: OutputIt) -> OutputIt {
//|         return to_compact(out, address_, port_);
        // SAFETY: forwarded from this function's contract.
        return unsafe { tr_socket_address::to_compact(out, &self.address_, self.port_) };
//|     }
} }
//|
//|     // --- compact sockaddr helpers
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, sockaddr const* saddr)
//|     {
impl tr_socket_address {
// [deviation: net.024]
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact__3<OutputIt: shim::OutputIt<u8>>(out: OutputIt, saddr: *const libc::sockaddr) -> OutputIt {
//|         if (auto socket_address = from_sockaddr(saddr); socket_address)
//|         {
        // SAFETY: saddr is forwarded from this function's contract.
        { let socket_address = unsafe { tr_socket_address::from_sockaddr(saddr) };
            if socket_address.is_some() {
//|             return socket_address->to_compact(out);
                // SAFETY: forwarded from this function's contract.
                return unsafe { socket_address.as_ref().unwrap().to_compact__2(out) };
//|         }
            } }
//|
//|         return out;
        return out;
//|     }
} }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, sockaddr_storage const* ss)
//|     {
impl tr_socket_address {
// SAFETY: out must be valid for writes as OutputIt::put requires; the caller guarantees it, as upstream's caller does.
    pub unsafe fn to_compact__4<OutputIt: shim::OutputIt<u8>>(out: OutputIt, ss: Option<&libc::sockaddr_storage>) -> OutputIt {
//|         return to_compact(out, reinterpret_cast<sockaddr const*>(ss));
        // [deviation: net.024]
        // SAFETY: ss, when present, is a sockaddr_storage, whose prefix is a sockaddr; the out contract is forwarded.
        return unsafe { tr_socket_address::to_compact__3(out, ss.map_or(std::ptr::null(), |ss| ss as *const libc::sockaddr_storage as *const libc::sockaddr)) };
//|     }
} }
//|
//|     // --- sockaddr helpers
//|
//|     [[nodiscard]] static std::optional<tr_socket_address> from_string(std::string_view sockaddr_sv);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] static std::optional<tr_socket_address> from_sockaddr(sockaddr const* from);
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] static std::pair<sockaddr_storage, socklen_t> to_sockaddr(tr_address const& addr, tr_port port) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::pair<sockaddr_storage, socklen_t> to_sockaddr() const noexcept
//|     {
impl tr_socket_address {
    pub fn to_sockaddr__2(&self) -> (libc::sockaddr_storage, libc::socklen_t) {
//|         return to_sockaddr(address_, port_);
        return tr_socket_address::to_sockaddr(&self.address_, self.port_);
//|     }
} }
//|
//|     // --- Comparisons
//|
//|     [[nodiscard]] auto operator<(tr_socket_address const& that) const noexcept
//|     {
impl tr_socket_address {
    pub fn operator_lt(&self, that: &tr_socket_address) -> bool {
//|         return compare(that) < 0;
        return self.compare(that) < 0;
//|     }
} }
impl PartialOrd for tr_socket_address {
    fn partial_cmp(&self, other: &tr_socket_address) -> Option<std::cmp::Ordering> {
        if self.operator_lt(other) {
            Some(std::cmp::Ordering::Less)
        } else if other.operator_lt(self) {
            Some(std::cmp::Ordering::Greater)
        } else {
            Some(std::cmp::Ordering::Equal)
        }
    }
}
//|
//|     [[nodiscard]] auto operator==(tr_socket_address const& that) const noexcept
//|     {
impl tr_socket_address {
    pub fn operator_eq(&self, that: &tr_socket_address) -> bool {
//|         return compare(that) == 0;
        return self.compare(that) == 0;
//|     }
} }
impl PartialEq for tr_socket_address {
    fn eq(&self, other: &tr_socket_address) -> bool {
        self.operator_eq(other)
    }
}
impl Eq for tr_socket_address {}
//|
//|     tr_address address_;
// [no-equivalent: field; see struct tr_socket_address below]
//|     tr_port port_;
// [no-equivalent: field; see struct tr_socket_address below]
//|
//|     static auto constexpr CompactSockAddrBytes = std::array{ tr_address::CompactAddrBytes[0] + tr_port::CompactPortBytes,
//|                                                              tr_address::CompactAddrBytes[1] + tr_port::CompactPortBytes };
impl tr_socket_address {
    pub const CompactSockAddrBytes: [u32; 2] = [tr_address::CompactAddrBytes[0].wrapping_add(tr_port::CompactPortBytes), tr_address::CompactAddrBytes[1].wrapping_add(tr_port::CompactPortBytes)];
}
//|     static auto constexpr CompactSockAddrMaxBytes = tr_address::CompactAddrMaxBytes + tr_port::CompactPortBytes;
impl tr_socket_address {
    pub const CompactSockAddrMaxBytes: u32 = tr_address::CompactAddrMaxBytes.wrapping_add(tr_port::CompactPortBytes);
}
//|     static_assert(std::size(CompactSockAddrBytes) == NUM_TR_AF_INET_TYPES);
const _: () = assert!(tr_socket_address::CompactSockAddrBytes.len() == NUM_TR_AF_INET_TYPES.0 as usize);
//| };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct tr_socket_address {
    pub address_: tr_address,
    pub port_: tr_port,
}
impl Default for tr_socket_address {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| template<>
//| struct std::hash<tr_socket_address>
//| {
//| public:
// [no-equivalent: access specifier]
//|     std::size_t operator()(tr_socket_address const& socket_address) const noexcept
//|     {
impl std__hash__tr_socket_address {
    pub fn operator_call(&self, socket_address: &tr_socket_address) -> usize {
//|         auto const& [addr, port] = socket_address;
        let (addr, port) = (&socket_address.address_, &socket_address.port_);
//|         return hash_combine(ip_hash(addr), PortHasher(port.host()));
        // [gap: stl std::hash<uint16_t>; identity in libstdc++]
        return Self::hash_combine(Self::ip_hash(addr), port.host() as usize);
//|     }
} }
//|
//| private:
// [no-equivalent: access specifier]
//|     // https://stackoverflow.com/a/27952689/11390656
//|     [[nodiscard]] static constexpr std::size_t hash_combine(std::size_t const a, std::size_t const b)
//|     {
impl std__hash__tr_socket_address {
    fn hash_combine(a: usize, b: usize) -> usize {
//|         return a ^ (b + 0x9e3779b9U + (a << 6U) + (a >> 2U));
        return a ^ (b.wrapping_add(0x9e37_79b9).wrapping_add(a << 6).wrapping_add(a >> 2));
//|     }
} }
//|
//|     [[nodiscard]] static std::size_t ip_hash(tr_address const& addr) noexcept
//|     {
impl std__hash__tr_socket_address {
    fn ip_hash(addr: &tr_address) -> usize {
//|         switch (addr.type)
//|         {
        match addr.r#type {
//|         case TR_AF_INET:
//|             return IPv4Hasher(addr.addr.addr4.s_addr);
            TR_AF_INET => {
                // [gap: stl std::hash<uint32_t>; identity in libstdc++]
                // SAFETY: type is TR_AF_INET, so addr4 is the active union member
                return (unsafe { addr.addr.addr4.s_addr }) as usize;
            }
//|         case TR_AF_INET6:
//|             return IPv6Hasher({ reinterpret_cast<char const*>(addr.addr.addr6.s6_addr), sizeof(addr.addr.addr6.s6_addr) });
            TR_AF_INET6 => {
                // [gap: stl std::hash<std::string_view> (libstdc++ _Hash_bytes) over the addr6 bytes; hashed with DefaultHasher]
                // SAFETY: type is TR_AF_INET6, so addr6 is the active union member.
                let bytes: [u8; 16] = unsafe { addr.addr.addr6.s6_addr };
                // [deviation: net.023]
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                std::hash::Hasher::write(&mut hasher, &bytes);
                return std::hash::Hasher::finish(&hasher) as usize;
            }
//|         default:
//|             TR_ASSERT_MSG(false, "Invalid type");
            _ => {
                TR_ASSERT_MSG!(false, b"Invalid type");
//|             return {};
                return 0;
            }
//|         }
        }
//|     }
} }
//|
//|     constexpr static std::hash<uint32_t> IPv4Hasher{};
// [gap: stl std::hash<uint32_t> functor static member; identity in libstdc++, see ip_hash]
//|     constexpr static std::hash<std::string_view> IPv6Hasher{};
// [gap: stl std::hash<std::string_view> functor static member]
//|     constexpr static std::hash<uint16_t> PortHasher{};
// [gap: stl std::hash<uint16_t> functor static member; identity in libstdc++, see operator_call]
//| };
pub struct std__hash__tr_socket_address;
impl std::hash::Hash for tr_socket_address {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_usize(std__hash__tr_socket_address.operator_call(self));
    }
}
//|
//| // --- Sockets
//|
//| struct tr_session;
// [no-equivalent: forward declaration]
//|
//| tr_socket_t tr_netBindTCP(tr_address const& addr, tr_port port, bool suppress_msgs);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] std::optional<std::pair<tr_socket_address, tr_socket_t>> tr_netAccept(
//|     tr_session* session,
//|     tr_socket_t listening_sockfd);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_netSetCongestionControl(tr_socket_t s, char const* algorithm);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] tr_socket_t tr_net_open_peer_socket(
//|     tr_session* session,
//|     tr_socket_address const& socket_address,
//|     bool client_is_seed);
// [no-equivalent: declaration; definition in source section]
//|
//| void tr_net_close_socket(tr_socket_t fd);
// [no-equivalent: declaration; definition in source section]
//|
//| // --- TOS / DSCP
//|
//| /**
//|  * A `toString()` / `from_string()` convenience wrapper around the DiffServ int value
//|  */
//| class tr_diffserv_t
//| {
//| public:
// [no-equivalent: access specifier]
//|     constexpr tr_diffserv_t() = default;
impl tr_diffserv_t {
    pub fn new() -> Self {
        Self { value_: 0x04 }
    }
}
//|
//|     constexpr explicit tr_diffserv_t(int value)
//|         : value_{ value }
//|     {
impl tr_diffserv_t {
    pub fn new__2(value: i32) -> Self {
        let mut this = Self { value_: value };
//|     }
        this
} }
//|
//|     // NOLINTNEXTLINE(google-explicit-constructor)
//|     [[nodiscard]] constexpr operator int() const noexcept
//|     {
impl tr_diffserv_t {
    pub fn operator_int(&self) -> i32 {
//|         return value_;
        return self.value_;
//|     }
} }
//|
//|     [[nodiscard]] static std::optional<tr_diffserv_t> from_string(std::string_view name);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::string toString() const;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     int value_ = 0x04;
// [no-equivalent: field; see struct tr_diffserv_t below]
//|
//|     // RFCs 2474, 3246, 4594 & 8622
//|     // Service class names are defined in RFC 4594, RFC 5865, and RFC 8622.
//|     // Not all platforms have these IPTOS_ definitions, so hardcode them here
//|     static auto constexpr Names = std::array<std::pair<int, std::string_view>, 28>{ {
impl tr_diffserv_t {
    const Names: [(i32, &'static [u8]); 28] = [
//|         { 0x00, "cs0" }, // IPTOS_CLASS_CS0
        (0x00, sv!("cs0")),
//|         { 0x04, "le" },
        (0x04, sv!("le")),
//|         { 0x20, "cs1" }, // IPTOS_CLASS_CS1
        (0x20, sv!("cs1")),
//|         { 0x28, "af11" }, // IPTOS_DSCP_AF11
        (0x28, sv!("af11")),
//|         { 0x30, "af12" }, // IPTOS_DSCP_AF12
        (0x30, sv!("af12")),
//|         { 0x38, "af13" }, // IPTOS_DSCP_AF13
        (0x38, sv!("af13")),
//|         { 0x40, "cs2" }, // IPTOS_CLASS_CS2
        (0x40, sv!("cs2")),
//|         { 0x48, "af21" }, // IPTOS_DSCP_AF21
        (0x48, sv!("af21")),
//|         { 0x50, "af22" }, // IPTOS_DSCP_AF22
        (0x50, sv!("af22")),
//|         { 0x58, "af23" }, // IPTOS_DSCP_AF23
        (0x58, sv!("af23")),
//|         { 0x60, "cs3" }, // IPTOS_CLASS_CS3
        (0x60, sv!("cs3")),
//|         { 0x68, "af31" }, // IPTOS_DSCP_AF31
        (0x68, sv!("af31")),
//|         { 0x70, "af32" }, // IPTOS_DSCP_AF32
        (0x70, sv!("af32")),
//|         { 0x78, "af33" }, // IPTOS_DSCP_AF33
        (0x78, sv!("af33")),
//|         { 0x80, "cs4" }, // IPTOS_CLASS_CS4
        (0x80, sv!("cs4")),
//|         { 0x88, "af41" }, // IPTOS_DSCP_AF41
        (0x88, sv!("af41")),
//|         { 0x90, "af42" }, // IPTOS_DSCP_AF42
        (0x90, sv!("af42")),
//|         { 0x98, "af43" }, // IPTOS_DSCP_AF43
        (0x98, sv!("af43")),
//|         { 0xa0, "cs5" }, // IPTOS_CLASS_CS5
        (0xa0, sv!("cs5")),
//|         { 0xb8, "ef" }, // IPTOS_DSCP_EF
        (0xb8, sv!("ef")),
//|         { 0xc0, "cs6" }, // IPTOS_CLASS_CS6
        (0xc0, sv!("cs6")),
//|         { 0xe0, "cs7" }, // IPTOS_CLASS_CS7
        (0xe0, sv!("cs7")),
//|
//|         // <netinet/ip.h> lists these TOS names as deprecated,
//|         // but keep them defined here for backward compatibility
//|         { 0x00, "routine" }, // IPTOS_PREC_ROUTINE
        (0x00, sv!("routine")),
//|         { 0x02, "lowcost" }, // IPTOS_LOWCOST
        (0x02, sv!("lowcost")),
//|         { 0x02, "mincost" }, // IPTOS_MINCOST
        (0x02, sv!("mincost")),
//|         { 0x04, "reliable" }, // IPTOS_RELIABILITY
        (0x04, sv!("reliable")),
//|         { 0x08, "throughput" }, // IPTOS_THROUGHPUT
        (0x08, sv!("throughput")),
//|         { 0x10, "lowdelay" }, // IPTOS_LOWDELAY
        (0x10, sv!("lowdelay")),
//|     } };
    ];
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_diffserv_t {
    value_: i32,
}
impl Default for tr_diffserv_t {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| // set the IPTOS_ value for the specified socket
//| void tr_netSetDiffServ(tr_socket_t sock, int tos, tr_address_type type);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief get a human-representable string representing the network error.
//|  * @param err an errno on Unix/Linux and an WSAError on win32)
//|  */
//| [[nodiscard]] std::string tr_net_strerror(int err);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] int tr_make_listen_socket_ipv6only(tr_socket_t sock);
// [no-equivalent: declaration; definition in source section]
//@ upstream: libtransmission/net.cc
//| // This file Copyright © Transmission authors and contributors.
//| // It may be used under the MIT (SPDX: MIT) license.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
use std::ffi::{c_char, c_void};
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: already imported]
//| #include <climits>
// [no-equivalent: already imported]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring>
// [no-equivalent: already imported]
//| #include <iterator> // std::back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::pair
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <winsock2.h> // must come before iphlpapi.h
//| #include <iphlpapi.h>
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <ifaddrs.h>
// [no-equivalent: already imported]
//| #include <net/if.h>
// [no-equivalent: already imported]
//| #include <netinet/tcp.h> /* TCP_CONGESTION */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/util.h>
use tr_libevent_sys::*;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/net.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/peer-socket.h"
use crate::peer_socket::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
use crate::tr_strbuf::tr_strbuf;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| std::string tr_net_strerror(int err)
//| {
pub fn tr_net_strerror(err: i32) -> Vec<u8> {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|
//|     auto buf = std::array<char, 512>{};
//|     (void)FormatMessageA(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, err, 0, std::data(buf), std::size(buf), nullptr);
//|     return std::string{ tr_strv_strip(std::data(buf)) };
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     return std::string{ tr_strerror(err) };
// SAFETY: tr_strerror returns a NUL-terminated message string.
return unsafe { cstr_to_sv(tr_strerror(err)) }.to_vec();
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| std::string_view tr_ip_protocol_to_sv(tr_address_type type)
//| {
pub fn tr_ip_protocol_to_sv(r#type: tr_address_type) -> &'static [u8] {
//|     using namespace std::literals;
// [no-equivalent: using-directive]
//|
//|     switch (type)
//|     {
match r#type {
//|     case TR_AF_INET:
TR_AF_INET => {
//|         return "IPv4"sv;
return sv!("IPv4");
}
//|     case TR_AF_INET6:
TR_AF_INET6 => {
//|         return "IPv6"sv;
return sv!("IPv6");
}
//|     default:
_ => {
//|         TR_ASSERT_MSG(false, "invalid address family");
TR_ASSERT_MSG!(false, b"invalid address family");
//|         return {};
return &[];
}
//|     }
}
//| }
}
//|
//| int tr_ip_protocol_to_af(tr_address_type type)
//| {
pub fn tr_ip_protocol_to_af(r#type: tr_address_type) -> i32 {
//|     switch (type)
//|     {
match r#type {
//|     case TR_AF_INET:
TR_AF_INET => {
//|         return AF_INET;
return libc::AF_INET;
}
//|     case TR_AF_INET6:
TR_AF_INET6 => {
//|         return AF_INET6;
return libc::AF_INET6;
}
//|     default:
_ => {
//|         TR_ASSERT_MSG(false, "invalid address family");
TR_ASSERT_MSG!(false, b"invalid address family");
//|         return {};
return 0;
}
//|     }
}
//| }
}
//|
//| tr_address_type tr_af_to_ip_protocol(int af)
//| {
pub fn tr_af_to_ip_protocol(af: i32) -> tr_address_type {
//|     switch (af)
//|     {
match af {
//|     case AF_INET:
libc::AF_INET => {
//|         return TR_AF_INET;
return TR_AF_INET;
}
//|     case AF_INET6:
libc::AF_INET6 => {
//|         return TR_AF_INET6;
return TR_AF_INET6;
}
//|     default:
_ => {
//|         TR_ASSERT_MSG(false, "invalid address family");
TR_ASSERT_MSG!(false, b"invalid address family");
//|         return NUM_TR_AF_INET_TYPES;
return NUM_TR_AF_INET_TYPES;
}
//|     }
}
//| }
}
//|
//| int tr_make_listen_socket_ipv6only(tr_socket_t const sock)
//| {
pub fn tr_make_listen_socket_ipv6only(sock: tr_socket_t) -> i32 {
//| #if defined(IPV6_V6ONLY)
// [no-equivalent: preprocessor directive]
//|     int optval = 1;
let mut optval: i32 = 1;
//|     return setsockopt(sock, IPPROTO_IPV6, IPV6_V6ONLY, reinterpret_cast<char const*>(&optval), sizeof(optval));
// SAFETY: optval is a live local of the size passed, and sock is the caller's socket descriptor.
return unsafe { libc::setsockopt(sock, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, &optval as *const i32 as *const c_void, std::mem::size_of_val(&optval) as libc::socklen_t) };
//| #else
// [no-equivalent-block: inactive configuration (IPV6_V6ONLY)]
//|     return 0;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| // - TCP Sockets
//|
//| [[nodiscard]] std::optional<tr_diffserv_t> tr_diffserv_t::from_string(std::string_view name)
//| {
impl tr_diffserv_t {
pub fn from_string(name: &[u8]) -> Option<tr_diffserv_t> {
//|     auto const needle = tr_strlower(tr_strv_strip(name));
let needle = tr_strlower(tr_strv_strip(name));
//|
//|     for (auto const& [value, key] : Names)
//|     {
for &(value, key) in tr_diffserv_t::Names.iter() {
//|         if (needle == key)
//|         {
if needle == key {
//|             return tr_diffserv_t(value);
return Some(tr_diffserv_t::new__2(value));
//|         }
}
//|     }
}
//|
//|     if (auto value = tr_num_parse<int>(needle); value)
//|     {
{ let value = tr_num_parse::<i32>(&needle, None, 10); if value.is_some() {
//|         return tr_diffserv_t(*value);
return Some(tr_diffserv_t::new__2(value.unwrap()));
//|     }
} }
//|
//|     return {};
return None;
//| }
} }
//|
//| std::string tr_diffserv_t::toString() const
//| {
impl tr_diffserv_t {
pub fn toString(&self) -> Vec<u8> {
//|     for (auto const& [value, key] : Names)
//|     {
for &(value, key) in tr_diffserv_t::Names.iter() {
//|         if (value_ == value)
//|         {
if self.value_ == value {
//|             return std::string{ key };
return key.to_vec();
//|         }
}
//|     }
}
//|
//|     return std::to_string(value_);
return self.value_.to_string().into_bytes();
//| }
} }
//|
//| void tr_netSetDiffServ([[maybe_unused]] tr_socket_t s, [[maybe_unused]] int tos, tr_address_type type)
//| {
pub fn tr_netSetDiffServ(s: tr_socket_t, tos: i32, r#type: tr_address_type) {
//|     if (!is_valid_socket(s))
//|     {
if !is_valid_socket(s) {
//|         return;
return;
//|     }
}
//|
//|     if (type == TR_AF_INET)
//|     {
if r#type == TR_AF_INET {
//| #if defined(IP_TOS) && !defined(_WIN32)
// [no-equivalent: preprocessor directive]
//|
//|         if (setsockopt(s, IPPROTO_IP, IP_TOS, (void const*)&tos, sizeof(tos)) == -1)
//|         {
// SAFETY: tos is a live i32 and s is the caller's socket descriptor.
if unsafe { libc::setsockopt(s, libc::IPPROTO_IP, libc::IP_TOS, &tos as *const i32 as *const c_void, std::mem::size_of_val(&tos) as libc::socklen_t) } == -1 {
//|             tr_logAddDebug(fmt::format("Can't set TOS '{}': {}", tos, tr_net_strerror(sockerrno)));
// [deviation: net.001]
tr_logAddDebug!(bformat!("Can't set TOS '{}': {}", tos, B(&tr_net_strerror(sockerrno!()))));
//|         }
}
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
}
//|     else if (type == TR_AF_INET6)
//|     {
else if r#type == TR_AF_INET6 {
//| #if defined(IPV6_TCLASS) && !defined(_WIN32)
// [no-equivalent: preprocessor directive]
//|         if (setsockopt(s, IPPROTO_IPV6, IPV6_TCLASS, (void const*)&tos, sizeof(tos)) == -1)
//|         {
// SAFETY: tos is a live i32 and s is the caller's socket descriptor.
if unsafe { libc::setsockopt(s, libc::IPPROTO_IPV6, libc::IPV6_TCLASS, &tos as *const i32 as *const c_void, std::mem::size_of_val(&tos) as libc::socklen_t) } == -1 {
//|             tr_logAddDebug(fmt::format("Can't set IPv6 QoS '{}': {}", tos, tr_net_strerror(sockerrno)));
// [deviation: net.002]
tr_logAddDebug!(bformat!("Can't set IPv6 QoS '{}': {}", tos, B(&tr_net_strerror(sockerrno!()))));
//|         }
}
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
}
//|     else
//|     {
else {
//|         /* program should never reach here! */
//|         tr_logAddDebug("Something goes wrong while setting TOS/Traffic-Class");
tr_logAddDebug!(b"Something goes wrong while setting TOS/Traffic-Class".to_vec());
//|     }
}
//| }
}
//|
//| void tr_netSetCongestionControl([[maybe_unused]] tr_socket_t s, [[maybe_unused]] char const* algorithm)
//| {
pub fn tr_netSetCongestionControl(s: tr_socket_t, algorithm: *const c_char) {
//| #ifdef TCP_CONGESTION
// [no-equivalent: preprocessor directive]
//|
//|     if (setsockopt(s, IPPROTO_TCP, TCP_CONGESTION, (void const*)algorithm, strlen(algorithm) + 1) == -1)
//|     {
// SAFETY: algorithm is a NUL-terminated string, and its length plus the terminator is passed.
if unsafe { libc::setsockopt(s, libc::IPPROTO_TCP, libc::TCP_CONGESTION, algorithm as *const c_void, (libc::strlen(algorithm).wrapping_add(1)) as libc::socklen_t) } == -1 {
//|         tr_logAddDebug(fmt::format("Can't set congestion control algorithm '{}': {}", algorithm, tr_net_strerror(sockerrno)));
// SAFETY: algorithm is a NUL-terminated string.
// [deviation: net.003]
tr_logAddDebug!(bformat!("Can't set congestion control algorithm '{}': {}", B(unsafe { cstr_to_sv(algorithm) }), B(&tr_net_strerror(sockerrno!()))));
//|     }
}
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| tr_socket_t createSocket(int domain, int type)
//| {
fn createSocket(domain: i32, r#type: i32) -> tr_socket_t {
//|     auto const sockfd = socket(domain, type, 0);
// SAFETY: socket() takes two plain integers and has no memory preconditions.
let sockfd = unsafe { libc::socket(domain, r#type, 0) };
//|     if (!is_valid_socket(sockfd))
//|     {
if !is_valid_socket(sockfd) {
//|         if (sockerrno != EAFNOSUPPORT)
//|         {
if sockerrno!() != libc::EAFNOSUPPORT {
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't create socket: {error} ({error_code})")),
//|                     fmt::arg("error", tr_net_strerror(sockerrno)),
//|                     fmt::arg("error_code", sockerrno)));
// [deviation: net.004]
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't create socket: {error} ({error_code})"), &[("error", &B(&tr_net_strerror(sockerrno!())) as &dyn std::fmt::Display), ("error_code", &sockerrno!() as &dyn std::fmt::Display)]));
//|         }
}
//|
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     if (evutil_make_socket_nonblocking(sockfd) == -1)
//|     {
// SAFETY: sockfd is the descriptor socket() just returned, and it is open.
if unsafe { evutil_make_socket_nonblocking(sockfd) } == -1 {
//|         tr_net_close_socket(sockfd);
tr_net_close_socket(sockfd);
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     if (static bool buf_logged = false; !buf_logged)
//|     {
{
static buf_logged: Global<bool> = Global::new(|| false);
// SAFETY: the flag is only touched by this function, as in upstream.
if !*unsafe { buf_logged.get() } {
//|         int i = 0;
let mut i: i32 = 0;
//|         socklen_t size = sizeof(i);
let mut size: libc::socklen_t = std::mem::size_of_val(&i) as libc::socklen_t;
//|
//|         if (getsockopt(sockfd, SOL_SOCKET, SO_SNDBUF, reinterpret_cast<char*>(&i), &size) != -1)
//|         {
// SAFETY: sockfd is open, and i and size are live locals of the sizes passed.
if unsafe { libc::getsockopt(sockfd, libc::SOL_SOCKET, libc::SO_SNDBUF, &mut i as *mut i32 as *mut c_void, &mut size) } != -1 {
//|             tr_logAddTrace(fmt::format("SO_SNDBUF size is {}", i));
// [deviation: net.005]
tr_logAddTrace!(bformat!("SO_SNDBUF size is {}", i));
//|         }
}
//|
//|         i = 0;
i = 0;
//|         size = sizeof(i);
size = std::mem::size_of_val(&i) as libc::socklen_t;
//|
//|         if (getsockopt(sockfd, SOL_SOCKET, SO_RCVBUF, reinterpret_cast<char*>(&i), &size) != -1)
//|         {
// SAFETY: sockfd is open, and i and size are live locals of the sizes passed.
if unsafe { libc::getsockopt(sockfd, libc::SOL_SOCKET, libc::SO_RCVBUF, &mut i as *mut i32 as *mut c_void, &mut size) } != -1 {
//|             tr_logAddTrace(fmt::format("SO_RCVBUF size is {}", i));
// [deviation: net.006]
tr_logAddTrace!(bformat!("SO_RCVBUF size is {}", i));
//|         }
}
//|
//|         buf_logged = true;
// SAFETY: the flag is only touched by this function, as in upstream.
*unsafe { buf_logged.get() } = true;
//|     }
} }
//|
//|     return sockfd;
return sockfd;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_socket_t tr_net_open_peer_socket(tr_session* session, tr_socket_address const& socket_address, bool client_is_seed)
//| {
pub fn tr_net_open_peer_socket(session: &mut tr_session, socket_address: &tr_socket_address, client_is_seed: bool) -> tr_socket_t {
//|     auto const& [addr, port] = socket_address;
let (addr, port) = (&socket_address.address_, &socket_address.port_);
//|
//|     TR_ASSERT(addr.is_valid());
TR_ASSERT!(addr.is_valid__2());
//|
//|     if (!session->allowsTCP() || !socket_address.is_valid())
//|     {
if !session.allowsTCP() || !socket_address.is_valid() {
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     auto const s = createSocket(tr_ip_protocol_to_af(addr.type), SOCK_STREAM);
let s = createSocket(tr_ip_protocol_to_af(addr.r#type), libc::SOCK_STREAM);
//|     if (!is_valid_socket(s))
//|     {
if !is_valid_socket(s) {
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     // seeds don't need a big read buffer, so make it smaller
//|     if (client_is_seed)
//|     {
if client_is_seed {
//|         int n = 8192;
let mut n: i32 = 8192;
//|
//|         if (setsockopt(s, SOL_SOCKET, SO_RCVBUF, reinterpret_cast<char const*>(&n), sizeof(n)) == -1)
//|         {
// SAFETY: s is an open socket and n is a live local of the size passed.
if unsafe { libc::setsockopt(s, libc::SOL_SOCKET, libc::SO_RCVBUF, &n as *const i32 as *const c_void, std::mem::size_of_val(&n) as libc::socklen_t) } == -1 {
//|             tr_logAddDebug(fmt::format("Unable to set SO_RCVBUF on socket {}: {}", s, tr_net_strerror(sockerrno)));
// [deviation: net.007]
tr_logAddDebug!(bformat!("Unable to set SO_RCVBUF on socket {}: {}", s, B(&tr_net_strerror(sockerrno!()))));
//|         }
}
//|     }
}
//|
//|     auto const [sock, addrlen] = socket_address.to_sockaddr();
let (sock, addrlen) = socket_address.to_sockaddr__2();
//|
//|     // set source address
//|     auto const source_addr = session->bind_address(addr.type);
let source_addr = session.bind_address(addr.r#type);
//|     auto const [source_sock, sourcelen] = tr_socket_address::to_sockaddr(source_addr, {});
let (source_sock, sourcelen) = tr_socket_address::to_sockaddr(&source_addr, tr_port::new());
//|
//|     if (bind(s, reinterpret_cast<sockaddr const*>(&source_sock), sourcelen) == -1)
//|     {
// SAFETY: s is an open socket; source_sock holds sourcelen bytes of a valid sockaddr.
if unsafe { libc::bind(s, &source_sock as *const libc::sockaddr_storage as *const libc::sockaddr, sourcelen) } == -1 {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't set source address {address} on {socket}: {error} ({error_code})")),
//|                 fmt::arg("address", source_addr.display_name()),
//|                 fmt::arg("socket", s),
//|                 fmt::arg("error", tr_net_strerror(sockerrno)),
//|                 fmt::arg("error_code", sockerrno)));
// [deviation: net.008]
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't set source address {address} on {socket}: {error} ({error_code})"), &[("address", &B(&source_addr.display_name__2()) as &dyn std::fmt::Display), ("socket", &s as &dyn std::fmt::Display), ("error", &B(&tr_net_strerror(sockerrno!())) as &dyn std::fmt::Display), ("error_code", &sockerrno!() as &dyn std::fmt::Display)]));
//|         tr_net_close_socket(s);
tr_net_close_socket(s);
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     if (connect(s, reinterpret_cast<sockaddr const*>(&sock), addrlen) == -1 &&
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|         sockerrno != WSAEWOULDBLOCK &&
//| #endif
// [no-equivalent: preprocessor directive]
//|         sockerrno != EINPROGRESS)
//|     {
// SAFETY: s is an open socket; sock holds addrlen bytes of a valid sockaddr.
if unsafe { libc::connect(s, &sock as *const libc::sockaddr_storage as *const libc::sockaddr, addrlen) } == -1 && sockerrno!() != libc::EINPROGRESS {
//|         if (auto const tmperrno = sockerrno;
//|             (tmperrno != ECONNREFUSED && tmperrno != ENETUNREACH && tmperrno != EHOSTUNREACH) || addr.is_ipv4())
//|         {
{ let tmperrno = sockerrno!(); if (tmperrno != libc::ECONNREFUSED && tmperrno != libc::ENETUNREACH && tmperrno != libc::EHOSTUNREACH) || addr.is_ipv4() {
//|             tr_logAddWarn(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't connect socket {socket} to {address}:{port}: {error} ({error_code})")),
//|                     fmt::arg("socket", s),
//|                     fmt::arg("address", addr.display_name()),
//|                     fmt::arg("port", port.host()),
//|                     fmt::arg("error", tr_net_strerror(tmperrno)),
//|                     fmt::arg("error_code", tmperrno)));
// [deviation: net.009]
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't connect socket {socket} to {address}:{port}: {error} ({error_code})"), &[("socket", &s as &dyn std::fmt::Display), ("address", &B(&addr.display_name__2()) as &dyn std::fmt::Display), ("port", &port.host() as &dyn std::fmt::Display), ("error", &B(&tr_net_strerror(tmperrno)) as &dyn std::fmt::Display), ("error_code", &tmperrno as &dyn std::fmt::Display)]));
//|         }
} }
//|
//|         tr_net_close_socket(s);
tr_net_close_socket(s);
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     tr_logAddTrace(fmt::format("New OUTGOING connection {} ({})", s, socket_address.display_name()));
// [deviation: net.010]
tr_logAddTrace!(bformat!("New OUTGOING connection {} ({})", s, B(&socket_address.display_name__2())));
//|
//|     return s;
return s;
//| }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| tr_socket_t tr_netBindTCPImpl(tr_address const& addr, tr_port port, bool suppress_msgs, int* err_out)
//| {
fn tr_netBindTCPImpl(addr: &tr_address, port: tr_port, suppress_msgs: bool, err_out: &mut i32) -> tr_socket_t {
//|     TR_ASSERT(addr.is_valid());
TR_ASSERT!(addr.is_valid__2());
//|
//|     auto const fd = socket(tr_ip_protocol_to_af(addr.type), SOCK_STREAM, 0);
// SAFETY: socket() takes plain integers and has no memory preconditions.
let fd = unsafe { libc::socket(tr_ip_protocol_to_af(addr.r#type), libc::SOCK_STREAM, 0) };
//|     if (!is_valid_socket(fd))
//|     {
if !is_valid_socket(fd) {
//|         *err_out = sockerrno;
*err_out = sockerrno!();
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     if (evutil_make_socket_nonblocking(fd) == -1)
//|     {
// SAFETY: fd is the descriptor socket() just returned, and it is open.
if unsafe { evutil_make_socket_nonblocking(fd) } == -1 {
//|         *err_out = sockerrno;
*err_out = sockerrno!();
//|         tr_net_close_socket(fd);
tr_net_close_socket(fd);
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     int optval = 1;
let mut optval: i32 = 1;
//|     (void)setsockopt(fd, SOL_SOCKET, SO_KEEPALIVE, reinterpret_cast<char const*>(&optval), sizeof(optval));
// SAFETY: fd is open, and optval is a live local of the size passed.
let _ = unsafe { libc::setsockopt(fd, libc::SOL_SOCKET, libc::SO_KEEPALIVE, &optval as *const i32 as *const c_void, std::mem::size_of_val(&optval) as libc::socklen_t) };
//|     (void)evutil_make_listen_socket_reuseable(fd);
// SAFETY: fd is an open socket.
let _ = unsafe { evutil_make_listen_socket_reuseable(fd) };
//|
//|     if (addr.is_ipv6() && tr_make_listen_socket_ipv6only(fd) == -1 &&
//|         sockerrno != ENOPROTOOPT) // if the kernel doesn't support it, ignore it
//|     {
if addr.is_ipv6() && tr_make_listen_socket_ipv6only(fd) == -1 && sockerrno!() != libc::ENOPROTOOPT {
//|         *err_out = sockerrno;
*err_out = sockerrno!();
//|         tr_net_close_socket(fd);
tr_net_close_socket(fd);
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     auto const [sock, addrlen] = tr_socket_address::to_sockaddr(addr, port);
let (sock, addrlen) = tr_socket_address::to_sockaddr(addr, port);
//|
//|     if (bind(fd, reinterpret_cast<sockaddr const*>(&sock), addrlen) == -1)
//|     {
// SAFETY: fd is an open socket; sock holds addrlen bytes of a valid sockaddr.
if unsafe { libc::bind(fd, &sock as *const libc::sockaddr_storage as *const libc::sockaddr, addrlen) } == -1 {
//|         int const err = sockerrno;
let err: i32 = sockerrno!();
//|
//|         if (!suppress_msgs)
//|         {
if !suppress_msgs {
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(
//|                         err == EADDRINUSE ?
//|                             _("Couldn't bind port {port} on {address}: {error} ({error_code}) -- Is another copy of Transmission already running?") :
//|                             _("Couldn't bind port {port} on {address}: {error} ({error_code})")),
//|                     fmt::arg("address", addr.display_name()),
//|                     fmt::arg("port", port.host()),
//|                     fmt::arg("error", tr_net_strerror(err)),
//|                     fmt::arg("error_code", err)));
// [deviation: net.011]
tr_logAddError!(shim::fmt_runtime(if err == libc::EADDRINUSE { __!(&b"Couldn't bind port {port} on {address}: {error} ({error_code}) -- Is another copy of Transmission already running?"[..]) } else { __!(&b"Couldn't bind port {port} on {address}: {error} ({error_code})"[..]) }, &[("address", &B(&addr.display_name__2()) as &dyn std::fmt::Display), ("port", &port.host() as &dyn std::fmt::Display), ("error", &B(&tr_net_strerror(err)) as &dyn std::fmt::Display), ("error_code", &err as &dyn std::fmt::Display)]));
//|         }
}
//|
//|         tr_net_close_socket(fd);
tr_net_close_socket(fd);
//|         *err_out = err;
*err_out = err;
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     if (!suppress_msgs)
//|     {
if !suppress_msgs {
//|         tr_logAddDebug(fmt::format("Bound socket {:d} to port {:d} on {:s}", fd, port.host(), addr.display_name()));
// [deviation: net.012]
tr_logAddDebug!(bformat!("Bound socket {} to port {} on {}", fd, port.host(), B(&addr.display_name__2())));
//|     }
}
//|
//| #ifdef TCP_FASTOPEN
// [no-equivalent: preprocessor directive]
//|
//| #ifndef SOL_TCP
// [no-equivalent-block: inactive configuration (SOL_TCP)]
//| #define SOL_TCP IPPROTO_TCP
// [no-equivalent: preprocessor directive]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     optval = 5;
optval = 5;
//|     (void)setsockopt(fd, SOL_TCP, TCP_FASTOPEN, reinterpret_cast<char const*>(&optval), sizeof(optval));
// SAFETY: fd is open, and optval is a live local of the size passed.
let _ = unsafe { libc::setsockopt(fd, libc::SOL_TCP, libc::TCP_FASTOPEN, &optval as *const i32 as *const c_void, std::mem::size_of_val(&optval) as libc::socklen_t) };
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     if (listen(fd, SOMAXCONN) == -1)
//| #else /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|     /* Listen queue backlog will be capped to the operating system's limit. */
//|     if (listen(fd, INT_MAX) == -1)
//| #endif /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|     {
// [deviation: net.022]
// SAFETY: fd is an open socket.
if unsafe { libc::listen(fd, libc::c_int::MAX) } == -1 {
//|         *err_out = sockerrno;
*err_out = sockerrno!();
//|         tr_net_close_socket(fd);
tr_net_close_socket(fd);
//|         return TR_BAD_SOCKET;
return TR_BAD_SOCKET;
//|     }
}
//|
//|     return fd;
return fd;
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_socket_t tr_netBindTCP(tr_address const& addr, tr_port port, bool suppress_msgs)
//| {
pub fn tr_netBindTCP(addr: &tr_address, port: tr_port, suppress_msgs: bool) -> tr_socket_t {
//|     int unused = 0;
let mut unused: i32 = 0;
//|     return tr_netBindTCPImpl(addr, port, suppress_msgs, &unused);
return tr_netBindTCPImpl(addr, port, suppress_msgs, &mut unused);
//| }
}
//|
//| std::optional<std::pair<tr_socket_address, tr_socket_t>> tr_netAccept(tr_session* session, tr_socket_t listening_sockfd)
//| {
pub fn tr_netAccept(session: &mut tr_session, listening_sockfd: tr_socket_t) -> Option<(tr_socket_address, tr_socket_t)> {
//|     TR_ASSERT(session != nullptr);
TR_ASSERT!((session as *const tr_session) != std::ptr::null());
//|
//|     // accept the incoming connection
//|     auto sock = sockaddr_storage{};
// SAFETY: sockaddr_storage is plain data, and all-zero is a valid value of it.
let mut sock: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     socklen_t len = sizeof(struct sockaddr_storage);
let mut len: libc::socklen_t = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
//|     auto const sockfd = accept(listening_sockfd, reinterpret_cast<sockaddr*>(&sock), &len);
// SAFETY: sock and len are live locals of the sizes passed; listening_sockfd is the caller's socket.
let sockfd = unsafe { libc::accept(listening_sockfd, &mut sock as *mut libc::sockaddr_storage as *mut libc::sockaddr, &mut len) };
//|     if (!is_valid_socket(sockfd))
//|     {
if !is_valid_socket(sockfd) {
//|         return {};
return None;
//|     }
}
//|
//|     // get the address and port,
//|     // make the socket unblocking,
//|     // and confirm we don't have too many peers
//|     auto const addrport = tr_socket_address::from_sockaddr(reinterpret_cast<struct sockaddr*>(&sock));
// [deviation: net.024]
// SAFETY: sock is a live local sockaddr_storage, so it is a valid sockaddr for the call.
let addrport = unsafe { tr_socket_address::from_sockaddr(&sock as *const libc::sockaddr_storage as *const libc::sockaddr) };
//|     if (!addrport || evutil_make_socket_nonblocking(sockfd) == -1 || tr_peer_socket::limit_reached(session))
//|     {
// SAFETY: sockfd is the descriptor accept() just returned, and it is open.
if addrport.is_none() || unsafe { evutil_make_socket_nonblocking(sockfd) } == -1 || tr_peer_socket::limit_reached(session) {
//|         tr_net_close_socket(sockfd);
tr_net_close_socket(sockfd);
//|         return {};
return None;
//|     }
}
//|
//|     return std::pair{ *addrport, sockfd };
return Some((addrport.unwrap(), sockfd));
//| }
}
//|
//| void tr_net_close_socket(tr_socket_t sockfd)
//| {
pub fn tr_net_close_socket(sockfd: tr_socket_t) {
//|     evutil_closesocket(sockfd);
// SAFETY: sockfd is a descriptor handed to us by the caller; evutil_closesocket closes it once.
unsafe { evutil_closesocket(sockfd); }
//| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace is_valid_for_peers_helpers
//| {
mod is_valid_for_peers_helpers {
use super::*;
//|
//| /* isMartianAddr was written by Juliusz Chroboczek,
//|    and is covered under the same license as third-party/dht/dht.c. */
//| [[nodiscard]] auto is_martian_addr(tr_address const& addr, tr_peer_from from)
//| {
pub fn is_martian_addr(addr: &tr_address, from: tr_peer_from) -> bool {
//|     auto const loopback_allowed = from == TR_PEER_FROM_INCOMING || from == TR_PEER_FROM_LPD || from == TR_PEER_FROM_RESUME;
let loopback_allowed = from == TR_PEER_FROM_INCOMING || from == TR_PEER_FROM_LPD || from == TR_PEER_FROM_RESUME;
//|     return addr.is_ipv4_current_network() || addr.is_ipv6_unspecified() ||
//|         (!loopback_allowed && (addr.is_ipv4_loopback() || addr.is_ipv6_loopback())) || addr.is_ipv4_multicast() ||
//|         addr.is_ipv6_multicast();
return addr.is_ipv4_current_network() || addr.is_ipv6_unspecified() || (!loopback_allowed && (addr.is_ipv4_loopback() || addr.is_ipv6_loopback())) || addr.is_ipv4_multicast() || addr.is_ipv6_multicast();
//| }
}
//|
//| } // namespace is_valid_for_peers_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // --- tr_port
//|
//| std::pair<tr_port, std::byte const*> tr_port::from_compact(std::byte const* compact) noexcept
//| {
impl tr_port {
pub fn from_compact(mut compact: *const u8) -> (tr_port, *const u8) {
//|     static auto constexpr PortLen = size_t{ 2 };
const PortLen: usize = 2;
//|
//|     static_assert(PortLen == sizeof(uint16_t));
const _: () = assert!(PortLen == std::mem::size_of::<u16>());
//|     auto nport = uint16_t{};
let mut nport: u16 = 0;
//|     std::copy_n(compact, PortLen, reinterpret_cast<std::byte*>(&nport));
// SAFETY: compact points at two readable bytes, and nport is a live u16 with room for them.
unsafe { shim::copy_n(shim::slice_from_raw_parts(compact, PortLen), PortLen, &mut nport as *mut u16 as *mut u8) };
//|     compact += PortLen;
// SAFETY: compact points into the caller's buffer, which holds the two port bytes just read.
compact = unsafe { compact.add(PortLen) };
//|
//|     return std::make_pair(tr_port::from_network(nport), compact);
return (tr_port::from_network(nport), compact);
//| }
} }
//|
//| // --- tr_address
//|
//| std::optional<tr_address> tr_address::from_string(std::string_view address_sv)
//| {
impl tr_address {
pub fn from_string(address_sv: &[u8]) -> Option<tr_address> {
//|     auto const address_sz = tr_strbuf<char, TrAddrStrlen>{ address_sv };
let address_sz = tr_strbuf::<u8, { TrAddrStrlen as usize }>::new__2((address_sv,));
//|
//|     auto ss = sockaddr_storage{};
// SAFETY: sockaddr_storage is plain data, and all-zero is a valid value of it.
let mut ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto sslen = int{ sizeof(ss) };
let mut sslen: i32 = std::mem::size_of_val(&ss) as i32;
//|     if (evutil_parse_sockaddr_port(address_sz, reinterpret_cast<sockaddr*>(&ss), &sslen) != 0)
//|     {
// [deviation: net.019]
// SAFETY: address_sz is NUL-terminated, and ss and sslen are live locals sized as the call expects.
if unsafe { evutil_parse_sockaddr_port(address_sz.operator_auto() as *const c_char, &mut ss as *mut libc::sockaddr_storage as *mut tr_libevent_sys::sockaddr, &mut sslen) } != 0 {
//|         return {};
return None;
//|     }
}
//|
//|     auto addr = tr_address{};
let mut addr = tr_address::new();
//|     switch (ss.ss_family)
//|     {
match ss.ss_family as i32 {
//|     case AF_INET:
libc::AF_INET => {
//|         addr.addr.addr4 = reinterpret_cast<sockaddr_in*>(&ss)->sin_addr;
// SAFETY: ss holds a sockaddr_in written by the parser, so the view is in bounds.
addr.addr.addr4 = unsafe { (*(&ss as *const libc::sockaddr_storage as *const libc::sockaddr_in)).sin_addr };
//|         addr.type = TR_AF_INET;
addr.r#type = TR_AF_INET;
//|         return addr;
return Some(addr);
}
//|
//|     case AF_INET6:
libc::AF_INET6 => {
//|         addr.addr.addr6 = reinterpret_cast<sockaddr_in6*>(&ss)->sin6_addr;
// SAFETY: ss holds a sockaddr_in6 written by the parser, so the view is in bounds.
addr.addr.addr6 = unsafe { (*(&ss as *const libc::sockaddr_storage as *const libc::sockaddr_in6)).sin6_addr };
//|         addr.type = TR_AF_INET6;
addr.r#type = TR_AF_INET6;
//|         return addr;
return Some(addr);
}
//|
//|     default:
_ => {
//|         return {};
return None;
}
//|     }
}
//| }
} }
//|
//| std::string_view tr_address::display_name(char* out, size_t outlen) const
//| {
impl tr_address {
pub fn display_name(&self, out: *mut u8, outlen: usize) -> &[u8] {
//|     TR_ASSERT(is_valid());
TR_ASSERT!(self.is_valid__2());
//|     if (auto* name = evutil_inet_ntop(tr_ip_protocol_to_af(type), &addr, out, outlen))
//|     {
{
// SAFETY: out is a buffer of outlen bytes from the caller, and the family comes from a valid address.
let name = unsafe { evutil_inet_ntop(tr_ip_protocol_to_af(self.r#type), &self.addr as *const _ as *const c_void, out as *mut c_char, outlen) };
if !name.is_null() {
//|         return name;
// SAFETY: evutil_inet_ntop returned a NUL-terminated string in the caller's buffer.
return unsafe { cstr_to_sv(name) };
//|     }
} }
//|     return "Invalid address"sv;
return sv!("Invalid address");
//| }
} }
//|
//| [[nodiscard]] std::string tr_address::display_name() const
//| {
impl tr_address {
pub fn display_name__2(&self) -> Vec<u8> {
//|     auto buf = std::array<char, std::max(INET_ADDRSTRLEN, INET6_ADDRSTRLEN)>{};
let mut buf = [0u8; if shim::sys::INET_ADDRSTRLEN as usize > shim::sys::INET6_ADDRSTRLEN as usize { shim::sys::INET_ADDRSTRLEN as usize } else { shim::sys::INET6_ADDRSTRLEN as usize }];
//|     return std::string{ display_name(std::data(buf), std::size(buf)) };
return self.display_name(buf.as_mut_ptr(), buf.len()).to_vec();
//| }
} }
//|
//| std::pair<tr_address, std::byte const*> tr_address::from_compact_ipv4(std::byte const* compact) noexcept
//| {
impl tr_address {
pub fn from_compact_ipv4(mut compact: *const u8) -> (tr_address, *const u8) {
//|     static auto constexpr Addr4Len = tr_address::CompactAddrBytes[TR_AF_INET];
const Addr4Len: u32 = tr_address::CompactAddrBytes[TR_AF_INET.0 as usize];
//|
//|     auto address = tr_address{};
let mut address = tr_address::new();
//|     static_assert(sizeof(address.addr.addr4) == Addr4Len);
const _: () = assert!(std::mem::size_of::<libc::in_addr>() == Addr4Len as usize);
//|     address.type = TR_AF_INET;
address.r#type = TR_AF_INET;
//|     std::copy_n(compact, Addr4Len, reinterpret_cast<std::byte*>(&address.addr));
// SAFETY: compact holds Addr4Len readable bytes, and address.addr is a live 4-byte union field.
unsafe { shim::copy_n(shim::slice_from_raw_parts(compact, Addr4Len as usize), Addr4Len as usize, &mut address.addr as *mut _ as *mut u8) };
//|     compact += Addr4Len;
// SAFETY: compact points into the caller's buffer, which holds the address bytes just read.
compact = unsafe { compact.add(Addr4Len as usize) };
//|
//|     return { address, compact };
return (address, compact);
//| }
} }
//|
//| std::pair<tr_address, std::byte const*> tr_address::from_compact_ipv6(std::byte const* compact) noexcept
//| {
impl tr_address {
pub fn from_compact_ipv6(mut compact: *const u8) -> (tr_address, *const u8) {
//|     static auto constexpr Addr6Len = tr_address::CompactAddrBytes[TR_AF_INET6];
const Addr6Len: u32 = tr_address::CompactAddrBytes[TR_AF_INET6.0 as usize];
//|
//|     auto address = tr_address{};
let mut address = tr_address::new();
//|     address.type = TR_AF_INET6;
address.r#type = TR_AF_INET6;
//|     std::copy_n(compact, Addr6Len, reinterpret_cast<std::byte*>(&address.addr.addr6.s6_addr));
// SAFETY: compact holds Addr6Len readable bytes, and s6_addr is a live 16-byte array.
unsafe { shim::copy_n(shim::slice_from_raw_parts(compact, Addr6Len as usize), Addr6Len as usize, address.addr.addr6.s6_addr.as_mut_ptr()) };
//|     compact += Addr6Len;
// SAFETY: compact points into the caller's buffer, which holds the address bytes just read.
compact = unsafe { compact.add(Addr6Len as usize) };
//|
//|     return { address, compact };
return (address, compact);
//| }
} }
//|
//| std::optional<unsigned> tr_address::to_interface_index() const noexcept
//| {
impl tr_address {
pub fn to_interface_index(&self) -> Option<u32> {
//|     if (!is_valid())
//|     {
if !self.is_valid__2() {
//|         tr_logAddDebug("Invalid target address to find interface index");
tr_logAddDebug!(b"Invalid target address to find interface index".to_vec());
//|         return {};
return None;
//|     }
}
//|
//|     tr_logAddDebug(fmt::format("Find interface index for {}", display_name()));
// [deviation: net.013]
tr_logAddDebug!(bformat!("Find interface index for {}", B(&self.display_name__2())));
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     auto p_addresses = std::unique_ptr<void, void (*)(void*)>{ nullptr, operator delete };
//|
//|     // The recommended method of calling the GetAdaptersAddresses function is to
//|     // pre-allocate a 15KB working buffer pointed to by the AdapterAddresses parameter.
//|     // On typical computers, this dramatically reduces the chances that the
//|     // GetAdaptersAddresses function returns ERROR_BUFFER_OVERFLOW, which would require
//|     // calling GetAdaptersAddresses function multiple times.
//|     // https://learn.microsoft.com/en-us/windows/win32/api/iphlpapi/nf-iphlpapi-getadaptersaddresses
//|     for (auto p_addresses_size = ULONG{ 15000 } /* 15KB */;;)
//|     {
//|         p_addresses.reset(operator new(p_addresses_size, std::nothrow));
//|         if (!p_addresses)
//|         {
//|             tr_logAddDebug("Could not allocate memory for interface list");
//|             return {};
//|         }
//|
//|         if (auto ret = GetAdaptersAddresses(
//|                 AF_UNSPEC,
//|                 GAA_FLAG_SKIP_FRIENDLY_NAME,
//|                 nullptr,
//|                 reinterpret_cast<PIP_ADAPTER_ADDRESSES>(p_addresses.get()),
//|                 &p_addresses_size);
//|             ret != ERROR_BUFFER_OVERFLOW)
//|         {
//|             if (ret != ERROR_SUCCESS)
//|             {
//|                 tr_logAddDebug(fmt::format("Failed to retrieve interface list: {} ({})", ret, tr_win32_format_message(ret)));
//|                 return {};
//|             }
//|             break;
//|         }
//|     }
//|
//|     for (auto const* cur = reinterpret_cast<PIP_ADAPTER_ADDRESSES>(p_addresses.get()); cur != nullptr; cur = cur->Next)
//|     {
//|         if (cur->OperStatus != IfOperStatusUp)
//|         {
//|             continue;
//|         }
//|
//|         for (auto const* sa_p = cur->FirstUnicastAddress; sa_p != nullptr; sa_p = sa_p->Next)
//|         {
//|             if (auto if_addr = tr_socket_address::from_sockaddr(sa_p->Address.lpSockaddr);
//|                 if_addr && if_addr->address() == *this)
//|             {
//|                 auto const ret = type == TR_AF_INET ? cur->IfIndex : cur->Ipv6IfIndex;
//|                 tr_logAddDebug(fmt::format("Found interface index for {}: {}", display_name(), ret));
//|                 return ret;
//|             }
//|         }
//|     }
//| #else
// [no-equivalent: preprocessor directive]
//|     struct ifaddrs* ifa = nullptr;
let mut ifa: *mut libc::ifaddrs = std::ptr::null_mut();
//|     if (getifaddrs(&ifa) != 0)
//|     {
// SAFETY: ifa is a local out-pointer that getifaddrs() fills in.
if unsafe { libc::getifaddrs(&mut ifa) } != 0 {
//|         auto err = errno;
let err: i32 = errno();
//|         tr_logAddDebug(fmt::format("Failed to retrieve interface list: {} ({})", err, tr_strerror(err)));
// SAFETY: tr_strerror returns a NUL-terminated message string.
// [deviation: net.014]
tr_logAddDebug!(bformat!("Failed to retrieve interface list: {} ({})", err, B(unsafe { cstr_to_sv(tr_strerror(err)) })));
//|         return {};
return None;
//|     }
}
//|     auto const ifa_uniq = std::unique_ptr<ifaddrs, void (*)(struct ifaddrs*)>{ ifa, freeifaddrs };
struct ifaddrs_unique_ptr(*mut libc::ifaddrs);
impl Drop for ifaddrs_unique_ptr {
fn drop(&mut self) {
// SAFETY: self.0 is the list getifaddrs() allocated, and only this guard frees it.
unsafe { libc::freeifaddrs(self.0) };
}
}
let ifa_uniq = ifaddrs_unique_ptr(ifa);
//|
//|     for (; ifa != nullptr; ifa = ifa->ifa_next)
//|     {
{ while ifa != std::ptr::null_mut() { 'cont: {
//|         if (ifa->ifa_addr == nullptr || (ifa->ifa_flags & IFF_UP) == 0U)
//|         {
// SAFETY: ifa is a live node of the getifaddrs list.
if unsafe { (*ifa).ifa_addr.is_null() || ((*ifa).ifa_flags & libc::IFF_UP as u32) == 0 } {
//|             continue;
break 'cont;
//|         }
}
//|
//|         if (auto if_addr = tr_socket_address::from_sockaddr(ifa->ifa_addr); if_addr && if_addr->address() == *this)
//|         {
// [deviation: net.024]
// SAFETY: ifa is a live node of the getifaddrs list, and its address is a sockaddr.
{ let if_addr = unsafe { tr_socket_address::from_sockaddr((*ifa).ifa_addr) }; if if_addr.is_some() && if_addr.as_ref().unwrap().address().operator_eq(self) {
//|             auto const ret = if_nametoindex(ifa->ifa_name);
// SAFETY: ifa is a live node of the getifaddrs list, and ifa_name is NUL-terminated.
let ret = unsafe { libc::if_nametoindex((*ifa).ifa_name) };
//|             tr_logAddDebug(fmt::format("Found interface index for {}: {}", display_name(), ret));
// [deviation: net.015]
tr_logAddDebug!(bformat!("Found interface index for {}: {}", B(&self.display_name__2()), ret));
//|             return ret;
return Some(ret);
//|         }
} }
//|     }
}
// SAFETY: ifa is a live node of the getifaddrs list.
ifa = unsafe { (*ifa).ifa_next };
} }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     tr_logAddDebug(fmt::format("Could not find interface index for {}", display_name()));
// [deviation: net.016]
tr_logAddDebug!(bformat!("Could not find interface index for {}", B(&self.display_name__2())));
//|     return {};
return None;
//| }
} }
//|
//| int tr_address::compare(tr_address const& that) const noexcept // <=>
//| {
impl tr_address {
pub fn compare(&self, that: &tr_address) -> i32 {
//|     // IPv6 addresses are always "greater than" IPv4
//|     if (auto const val = tr_compare_3way(this->type, that.type); val != 0)
//|     {
{ let val = tr_compare_3way(&self.r#type, &that.r#type); if val != 0 {
//|         return val;
return val;
//|     }
} }
//|
//|     return this->is_ipv4() ? memcmp(&this->addr.addr4, &that.addr.addr4, sizeof(this->addr.addr4)) :
//|                              memcmp(&this->addr.addr6.s6_addr, &that.addr.addr6.s6_addr, sizeof(this->addr.addr6.s6_addr));
// SAFETY: both operands are live tr_address values, and each byte count is the size of the field compared.
return if self.is_ipv4() { unsafe { libc::memcmp(&self.addr.addr4 as *const _ as *const c_void, &that.addr.addr4 as *const _ as *const c_void, std::mem::size_of::<libc::in_addr>()) } } else { unsafe { libc::memcmp(self.addr.addr6.s6_addr.as_ptr() as *const c_void, that.addr.addr6.s6_addr.as_ptr() as *const c_void, std::mem::size_of_val(&self.addr.addr6.s6_addr)) } };
//| }
} }
//|
//| // https://en.wikipedia.org/wiki/Reserved_IP_addresses
//| //
//| // https://www.rfc-editor.org/rfc/rfc4291.html#section-2.4
//| // address type         Binary prefix        IPv6 notation   Section
//| // ------------         -------------        -------------   -------
//| // Unspecified          00...0  (128 bits)   ::/128          2.5.2
//| // Loopback             00...1  (128 bits)   ::1/128         2.5.3
//| // Multicast            11111111             FF00::/8        2.7
//| // Link-Local unicast   1111111010           FE80::/10       2.5.6
//| // Global Unicast       (everything else)
//| [[nodiscard]] bool tr_address::is_global_unicast() const noexcept
//| {
impl tr_address {
pub fn is_global_unicast(&self) -> bool {
//|     return !is_ipv4_current_network() && //
//|         !is_ipv4_10_private() && //
//|         !is_ipv4_carrier_grade_nat() && //
//|         !is_ipv4_loopback() && //
//|         !is_ipv4_link_local() && //
//|         !is_ipv4_172_private() && //
//|         !is_ipv4_ietf_protocol_assignment() && //
//|         !is_ipv4_test_net_1() && //
//|         !is_ipv4_6to4_relay() && //
//|         !is_ipv4_192_168_private() && //
//|         !is_ipv4_benchmark() && //
//|         !is_ipv4_test_net_2() && //
//|         !is_ipv4_test_net_3() && //
//|         !is_ipv4_multicast() && //
//|         !is_ipv4_mcast_test_net() && //
//|         !is_ipv4_reserved_class_e() && //
//|         !is_ipv4_limited_broadcast() && //
//|         !is_ipv6_unspecified() && //
//|         !is_ipv6_loopback() && //
//|         !is_ipv6_multicast() && //
//|         !is_ipv6_link_local();
return !self.is_ipv4_current_network() && !self.is_ipv4_10_private() && !self.is_ipv4_carrier_grade_nat() && !self.is_ipv4_loopback() && !self.is_ipv4_link_local() && !self.is_ipv4_172_private() && !self.is_ipv4_ietf_protocol_assignment() && !self.is_ipv4_test_net_1() && !self.is_ipv4_6to4_relay() && !self.is_ipv4_192_168_private() && !self.is_ipv4_benchmark() && !self.is_ipv4_test_net_2() && !self.is_ipv4_test_net_3() && !self.is_ipv4_multicast() && !self.is_ipv4_mcast_test_net() && !self.is_ipv4_reserved_class_e() && !self.is_ipv4_limited_broadcast() && !self.is_ipv6_unspecified() && !self.is_ipv6_loopback() && !self.is_ipv6_multicast() && !self.is_ipv6_link_local();
//| }
} }
//|
//| std::optional<tr_address> tr_address::from_ipv4_mapped() const noexcept
//| {
impl tr_address {
pub fn from_ipv4_mapped(&self) -> Option<tr_address> {
//|     if (!is_ipv6_ipv4_mapped())
//|     {
if !self.is_ipv6_ipv4_mapped() {
//|         return {};
return None;
//|     }
}
//|
//|     return from_compact_ipv4(reinterpret_cast<std::byte const*>(&addr.addr6.s6_addr) + 12).first;
// SAFETY: s6_addr holds 16 bytes and the offset 12 stays inside it.
return Some(tr_address::from_compact_ipv4(unsafe { self.addr.addr6.s6_addr.as_ptr().add(12) }).0);
//| }
} }
//|
//| // --- tr_socket_addrses
//|
//| std::string tr_socket_address::display_name(tr_address const& address, tr_port port) noexcept
//| {
impl tr_socket_address {
pub fn display_name(address: &tr_address, port: tr_port) -> Vec<u8> {
//|     return fmt::format(fmt::runtime(address.is_ipv6() ? "[{:s}]:{:d}" : "{:s}:{:d}"), address.display_name(), port.host());
// [deviation: net.017]
return if address.is_ipv6() { bformat!("[{}]:{}", B(&address.display_name__2()), port.host()) } else { bformat!("{}:{}", B(&address.display_name__2()), port.host()) };
//| }
} }
//|
//| bool tr_socket_address::is_valid_for_peers(tr_peer_from from) const noexcept
//| {
impl tr_socket_address {
pub fn is_valid_for_peers(&self, from: tr_peer_from) -> bool {
//|     using namespace is_valid_for_peers_helpers;
// [no-equivalent: using-directive]
//|
//|     return is_valid() && !std::empty(port_) && !address_.is_ipv6_link_local() && !address_.is_ipv6_ipv4_mapped() &&
//|         !is_martian_addr(address_, from);
return self.is_valid() && !self.port_.empty() && !self.address_.is_ipv6_link_local() && !self.address_.is_ipv6_ipv4_mapped() && !is_valid_for_peers_helpers::is_martian_addr(&self.address_, from);
//| }
} }
//|
//| std::optional<tr_socket_address> tr_socket_address::from_string(std::string_view sockaddr_sv)
//| {
impl tr_socket_address {
pub fn from_string(sockaddr_sv: &[u8]) -> Option<tr_socket_address> {
//|     auto ss = sockaddr_storage{};
// SAFETY: sockaddr_storage is plain data, and all-zero is a valid value of it.
let mut ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|     auto sslen = int{ sizeof(ss) };
let mut sslen: i32 = std::mem::size_of_val(&ss) as i32;
//|     if (evutil_parse_sockaddr_port(tr_strbuf<char, TrAddrStrlen>{ sockaddr_sv }, reinterpret_cast<sockaddr*>(&ss), &sslen) != 0)
//|     {
// [deviation: net.020]
// SAFETY: the strbuf holds a NUL-terminated copy of the input, and ss and sslen are sized as the call expects.
if unsafe { evutil_parse_sockaddr_port(tr_strbuf::<u8, { TrAddrStrlen as usize }>::new__2((sockaddr_sv,)).operator_auto() as *const c_char, &mut ss as *mut libc::sockaddr_storage as *mut tr_libevent_sys::sockaddr, &mut sslen) } != 0 {
//|         return {};
return None;
//|     }
}
//|
//|     return from_sockaddr(reinterpret_cast<struct sockaddr const*>(&ss));
// [deviation: net.024]
// SAFETY: ss is a live local sockaddr_storage, so it is a valid sockaddr for the call.
return unsafe { tr_socket_address::from_sockaddr(&ss as *const libc::sockaddr_storage as *const libc::sockaddr) };
//| }
} }
//|
//| std::optional<tr_socket_address> tr_socket_address::from_sockaddr(struct sockaddr const* from)
//| {
impl tr_socket_address {
// SAFETY: from is null or points at storage valid for the sockaddr family it names, as upstream's callers guarantee.
pub unsafe fn from_sockaddr(from: *const libc::sockaddr) -> Option<tr_socket_address> {
//|     if (from == nullptr)
//|     {
// [deviation: net.024]
if from.is_null() {
//|         return {};
return None;
//|     }
}
//|
//|     if (from->sa_family == AF_INET)
//|     {
// SAFETY: from is non-null and points at a sockaddr, whose family field is always valid to read.
if unsafe { (*from).sa_family as i32 } == libc::AF_INET {
//|         auto const* const sin = reinterpret_cast<struct sockaddr_in const*>(from);
let sin: *const libc::sockaddr_in = from as *const libc::sockaddr_in;
//|         auto addr = tr_address{};
let mut addr = tr_address::new();
//|         addr.type = TR_AF_INET;
addr.r#type = TR_AF_INET;
//|         addr.addr.addr4 = sin->sin_addr;
// SAFETY: the family says sockaddr_in, so sin points at a sockaddr_in.
addr.addr.addr4 = unsafe { (*sin).sin_addr };
//|         return tr_socket_address{ addr, tr_port::from_network(sin->sin_port) };
// SAFETY: the family says sockaddr_in, so sin points at a sockaddr_in.
return Some(tr_socket_address::new__2(&addr, tr_port::from_network(unsafe { (*sin).sin_port })));
//|     }
}
//|
//|     if (from->sa_family == AF_INET6)
//|     {
// SAFETY: from is non-null and points at a sockaddr, whose family field is always valid to read.
if unsafe { (*from).sa_family as i32 } == libc::AF_INET6 {
//|         auto const* const sin6 = reinterpret_cast<struct sockaddr_in6 const*>(from);
let sin6: *const libc::sockaddr_in6 = from as *const libc::sockaddr_in6;
//|         auto addr = tr_address{};
let mut addr = tr_address::new();
//|         addr.type = TR_AF_INET6;
addr.r#type = TR_AF_INET6;
//|         addr.addr.addr6 = sin6->sin6_addr;
// SAFETY: the family says sockaddr_in6, so sin6 points at a sockaddr_in6.
addr.addr.addr6 = unsafe { (*sin6).sin6_addr };
//|         return tr_socket_address{ addr, tr_port::from_network(sin6->sin6_port) };
// SAFETY: the family says sockaddr_in6, so sin6 points at a sockaddr_in6.
return Some(tr_socket_address::new__2(&addr, tr_port::from_network(unsafe { (*sin6).sin6_port })));
//|     }
}
//|
//|     tr_logAddDebug(fmt::format("Unsupported address family {:d}", from->sa_family));
// SAFETY: from is non-null and points at a sockaddr.
// [deviation: net.018]
tr_logAddDebug!(bformat!("Unsupported address family {}", unsafe { (*from).sa_family }));
//|     return {};
return None;
//| }
} }
//|
//| std::pair<sockaddr_storage, socklen_t> tr_socket_address::to_sockaddr(tr_address const& addr, tr_port port) noexcept
//| {
impl tr_socket_address {
pub fn to_sockaddr(addr: &tr_address, port: tr_port) -> (libc::sockaddr_storage, libc::socklen_t) {
//|     auto ss = sockaddr_storage{};
// SAFETY: sockaddr_storage is plain data, and all-zero is a valid value of it.
let mut ss: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
//|
//|     if (addr.is_ipv4())
//|     {
if addr.is_ipv4() {
//|         auto* const ss4 = reinterpret_cast<sockaddr_in*>(&ss);
let ss4: *mut libc::sockaddr_in = &mut ss as *mut libc::sockaddr_storage as *mut libc::sockaddr_in;
//|         ss4->sin_addr = addr.addr.addr4;
// SAFETY: ss is large enough to hold a sockaddr_in, and ss4 points into it.
unsafe { (*ss4).sin_addr = addr.addr.addr4 };
//|         ss4->sin_family = AF_INET;
// SAFETY: ss4 points into ss, which is large enough for a sockaddr_in.
unsafe { (*ss4).sin_family = libc::AF_INET as libc::sa_family_t };
//|         ss4->sin_port = port.network();
// SAFETY: ss4 points into ss, which is large enough for a sockaddr_in.
unsafe { (*ss4).sin_port = port.network() };
//|         return { ss, sizeof(sockaddr_in) };
return (ss, std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t);
//|     }
}
//|
//|     auto* const ss6 = reinterpret_cast<sockaddr_in6*>(&ss);
let ss6: *mut libc::sockaddr_in6 = &mut ss as *mut libc::sockaddr_storage as *mut libc::sockaddr_in6;
//|     ss6->sin6_addr = addr.addr.addr6;
// SAFETY: ss is large enough to hold a sockaddr_in6, and ss6 points into it.
unsafe { (*ss6).sin6_addr = addr.addr.addr6 };
//|     ss6->sin6_family = AF_INET6;
// SAFETY: ss6 points into ss, which is large enough for a sockaddr_in6.
unsafe { (*ss6).sin6_family = libc::AF_INET6 as libc::sa_family_t };
//|     ss6->sin6_flowinfo = 0;
// SAFETY: ss6 points into ss, which is large enough for a sockaddr_in6.
unsafe { (*ss6).sin6_flowinfo = 0 };
//|     ss6->sin6_port = port.network();
// SAFETY: ss6 points into ss, which is large enough for a sockaddr_in6.
unsafe { (*ss6).sin6_port = port.network() };
//|     return { ss, sizeof(sockaddr_in6) };
return (ss, std::mem::size_of::<libc::sockaddr_in6>() as libc::socklen_t);
//| }
} }
