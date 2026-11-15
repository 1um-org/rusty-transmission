use crate::*;
//@ upstream: tests/libtransmission/announcer-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cassert>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #define LIBTRANSMISSION_ANNOUNCER_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/announcer-common.h>
use crate::announcer_common::*;
//| #include <libtransmission/net.h>
use crate::net::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using AnnouncerTest = ::libtransmission::test::TransmissionTest;
pub type AnnouncerTest = TransmissionTest;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| static char const* const LogName = "LogName";
const LogName: &[u8] = sv!("LogName");
//|
//| TEST_F(AnnouncerTest, parseHttpAnnounceResponseNoPeers)
//| {
TEST_F!(AnnouncerTest, parseHttpAnnounceResponseNoPeers, |this| {
//|     // clang-format off
//|     auto constexpr NoPeers =
//|         "d"
//|             "8:complete" "i3e"
//|             "10:downloaded" "i2e"
//|             "10:incomplete" "i0e"
//|             "8:interval" "i1803e"
//|             "12:min interval" "i1800e"
//|             "5:peers" "0:"
//|             "11:external ip" "4:\x01\x02\x03\x04"
//|         "e"sv;
const NoPeers: &[u8] = sv!("d8:completei3e10:downloadedi2e10:incompletei0e8:intervali1803e12:min intervali1800e5:peers0:11:external ip4:\x01\x02\x03\x04e");
//|     // clang-format on
//|
//|     auto response = tr_announce_response{};
    let mut response = tr_announce_response::new();
//|     tr_announcerParseHttpAnnounceResponse(response, NoPeers, LogName);
    tr_announcerParseHttpAnnounceResponse(&mut response, NoPeers, LogName);
//|     EXPECT_EQ(1803, response.interval);
    EXPECT_EQ!(1803, response.interval);
//|     EXPECT_EQ(1800, response.min_interval);
    EXPECT_EQ!(1800, response.min_interval);
//|     EXPECT_EQ(3, response.seeders);
    EXPECT_EQ!(Some(3), response.seeders);
//|     EXPECT_EQ(0, response.leechers);
    EXPECT_EQ!(Some(0), response.leechers);
//|     EXPECT_EQ(2, response.downloads);
    EXPECT_EQ!(Some(2), response.downloads);
//|     auto addr = tr_address::from_string("1.2.3.4");
    let addr = tr_address::from_string(b"1.2.3.4");
//|     EXPECT_TRUE(addr.has_value());
    EXPECT_TRUE!(addr.is_some());
//|     assert(addr.has_value());
    debug_assert!(addr.is_some());
//|     EXPECT_EQ(*addr, response.external_ip);
    EXPECT_EQ!(Some(addr.unwrap()), response.external_ip);
//|     EXPECT_EQ(0U, std::size(response.pex));
    EXPECT_EQ!(0, response.pex.len());
//|     EXPECT_EQ(0U, std::size(response.pex6));
    EXPECT_EQ!(0, response.pex6.len());
//|     EXPECT_EQ(""sv, response.errmsg);
    EXPECT_EQ!(sv!(""), response.errmsg);
//|     EXPECT_EQ(""sv, response.warning);
    EXPECT_EQ!(sv!(""), response.warning);
//| }
});
//|
//| TEST_F(AnnouncerTest, parseHttpAnnounceResponsePexCompact)
//| {
TEST_F!(AnnouncerTest, parseHttpAnnounceResponsePexCompact, |this| {
//|     // clang-format off
//|     auto constexpr IPv4Peers =
//|         "d"
//|             "8:complete" "i3e"
//|             "10:downloaded" "i2e"
//|             "10:incomplete" "i0e"
//|             "8:interval" "i1803e"
//|             "12:min interval" "i1800e"
//|             "5:peers"
//|             "6:\x7F\x00\x00\x01\xfc\x27"
//|         "e"sv;
const IPv4Peers: &[u8] = b"d8:completei3e10:downloadedi2e10:incompletei0e8:intervali1803e12:min intervali1800e5:peers6:\x7F\x00\x00\x01\xFC'e";
//|     // clang-format on
//|
//|     auto response = tr_announce_response{};
    let mut response = tr_announce_response::new();
//|     tr_announcerParseHttpAnnounceResponse(response, IPv4Peers, LogName);
    tr_announcerParseHttpAnnounceResponse(&mut response, IPv4Peers, LogName);
//|     EXPECT_EQ(1803, response.interval);
    EXPECT_EQ!(1803, response.interval);
//|     EXPECT_EQ(1800, response.min_interval);
    EXPECT_EQ!(1800, response.min_interval);
//|     EXPECT_EQ(3, response.seeders);
    EXPECT_EQ!(Some(3), response.seeders);
//|     EXPECT_EQ(0, response.leechers);
    EXPECT_EQ!(Some(0), response.leechers);
//|     EXPECT_EQ(2, response.downloads);
    EXPECT_EQ!(Some(2), response.downloads);
//|     EXPECT_EQ(""sv, response.errmsg);
    EXPECT_EQ!(sv!(""), response.errmsg);
//|     EXPECT_EQ(""sv, response.warning);
    EXPECT_EQ!(sv!(""), response.warning);
//|     EXPECT_EQ(1U, std::size(response.pex));
    EXPECT_EQ!(1, response.pex.len());
//|     EXPECT_EQ(0U, std::size(response.pex6));
    EXPECT_EQ!(0, response.pex6.len());
//|
//|     if (std::size(response.pex) == 1)
//|     {
    if response.pex.len() == 1 {
//|         EXPECT_EQ("127.0.0.1:64551"sv, response.pex[0].display_name());
        EXPECT_EQ!(sv!("127.0.0.1:64551"), response.pex[0].display_name());
//|     }
    }
//| }
});
//|
//| TEST_F(AnnouncerTest, parseHttpAnnounceResponsePexList)
//| {
TEST_F!(AnnouncerTest, parseHttpAnnounceResponsePexList, |this| {
//|     // clang-format off
//|     auto constexpr IPv4Peers =
//|         "d"
//|             "8:complete" "i3e"
//|             "10:downloaded" "i2e"
//|             "10:incomplete" "i0e"
//|             "8:interval" "i1803e"
//|             "12:min interval" "i1800e"
//|             "5:peers"
//|             "l"
//|                 "d"
//|                     "7:peer id" "20:-TR300Z-0123456789AB"
//|                     "2:ip" "7:8.8.4.4"
//|                     "4:port" "i53e"
//|                 "e"
//|             "e"
//|         "e"sv;
const IPv4Peers: &[u8] = sv!("d8:completei3e10:downloadedi2e10:incompletei0e8:intervali1803e12:min intervali1800e5:peersld7:peer id20:-TR300Z-0123456789AB2:ip7:8.8.4.44:porti53eeee");
//|     // clang-format on
//|
//|     auto response = tr_announce_response{};
    let mut response = tr_announce_response::new();
//|     tr_announcerParseHttpAnnounceResponse(response, IPv4Peers, LogName);
    tr_announcerParseHttpAnnounceResponse(&mut response, IPv4Peers, LogName);
//|     EXPECT_EQ(1803, response.interval);
    EXPECT_EQ!(1803, response.interval);
//|     EXPECT_EQ(1800, response.min_interval);
    EXPECT_EQ!(1800, response.min_interval);
//|     EXPECT_EQ(3, response.seeders);
    EXPECT_EQ!(Some(3), response.seeders);
//|     EXPECT_EQ(0, response.leechers);
    EXPECT_EQ!(Some(0), response.leechers);
//|     EXPECT_EQ(2, response.downloads);
    EXPECT_EQ!(Some(2), response.downloads);
//|     EXPECT_EQ(""sv, response.errmsg);
    EXPECT_EQ!(sv!(""), response.errmsg);
//|     EXPECT_EQ(""sv, response.warning);
    EXPECT_EQ!(sv!(""), response.warning);
//|     EXPECT_EQ(1U, std::size(response.pex));
    EXPECT_EQ!(1, response.pex.len());
//|     EXPECT_EQ(0U, std::size(response.pex6));
    EXPECT_EQ!(0, response.pex6.len());
//|
//|     if (std::size(response.pex) == 1)
//|     {
    if response.pex.len() == 1 {
//|         EXPECT_EQ("8.8.4.4:53"sv, response.pex[0].display_name());
        EXPECT_EQ!(sv!("8.8.4.4:53"), response.pex[0].display_name());
//|     }
    }
//| }
});
//|
//| TEST_F(AnnouncerTest, parseHttpAnnounceResponseFailureReason)
//| {
TEST_F!(AnnouncerTest, parseHttpAnnounceResponseFailureReason, |this| {
//|     // clang-format off
//|     auto constexpr NoPeers =
//|         "d"
//|             "8:complete" "i3e"
//|             "14:failure reason" "6:foobar"
//|             "10:downloaded" "i2e"
//|             "10:incomplete" "i0e"
//|             "8:interval" "i1803e"
//|             "12:min interval" "i1800e"
//|             "5:peers" "0:"
//|         "e"sv;
const NoPeers: &[u8] = sv!("d8:completei3e14:failure reason6:foobar10:downloadedi2e10:incompletei0e8:intervali1803e12:min intervali1800e5:peers0:e");
//|     // clang-format on
//|
//|     auto response = tr_announce_response{};
    let mut response = tr_announce_response::new();
//|     tr_announcerParseHttpAnnounceResponse(response, NoPeers, LogName);
    tr_announcerParseHttpAnnounceResponse(&mut response, NoPeers, LogName);
//|     EXPECT_EQ(1803, response.interval);
    EXPECT_EQ!(1803, response.interval);
//|     EXPECT_EQ(1800, response.min_interval);
    EXPECT_EQ!(1800, response.min_interval);
//|     EXPECT_EQ(3, response.seeders);
    EXPECT_EQ!(Some(3), response.seeders);
//|     EXPECT_EQ(0, response.leechers);
    EXPECT_EQ!(Some(0), response.leechers);
//|     EXPECT_EQ(2, response.downloads);
    EXPECT_EQ!(Some(2), response.downloads);
//|     EXPECT_EQ(0U, std::size(response.pex));
    EXPECT_EQ!(0, response.pex.len());
//|     EXPECT_EQ(0U, std::size(response.pex6));
    EXPECT_EQ!(0, response.pex6.len());
//|     EXPECT_EQ("foobar"sv, response.errmsg);
    EXPECT_EQ!(sv!("foobar"), response.errmsg);
//|     EXPECT_EQ(""sv, response.warning);
    EXPECT_EQ!(sv!(""), response.warning);
//| }
});
//|
//| TEST_F(AnnouncerTest, parseHttpScrapeResponseMulti)
//| {
TEST_F!(AnnouncerTest, parseHttpScrapeResponseMulti, |this| {
//|     // clang-format off
//|     auto constexpr ResponseBenc =
//|         "d"
//|             "5:files"
//|             "d"
//|                 "20:aaaaaaaaaaaaaaaaaaaa"
//|                 "d"
//|                     "8:complete" "i1e"
//|                     "10:incomplete" "i2e"
//|                     "10:downloaded" "i3e"
//|                 "e"
//|
//|                 "20:bbbbbbbbbbbbbbbbbbbb"
//|                 "d"
//|                     "8:complete" "i4e"
//|                     "10:incomplete" "i5e"
//|                     "10:downloaded" "i6e"
//|                 "e"
//|
//|                 "20:cccccccccccccccccccc"
//|                 "d"
//|                     "8:complete" "i7e"
//|                     "10:incomplete" "i8e"
//|                     "10:downloaded" "i9e"
//|                 "e"
//|             "e"
//|         "e"sv;
const ResponseBenc: &[u8] = sv!("d5:filesd20:aaaaaaaaaaaaaaaaaaaad8:completei1e10:incompletei2e10:downloadedi3ee20:bbbbbbbbbbbbbbbbbbbbd8:completei4e10:incompletei5e10:downloadedi6ee20:ccccccccccccccccccccd8:completei7e10:incompletei8e10:downloadedi9eeee");
//|     // clang-format on
//|
//|     auto response = tr_scrape_response{};
    let mut response = tr_scrape_response::new();
//|     std::fill_n(std::data(response.rows[0].info_hash), std::size(response.rows[0].info_hash), std::byte{ 'a' });
    response.rows[0].info_hash.fill(b'a');
//|     std::fill_n(std::data(response.rows[1].info_hash), std::size(response.rows[1].info_hash), std::byte{ 'b' });
    response.rows[1].info_hash.fill(b'b');
//|     std::fill_n(std::data(response.rows[2].info_hash), std::size(response.rows[2].info_hash), std::byte{ 'c' });
    response.rows[2].info_hash.fill(b'c');
//|     response.row_count = 3U;
    response.row_count = 3;
//|     tr_announcerParseHttpScrapeResponse(response, ResponseBenc, LogName);
    tr_announcerParseHttpScrapeResponse(&mut response, ResponseBenc, LogName);
//|
//|     EXPECT_EQ(1, response.rows[0].seeders);
    EXPECT_EQ!(Some(1), response.rows[0].seeders);
//|     EXPECT_EQ(2, response.rows[0].leechers);
    EXPECT_EQ!(Some(2), response.rows[0].leechers);
//|     EXPECT_EQ(3, response.rows[0].downloads);
    EXPECT_EQ!(Some(3), response.rows[0].downloads);
//|
//|     EXPECT_EQ(4, response.rows[1].seeders);
    EXPECT_EQ!(Some(4), response.rows[1].seeders);
//|     EXPECT_EQ(5, response.rows[1].leechers);
    EXPECT_EQ!(Some(5), response.rows[1].leechers);
//|     EXPECT_EQ(6, response.rows[1].downloads);
    EXPECT_EQ!(Some(6), response.rows[1].downloads);
//|
//|     EXPECT_EQ(7, response.rows[2].seeders);
    EXPECT_EQ!(Some(7), response.rows[2].seeders);
//|     EXPECT_EQ(8, response.rows[2].leechers);
    EXPECT_EQ!(Some(8), response.rows[2].leechers);
//|     EXPECT_EQ(9, response.rows[2].downloads);
    EXPECT_EQ!(Some(9), response.rows[2].downloads);
//| }
});
//|
//| TEST_F(AnnouncerTest, parseHttpScrapeResponseMultiWithUnexpected)
//| {
TEST_F!(AnnouncerTest, parseHttpScrapeResponseMultiWithUnexpected, |this| {
//|     // clang-format off
//|     auto constexpr ResponseBenc =
//|         "d"
//|             "5:files"
//|             "d"
//|                 "20:aaaaaaaaaaaaaaaaaaaa"
//|                 "d"
//|                     "8:complete" "i1e"
//|                     "10:incomplete" "i2e"
//|                     "10:downloaded" "i3e"
//|                 "e"
//|
//|                 "20:bbbbbbbbbbbbbbbbbbbb"
//|                 "d"
//|                     "8:complete" "i4e"
//|                     "10:incomplete" "i5e"
//|                     "10:downloaded" "i6e"
//|                 "e"
//|
//|                 "20:cccccccccccccccccccc"
//|                 "d"
//|                     "8:complete" "i7e"
//|                     "10:incomplete" "i8e"
//|                     "10:downloaded" "i9e"
//|                 "e"
//|
//|                 "20:dddddddddddddddddddd"
//|                 "d"
//|                     "8:complete" "i7e"
//|                     "10:incomplete" "i8e"
//|                     "10:downloaded" "i9e"
//|                 "e"
//|             "e"
//|         "e"sv;
const ResponseBenc: &[u8] = sv!("d5:filesd20:aaaaaaaaaaaaaaaaaaaad8:completei1e10:incompletei2e10:downloadedi3ee20:bbbbbbbbbbbbbbbbbbbbd8:completei4e10:incompletei5e10:downloadedi6ee20:ccccccccccccccccccccd8:completei7e10:incompletei8e10:downloadedi9ee20:ddddddddddddddddddddd8:completei7e10:incompletei8e10:downloadedi9eeee");
//|     // clang-format on
//|
//|     auto response = tr_scrape_response{};
    let mut response = tr_scrape_response::new();
//|     std::fill_n(std::data(response.rows[0].info_hash), std::size(response.rows[0].info_hash), std::byte{ 'a' });
    response.rows[0].info_hash.fill(b'a');
//|     std::fill_n(std::data(response.rows[1].info_hash), std::size(response.rows[1].info_hash), std::byte{ 'b' });
    response.rows[1].info_hash.fill(b'b');
//|     std::fill_n(std::data(response.rows[2].info_hash), std::size(response.rows[2].info_hash), std::byte{ 'c' });
    response.rows[2].info_hash.fill(b'c');
//|     response.row_count = 3U;
    response.row_count = 3;
//|     tr_announcerParseHttpScrapeResponse(response, ResponseBenc, LogName);
    tr_announcerParseHttpScrapeResponse(&mut response, ResponseBenc, LogName);
//|
//|     EXPECT_EQ(1, response.rows[0].seeders);
    EXPECT_EQ!(Some(1), response.rows[0].seeders);
//|     EXPECT_EQ(2, response.rows[0].leechers);
    EXPECT_EQ!(Some(2), response.rows[0].leechers);
//|     EXPECT_EQ(3, response.rows[0].downloads);
    EXPECT_EQ!(Some(3), response.rows[0].downloads);
//|
//|     EXPECT_EQ(4, response.rows[1].seeders);
    EXPECT_EQ!(Some(4), response.rows[1].seeders);
//|     EXPECT_EQ(5, response.rows[1].leechers);
    EXPECT_EQ!(Some(5), response.rows[1].leechers);
//|     EXPECT_EQ(6, response.rows[1].downloads);
    EXPECT_EQ!(Some(6), response.rows[1].downloads);
//|
//|     EXPECT_EQ(7, response.rows[2].seeders);
    EXPECT_EQ!(Some(7), response.rows[2].seeders);
//|     EXPECT_EQ(8, response.rows[2].leechers);
    EXPECT_EQ!(Some(8), response.rows[2].leechers);
//|     EXPECT_EQ(9, response.rows[2].downloads);
    EXPECT_EQ!(Some(9), response.rows[2].downloads);
//| }
});
//|
//| TEST_F(AnnouncerTest, parseHttpScrapeResponseMultiWithMissing)
//| {
TEST_F!(AnnouncerTest, parseHttpScrapeResponseMultiWithMissing, |this| {
//|     // clang-format off
//|     auto constexpr ResponseBenc =
//|         "d"
//|             "5:files"
//|             "d"
//|                 "20:aaaaaaaaaaaaaaaaaaaa"
//|                 "d"
//|                     "8:complete" "i1e"
//|                     "10:incomplete" "i2e"
//|                     "10:downloaded" "i3e"
//|                 "e"
//|
//|                 "20:cccccccccccccccccccc"
//|                 "d"
//|                     "8:complete" "i7e"
//|                     "10:incomplete" "i8e"
//|                     "10:downloaded" "i9e"
//|                 "e"
//|             "e"
//|         "e"sv;
const ResponseBenc: &[u8] = sv!("d5:filesd20:aaaaaaaaaaaaaaaaaaaad8:completei1e10:incompletei2e10:downloadedi3ee20:ccccccccccccccccccccd8:completei7e10:incompletei8e10:downloadedi9eeee");
//|     // clang-format on
//|
//|     auto response = tr_scrape_response{};
    let mut response = tr_scrape_response::new();
//|     std::fill_n(std::data(response.rows[0].info_hash), std::size(response.rows[0].info_hash), std::byte{ 'a' });
    response.rows[0].info_hash.fill(b'a');
//|     std::fill_n(std::data(response.rows[1].info_hash), std::size(response.rows[1].info_hash), std::byte{ 'b' });
    response.rows[1].info_hash.fill(b'b');
//|     std::fill_n(std::data(response.rows[2].info_hash), std::size(response.rows[2].info_hash), std::byte{ 'c' });
    response.rows[2].info_hash.fill(b'c');
//|     response.row_count = 3U;
    response.row_count = 3;
//|     tr_announcerParseHttpScrapeResponse(response, ResponseBenc, LogName);
    tr_announcerParseHttpScrapeResponse(&mut response, ResponseBenc, LogName);
//|
//|     EXPECT_EQ(1, response.rows[0].seeders);
    EXPECT_EQ!(Some(1), response.rows[0].seeders);
//|     EXPECT_EQ(2, response.rows[0].leechers);
    EXPECT_EQ!(Some(2), response.rows[0].leechers);
//|     EXPECT_EQ(3, response.rows[0].downloads);
    EXPECT_EQ!(Some(3), response.rows[0].downloads);
//|
//|     EXPECT_EQ(std::nullopt, response.rows[1].seeders);
    EXPECT_EQ!(None::<i64>, response.rows[1].seeders);
//|     EXPECT_EQ(std::nullopt, response.rows[1].leechers);
    EXPECT_EQ!(None::<i64>, response.rows[1].leechers);
//|     EXPECT_EQ(std::nullopt, response.rows[1].downloads);
    EXPECT_EQ!(None::<i64>, response.rows[1].downloads);
//|
//|     EXPECT_EQ(7, response.rows[2].seeders);
    EXPECT_EQ!(Some(7), response.rows[2].seeders);
//|     EXPECT_EQ(8, response.rows[2].leechers);
    EXPECT_EQ!(Some(8), response.rows[2].leechers);
//|     EXPECT_EQ(9, response.rows[2].downloads);
    EXPECT_EQ!(Some(9), response.rows[2].downloads);
//| }
});
