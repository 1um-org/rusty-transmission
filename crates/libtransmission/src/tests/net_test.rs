use crate::*;
use std::ffi::c_void;
//@ upstream: tests/libtransmission/net-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // std::byte, size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <ws2tcpip.h>
//| #else
// [no-equivalent: preprocessor directive]
//| #include <netinet/in.h>
use libc;
//| #include <sys/socket.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/peer-mgr.h>
use crate::peer_mgr::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using NetTest = ::libtransmission::test::TransmissionTest;
pub type NetTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(NetTest, conversionsIPv4)
//| {
TEST_F!(NetTest, conversionsIPv4, |this| {
//|     static auto constexpr Port = tr_port::from_host(80);
    let Port = tr_port::from_host(80);
//|     static auto constexpr AddrStr = "127.0.0.1"sv;
    const AddrStr: &[u8] = sv!("127.0.0.1");
//|
//|     auto addr = tr_address::from_string(AddrStr);
    let addr = tr_address::from_string(AddrStr);
//|     ASSERT_TRUE(addr.has_value());
    ASSERT_TRUE!(addr.is_some());
//|     EXPECT_EQ(AddrStr, addr->display_name());
    EXPECT_EQ!(AddrStr, addr.as_ref().unwrap().display_name__2());
//|
//|     auto [ss, sslen] = tr_socket_address::to_sockaddr(*addr, Port);
    let (ss, sslen) = tr_socket_address::to_sockaddr(addr.as_ref().unwrap(), Port);
//|     EXPECT_EQ(AF_INET, ss.ss_family);
    EXPECT_EQ!(libc::AF_INET, ss.ss_family as i32);
//|     EXPECT_EQ(Port.network(), reinterpret_cast<sockaddr_in const*>(&ss)->sin_port);
    // SAFETY: ss holds an IPv4 sockaddr_in; sockaddr_storage is large enough and suitably aligned.
    let uv = unsafe { (*(&ss as *const libc::sockaddr_storage as *const libc::sockaddr_in)).sin_port };
    EXPECT_EQ!(Port.network(), uv);
//|
//|     auto addrport = tr_socket_address::from_sockaddr(reinterpret_cast<sockaddr const*>(&ss));
    // [deviation: net.024]
    // SAFETY: ss is a live local sockaddr_storage, so it is a valid sockaddr for the call.
    let addrport = unsafe { tr_socket_address::from_sockaddr(&ss as *const libc::sockaddr_storage as *const libc::sockaddr) };
//|     ASSERT_TRUE(addrport.has_value());
    ASSERT_TRUE!(addrport.is_some());
//|     EXPECT_EQ(addr, addrport->address());
    EXPECT_EQ!(addr, Some(*addrport.as_ref().unwrap().address()));
//|     EXPECT_EQ(Port, addrport->port());
    EXPECT_EQ!(Port, addrport.as_ref().unwrap().port());
//| }
});
//|
//| TEST_F(NetTest, trAddress)
//| {
TEST_F!(NetTest, trAddress, |this| {
//|     EXPECT_EQ("0.0.0.0", tr_address::any(TR_AF_INET).display_name());
    EXPECT_EQ!(sv!("0.0.0.0"), tr_address::any(TR_AF_INET).display_name__2());
//|     EXPECT_EQ("::", tr_address::any(TR_AF_INET6).display_name());
    EXPECT_EQ!(sv!("::"), tr_address::any(TR_AF_INET6).display_name__2());
//| }
});
//|
//| TEST_F(NetTest, compact4)
//| {
TEST_F!(NetTest, compact4, |this| {
//|     static auto constexpr ExpectedReadable = "10.10.10.5"sv;
    const ExpectedReadable: &[u8] = sv!("10.10.10.5");
//|     static auto constexpr ExpectedPort = tr_port::from_host(128);
    let ExpectedPort = tr_port::from_host(128);
//|     static auto constexpr Compact4Bytes = tr_socket_address::CompactSockAddrBytes[TR_AF_INET];
    const Compact4Bytes: usize = tr_socket_address::CompactSockAddrBytes[TR_AF_INET.0 as usize] as usize;
//|     static auto constexpr Compact4 = std::array<std::byte, Compact4Bytes>{ std::byte{ 0x0A }, std::byte{ 0x0A },
//|                                                                            std::byte{ 0x0A }, std::byte{ 0x05 },
//|                                                                            std::byte{ 0x00 }, std::byte{ 0x80 } };
    static Compact4: [u8; Compact4Bytes] = [0x0A, 0x0A, 0x0A, 0x05, 0x00, 0x80];
//|
//|     /// compact <--> tr_address, port
//|
//|     // extract the address and port from a compact stream...
//|     auto [socket_address, in] = tr_socket_address::from_compact_ipv4(std::data(Compact4));
    let (socket_address, r#in) = tr_socket_address::from_compact_ipv4(&Compact4).unwrap();
//|     auto const& [addr, port] = socket_address;
// [gap: structured binding over a struct (tr_socket_address); fields bound by name]
    let addr = &socket_address.address_;
    let port = socket_address.port_;
//|     EXPECT_EQ(std::data(Compact4) + std::size(Compact4), in);
    EXPECT_EQ!(Compact4.as_ptr().wrapping_add(Compact4.len()), r#in.as_ptr());
//|     EXPECT_EQ(ExpectedReadable, addr.display_name());
    EXPECT_EQ!(ExpectedReadable, addr.display_name__2());
//|     EXPECT_EQ(ExpectedPort, port);
    EXPECT_EQ!(ExpectedPort, port);
//|
//|     // ...serialize it back again
//|     auto buf = std::array<std::byte, tr_address::CompactAddrMaxBytes>{};
    let mut buf = [0u8; tr_address::CompactAddrMaxBytes as usize];
    // the compact writers append to a Vec; `out` is the written bytes, copied into buf as upstream's writes were
    let mut out: Vec<u8> = Vec::new();
//|     auto out = std::data(buf);
//|     out = socket_address.to_compact(out);
    socket_address.to_compact__2(&mut out);
    buf[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::size(Compact4), static_cast<size_t>(out - std::data(buf)));
    EXPECT_EQ!(Compact4.len(), out.len());
//|     EXPECT_TRUE(std::equal(std::begin(Compact4), std::end(Compact4), std::data(buf)));
    EXPECT_TRUE!(Compact4[..] == buf[..Compact4.len()]);
//|
//|     /// tr_address --> compact
//|     buf.fill(std::byte{});
    buf.fill(0);
//|     out = std::data(buf);
    out.clear();
//|     out = addr.to_compact(out);
    addr.to_compact(&mut out);
    buf[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::size(Compact4) - tr_port::CompactPortBytes, static_cast<size_t>(out - std::data(buf)));
    EXPECT_EQ!(Compact4.len() - (tr_port::CompactPortBytes as usize), out.len());
//|     EXPECT_TRUE(
//|         std::equal(std::data(Compact4), std::data(Compact4) + std::size(Compact4) - tr_port::CompactPortBytes, std::data(buf)));
    EXPECT_TRUE!(Compact4[..(Compact4.len() - tr_port::CompactPortBytes as usize)] == buf[..(Compact4.len() - tr_port::CompactPortBytes as usize)]);
//|     EXPECT_TRUE(
//|         std::all_of(
//|             std::begin(buf) + std::size(Compact4) - tr_port::CompactPortBytes,
//|             std::end(buf),
//|             [](std::byte const& byte) { return static_cast<unsigned char>(byte) == 0U; }));
    EXPECT_TRUE!(buf[(Compact4.len() - tr_port::CompactPortBytes as usize)..].iter().all(|byte| *byte == 0));
//|
//|     /// sockaddr --> compact
//|
//|     auto [ss, sslen] = socket_address.to_sockaddr();
    let (ss, sslen) = socket_address.to_sockaddr__2();
//|     buf.fill(std::byte{});
    buf.fill(0);
//|     out = std::data(buf);
    out.clear();
//|     out = tr_socket_address::to_compact(out, &ss);
    tr_socket_address::to_compact__4(&mut out, Some(&ss));
    buf[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::size(Compact4), static_cast<size_t>(out - std::data(buf)));
    EXPECT_EQ!(Compact4.len(), out.len());
//|     EXPECT_TRUE(std::equal(std::begin(Compact4), std::end(Compact4), std::data(buf)));
    EXPECT_TRUE!(Compact4[..] == buf[..Compact4.len()]);
//|
//|     /// compact <--> tr_pex
//|
//|     // extract them into a tr_pex struct...
//|     auto const pex = tr_pex::from_compact_ipv4(std::data(buf), out - std::data(buf), nullptr, 0U);
    let pex = tr_pex::from_compact_ipv4(&buf[..out.len()], &[]);
//|     ASSERT_EQ(1U, std::size(pex));
    ASSERT_EQ!(1, pex.len());
//|     EXPECT_EQ(addr, pex.front().socket_address.address());
    EXPECT_EQ!(addr, pex[0].socket_address.address());
//|     EXPECT_EQ(port, pex.front().socket_address.port());
    EXPECT_EQ!(port, pex[0].socket_address.port());
//|
//|     // ...serialize that back again too
//|     buf.fill(std::byte{});
    buf.fill(0);
//|     out = std::data(buf);
    out.clear();
//|     out = tr_pex::to_compact(out, std::data(pex), std::size(pex));
    tr_pex::to_compact__2(&mut out, &pex);
    buf[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::size(Compact4), static_cast<size_t>(out - std::data(buf)));
    EXPECT_EQ!(Compact4.len(), out.len());
//|     EXPECT_TRUE(std::equal(std::begin(Compact4), std::end(Compact4), std::data(buf)));
    EXPECT_TRUE!(Compact4[..] == buf[..Compact4.len()]);
//| }
});
//|
//| TEST_F(NetTest, compact6)
//| {
TEST_F!(NetTest, compact6, |this| {
//|     static auto constexpr ExpectedReadable = "1002:1035:4527:3546:7854:1237:3247:3217"sv;
    const ExpectedReadable: &[u8] = sv!("1002:1035:4527:3546:7854:1237:3247:3217");
//|     static auto constexpr ExpectedPort = tr_port::from_host(6881);
    let ExpectedPort = tr_port::from_host(6881);
//|     static auto constexpr Compact6Bytes = tr_socket_address::CompactSockAddrBytes[TR_AF_INET6];
    const Compact6Bytes: usize = tr_socket_address::CompactSockAddrBytes[TR_AF_INET6.0 as usize] as usize;
//|     static auto constexpr Compact6 = std::array<std::byte, Compact6Bytes>{
//|         std::byte{ 0x10 }, std::byte{ 0x02 }, std::byte{ 0x10 }, std::byte{ 0x35 }, std::byte{ 0x45 }, std::byte{ 0x27 },
//|         std::byte{ 0x35 }, std::byte{ 0x46 }, std::byte{ 0x78 }, std::byte{ 0x54 }, std::byte{ 0x12 }, std::byte{ 0x37 },
//|         std::byte{ 0x32 }, std::byte{ 0x47 }, std::byte{ 0x32 }, std::byte{ 0x17 }, std::byte{ 0x1A }, std::byte{ 0xE1 }
//|     };
    static Compact6: [u8; Compact6Bytes] = [
        0x10, 0x02, 0x10, 0x35, 0x45, 0x27,
        0x35, 0x46, 0x78, 0x54, 0x12, 0x37,
        0x32, 0x47, 0x32, 0x17, 0x1A, 0xE1,
    ];
//|
//|     /// compact <--> tr_address, tr_port
//|
//|     // extract the address and port from a compact stream...
//|     auto [socket_address, in] = tr_socket_address::from_compact_ipv6(std::data(Compact6));
    let (socket_address, r#in) = tr_socket_address::from_compact_ipv6(&Compact6).unwrap();
//|     auto const& [addr, port] = socket_address;
// [gap: structured binding over a struct (tr_socket_address); fields bound by name]
    let addr = &socket_address.address_;
    let port = socket_address.port_;
//|     EXPECT_EQ(std::data(Compact6) + std::size(Compact6), in);
    EXPECT_EQ!(Compact6.as_ptr().wrapping_add(Compact6.len()), r#in.as_ptr());
//|     EXPECT_EQ(ExpectedReadable, addr.display_name());
    EXPECT_EQ!(ExpectedReadable, addr.display_name__2());
//|     EXPECT_EQ(ExpectedPort, port);
    EXPECT_EQ!(ExpectedPort, port);
//|
//|     // ...serialize it back again
//|     auto compact6 = std::array<std::byte, Compact6Bytes>{};
    let mut compact6 = [0u8; Compact6Bytes];
    // the compact writers append to a Vec; `out` is the written bytes, copied into compact6 as upstream's writes were
    let mut out: Vec<u8> = Vec::new();
//|     auto out = std::data(compact6);
//|     out = socket_address.to_compact(out);
    socket_address.to_compact__2(&mut out);
    compact6[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::size(Compact6), static_cast<size_t>(out - std::data(compact6)));
    EXPECT_EQ!(Compact6.len(), out.len());
//|     EXPECT_EQ(Compact6, compact6);
    EXPECT_EQ!(Compact6, compact6);
//|
//|     /// tr_address --> compact
//|     compact6.fill(std::byte{});
    compact6.fill(0);
//|     out = std::data(compact6);
    out.clear();
//|     out = addr.to_compact(out);
    addr.to_compact(&mut out);
    compact6[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::size(Compact6) - tr_port::CompactPortBytes, static_cast<size_t>(out - std::data(compact6)));
    EXPECT_EQ!(Compact6.len() - (tr_port::CompactPortBytes as usize), out.len());
//|     EXPECT_TRUE(
//|         std::equal(
//|             std::data(Compact6),
//|             std::data(Compact6) + std::size(Compact6) - tr_port::CompactPortBytes,
//|             std::data(compact6)));
    EXPECT_TRUE!(Compact6[..(Compact6.len() - tr_port::CompactPortBytes as usize)] == compact6[..(Compact6.len() - tr_port::CompactPortBytes as usize)]);
//|     EXPECT_TRUE(
//|         std::all_of(
//|             std::begin(compact6) + std::size(Compact6) - tr_port::CompactPortBytes,
//|             std::end(compact6),
//|             [](std::byte const& byte) { return static_cast<unsigned char>(byte) == 0U; }));
    EXPECT_TRUE!(compact6[(Compact6.len() - tr_port::CompactPortBytes as usize)..].iter().all(|byte| *byte == 0));
//|
//|     /// sockaddr --> compact
//|
//|     auto [ss, sslen] = socket_address.to_sockaddr();
    let (ss, sslen) = socket_address.to_sockaddr__2();
//|     compact6.fill(std::byte{});
    compact6.fill(0);
//|     out = std::data(compact6);
    out.clear();
//|     out = tr_socket_address::to_compact(out, &ss);
    tr_socket_address::to_compact__4(&mut out, Some(&ss));
    compact6[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(out, std::data(compact6) + std::size(compact6));
    EXPECT_EQ!(out.len(), compact6.len());
//|     EXPECT_EQ(Compact6, compact6);
    EXPECT_EQ!(Compact6, compact6);
//|
//|     /// compact <--> tr_pex
//|
//|     // extract them into a tr_pex struct...
//|     auto const pex = tr_pex::from_compact_ipv6(std::data(compact6), std::size(compact6), nullptr, 0U);
    let pex = tr_pex::from_compact_ipv6(&compact6, &[]);
//|     ASSERT_EQ(1U, std::size(pex));
    ASSERT_EQ!(1, pex.len());
//|     EXPECT_EQ(addr, pex.front().socket_address.address());
    EXPECT_EQ!(addr, pex[0].socket_address.address());
//|     EXPECT_EQ(port, pex.front().socket_address.port());
    EXPECT_EQ!(port, pex[0].socket_address.port());
//|
//|     // ...serialize that back again too
//|     std::fill(std::begin(compact6), std::end(compact6), std::byte{});
    compact6.fill(0);
//|     out = std::data(compact6);
    out.clear();
//|     out = tr_pex::to_compact(out, std::data(pex), std::size(pex));
    tr_pex::to_compact__2(&mut out, &pex);
    compact6[..out.len()].copy_from_slice(&out);
//|     EXPECT_EQ(std::data(compact6) + std::size(compact6), out);
    EXPECT_EQ!(compact6.len(), out.len());
//|     EXPECT_EQ(Compact6, compact6);
    EXPECT_EQ!(Compact6, compact6);
//| }
});
//|
//| TEST_F(NetTest, isGlobalUnicastAddress)
//| {
TEST_F!(NetTest, isGlobalUnicastAddress, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 17>{ {
//|         { "0.0.0.0"sv, false },
//|         { "1.0.0.0"sv, true },
//|         { "10.0.0.0"sv, false },
//|         { "10.255.0.0"sv, false },
//|         { "10.255.0.255"sv, false },
//|         { "100.64.0.0"sv, false },
//|         { "100.128.0.0"sv, true },
//|         { "126.0.0.0"sv, true },
//|         { "127.0.0.0"sv, false },
//|         { "169.253.255.255"sv, true },
//|         { "169.254.0.0"sv, false },
//|         { "169.254.255.255"sv, false },
//|         { "169.255.0.0"sv, true },
//|         { "223.0.0.0"sv, true },
//|         { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, true },
//|     } };
    const Tests: [(&[u8], bool); 17] = [
        (sv!("0.0.0.0"), false),
        (sv!("1.0.0.0"), true),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("100.128.0.0"), true),
        (sv!("126.0.0.0"), true),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), true),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("169.255.0.0"), true),
        (sv!("223.0.0.0"), true),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), true),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_global_unicast()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_global_unicast(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4CurrentNetwork)
//| {
TEST_F!(NetTest, isIPv4CurrentNetwork, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 19>{ {
//|         { "0.0.0.0"sv, true },
//|         { "0.25.37.132"sv, true },
//|         { "0.255.255.255"sv, true },
//|         { "1.0.0.0"sv, false },
//|         { "10.0.0.0"sv, false },
//|         { "10.255.0.0"sv, false },
//|         { "10.255.0.255"sv, false },
//|         { "100.64.0.0"sv, false },
//|         { "100.128.0.0"sv, false },
//|         { "126.0.0.0"sv, false },
//|         { "127.0.0.0"sv, false },
//|         { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "169.254.255.255"sv, false },
//|         { "169.255.0.0"sv, false },
//|         { "223.0.0.0"sv, false },
//|         { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 19] = [
        (sv!("0.0.0.0"), true),
        (sv!("0.25.37.132"), true),
        (sv!("0.255.255.255"), true),
        (sv!("1.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("100.128.0.0"), false),
        (sv!("126.0.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("169.255.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_current_network()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_current_network(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4And10Private)
//| {
TEST_F!(NetTest, isIPv4And10Private, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 18>{ {
//|         { "0.0.0.0"sv, false },
//|         { "9.255.255.255"sv, false },
//|         { "10.0.0.0"sv, true },
//|         { "10.255.0.0"sv, true },
//|         { "10.255.0.255"sv, true },
//|         { "10.255.255.255"sv, true },
//|         { "11.0.0.0"sv, false },
//|         { "100.128.0.0"sv, false },
//|         { "126.0.0.0"sv, false },
//|         { "127.0.0.0"sv, false },
//|         { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "169.254.255.255"sv, false },
//|         { "169.255.0.0"sv, false },
//|         { "223.0.0.0"sv, false },
//|         { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 18] = [
        (sv!("0.0.0.0"), false),
        (sv!("9.255.255.255"), false),
        (sv!("10.0.0.0"), true),
        (sv!("10.255.0.0"), true),
        (sv!("10.255.0.255"), true),
        (sv!("10.255.255.255"), true),
        (sv!("11.0.0.0"), false),
        (sv!("100.128.0.0"), false),
        (sv!("126.0.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("169.255.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_10_private()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_10_private(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4CarrierGradeNAT)
//| {
TEST_F!(NetTest, isIPv4CarrierGradeNAT, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 19>{ {
//|         { "0.0.0.0"sv, false },
//|         { "1.0.0.0"sv, false },
//|         { "10.0.0.0"sv, false },
//|         { "10.255.0.0"sv, false },
//|         { "100.63.255.255"sv, false },
//|         { "100.64.0.0"sv, true },
//|         { "100.100.32.0"sv, true },
//|         { "100.127.255.255"sv, true },
//|         { "100.128.0.0"sv, false },
//|         { "126.0.0.0"sv, false },
//|         { "127.0.0.0"sv, false },
//|         { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "169.254.255.255"sv, false },
//|         { "169.255.0.0"sv, false },
//|         { "223.0.0.0"sv, false },
//|         { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 19] = [
        (sv!("0.0.0.0"), false),
        (sv!("1.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.0"), false),
        (sv!("100.63.255.255"), false),
        (sv!("100.64.0.0"), true),
        (sv!("100.100.32.0"), true),
        (sv!("100.127.255.255"), true),
        (sv!("100.128.0.0"), false),
        (sv!("126.0.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("169.255.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_carrier_grade_nat()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_carrier_grade_nat(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4Loopback)
//| {
TEST_F!(NetTest, isIPv4Loopback, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 19>{ {
//|         { "0.0.0.0"sv, false },
//|         { "1.0.0.0"sv, false },
//|         { "10.0.0.0"sv, false },
//|         { "10.255.0.0"sv, false },
//|         { "10.255.0.255"sv, false },
//|         { "100.64.0.0"sv, false },
//|         { "100.128.0.0"sv, false },
//|         { "126.255.255.255"sv, false },
//|         { "127.0.0.0"sv, true },
//|         { "127.12.12.57"sv, true },
//|         { "127.255.255.255"sv, true },
//|         { "128.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "169.254.255.255"sv, false },
//|         { "169.255.0.0"sv, false },
//|         { "223.0.0.0"sv, false },
//|         { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 19] = [
        (sv!("0.0.0.0"), false),
        (sv!("1.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("100.128.0.0"), false),
        (sv!("126.255.255.255"), false),
        (sv!("127.0.0.0"), true),
        (sv!("127.12.12.57"), true),
        (sv!("127.255.255.255"), true),
        (sv!("128.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("169.255.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_loopback()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_loopback(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4LinkLocal)
//| {
TEST_F!(NetTest, isIPv4LinkLocal, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 18>{ {
//|         { "0.0.0.0"sv, false },
//|         { "1.0.0.0"sv, false },
//|         { "10.0.0.0"sv, false },
//|         { "10.255.0.0"sv, false },
//|         { "10.255.0.255"sv, false },
//|         { "100.64.0.0"sv, false },
//|         { "100.128.0.0"sv, false },
//|         { "126.0.0.0"sv, false },
//|         { "127.0.0.0"sv, false },
//|         { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, true },
//|         { "169.254.235.12"sv, true },
//|         { "169.254.255.255"sv, true },
//|         { "169.255.0.0"sv, false },
//|         { "223.0.0.0"sv, false },
//|         { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 18] = [
        (sv!("0.0.0.0"), false),
        (sv!("1.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("100.128.0.0"), false),
        (sv!("126.0.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), true),
        (sv!("169.254.235.12"), true),
        (sv!("169.254.255.255"), true),
        (sv!("169.255.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_link_local()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_link_local(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4And172Private)
//| {
TEST_F!(NetTest, isIPv4And172Private, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.0"sv, false },      { "10.255.0.255"sv, false },
//|         { "100.64.0.0"sv, false },      { "100.128.0.0"sv, false },
//|         { "126.0.0.0"sv, false },       { "127.0.0.0"sv, false },
//|         { "169.253.255.255"sv, false }, { "169.254.0.0"sv, false },
//|         { "169.254.255.255"sv, false }, { "172.15.255.255"sv, false },
//|         { "172.16.0.0"sv, true },       { "172.17.78.245"sv, true },
//|         { "172.31.255.255"sv, true },   { "172.32.0.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("100.128.0.0"), false),
        (sv!("126.0.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.15.255.255"), false),
        (sv!("172.16.0.0"), true),
        (sv!("172.17.78.245"), true),
        (sv!("172.31.255.255"), true),
        (sv!("172.32.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_172_private()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_172_private(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4IetfProtocolAssignment)
//| {
TEST_F!(NetTest, isIPv4IetfProtocolAssignment, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "191.255.255.255"sv, false },
//|         { "192.0.0.0"sv, true },        { "192.0.0.14"sv, true },
//|         { "192.0.0.255"sv, true },      { "192.0.1.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("191.255.255.255"), false),
        (sv!("192.0.0.0"), true),
        (sv!("192.0.0.14"), true),
        (sv!("192.0.0.255"), true),
        (sv!("192.0.1.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_ietf_protocol_assignment()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_ietf_protocol_assignment(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4TestNet1)
//| {
TEST_F!(NetTest, isIPv4TestNet1, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "192.0.1.255"sv, false },
//|         { "192.0.2.0"sv, true },        { "192.0.2.14"sv, true },
//|         { "192.0.2.225"sv, true },      { "192.0.3.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("192.0.1.255"), false),
        (sv!("192.0.2.0"), true),
        (sv!("192.0.2.14"), true),
        (sv!("192.0.2.225"), true),
        (sv!("192.0.3.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_test_net_1()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_test_net_1(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4And6to4Relay)
//| {
TEST_F!(NetTest, isIPv4And6to4Relay, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "192.88.98.255"sv, false },
//|         { "192.88.99.0"sv, true },      { "192.88.99.14"sv, true },
//|         { "192.88.99.225"sv, true },    { "192.88.100.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("192.88.98.255"), false),
        (sv!("192.88.99.0"), true),
        (sv!("192.88.99.14"), true),
        (sv!("192.88.99.225"), true),
        (sv!("192.88.100.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_6to4_relay()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_6to4_relay(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4And192Private)
//| {
TEST_F!(NetTest, isIPv4And192Private, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "192.167.255.255"sv, false },
//|         { "192.168.0.0"sv, true },      { "192.168.99.14"sv, true },
//|         { "192.168.255.225"sv, true },  { "192.169.0.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("192.167.255.255"), false),
        (sv!("192.168.0.0"), true),
        (sv!("192.168.99.14"), true),
        (sv!("192.168.255.225"), true),
        (sv!("192.169.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_192_168_private()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_192_168_private(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4Benchmark)
//| {
TEST_F!(NetTest, isIPv4Benchmark, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "198.17.255.255"sv, false },
//|         { "198.18.0.0"sv, true },       { "198.19.99.14"sv, true },
//|         { "198.19.255.225"sv, true },   { "198.20.0.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("198.17.255.255"), false),
        (sv!("198.18.0.0"), true),
        (sv!("198.19.99.14"), true),
        (sv!("198.19.255.225"), true),
        (sv!("198.20.0.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_benchmark()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_benchmark(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4TestNet2)
//| {
TEST_F!(NetTest, isIPv4TestNet2, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "198.51.99.255"sv, false },
//|         { "198.51.100.0"sv, true },     { "198.51.100.45"sv, true },
//|         { "198.51.100.255"sv, true },   { "198.51.101.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("198.51.99.255"), false),
        (sv!("198.51.100.0"), true),
        (sv!("198.51.100.45"), true),
        (sv!("198.51.100.255"), true),
        (sv!("198.51.101.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_test_net_2()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_test_net_2(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4TestNet3)
//| {
TEST_F!(NetTest, isIPv4TestNet3, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "203.0.112.255"sv, false },
//|         { "203.0.113.0"sv, true },      { "203.0.113.45"sv, true },
//|         { "203.0.113.255"sv, true },    { "203.0.114.0"sv, false },
//|         { "223.0.0.0"sv, false },       { "224.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("203.0.112.255"), false),
        (sv!("203.0.113.0"), true),
        (sv!("203.0.113.45"), true),
        (sv!("203.0.113.255"), true),
        (sv!("203.0.114.0"), false),
        (sv!("223.0.0.0"), false),
        (sv!("224.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_test_net_3()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_test_net_3(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4Multicast)
//| {
TEST_F!(NetTest, isIPv4Multicast, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "203.0.113.255"sv, false },
//|         { "203.0.114.0"sv, false },     { "223.255.255.255"sv, false },
//|         { "224.0.0.0"sv, true },        { "230.124.45.18"sv, true },
//|         { "239.255.255.255"sv, true },  { "240.0.0.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("203.0.113.255"), false),
        (sv!("203.0.114.0"), false),
        (sv!("223.255.255.255"), false),
        (sv!("224.0.0.0"), true),
        (sv!("230.124.45.18"), true),
        (sv!("239.255.255.255"), true),
        (sv!("240.0.0.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_multicast()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_multicast(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4McastTestNet)
//| {
TEST_F!(NetTest, isIPv4McastTestNet, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "203.0.113.255"sv, false },
//|         { "203.0.114.0"sv, false },     { "233.251.255.255"sv, false },
//|         { "233.252.0.0"sv, true },      { "233.252.0.18"sv, true },
//|         { "233.252.0.255"sv, true },    { "233.252.1.0"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("203.0.113.255"), false),
        (sv!("203.0.114.0"), false),
        (sv!("233.251.255.255"), false),
        (sv!("233.252.0.0"), true),
        (sv!("233.252.0.18"), true),
        (sv!("233.252.0.255"), true),
        (sv!("233.252.1.0"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_mcast_test_net()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_mcast_test_net(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4ReservedClassE)
//| {
TEST_F!(NetTest, isIPv4ReservedClassE, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "203.0.113.255"sv, false },
//|         { "203.0.114.0"sv, false },     { "239.255.255.255"sv, false },
//|         { "240.0.0.0"sv, true },        { "247.252.0.18"sv, true },
//|         { "255.255.255.254"sv, true },  { "255.255.255.255"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("203.0.113.255"), false),
        (sv!("203.0.114.0"), false),
        (sv!("239.255.255.255"), false),
        (sv!("240.0.0.0"), true),
        (sv!("247.252.0.18"), true),
        (sv!("255.255.255.254"), true),
        (sv!("255.255.255.255"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_reserved_class_e()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_reserved_class_e(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv4LimitedBroadcast)
//| {
TEST_F!(NetTest, isIPv4LimitedBroadcast, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 20>{ {
//|         { "0.0.0.0"sv, false },         { "10.0.0.0"sv, false },
//|         { "10.255.0.255"sv, false },    { "100.64.0.0"sv, false },
//|         { "127.0.0.0"sv, false },       { "169.253.255.255"sv, false },
//|         { "169.254.0.0"sv, false },     { "169.254.255.255"sv, false },
//|         { "172.16.0.0"sv, false },      { "172.17.78.245"sv, false },
//|         { "172.31.255.255"sv, false },  { "203.0.113.255"sv, false },
//|         { "203.0.114.0"sv, false },     { "239.255.255.255"sv, false },
//|         { "240.0.0.0"sv, false },       { "247.252.0.18"sv, false },
//|         { "255.255.255.254"sv, false }, { "255.255.255.255"sv, true },
//|         { "0:0:0:0:0:0:0:1"sv, false }, { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 20] = [
        (sv!("0.0.0.0"), false),
        (sv!("10.0.0.0"), false),
        (sv!("10.255.0.255"), false),
        (sv!("100.64.0.0"), false),
        (sv!("127.0.0.0"), false),
        (sv!("169.253.255.255"), false),
        (sv!("169.254.0.0"), false),
        (sv!("169.254.255.255"), false),
        (sv!("172.16.0.0"), false),
        (sv!("172.17.78.245"), false),
        (sv!("172.31.255.255"), false),
        (sv!("203.0.113.255"), false),
        (sv!("203.0.114.0"), false),
        (sv!("239.255.255.255"), false),
        (sv!("240.0.0.0"), false),
        (sv!("247.252.0.18"), false),
        (sv!("255.255.255.254"), false),
        (sv!("255.255.255.255"), true),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv4_limited_broadcast()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv4_limited_broadcast(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6Unspecified)
//| {
TEST_F!(NetTest, isIPv6Unspecified, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, true },
//|         { "0:0:0:0:0:0:0:0"sv, true },
//|         { "::1"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, false },
//|         { "::ffff:255.255.255.255"sv, false },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, false },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, false },
//|         { "fe80::1234:5678:9876:5432"sv, false },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, false },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, false },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), true),
        (sv!("0:0:0:0:0:0:0:0"), true),
        (sv!("::1"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), false),
        (sv!("::ffff:255.255.255.255"), false),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), false),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2003::"), false),
        (sv!("fe80::"), false),
        (sv!("fe80::1234:5678:9876:5432"), false),
        (sv!("fe80::ffff:ffff:ffff:ffff"), false),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), false),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_unspecified()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_unspecified(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6Loopback)
//| {
TEST_F!(NetTest, isIPv6Loopback, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, false },
//|         { "0:0:0:0:0:0:0:0"sv, false },
//|         { "::1"sv, true },
//|         { "0:0:0:0:0:0:0:1"sv, true },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, false },
//|         { "::ffff:255.255.255.255"sv, false },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, false },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, false },
//|         { "fe80::1234:5678:9876:5432"sv, false },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, false },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, false },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), false),
        (sv!("0:0:0:0:0:0:0:0"), false),
        (sv!("::1"), true),
        (sv!("0:0:0:0:0:0:0:1"), true),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), false),
        (sv!("::ffff:255.255.255.255"), false),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), false),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2003::"), false),
        (sv!("fe80::"), false),
        (sv!("fe80::1234:5678:9876:5432"), false),
        (sv!("fe80::ffff:ffff:ffff:ffff"), false),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), false),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_loopback()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_loopback(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6IPv4Mapped)
//| {
TEST_F!(NetTest, isIPv6IPv4Mapped, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, false },
//|         { "0:0:0:0:0:0:0:0"sv, false },
//|         { "::1"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, true },
//|         { "::ffff:255.255.255.255"sv, true },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, false },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, false },
//|         { "fe80::1234:5678:9876:5432"sv, false },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, false },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, false },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), false),
        (sv!("0:0:0:0:0:0:0:0"), false),
        (sv!("::1"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), true),
        (sv!("::ffff:255.255.255.255"), true),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), false),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2003::"), false),
        (sv!("fe80::"), false),
        (sv!("fe80::1234:5678:9876:5432"), false),
        (sv!("fe80::ffff:ffff:ffff:ffff"), false),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), false),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_ipv4_mapped()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_ipv4_mapped(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6Teredo)
//| {
TEST_F!(NetTest, isIPv6Teredo, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, false },
//|         { "0:0:0:0:0:0:0:0"sv, false },
//|         { "::1"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, false },
//|         { "::ffff:255.255.255.255"sv, false },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, true },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, true },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, true },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, false },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, false },
//|         { "fe80::1234:5678:9876:5432"sv, false },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, false },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, false },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), false),
        (sv!("0:0:0:0:0:0:0:0"), false),
        (sv!("::1"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), false),
        (sv!("::ffff:255.255.255.255"), false),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), true),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), true),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), true),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), false),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2003::"), false),
        (sv!("fe80::"), false),
        (sv!("fe80::1234:5678:9876:5432"), false),
        (sv!("fe80::ffff:ffff:ffff:ffff"), false),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), false),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_teredo()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_teredo(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6And6to4)
//| {
TEST_F!(NetTest, isIPv6And6to4, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, false },
//|         { "0:0:0:0:0:0:0:0"sv, false },
//|         { "::1"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, false },
//|         { "::ffff:255.255.255.255"sv, false },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, true },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, true },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, false },
//|         { "fe80::1234:5678:9876:5432"sv, false },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, false },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, false },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), false),
        (sv!("0:0:0:0:0:0:0:0"), false),
        (sv!("::1"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), false),
        (sv!("::ffff:255.255.255.255"), false),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), true),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), true),
        (sv!("2003::"), false),
        (sv!("fe80::"), false),
        (sv!("fe80::1234:5678:9876:5432"), false),
        (sv!("fe80::ffff:ffff:ffff:ffff"), false),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), false),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_6to4()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_6to4(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6LinkLocal)
//| {
TEST_F!(NetTest, isIPv6LinkLocal, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, false },
//|         { "0:0:0:0:0:0:0:0"sv, false },
//|         { "::1"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, false },
//|         { "::ffff:255.255.255.255"sv, false },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, false },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, true },
//|         { "fe80::1234:5678:9876:5432"sv, true },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, true },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, false },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), false),
        (sv!("0:0:0:0:0:0:0:0"), false),
        (sv!("::1"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), false),
        (sv!("::ffff:255.255.255.255"), false),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), false),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2003::"), false),
        (sv!("fe80::"), true),
        (sv!("fe80::1234:5678:9876:5432"), true),
        (sv!("fe80::ffff:ffff:ffff:ffff"), true),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), false),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_link_local()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_link_local(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, isIPv6Multicast)
//| {
TEST_F!(NetTest, isIPv6Multicast, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 26>{ {
//|         { "0.0.0.0"sv, false },
//|         { "169.254.0.0"sv, false },
//|         { "::"sv, false },
//|         { "0:0:0:0:0:0:0:0"sv, false },
//|         { "::1"sv, false },
//|         { "0:0:0:0:0:0:0:1"sv, false },
//|         { "0:0:0:0:0:0:0:2"sv, false },
//|         { "::fffe:ffff:ffff"sv, false },
//|         { "::ffff:0:0"sv, false },
//|         { "::ffff:255.255.255.255"sv, false },
//|         { "::1:0:0:0"sv, false },
//|         { "2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001::"sv, false },
//|         { "2001:0:0eab:dead::a0:abcd:4e"sv, false },
//|         { "2001:0:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2001:1::"sv, false },
//|         { "2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2002::"sv, false },
//|         { "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "2003::"sv, false },
//|         { "fe80::"sv, false },
//|         { "fe80::1234:5678:9876:5432"sv, false },
//|         { "fe80::ffff:ffff:ffff:ffff"sv, false },
//|         { "feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, false },
//|         { "ff00::"sv, true },
//|         { "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"sv, true },
//|     } };
    const Tests: [(&[u8], bool); 26] = [
        (sv!("0.0.0.0"), false),
        (sv!("169.254.0.0"), false),
        (sv!("::"), false),
        (sv!("0:0:0:0:0:0:0:0"), false),
        (sv!("::1"), false),
        (sv!("0:0:0:0:0:0:0:1"), false),
        (sv!("0:0:0:0:0:0:0:2"), false),
        (sv!("::fffe:ffff:ffff"), false),
        (sv!("::ffff:0:0"), false),
        (sv!("::ffff:255.255.255.255"), false),
        (sv!("::1:0:0:0"), false),
        (sv!("2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001::"), false),
        (sv!("2001:0:0eab:dead::a0:abcd:4e"), false),
        (sv!("2001:0:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2001:1::"), false),
        (sv!("2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2002::"), false),
        (sv!("2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("2003::"), false),
        (sv!("fe80::"), false),
        (sv!("fe80::1234:5678:9876:5432"), false),
        (sv!("fe80::ffff:ffff:ffff:ffff"), false),
        (sv!("feff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), false),
        (sv!("ff00::"), true),
        (sv!("ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"), true),
    ];
//|
//|     for (auto const& [presentation, expected] : Tests)
//|     {
    for &(presentation, expected) in Tests.iter() {
//|         auto const address = tr_address::from_string(presentation);
        let address = tr_address::from_string(presentation);
//|         ASSERT_TRUE(address.has_value());
        ASSERT_TRUE!(address.is_some());
//|         EXPECT_EQ(expected, address->is_ipv6_multicast()) << presentation;
        EXPECT_EQ!(expected, address.as_ref().unwrap().is_ipv6_multicast(); presentation);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, ipCompare)
//| {
TEST_F!(NetTest, ipCompare, |this| {
//|     static constexpr auto IpPairs = std::array{
//|         std::tuple{ "223.18.245.229"sv, "8.8.8.8"sv, 1 },
//|         std::tuple{ "0.0.0.0"sv, "255.255.255.255"sv, -1 },
//|         std::tuple{ "8.8.8.8"sv, "8.8.8.8"sv, 0 },
//|         std::tuple{ "8.8.8.8"sv, "2001:0:0eab:dead::a0:abcd:4e"sv, -1 },
//|         std::tuple{ "2001:1890:1112:1::20"sv, "2001:0:0eab:dead::a0:abcd:4e"sv, 1 },
//|         std::tuple{ "2001:1890:1112:1::20"sv, "[2001:0:0eab:dead::a0:abcd:4e]"sv, 1 },
//|         std::tuple{ "2001:1890:1112:1::20"sv, "2001:1890:1112:1::20"sv, 0 },
//|         std::tuple{ "2001:1890:1112:1::20"sv, "[2001:1890:1112:1::20]"sv, 0 },
//|     };
    const IpPairs: [(&[u8], &[u8], i32); 8] = [
        (sv!("223.18.245.229"), sv!("8.8.8.8"), 1),
        (sv!("0.0.0.0"), sv!("255.255.255.255"), -1),
        (sv!("8.8.8.8"), sv!("8.8.8.8"), 0),
        (sv!("8.8.8.8"), sv!("2001:0:0eab:dead::a0:abcd:4e"), -1),
        (sv!("2001:1890:1112:1::20"), sv!("2001:0:0eab:dead::a0:abcd:4e"), 1),
        (sv!("2001:1890:1112:1::20"), sv!("[2001:0:0eab:dead::a0:abcd:4e]"), 1),
        (sv!("2001:1890:1112:1::20"), sv!("2001:1890:1112:1::20"), 0),
        (sv!("2001:1890:1112:1::20"), sv!("[2001:1890:1112:1::20]"), 0),
    ];
//|
//|     for (auto const& [sv1, sv2, res] : IpPairs)
//|     {
    for &(sv1, sv2, res) in IpPairs.iter() {
//|         auto const ip1 = *tr_address::from_string(sv1);
        let ip1 = tr_address::from_string(sv1).unwrap();
//|         auto const ip2 = *tr_address::from_string(sv2);
        let ip2 = tr_address::from_string(sv2).unwrap();
//|
//|         EXPECT_EQ(ip1.compare(ip2) < 0, res < 0) << sv1 << ' ' << sv2;
        EXPECT_EQ!(ip1.compare(&ip2) < 0, res < 0; sv1, ' ', sv2);
//|         EXPECT_EQ(ip1.compare(ip2) > 0, res > 0) << sv1 << ' ' << sv2;
        EXPECT_EQ!(ip1.compare(&ip2) > 0, res > 0; sv1, ' ', sv2);
//|         EXPECT_EQ(ip1.compare(ip2) == 0, res == 0) << sv1 << ' ' << sv2;
        EXPECT_EQ!(ip1.compare(&ip2) == 0, res == 0; sv1, ' ', sv2);
//|         EXPECT_EQ(ip1 < ip2, res < 0) << sv1 << ' ' << sv2;
        EXPECT_EQ!(ip1 < ip2, res < 0; sv1, ' ', sv2);
//|         EXPECT_EQ(ip1 > ip2, res > 0) << sv1 << ' ' << sv2;
        EXPECT_EQ!(ip1 > ip2, res > 0; sv1, ' ', sv2);
//|         EXPECT_EQ(ip1 == ip2, res == 0) << sv1 << ' ' << sv2;
        EXPECT_EQ!(ip1 == ip2, res == 0; sv1, ' ', sv2);
//|     }
    }
//| }
});
//|
//| TEST_F(NetTest, IPv4MappedAddress)
//| {
TEST_F!(NetTest, IPv4MappedAddress, |this| {
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, std::string_view>, 14>{ {
//|         { "::ffff:1.0.0.0"sv, "1.0.0.0"sv },
//|         { "::ffff:10.0.0.0"sv, "10.0.0.0"sv },
//|         { "::ffff:10.255.0.0"sv, "10.255.0.0"sv },
//|         { "::ffff:10.255.0.255"sv, "10.255.0.255"sv },
//|         { "::ffff:100.64.0.0"sv, "100.64.0.0"sv },
//|         { "::ffff:100.128.0.0"sv, "100.128.0.0"sv },
//|         { "::ffff:126.0.0.0"sv, "126.0.0.0"sv },
//|         { "::ffff:127.0.0.0"sv, "127.0.0.0"sv },
//|         { "::ffff:169.253.255.255"sv, "169.253.255.255"sv },
//|         { "::ffff:169.254.0.0"sv, "169.254.0.0"sv },
//|         { "::ffff:169.254.255.255"sv, "169.254.255.255"sv },
//|         { "::ffff:169.255.0.0"sv, "169.255.0.0"sv },
//|         { "::ffff:223.0.0.0"sv, "223.0.0.0"sv },
//|         { "::ffff:224.0.0.0"sv, "224.0.0.0"sv },
//|     } };
    const Tests: [(&[u8], &[u8]); 14] = [
        (sv!("::ffff:1.0.0.0"), sv!("1.0.0.0")),
        (sv!("::ffff:10.0.0.0"), sv!("10.0.0.0")),
        (sv!("::ffff:10.255.0.0"), sv!("10.255.0.0")),
        (sv!("::ffff:10.255.0.255"), sv!("10.255.0.255")),
        (sv!("::ffff:100.64.0.0"), sv!("100.64.0.0")),
        (sv!("::ffff:100.128.0.0"), sv!("100.128.0.0")),
        (sv!("::ffff:126.0.0.0"), sv!("126.0.0.0")),
        (sv!("::ffff:127.0.0.0"), sv!("127.0.0.0")),
        (sv!("::ffff:169.253.255.255"), sv!("169.253.255.255")),
        (sv!("::ffff:169.254.0.0"), sv!("169.254.0.0")),
        (sv!("::ffff:169.254.255.255"), sv!("169.254.255.255")),
        (sv!("::ffff:169.255.0.0"), sv!("169.255.0.0")),
        (sv!("::ffff:223.0.0.0"), sv!("223.0.0.0")),
        (sv!("::ffff:224.0.0.0"), sv!("224.0.0.0")),
    ];
//|
//|     for (auto const& [mapped_sv, native_sv] : Tests)
//|     {
    for &(mapped_sv, native_sv) in Tests.iter() {
//|         auto const mapped = tr_address::from_string(mapped_sv);
        let mapped = tr_address::from_string(mapped_sv);
//|         ASSERT_TRUE(mapped);
        ASSERT_TRUE!(mapped.is_some());
//|
//|         auto const native = mapped->from_ipv4_mapped();
        let native = mapped.as_ref().unwrap().from_ipv4_mapped();
//|         ASSERT_TRUE(native);
        ASSERT_TRUE!(native.is_some());
//|
//|         EXPECT_EQ(native_sv, native->display_name());
        EXPECT_EQ!(native_sv, native.as_ref().unwrap().display_name__2());
//|     }
    }
//| }
});

// ---- Rust-only section: BUG-41 regression tests (NW-B1, NW-B7), not translated from upstream.
// The compact readers take a slice: a truncated input returns None instead of reading past the end (upstream and the
// pre-fix port read a fixed number of bytes from a bare pointer).
TEST!(NetTest, bug41_from_compact_short_input_is_none, {
    let bytes: [u8; 18] = [1, 2, 3, 4, 0x1A, 0xE1, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
    EXPECT_TRUE!(tr_address::from_compact_ipv4(&bytes[..3]).is_none());
    EXPECT_TRUE!(tr_address::from_compact_ipv6(&bytes[..15]).is_none());
    EXPECT_TRUE!(tr_port::from_compact(&bytes[..1]).is_none());
    EXPECT_TRUE!(tr_socket_address::from_compact_ipv4(&bytes[..5]).is_none());
    EXPECT_TRUE!(tr_socket_address::from_compact_ipv6(&bytes[..17]).is_none());
    // a whole record is read and the rest of the input is returned
    let (sa, rest) = tr_socket_address::from_compact_ipv4(&bytes[..7]).unwrap();
    EXPECT_EQ!(sv!("1.2.3.4"), sa.address().display_name__2());
    EXPECT_EQ!(6881, sa.port().host());
    EXPECT_EQ!(&bytes[6..7], rest);
    // a truncated trailing record is not turned into a peer
    EXPECT_EQ!(1, tr_pex::from_compact_ipv4(&bytes[..11], &[]).len());
});

// if_nametoindex() returns 0 when it fails: that is no interface index.
TEST!(NetTest, bug41_nametoindex_zero_is_none, {
    EXPECT_EQ!(None, crate::net::interface_index_from_nametoindex(0));
    EXPECT_EQ!(Some(3), crate::net::interface_index_from_nametoindex(3));
});

// display_name(out) returns a view into out.
TEST!(NetTest, bug41_display_name_writes_into_out, {
    let addr = tr_address::from_string(b"10.10.10.5").unwrap();
    let mut out = [0u8; 46];
    let name = addr.display_name(&mut out);
    EXPECT_EQ!(sv!("10.10.10.5"), name);
});
