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

// ---- Rust-only section: RW-08 golden tests, not translated from upstream.
// [no-equivalent: RW-08 golden tests; they pin the address strings, sockaddr, compact and hash behaviour of the
// libevent based code so that the std based rewrite can be checked against it]

// libevent's own evutil_inet_ntop (third-party/libevent/evutil.c; the bundled build sets EVENT__HAVE_INET_NTOP 0, so it
// never calls the libc inet_ntop) ported line by line. IPv4-compatible (words 0-5 zero, words 6 and 7 both non-zero)
// prints "::a.b.c.d", IPv4-mapped (words 0-4 zero, word 5 ffff) prints "::ffff:a.b.c.d"; otherwise the first longest run
// of at least two zero words is "::" and every other word prints as %x.
fn rw08_evutil_ntop(addr: &tr_address) -> String {
    let mut b = Vec::new();
    addr.to_compact(&mut b);
    if b.len() == 4 {
        return format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3]);
    }
    let words: Vec<u32> = (0..8).map(|i| ((b[2 * i] as u32) << 8) + b[2 * i + 1] as u32).collect();
    if words[..5].iter().all(|&w| w == 0) && ((words[5] == 0 && words[6] != 0 && words[7] != 0) || words[5] == 0xffff) {
        if words[5] == 0 {
            return format!("::{}.{}.{}.{}", b[12], b[13], b[14], b[15]);
        }
        return format!("::{:x}:{}.{}.{}.{}", words[5], b[12], b[13], b[14], b[15]);
    }
    let (mut longest_gap_len, mut longest_gap_pos) = (0usize, -1i32);
    let mut i = 0usize;
    while i < 8 {
        if words[i] == 0 {
            let cur_gap_pos = i as i32;
            i += 1;
            let mut cur_gap_len = 1;
            while i < 8 && words[i] == 0 {
                i += 1;
                cur_gap_len += 1;
            }
            if cur_gap_len > longest_gap_len {
                longest_gap_pos = cur_gap_pos;
                longest_gap_len = cur_gap_len;
            }
        } else {
            i += 1;
        }
    }
    if longest_gap_len <= 1 {
        longest_gap_pos = -1;
    }
    let mut out = String::new();
    let mut i = 0usize;
    while i < 8 {
        if words[i] == 0 && longest_gap_pos == i as i32 {
            if i == 0 {
                out.push(':');
            }
            out.push(':');
            while i < 8 && words[i] == 0 {
                i += 1;
            }
            continue;
        }
        out.push_str(&format!("{:x}", words[i]));
        if i != 7 {
            out.push(':');
        }
        i += 1;
    }
    out
}

fn rw08_v6(b: [u8; 16]) -> tr_address {
    tr_address::from_compact_ipv6(&b).unwrap().0
}

fn rw08_v4(b: [u8; 4]) -> tr_address {
    tr_address::from_compact_ipv4(&b).unwrap().0
}

fn rw08_words(w: [u16; 8]) -> tr_address {
    let mut b = [0u8; 16];
    for (i, x) in w.iter().enumerate() {
        b[2 * i..2 * i + 2].copy_from_slice(&x.to_be_bytes());
    }
    rw08_v6(b)
}

TEST!(NetTest, rw08_display_name_matches_evutil, {
    // literal rows (input text -> evutil output); each is also checked against the port above
    let rows: &[(&str, &str)] = &[
        ("::", "::"),
        ("::1", "::1"),
        ("::2", "::2"),
        ("::1.2.3.4", "::1.2.3.4"),
        ("::102:304", "::1.2.3.4"),
        ("::0.0.0.1", "::1"),
        ("::0.1.0.0", "::1:0"),
        ("::1:0", "::1:0"),
        ("::1:80", "::0.1.0.128"),
        ("::ffff:0:0", "::ffff:0.0.0.0"),
        ("::ffff:0.0.0.0", "::ffff:0.0.0.0"),
        ("::ffff:1.2.3.4", "::ffff:1.2.3.4"),
        ("::ffff:102:304", "::ffff:1.2.3.4"),
        ("0:0:0:0:0:ffff:102:304", "::ffff:1.2.3.4"),
        ("::ffff:0:102:304", "::ffff:0:102:304"),
        ("::1:ffff:102:304", "::1:ffff:102:304"),
        ("1:0:2:3:4:5:6:7", "1:0:2:3:4:5:6:7"),
        ("1:0:0:2:0:0:3:4", "1::2:0:0:3:4"),
        ("1:0:0:2:0:0:0:4", "1:0:0:2::4"),
        ("2001:db8::1", "2001:db8::1"),
        ("2001:DB8:0:0:0:0:0:1", "2001:db8::1"),
        ("fe80::", "fe80::"),
        ("fe80::1", "fe80::1"),
        ("ff02::1", "ff02::1"),
        ("1::", "1::"),
        ("1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7:8"),
        ("1:2:3:4:5:6:7::", "1:2:3:4:5:6:7:0"),
        ("::2:3:4:5:6:7:8", "0:2:3:4:5:6:7:8"),
        ("0:0:1::", "0:0:1::"),
        ("::1:0:0:0:0", "0:0:0:1::"),
        ("abcd:ef01:2345:6789:abcd:ef01:2345:6789", "abcd:ef01:2345:6789:abcd:ef01:2345:6789"),
        ("0:0:0:0:1:0:0:0", "::1:0:0:0"),
        ("1.2.3.4", "1.2.3.4"),
        ("0.0.0.0", "0.0.0.0"),
        ("255.255.255.255", "255.255.255.255"),
        ("10.0.0.1", "10.0.0.1"),
    ];
    for (input, expected) in rows {
        let addr = tr_address::from_string(input.as_bytes()).unwrap();
        EXPECT_EQ!(expected.as_bytes().to_vec(), addr.display_name__2());
        EXPECT_EQ!(expected.to_string(), rw08_evutil_ntop(&addr));
    }
    // structured addresses: every zero run position and length, IPv4-compatible and IPv4-mapped
    let mut n = 0usize;
    for base in 0..8usize {
        for len in 0..=(8 - base) {
            for fill in [1u16, 0xffff, 0x0a0b] {
                let mut w = [fill; 8];
                for x in w.iter_mut().skip(base).take(len) {
                    *x = 0;
                }
                let addr = rw08_words(w);
                EXPECT_EQ!(rw08_evutil_ntop(&addr).into_bytes(), addr.display_name__2());
                n += 1;
            }
        }
    }
    // seeded xorshift: half random, half with words 0-5 forced to the compatible/mapped shapes or random zero words
    let mut s: u64 = 0x2545_f491_4f6c_dd1d;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    for k in 0..20_000 {
        let mut b = [0u8; 16];
        b[..8].copy_from_slice(&next().to_ne_bytes());
        b[8..].copy_from_slice(&next().to_ne_bytes());
        match k % 4 {
            1 => b[..12].fill(0),
            2 => {
                b[..10].fill(0);
                b[10] = 0xff;
                b[11] = 0xff;
            }
            3 => {
                let mask = next();
                for i in 0..8 {
                    if mask >> i & 1 == 1 {
                        b[2 * i] = 0;
                        b[2 * i + 1] = 0;
                    }
                }
            }
            _ => {}
        }
        if k % 16 == 5 {
            b[12..14].fill(0);
        }
        if k % 16 == 9 {
            b[14..16].fill(0);
        }
        let addr = rw08_v6(b);
        EXPECT_EQ!(rw08_evutil_ntop(&addr).into_bytes(), addr.display_name__2());
        let a4 = rw08_v4([b[0], b[1], b[2], b[3]]);
        EXPECT_EQ!(rw08_evutil_ntop(&a4).into_bytes(), a4.display_name__2());
        n += 1;
    }
    EXPECT_TRUE!(n > 20_000);
});

TEST!(NetTest, rw08_display_name_buffer_rules, {
    for text in ["1.2.3.4", "255.255.255.255", "2001:db8::1", "::ffff:1.2.3.4", "abcd:ef01:2345:6789:abcd:ef01:2345:6789"] {
        let addr = tr_address::from_string(text.as_bytes()).unwrap();
        let name = text.to_lowercase().into_bytes();
        let mut out0: [u8; 0] = [];
        EXPECT_EQ!(sv!("Invalid address"), addr.display_name(&mut out0));
        // evutil_inet_ntop: IPv4 needs room for the NUL; IPv6 fails only when the name is longer than the buffer and
        // otherwise strlcpy()s it, so a buffer of exactly the name's length gets the name minus its last byte
        let mut out1 = vec![0xAAu8; name.len()];
        if addr.is_ipv4() {
            EXPECT_EQ!(sv!("Invalid address"), addr.display_name(&mut out1));
        } else {
            EXPECT_EQ!(&name[..name.len() - 1], addr.display_name(&mut out1));
            EXPECT_EQ!(0u8, out1[name.len() - 1]);
        }
        let mut out1b = vec![0xAAu8; name.len() - 1];
        EXPECT_EQ!(sv!("Invalid address"), addr.display_name(&mut out1b));
        let mut out2 = vec![0xAAu8; name.len() + 1];
        EXPECT_EQ!(&name[..], addr.display_name(&mut out2));
        EXPECT_EQ!(0u8, out2[name.len()]);
        EXPECT_EQ!(&name[..], &out2[..name.len()]);
        let mut out3 = vec![0xAAu8; 64];
        EXPECT_EQ!(&name[..], addr.display_name(&mut out3));
        EXPECT_EQ!(0u8, out3[name.len()]);
    }
});

fn rw08_from_string_row(input: &[u8]) -> String {
    let a = tr_address::from_string(input).map_or("-".to_string(), |a| String::from_utf8(a.display_name__2()).unwrap());
    let s = tr_socket_address::from_string(input).map_or("-".to_string(), |s| String::from_utf8(s.display_name__2()).unwrap());
    format!("{} {}", a, s)
}

fn rw08_from_string_inputs() -> Vec<Vec<u8>> {
    let mut v: Vec<Vec<u8>> = [
        // tools/difftest/gen_lib_cases.py gen_addr literals ("2001:db8::1%eth0" is left out: eth0 is not in every container)
        "1.2.3.4", "0.0.0.0", "255.255.255.255", "256.1.1.1", "1.2.3", "1.2.3.4.5", "01.02.03.04", "1.2.3.4:80", "1.2.3.4:0",
        "1.2.3.4:65535", "1.2.3.4:65536", "1.2.3.4:-1", "1.2.3.4:", ":80", "", " ", "1.2.3.4 ", " 1.2.3.4", "::", "::1",
        "[::1]", "[::1]:80", "[::1]:", "::1:80", "[::ffff:1.2.3.4]:5", "::ffff:1.2.3.4", "2001:db8::1", "2001:DB8::1",
        "2001:db8:0:0:0:0:0:1", "fe80::1%lo", "fe80::1%999", "[fe80::1%1]:7", "[2001:db8::1]:6881",
        "[2001:db8::1]6881", "[2001:db8::1", "2001:db8::1]", "1:2:3:4:5:6:7:8", "1:2:3:4:5:6:7:8:9", "g::1", "localhost",
        "example.com:80", "0x7f.0.0.1", "127.1", "1.2.3.4abc", "abc", "[::]:1", "[::]", "1.2.3.4:99999999999",
        "1.2.3.4:00080", "1.2.3.4:+80", "[1.2.3.4]:80", "0:0:0:0:0:ffff:102:304", "::1.2.3.4", "1::", "::1::",
        // evutil_parse_sockaddr_port edge cases
        "1.2.3.4:80x", "1.2.3.4: 80", "1.2.3.4:4295032831", "1.2.3.4:-0", "1.2.3.4:4294967376", "1.2.3.4:  +80",
        "[::1]x", "[::1]:", "[::1]:0", "[::1]:65536", "[::1]:80:", "[::1]]:80", "[[::1]]:80",
        "fe80::1%lo", "fe80::1%", "fe80::1%7", "fe80::1%+7", "fe80::1% 7", "fe80::1%-1", "fe80::1%nosuchif0", "fe80::1%lo:80",
        "[fe80::1%lo]:80", "[fe80::1%nosuchif0]:80", "fe80::1%7x", "1.2.3.4%lo",
        "1:2:3:4:5:6:7::", "::1:2:3:4:5:6:7", "1::2:3:4:5:6:7", "1:2:3:4:5:6:1.2.3.4", "::ffff:01.2.3.4", "00001::",
        "1.2.3.04", "1::2::3", ":1::", "::1.2.3", "1:2:3:4:5:6:7:8::", "::ffff:1.2.3.4:80", "1:2:3:4:5:6:7:1.2.3.4",
        "1.2.3.4.", ".1.2.3.4", "1..2.3", "1.2.3.-4", "1.2.3.4:80:90", "[1:2:3:4:5:6:7:8]:65535", "::FFFF:1.2.3.4",
        "fffff::", "::1:2:3:4:5:6:1.2.3.4", "1:2:3:4:5::1.2.3.4", "0.0.0.0:1",
    ]
    .iter()
    .map(|s| s.as_bytes().to_vec())
    .collect();
    v.push(b"1.2.3.4\0junk".to_vec());
    v.push(b"[::1]\0:80".to_vec());
    v.push([b"[".as_slice(), &[b'1'; 128], b"]"].concat());
    v.push([b"[".as_slice(), &[b'1'; 127], b"]"].concat());
    v.push([[b'9'; 128].as_slice(), b":1"].concat());
    v.push([[b'9'; 127].as_slice(), b":1"].concat());
    v
}

TEST!(NetTest, rw08_from_string_table, {
    // expected values captured by running the evutil_parse_sockaddr_port based code (C58 524360b5); one line per input:
    // tr_address::from_string display (or -), then tr_socket_address::from_string display (or -)
    let expected = RW08_FROM_STRING_EXPECTED.lines().collect::<Vec<_>>();
    let inputs = rw08_from_string_inputs();
    EXPECT_EQ!(inputs.len(), expected.len());
    for (input, want) in inputs.iter().zip(expected) {
        let got = rw08_from_string_row(input);
        EXPECT_EQ!((String::from_utf8_lossy(input).to_string(), want.to_string()), (String::from_utf8_lossy(input).to_string(), got));
    }
});

TEST!(NetTest, rw08_sockaddr_roundtrip, {
    for (text, port, family, len) in [
        ("1.2.3.4", 6881u16, libc::AF_INET, 16u32),
        ("255.0.128.1", 1, libc::AF_INET, 16),
        ("2001:db8::1", 51413, libc::AF_INET6, 28),
        ("::ffff:1.2.3.4", 65535, libc::AF_INET6, 28),
        ("fe80::1", 0x1234, libc::AF_INET6, 28),
    ] {
        let addr = tr_address::from_string(text.as_bytes()).unwrap();
        let (ss, sslen) = tr_socket_address::to_sockaddr(&addr, tr_port::from_host(port));
        EXPECT_EQ!(family, ss.ss_family as i32);
        EXPECT_EQ!(len, sslen as u32);
        let back = crate::sys_net::address_of_storage(&ss).unwrap();
        EXPECT_EQ!(addr, *back.address());
        EXPECT_EQ!(port, back.port().host());
        let mut compact = Vec::new();
        tr_socket_address::to_compact__4(&mut compact, Some(&ss));
        let mut want = Vec::new();
        tr_socket_address::new__2(&addr, tr_port::from_host(port)).to_compact__2(&mut want);
        EXPECT_EQ!(want, compact);
    }
    let mut unix: libc::sockaddr_storage = <libc::sockaddr_storage as crate::sys_net::CPlain>::zeroed();
    unix.ss_family = libc::AF_UNIX as libc::sa_family_t;
    EXPECT_TRUE!(crate::sys_net::address_of_storage(&unix).is_none());
    let mut out = Vec::new();
    tr_socket_address::to_compact__4(&mut out, Some(&unix));
    tr_socket_address::to_compact__4(&mut out, None);
    EXPECT_TRUE!(out.is_empty());
});

TEST!(NetTest, rw08_compact_and_hash, {
    let a4 = tr_address::from_string(b"1.2.3.4").unwrap();
    let a6 = tr_address::from_string(b"2001:db8::ff").unwrap();
    let mut out = Vec::new();
    a4.to_compact(&mut out);
    a6.to_compact(&mut out);
    tr_socket_address::new__2(&a4, tr_port::from_host(0x1AE1)).to_compact__2(&mut out);
    tr_socket_address::new__2(&a6, tr_port::from_host(0x0102)).to_compact__2(&mut out);
    let want: Vec<u8> = [
        &[1u8, 2, 3, 4][..],
        &[0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff],
        &[1, 2, 3, 4, 0x1A, 0xE1],
        &[0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0x01, 0x02],
    ]
    .concat();
    EXPECT_EQ!(want, out);
    // IPv4 hash: hash_combine(u32::from_ne_bytes(octets), port)
    let hasher = std__hash__tr_socket_address;
    for (text, port) in [("1.2.3.4", 6881u16), ("255.255.255.255", 65535), ("0.0.0.0", 0), ("10.20.30.40", 1)] {
        let addr = tr_address::from_string(text.as_bytes()).unwrap();
        let mut c = Vec::new();
        addr.to_compact(&mut c);
        let a = u32::from_ne_bytes([c[0], c[1], c[2], c[3]]) as usize;
        let b = port as usize;
        let want = a ^ (b.wrapping_add(0x9e37_79b9).wrapping_add(a << 6).wrapping_add(a >> 2));
        EXPECT_EQ!(want, hasher.operator_call(&tr_socket_address::new__2(&addr, tr_port::from_host(port))));
    }
    EXPECT_EQ!(RW08_HASH_1234_6881, hasher.operator_call(&tr_socket_address::new__2(&a4, tr_port::from_host(6881))));
    // IPv6 hash: equal for equal addresses
    let b6 = tr_address::from_string(b"2001:DB8:0::FF").unwrap();
    EXPECT_EQ!(
        hasher.operator_call(&tr_socket_address::new__2(&a6, tr_port::from_host(7))),
        hasher.operator_call(&tr_socket_address::new__2(&b6, tr_port::from_host(7)))
    );
    // compare: IPv4 < IPv6 < no type; byte order within a family
    let none = tr_address::new();
    let a4b = tr_address::from_string(b"1.2.3.5").unwrap();
    let a6b = tr_address::from_string(b"2001:db8::1:0").unwrap();
    let cmp = [a4.compare(&a6), a6.compare(&a4), a4.compare(&none), none.compare(&a6), a4.compare(&a4b), a4b.compare(&a4), a6.compare(&a6b), a6.compare(&b6)];
    EXPECT_EQ!(RW08_COMPARE_SIGNS, cmp.map(i32::signum));
    EXPECT_TRUE!(a4 < a6 && a4 < a4b && a6 < a6b && a6 == b6);
});

TEST!(NetTest, rw08_interface_index, {
    let lo = tr_address::from_string(b"127.0.0.1").unwrap().to_interface_index();
    EXPECT_TRUE!(lo.is_some_and(|n| n > 0));
    EXPECT_EQ!(None, tr_address::from_string(b"192.0.2.1").unwrap().to_interface_index());
});
// RW-31a golden tests: the evutil helpers (nonblocking, reuseaddr, close) and isIPAddressWithOptionalPort (evutil_parse_sockaddr_port)
TEST!(NetTest, rw31a_evutil_socket_helpers, {
    use crate::sys_net::*;
    let fd = sys_socket_type(libc::AF_INET, libc::SOCK_DGRAM);
    EXPECT_TRUE!(fd >= 0);
    // reuseaddr: off by default, on after the helper (returns 0), still on after a second call
    let mut v = -1i32;
    let mut len = std::mem::size_of::<i32>() as libc::socklen_t;
    EXPECT_EQ!(0, sys_getsockopt_int(fd, libc::SOL_SOCKET, libc::SO_REUSEADDR, &mut v, &mut len));
    EXPECT_EQ!(0, v);
    EXPECT_EQ!(0, sys_make_listen_socket_reuseable(fd));
    EXPECT_EQ!(0, sys_make_listen_socket_reuseable(fd));
    len = std::mem::size_of::<i32>() as libc::socklen_t;
    EXPECT_EQ!(0, sys_getsockopt_int(fd, libc::SOL_SOCKET, libc::SO_REUSEADDR, &mut v, &mut len));
    EXPECT_TRUE!(v != 0);
    // nonblocking: bind to loopback, then a read with no data returns -1/EAGAIN at once (a blocking socket would hang the test)
    let (ss, sslen) = tr_socket_address::to_sockaddr(&tr_address::from_string(b"127.0.0.1").unwrap(), tr_port::from_host(0));
    EXPECT_EQ!(0, sys_bind(fd, &ss, sslen));
    EXPECT_EQ!(0, sys_make_socket_nonblocking(fd));
    EXPECT_EQ!(0, sys_make_socket_nonblocking(fd));
    let mut buf = [0u8; 16];
    let mut from: libc::sockaddr_storage = <libc::sockaddr_storage as CPlain>::zeroed();
    let mut fromlen = std::mem::size_of::<libc::sockaddr_storage>() as libc::socklen_t;
    EXPECT_EQ!(-1, sys_recvfrom(fd, &mut buf, &mut from, &mut fromlen));
    EXPECT_EQ!(libc::EAGAIN, crate::shim::sys::errno());
    // close: the descriptor is gone afterwards
    sys_close(fd);
    len = std::mem::size_of::<i32>() as libc::socklen_t;
    EXPECT_EQ!(-1, sys_getsockopt_int(fd, libc::SOL_SOCKET, libc::SO_TYPE, &mut v, &mut len));
    EXPECT_EQ!(libc::EBADF, crate::shim::sys::errno());
    // an invalid descriptor fails with -1
    EXPECT_EQ!(-1, sys_make_socket_nonblocking(-1));
    EXPECT_EQ!(-1, sys_make_listen_socket_reuseable(-1));
});

TEST!(NetTest, rw31a_is_ip_address_with_optional_port_table, {
    // expected values captured from the evutil_parse_sockaddr_port based code (base 7d005f20), one 0/1 per rw08_from_string_inputs() row
    let got: String = rw08_from_string_inputs().iter().map(|i| if crate::rpc_server::isIPAddressWithOptionalPort(i) { '1' } else { '0' }).collect();
    EXPECT_EQ!(RW31A_IS_IP_EXPECTED, got);
});

const RW31A_IS_IP_EXPECTED: &str = "11100011010000000111110111111111110010000000011011011101110111000110111111011000111110100000000000110011110000";
const RW08_FROM_STRING_EXPECTED: &str = "\
1.2.3.4 1.2.3.4:0\n\
0.0.0.0 0.0.0.0:0\n\
255.255.255.255 255.255.255.255:0\n\
- -\n\
- -\n\
- -\n\
1.2.3.4 1.2.3.4:0\n\
1.2.3.4 1.2.3.4:80\n\
- -\n\
1.2.3.4 1.2.3.4:65535\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
1.2.3.4 1.2.3.4:0\n\
:: [::]:0\n\
::1 [::1]:0\n\
::1 [::1]:0\n\
::1 [::1]:80\n\
- -\n\
::0.1.0.128 [::0.1.0.128]:0\n\
::ffff:1.2.3.4 [::ffff:1.2.3.4]:5\n\
::ffff:1.2.3.4 [::ffff:1.2.3.4]:0\n\
2001:db8::1 [2001:db8::1]:0\n\
2001:db8::1 [2001:db8::1]:0\n\
2001:db8::1 [2001:db8::1]:0\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:7\n\
2001:db8::1 [2001:db8::1]:6881\n\
2001:db8::1 [2001:db8::1]:0\n\
- -\n\
- -\n\
1:2:3:4:5:6:7:8 [1:2:3:4:5:6:7:8]:0\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
:: [::]:1\n\
:: [::]:0\n\
- -\n\
1.2.3.4 1.2.3.4:80\n\
1.2.3.4 1.2.3.4:80\n\
- -\n\
::ffff:1.2.3.4 [::ffff:1.2.3.4]:0\n\
::1.2.3.4 [::1.2.3.4]:0\n\
1:: [1::]:0\n\
- -\n\
1.2.3.4 1.2.3.4:80\n\
1.2.3.4 1.2.3.4:80\n\
1.2.3.4 1.2.3.4:65535\n\
- -\n\
1.2.3.4 1.2.3.4:80\n\
1.2.3.4 1.2.3.4:80\n\
::1 [::1]:0\n\
- -\n\
- -\n\
- -\n\
::1 [::1]:80\n\
::1 [::1]:0\n\
- -\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:0\n\
- -\n\
fe80::1 [fe80::1]:0\n\
fe80::1 [fe80::1]:80\n\
- -\n\
- -\n\
- -\n\
1:2:3:4:5:6:7:0 [1:2:3:4:5:6:7:0]:0\n\
0:1:2:3:4:5:6:7 [0:1:2:3:4:5:6:7]:0\n\
1:0:2:3:4:5:6:7 [1:0:2:3:4:5:6:7]:0\n\
1:2:3:4:5:6:102:304 [1:2:3:4:5:6:102:304]:0\n\
::ffff:1.2.3.4 [::ffff:1.2.3.4]:0\n\
- -\n\
1.2.3.4 1.2.3.4:0\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
- -\n\
1:2:3:4:5:6:7:8 [1:2:3:4:5:6:7:8]:65535\n\
::ffff:1.2.3.4 [::ffff:1.2.3.4]:0\n\
- -\n\
- -\n\
1:2:3:4:5:0:102:304 [1:2:3:4:5:0:102:304]:0\n\
0.0.0.0 0.0.0.0:1\n\
1.2.3.4 1.2.3.4:0\n\
::1 [::1]:0\n\
- -\n\
- -\n\
- -\n\
- -\n\
";
// std__hash__tr_socket_address of 1.2.3.4:6881 on a little-endian 64-bit target (captured on the base)
const RW08_HASH_1234_6881: usize = 6911940443;
const RW08_COMPARE_SIGNS: [i32; 8] = [-1, 1, -1, 1, -1, 1, -1, 0];
