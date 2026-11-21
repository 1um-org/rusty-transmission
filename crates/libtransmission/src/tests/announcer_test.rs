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
use crate::torrent::*;
use crate::announcer::*;
use crate::peer_mgr::tr_pex;
use crate::transmission::*;
use crate::session::*;
use crate::utils::tr_time;
use crate::log::*;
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

// [deviation: announcer.652] regression test for BUG-23 ANNOUNCER-B2: out-of-range tracker intervals are clamped
TEST_F!(AnnouncerTest, parseHttpAnnounceResponseClampsIntervals, |this| {
    const Body: &[u8] = sv!("d8:intervali9223372036854775807e12:min intervali-5e5:peers0:e");
    let mut response = tr_announce_response::new();
    tr_announcerParseHttpAnnounceResponse(&mut response, Body, LogName);
    EXPECT_EQ!(i32::MAX as i64, response.interval);
    EXPECT_EQ!(0, response.min_interval);
});

// [deviation: announcer.657] regression test for BUG-23 ANNOUNCER-B6: a peer port outside 0..=65535 is not wrapped
TEST_F!(AnnouncerTest, parseHttpAnnounceResponseDropsBadPeerPort, |this| {
    const Body: &[u8] = sv!("d5:peersld2:ip9:127.0.0.14:porti70000eeee");
    let mut response = tr_announce_response::new();
    tr_announcerParseHttpAnnounceResponse(&mut response, Body, LogName);
    EXPECT_EQ!(0, response.pex.len());
});

// Rust-only regression tests for ANNOUNCER-B1..B5 and UB-announcer-200 (BUG-23); upstream has no such tests.
fn bug23_set_trackers(tor: *mut tr_torrent, list: &str) {
    let c = std::ffi::CString::new(list).unwrap();
    assert!(tr_torrentSetTrackerList(torr_mut(tor), Some(c.as_c_str())));

}

// the one raw access of these tests
pub(crate) fn bug23_ref<'a, T: ?Sized>(p: *mut T) -> &'a mut T {
    // SAFETY: every pointer passed is the live torrent, its announcer or session, exclusively used by the calling test
    unsafe { &mut *p }
}

pub(crate) fn bug23_announcer(tor: *mut tr_torrent) -> &'static mut tr_torrent_announcer {
    let id = bug23_ref(tor).id();
    bug23_ref(rw20_impl(tor)).torrent_announcer(id).expect("the torrent has an announcer")
}

TEST_F!(SessionTest, phase6_announcer_reset_keeps_callback, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    EXPECT_TRUE!(bug23_announcer(tor).callback.is_some());
    bug23_set_trackers(tor, "http://b1.example/announce");
    EXPECT_TRUE!(bug23_announcer(tor).callback.is_some());
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, phase6_announcer_next_manual_announce_is_minimum, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://b3a.example/announce\n\nhttp://b3b.example/announce");
    let tiers = &mut bug23_announcer(tor).tiers;
    ASSERT_EQ!(2, tiers.len());
    tiers[0].isRunning = false;
    tiers[0].manualAnnounceAllowedAt = 1;
    tiers[1].isRunning = false;
    EXPECT_EQ!(None, tr_announcerNextManualAnnounce(torr(tor)));
    tiers[0].isRunning = true;
    tiers[0].manualAnnounceAllowedAt = 5000;
    tiers[1].isRunning = true;
    tiers[1].manualAnnounceAllowedAt = 3000;
    EXPECT_EQ!(Some(3000), tr_announcerNextManualAnnounce(torr(tor)));
    tiers[0].isRunning = false;
    tiers[1].isRunning = false;
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, phase6_announcer_reset_merges_tier_events, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://b4a.example/announce\n\nhttp://b4b.example/announce");
    let tiers = &mut bug23_announcer(tor).tiers;
    ASSERT_EQ!(2, tiers.len());
    tiers[0].announce_events.clear();
    tiers[1].announce_events.clear();
    tiers[0].announce_events.push_back(TR_ANNOUNCE_EVENT_COMPLETED);
    // merge both old tiers into one new tier
    bug23_set_trackers(tor, "http://b4a.example/announce\nhttp://b4b.example/announce");
    let tiers = &bug23_announcer(tor).tiers;
    ASSERT_EQ!(1, tiers.len());
    EXPECT_TRUE!(tiers[0].announce_events.iter().any(|e| *e == TR_ANNOUNCE_EVENT_COMPLETED));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, phase6_announcer_tracker_view_saturates_counts, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://b5.example/announce");
    let t = &mut bug23_announcer(tor).tiers[0].trackers[0];
    t.set_seeder_count(Some(3_000_000_000));
    t.set_leecher_count(Some(3_000_000_000));
    t.set_download_count(Some(3_000_000_000));
    t.set_downloader_count(Some(3_000_000_000));
    let view = rw20_view(tor, 0);
    EXPECT_EQ!(Some(i32::MAX), view.seederCount);
    EXPECT_EQ!(Some(i32::MAX), view.leecherCount);
    EXPECT_EQ!(Some(i32::MAX), view.downloadCount);
    EXPECT_EQ!(Some(i32::MAX), view.downloader_count);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ANNOUNCER-B2 end to end: a huge interval stored by onAnnounceDone must not overflow the time sums
TEST_F!(SessionTest, phase6_announcer_done_huge_interval_clamped, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://b2.example/announce");
    let hash = *bug23_ref(tor).info_hash();
    let mut response = tr_announce_response::new();
    response.info_hash = hash;
    response.did_connect = true;
    response.interval = i64::MAX;
    response.min_interval = i64::MAX;
    // BUG-24 (ANNOUNCER-B9): the session holds the announcer through a tr_announcer_root (see rw20_impl)
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    let tier = &bug23_announcer(tor).tiers[0];
    EXPECT_EQ!(i32::MAX as i64, tier.announceIntervalSec);
    EXPECT_EQ!(i32::MAX as i64, tier.announceMinIntervalSec);
    EXPECT_TRUE!(tier.manualAnnounceAllowedAt > tr_time());
    EXPECT_TRUE!(tier.announceAt > tr_time());
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// UB-announcer-200: a null scrape error message logs an empty message instead of panicking
TEST_F!(SessionTest, phase6_announcer_scrape_error_null_message, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level/queue are process-global
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://ub200.example/announce");
    let session = bug23_ref(tor).session;
    let tier = &mut *bug23_announcer(tor).tiers[0];
    // the message argument is only evaluated when debug logging is on
    let old_level = tr_logGetLevel();
    tr_logSetLevel(TR_LOG_DEBUG);
    crate::announcer::on_scrape_done_helpers::on_scrape_error(session, tier, None);
    tr_logSetLevel(old_level);
    EXPECT_EQ!(1, tier.trackers[0].consecutive_failures);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// ---
// B57 RW-20 golden tests: pin the observable behaviour of the announcer core (events delivered to the torrent callback, scrape fields, tier/tracker rotation, the tracker view that RPC reads) before and after the ownership rewrite. They use no network: responses are fed to onAnnounceDone / onScrapeDone directly.

type Rw20Log = std::rc::Rc<std::cell::RefCell<Vec<(u8, Vec<u8>, Vec<u8>, usize, Option<i64>, Option<i64>, Option<i64>)>>>;

fn rw20_record(tor: *mut tr_torrent) -> Rw20Log {
    let log: Rw20Log = Default::default();
    let sink = log.clone();
    bug23_announcer(tor).callback = Some(Box::new(move |_tor: &mut tr_torrent, ev: &tr_tracker_event| {
        // the text points at the message that is live for the duration of the callback
        // SAFETY: the text points at the live message for the duration of the callback; it is only read, through a shared reference
        let text = unsafe { &*ev.text }.to_vec();
        sink.borrow_mut().push((ev.r#type.0, text, ev.announce_url.sv().to_vec(), ev.pex.len(), ev.seeders, ev.leechers, ev.downloaders));
    }));
    log
}

pub(crate) fn rw20_impl(tor: *mut tr_torrent) -> *mut tr_announcer_impl {
    let root = bug23_ref(bug23_ref(tor).session).announcer_.as_deref_mut().unwrap() as *mut dyn tr_announcer as *mut tr_announcer_root;
    bug23_ref(root).inner_ptr()
}

pub(crate) fn rw20_scrape_done(tor: *mut tr_torrent, response: &tr_scrape_response) {
    // SAFETY: the impl is the live announcer of the session
    unsafe { tr_announcer_impl::onScrapeDone(rw20_impl(tor), response) };
}

fn rw20_view(tor: *mut tr_torrent, nth: usize) -> tr_tracker_view {
    tr_announcerTracker(bug23_ref(tor), nth)
}

fn rw20_announce_done(tor: *mut tr_torrent, event: tr_announce_event, running: bool, response: &tr_announce_response) {
    let tier_id = bug23_announcer(tor).tiers[0].id;
    // SAFETY: the impl is the live announcer of the session
    unsafe { tr_announcer_impl::onAnnounceDone(rw20_impl(tor), tier_id, event, running, response) };
}

fn rw20_response(tor: *mut tr_torrent) -> tr_announce_response {
    let mut response = tr_announce_response::new();
    response.info_hash = *bug23_ref(tor).info_hash();
    response.did_connect = true;
    response
}

fn rw20_cstr(buf: &[u8]) -> Vec<u8> {
    buf.iter().copied().take_while(|b| *b != 0).collect()
}

TEST_F!(SessionTest, rw20_announce_done_event_order, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://rw20a.example/announce");
    let log = rw20_record(tor);
    let mut response = rw20_response(tor);
    response.warning = b"careful".to_vec();
    response.seeders = Some(7);
    response.leechers = Some(5);
    response.interval = 1800;
    response.min_interval = 900;
    response.tracker_id = b"tid".to_vec();
    response.pex.push(tr_pex { socket_address: tr_socket_address::new(), flags: 0 });
    response.pex6.push(tr_pex { socket_address: tr_socket_address::new(), flags: 0 });
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    {
        let l = log.borrow();
        // order: error clear, warning, peers (ipv4), peers (ipv6), counts
        let types: Vec<u8> = l.iter().map(|e| e.0).collect();
        EXPECT_EQ!(vec![tr_tracker_event__Type::ErrorClear.0, tr_tracker_event__Type::Warning.0, tr_tracker_event__Type::Peers.0, tr_tracker_event__Type::Peers.0, tr_tracker_event__Type::Counts.0], types);
        EXPECT_EQ!(b"careful".to_vec(), l[1].1);
        EXPECT_EQ!(b"http://rw20a.example/announce".to_vec(), l[1].2);
        EXPECT_EQ!(1, l[2].3);
        EXPECT_EQ!(1, l[3].3);
        EXPECT_EQ!((Some(7), Some(5), None), (l[4].4, l[4].5, l[4].6));
    }
    let tier = &bug23_announcer(tor).tiers[0];
    EXPECT_EQ!(1800, tier.announceIntervalSec);
    EXPECT_EQ!(900, tier.announceMinIntervalSec);
    EXPECT_EQ!(b"careful".to_vec(), tier.last_announce_str);
    EXPECT_EQ!(2, tier.lastAnnouncePeerCount);
    EXPECT_TRUE!(tier.lastAnnounceSucceeded);
    EXPECT_TRUE!(tier.isRunning);
    EXPECT_EQ!(b"tid".to_vec(), tier.trackers[0].tracker_id);
    EXPECT_EQ!(Some(7), tier.trackers[0].seeder_count());
    // no warning: "Success" and no warning event
    log.borrow_mut().clear();
    let mut response = rw20_response(tor);
    response.seeders = Some(1);
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, false, &response);
    let types: Vec<u8> = log.borrow().iter().map(|e| e.0).collect();
    EXPECT_EQ!(vec![tr_tracker_event__Type::ErrorClear.0, tr_tracker_event__Type::Counts.0], types);
    let tier = &bug23_announcer(tor).tiers[0];
    EXPECT_EQ!(b"Success".to_vec(), tier.last_announce_str);
    EXPECT_FALSE!(tier.isRunning);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, rw20_announce_done_error_events_and_rotation, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    // a single-tracker list publishes the tracker's error text as an Error event
    bug23_set_trackers(tor, "http://rw20b.example/announce");
    let log = rw20_record(tor);
    let mut response = rw20_response(tor);
    response.errmsg = b"nope".to_vec();
    response.interval = 60;
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    EXPECT_EQ!(vec![(tr_tracker_event__Type::Error.0, b"nope".to_vec())], log.borrow().iter().map(|e| (e.0, e.1.clone())).collect::<Vec<_>>());
    {
        let tier = &bug23_announcer(tor).tiers[0];
        EXPECT_EQ!(b"nope".to_vec(), tier.last_announce_str);
        EXPECT_FALSE!(tier.lastAnnounceSucceeded);
        EXPECT_EQ!(1, tier.trackers[0].consecutive_failures);
        EXPECT_EQ!(Some(0), tier.current_tracker_index_);
        // the failed event is re-queued
        EXPECT_FALSE!(tier.announce_events.is_empty());
    }
    // two trackers in one tier: no Error event, current tracker rotates, wrap around at the end
    bug23_set_trackers(tor, "http://rw20c1.example/announce\nhttp://rw20c2.example/announce");
    let log = rw20_record(tor);
    EXPECT_EQ!(Some(0), bug23_announcer(tor).tiers[0].current_tracker_index_);
    let mut response = rw20_response(tor);
    response.did_connect = false;
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    EXPECT_TRUE!(log.borrow().is_empty());
    {
        let tier = &bug23_announcer(tor).tiers[0];
        EXPECT_EQ!(Some(1), tier.current_tracker_index_);
        EXPECT_EQ!(b"Could not connect to tracker".to_vec(), tier.last_announce_str);
        EXPECT_EQ!(1, tier.trackers[0].consecutive_failures);
        EXPECT_EQ!(0, tier.trackers[1].consecutive_failures);
    }
    let mut response = rw20_response(tor);
    response.did_timeout = true;
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    {
        let tier = &bug23_announcer(tor).tiers[0];
        EXPECT_EQ!(Some(0), tier.current_tracker_index_);
        EXPECT_EQ!(b"Tracker did not respond".to_vec(), tier.last_announce_str);
        EXPECT_TRUE!(tier.lastAnnounceTimedOut);
        EXPECT_EQ!(1, tier.trackers[1].consecutive_failures);
    }
    let mut response = rw20_response(tor);
    response.errmsg = b"bad".to_vec();
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    EXPECT_TRUE!(log.borrow().is_empty());
    EXPECT_EQ!(Some(1), bug23_announcer(tor).tiers[0].current_tracker_index_);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, rw20_scrape_done_fields_and_events, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://rw20d.example/announce");
    let log = rw20_record(tor);
    let scrape_url = bug23_announcer(tor).tiers[0].trackers[0].scrape_info.expect("http tracker has a scrape url");
    let mut response = tr_scrape_response::new();
    response.did_connect = true;
    response.row_count = 1;
    response.scrape_url = scrape_url;
    response.min_request_interval = 4000;
    response.rows[0].info_hash = *bug23_ref(tor).info_hash();
    response.rows[0].seeders = Some(11);
    response.rows[0].leechers = Some(12);
    response.rows[0].downloads = Some(13);
    response.rows[0].downloaders = Some(14);
    rw20_scrape_done(tor, &response);
    EXPECT_EQ!(vec![(tr_tracker_event__Type::Counts.0, Some(11), Some(12), Some(14))], log.borrow().iter().map(|e| (e.0, e.4, e.5, e.6)).collect::<Vec<_>>());
    {
        let tier = &bug23_announcer(tor).tiers[0];
        EXPECT_TRUE!(tier.lastScrapeSucceeded);
        EXPECT_FALSE!(tier.isScraping);
        EXPECT_EQ!(4000, tier.scrapeIntervalSec);
        let t = &tier.trackers[0];
        EXPECT_EQ!((Some(11), Some(12), Some(13), Some(14)), (t.seeder_count(), t.leecher_count(), t.download_count(), t.downloader_count()));
    }
    let view = rw20_view(tor, 0);
    EXPECT_EQ!(Some(11), view.seederCount);
    EXPECT_EQ!(Some(12), view.leecherCount);
    EXPECT_EQ!(Some(13), view.downloadCount);
    EXPECT_EQ!(Some(14), view.downloader_count);
    EXPECT_TRUE!(view.hasScraped);
    EXPECT_TRUE!(view.lastScrapeSucceeded);
    // scrape failure: error text kept, no event, tracker rotation on a one-tracker tier stays at 0
    log.borrow_mut().clear();
    let mut response = tr_scrape_response::new();
    response.did_connect = false;
    response.row_count = 1;
    response.scrape_url = scrape_url;
    response.rows[0].info_hash = *bug23_ref(tor).info_hash();
    rw20_scrape_done(tor, &response);
    EXPECT_TRUE!(log.borrow().is_empty());
    let tier = &bug23_announcer(tor).tiers[0];
    EXPECT_FALSE!(tier.lastScrapeSucceeded);
    EXPECT_EQ!(b"Could not connect to tracker".to_vec(), tier.last_scrape_str);
    EXPECT_EQ!(1, tier.trackers[0].consecutive_failures);
    let view = rw20_view(tor, 0);
    EXPECT_EQ!(b"Could not connect to tracker".to_vec(), rw20_cstr(&view.lastScrapeResult));
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

TEST_F!(SessionTest, rw20_tracker_view_fields_for_rpc, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://rw20e1.example:8080/announce\n\nhttp://rw20e2.example/announce");
    EXPECT_EQ!(2, bug23_announcer(tor).tiers.iter().map(|t| t.trackers.len()).sum::<usize>());
    let mut response = rw20_response(tor);
    response.seeders = Some(2);
    response.leechers = Some(3);
    response.interval = 1800;
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    let v0 = rw20_view(tor, 0);
    let v1 = rw20_view(tor, 1);
    EXPECT_EQ!(b"rw20e1.example:8080".to_vec(), rw20_cstr(&v0.host_and_port));
    EXPECT_EQ!(0, v0.tier);
    EXPECT_EQ!(1, v1.tier);
    EXPECT_TRUE!(v0.isBackup == false);
    EXPECT_TRUE!(v0.hasAnnounced);
    EXPECT_TRUE!(v0.lastAnnounceSucceeded);
    EXPECT_EQ!(b"Success".to_vec(), rw20_cstr(&v0.lastAnnounceResult));
    EXPECT_EQ!(Some(2), v0.seederCount);
    EXPECT_EQ!(Some(3), v0.leecherCount);
    EXPECT_FALSE!(v1.hasAnnounced);
    EXPECT_EQ!(None, v1.seederCount);
    // manualAnnounceTime: minimum over running tiers (tier 0 is running after the success above, tier 1 is not)
    let allowed = bug23_announcer(tor).tiers[0].manualAnnounceAllowedAt;
    EXPECT_EQ!(Some(allowed), tr_announcerNextManualAnnounce(torr(tor)));
    EXPECT_TRUE!(allowed > tr_time());
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// RW-20 golden: the stop requests of removed torrents are queued by removeTorrent (only for tiers that are running and have announced
// successfully) and leave through `announce` when the shutdown flushes them, each once, with the STOPPED event. The transport seam
// (`announce_test_sink`) stands in for the HTTP/UDP transports.
TEST_F!(SessionTest, rw20_stop_flush_at_shutdown, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://rw20s1.example/announce\n\nhttp://rw20s2.example/announce");
    // only tier 0 announces successfully while running; tier 1 never announced
    let response = rw20_response(tor);
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    let sink = crate::announcer::announce_test_sink::install();
    let announcer = rw20_impl(tor);
    let session = bug23_ref(tor).session;
    {
        // the session lock keeps the upkeep timer (session thread; it also flushes the stops) out until the torrent has its announcer again
        let _lock = bug23_ref(session).session_lock();
        // SAFETY: the impl is the live announcer of the session; tor is a live torrent of it; the session lock is held, so the session thread does not touch the announcer meanwhile
        unsafe {
            (*announcer).removeTorrent(torr(tor));
            EXPECT_TRUE!(sink.borrow().is_empty()); // queued, not sent, until the flush
            (*announcer).startShutdown();
            EXPECT_EQ!(vec![(b"http://rw20s1.example/announce".to_vec(), TR_ANNOUNCE_EVENT_STOPPED)], *sink.borrow());
            // the queue is empty after the flush: a second flush sends nothing
            (*announcer).startShutdown();
            EXPECT_EQ!(1, sink.borrow().len());
            // give the torrent an announcer again so the session thread can keep running; tr_torrentRemove below takes it out
            (*announcer).addTorrent(torr(tor), None);
        }
    }
    crate::announcer::announce_test_sink::uninstall();
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});

// RW-20 golden: a callback that re-enters the announcer (a manual announce from inside the Warning event) does not change the order
// of the events, and the request it queues is on the tier afterwards.
TEST_F!(SessionTest, rw20_event_order_with_reentrant_callback, |this| {
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::NoFiles);
    ASSERT_TRUE!(!tor.is_null());
    bug23_set_trackers(tor, "http://rw20r.example/announce");
    let log = rw20_record(tor);
    let recorder = bug23_announcer(tor).callback.take().unwrap();
    let mut recorder = recorder;
    bug23_announcer(tor).callback = Some(Box::new(move |t: &mut tr_torrent, ev: &tr_tracker_event| {
        recorder(t, ev);
        if ev.r#type == tr_tracker_event__Type::Warning {
            tr_announcerManualAnnounce(t);
        }
    }));
    let before = bug23_announcer(tor).tiers[0].announce_events.len();
    let mut response = rw20_response(tor);
    response.warning = b"careful".to_vec();
    response.seeders = Some(1);
    response.pex.push(tr_pex { socket_address: tr_socket_address::new(), flags: 0 });
    rw20_announce_done(tor, TR_ANNOUNCE_EVENT_NONE, true, &response);
    let types: Vec<u8> = log.borrow().iter().map(|e| e.0).collect();
    EXPECT_EQ!(vec![tr_tracker_event__Type::ErrorClear.0, tr_tracker_event__Type::Warning.0, tr_tracker_event__Type::Peers.0, tr_tracker_event__Type::Counts.0], types);
    EXPECT_TRUE!(bug23_announcer(tor).tiers[0].announce_events.len() > before);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, false, None, std::ptr::null_mut()) };
});
