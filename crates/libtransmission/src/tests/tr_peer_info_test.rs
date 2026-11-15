use crate::*;
//@ upstream: tests/libtransmission/tr-peer-info-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <tuple>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/peer-mgr.h>
use crate::peer_mgr::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| using PeerInfoTest = ::libtransmission::test::TransmissionTest;
pub type PeerInfoTest = TransmissionTest;
//|
//| TEST_F(PeerInfoTest, mergeConnectable)
//| {
TEST_F!(PeerInfoTest, mergeConnectable, |this| {
//|     // Same as the truth table in tr_peer_info::merge()
//|     static auto constexpr Tests = std::array{
//|         std::pair{ std::tuple{ std::optional{ true }, true, std::optional{ true }, true }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, true, std::optional{ true }, false }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, true, std::optional{ false }, false }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional{ true }, true, std::optional<bool>{}, true }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, true, std::optional<bool>{}, false }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, false, std::optional{ true }, true }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, false, std::optional{ true }, false }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, false, std::optional{ false }, false }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional{ true }, false, std::optional<bool>{}, true }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ true }, false, std::optional<bool>{}, false }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional{ false }, false, std::optional{ true }, true }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional{ false }, false, std::optional{ true }, false }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional{ false }, false, std::optional{ false }, false }, std::optional{ false } },
//|         std::pair{ std::tuple{ std::optional{ false }, false, std::optional<bool>{}, true }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional{ false }, false, std::optional<bool>{}, false }, std::optional{ false } },
//|         std::pair{ std::tuple{ std::optional<bool>{}, true, std::optional{ true }, true }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional<bool>{}, true, std::optional{ true }, false }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional<bool>{}, true, std::optional{ false }, false }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional<bool>{}, true, std::optional<bool>{}, true }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional<bool>{}, true, std::optional<bool>{}, false }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional<bool>{}, false, std::optional{ true }, true }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional<bool>{}, false, std::optional{ true }, false }, std::optional{ true } },
//|         std::pair{ std::tuple{ std::optional<bool>{}, false, std::optional{ false }, false }, std::optional{ false } },
//|         std::pair{ std::tuple{ std::optional<bool>{}, false, std::optional<bool>{}, true }, std::optional<bool>{} },
//|         std::pair{ std::tuple{ std::optional<bool>{}, false, std::optional<bool>{}, false }, std::optional<bool>{} },
//|     };
    const Tests: [((Option<bool>, bool, Option<bool>, bool), Option<bool>); 25] = [
        ((Some(true), true, Some(true), true), Some(true)),
        ((Some(true), true, Some(true), false), Some(true)),
        ((Some(true), true, Some(false), false), None),
        ((Some(true), true, None, true), Some(true)),
        ((Some(true), true, None, false), Some(true)),
        ((Some(true), false, Some(true), true), Some(true)),
        ((Some(true), false, Some(true), false), Some(true)),
        ((Some(true), false, Some(false), false), None),
        ((Some(true), false, None, true), Some(true)),
        ((Some(true), false, None, false), Some(true)),
        ((Some(false), false, Some(true), true), None),
        ((Some(false), false, Some(true), false), None),
        ((Some(false), false, Some(false), false), Some(false)),
        ((Some(false), false, None, true), None),
        ((Some(false), false, None, false), Some(false)),
        ((None, true, Some(true), true), Some(true)),
        ((None, true, Some(true), false), Some(true)),
        ((None, true, Some(false), false), None),
        ((None, true, None, true), None),
        ((None, true, None, false), None),
        ((None, false, Some(true), true), Some(true)),
        ((None, false, Some(true), false), Some(true)),
        ((None, false, Some(false), false), Some(false)),
        ((None, false, None, true), None),
        ((None, false, None, false), None),
    ];
//|     static_assert(std::size(Tests) == 25U);
    const _: () = assert!(Tests.len() == 25);
//|
//|     for (auto const& [condition, result] : Tests)
//|     {
    for &(condition, result) in Tests.iter() {
//|         auto const& [this_connectable, this_connected, that_connectable, that_connected] = condition;
        let (this_connectable, this_connected, that_connectable, that_connected) = condition;
//|
//|         auto info_this = tr_peer_info{ tr_address{}, 0, TR_PEER_FROM_PEX, {} };
        // [deviation: tr_peer_info_test.300]
        let mut info_this = tr_peer_info::new__2(tr_address::default(), 0, TR_PEER_FROM_PEX, Box::new(|| -> tr_port { panic!("empty std::function called") }));
//|         auto info_that = tr_peer_info{ tr_address{}, 0, TR_PEER_FROM_PEX, {} };
        // [deviation: tr_peer_info_test.301]
        let mut info_that = tr_peer_info::new__2(tr_address::default(), 0, TR_PEER_FROM_PEX, Box::new(|| -> tr_port { panic!("empty std::function called") }));
//|
//|         if (this_connectable)
//|         {
        if this_connectable.is_some() {
//|             info_this.set_connectable(*this_connectable);
            info_this.set_connectable(this_connectable.unwrap());
//|         }
        }
//|         info_this.set_connected(time_t{}, this_connected);
        info_this.set_connected(0, this_connected, false);
//|
//|         if (that_connectable)
//|         {
        if that_connectable.is_some() {
//|             info_that.set_connectable(*that_connectable);
            info_that.set_connectable(that_connectable.unwrap());
//|         }
        }
//|         info_that.set_connected(time_t{}, that_connected);
        info_that.set_connected(0, that_connected, false);
//|
//|         info_this.merge(info_that);
        info_this.merge(&mut info_that);
//|
//|         EXPECT_EQ(info_this.is_connectable(), result);
        EXPECT_EQ!(*info_this.is_connectable(), result);
//|     }
    }
//| }
});
//|
//| TEST_F(PeerInfoTest, updateCanonicalPriority)
//| {
TEST_F!(PeerInfoTest, updateCanonicalPriority, |this| {
//|     static auto constexpr Tests = std::array{
//|         // crc32-c(624C14007BD50000), default mask
//|         std::tuple{ "123.213.32.10:51413"sv, "98.76.54.32:6881"sv, uint32_t{ 0xEC2D7224 } },
//|         // crc32-c(7BD520007BD52140), /16 mask
//|         std::tuple{ "123.213.32.10:51413"sv, "123.213.33.234:6881"sv, uint32_t{ 0xF61850A9 } },
//|         // crc32-c(7BD5200A7BD520EA), /24 mask
//|         std::tuple{ "123.213.32.10:51413"sv, "123.213.32.234:6881"sv, uint32_t{ 0x99568189 } },
//|         // crc32-c(1AE1C8D5), peer port
//|         std::tuple{ "123.213.32.10:51413"sv, "123.213.32.10:6881"sv, uint32_t{ 0x9F852E9F } },
//|         // crc32-c(2A032880F177010550441004000005542A032880F27701455044100400000145), default mask
//|         std::tuple{ "[2a03:2880:f277:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:185:face:b00c:0:25de]:6881"sv,
//|                     uint32_t{ 0xE4D0F2E2 } },
//|         // crc32-c(2A032880F177F14550441004000001452A032880F177F2055044100400000554), /48 mask
//|         std::tuple{ "[2a03:2880:f177:f1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:f285:face:b00c:0:25de]:6881"sv,
//|                     uint32_t{ 0xCD993D35 } },
//|         // crc32-c(2A032880F177018550441004000005542A032880F17701CD5044100400000145), /56 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:185:face:b00c:0:25de]:6881"sv,
//|                     uint32_t{ 0xF47E9889 } },
//|         // crc32-c(2A032880F17701CDFA441004000001452A032880F17701CDFB44100400000554), /64 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:fbce:b00c:0:25de]:6881"sv,
//|                     uint32_t{ 0x2BC35C30 } },
//|         // crc32-c(2A032880F17701CDFACE1004000001452A032880F17701CDFACF100400000554), /72 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:facf:b00c:0:25de]:6881"sv,
//|                     uint32_t{ 0x04BFAA11 } },
//|         // crc32-c(2A032880F17701CDFACEB005000005542A032880F17701CDFACEB50400000145), /80 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b50c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:face:b00d:0:25de]:6881"sv,
//|                     uint32_t{ 0xA0F96012 } },
//|         // crc32-c(2A032880F17701CDFACEB00C000001452A032880F17701CDFACEB00D00000554), /88 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:face:b00d:0:25de]:6881"sv,
//|                     uint32_t{ 0x47FC5342 } },
//|         // crc32-c(2A032880F17701CDFACEB00C005505542A032880F17701CDFACEB00CFF000145), /96 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:ff00:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:face:b00c:ff:25de]:6881"sv,
//|                     uint32_t{ 0x51BB5B16 } },
//|         // crc32-c(2A032880F17701CDFACEB00C000001452A032880F17701CDFACEB00C00010554), /104 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:face:b00c:1:25de]:6881"sv,
//|                     uint32_t{ 0xDAACAE90 } },
//|         // crc32-c(2A032880F17701CDFACEB00C000001452A032880F17701CDFACEB00C00002554), /112 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:face:b00c:0:25de]:6881"sv,
//|                     uint32_t{ 0x0066DFEC } },
//|         // crc32-c(2A032880F17701CDFACEB00C000001452A032880F17701CDFACEB00C00001654), /120 mask
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:51413"sv,
//|                     "[2a03:2880:f177:1cd:face:b00c:0:16de]:6881"sv,
//|                     uint32_t{ 0x74CF65F6 } },
//|         // crc32-c(1AE11AE2), peer port
//|         std::tuple{ "[2a03:2880:f177:1cd:face:b00c:0:167]:6882"sv,
//|                     "[2a03:2880:f177:1cd:face:b00c:0:167]:6881"sv,
//|                     uint32_t{ 0x67F8FE57 } },
//|     };
    const Tests: [(&[u8], &[u8], u32); 16] = [
        (sv!("123.213.32.10:51413"), sv!("98.76.54.32:6881"), 0xEC2D7224),
        (sv!("123.213.32.10:51413"), sv!("123.213.33.234:6881"), 0xF61850A9),
        (sv!("123.213.32.10:51413"), sv!("123.213.32.234:6881"), 0x99568189),
        (sv!("123.213.32.10:51413"), sv!("123.213.32.10:6881"), 0x9F852E9F),
        (sv!("[2a03:2880:f277:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:185:face:b00c:0:25de]:6881"), 0xE4D0F2E2),
        (sv!("[2a03:2880:f177:f1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:f285:face:b00c:0:25de]:6881"), 0xCD993D35),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:185:face:b00c:0:25de]:6881"), 0xF47E9889),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:fbce:b00c:0:25de]:6881"), 0x2BC35C30),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:facf:b00c:0:25de]:6881"), 0x04BFAA11),
        (sv!("[2a03:2880:f177:1cd:face:b50c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:face:b00d:0:25de]:6881"), 0xA0F96012),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:face:b00d:0:25de]:6881"), 0x47FC5342),
        (sv!("[2a03:2880:f177:1cd:face:b00c:ff00:167]:51413"), sv!("[2a03:2880:f177:1cd:face:b00c:ff:25de]:6881"), 0x51BB5B16),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:face:b00c:1:25de]:6881"), 0xDAACAE90),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:face:b00c:0:25de]:6881"), 0x0066DFEC),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:51413"), sv!("[2a03:2880:f177:1cd:face:b00c:0:16de]:6881"), 0x74CF65F6),
        (sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:6882"), sv!("[2a03:2880:f177:1cd:face:b00c:0:167]:6881"), 0x67F8FE57),
    ];
//|
//|     for (auto const& [client_sockaddr_str, peer_sockaddr_str, expected] : Tests)
//|     {
    for &(client_sockaddr_str, peer_sockaddr_str, expected) in Tests.iter() {
//|         auto client_sockaddr = tr_socket_address::from_string(client_sockaddr_str);
        let mut client_sockaddr = tr_socket_address::from_string(client_sockaddr_str);
//|         auto peer_sockaddr = tr_socket_address::from_string(peer_sockaddr_str);
        let mut peer_sockaddr = tr_socket_address::from_string(peer_sockaddr_str);
//|         EXPECT_TRUE(client_sockaddr && peer_sockaddr) << "Test case is bugged";
        EXPECT_TRUE!(client_sockaddr.is_some() && peer_sockaddr.is_some(); "Test case is bugged");
//|         if (!client_sockaddr || !peer_sockaddr)
//|         {
        if client_sockaddr.is_none() || peer_sockaddr.is_none() {
//|             continue;
            continue;
//|         }
        }
//|
        // [deviation: tr_peer_info_test.302]
        let client_sockaddr__p: *const Option<tr_socket_address> = &client_sockaddr;
//|         auto const info = tr_peer_info{
//|             *peer_sockaddr,
//|             0,
//|             TR_PEER_FROM_PEX,
//|             client_sockaddr->address(),
//|             [&client_sockaddr] { return client_sockaddr->port(); },
//|         };
        let info = tr_peer_info::new(
            peer_sockaddr.unwrap(),
            0,
            TR_PEER_FROM_PEX,
            *client_sockaddr.as_ref().unwrap().address(),
            Box::new(move || {
                // SAFETY: client_sockaddr outlives every call of the closure, as in upstream
                unsafe { (*client_sockaddr__p).as_ref().unwrap().port() }
            }),
        );
//|         EXPECT_EQ(info.get_canonical_priority(), expected);
        EXPECT_EQ!(info.get_canonical_priority(), expected);
//|     }
    }
//| }
});
