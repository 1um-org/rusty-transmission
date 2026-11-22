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
    pub const fn from_host(hport: u16) -> tr_port {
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
    const fn new__2(hport: u16) -> Self {
        let this = Self { hport_: hport };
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
    // [deviation: net.025] the output is a growable Vec<u8> (the bytes are appended), not a raw output iterator
    // [deviation: net.025] the address is its four bytes in network order, not an in_addr
    pub fn to_compact_ipv4(out: &mut Vec<u8>, addr4: &[u8; 4]) {
//|         return std::copy_n(reinterpret_cast<std::byte const*>(&addr4.s_addr), sizeof(addr4.s_addr), out);
        out.extend_from_slice(addr4);
//|     }
} }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact_ipv6(OutputIt out, in6_addr const& addr6)
//|     {
impl tr_address {
    // [deviation: net.025]
    pub fn to_compact_ipv6(out: &mut Vec<u8>, addr6: &[u8; 16]) {
//|         return std::copy_n(reinterpret_cast<std::byte const*>(&addr6.s6_addr), sizeof(addr6.s6_addr), out);
        out.extend_from_slice(addr6);
//|     }
} }
//|
//|     template<typename OutputIt>
//|     OutputIt to_compact(OutputIt out) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_address {
    // [deviation: net.025]
    pub fn to_compact(&self, out: &mut Vec<u8>) {
//|         switch (type)
//|         {
        match self.r#type {
//|         case TR_AF_INET:
//|             return to_compact_ipv4(out, addr.addr4);
            TR_AF_INET => {
                tr_address::to_compact_ipv4(out, &self.v4_octets().unwrap_or([0; 4]))
            }
//|         case TR_AF_INET6:
//|             return to_compact_ipv6(out, addr.addr6);
            TR_AF_INET6 => {
                tr_address::to_compact_ipv6(out, &self.v6_octets().unwrap_or([0; 16]))
            }
//|         default:
//|             TR_ASSERT_MSG(false, "invalid address type");
            _ => {
                TR_ASSERT_MSG!(false, b"invalid address type");
//|             return out;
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 0);
//|     }
} }
//|
//|     // 10.0.0.0/8
//|     [[nodiscard]] constexpr bool is_ipv4_10_private() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_10_private(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 10U;
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 10);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 100 && (o[1] as u32 & 0xC0) == 64);
//|     }
} }
//|
//|     // 127.0.0.0/8
//|     [[nodiscard]] constexpr bool is_ipv4_loopback() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_loopback(&self) -> bool {
//|         return is_ipv4() && reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] == 127U;
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 127);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 169 && o[1] as u32 == 254);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 172 && (o[1] as u32 & 0xF0) == 16);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 192 && o[1] as u32 == 0 && o[2] as u32 == 0);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 192 && o[1] as u32 == 0 && o[2] as u32 == 2);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 192 && o[1] as u32 == 88 && o[2] as u32 == 99);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 192 && o[1] as u32 == 168);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 198 && (o[1] as u32 & 0xFE) == 18);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 198 && o[1] as u32 == 51 && o[2] as u32 == 100);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 203 && o[1] as u32 == 0 && o[2] as u32 == 113);
//|     }
} }
//|
//|     // 224.0.0.0/4
//|     [[nodiscard]] constexpr bool is_ipv4_multicast() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_multicast(&self) -> bool {
//|         return is_ipv4() && (reinterpret_cast<uint8_t const*>(&addr.addr4.s_addr)[0] & 0xF0U) == 224U;
        return self.v4_octets().is_some_and(|o| (o[0] as u32 & 0xF0) == 224);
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
        return self.v4_octets().is_some_and(|o| o[0] as u32 == 233 && o[1] as u32 == 252 && o[2] as u32 == 0);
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
        return !self.is_ipv4_limited_broadcast() && self.v4_octets().is_some_and(|o| (o[0] as u32 & 0xF0) == 240);
//|     }
} }
//|
//|     // 255.255.255.255/32
//|     [[nodiscard]] constexpr bool is_ipv4_limited_broadcast() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv4_limited_broadcast(&self) -> bool {
//|         return is_ipv4() && addr.addr4.s_addr == 0xFFFFFFFFU;
        return self.v4_octets() == Some([0xFF; 4]);
//|     }
} }
//|
//|     // ::/128
//|     [[nodiscard]] constexpr bool is_ipv6_unspecified() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_unspecified(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_UNSPECIFIED(&addr.addr6);
        return self.v6_octets().is_some_and(|a| a == [0u8; 16]);
//|     }
} }
//|
//|     // ::1/128
//|     [[nodiscard]] constexpr bool is_ipv6_loopback() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_loopback(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_LOOPBACK(&addr.addr6);
        return self.v6_octets().is_some_and(|a| a[..15] == [0u8; 15] && a[15] == 1);
//|     }
} }
//|
//|     // ::ffff:0:0/96
//|     [[nodiscard]] constexpr bool is_ipv6_ipv4_mapped() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_ipv4_mapped(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_V4MAPPED(&addr.addr6);
        return self.v6_octets().is_some_and(|a| a[..10] == [0u8; 10] && a[10] == 0xff && a[11] == 0xff);
//|     }
} }
//|
//|     // 2001::/32
//|     [[nodiscard]] constexpr bool is_ipv6_teredo() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_teredo(&self) -> bool {
//|         return is_ipv6() && reinterpret_cast<uint32_t const*>(&addr.addr6)[0] == htonl(0x20010000U);
        return self.v6_octets().is_some_and(|a| a[..4] == 0x2001_0000u32.to_be_bytes());
//|     }
} }
//|
//|     // 2002::/16
//|     [[nodiscard]] constexpr bool is_ipv6_6to4() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_6to4(&self) -> bool {
//|         return is_ipv6() && reinterpret_cast<uint16_t const*>(&addr.addr6)[0] == htons(0x2002U);
        return self.v6_octets().is_some_and(|a| a[..2] == 0x2002u16.to_be_bytes());
//|     }
} }
//|
//|     // fe80::/64 from fe80::/10
//|     [[nodiscard]] constexpr bool is_ipv6_link_local() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_link_local(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_LINKLOCAL(&addr.addr6);
        return self.v6_octets().is_some_and(|a| a[0] == 0xfe && (a[1] & 0xc0) == 0x80);
//|     }
} }
//|
//|     // ff00::/8
//|     [[nodiscard]] constexpr bool is_ipv6_multicast() const noexcept
//|     {
impl tr_address {
    pub fn is_ipv6_multicast(&self) -> bool {
//|         return is_ipv6() && IN6_IS_ADDR_MULTICAST(&addr.addr6);
        return self.v6_octets().is_some_and(|a| a[0] == 0xff);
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
// [deviation: net.030] the union is a private [u8; 16] (field `bytes` of struct tr_address below)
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
                return tr_address::from_v4_octets(libc::INADDR_ANY.to_ne_bytes());
            }
//|         case TR_AF_INET6:
//|             return tr_address{ TR_AF_INET6, { IN6ADDR_ANY_INIT } };
            TR_AF_INET6 => {
                return tr_address::from_v6_octets([0; 16]);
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
#[derive(Clone, Copy)]
pub struct tr_address {
    pub r#type: tr_address_type,
    bytes: [u8; 16],
}
// [deviation: net.030] the address is stored as a private [u8; 16] instead of the in6_addr/in_addr union: every
// constructor writes all 16 bytes (IPv4 in bytes 0-3, the rest zero); callers use the typed accessors below
impl tr_address {
    pub const fn new() -> Self {
        tr_address::set_bytes(NUM_TR_AF_INET_TYPES, [0; 16])
    }
    /// The one constructor: a type and all 16 address bytes (IPv4 in bytes 0-3).
    const fn set_bytes(r#type: tr_address_type, bytes: [u8; 16]) -> tr_address {
        tr_address { r#type, bytes }
    }
    /// The 16 stored bytes, whatever the type.
    fn raw_bytes(&self) -> [u8; 16] {
        self.bytes
    }
    /// An IPv4 address from its four bytes in network order.
    pub const fn from_v4_octets(o: [u8; 4]) -> tr_address {
        tr_address::set_bytes(TR_AF_INET, [o[0], o[1], o[2], o[3], 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
    }
    /// An IPv6 address from its 16 bytes in network order.
    pub const fn from_v6_octets(o: [u8; 16]) -> tr_address {
        tr_address::set_bytes(TR_AF_INET6, o)
    }
    /// The blocklist .bin decoder: any type byte and all 16 bytes, kept as read.
    pub(crate) fn from_bin_parts(type_byte: u8, bytes: [u8; 16]) -> tr_address {
        tr_address::set_bytes(tr_address_type(type_byte), bytes)
    }
    /// `memcmp`-style sign of an ordering.
    fn ordering_to_i32(o: std::cmp::Ordering) -> i32 {
        o as i32
    }
    /// The IPv4 address when `type` is TR_AF_INET (tr_lpd's ip_mreq needs an in_addr).
    pub(crate) fn v4_in_addr(&self) -> Option<libc::in_addr> {
        self.v4_octets().map(|o| libc::in_addr { s_addr: u32::from_ne_bytes(o) })
    }
    /// The four address bytes in memory (network) order when `type` is TR_AF_INET.
    pub fn v4_octets(&self) -> Option<[u8; 4]> {
        let b = self.raw_bytes();
        self.is_ipv4().then_some([b[0], b[1], b[2], b[3]])
    }
    /// The 16 address bytes in network order when `type` is TR_AF_INET6.
    pub fn v6_octets(&self) -> Option<[u8; 16]> {
        self.is_ipv6().then(|| self.raw_bytes())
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
            if val.is_ne() {
//|             return val;
                return val as i32;
//|         }
            } }
//|
//|         return tr_compare_3way(port_, that.port_);
        return tr_compare_3way(&self.port_, &that.port_) as i32;
//|     }
} }
//|
//|     // --- compact addr + port -- very common format used for peer exchange, dht, tracker announce responses
//|
//|     [[nodiscard]] static std::pair<tr_socket_address, std::byte const*> from_compact_ipv4(std::byte const* compact) noexcept
//|     {
impl tr_socket_address {
    // [deviation: net.026] reads from a slice and returns the rest of it; None (no read) when the input is too short
    pub fn from_compact_ipv4(mut compact: &[u8]) -> Option<(tr_socket_address, &[u8])> {
//|         auto socket_address = tr_socket_address{};
        let mut socket_address = tr_socket_address::new();
//|         std::tie(socket_address.address_, compact) = tr_address::from_compact_ipv4(compact);
        (socket_address.address_, compact) = tr_address::from_compact_ipv4(compact)?;
//|         std::tie(socket_address.port_, compact) = tr_port::from_compact(compact);
        (socket_address.port_, compact) = tr_port::from_compact(compact)?;
//|         return { socket_address, compact };
        return Some((socket_address, compact));
//|     }
} }
//|
//|     [[nodiscard]] static std::pair<tr_socket_address, std::byte const*> from_compact_ipv6(std::byte const* compact) noexcept
//|     {
impl tr_socket_address {
    // [deviation: net.026] reads from a slice and returns the rest of it; None (no read) when the input is too short
    pub fn from_compact_ipv6(mut compact: &[u8]) -> Option<(tr_socket_address, &[u8])> {
//|         auto socket_address = tr_socket_address{};
        let mut socket_address = tr_socket_address::new();
//|         std::tie(socket_address.address_, compact) = tr_address::from_compact_ipv6(compact);
        (socket_address.address_, compact) = tr_address::from_compact_ipv6(compact)?;
//|         std::tie(socket_address.port_, compact) = tr_port::from_compact(compact);
        (socket_address.port_, compact) = tr_port::from_compact(compact)?;
//|         return { socket_address, compact };
        return Some((socket_address, compact));
//|     }
} }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, tr_address const& addr, tr_port const port)
//|     {
impl tr_socket_address {
    // [deviation: net.025]
    pub fn to_compact(out: &mut Vec<u8>, addr: &tr_address, port: tr_port) {
//|         out = addr.to_compact(out);
        addr.to_compact(out);
//|
//|         auto const nport = port.network();
        let nport = port.network();
//|         return std::copy_n(reinterpret_cast<std::byte const*>(&nport), sizeof(nport), out);
        out.extend_from_slice(&nport.to_ne_bytes());
//|     }
} }
//|
//|     template<typename OutputIt>
//|     OutputIt to_compact(OutputIt out) const // NOLINT(modernize-use-nodiscard)
//|     {
impl tr_socket_address {
    // [deviation: net.025]
    pub fn to_compact__2(&self, out: &mut Vec<u8>) {
//|         return to_compact(out, address_, port_);
        tr_socket_address::to_compact(out, &self.address_, self.port_)
//|     }
} }
//|
//|     // --- compact sockaddr helpers
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, sockaddr const* saddr)
//|     {
// [deviation: net.024] no raw-sockaddr form: its only caller (the sockaddr_storage form below) reads the storage
// through tr_socket_address::from_storage
//|         if (auto socket_address = from_sockaddr(saddr); socket_address)
//|         {
//|             return socket_address->to_compact(out);
//|         }
//|
//|         return out;
//|     }
//|
//|     template<typename OutputIt>
//|     static OutputIt to_compact(OutputIt out, sockaddr_storage const* ss)
//|     {
impl tr_socket_address {
    // [deviation: net.025]
    pub fn to_compact__4(out: &mut Vec<u8>, ss: Option<&libc::sockaddr_storage>) {
//|         return to_compact(out, reinterpret_cast<sockaddr const*>(ss));
        // [deviation: net.024]
        if let Some(socket_address) = ss.and_then(tr_socket_address::from_storage) {
            socket_address.to_compact__2(out);
        }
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
                return addr.v4_octets().map_or(0, u32::from_ne_bytes) as usize;
            }
//|         case TR_AF_INET6:
//|             return IPv6Hasher({ reinterpret_cast<char const*>(addr.addr.addr6.s6_addr), sizeof(addr.addr.addr6.s6_addr) });
            TR_AF_INET6 => {
                // [gap: stl std::hash<std::string_view> (libstdc++ _Hash_bytes) over the addr6 bytes; hashed with DefaultHasher]
                let bytes: [u8; 16] = addr.v6_octets().unwrap_or([0; 16]);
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
// [no-equivalent: unused import of the libevent bindings; removed in RW-31f S2]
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
// RW-08: the socket and interface calls go through the sys_net wrappers
use crate::sys_net::{sys_accept, sys_bind, sys_close, sys_connect, sys_getifaddrs, sys_getsockopt_int, sys_if_nametoindex, sys_listen, sys_make_listen_socket_reuseable, sys_make_socket_nonblocking, sys_setsockopt, sys_setsockopt_bytes, sys_socket_type, CPlain};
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
return tr_strerror(err);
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
return sys_setsockopt(sock, libc::IPPROTO_IPV6, libc::IPV6_V6ONLY, &optval);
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
if sys_setsockopt(s, libc::IPPROTO_IP, libc::IP_TOS, &tos) == -1 {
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
if sys_setsockopt(s, libc::IPPROTO_IPV6, libc::IPV6_TCLASS, &tos) == -1 {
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
// [deviation: net.029] the algorithm is a &CStr (NUL-terminated by construction), not a raw char pointer
pub fn tr_netSetCongestionControl(s: tr_socket_t, algorithm: &std::ffi::CStr) {
//| #ifdef TCP_CONGESTION
// [no-equivalent: preprocessor directive]
//|
//|     if (setsockopt(s, IPPROTO_TCP, TCP_CONGESTION, (void const*)algorithm, strlen(algorithm) + 1) == -1)
//|     {
if sys_setsockopt_bytes(s, libc::IPPROTO_TCP, libc::TCP_CONGESTION, algorithm.to_bytes_with_nul()) == -1 {
//|         tr_logAddDebug(fmt::format("Can't set congestion control algorithm '{}': {}", algorithm, tr_net_strerror(sockerrno)));
// [deviation: net.003]
tr_logAddDebug!(bformat!("Can't set congestion control algorithm '{}': {}", B(algorithm.to_bytes()), B(&tr_net_strerror(sockerrno!()))));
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
let sockfd = sys_socket_type(domain, r#type);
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
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't create socket: {error} ({error_code})"), &[("error", &B(&tr_net_strerror(sockerrno!()))), ("error_code", &sockerrno!())]));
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
if sys_make_socket_nonblocking(sockfd) == -1 {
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
static buf_logged: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
if !buf_logged.load(std::sync::atomic::Ordering::Relaxed) {
//|         int i = 0;
let mut i: i32 = 0;
//|         socklen_t size = sizeof(i);
let mut size: libc::socklen_t = std::mem::size_of_val(&i) as libc::socklen_t;
//|
//|         if (getsockopt(sockfd, SOL_SOCKET, SO_SNDBUF, reinterpret_cast<char*>(&i), &size) != -1)
//|         {
if sys_getsockopt_int(sockfd, libc::SOL_SOCKET, libc::SO_SNDBUF, &mut i, &mut size) != -1 {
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
if sys_getsockopt_int(sockfd, libc::SOL_SOCKET, libc::SO_RCVBUF, &mut i, &mut size) != -1 {
//|             tr_logAddTrace(fmt::format("SO_RCVBUF size is {}", i));
// [deviation: net.006]
tr_logAddTrace!(bformat!("SO_RCVBUF size is {}", i));
//|         }
}
//|
//|         buf_logged = true;
buf_logged.store(true, std::sync::atomic::Ordering::Relaxed);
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
// [deviation: net.032] RW-19d: `&tr_session` (upstream `tr_session*`); the body only reads the session, so no whole-session `&mut` is formed
pub fn tr_net_open_peer_socket(session: &tr_session, socket_address: &tr_socket_address, client_is_seed: bool) -> tr_socket_t {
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
if sys_setsockopt(s, libc::SOL_SOCKET, libc::SO_RCVBUF, &n) == -1 {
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
if sys_bind(s, &source_sock, sourcelen) == -1 {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't set source address {address} on {socket}: {error} ({error_code})")),
//|                 fmt::arg("address", source_addr.display_name()),
//|                 fmt::arg("socket", s),
//|                 fmt::arg("error", tr_net_strerror(sockerrno)),
//|                 fmt::arg("error_code", sockerrno)));
// [deviation: net.008]
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't set source address {address} on {socket}: {error} ({error_code})"), &[("address", &B(&source_addr.display_name__2())), ("socket", &s), ("error", &B(&tr_net_strerror(sockerrno!()))), ("error_code", &sockerrno!())]));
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
if sys_connect(s, &sock, addrlen) == -1 && sockerrno!() != libc::EINPROGRESS {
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
tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't connect socket {socket} to {address}:{port}: {error} ({error_code})"), &[("socket", &s), ("address", &B(&addr.display_name__2())), ("port", &port.host()), ("error", &B(&tr_net_strerror(tmperrno))), ("error_code", &tmperrno)]));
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
let fd = sys_socket_type(tr_ip_protocol_to_af(addr.r#type), libc::SOCK_STREAM);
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
if sys_make_socket_nonblocking(fd) == -1 {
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
let _ = sys_setsockopt(fd, libc::SOL_SOCKET, libc::SO_KEEPALIVE, &optval);
//|     (void)evutil_make_listen_socket_reuseable(fd);
let _ = sys_make_listen_socket_reuseable(fd);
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
if sys_bind(fd, &sock, addrlen) == -1 {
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
tr_logAddError!(shim::fmt_runtime(if err == libc::EADDRINUSE { __!(&b"Couldn't bind port {port} on {address}: {error} ({error_code}) -- Is another copy of Transmission already running?"[..]) } else { __!(&b"Couldn't bind port {port} on {address}: {error} ({error_code})"[..]) }, &[("address", &B(&addr.display_name__2())), ("port", &port.host()), ("error", &B(&tr_net_strerror(err))), ("error_code", &err)]));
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
let _ = sys_setsockopt(fd, libc::SOL_TCP, libc::TCP_FASTOPEN, &optval);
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
if sys_listen(fd, libc::c_int::MAX) == -1 {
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
// [deviation: net.032] RW-19d: `&tr_session` (upstream `tr_session*`); the body only reads the session (limit_reached)
pub fn tr_netAccept(session: &tr_session, listening_sockfd: tr_socket_t) -> Option<(tr_socket_address, tr_socket_t)> {
//|     TR_ASSERT(session != nullptr);
TR_ASSERT!((session as *const tr_session) != std::ptr::null());
//|
//|     // accept the incoming connection
//|     auto sock = sockaddr_storage{};
let mut sock: libc::sockaddr_storage = CPlain::zeroed();
//|     socklen_t len = sizeof(struct sockaddr_storage);
let mut len: libc::socklen_t = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
//|     auto const sockfd = accept(listening_sockfd, reinterpret_cast<sockaddr*>(&sock), &len);
let sockfd = sys_accept(listening_sockfd, &mut sock, &mut len);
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
let addrport = tr_socket_address::from_storage(&sock);
//|     if (!addrport || evutil_make_socket_nonblocking(sockfd) == -1 || tr_peer_socket::limit_reached(session))
//|     {
if addrport.is_none() || sys_make_socket_nonblocking(sockfd) == -1 || tr_peer_socket::limit_reached(session) {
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
sys_close(sockfd);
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
// [deviation: net.026]
pub fn from_compact(mut compact: &[u8]) -> Option<(tr_port, &[u8])> {
//|     static auto constexpr PortLen = size_t{ 2 };
const PortLen: usize = 2;
//|
//|     static_assert(PortLen == sizeof(uint16_t));
const _: () = assert!(PortLen == std::mem::size_of::<u16>());
//|     auto nport = uint16_t{};
let nport: u16;
//|     std::copy_n(compact, PortLen, reinterpret_cast<std::byte*>(&nport));
let (head, rest) = compact.split_first_chunk::<PortLen>()?;
nport = u16::from_ne_bytes(*head);
//|     compact += PortLen;
compact = rest;
//|
//|     return std::make_pair(tr_port::from_network(nport), compact);
return Some((tr_port::from_network(nport), compact));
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
// [deviation: net.031] std-based port of evutil_parse_sockaddr_port, see parse_sockaddr_port below
//|
//|     auto ss = sockaddr_storage{};
//|     auto sslen = int{ sizeof(ss) };
//|     if (evutil_parse_sockaddr_port(address_sz, reinterpret_cast<sockaddr*>(&ss), &sslen) != 0)
//|     {
//|         return {};
//|     }
//|
//|     auto addr = tr_address{};
//|     switch (ss.ss_family)
//|     {
//|     case AF_INET:
//|         addr.addr.addr4 = reinterpret_cast<sockaddr_in*>(&ss)->sin_addr;
//|         addr.type = TR_AF_INET;
//|         return addr;
//|
//|     case AF_INET6:
//|         addr.addr.addr6 = reinterpret_cast<sockaddr_in6*>(&ss)->sin6_addr;
//|         addr.type = TR_AF_INET6;
//|         return addr;
//|
//|     default:
//|         return {};
//|     }
return parse_sockaddr_port(address_sv).map(|(addr, _)| addr);
//| }
} }
//|
//| std::string_view tr_address::display_name(char* out, size_t outlen) const
//| {
impl tr_address {
// [deviation: net.028] out is a slice, and the returned name borrows from it, not from self
pub fn display_name<'a>(&self, out: &'a mut [u8]) -> &'a [u8] {
//|     TR_ASSERT(is_valid());
TR_ASSERT!(self.is_valid__2());
//|     if (auto* name = evutil_inet_ntop(tr_ip_protocol_to_af(type), &addr, out, outlen))
//|     {
// [deviation: net.031] std-based port of libevent's own evutil_inet_ntop, see inet_ntop below
if let Some(len) = inet_ntop(self, out) {
//|         return name;
let out: &'a [u8] = out;
return &out[..len];
//|     }
}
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
return self.display_name(&mut buf).to_vec();
//| }
} }
//|
//| std::pair<tr_address, std::byte const*> tr_address::from_compact_ipv4(std::byte const* compact) noexcept
//| {
impl tr_address {
// [deviation: net.026]
pub fn from_compact_ipv4(mut compact: &[u8]) -> Option<(tr_address, &[u8])> {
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
let (head, rest) = compact.split_first_chunk::<{ Addr4Len as usize }>()?;
address = tr_address::from_v4_octets(*head);
//|     compact += Addr4Len;
compact = rest;
//|
//|     return { address, compact };
return Some((address, compact));
//| }
} }
//|
//| std::pair<tr_address, std::byte const*> tr_address::from_compact_ipv6(std::byte const* compact) noexcept
//| {
impl tr_address {
// [deviation: net.026]
pub fn from_compact_ipv6(mut compact: &[u8]) -> Option<(tr_address, &[u8])> {
//|     static auto constexpr Addr6Len = tr_address::CompactAddrBytes[TR_AF_INET6];
const Addr6Len: u32 = tr_address::CompactAddrBytes[TR_AF_INET6.0 as usize];
//|
//|     auto address = tr_address{};
let mut address = tr_address::new();
//|     address.type = TR_AF_INET6;
address.r#type = TR_AF_INET6;
//|     std::copy_n(compact, Addr6Len, reinterpret_cast<std::byte*>(&address.addr.addr6.s6_addr));
let (head, rest) = compact.split_first_chunk::<{ Addr6Len as usize }>()?;
address = tr_address::from_v6_octets(*head);
//|     compact += Addr6Len;
compact = rest;
//|
//|     return { address, compact };
return Some((address, compact));
//| }
} }
//|
//| std::optional<unsigned> tr_address::to_interface_index() const noexcept
//| {
// [deviation: net.027] if_nametoindex() returns 0 on failure (the interface went away between getifaddrs() and the
// lookup); upstream returned that 0 as a valid index, the port logs it and returns None.
pub(crate) fn interface_index_from_nametoindex(ret: u32) -> Option<u32> {
    if ret == 0 {
        tr_logAddDebug!(b"if_nametoindex failed; no interface index".to_vec());
        return None;
    }
    Some(ret)
}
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
// [deviation: net.024] sys_getifaddrs copies the list into a Vec and frees it before returning (RW-08)
//|     if (getifaddrs(&ifa) != 0)
//|     {
let ifa_list = sys_getifaddrs();
if let Err(err) = ifa_list {
//|         auto err = errno;
//|         tr_logAddDebug(fmt::format("Failed to retrieve interface list: {} ({})", err, tr_strerror(err)));
// [deviation: net.014]
tr_logAddDebug!(bformat!("Failed to retrieve interface list: {} ({})", err, B(&tr_strerror(err))));
//|         return {};
return None;
//|     }
}
//|     auto const ifa_uniq = std::unique_ptr<ifaddrs, void (*)(struct ifaddrs*)>{ ifa, freeifaddrs };
let ifa_uniq = ifa_list.unwrap_or_default();
//|
//|     for (; ifa != nullptr; ifa = ifa->ifa_next)
//|     {
for ifa in &ifa_uniq {
//|         if (ifa->ifa_addr == nullptr || (ifa->ifa_flags & IFF_UP) == 0U)
//|         {
if ifa.addr.is_none() || (ifa.flags & libc::IFF_UP as u32) == 0 {
//|             continue;
continue;
//|         }
}
//|
//|         if (auto if_addr = tr_socket_address::from_sockaddr(ifa->ifa_addr); if_addr && if_addr->address() == *this)
//|         {
{ let if_addr = ifa.addr.as_ref().and_then(tr_socket_address::from_storage); if if_addr.is_some() && if_addr.as_ref().unwrap().address().operator_eq(self) {
//|             auto const ret = if_nametoindex(ifa->ifa_name);
let ret = sys_if_nametoindex(&ifa.name);
//|             tr_logAddDebug(fmt::format("Found interface index for {}: {}", display_name(), ret));
// [deviation: net.015]
tr_logAddDebug!(bformat!("Found interface index for {}: {}", B(&self.display_name__2()), ret));
//|             return ret;
return interface_index_from_nametoindex(ret);
//|         }
} }
//|     }
}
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
{ let val = tr_compare_3way(&self.r#type, &that.r#type); if val.is_ne() {
//|         return val;
return val as i32;
//|     }
} }
//|
//|     return this->is_ipv4() ? memcmp(&this->addr.addr4, &that.addr.addr4, sizeof(this->addr.addr4)) :
//|                              memcmp(&this->addr.addr6.s6_addr, &that.addr.addr6.s6_addr, sizeof(this->addr.addr6.s6_addr));
return if self.is_ipv4() { tr_address::ordering_to_i32(self.v4_octets().cmp(&that.v4_octets())) } else { tr_address::ordering_to_i32(self.v6_octets().cmp(&that.v6_octets())) };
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
return self.v6_octets().and_then(|a| tr_address::from_compact_ipv4(&a[12..]).map(|(addr, _)| addr));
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
// [deviation: net.031] std-based port of evutil_parse_sockaddr_port, see parse_sockaddr_port below
//|     auto ss = sockaddr_storage{};
//|     auto sslen = int{ sizeof(ss) };
//|     if (evutil_parse_sockaddr_port(tr_strbuf<char, TrAddrStrlen>{ sockaddr_sv }, reinterpret_cast<sockaddr*>(&ss), &sslen) != 0)
//|     {
//|         return {};
//|     }
//|
//|     return from_sockaddr(reinterpret_cast<struct sockaddr const*>(&ss));
return parse_sockaddr_port(sockaddr_sv).map(|(addr, port)| tr_socket_address::new__2(&addr, tr_port::from_host(port)));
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
// SAFETY: from is non-null and points at a sockaddr, whose family field is always valid to read.
let family = unsafe { (*from).sa_family };
//|     if (from->sa_family == AF_INET)
//|     {
if family as i32 == libc::AF_INET {
//|         auto const* const sin = reinterpret_cast<struct sockaddr_in const*>(from);
// SAFETY: the family says sockaddr_in, so from points at a whole sockaddr_in (the caller's contract).
let sin: &libc::sockaddr_in = unsafe { &*(from as *const libc::sockaddr_in) };
//|         auto addr = tr_address{};
//|         addr.type = TR_AF_INET;
//|         addr.addr.addr4 = sin->sin_addr;
//|         return tr_socket_address{ addr, tr_port::from_network(sin->sin_port) };
return Some(tr_socket_address::from_sockaddr_in(sin));
//|     }
}
//|
//|     if (from->sa_family == AF_INET6)
//|     {
if family as i32 == libc::AF_INET6 {
//|         auto const* const sin6 = reinterpret_cast<struct sockaddr_in6 const*>(from);
// SAFETY: the family says sockaddr_in6, so from points at a whole sockaddr_in6 (the caller's contract).
let sin6: &libc::sockaddr_in6 = unsafe { &*(from as *const libc::sockaddr_in6) };
//|         auto addr = tr_address{};
//|         addr.type = TR_AF_INET6;
//|         addr.addr.addr6 = sin6->sin6_addr;
//|         return tr_socket_address{ addr, tr_port::from_network(sin6->sin6_port) };
return Some(tr_socket_address::from_sockaddr_in6(sin6));
//|     }
}
//|
//|     tr_logAddDebug(fmt::format("Unsupported address family {:d}", from->sa_family));
// [deviation: net.018]
tr_logAddDebug!(bformat!("Unsupported address family {}", family));
//|     return {};
return None;
//| }
} }
// [deviation: net.024] the safe forms of from_sockaddr: a typed sockaddr_in / sockaddr_in6, or a whole sockaddr_storage
impl tr_socket_address {
pub(crate) fn from_sockaddr_in(sin: &libc::sockaddr_in) -> tr_socket_address {
    tr_socket_address::new__2(&tr_address::from_v4_octets(sin.sin_addr.s_addr.to_ne_bytes()), tr_port::from_network(sin.sin_port))
}
pub(crate) fn from_sockaddr_in6(sin6: &libc::sockaddr_in6) -> tr_socket_address {
    tr_socket_address::new__2(&tr_address::from_v6_octets(sin6.sin6_addr.s6_addr), tr_port::from_network(sin6.sin6_port))
}
pub fn from_storage(ss: &libc::sockaddr_storage) -> Option<tr_socket_address> {
    match crate::sys_net::sockaddr_ref(ss) {
        crate::sys_net::SockaddrRef::In(sin) => Some(tr_socket_address::from_sockaddr_in(sin)),
        crate::sys_net::SockaddrRef::In6(sin6) => Some(tr_socket_address::from_sockaddr_in6(sin6)),
        crate::sys_net::SockaddrRef::Other(family) => {
            // [deviation: net.018]
            tr_logAddDebug!(bformat!("Unsupported address family {}", family));
            None
        }
    }
}
}
//|
//| std::pair<sockaddr_storage, socklen_t> tr_socket_address::to_sockaddr(tr_address const& addr, tr_port port) noexcept
//| {
impl tr_socket_address {
pub fn to_sockaddr(addr: &tr_address, port: tr_port) -> (libc::sockaddr_storage, libc::socklen_t) {
//|     auto ss = sockaddr_storage{};
// [deviation: net.024] a typed sockaddr_in / sockaddr_in6 is filled and copied into the storage by sys_net
//|
//|     if (addr.is_ipv4())
//|     {
if addr.is_ipv4() {
//|         auto* const ss4 = reinterpret_cast<sockaddr_in*>(&ss);
let mut ss4: libc::sockaddr_in = crate::sys_net::CPlain::zeroed();
//|         ss4->sin_addr = addr.addr.addr4;
ss4.sin_addr = libc::in_addr { s_addr: u32::from_ne_bytes(addr.v4_octets().unwrap_or([0; 4])) };
//|         ss4->sin_family = AF_INET;
ss4.sin_family = libc::AF_INET as libc::sa_family_t;
//|         ss4->sin_port = port.network();
ss4.sin_port = port.network();
//|         return { ss, sizeof(sockaddr_in) };
return (crate::sys_net::storage_from_in(&ss4), std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t);
//|     }
}
//|
//|     auto* const ss6 = reinterpret_cast<sockaddr_in6*>(&ss);
let mut ss6: libc::sockaddr_in6 = crate::sys_net::CPlain::zeroed();
//|     ss6->sin6_addr = addr.addr.addr6;
ss6.sin6_addr = libc::in6_addr { s6_addr: addr.raw_bytes() };
//|     ss6->sin6_family = AF_INET6;
ss6.sin6_family = libc::AF_INET6 as libc::sa_family_t;
//|     ss6->sin6_flowinfo = 0;
ss6.sin6_flowinfo = 0;
//|     ss6->sin6_port = port.network();
ss6.sin6_port = port.network();
//|     return { ss, sizeof(sockaddr_in6) };
return (crate::sys_net::storage_from_in6(&ss6), std::mem::size_of::<libc::sockaddr_in6>() as libc::socklen_t);
//| }
} }

// Compile-time use: `tr_port::from_host` is `constexpr` upstream.
const _: () = {
    let _ = tr_port::from_host(51413);
};

//@ upstream: third-party/libevent/evutil.c
//| /*
//|  * Copyright (c) 2007-2012 Niels Provos and Nick Mathewson
//|  *
//|  * Redistribution and use in source and binary forms, with or without
//|  * modification, are permitted provided that the following conditions
//|  * are met:
//|  * 1. Redistributions of source code must retain the above copyright
//|  *    notice, this list of conditions and the following disclaimer.
//|  * 2. Redistributions in binary form must reproduce the above copyright
//|  *    notice, this list of conditions and the following disclaimer in the
//|  *    documentation and/or other materials provided with the distribution.
//|  * 3. The name of the author may not be used to endorse or promote products
//|  *    derived from this software without specific prior written permission.
//|  *
//|  * THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
//|  * IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
//|  * OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
//|  * IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
//|  * INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
//|  * NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
//|  * DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
//|  * THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
//|  * (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
//|  * THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//|  */
//|
//| #include "event2/event-config.h"
//| #include "evconfig-private.h"
//|
//| #ifdef _WIN32
//| #include <winsock2.h>
//| #include <winerror.h>
//| #include <ws2tcpip.h>
//| #define WIN32_LEAN_AND_MEAN
//| #include <windows.h>
//| #undef WIN32_LEAN_AND_MEAN
//| #include <io.h>
//| #include <tchar.h>
//| #include <process.h>
//| #undef _WIN32_WINNT
//| /* For structs needed by GetAdaptersAddresses */
//| #define _WIN32_WINNT 0x0501
//| #include <iphlpapi.h>
//| #include <netioapi.h>
//| #endif
//|
//| #include <sys/types.h>
//| #ifdef EVENT__HAVE_SYS_SOCKET_H
//| #include <sys/socket.h>
//| #endif
//| #ifdef EVENT__HAVE_UNISTD_H
//| #include <unistd.h>
//| #endif
//| #ifdef EVENT__HAVE_FCNTL_H
//| #include <fcntl.h>
//| #endif
//| #ifdef EVENT__HAVE_STDLIB_H
//| #include <stdlib.h>
//| #endif
//| #include <errno.h>
//| #include <limits.h>
//| #include <stdio.h>
//| #include <string.h>
//| #ifdef EVENT__HAVE_NETINET_IN_H
//| #include <netinet/in.h>
//| #endif
//| #ifdef EVENT__HAVE_NETINET_IN6_H
//| #include <netinet/in6.h>
//| #endif
//| #ifdef EVENT__HAVE_NETINET_TCP_H
//| #include <netinet/tcp.h>
//| #endif
//| #ifdef EVENT__HAVE_ARPA_INET_H
//| #include <arpa/inet.h>
//| #endif
//| #include <time.h>
//| #include <sys/stat.h>
//| #ifndef _WIN32
//| #include <net/if.h>
//| #endif
//| #ifdef EVENT__HAVE_IFADDRS_H
//| #include <ifaddrs.h>
//| #endif
//|
//| #include "event2/util.h"
//| #include "util-internal.h"
//| #include "log-internal.h"
//| #include "mm-internal.h"
//| #include "evthread-internal.h"
//|
//| #include "strlcpy-internal.h"
//| #include "ipv6-internal.h"
//|
//| #ifdef _WIN32
//| #define HT_NO_CACHE_HASH_VALUES
//| #include "ht-internal.h"
//| #define open _open
//| #define read _read
//| #define close _close
//| #ifndef fstat
//| #define fstat _fstati64
//| #endif
//| #ifndef stat
//| #define stat _stati64
//| #endif
//| #define mode_t int
//| #endif
//|
//| int
//| evutil_open_closeonexec_(const char *pathname, int flags, unsigned mode)
//| {
//| 	int fd;
//|
//| #ifdef O_CLOEXEC
//| 	fd = open(pathname, flags|O_CLOEXEC, (mode_t)mode);
//| 	if (fd >= 0 || errno == EINVAL)
//| 		return fd;
//| 	/* If we got an EINVAL, fall through and try without O_CLOEXEC */
//| #endif
//| 	fd = open(pathname, flags, (mode_t)mode);
//| 	if (fd < 0)
//| 		return -1;
//|
//| #if defined(FD_CLOEXEC)
//| 	if (fcntl(fd, F_SETFD, FD_CLOEXEC) < 0) {
//| 		close(fd);
//| 		return -1;
//| 	}
//| #endif
//|
//| 	return fd;
//| }
//|
//| /**
//|    Read the contents of 'filename' into a newly allocated NUL-terminated
//|    string.  Set *content_out to hold this string, and *len_out to hold its
//|    length (not including the appended NUL).  If 'is_binary', open the file in
//|    binary mode.
//|
//|    Returns 0 on success, -1 if the open fails, and -2 for all other failures.
//|
//|    Used internally only; may go away in a future version.
//|  */
//| int
//| evutil_read_file_(const char *filename, char **content_out, size_t *len_out,
//|     int is_binary)
//| {
//| 	int fd, r;
//| 	struct stat st;
//| 	char *mem;
//| 	size_t read_so_far=0;
//| 	int mode = O_RDONLY;
//|
//| 	EVUTIL_ASSERT(content_out);
//| 	EVUTIL_ASSERT(len_out);
//| 	*content_out = NULL;
//| 	*len_out = 0;
//|
//| #ifdef O_BINARY
//| 	if (is_binary)
//| 		mode |= O_BINARY;
//| #endif
//|
//| 	fd = evutil_open_closeonexec_(filename, mode, 0);
//| 	if (fd < 0)
//| 		return -1;
//| 	if (fstat(fd, &st) || st.st_size < 0 ||
//| 	    st.st_size > EV_SSIZE_MAX-1 ) {
//| 		close(fd);
//| 		return -2;
//| 	}
//| 	mem = mm_malloc((size_t)st.st_size + 1);
//| 	if (!mem) {
//| 		close(fd);
//| 		return -2;
//| 	}
//| 	read_so_far = 0;
//| #ifdef _WIN32
//| #define N_TO_READ(x) ((x) > INT_MAX) ? INT_MAX : ((int)(x))
//| #else
//| #define N_TO_READ(x) (x)
//| #endif
//| 	while ((r = read(fd, mem+read_so_far, N_TO_READ(st.st_size - read_so_far))) > 0) {
//| 		read_so_far += r;
//| 		if (read_so_far >= (size_t)st.st_size)
//| 			break;
//| 		EVUTIL_ASSERT(read_so_far < (size_t)st.st_size);
//| 	}
//| 	close(fd);
//| 	if (r < 0) {
//| 		mm_free(mem);
//| 		return -2;
//| 	}
//| 	mem[read_so_far] = 0;
//|
//| 	*len_out = read_so_far;
//| 	*content_out = mem;
//| 	return 0;
//| }
//|
//| int
//| evutil_socketpair(int family, int type, int protocol, evutil_socket_t fd[2])
//| {
//| #ifndef _WIN32
//| 	return socketpair(family, type, protocol, fd);
//| #else
//| 	return evutil_ersatz_socketpair_(family, type, protocol, fd);
//| #endif
//| }
//|
//| int
//| evutil_ersatz_socketpair_(int family, int type, int protocol,
//|     evutil_socket_t fd[2])
//| {
//| 	/* This code is originally from Tor.  Used with permission. */
//|
//| 	/* This socketpair does not work when localhost is down. So
//| 	 * it's really not the same thing at all. But it's close enough
//| 	 * for now, and really, when localhost is down sometimes, we
//| 	 * have other problems too.
//| 	 */
//| #ifdef _WIN32
//| #define ERR(e) WSA##e
//| #else
//| #define ERR(e) e
//| #endif
//| 	evutil_socket_t listener = -1;
//| 	evutil_socket_t connector = -1;
//| 	evutil_socket_t acceptor = -1;
//| 	struct sockaddr_in listen_addr;
//| 	struct sockaddr_in connect_addr;
//| 	ev_socklen_t size;
//| 	int saved_errno = -1;
//| 	int family_test;
//|
//| 	family_test = family != AF_INET;
//| #ifdef AF_UNIX
//| 	family_test = family_test && (family != AF_UNIX);
//| #endif
//| 	if (protocol || family_test) {
//| 		EVUTIL_SET_SOCKET_ERROR(ERR(EAFNOSUPPORT));
//| 		return -1;
//| 	}
//|
//| 	if (!fd) {
//| 		EVUTIL_SET_SOCKET_ERROR(ERR(EINVAL));
//| 		return -1;
//| 	}
//|
//| 	listener = socket(AF_INET, type, 0);
//| 	if (listener < 0)
//| 		return -1;
//| 	memset(&listen_addr, 0, sizeof(listen_addr));
//| 	listen_addr.sin_family = AF_INET;
//| 	listen_addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
//| 	listen_addr.sin_port = 0;	/* kernel chooses port.	 */
//| 	if (bind(listener, (struct sockaddr *) &listen_addr, sizeof (listen_addr))
//| 		== -1)
//| 		goto tidy_up_and_fail;
//| 	if (listen(listener, 1) == -1)
//| 		goto tidy_up_and_fail;
//|
//| 	connector = socket(AF_INET, type, 0);
//| 	if (connector < 0)
//| 		goto tidy_up_and_fail;
//|
//| 	memset(&connect_addr, 0, sizeof(connect_addr));
//|
//| 	/* We want to find out the port number to connect to.  */
//| 	size = sizeof(connect_addr);
//| 	if (getsockname(listener, (struct sockaddr *) &connect_addr, &size) == -1)
//| 		goto tidy_up_and_fail;
//| 	if (size != sizeof (connect_addr))
//| 		goto abort_tidy_up_and_fail;
//| 	if (connect(connector, (struct sockaddr *) &connect_addr,
//| 				sizeof(connect_addr)) == -1)
//| 		goto tidy_up_and_fail;
//|
//| 	size = sizeof(listen_addr);
//| 	acceptor = accept(listener, (struct sockaddr *) &listen_addr, &size);
//| 	if (acceptor < 0)
//| 		goto tidy_up_and_fail;
//| 	if (size != sizeof(listen_addr))
//| 		goto abort_tidy_up_and_fail;
//| 	/* Now check we are talking to ourself by matching port and host on the
//| 	   two sockets.	 */
//| 	if (getsockname(connector, (struct sockaddr *) &connect_addr, &size) == -1)
//| 		goto tidy_up_and_fail;
//| 	if (size != sizeof (connect_addr)
//| 		|| listen_addr.sin_family != connect_addr.sin_family
//| 		|| listen_addr.sin_addr.s_addr != connect_addr.sin_addr.s_addr
//| 		|| listen_addr.sin_port != connect_addr.sin_port)
//| 		goto abort_tidy_up_and_fail;
//| 	evutil_closesocket(listener);
//| 	fd[0] = connector;
//| 	fd[1] = acceptor;
//|
//| 	return 0;
//|
//|  abort_tidy_up_and_fail:
//| 	saved_errno = ERR(ECONNABORTED);
//|  tidy_up_and_fail:
//| 	if (saved_errno < 0)
//| 		saved_errno = EVUTIL_SOCKET_ERROR();
//| 	if (listener != -1)
//| 		evutil_closesocket(listener);
//| 	if (connector != -1)
//| 		evutil_closesocket(connector);
//| 	if (acceptor != -1)
//| 		evutil_closesocket(acceptor);
//|
//| 	EVUTIL_SET_SOCKET_ERROR(saved_errno);
//| 	return -1;
//| #undef ERR
//| }
//|
//| int
//| evutil_make_socket_nonblocking(evutil_socket_t fd)
//| {
//| #ifdef _WIN32
//| 	{
//| 		unsigned long nonblocking = 1;
//| 		if (ioctlsocket(fd, FIONBIO, &nonblocking) == SOCKET_ERROR) {
//| 			event_sock_warn(fd, "fcntl(%d, F_GETFL)", (int)fd);
//| 			return -1;
//| 		}
//| 	}
//| #else
//| 	{
//| 		int flags;
//| 		if ((flags = fcntl(fd, F_GETFL, NULL)) < 0) {
//| 			event_warn("fcntl(%d, F_GETFL)", fd);
//| 			return -1;
//| 		}
//| 		if (!(flags & O_NONBLOCK)) {
//| 			if (fcntl(fd, F_SETFL, flags | O_NONBLOCK) == -1) {
//| 				event_warn("fcntl(%d, F_SETFL)", fd);
//| 				return -1;
//| 			}
//| 		}
//| 	}
//| #endif
//| 	return 0;
//| }
//|
//| /* Faster version of evutil_make_socket_nonblocking for internal use.
//|  *
//|  * Requires that no F_SETFL flags were previously set on the fd.
//|  */
//| static int
//| evutil_fast_socket_nonblocking(evutil_socket_t fd)
//| {
//| #ifdef _WIN32
//| 	return evutil_make_socket_nonblocking(fd);
//| #else
//| 	if (fcntl(fd, F_SETFL, O_NONBLOCK) == -1) {
//| 		event_warn("fcntl(%d, F_SETFL)", fd);
//| 		return -1;
//| 	}
//| 	return 0;
//| #endif
//| }
//|
//| int
//| evutil_make_listen_socket_reuseable(evutil_socket_t sock)
//| {
//| #if defined(SO_REUSEADDR) && !defined(_WIN32)
//| 	int one = 1;
//| 	/* REUSEADDR on Unix means, "don't hang on to this address after the
//| 	 * listener is closed."  On Windows, though, it means "don't keep other
//| 	 * processes from binding to this address while we're using it. */
//| 	return setsockopt(sock, SOL_SOCKET, SO_REUSEADDR, (void*) &one,
//| 	    (ev_socklen_t)sizeof(one));
//| #else
//| 	return 0;
//| #endif
//| }
//|
//| int
//| evutil_make_listen_socket_reuseable_port(evutil_socket_t sock)
//| {
//| #if defined __linux__ && defined(SO_REUSEPORT)
//| 	int one = 1;
//| 	/* REUSEPORT on Linux 3.9+ means, "Multiple servers (processes or
//| 	 * threads) can bind to the same port if they each set the option. */
//| 	return setsockopt(sock, SOL_SOCKET, SO_REUSEPORT, (void*) &one,
//| 	    (ev_socklen_t)sizeof(one));
//| #else
//| 	return 0;
//| #endif
//| }
//|
//| int
//| evutil_make_listen_socket_ipv6only(evutil_socket_t sock)
//| {
//| #if defined(IPV6_V6ONLY)
//| 	int one = 1;
//| 	return setsockopt(sock, IPPROTO_IPV6, IPV6_V6ONLY, (void*) &one,
//| 	    (ev_socklen_t)sizeof(one));
//| #endif
//| 	return 0;
//| }
//|
//| int
//| evutil_make_tcp_listen_socket_deferred(evutil_socket_t sock)
//| {
//| #if defined(EVENT__HAVE_NETINET_TCP_H) && defined(TCP_DEFER_ACCEPT)
//| 	int one = 1;
//|
//| 	/* TCP_DEFER_ACCEPT tells the kernel to call defer accept() only after data
//| 	 * has arrived and ready to read */ 
//| 	return setsockopt(sock, IPPROTO_TCP, TCP_DEFER_ACCEPT, &one,
//| 		(ev_socklen_t)sizeof(one)); 
//| #endif
//| 	return 0;
//| }
//|
//| int
//| evutil_make_socket_closeonexec(evutil_socket_t fd)
//| {
//| #if !defined(_WIN32) && defined(EVENT__HAVE_SETFD)
//| 	int flags;
//| 	if ((flags = fcntl(fd, F_GETFD, NULL)) < 0) {
//| 		event_warn("fcntl(%d, F_GETFD)", fd);
//| 		return -1;
//| 	}
//| 	if (!(flags & FD_CLOEXEC)) {
//| 		if (fcntl(fd, F_SETFD, flags | FD_CLOEXEC) == -1) {
//| 			event_warn("fcntl(%d, F_SETFD)", fd);
//| 			return -1;
//| 		}
//| 	}
//| #endif
//| 	return 0;
//| }
//|
//| /* Faster version of evutil_make_socket_closeonexec for internal use.
//|  *
//|  * Requires that no F_SETFD flags were previously set on the fd.
//|  */
//| static int
//| evutil_fast_socket_closeonexec(evutil_socket_t fd)
//| {
//| #if !defined(_WIN32) && defined(EVENT__HAVE_SETFD)
//| 	if (fcntl(fd, F_SETFD, FD_CLOEXEC) == -1) {
//| 		event_warn("fcntl(%d, F_SETFD)", fd);
//| 		return -1;
//| 	}
//| #endif
//| 	return 0;
//| }
//|
//| int
//| evutil_closesocket(evutil_socket_t sock)
//| {
//| #ifndef _WIN32
//| 	return close(sock);
//| #else
//| 	return closesocket(sock);
//| #endif
//| }
//|
//| ev_int64_t
//| evutil_strtoll(const char *s, char **endptr, int base)
//| {
//| #ifdef EVENT__HAVE_STRTOLL
//| 	return (ev_int64_t)strtoll(s, endptr, base);
//| #elif EVENT__SIZEOF_LONG == 8
//| 	return (ev_int64_t)strtol(s, endptr, base);
//| #elif defined(_WIN32) && defined(_MSC_VER) && _MSC_VER < 1300
//| 	/* XXXX on old versions of MS APIs, we only support base
//| 	 * 10. */
//| 	ev_int64_t r;
//| 	if (base != 10)
//| 		return 0;
//| 	r = (ev_int64_t) _atoi64(s);
//| 	while (isspace(*s))
//| 		++s;
//| 	if (*s == '-')
//| 		++s;
//| 	while (isdigit(*s))
//| 		++s;
//| 	if (endptr)
//| 		*endptr = (char*) s;
//| 	return r;
//| #elif defined(_WIN32)
//| 	return (ev_int64_t) _strtoi64(s, endptr, base);
//| #elif defined(EVENT__SIZEOF_LONG_LONG) && EVENT__SIZEOF_LONG_LONG == 8
//| 	long long r;
//| 	int n;
//| 	if (base != 10 && base != 16)
//| 		return 0;
//| 	if (base == 10) {
//| 		n = sscanf(s, "%lld", &r);
//| 	} else {
//| 		unsigned long long ru=0;
//| 		n = sscanf(s, "%llx", &ru);
//| 		if (ru > EV_INT64_MAX)
//| 			return 0;
//| 		r = (long long) ru;
//| 	}
//| 	if (n != 1)
//| 		return 0;
//| 	while (EVUTIL_ISSPACE_(*s))
//| 		++s;
//| 	if (*s == '-')
//| 		++s;
//| 	if (base == 10) {
//| 		while (EVUTIL_ISDIGIT_(*s))
//| 			++s;
//| 	} else {
//| 		while (EVUTIL_ISXDIGIT_(*s))
//| 			++s;
//| 	}
//| 	if (endptr)
//| 		*endptr = (char*) s;
//| 	return r;
//| #else
//| #error "I don't know how to parse 64-bit integers."
//| #endif
//| }
//|
//| #ifdef _WIN32
//| int
//| evutil_socket_geterror(evutil_socket_t sock)
//| {
//| 	int optval, optvallen=sizeof(optval);
//| 	int err = WSAGetLastError();
//| 	if (err == WSAEWOULDBLOCK && sock >= 0) {
//| 		if (getsockopt(sock, SOL_SOCKET, SO_ERROR, (void*)&optval,
//| 					   &optvallen))
//| 			return err;
//| 		if (optval)
//| 			return optval;
//| 	}
//| 	return err;
//| }
//| #endif
//|
//| /* XXX we should use an enum here. */
//| /* 2 for connection refused, 1 for connected, 0 for not yet, -1 for error. */
//| int
//| evutil_socket_connect_(evutil_socket_t *fd_ptr, const struct sockaddr *sa, int socklen)
//| {
//| 	int made_fd = 0;
//|
//| 	if (*fd_ptr < 0) {
//| 		if ((*fd_ptr = socket(sa->sa_family, SOCK_STREAM, 0)) < 0)
//| 			goto err;
//| 		made_fd = 1;
//| 		if (evutil_make_socket_nonblocking(*fd_ptr) < 0) {
//| 			goto err;
//| 		}
//| 	}
//|
//| 	if (connect(*fd_ptr, sa, socklen) < 0) {
//| 		int e = evutil_socket_geterror(*fd_ptr);
//| 		if (EVUTIL_ERR_CONNECT_RETRIABLE(e))
//| 			return 0;
//| 		if (EVUTIL_ERR_CONNECT_REFUSED(e))
//| 			return 2;
//| 		goto err;
//| 	} else {
//| 		return 1;
//| 	}
//|
//| err:
//| 	if (made_fd) {
//| 		evutil_closesocket(*fd_ptr);
//| 		*fd_ptr = -1;
//| 	}
//| 	return -1;
//| }
//|
//| /* Check whether a socket on which we called connect() is done
//|    connecting. Return 1 for connected, 0 for not yet, -1 for error.  In the
//|    error case, set the current socket errno to the error that happened during
//|    the connect operation. */
//| int
//| evutil_socket_finished_connecting_(evutil_socket_t fd)
//| {
//| 	int e;
//| 	ev_socklen_t elen = sizeof(e);
//|
//| 	if (getsockopt(fd, SOL_SOCKET, SO_ERROR, (void*)&e, &elen) < 0)
//| 		return -1;
//|
//| 	if (e) {
//| 		if (EVUTIL_ERR_CONNECT_RETRIABLE(e))
//| 			return 0;
//| 		EVUTIL_SET_SOCKET_ERROR(e);
//| 		return -1;
//| 	}
//|
//| 	return 1;
//| }
//|
//| #if (EVUTIL_AI_PASSIVE|EVUTIL_AI_CANONNAME|EVUTIL_AI_NUMERICHOST| \
//|      EVUTIL_AI_NUMERICSERV|EVUTIL_AI_V4MAPPED|EVUTIL_AI_ALL| \
//|      EVUTIL_AI_ADDRCONFIG) != \
//|     (EVUTIL_AI_PASSIVE^EVUTIL_AI_CANONNAME^EVUTIL_AI_NUMERICHOST^ \
//|      EVUTIL_AI_NUMERICSERV^EVUTIL_AI_V4MAPPED^EVUTIL_AI_ALL^ \
//|      EVUTIL_AI_ADDRCONFIG)
//| #error "Some of our EVUTIL_AI_* flags seem to overlap with system AI_* flags"
//| #endif
//|
//| /* We sometimes need to know whether we have an ipv4 address and whether we
//|    have an ipv6 address. If 'have_checked_interfaces', then we've already done
//|    the test.  If 'had_ipv4_address', then it turns out we had an ipv4 address.
//|    If 'had_ipv6_address', then it turns out we had an ipv6 address.   These are
//|    set by evutil_check_interfaces. */
//| static int have_checked_interfaces, had_ipv4_address, had_ipv6_address;
//|
//| /* True iff the IPv4 address 'addr', in host order, is in 127.0.0.0/8 */
//| static inline int evutil_v4addr_is_localhost(ev_uint32_t addr)
//| { return addr>>24 == 127; }
//|
//| /* True iff the IPv4 address 'addr', in host order, is link-local
//|  * 169.254.0.0/16 (RFC3927) */
//| static inline int evutil_v4addr_is_linklocal(ev_uint32_t addr)
//| { return ((addr & 0xffff0000U) == 0xa9fe0000U); }
//|
//| /* True iff the IPv4 address 'addr', in host order, is a class D
//|  * (multiclass) address.  */
//| static inline int evutil_v4addr_is_classd(ev_uint32_t addr)
//| { return ((addr>>24) & 0xf0) == 0xe0; }
//|
//| int
//| evutil_v4addr_is_local_(const struct in_addr *in)
//| {
//| 	const ev_uint32_t addr = ntohl(in->s_addr);
//| 	return addr == INADDR_ANY ||
//| 		evutil_v4addr_is_localhost(addr) ||
//| 		evutil_v4addr_is_linklocal(addr) ||
//| 		evutil_v4addr_is_classd(addr);
//| }
//| int
//| evutil_v6addr_is_local_(const struct in6_addr *in)
//| {
//| 	static const char ZEROES[] =
//| 		"\x00\x00\x00\x00\x00\x00\x00\x00"
//| 		"\x00\x00\x00\x00\x00\x00\x00\x00";
//|
//| 	const unsigned char *addr = (const unsigned char *)in->s6_addr;
//| 	return !memcmp(addr, ZEROES, 8) ||
//| 		((addr[0] & 0xfe) == 0xfc) ||
//| 		(addr[0] == 0xfe && (addr[1] & 0xc0) == 0x80) ||
//| 		(addr[0] == 0xfe && (addr[1] & 0xc0) == 0xc0) ||
//| 		(addr[0] == 0xff);
//| }
//|
//| static void
//| evutil_found_ifaddr(const struct sockaddr *sa)
//| {
//| 	if (sa->sa_family == AF_INET) {
//| 		const struct sockaddr_in *sin = (struct sockaddr_in *)sa;
//| 		if (!evutil_v4addr_is_local_(&sin->sin_addr)) {
//| 			event_debug(("Detected an IPv4 interface"));
//| 			had_ipv4_address = 1;
//| 		}
//| 	} else if (sa->sa_family == AF_INET6) {
//| 		const struct sockaddr_in6 *sin6 = (struct sockaddr_in6 *)sa;
//| 		if (!evutil_v6addr_is_local_(&sin6->sin6_addr)) {
//| 			event_debug(("Detected an IPv6 interface"));
//| 			had_ipv6_address = 1;
//| 		}
//| 	}
//| }
//|
//| #ifdef _WIN32
//| typedef ULONG (WINAPI *GetAdaptersAddresses_fn_t)(
//|               ULONG, ULONG, PVOID, PIP_ADAPTER_ADDRESSES, PULONG);
//| #endif
//|
//| static int
//| evutil_check_ifaddrs(void)
//| {
//| #if defined(EVENT__HAVE_GETIFADDRS)
//| 	/* Most free Unixy systems provide getifaddrs, which gives us a linked list
//| 	 * of struct ifaddrs. */
//| 	struct ifaddrs *ifa = NULL;
//| 	const struct ifaddrs *i;
//| 	if (getifaddrs(&ifa) < 0) {
//| 		event_warn("Unable to call getifaddrs()");
//| 		return -1;
//| 	}
//|
//| 	for (i = ifa; i; i = i->ifa_next) {
//| 		if (!i->ifa_addr)
//| 			continue;
//| 		evutil_found_ifaddr(i->ifa_addr);
//| 	}
//|
//| 	freeifaddrs(ifa);
//| 	return 0;
//| #elif defined(_WIN32)
//| 	/* Windows XP began to provide GetAdaptersAddresses. Windows 2000 had a
//| 	   "GetAdaptersInfo", but that's deprecated; let's just try
//| 	   GetAdaptersAddresses and fall back to connect+getsockname.
//| 	*/
//| 	HMODULE lib = evutil_load_windows_system_library_(TEXT("iphlpapi.dll"));
//| 	GetAdaptersAddresses_fn_t fn;
//| 	ULONG size, res;
//| 	IP_ADAPTER_ADDRESSES *addresses = NULL, *address;
//| 	int result = -1;
//|
//| #define FLAGS (GAA_FLAG_SKIP_ANYCAST | \
//|                GAA_FLAG_SKIP_MULTICAST | \
//|                GAA_FLAG_SKIP_DNS_SERVER)
//|
//| 	if (!lib)
//| 		goto done;
//|
//| 	if (!(fn = (GetAdaptersAddresses_fn_t) GetProcAddress(lib, "GetAdaptersAddresses")))
//| 		goto done;
//|
//| 	/* Guess how much space we need. */
//| 	size = 15*1024;
//| 	addresses = mm_malloc(size);
//| 	if (!addresses)
//| 		goto done;
//| 	res = fn(AF_UNSPEC, FLAGS, NULL, addresses, &size);
//| 	if (res == ERROR_BUFFER_OVERFLOW) {
//| 		/* we didn't guess that we needed enough space; try again */
//| 		mm_free(addresses);
//| 		addresses = mm_malloc(size);
//| 		if (!addresses)
//| 			goto done;
//| 		res = fn(AF_UNSPEC, FLAGS, NULL, addresses, &size);
//| 	}
//| 	if (res != NO_ERROR)
//| 		goto done;
//|
//| 	for (address = addresses; address; address = address->Next) {
//| 		IP_ADAPTER_UNICAST_ADDRESS *a;
//| 		for (a = address->FirstUnicastAddress; a; a = a->Next) {
//| 			/* Yes, it's a linked list inside a linked list */
//| 			struct sockaddr *sa = a->Address.lpSockaddr;
//| 			evutil_found_ifaddr(sa);
//| 		}
//| 	}
//|
//| 	result = 0;
//| done:
//| 	if (lib)
//| 		FreeLibrary(lib);
//| 	if (addresses)
//| 		mm_free(addresses);
//| 	return result;
//| #else
//| 	return -1;
//| #endif
//| }
//|
//| /* Test whether we have an ipv4 interface and an ipv6 interface.  Return 0 if
//|  * the test seemed successful. */
//| static int
//| evutil_check_interfaces(void)
//| {
//| 	evutil_socket_t fd = -1;
//| 	struct sockaddr_in sin, sin_out;
//| 	struct sockaddr_in6 sin6, sin6_out;
//| 	ev_socklen_t sin_out_len = sizeof(sin_out);
//| 	ev_socklen_t sin6_out_len = sizeof(sin6_out);
//| 	int r;
//| 	if (have_checked_interfaces)
//| 		return 0;
//|
//| 	/* From this point on we have done the ipv4/ipv6 interface check */
//| 	have_checked_interfaces = 1;
//|
//| 	if (evutil_check_ifaddrs() == 0) {
//| 		/* Use a nice sane interface, if this system has one. */
//| 		return 0;
//| 	}
//|
//| 	/* Ugh. There was no nice sane interface.  So to check whether we have
//| 	 * an interface open for a given protocol, will try to make a UDP
//| 	 * 'connection' to a remote host on the internet.  We don't actually
//| 	 * use it, so the address doesn't matter, but we want to pick one that
//| 	 * keep us from using a host- or link-local interface. */
//| 	memset(&sin, 0, sizeof(sin));
//| 	sin.sin_family = AF_INET;
//| 	sin.sin_port = htons(53);
//| 	r = evutil_inet_pton(AF_INET, "18.244.0.188", &sin.sin_addr);
//| 	EVUTIL_ASSERT(r);
//|
//| 	memset(&sin6, 0, sizeof(sin6));
//| 	sin6.sin6_family = AF_INET6;
//| 	sin6.sin6_port = htons(53);
//| 	r = evutil_inet_pton(AF_INET6, "2001:4860:b002::68", &sin6.sin6_addr);
//| 	EVUTIL_ASSERT(r);
//|
//| 	memset(&sin_out, 0, sizeof(sin_out));
//| 	memset(&sin6_out, 0, sizeof(sin6_out));
//|
//| 	/* XXX some errnos mean 'no address'; some mean 'not enough sockets'. */
//| 	if ((fd = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP)) >= 0 &&
//| 	    connect(fd, (struct sockaddr*)&sin, sizeof(sin)) == 0 &&
//| 	    getsockname(fd, (struct sockaddr*)&sin_out, &sin_out_len) == 0) {
//| 		/* We might have an IPv4 interface. */
//| 		evutil_found_ifaddr((struct sockaddr*) &sin_out);
//| 	}
//| 	if (fd >= 0)
//| 		evutil_closesocket(fd);
//|
//| 	if ((fd = socket(AF_INET6, SOCK_DGRAM, IPPROTO_UDP)) >= 0 &&
//| 	    connect(fd, (struct sockaddr*)&sin6, sizeof(sin6)) == 0 &&
//| 	    getsockname(fd, (struct sockaddr*)&sin6_out, &sin6_out_len) == 0) {
//| 		/* We might have an IPv6 interface. */
//| 		evutil_found_ifaddr((struct sockaddr*) &sin6_out);
//| 	}
//|
//| 	if (fd >= 0)
//| 		evutil_closesocket(fd);
//|
//| 	return 0;
//| }
//|
//| /* Internal addrinfo flag.  This one is set when we allocate the addrinfo from
//|  * inside libevent.  Otherwise, the built-in getaddrinfo() function allocated
//|  * it, and we should trust what they said.
//|  **/
//| #define EVUTIL_AI_LIBEVENT_ALLOCATED 0x80000000
//|
//| /* Helper: construct a new addrinfo containing the socket address in
//|  * 'sa', which must be a sockaddr_in or a sockaddr_in6.  Take the
//|  * socktype and protocol info from hints.  If they weren't set, then
//|  * allocate both a TCP and a UDP addrinfo.
//|  */
//| struct evutil_addrinfo *
//| evutil_new_addrinfo_(struct sockaddr *sa, ev_socklen_t socklen,
//|     const struct evutil_addrinfo *hints)
//| {
//| 	struct evutil_addrinfo *res;
//| 	EVUTIL_ASSERT(hints);
//|
//| 	if (hints->ai_socktype == 0 && hints->ai_protocol == 0) {
//| 		/* Indecisive user! Give them a UDP and a TCP. */
//| 		struct evutil_addrinfo *r1, *r2;
//| 		struct evutil_addrinfo tmp;
//| 		memcpy(&tmp, hints, sizeof(tmp));
//| 		tmp.ai_socktype = SOCK_STREAM; tmp.ai_protocol = IPPROTO_TCP;
//| 		r1 = evutil_new_addrinfo_(sa, socklen, &tmp);
//| 		if (!r1)
//| 			return NULL;
//| 		tmp.ai_socktype = SOCK_DGRAM; tmp.ai_protocol = IPPROTO_UDP;
//| 		r2 = evutil_new_addrinfo_(sa, socklen, &tmp);
//| 		if (!r2) {
//| 			evutil_freeaddrinfo(r1);
//| 			return NULL;
//| 		}
//| 		r1->ai_next = r2;
//| 		return r1;
//| 	}
//|
//| 	/* We're going to allocate extra space to hold the sockaddr. */
//| 	res = mm_calloc(1,sizeof(struct evutil_addrinfo)+socklen);
//| 	if (!res)
//| 		return NULL;
//| 	res->ai_addr = (struct sockaddr*)
//| 	    (((char*)res) + sizeof(struct evutil_addrinfo));
//| 	memcpy(res->ai_addr, sa, socklen);
//| 	res->ai_addrlen = socklen;
//| 	res->ai_family = sa->sa_family; /* Same or not? XXX */
//| 	res->ai_flags = EVUTIL_AI_LIBEVENT_ALLOCATED;
//| 	res->ai_socktype = hints->ai_socktype;
//| 	res->ai_protocol = hints->ai_protocol;
//|
//| 	return res;
//| }
//|
//| /* Append the addrinfo 'append' to the end of 'first', and return the start of
//|  * the list.  Either element can be NULL, in which case we return the element
//|  * that is not NULL. */
//| struct evutil_addrinfo *
//| evutil_addrinfo_append_(struct evutil_addrinfo *first,
//|     struct evutil_addrinfo *append)
//| {
//| 	struct evutil_addrinfo *ai = first;
//| 	if (!ai)
//| 		return append;
//| 	while (ai->ai_next)
//| 		ai = ai->ai_next;
//| 	ai->ai_next = append;
//|
//| 	return first;
//| }
//|
//| static int
//| parse_numeric_servname(const char *servname)
//| {
//| 	int n;
//| 	char *endptr=NULL;
//| 	n = (int) strtol(servname, &endptr, 10);
//| 	if (n>=0 && n <= 65535 && servname[0] && endptr && !endptr[0])
//| 		return n;
//| 	else
//| 		return -1;
//| }
//|
//| /** Parse a service name in 'servname', which can be a decimal port.
//|  * Return the port number, or -1 on error.
//|  */
//| static int
//| evutil_parse_servname(const char *servname, const char *protocol,
//|     const struct evutil_addrinfo *hints)
//| {
//| 	int n = parse_numeric_servname(servname);
//| 	if (n>=0)
//| 		return n;
//| #if defined(EVENT__HAVE_GETSERVBYNAME) || defined(_WIN32)
//| 	if (!(hints->ai_flags & EVUTIL_AI_NUMERICSERV)) {
//| 		struct servent *ent = getservbyname(servname, protocol);
//| 		if (ent) {
//| 			return ntohs(ent->s_port);
//| 		}
//| 	}
//| #endif
//| 	return -1;
//| }
//|
//| /* Return a string corresponding to a protocol number that we can pass to
//|  * getservyname.  */
//| static const char *
//| evutil_unparse_protoname(int proto)
//| {
//| 	switch (proto) {
//| 	case 0:
//| 		return NULL;
//| 	case IPPROTO_TCP:
//| 		return "tcp";
//| 	case IPPROTO_UDP:
//| 		return "udp";
//| #ifdef IPPROTO_SCTP
//| 	case IPPROTO_SCTP:
//| 		return "sctp";
//| #endif
//| 	default:
//| #ifdef EVENT__HAVE_GETPROTOBYNUMBER
//| 		{
//| 			struct protoent *ent = getprotobynumber(proto);
//| 			if (ent)
//| 				return ent->p_name;
//| 		}
//| #endif
//| 		return NULL;
//| 	}
//| }
//|
//| static void
//| evutil_getaddrinfo_infer_protocols(struct evutil_addrinfo *hints)
//| {
//| 	/* If we can guess the protocol from the socktype, do so. */
//| 	if (!hints->ai_protocol && hints->ai_socktype) {
//| 		if (hints->ai_socktype == SOCK_DGRAM)
//| 			hints->ai_protocol = IPPROTO_UDP;
//| 		else if (hints->ai_socktype == SOCK_STREAM)
//| 			hints->ai_protocol = IPPROTO_TCP;
//| 	}
//|
//| 	/* Set the socktype if it isn't set. */
//| 	if (!hints->ai_socktype && hints->ai_protocol) {
//| 		if (hints->ai_protocol == IPPROTO_UDP)
//| 			hints->ai_socktype = SOCK_DGRAM;
//| 		else if (hints->ai_protocol == IPPROTO_TCP)
//| 			hints->ai_socktype = SOCK_STREAM;
//| #ifdef IPPROTO_SCTP
//| 		else if (hints->ai_protocol == IPPROTO_SCTP)
//| 			hints->ai_socktype = SOCK_STREAM;
//| #endif
//| 	}
//| }
//|
//| #if AF_UNSPEC != PF_UNSPEC
//| #error "I cannot build on a system where AF_UNSPEC != PF_UNSPEC"
//| #endif
//|
//| /** Implements the part of looking up hosts by name that's common to both
//|  * the blocking and nonblocking resolver:
//|  *   - Adjust 'hints' to have a reasonable socktype and protocol.
//|  *   - Look up the port based on 'servname', and store it in *portnum,
//|  *   - Handle the nodename==NULL case
//|  *   - Handle some invalid arguments cases.
//|  *   - Handle the cases where nodename is an IPv4 or IPv6 address.
//|  *
//|  * If we need the resolver to look up the hostname, we return
//|  * EVUTIL_EAI_NEED_RESOLVE.  Otherwise, we can completely implement
//|  * getaddrinfo: we return 0 or an appropriate EVUTIL_EAI_* error, and
//|  * set *res as getaddrinfo would.
//|  */
//| int
//| evutil_getaddrinfo_common_(const char *nodename, const char *servname,
//|     struct evutil_addrinfo *hints, struct evutil_addrinfo **res, int *portnum)
//| {
//| 	int port = 0;
//| 	unsigned int if_index;
//| 	const char *pname;
//|
//| 	if (nodename == NULL && servname == NULL)
//| 		return EVUTIL_EAI_NONAME;
//|
//| 	/* We only understand 3 families */
//| 	if (hints->ai_family != PF_UNSPEC && hints->ai_family != PF_INET &&
//| 	    hints->ai_family != PF_INET6)
//| 		return EVUTIL_EAI_FAMILY;
//|
//| 	evutil_getaddrinfo_infer_protocols(hints);
//|
//| 	/* Look up the port number and protocol, if possible. */
//| 	pname = evutil_unparse_protoname(hints->ai_protocol);
//| 	if (servname) {
//| 		/* XXXX We could look at the protocol we got back from
//| 		 * getservbyname, but it doesn't seem too useful. */
//| 		port = evutil_parse_servname(servname, pname, hints);
//| 		if (port < 0) {
//| 			return EVUTIL_EAI_NONAME;
//| 		}
//| 	}
//|
//| 	/* If we have no node name, then we're supposed to bind to 'any' and
//| 	 * connect to localhost. */
//| 	if (nodename == NULL) {
//| 		struct evutil_addrinfo *res4=NULL, *res6=NULL;
//| 		if (hints->ai_family != PF_INET) { /* INET6 or UNSPEC. */
//| 			struct sockaddr_in6 sin6;
//| 			memset(&sin6, 0, sizeof(sin6));
//| 			sin6.sin6_family = AF_INET6;
//| 			sin6.sin6_port = htons(port);
//| 			if (hints->ai_flags & EVUTIL_AI_PASSIVE) {
//| 				/* Bind to :: */
//| 			} else {
//| 				/* connect to ::1 */
//| 				sin6.sin6_addr.s6_addr[15] = 1;
//| 			}
//| 			res6 = evutil_new_addrinfo_((struct sockaddr*)&sin6,
//| 			    sizeof(sin6), hints);
//| 			if (!res6)
//| 				return EVUTIL_EAI_MEMORY;
//| 		}
//|
//| 		if (hints->ai_family != PF_INET6) { /* INET or UNSPEC */
//| 			struct sockaddr_in sin;
//| 			memset(&sin, 0, sizeof(sin));
//| 			sin.sin_family = AF_INET;
//| 			sin.sin_port = htons(port);
//| 			if (hints->ai_flags & EVUTIL_AI_PASSIVE) {
//| 				/* Bind to 0.0.0.0 */
//| 			} else {
//| 				/* connect to 127.0.0.1 */
//| 				sin.sin_addr.s_addr = htonl(0x7f000001);
//| 			}
//| 			res4 = evutil_new_addrinfo_((struct sockaddr*)&sin,
//| 			    sizeof(sin), hints);
//| 			if (!res4) {
//| 				if (res6)
//| 					evutil_freeaddrinfo(res6);
//| 				return EVUTIL_EAI_MEMORY;
//| 			}
//| 		}
//| 		*res = evutil_addrinfo_append_(res4, res6);
//| 		return 0;
//| 	}
//|
//| 	/* If we can, we should try to parse the hostname without resolving
//| 	 * it. */
//| 	/* Try ipv6. */
//| 	if (hints->ai_family == PF_INET6 || hints->ai_family == PF_UNSPEC) {
//| 		struct sockaddr_in6 sin6;
//| 		memset(&sin6, 0, sizeof(sin6));
//| 		if (1 == evutil_inet_pton_scope(
//| 			AF_INET6, nodename, &sin6.sin6_addr, &if_index)) {
//| 			/* Got an ipv6 address. */
//| 			sin6.sin6_family = AF_INET6;
//| 			sin6.sin6_port = htons(port);
//| 			sin6.sin6_scope_id = if_index;
//| 			*res = evutil_new_addrinfo_((struct sockaddr*)&sin6,
//| 			    sizeof(sin6), hints);
//| 			if (!*res)
//| 				return EVUTIL_EAI_MEMORY;
//| 			return 0;
//| 		}
//| 	}
//|
//| 	/* Try ipv4. */
//| 	if (hints->ai_family == PF_INET || hints->ai_family == PF_UNSPEC) {
//| 		struct sockaddr_in sin;
//| 		memset(&sin, 0, sizeof(sin));
//| 		if (1==evutil_inet_pton(AF_INET, nodename, &sin.sin_addr)) {
//| 			/* Got an ipv4 address. */
//| 			sin.sin_family = AF_INET;
//| 			sin.sin_port = htons(port);
//| 			*res = evutil_new_addrinfo_((struct sockaddr*)&sin,
//| 			    sizeof(sin), hints);
//| 			if (!*res)
//| 				return EVUTIL_EAI_MEMORY;
//| 			return 0;
//| 		}
//| 	}
//|
//|
//| 	/* If we have reached this point, we definitely need to do a DNS
//| 	 * lookup. */
//| 	if ((hints->ai_flags & EVUTIL_AI_NUMERICHOST)) {
//| 		/* If we're not allowed to do one, then say so. */
//| 		return EVUTIL_EAI_NONAME;
//| 	}
//| 	*portnum = port;
//| 	return EVUTIL_EAI_NEED_RESOLVE;
//| }
//|
//| #ifdef EVENT__HAVE_GETADDRINFO
//| #define USE_NATIVE_GETADDRINFO
//| #endif
//|
//| #ifdef USE_NATIVE_GETADDRINFO
//| /* A mask of all the flags that we declare, so we can clear them before calling
//|  * the native getaddrinfo */
//| static const unsigned int ALL_NONNATIVE_AI_FLAGS =
//| #ifndef AI_PASSIVE
//|     EVUTIL_AI_PASSIVE |
//| #endif
//| #ifndef AI_CANONNAME
//|     EVUTIL_AI_CANONNAME |
//| #endif
//| #ifndef AI_NUMERICHOST
//|     EVUTIL_AI_NUMERICHOST |
//| #endif
//| #ifndef AI_NUMERICSERV
//|     EVUTIL_AI_NUMERICSERV |
//| #endif
//| #ifndef AI_ADDRCONFIG
//|     EVUTIL_AI_ADDRCONFIG |
//| #endif
//| #ifndef AI_ALL
//|     EVUTIL_AI_ALL |
//| #endif
//| #ifndef AI_V4MAPPED
//|     EVUTIL_AI_V4MAPPED |
//| #endif
//|     EVUTIL_AI_LIBEVENT_ALLOCATED;
//|
//| static const unsigned int ALL_NATIVE_AI_FLAGS =
//| #ifdef AI_PASSIVE
//|     AI_PASSIVE |
//| #endif
//| #ifdef AI_CANONNAME
//|     AI_CANONNAME |
//| #endif
//| #ifdef AI_NUMERICHOST
//|     AI_NUMERICHOST |
//| #endif
//| #ifdef AI_NUMERICSERV
//|     AI_NUMERICSERV |
//| #endif
//| #ifdef AI_ADDRCONFIG
//|     AI_ADDRCONFIG |
//| #endif
//| #ifdef AI_ALL
//|     AI_ALL |
//| #endif
//| #ifdef AI_V4MAPPED
//|     AI_V4MAPPED |
//| #endif
//|     0;
//| #endif
//|
//| #ifndef USE_NATIVE_GETADDRINFO
//| /* Helper for systems with no getaddrinfo(): make one or more addrinfos out of
//|  * a struct hostent.
//|  */
//| static struct evutil_addrinfo *
//| addrinfo_from_hostent(const struct hostent *ent,
//|     int port, const struct evutil_addrinfo *hints)
//| {
//| 	int i;
//| 	struct sockaddr_in sin;
//| 	struct sockaddr_in6 sin6;
//| 	struct sockaddr *sa;
//| 	int socklen;
//| 	struct evutil_addrinfo *res=NULL, *ai;
//| 	void *addrp;
//|
//| 	if (ent->h_addrtype == PF_INET) {
//| 		memset(&sin, 0, sizeof(sin));
//| 		sin.sin_family = AF_INET;
//| 		sin.sin_port = htons(port);
//| 		sa = (struct sockaddr *)&sin;
//| 		socklen = sizeof(struct sockaddr_in);
//| 		addrp = &sin.sin_addr;
//| 		if (ent->h_length != sizeof(sin.sin_addr)) {
//| 			event_warnx("Weird h_length from gethostbyname");
//| 			return NULL;
//| 		}
//| 	} else if (ent->h_addrtype == PF_INET6) {
//| 		memset(&sin6, 0, sizeof(sin6));
//| 		sin6.sin6_family = AF_INET6;
//| 		sin6.sin6_port = htons(port);
//| 		sa = (struct sockaddr *)&sin6;
//| 		socklen = sizeof(struct sockaddr_in6);
//| 		addrp = &sin6.sin6_addr;
//| 		if (ent->h_length != sizeof(sin6.sin6_addr)) {
//| 			event_warnx("Weird h_length from gethostbyname");
//| 			return NULL;
//| 		}
//| 	} else
//| 		return NULL;
//|
//| 	for (i = 0; ent->h_addr_list[i]; ++i) {
//| 		memcpy(addrp, ent->h_addr_list[i], ent->h_length);
//| 		ai = evutil_new_addrinfo_(sa, socklen, hints);
//| 		if (!ai) {
//| 			evutil_freeaddrinfo(res);
//| 			return NULL;
//| 		}
//| 		res = evutil_addrinfo_append_(res, ai);
//| 	}
//|
//| 	if (res && ((hints->ai_flags & EVUTIL_AI_CANONNAME) && ent->h_name)) {
//| 		res->ai_canonname = mm_strdup(ent->h_name);
//| 		if (res->ai_canonname == NULL) {
//| 			evutil_freeaddrinfo(res);
//| 			return NULL;
//| 		}
//| 	}
//|
//| 	return res;
//| }
//| #endif
//|
//| /* If the EVUTIL_AI_ADDRCONFIG flag is set on hints->ai_flags, and
//|  * hints->ai_family is PF_UNSPEC, then revise the value of hints->ai_family so
//|  * that we'll only get addresses we could maybe connect to.
//|  */
//| void
//| evutil_adjust_hints_for_addrconfig_(struct evutil_addrinfo *hints)
//| {
//| 	if (!(hints->ai_flags & EVUTIL_AI_ADDRCONFIG))
//| 		return;
//| 	if (hints->ai_family != PF_UNSPEC)
//| 		return;
//| 	evutil_check_interfaces();
//| 	if (had_ipv4_address && !had_ipv6_address) {
//| 		hints->ai_family = PF_INET;
//| 	} else if (!had_ipv4_address && had_ipv6_address) {
//| 		hints->ai_family = PF_INET6;
//| 	}
//| }
//|
//| #ifdef USE_NATIVE_GETADDRINFO
//| static int need_numeric_port_hack_=0;
//| static int need_socktype_protocol_hack_=0;
//| static int tested_for_getaddrinfo_hacks=0;
//|
//| /* Some older BSDs (like OpenBSD up to 4.6) used to believe that
//|    giving a numeric port without giving an ai_socktype was verboten.
//|    We test for this so we can apply an appropriate workaround.  If it
//|    turns out that the bug is present, then:
//|
//|     - If nodename==NULL and servname is numeric, we build an answer
//|       ourselves using evutil_getaddrinfo_common_().
//|
//|     - If nodename!=NULL and servname is numeric, then we set
//|       servname=NULL when calling getaddrinfo, and post-process the
//|       result to set the ports on it.
//|
//|    We test for this bug at runtime, since otherwise we can't have the
//|    same binary run on multiple BSD versions.
//|
//|    - Some versions of Solaris believe that it's nice to leave to protocol
//|      field set to 0.  We test for this so we can apply an appropriate
//|      workaround.
//| */
//| static struct evutil_addrinfo *ai_find_protocol(struct evutil_addrinfo *ai)
//| {
//| 	while (ai) {
//| 		if (ai->ai_protocol)
//| 			return ai;
//| 		ai = ai->ai_next;
//| 	}
//| 	return NULL;
//| }
//| static void
//| test_for_getaddrinfo_hacks(void)
//| {
//| 	int r, r2;
//| 	struct evutil_addrinfo *ai=NULL, *ai2=NULL, *ai3=NULL;
//| 	struct evutil_addrinfo hints;
//|
//| 	memset(&hints,0,sizeof(hints));
//| 	hints.ai_family = PF_UNSPEC;
//| 	hints.ai_flags =
//| #ifdef AI_NUMERICHOST
//| 	    AI_NUMERICHOST |
//| #endif
//| #ifdef AI_NUMERICSERV
//| 	    AI_NUMERICSERV |
//| #endif
//| 	    0;
//| 	r = getaddrinfo("1.2.3.4", "80", &hints, &ai);
//| 	getaddrinfo("1.2.3.4", NULL, &hints, &ai3);
//| 	hints.ai_socktype = SOCK_STREAM;
//| 	r2 = getaddrinfo("1.2.3.4", "80", &hints, &ai2);
//| 	if (r2 == 0 && r != 0) {
//| 		need_numeric_port_hack_=1;
//| 	}
//| 	if (!ai_find_protocol(ai2) || !ai_find_protocol(ai3)) {
//| 		need_socktype_protocol_hack_=1;
//| 	}
//|
//| 	if (ai)
//| 		freeaddrinfo(ai);
//| 	if (ai2)
//| 		freeaddrinfo(ai2);
//| 	if (ai3)
//| 		freeaddrinfo(ai3);
//| 	tested_for_getaddrinfo_hacks=1;
//| }
//|
//| static inline int
//| need_numeric_port_hack(void)
//| {
//| 	if (!tested_for_getaddrinfo_hacks)
//| 		test_for_getaddrinfo_hacks();
//| 	return need_numeric_port_hack_;
//| }
//|
//| static inline int
//| need_socktype_protocol_hack(void)
//| {
//| 	if (!tested_for_getaddrinfo_hacks)
//| 		test_for_getaddrinfo_hacks();
//| 	return need_socktype_protocol_hack_;
//| }
//|
//| static void
//| apply_numeric_port_hack(int port, struct evutil_addrinfo **ai)
//| {
//| 	/* Now we run through the list and set the ports on all of the
//| 	 * results where ports would make sense. */
//| 	for ( ; *ai; ai = &(*ai)->ai_next) {
//| 		struct sockaddr *sa = (*ai)->ai_addr;
//| 		if (sa && sa->sa_family == AF_INET) {
//| 			struct sockaddr_in *sin = (struct sockaddr_in*)sa;
//| 			sin->sin_port = htons(port);
//| 		} else if (sa && sa->sa_family == AF_INET6) {
//| 			struct sockaddr_in6 *sin6 = (struct sockaddr_in6*)sa;
//| 			sin6->sin6_port = htons(port);
//| 		} else {
//| 			/* A numeric port makes no sense here; remove this one
//| 			 * from the list. */
//| 			struct evutil_addrinfo *victim = *ai;
//| 			*ai = victim->ai_next;
//| 			victim->ai_next = NULL;
//| 			freeaddrinfo(victim);
//| 		}
//| 	}
//| }
//|
//| static int
//| apply_socktype_protocol_hack(struct evutil_addrinfo *ai)
//| {
//| 	struct evutil_addrinfo *ai_new;
//| 	for (; ai; ai = ai->ai_next) {
//| 		evutil_getaddrinfo_infer_protocols(ai);
//| 		if (ai->ai_socktype || ai->ai_protocol)
//| 			continue;
//| 		ai_new = mm_malloc(sizeof(*ai_new));
//| 		if (!ai_new)
//| 			return -1;
//| 		memcpy(ai_new, ai, sizeof(*ai_new));
//| 		ai->ai_socktype = SOCK_STREAM;
//| 		ai->ai_protocol = IPPROTO_TCP;
//| 		ai_new->ai_socktype = SOCK_DGRAM;
//| 		ai_new->ai_protocol = IPPROTO_UDP;
//|
//| 		ai_new->ai_next = ai->ai_next;
//| 		ai->ai_next = ai_new;
//| 	}
//| 	return 0;
//| }
//| #endif
//|
//| int
//| evutil_getaddrinfo(const char *nodename, const char *servname,
//|     const struct evutil_addrinfo *hints_in, struct evutil_addrinfo **res)
//| {
//| #ifdef USE_NATIVE_GETADDRINFO
//| 	struct evutil_addrinfo hints;
//| 	int portnum=-1, need_np_hack, err;
//|
//| 	if (hints_in) {
//| 		memcpy(&hints, hints_in, sizeof(hints));
//| 	} else {
//| 		memset(&hints, 0, sizeof(hints));
//| 		hints.ai_family = PF_UNSPEC;
//| 	}
//|
//| #ifndef AI_ADDRCONFIG
//| 	/* Not every system has AI_ADDRCONFIG, so fake it. */
//| 	if (hints.ai_family == PF_UNSPEC &&
//| 	    (hints.ai_flags & EVUTIL_AI_ADDRCONFIG)) {
//| 		evutil_adjust_hints_for_addrconfig_(&hints);
//| 	}
//| #endif
//|
//| #ifndef AI_NUMERICSERV
//| 	/* Not every system has AI_NUMERICSERV, so fake it. */
//| 	if (hints.ai_flags & EVUTIL_AI_NUMERICSERV) {
//| 		if (servname && parse_numeric_servname(servname)<0)
//| 			return EVUTIL_EAI_NONAME;
//| 	}
//| #endif
//|
//| 	/* Enough operating systems handle enough common non-resolve
//| 	 * cases here weirdly enough that we are better off just
//| 	 * overriding them.  For example:
//| 	 *
//| 	 * - Windows doesn't like to infer the protocol from the
//| 	 *   socket type, or fill in socket or protocol types much at
//| 	 *   all.  It also seems to do its own broken implicit
//| 	 *   always-on version of AI_ADDRCONFIG that keeps it from
//| 	 *   ever resolving even a literal IPv6 address when
//| 	 *   ai_addrtype is PF_UNSPEC.
//| 	 */
//| #ifdef _WIN32
//| 	{
//| 		int tmp_port;
//| 		err = evutil_getaddrinfo_common_(nodename,servname,&hints,
//| 		    res, &tmp_port);
//| 		if (err == 0 ||
//| 		    err == EVUTIL_EAI_MEMORY ||
//| 		    err == EVUTIL_EAI_NONAME)
//| 			return err;
//| 		/* If we make it here, the system getaddrinfo can
//| 		 * have a crack at it. */
//| 	}
//| #endif
//|
//| 	/* See documentation for need_numeric_port_hack above.*/
//| 	need_np_hack = need_numeric_port_hack() && servname && !hints.ai_socktype
//| 	    && ((portnum=parse_numeric_servname(servname)) >= 0);
//| 	if (need_np_hack) {
//| 		if (!nodename)
//| 			return evutil_getaddrinfo_common_(
//| 				NULL,servname,&hints, res, &portnum);
//| 		servname = NULL;
//| 	}
//|
//| 	if (need_socktype_protocol_hack()) {
//| 		evutil_getaddrinfo_infer_protocols(&hints);
//| 	}
//|
//| 	/* Make sure that we didn't actually steal any AI_FLAGS values that
//| 	 * the system is using.  (This is a constant expression, and should ge
//| 	 * optimized out.)
//| 	 *
//| 	 * XXXX Turn this into a compile-time failure rather than a run-time
//| 	 * failure.
//| 	 */
//| 	EVUTIL_ASSERT((ALL_NONNATIVE_AI_FLAGS & ALL_NATIVE_AI_FLAGS) == 0);
//|
//| 	/* Clear any flags that only libevent understands. */
//| 	hints.ai_flags &= ~ALL_NONNATIVE_AI_FLAGS;
//|
//| 	err = getaddrinfo(nodename, servname, &hints, res);
//| 	if (need_np_hack)
//| 		apply_numeric_port_hack(portnum, res);
//|
//| 	if (need_socktype_protocol_hack()) {
//| 		if (apply_socktype_protocol_hack(*res) < 0) {
//| 			evutil_freeaddrinfo(*res);
//| 			*res = NULL;
//| 			return EVUTIL_EAI_MEMORY;
//| 		}
//| 	}
//| 	return err;
//| #else
//| 	int port=0, err;
//| 	struct hostent *ent = NULL;
//| 	struct evutil_addrinfo hints;
//|
//| 	if (hints_in) {
//| 		memcpy(&hints, hints_in, sizeof(hints));
//| 	} else {
//| 		memset(&hints, 0, sizeof(hints));
//| 		hints.ai_family = PF_UNSPEC;
//| 	}
//|
//| 	evutil_adjust_hints_for_addrconfig_(&hints);
//|
//| 	err = evutil_getaddrinfo_common_(nodename, servname, &hints, res, &port);
//| 	if (err != EVUTIL_EAI_NEED_RESOLVE) {
//| 		/* We either succeeded or failed.  No need to continue */
//| 		return err;
//| 	}
//|
//| 	err = 0;
//| 	/* Use any of the various gethostbyname_r variants as available. */
//| 	{
//| #ifdef EVENT__HAVE_GETHOSTBYNAME_R_6_ARG
//| 		/* This one is what glibc provides. */
//| 		char buf[2048];
//| 		struct hostent hostent;
//| 		int r;
//| 		r = gethostbyname_r(nodename, &hostent, buf, sizeof(buf), &ent,
//| 		    &err);
//| #elif defined(EVENT__HAVE_GETHOSTBYNAME_R_5_ARG)
//| 		char buf[2048];
//| 		struct hostent hostent;
//| 		ent = gethostbyname_r(nodename, &hostent, buf, sizeof(buf),
//| 		    &err);
//| #elif defined(EVENT__HAVE_GETHOSTBYNAME_R_3_ARG)
//| 		struct hostent_data data;
//| 		struct hostent hostent;
//| 		memset(&data, 0, sizeof(data));
//| 		err = gethostbyname_r(nodename, &hostent, &data);
//| 		ent = err ? NULL : &hostent;
//| #else
//| 		/* fall back to gethostbyname. */
//| 		/* XXXX This needs a lock everywhere but Windows. */
//| 		ent = gethostbyname(nodename);
//| #ifdef _WIN32
//| 		err = WSAGetLastError();
//| #else
//| 		err = h_errno;
//| #endif
//| #endif
//|
//| 		/* Now we have either ent or err set. */
//| 		if (!ent) {
//| 			/* XXX is this right for windows ? */
//| 			switch (err) {
//| 			case TRY_AGAIN:
//| 				return EVUTIL_EAI_AGAIN;
//| 			case NO_RECOVERY:
//| 			default:
//| 				return EVUTIL_EAI_FAIL;
//| 			case HOST_NOT_FOUND:
//| 				return EVUTIL_EAI_NONAME;
//| 			case NO_ADDRESS:
//| #if NO_DATA != NO_ADDRESS
//| 			case NO_DATA:
//| #endif
//| 				return EVUTIL_EAI_NODATA;
//| 			}
//| 		}
//|
//| 		if (ent->h_addrtype != hints.ai_family &&
//| 		    hints.ai_family != PF_UNSPEC) {
//| 			/* This wasn't the type we were hoping for.  Too bad
//| 			 * we never had a chance to ask gethostbyname for what
//| 			 * we wanted. */
//| 			return EVUTIL_EAI_NONAME;
//| 		}
//|
//| 		/* Make sure we got _some_ answers. */
//| 		if (ent->h_length == 0)
//| 			return EVUTIL_EAI_NODATA;
//|
//| 		/* If we got an address type we don't know how to make a
//| 		   sockaddr for, give up. */
//| 		if (ent->h_addrtype != PF_INET && ent->h_addrtype != PF_INET6)
//| 			return EVUTIL_EAI_FAMILY;
//|
//| 		*res = addrinfo_from_hostent(ent, port, &hints);
//| 		if (! *res)
//| 			return EVUTIL_EAI_MEMORY;
//| 	}
//|
//| 	return 0;
//| #endif
//| }
//|
//| void
//| evutil_freeaddrinfo(struct evutil_addrinfo *ai)
//| {
//| #ifdef EVENT__HAVE_GETADDRINFO
//| 	if (!(ai->ai_flags & EVUTIL_AI_LIBEVENT_ALLOCATED)) {
//| 		freeaddrinfo(ai);
//| 		return;
//| 	}
//| #endif
//| 	while (ai) {
//| 		struct evutil_addrinfo *next = ai->ai_next;
//| 		if (ai->ai_canonname)
//| 			mm_free(ai->ai_canonname);
//| 		mm_free(ai);
//| 		ai = next;
//| 	}
//| }
//|
//| static evdns_getaddrinfo_fn evdns_getaddrinfo_impl = NULL;
//| static evdns_getaddrinfo_cancel_fn evdns_getaddrinfo_cancel_impl = NULL;
//|
//| void
//| evutil_set_evdns_getaddrinfo_fn_(evdns_getaddrinfo_fn fn)
//| {
//| 	if (!evdns_getaddrinfo_impl)
//| 		evdns_getaddrinfo_impl = fn;
//| }
//| void
//| evutil_set_evdns_getaddrinfo_cancel_fn_(evdns_getaddrinfo_cancel_fn fn)
//| {
//| 	if (!evdns_getaddrinfo_cancel_impl)
//| 		evdns_getaddrinfo_cancel_impl = fn;
//| }
//|
//| /* Internal helper function: act like evdns_getaddrinfo if dns_base is set;
//|  * otherwise do a blocking resolve and pass the result to the callback in the
//|  * way that evdns_getaddrinfo would.
//|  */
//| struct evdns_getaddrinfo_request *evutil_getaddrinfo_async_(
//|     struct evdns_base *dns_base,
//|     const char *nodename, const char *servname,
//|     const struct evutil_addrinfo *hints_in,
//|     void (*cb)(int, struct evutil_addrinfo *, void *), void *arg)
//| {
//| 	if (dns_base && evdns_getaddrinfo_impl) {
//| 		return evdns_getaddrinfo_impl(
//| 			dns_base, nodename, servname, hints_in, cb, arg);
//| 	} else {
//| 		struct evutil_addrinfo *ai=NULL;
//| 		int err;
//| 		err = evutil_getaddrinfo(nodename, servname, hints_in, &ai);
//| 		cb(err, ai, arg);
//| 		return NULL;
//| 	}
//| }
//|
//| void evutil_getaddrinfo_cancel_async_(struct evdns_getaddrinfo_request *data)
//| {
//| 	if (evdns_getaddrinfo_cancel_impl && data) {
//| 		evdns_getaddrinfo_cancel_impl(data);
//| 	}
//| }
//|
//| const char *
//| evutil_gai_strerror(int err)
//| {
//| 	/* As a sneaky side-benefit, this case statement will get most
//| 	 * compilers to tell us if any of the error codes we defined
//| 	 * conflict with the platform's native error codes. */
//| 	switch (err) {
//| 	case EVUTIL_EAI_CANCEL:
//| 		return "Request canceled";
//| 	case 0:
//| 		return "No error";
//|
//| 	case EVUTIL_EAI_ADDRFAMILY:
//| 		return "address family for nodename not supported";
//| 	case EVUTIL_EAI_AGAIN:
//| 		return "temporary failure in name resolution";
//| 	case EVUTIL_EAI_BADFLAGS:
//| 		return "invalid value for ai_flags";
//| 	case EVUTIL_EAI_FAIL:
//| 		return "non-recoverable failure in name resolution";
//| 	case EVUTIL_EAI_FAMILY:
//| 		return "ai_family not supported";
//| 	case EVUTIL_EAI_MEMORY:
//| 		return "memory allocation failure";
//| 	case EVUTIL_EAI_NODATA:
//| 		return "no address associated with nodename";
//| 	case EVUTIL_EAI_NONAME:
//| 		return "nodename nor servname provided, or not known";
//| 	case EVUTIL_EAI_SERVICE:
//| 		return "servname not supported for ai_socktype";
//| 	case EVUTIL_EAI_SOCKTYPE:
//| 		return "ai_socktype not supported";
//| 	case EVUTIL_EAI_SYSTEM:
//| 		return "system error";
//| 	default:
//| #if defined(USE_NATIVE_GETADDRINFO) && defined(_WIN32)
//| 		return gai_strerrorA(err);
//| #elif defined(USE_NATIVE_GETADDRINFO)
//| 		return gai_strerror(err);
//| #else
//| 		return "Unknown error code";
//| #endif
//| 	}
//| }
//|
//| #ifdef _WIN32
//| /* destructively remove a trailing line terminator from s */
//| static void
//| chomp (char *s)
//| {
//| 	size_t len;
//| 	if (s && (len = strlen (s)) > 0 && s[len - 1] == '\n') {
//| 		s[--len] = 0;
//| 		if (len > 0 && s[len - 1] == '\r')
//| 			s[--len] = 0;
//| 	}
//| }
//|
//| /* FormatMessage returns allocated strings, but evutil_socket_error_to_string
//|  * is supposed to return a string which is good indefinitely without having
//|  * to be freed.  To make this work without leaking memory, we cache the
//|  * string the first time FormatMessage is called on a particular error
//|  * code, and then return the cached string on subsequent calls with the
//|  * same code.  The strings aren't freed until libevent_global_shutdown
//|  * (or never).  We use a linked list to cache the errors, because we
//|  * only expect there to be a few dozen, and that should be fast enough.
//|  */
//|
//| struct cached_sock_errs_entry {
//| 	HT_ENTRY(cached_sock_errs_entry) node;
//| 	DWORD code;
//| 	char *msg; /* allocated with LocalAlloc; free with LocalFree */
//| };
//|
//| static inline unsigned
//| hash_cached_sock_errs(const struct cached_sock_errs_entry *e)
//| {
//| 	/* Use Murmur3's 32-bit finalizer as an integer hash function */
//| 	DWORD h = e->code;
//| 	h ^= h >> 16;
//| 	h *= 0x85ebca6b;
//| 	h ^= h >> 13;
//| 	h *= 0xc2b2ae35;
//| 	h ^= h >> 16;
//| 	return h;
//| }
//|
//| static inline int
//| eq_cached_sock_errs(const struct cached_sock_errs_entry *a,
//| 		    const struct cached_sock_errs_entry *b)
//| {
//| 	return a->code == b->code;
//| }
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| static void *windows_socket_errors_lock_ = NULL;
//| #endif
//|
//| static HT_HEAD(cached_sock_errs_map, cached_sock_errs_entry)
//|      windows_socket_errors = HT_INITIALIZER();
//|
//| HT_PROTOTYPE(cached_sock_errs_map,
//| 	     cached_sock_errs_entry,
//| 	     node,
//| 	     hash_cached_sock_errs,
//| 	     eq_cached_sock_errs);
//|
//| HT_GENERATE(cached_sock_errs_map,
//| 	    cached_sock_errs_entry,
//| 	    node,
//| 	    hash_cached_sock_errs,
//| 	    eq_cached_sock_errs,
//| 	    0.5,
//| 	    mm_malloc,
//| 	    mm_realloc,
//| 	    mm_free);
//|
//| /** Equivalent to strerror, but for windows socket errors. */
//| const char *
//| evutil_socket_error_to_string(int errcode)
//| {
//| 	struct cached_sock_errs_entry *errs, *newerr, find;
//| 	char *msg = NULL;
//|
//| 	EVLOCK_LOCK(windows_socket_errors_lock_, 0);
//|
//| 	find.code = errcode;
//| 	errs = HT_FIND(cached_sock_errs_map, &windows_socket_errors, &find);
//| 	if (errs) {
//| 		msg = errs->msg;
//| 		goto done;
//| 	}
//|
//| 	if (0 != FormatMessageA(FORMAT_MESSAGE_FROM_SYSTEM |
//| 			       FORMAT_MESSAGE_IGNORE_INSERTS |
//| 			       FORMAT_MESSAGE_ALLOCATE_BUFFER,
//| 			       NULL, errcode, 0, (char *)&msg, 0, NULL))
//| 		chomp (msg);	/* because message has trailing newline */
//| 	else {
//| 		size_t len = 50;
//| 		/* use LocalAlloc because FormatMessage does */
//| 		msg = LocalAlloc(LMEM_FIXED, len);
//| 		if (!msg) {
//| 			msg = (char *)"LocalAlloc failed during Winsock error";
//| 			goto done;
//| 		}
//| 		evutil_snprintf(msg, len, "winsock error 0x%08x", errcode);
//| 	}
//|
//| 	newerr = (struct cached_sock_errs_entry *)
//| 		mm_malloc(sizeof (struct cached_sock_errs_entry));
//|
//| 	if (!newerr) {
//| 		LocalFree(msg);
//| 		msg = (char *)"malloc failed during Winsock error";
//| 		goto done;
//| 	}
//|
//| 	newerr->code = errcode;
//| 	newerr->msg = msg;
//| 	HT_INSERT(cached_sock_errs_map, &windows_socket_errors, newerr);
//|
//|  done:
//| 	EVLOCK_UNLOCK(windows_socket_errors_lock_, 0);
//|
//| 	return msg;
//| }
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| int
//| evutil_global_setup_locks_(const int enable_locks)
//| {
//| 	EVTHREAD_SETUP_GLOBAL_LOCK(windows_socket_errors_lock_, 0);
//| 	return 0;
//| }
//| #endif
//|
//| static void
//| evutil_free_sock_err_globals(void)
//| {
//| 	struct cached_sock_errs_entry **errs, *tofree;
//|
//| 	for (errs = HT_START(cached_sock_errs_map, &windows_socket_errors)
//| 		     ; errs; ) {
//| 		tofree = *errs;
//| 		errs = HT_NEXT_RMV(cached_sock_errs_map,
//| 				   &windows_socket_errors,
//| 				   errs);
//| 		LocalFree(tofree->msg);
//| 		mm_free(tofree);
//| 	}
//|
//| 	HT_CLEAR(cached_sock_errs_map, &windows_socket_errors);
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| 	if (windows_socket_errors_lock_ != NULL) {
//| 		EVTHREAD_FREE_LOCK(windows_socket_errors_lock_, 0);
//| 		windows_socket_errors_lock_ = NULL;
//| 	}
//| #endif
//| }
//|
//| #else
//|
//| #ifndef EVENT__DISABLE_THREAD_SUPPORT
//| int
//| evutil_global_setup_locks_(const int enable_locks)
//| {
//| 	return 0;
//| }
//| #endif
//|
//| static void
//| evutil_free_sock_err_globals(void)
//| {
//| }
//|
//| #endif
//|
//| int
//| evutil_snprintf(char *buf, size_t buflen, const char *format, ...)
//| {
//| 	int r;
//| 	va_list ap;
//| 	va_start(ap, format);
//| 	r = evutil_vsnprintf(buf, buflen, format, ap);
//| 	va_end(ap);
//| 	return r;
//| }
//|
//| int
//| evutil_vsnprintf(char *buf, size_t buflen, const char *format, va_list ap)
//| {
//| 	int r;
//| 	if (!buflen)
//| 		return 0;
//| #if (defined(_MSC_VER) && _MSC_VER < 1900) || (defined(WIN32) && (!defined(__USE_MINGW_ANSI_STDIO) || (__USE_MINGW_ANSI_STDIO + 0) == 0))
//| 	r = _vsnprintf(buf, buflen, format, ap);
//| 	if (r < 0)
//| 		r = _vscprintf(format, ap);
//| #elif defined(sgi)
//| 	/* Make sure we always use the correct vsnprintf on IRIX */
//| 	extern int      _xpg5_vsnprintf(char * __restrict,
//| 		__SGI_LIBC_NAMESPACE_QUALIFIER size_t,
//| 		const char * __restrict, /* va_list */ char *);
//|
//| 	r = _xpg5_vsnprintf(buf, buflen, format, ap);
//| #else
//| 	r = vsnprintf(buf, buflen, format, ap);
//| #endif
//| 	buf[buflen-1] = '\0';
//| 	return r;
//| }
//|
//| #define USE_INTERNAL_NTOP
//| #define USE_INTERNAL_PTON
//|
// [no-equivalent: evutil.c 1-1894: the rest of libevent's evutil.c; its socket helpers are ported in sys_net.rs, the others are not used by Transmission]
// ---- RW-08: address text on std, with libevent's own rules (Rust-only; [deviation: net.031]).
// The bundled libevent is built with EVENT__HAVE_INET_NTOP/EVENT__HAVE_INET_PTON 0, so upstream's evutil_inet_ntop,
// evutil_inet_pton and evutil_parse_sockaddr_port (third-party/libevent/evutil.c) never call the libc functions. These
// are line-by-line ports of those three; the tests in tests/net_test.rs (rw08_*) pin them against the libevent code.

// [gap: Rust-only] c_isspace, c_strtoul10, c_atoi and scan_dotted_quad stand in for the libc isspace/strtoul/atoi/sscanf that the C code below calls
// C isspace() in the "C" locale
fn c_isspace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

// strtoul(s, &end, 10) on a 64-bit long: whitespace, optional sign, digits (saturating; '-' negates modulo 2^64).
// Returns the value and the number of bytes consumed (0 when no digit was found, as strtoul sets end = s).
fn c_strtoul10(s: &[u8]) -> (u64, usize) {
    let mut i = 0;
    while i < s.len() && c_isspace(s[i]) {
        i += 1;
    }
    let neg = i < s.len() && s[i] == b'-';
    if i < s.len() && (s[i] == b'-' || s[i] == b'+') {
        i += 1;
    }
    let start = i;
    let mut value: Option<u64> = Some(0);
    while i < s.len() && s[i].is_ascii_digit() {
        value = value.and_then(|v| v.checked_mul(10)).and_then(|v| v.checked_add(u64::from(s[i] - b'0')));
        i += 1;
    }
    if i == start {
        return (0, 0);
    }
    (value.map_or(u64::MAX, |v| if neg { v.wrapping_neg() } else { v }), i)
}

// atoi(s) == (int)strtol(s, NULL, 10) on a 64-bit long: saturating at the long limits, then truncated to int
fn c_atoi(s: &[u8]) -> i32 {
    let mut i = 0;
    while i < s.len() && c_isspace(s[i]) {
        i += 1;
    }
    let neg = i < s.len() && s[i] == b'-';
    if i < s.len() && (s[i] == b'-' || s[i] == b'+') {
        i += 1;
    }
    let mut value: i128 = 0;
    while i < s.len() && s[i].is_ascii_digit() {
        value = (value * 10 + i128::from(s[i] - b'0')).min(i128::from(i64::MAX) + 1);
        i += 1;
    }
    let value = if neg { (-value).max(i128::from(i64::MIN)) } else { value.min(i128::from(i64::MAX)) };
    value as i64 as i32
}

// sscanf(s, "%u.%u.%u.%u%c", ...) == 4: four %u conversions (each skips whitespace and takes an optional sign, then
// strtoul's value cast to unsigned int), literal dots, and nothing after the fourth number
fn scan_dotted_quad(s: &[u8]) -> Option<[u32; 4]> {
    let mut out = [0u32; 4];
    let mut pos = 0;
    for (k, slot) in out.iter_mut().enumerate() {
        if k > 0 {
            if s.get(pos) != Some(&b'.') {
                return None;
            }
            pos += 1;
        }
        let (value, used) = c_strtoul10(&s[pos..]);
        if used == 0 {
            return None;
        }
        *slot = value as u32;
        pos += used;
    }
    (pos == s.len()).then_some(out)
}

//| const char *
//| evutil_inet_ntop(int af, const void *src, char *dst, size_t len)
//| {
//| #if defined(EVENT__HAVE_INET_NTOP) && !defined(USE_INTERNAL_NTOP)
//| 	return inet_ntop(af, src, dst, len);
//| #else
// [no-equivalent: the C signature (af, void*, char*, size_t) and the libc inet_ntop branch (EVENT__HAVE_INET_NTOP is 0): Rust takes a tr_address and a byte slice]
// evutil_inet_ntop into out: the name and a NUL. IPv4 needs room for the NUL; IPv6 fails only when the name is longer
// than out and is otherwise strlcpy()d (cut to out.len() - 1 bytes). Returns the length written before the NUL.
pub(crate) fn inet_ntop(addr: &tr_address, out: &mut [u8]) -> Option<usize> {
//| 	if (af == AF_INET) {
//| 		const struct in_addr *in = src;
//| 		const ev_uint32_t a = ntohl(in->s_addr);
//| 		int r;
//| 		r = evutil_snprintf(dst, len, "%d.%d.%d.%d",
//| 		    (int)(ev_uint8_t)((a>>24)&0xff),
//| 		    (int)(ev_uint8_t)((a>>16)&0xff),
//| 		    (int)(ev_uint8_t)((a>>8 )&0xff),
//| 		    (int)(ev_uint8_t)((a    )&0xff));
//| 		if (r<0||(size_t)r>=len)
//| 			return NULL;
//| 		else
//| 			return dst;
    let name = if let Some(o) = addr.v4_octets() {
        let name = std::net::Ipv4Addr::from(o).to_string().into_bytes();
        if name.len() >= out.len() {
            return None;
        }
        name
//| #ifdef AF_INET6
//| 	} else if (af == AF_INET6) {
//| 		const struct in6_addr *addr = src;
//| 		char buf[64], *cp;
//| 		int longestGapLen = 0, longestGapPos = -1, i,
//| 			curGapPos = -1, curGapLen = 0;
//| 		ev_uint16_t words[8];
//| 		for (i = 0; i < 8; ++i) {
//| 			words[i] =
//| 			    (((ev_uint16_t)addr->s6_addr[2*i])<<8) + addr->s6_addr[2*i+1];
//| 		}
//| 		if (words[0] == 0 && words[1] == 0 && words[2] == 0 && words[3] == 0 &&
//| 		    words[4] == 0 && ((words[5] == 0 && words[6] && words[7]) ||
//| 			(words[5] == 0xffff))) {
    } else if let Some(b) = addr.v6_octets() {
        // std prints an IPv4-compatible address in hex; libevent prints it dotted when words 6 and 7 are both non-zero
        let name = if b[..12] == [0u8; 12] && b[12..14] != [0, 0] && b[14..16] != [0, 0] {
//| 			/* This is an IPv4 address. */
//| 			if (words[5] == 0) {
//| 				evutil_snprintf(buf, sizeof(buf), "::%d.%d.%d.%d",
//| 				    addr->s6_addr[12], addr->s6_addr[13],
//| 				    addr->s6_addr[14], addr->s6_addr[15]);
//| 			} else {
//| 				evutil_snprintf(buf, sizeof(buf), "::%x:%d.%d.%d.%d", words[5],
//| 				    addr->s6_addr[12], addr->s6_addr[13],
//| 				    addr->s6_addr[14], addr->s6_addr[15]);
//| 			}
//| 			if (strlen(buf) > len)
//| 				return NULL;
//| 			strlcpy(dst, buf, len);
//| 			return dst;
//| 		}
// [no-equivalent: evutil.c 1927 (words[5] == 0xffff) and 1933-1937 ("::%x:%d.%d.%d.%d"): an IPv4-mapped address goes to std's Ipv6Addr Display below, which prints the same "::ffff:a.b.c.d" (regress_util.c:100 pins it)]
            format!("::{}.{}.{}.{}", b[12], b[13], b[14], b[15]).into_bytes()
        } else {
//| 		i = 0;
//| 		while (i < 8) {
//| 			if (words[i] == 0) {
//| 				curGapPos = i++;
//| 				curGapLen = 1;
//| 				while (i<8 && words[i] == 0) {
//| 					++i; ++curGapLen;
//| 				}
//| 				if (curGapLen > longestGapLen) {
//| 					longestGapPos = curGapPos;
//| 					longestGapLen = curGapLen;
//| 				}
//| 			} else {
//| 				++i;
//| 			}
//| 		}
//| 		if (longestGapLen<=1)
//| 			longestGapPos = -1;
//|
//| 		cp = buf;
//| 		for (i = 0; i < 8; ++i) {
//| 			if (words[i] == 0 && longestGapPos == i) {
//| 				if (i == 0)
//| 					*cp++ = ':';
//| 				*cp++ = ':';
//| 				while (i < 8 && words[i] == 0)
//| 					++i;
//| 				--i; /* to compensate for loop increment. */
//| 			} else {
//| 				evutil_snprintf(cp,
//| 								sizeof(buf)-(cp-buf), "%x", (unsigned)words[i]);
//| 				cp += strlen(cp);
//| 				if (i != 7)
//| 					*cp++ = ':';
//| 			}
//| 		}
//| 		*cp = '\0';
// [no-equivalent: evutil.c 1943-1979 (longest-zero-run compression and word printing): std's Ipv6Addr Display does it]
            std::net::Ipv6Addr::from(b).to_string().into_bytes()
        };
//| 		if (strlen(buf) > len)
//| 			return NULL;
//| 		strlcpy(dst, buf, len);
//| 		return dst;
        if name.len() > out.len() {
            return None;
        }
        name
//| #endif
//| 	} else {
//| 		return NULL;
//| 	}
    } else {
        return None;
    };
//| #endif
//| }
//|
    let len = name.len().min(out.len() - 1);
    out[..len].copy_from_slice(&name[..len]);
    out[len] = 0;
    Some(len)
}
//| int
//| evutil_inet_pton_scope(int af, const char *src, void *dst, unsigned *indexp)
//| {
//| 	int r;
//| 	unsigned if_index;
//| 	char *check, *cp, *tmp_src;
//|
//| 	*indexp = 0; /* Reasonable default */
//|
//| 	/* Bail out if not IPv6 */
//| 	if (af != AF_INET6)
//| 		return evutil_inet_pton(af, src, dst);
//|
// [no-equivalent: af and indexp: the Rust function is IPv6 only and drops the scope id (tr_address has no field for it, as upstream)]
//| 	cp = strchr(src, '%');
//|
//| 	/* Bail out if no zone ID */
//| 	if (cp == NULL)
//| 		return evutil_inet_pton(af, src, dst);
// evutil_inet_pton_scope(AF_INET6, ...): a "%zone" suffix must name an interface or be a whole strtoul() number; the
// scope id itself is dropped (tr_address has no field for it, as upstream)
pub(crate) fn inet_pton6_scope(src: &[u8]) -> Option<[u8; 16]> {
    let Some(pct) = src.iter().position(|&c| c == b'%') else {
        return inet_pton6(src);
    };
//|
//| 	if_index = if_nametoindex(cp + 1);
//| 	if (if_index == 0) {
//| 		/* Could be numeric */
//| 		if_index = strtoul(cp + 1, &check, 10);
//| 		if (check[0] != '\0')
//| 			return 0;
//| 	}
    let zone = &src[pct + 1..];
    let name = std::ffi::CString::new(zone).ok()?;
    if crate::sys_net::sys_if_nametoindex(&name) == 0 {
        let (_, used) = c_strtoul10(zone);
        if used != zone.len() {
            return None;
        }
    }
//| 	*indexp = if_index;
//| 	tmp_src = mm_strdup(src);
//| 	cp = strchr(tmp_src, '%');
//| 	*cp = '\0';
//| 	r = evutil_inet_pton(af, tmp_src, dst);
//| 	free(tmp_src);
//| 	return r;
//| }
    inet_pton6(&src[..pct])
}
//|
//| int
//| evutil_inet_pton(int af, const char *src, void *dst)
//| {
//| #if defined(EVENT__HAVE_INET_PTON) && !defined(USE_INTERNAL_PTON)
//| 	return inet_pton(af, src, dst);
//| #else
// [no-equivalent: the libc inet_pton branch (EVENT__HAVE_INET_PTON is 0) and the af dispatch: one Rust function per family]
//| 	if (af == AF_INET) {
//| 		unsigned a,b,c,d;
//| 		char more;
//| 		struct in_addr *addr = dst;
//| 		if (sscanf(src, "%u.%u.%u.%u%c", &a,&b,&c,&d,&more) != 4)
//| 			return 0;
//| 		if (a > 255) return 0;
//| 		if (b > 255) return 0;
//| 		if (c > 255) return 0;
//| 		if (d > 255) return 0;
//| 		addr->s_addr = htonl((a<<24) | (b<<16) | (c<<8) | d);
//| 		return 1;
// evutil_inet_pton(AF_INET, ...)
pub(crate) fn inet_pton4(s: &[u8]) -> Option<[u8; 4]> {
    let [a, b, c, d] = scan_dotted_quad(s)?;
    if a > 255 || b > 255 || c > 255 || d > 255 {
        return None;
    }
    Some([a as u8, b as u8, c as u8, d as u8])
}

//| #ifdef AF_INET6
//| 	} else if (af == AF_INET6) {
//| 		struct in6_addr *out = dst;
//| 		ev_uint16_t words[8];
//| 		int gapPos = -1, i, setWords=0;
//| 		const char *dot = strchr(src, '.');
//| 		const char *eow; /* end of words. */
// evutil_inet_pton(AF_INET6, ...)
pub(crate) fn inet_pton6(src: &[u8]) -> Option<[u8; 16]> {
    let at = |i: usize| src.get(i).copied().unwrap_or(0);
    let mut words = [0u16; 8];
    let mut gap_pos: Option<usize> = None;
    let mut set_words = 0usize;
    let dot = src.iter().position(|&c| c == b'.');
//| 		if (dot == src)
//| 			return 0;
//| 		else if (!dot)
//| 			eow = src+strlen(src);
//| 		else {
//| 			unsigned byte1,byte2,byte3,byte4;
//| 			char more;
//| 			for (eow = dot-1; eow >= src && EVUTIL_ISDIGIT_(*eow); --eow)
//| 				;
//| 			++eow;
//|
//| 			/* We use "scanf" because some platform inet_aton()s are too lax
//| 			 * about IPv4 addresses of the form "1.2.3" */
//| 			if (sscanf(eow, "%u.%u.%u.%u%c",
//| 					   &byte1,&byte2,&byte3,&byte4,&more) != 4)
//| 				return 0;
//|
//| 			if (byte1 > 255 ||
//| 			    byte2 > 255 ||
//| 			    byte3 > 255 ||
//| 			    byte4 > 255)
//| 				return 0;
//|
//| 			words[6] = (byte1<<8) | byte2;
//| 			words[7] = (byte3<<8) | byte4;
//| 			setWords += 2;
//| 		}
    let eow = match dot {
        Some(0) => return None,
        None => src.len(),
        Some(dot) => {
            let mut eow = dot;
            while eow > 0 && src[eow - 1].is_ascii_digit() {
                eow -= 1;
            }
            let [b1, b2, b3, b4] = scan_dotted_quad(&src[eow..])?;
            if b1 > 255 || b2 > 255 || b3 > 255 || b4 > 255 {
                return None;
            }
            words[6] = ((b1 << 8) | b2) as u16;
            words[7] = ((b3 << 8) | b4) as u16;
            set_words += 2;
            eow
        }
    };
//|
//| 		i = 0;
//| 		while (src < eow) {
//| 			if (i > 7)
//| 				return 0;
    let mut i = 0usize;
    let mut p = 0usize;
    while p < eow {
        if i > 7 {
            return None;
        }
//| 			if (EVUTIL_ISXDIGIT_(*src)) {
//| 				char *next;
//| 				long r = strtol(src, &next, 16);
//| 				if (next > 4+src)
//| 					return 0;
//| 				if (next == src)
//| 					return 0;
//| 				if (r<0 || r>65536)
//| 					return 0;
//|
//| 				words[i++] = (ev_uint16_t)r;
//| 				setWords++;
//| 				src = next;
//| 				if (*src != ':' && src != eow)
//| 					return 0;
//| 				++src;
        let c = src[p];
        if c.is_ascii_hexdigit() {
            // strtol(src, &next, 16): an optional "0x" prefix, then hex digits
            let mut q = p;
            if c == b'0' && (at(p + 1) == b'x' || at(p + 1) == b'X') && at(p + 2).is_ascii_hexdigit() {
                q += 2;
            }
            while q < src.len() && src[q].is_ascii_hexdigit() {
                q += 1;
            }
            if q - p > 4 {
                return None;
            }
            let digits = &src[p..q];
            let digits = if digits.len() > 2 && (digits[1] == b'x' || digits[1] == b'X') { &digits[2..] } else { digits };
            words[i] = digits.iter().fold(0u16, |v, &d| (v << 4) | (d as char).to_digit(16).unwrap_or(0) as u16);
            i += 1;
            set_words += 1;
            p = q;
            if at(p) != b':' && p != eow {
                return None;
            }
            p += 1;
//| 			} else if (*src == ':' && i > 0 && gapPos==-1) {
//| 				gapPos = i;
//| 				++src;
//| 			} else if (*src == ':' && i == 0 && src[1] == ':' && gapPos==-1) {
//| 				gapPos = i;
//| 				src += 2;
//| 			} else {
//| 				return 0;
//| 			}
        } else if c == b':' && i > 0 && gap_pos.is_none() {
            gap_pos = Some(i);
            p += 1;
        } else if c == b':' && i == 0 && at(p + 1) == b':' && gap_pos.is_none() {
            gap_pos = Some(i);
            p += 2;
        } else {
            return None;
        }
//| 		}
//|
//| 		if (setWords > 8 ||
//| 			(setWords == 8 && gapPos != -1) ||
//| 			(setWords < 8 && gapPos == -1))
//| 			return 0;
    }
    if set_words > 8 || (set_words == 8 && gap_pos.is_some()) || (set_words < 8 && gap_pos.is_none()) {
        return None;
    }
//|
//| 		if (gapPos >= 0) {
//| 			int nToMove = setWords - (dot ? 2 : 0) - gapPos;
//| 			int gapLen = 8 - setWords;
//| 			/* assert(nToMove >= 0); */
//| 			if (nToMove < 0)
//| 				return -1; /* should be impossible */
//| 			memmove(&words[gapPos+gapLen], &words[gapPos],
//| 					sizeof(ev_uint16_t)*nToMove);
//| 			memset(&words[gapPos], 0, sizeof(ev_uint16_t)*gapLen);
//| 		}
    if let Some(gap_pos) = gap_pos {
        let n_to_move = (set_words - if dot.is_some() { 2 } else { 0 }).checked_sub(gap_pos)?;
        let gap_len = 8 - set_words;
        words.copy_within(gap_pos..gap_pos + n_to_move, gap_pos + gap_len);
        words[gap_pos..gap_pos + gap_len].fill(0);
    }
//| 		for (i = 0; i < 8; ++i) {
//| 			out->s6_addr[2*i  ] = words[i] >> 8;
//| 			out->s6_addr[2*i+1] = words[i] & 0xff;
//| 		}
//|
//| 		return 1;
    let mut out = [0u8; 16];
    for (k, w) in words.iter().enumerate() {
        out[2 * k..2 * k + 2].copy_from_slice(&w.to_be_bytes());
    }
    Some(out)
}
//| #endif
//| 	} else {
//| 		return -1;
//| 	}
//| #endif
//| }
//|
// [no-equivalent: evutil.c 2131-2136, the unknown-family branch (-1): not reachable, one Rust function per family]

//| int
//| evutil_parse_sockaddr_port(const char *ip_as_string, struct sockaddr *out, int *outlen)
//| {
//| 	int port;
//| 	unsigned int if_index;
//| 	char buf[128];
//| 	const char *cp, *addr_part, *port_part;
//| 	int is_ipv6;
//| 	/* recognized formats are:
//| 	 * [ipv6]:port
//| 	 * ipv6
//| 	 * [ipv6]
//| 	 * ipv4:port
//| 	 * ipv4
//| 	 */
//|

// evutil_parse_sockaddr_port on a C string: "[v6]:port", "[v6]", "v6", "v4:port" or "v4"; the port follows atoi()
// and must be 1..=65535 when present (0 when absent)
pub(crate) fn parse_sockaddr_port(input: &[u8]) -> Option<(tr_address, u16)> {
    let s = input.split(|&c| c == 0).next().unwrap_or(&[]);
    const BUF_LEN: usize = 128;
//| 	cp = strchr(ip_as_string, ':');
//| 	if (*ip_as_string == '[') {
//| 		size_t len;
//| 		if (!(cp = strchr(ip_as_string, ']'))) {
//| 			return -1;
//| 		}
//| 		len = ( cp-(ip_as_string + 1) );
//| 		if (len > sizeof(buf)-1) {
//| 			return -1;
//| 		}
//| 		memcpy(buf, ip_as_string+1, len);
//| 		buf[len] = '\0';
//| 		addr_part = buf;
//| 		if (cp[1] == ':')
//| 			port_part = cp+2;
//| 		else
//| 			port_part = NULL;
//| 		is_ipv6 = 1;
    let colon = s.iter().position(|&c| c == b':');
    let (addr_part, port_part, is_ipv6): (&[u8], Option<&[u8]>, bool) = if s.first() == Some(&b'[') {
        let close = s.iter().position(|&c| c == b']')?;
        if close - 1 > BUF_LEN - 1 {
            return None;
        }
        let port_part = (s.get(close + 1) == Some(&b':')).then(|| &s[close + 2..]);
        (&s[1..close], port_part, true)
//| 	} else if (cp && strchr(cp+1, ':')) {
//| 		is_ipv6 = 1;
//| 		addr_part = ip_as_string;
//| 		port_part = NULL;
    } else if colon.is_some_and(|c| s[c + 1..].contains(&b':')) {
        (s, None, true)
//| 	} else if (cp) {
//| 		is_ipv6 = 0;
//| 		if (cp - ip_as_string > (int)sizeof(buf)-1) {
//| 			return -1;
//| 		}
//| 		memcpy(buf, ip_as_string, cp-ip_as_string);
//| 		buf[cp-ip_as_string] = '\0';
//| 		addr_part = buf;
//| 		port_part = cp+1;
    } else if let Some(c) = colon {
        if c > BUF_LEN - 1 {
            return None;
        }
        (&s[..c], Some(&s[c + 1..]), false)
//| 	} else {
//| 		addr_part = ip_as_string;
//| 		port_part = NULL;
//| 		is_ipv6 = 0;
//| 	}
//|
    } else {
        (s, None, false)
    };
//| 	if (port_part == NULL) {
//| 		port = 0;
//| 	} else {
//| 		port = atoi(port_part);
//| 		if (port <= 0 || port > 65535) {
//| 			return -1;
//| 		}
//| 	}
    let port = match port_part {
        None => 0,
        Some(p) => {
            let port = c_atoi(p);
            if port <= 0 || port > 65535 {
                return None;
            }
            port as u16
        }
    };
//|
//| 	if (!addr_part)
//| 		return -1; /* Should be impossible. */
//| #ifdef AF_INET6
//| 	if (is_ipv6)
//| 	{
//| 		struct sockaddr_in6 sin6;
//| 		memset(&sin6, 0, sizeof(sin6));
//| #ifdef EVENT__HAVE_STRUCT_SOCKADDR_IN6_SIN6_LEN
//| 		sin6.sin6_len = sizeof(sin6);
//| #endif
//| 		sin6.sin6_family = AF_INET6;
//| 		sin6.sin6_port = htons(port);
//| 		if (1 != evutil_inet_pton_scope(
//| 			AF_INET6, addr_part, &sin6.sin6_addr, &if_index)) {
//| 			return -1;
//| 		}
//| 		if ((int)sizeof(sin6) > *outlen)
//| 			return -1;
//| 		sin6.sin6_scope_id = if_index;
//| 		memset(out, 0, *outlen);
//| 		memcpy(out, &sin6, sizeof(sin6));
//| 		*outlen = sizeof(sin6);
//| 		return 0;
//| 	}
// [no-equivalent: evutil.c 2199-2201 (addr_part NULL check) and the sockaddr_in6 fill (sin6_*, scope id, memset/memcpy, *outlen): the Rust returns the address and port]
    if is_ipv6 {
        Some((tr_address::from_v6_octets(inet_pton6_scope(addr_part)?), port))
//| 	else
//| #endif
//| 	{
//| 		struct sockaddr_in sin;
//| 		memset(&sin, 0, sizeof(sin));
//| #ifdef EVENT__HAVE_STRUCT_SOCKADDR_IN_SIN_LEN
//| 		sin.sin_len = sizeof(sin);
//| #endif
//| 		sin.sin_family = AF_INET;
//| 		sin.sin_port = htons(port);
//| 		if (1 != evutil_inet_pton(AF_INET, addr_part, &sin.sin_addr))
//| 			return -1;
//| 		if ((int)sizeof(sin) > *outlen)
//| 			return -1;
//| 		memset(out, 0, *outlen);
//| 		memcpy(out, &sin, sizeof(sin));
//| 		*outlen = sizeof(sin);
//| 		return 0;
//| 	}
//| }
// [no-equivalent: evutil.c 2224-2242: the sockaddr_in fill, *outlen and the '1 != evutil_inet_pton' test (inet_pton4 returns an Option)]
    } else {
        Some((tr_address::from_v4_octets(inet_pton4(addr_part)?), port))
    }
}

//|
//| const char *
//| evutil_format_sockaddr_port_(const struct sockaddr *sa, char *out, size_t outlen)
//| {
//| 	char b[128];
//| 	const char *res=NULL;
//| 	int port;
//| 	if (sa->sa_family == AF_INET) {
//| 		const struct sockaddr_in *sin = (const struct sockaddr_in*)sa;
//| 		res = evutil_inet_ntop(AF_INET, &sin->sin_addr,b,sizeof(b));
//| 		port = ntohs(sin->sin_port);
//| 		if (res) {
//| 			evutil_snprintf(out, outlen, "%s:%d", b, port);
//| 			return out;
//| 		}
//| 	} else if (sa->sa_family == AF_INET6) {
//| 		const struct sockaddr_in6 *sin6 = (const struct sockaddr_in6*)sa;
//| 		res = evutil_inet_ntop(AF_INET6, &sin6->sin6_addr,b,sizeof(b));
//| 		port = ntohs(sin6->sin6_port);
//| 		if (res) {
//| 			evutil_snprintf(out, outlen, "[%s]:%d", b, port);
//| 			return out;
//| 		}
//| 	}
//|
//| 	evutil_snprintf(out, outlen, "<addr with socktype %d>",
//| 	    (int)sa->sa_family);
//| 	return out;
//| }
//|
//| int
//| evutil_sockaddr_cmp(const struct sockaddr *sa1, const struct sockaddr *sa2,
//|     int include_port)
//| {
//| 	int r;
//| 	if (0 != (r = (sa1->sa_family - sa2->sa_family)))
//| 		return r;
//|
//| 	if (sa1->sa_family == AF_INET) {
//| 		const struct sockaddr_in *sin1, *sin2;
//| 		sin1 = (const struct sockaddr_in *)sa1;
//| 		sin2 = (const struct sockaddr_in *)sa2;
//| 		if (sin1->sin_addr.s_addr < sin2->sin_addr.s_addr)
//| 			return -1;
//| 		else if (sin1->sin_addr.s_addr > sin2->sin_addr.s_addr)
//| 			return 1;
//| 		else if (include_port &&
//| 		    (r = ((int)sin1->sin_port - (int)sin2->sin_port)))
//| 			return r;
//| 		else
//| 			return 0;
//| 	}
//| #ifdef AF_INET6
//| 	else if (sa1->sa_family == AF_INET6) {
//| 		const struct sockaddr_in6 *sin1, *sin2;
//| 		sin1 = (const struct sockaddr_in6 *)sa1;
//| 		sin2 = (const struct sockaddr_in6 *)sa2;
//| 		if ((r = memcmp(sin1->sin6_addr.s6_addr, sin2->sin6_addr.s6_addr, 16)))
//| 			return r;
//| 		else if (include_port &&
//| 		    (r = ((int)sin1->sin6_port - (int)sin2->sin6_port)))
//| 			return r;
//| 		else
//| 			return 0;
//| 	}
//| #endif
//| 	return 1;
//| }
//|
//| /* Tables to implement ctypes-replacement EVUTIL_IS*() functions.  Each table
//|  * has 256 bits to look up whether a character is in some set or not.  This
//|  * fails on non-ASCII platforms, but so does every other place where we
//|  * take a char and write it onto the network.
//|  **/
//| static const ev_uint32_t EVUTIL_ISALPHA_TABLE[8] =
//|   { 0, 0, 0x7fffffe, 0x7fffffe, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISALNUM_TABLE[8] =
//|   { 0, 0x3ff0000, 0x7fffffe, 0x7fffffe, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISSPACE_TABLE[8] = { 0x3e00, 0x1, 0, 0, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISXDIGIT_TABLE[8] =
//|   { 0, 0x3ff0000, 0x7e, 0x7e, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISDIGIT_TABLE[8] = { 0, 0x3ff0000, 0, 0, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISPRINT_TABLE[8] =
//|   { 0, 0xffffffff, 0xffffffff, 0x7fffffff, 0, 0, 0, 0x0 };
//| static const ev_uint32_t EVUTIL_ISUPPER_TABLE[8] = { 0, 0, 0x7fffffe, 0, 0, 0, 0, 0 };
//| static const ev_uint32_t EVUTIL_ISLOWER_TABLE[8] = { 0, 0, 0, 0x7fffffe, 0, 0, 0, 0 };
//| /* Upper-casing and lowercasing tables to map characters to upper/lowercase
//|  * equivalents. */
//| static const unsigned char EVUTIL_TOUPPER_TABLE[256] = {
//|   0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,
//|   16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,
//|   32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,
//|   48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,
//|   64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,
//|   80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,
//|   96,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,
//|   80,81,82,83,84,85,86,87,88,89,90,123,124,125,126,127,
//|   128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
//|   144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,
//|   160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,
//|   176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,
//|   192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,
//|   208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,
//|   224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,
//|   240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,
//| };
//| static const unsigned char EVUTIL_TOLOWER_TABLE[256] = {
//|   0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,
//|   16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,
//|   32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,
//|   48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,
//|   64,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,
//|   112,113,114,115,116,117,118,119,120,121,122,91,92,93,94,95,
//|   96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,
//|   112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,
//|   128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,
//|   144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,
//|   160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,
//|   176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,
//|   192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,
//|   208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,
//|   224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,
//|   240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,
//| };
//|
//| #define IMPL_CTYPE_FN(name)						\
//| 	int EVUTIL_##name##_(char c) {					\
//| 		ev_uint8_t u = c;					\
//| 		return !!(EVUTIL_##name##_TABLE[(u >> 5) & 7] & (1U << (u & 31))); \
//| 	}
//| IMPL_CTYPE_FN(ISALPHA)
//| IMPL_CTYPE_FN(ISALNUM)
//| IMPL_CTYPE_FN(ISSPACE)
//| IMPL_CTYPE_FN(ISDIGIT)
//| IMPL_CTYPE_FN(ISXDIGIT)
//| IMPL_CTYPE_FN(ISPRINT)
//| IMPL_CTYPE_FN(ISLOWER)
//| IMPL_CTYPE_FN(ISUPPER)
//|
//| char EVUTIL_TOLOWER_(char c)
//| {
//| 	return ((char)EVUTIL_TOLOWER_TABLE[(ev_uint8_t)c]);
//| }
//| char EVUTIL_TOUPPER_(char c)
//| {
//| 	return ((char)EVUTIL_TOUPPER_TABLE[(ev_uint8_t)c]);
//| }
//| int
//| evutil_ascii_strcasecmp(const char *s1, const char *s2)
//| {
//| 	char c1, c2;
//| 	while (1) {
//| 		c1 = EVUTIL_TOLOWER_(*s1++);
//| 		c2 = EVUTIL_TOLOWER_(*s2++);
//| 		if (c1 < c2)
//| 			return -1;
//| 		else if (c1 > c2)
//| 			return 1;
//| 		else if (c1 == 0)
//| 			return 0;
//| 	}
//| }
//| int evutil_ascii_strncasecmp(const char *s1, const char *s2, size_t n)
//| {
//| 	char c1, c2;
//| 	while (n--) {
//| 		c1 = EVUTIL_TOLOWER_(*s1++);
//| 		c2 = EVUTIL_TOLOWER_(*s2++);
//| 		if (c1 < c2)
//| 			return -1;
//| 		else if (c1 > c2)
//| 			return 1;
//| 		else if (c1 == 0)
//| 			return 0;
//| 	}
//| 	return 0;
//| }
//|
//| void
//| evutil_rtrim_lws_(char *str)
//| {
//| 	char *cp;
//|
//| 	if (str == NULL)
//| 		return;
//|
//| 	if ((cp = strchr(str, '\0')) == NULL || (cp == str))
//| 		return;
//|
//| 	--cp;
//|
//| 	while (*cp == ' ' || *cp == '\t') {
//| 		*cp = '\0';
//| 		if (cp == str)
//| 			break;
//| 		--cp;
//| 	}
//| }
//|
//| static int
//| evutil_issetugid(void)
//| {
//| #ifdef EVENT__HAVE_ISSETUGID
//| 	return issetugid();
//| #else
//|
//| #ifdef EVENT__HAVE_GETEUID
//| 	if (getuid() != geteuid())
//| 		return 1;
//| #endif
//| #ifdef EVENT__HAVE_GETEGID
//| 	if (getgid() != getegid())
//| 		return 1;
//| #endif
//| 	return 0;
//| #endif
//| }
//|
//| const char *
//| evutil_getenv_(const char *varname)
//| {
//| 	if (evutil_issetugid())
//| 		return NULL;
//|
//| 	return getenv(varname);
//| }
//|
//| ev_uint32_t
//| evutil_weakrand_seed_(struct evutil_weakrand_state *state, ev_uint32_t seed)
//| {
//| 	if (seed == 0) {
//| 		struct timeval tv;
//| 		evutil_gettimeofday(&tv, NULL);
//| 		seed = (ev_uint32_t)tv.tv_sec + (ev_uint32_t)tv.tv_usec;
//| #ifdef _WIN32
//| 		seed += (ev_uint32_t) _getpid();
//| #else
//| 		seed += (ev_uint32_t) getpid();
//| #endif
//| 	}
//| 	state->seed = seed;
//| 	return seed;
//| }
//|
//| ev_int32_t
//| evutil_weakrand_(struct evutil_weakrand_state *state)
//| {
//| 	/* This RNG implementation is a linear congruential generator, with
//| 	 * modulus 2^31, multiplier 1103515245, and addend 12345.  It's also
//| 	 * used by OpenBSD, and by Glibc's TYPE_0 RNG.
//| 	 *
//| 	 * The linear congruential generator is not an industrial-strength
//| 	 * RNG!  It's fast, but it can have higher-order patterns.  Notably,
//| 	 * the low bits tend to have periodicity.
//| 	 */
//| 	state->seed = ((state->seed) * 1103515245 + 12345) & 0x7fffffff;
//| 	return (ev_int32_t)(state->seed);
//| }
//|
//| ev_int32_t
//| evutil_weakrand_range_(struct evutil_weakrand_state *state, ev_int32_t top)
//| {
//| 	ev_int32_t divisor, result;
//|
//| 	/* We can't just do weakrand() % top, since the low bits of the LCG
//| 	 * are less random than the high ones.  (Specifically, since the LCG
//| 	 * modulus is 2^N, every 2^m for m<N will divide the modulus, and so
//| 	 * therefore the low m bits of the LCG will have period 2^m.) */
//| 	divisor = EVUTIL_WEAKRAND_MAX / top;
//| 	do {
//| 		result = evutil_weakrand_(state) / divisor;
//| 	} while (result >= top);
//| 	return result;
//| }
//|
//| /**
//|  * Volatile pointer to memset: we use this to keep the compiler from
//|  * eliminating our call to memset.
//|  */
//| void * (*volatile evutil_memset_volatile_)(void *, int, size_t) = memset;
//|
//| void
//| evutil_memclear_(void *mem, size_t len)
//| {
//| 	evutil_memset_volatile_(mem, 0, len);
//| }
//|
//| int
//| evutil_sockaddr_is_loopback_(const struct sockaddr *addr)
//| {
//| 	static const char LOOPBACK_S6[16] =
//| 	    "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\1";
//| 	if (addr->sa_family == AF_INET) {
//| 		struct sockaddr_in *sin = (struct sockaddr_in *)addr;
//| 		return (ntohl(sin->sin_addr.s_addr) & 0xff000000) == 0x7f000000;
//| 	} else if (addr->sa_family == AF_INET6) {
//| 		struct sockaddr_in6 *sin6 = (struct sockaddr_in6 *)addr;
//| 		return !memcmp(sin6->sin6_addr.s6_addr, LOOPBACK_S6, 16);
//| 	}
//| 	return 0;
//| }
//|
//| int
//| evutil_hex_char_to_int_(char c)
//| {
//| 	switch(c)
//| 	{
//| 		case '0': return 0;
//| 		case '1': return 1;
//| 		case '2': return 2;
//| 		case '3': return 3;
//| 		case '4': return 4;
//| 		case '5': return 5;
//| 		case '6': return 6;
//| 		case '7': return 7;
//| 		case '8': return 8;
//| 		case '9': return 9;
//| 		case 'A': case 'a': return 10;
//| 		case 'B': case 'b': return 11;
//| 		case 'C': case 'c': return 12;
//| 		case 'D': case 'd': return 13;
//| 		case 'E': case 'e': return 14;
//| 		case 'F': case 'f': return 15;
//| 	}
//| 	return -1;
//| }
//|
//| #ifdef _WIN32
//| HMODULE
//| evutil_load_windows_system_library_(const TCHAR *library_name)
//| {
//|   TCHAR path[MAX_PATH];
//|   unsigned n;
//|   n = GetSystemDirectory(path, MAX_PATH);
//|   if (n == 0 || n + _tcslen(library_name) + 2 >= MAX_PATH)
//|     return 0;
//|   _tcscat(path, TEXT("\\"));
//|   _tcscat(path, library_name);
//|   return LoadLibrary(path);
//| }
//| #endif
//|
//| /* Internal wrapper around 'socket' to provide Linux-style support for
//|  * syscall-saving methods where available.
//|  *
//|  * In addition to regular socket behavior, you can use a bitwise or to set the
//|  * flags EVUTIL_SOCK_NONBLOCK and EVUTIL_SOCK_CLOEXEC in the 'type' argument,
//|  * to make the socket nonblocking or close-on-exec with as few syscalls as
//|  * possible.
//|  */
//| evutil_socket_t
//| evutil_socket_(int domain, int type, int protocol)
//| {
//| 	evutil_socket_t r;
//| #if defined(SOCK_NONBLOCK) && defined(SOCK_CLOEXEC)
//| 	r = socket(domain, type, protocol);
//| 	if (r >= 0)
//| 		return r;
//| 	else if ((type & (SOCK_NONBLOCK|SOCK_CLOEXEC)) == 0)
//| 		return -1;
//| #endif
//| #define SOCKET_TYPE_MASK (~(EVUTIL_SOCK_NONBLOCK|EVUTIL_SOCK_CLOEXEC))
//| 	r = socket(domain, type & SOCKET_TYPE_MASK, protocol);
//| 	if (r < 0)
//| 		return -1;
//| 	if (type & EVUTIL_SOCK_NONBLOCK) {
//| 		if (evutil_fast_socket_nonblocking(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	if (type & EVUTIL_SOCK_CLOEXEC) {
//| 		if (evutil_fast_socket_closeonexec(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	return r;
//| }
//|
//| /* Internal wrapper around 'accept' or 'accept4' to provide Linux-style
//|  * support for syscall-saving methods where available.
//|  *
//|  * In addition to regular accept behavior, you can set one or more of flags
//|  * EVUTIL_SOCK_NONBLOCK and EVUTIL_SOCK_CLOEXEC in the 'flags' argument, to
//|  * make the socket nonblocking or close-on-exec with as few syscalls as
//|  * possible.
//|  */
//| evutil_socket_t
//| evutil_accept4_(evutil_socket_t sockfd, struct sockaddr *addr,
//|     ev_socklen_t *addrlen, int flags)
//| {
//| 	evutil_socket_t result;
//| #if defined(EVENT__HAVE_ACCEPT4) && defined(SOCK_CLOEXEC) && defined(SOCK_NONBLOCK)
//| 	result = accept4(sockfd, addr, addrlen, flags);
//| 	if (result >= 0 || (errno != EINVAL && errno != ENOSYS)) {
//| 		/* A nonnegative result means that we succeeded, so return.
//| 		 * Failing with EINVAL means that an option wasn't supported,
//| 		 * and failing with ENOSYS means that the syscall wasn't
//| 		 * there: in those cases we want to fall back.  Otherwise, we
//| 		 * got a real error, and we should return. */
//| 		return result;
//| 	}
//| #endif
//| 	result = accept(sockfd, addr, addrlen);
//| 	if (result < 0)
//| 		return result;
//|
//| 	if (flags & EVUTIL_SOCK_CLOEXEC) {
//| 		if (evutil_fast_socket_closeonexec(result) < 0) {
//| 			evutil_closesocket(result);
//| 			return -1;
//| 		}
//| 	}
//| 	if (flags & EVUTIL_SOCK_NONBLOCK) {
//| 		if (evutil_fast_socket_nonblocking(result) < 0) {
//| 			evutil_closesocket(result);
//| 			return -1;
//| 		}
//| 	}
//| 	return result;
//| }
//|
//| /* Internal function: Set fd[0] and fd[1] to a pair of fds such that writes on
//|  * fd[1] get read from fd[0].  Make both fds nonblocking and close-on-exec.
//|  * Return 0 on success, -1 on failure.
//|  */
//| int
//| evutil_make_internal_pipe_(evutil_socket_t fd[2])
//| {
//| 	/*
//| 	  Making the second socket nonblocking is a bit subtle, given that we
//| 	  ignore any EAGAIN returns when writing to it, and you don't usally
//| 	  do that for a nonblocking socket. But if the kernel gives us EAGAIN,
//| 	  then there's no need to add any more data to the buffer, since
//| 	  the main thread is already either about to wake up and drain it,
//| 	  or woken up and in the process of draining it.
//| 	*/
//|
//| #if defined(EVENT__HAVE_PIPE2)
//| 	if (pipe2(fd, O_NONBLOCK|O_CLOEXEC) == 0)
//| 		return 0;
//| #endif
//| #if defined(EVENT__HAVE_PIPE)
//| 	if (pipe(fd) == 0) {
//| 		if (evutil_fast_socket_nonblocking(fd[0]) < 0 ||
//| 		    evutil_fast_socket_nonblocking(fd[1]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[0]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[1]) < 0) {
//| 			close(fd[0]);
//| 			close(fd[1]);
//| 			fd[0] = fd[1] = -1;
//| 			return -1;
//| 		}
//| 		return 0;
//| 	} else {
//| 		event_warn("%s: pipe", __func__);
//| 	}
//| #endif
//|
//| #ifdef _WIN32
//| #define LOCAL_SOCKETPAIR_AF AF_INET
//| #else
//| #define LOCAL_SOCKETPAIR_AF AF_UNIX
//| #endif
//| 	if (evutil_socketpair(LOCAL_SOCKETPAIR_AF, SOCK_STREAM, 0, fd) == 0) {
//| 		if (evutil_fast_socket_nonblocking(fd[0]) < 0 ||
//| 		    evutil_fast_socket_nonblocking(fd[1]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[0]) < 0 ||
//| 		    evutil_fast_socket_closeonexec(fd[1]) < 0) {
//| 			evutil_closesocket(fd[0]);
//| 			evutil_closesocket(fd[1]);
//| 			fd[0] = fd[1] = -1;
//| 			return -1;
//| 		}
//| 		return 0;
//| 	}
//| 	fd[0] = fd[1] = -1;
//| 	return -1;
//| }
//|
//| /* Wrapper around eventfd on systems that provide it.  Unlike the system
//|  * eventfd, it always supports EVUTIL_EFD_CLOEXEC and EVUTIL_EFD_NONBLOCK as
//|  * flags.  Returns -1 on error or if eventfd is not supported.
//|  */
//| evutil_socket_t
//| evutil_eventfd_(unsigned initval, int flags)
//| {
//| #if defined(EVENT__HAVE_EVENTFD) && defined(EVENT__HAVE_SYS_EVENTFD_H)
//| 	int r;
//| #if defined(EFD_CLOEXEC) && defined(EFD_NONBLOCK)
//| 	r = eventfd(initval, flags);
//| 	if (r >= 0 || flags == 0)
//| 		return r;
//| #endif
//| 	r = eventfd(initval, 0);
//| 	if (r < 0)
//| 		return r;
//| 	if (flags & EVUTIL_EFD_CLOEXEC) {
//| 		if (evutil_fast_socket_closeonexec(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	if (flags & EVUTIL_EFD_NONBLOCK) {
//| 		if (evutil_fast_socket_nonblocking(r) < 0) {
//| 			evutil_closesocket(r);
//| 			return -1;
//| 		}
//| 	}
//| 	return r;
//| #else
//| 	return -1;
//| #endif
//| }
//|
//| void
//| evutil_free_globals_(void)
//| {
//| 	evutil_free_secure_rng_globals_();
//| 	evutil_free_sock_err_globals();
//| }
// [no-equivalent: evutil.c 2244-2765: libevent functions Transmission does not call or that are not ported; see docs/audit/batches/P02/C84-P02c-net-note.md]
