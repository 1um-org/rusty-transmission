use crate::*;
use std::ffi::c_char;
//@ upstream: tests/libtransmission/announce-list-test.cc
//| // This file Copyright (C) 2021-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::equal
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdio>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/announce-list.h>
use crate::announce_list::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using AnnounceListTest = ::libtransmission::test::TransmissionTest;
pub type AnnounceListTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(AnnounceListTest, canAdd)
//| {
TEST_F!(AnnounceListTest, canAdd, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 2 };
    let Tier: tr_tracker_tier_t = 2;
//|     auto constexpr Announce = "https://example.org/announce"sv;
    let Announce = sv!("https://example.org/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_EQ(1, announce_list.add(Announce, Tier));
    EXPECT_EQ!(1, announce_list.add__2(Announce, Tier) as i32);
//|     auto const tracker = announce_list.at(0);
    let tracker = announce_list.at(0).clone();
//|     EXPECT_EQ(Announce, tracker.announce.sv());
    EXPECT_EQ!(Announce, tracker.announce.sv());
//|     EXPECT_EQ("https://example.org/scrape"sv, tracker.scrape.sv());
    EXPECT_EQ!(sv!("https://example.org/scrape"), tracker.scrape.sv());
//|     EXPECT_EQ(Tier, tracker.tier);
    EXPECT_EQ!(Tier, tracker.tier);
//|     EXPECT_EQ("example.org", tracker.announce_parsed.host);
    // SAFETY: the parsed host points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*tracker.announce_parsed.host };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ("example.org"sv, tracker.announce_parsed.authority);
    // SAFETY: the parsed authority points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*tracker.announce_parsed.authority };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ(443, tracker.announce_parsed.port);
    EXPECT_EQ!(443, tracker.announce_parsed.port);
//| }
});
//|
//| TEST_F(AnnounceListTest, groupsSiblingsIntoSameTier)
//| {
TEST_F!(AnnounceListTest, groupsSiblingsIntoSameTier, |this| {
//|     auto constexpr Tier1 = tr_tracker_tier_t{ 1 };
    let Tier1: tr_tracker_tier_t = 1;
//|     auto constexpr Tier2 = tr_tracker_tier_t{ 2 };
    let Tier2: tr_tracker_tier_t = 2;
//|     auto constexpr Tier3 = tr_tracker_tier_t{ 3 };
    let Tier3: tr_tracker_tier_t = 3;
//|     auto constexpr Announce1 = "https://example.org/announce"sv;
    let Announce1 = sv!("https://example.org/announce");
//|     auto constexpr Announce2 = "http://example.org/announce"sv;
    let Announce2 = sv!("http://example.org/announce");
//|     auto constexpr Announce3 = "udp://example.org:999/announce"sv;
    let Announce3 = sv!("udp://example.org:999/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce1, Tier1));
    EXPECT_TRUE!(announce_list.add__2(Announce1, Tier1));
//|     EXPECT_TRUE(announce_list.add(Announce2, Tier2));
    EXPECT_TRUE!(announce_list.add__2(Announce2, Tier2));
//|     EXPECT_TRUE(announce_list.add(Announce3, Tier3));
    EXPECT_TRUE!(announce_list.add__2(Announce3, Tier3));
//|
//|     EXPECT_EQ(3U, std::size(announce_list));
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ(Tier1, announce_list.at(0).tier);
    EXPECT_EQ!(Tier1, announce_list.at(0).tier);
//|     EXPECT_EQ(Tier1, announce_list.at(1).tier);
    EXPECT_EQ!(Tier1, announce_list.at(1).tier);
//|     EXPECT_EQ(Tier1, announce_list.at(2).tier);
    EXPECT_EQ!(Tier1, announce_list.at(2).tier);
//|     EXPECT_EQ(Announce1, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce1, announce_list.at(0).announce.sv());
//|     EXPECT_EQ(Announce2, announce_list.at(1).announce.sv());
    EXPECT_EQ!(Announce2, announce_list.at(1).announce.sv());
//|     EXPECT_EQ(Announce3, announce_list.at(2).announce.sv());
    EXPECT_EQ!(Announce3, announce_list.at(2).announce.sv());
//|     EXPECT_EQ("example.org"sv, announce_list.at(0).announce_parsed.host);
    // SAFETY: the parsed host points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*announce_list.at(0).announce_parsed.host };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ("example.org"sv, announce_list.at(1).announce_parsed.host);
    // SAFETY: the parsed host points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*announce_list.at(1).announce_parsed.host };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ("example.org"sv, announce_list.at(2).announce_parsed.host);
    // SAFETY: the parsed host points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*announce_list.at(2).announce_parsed.host };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ(443, announce_list.at(0).announce_parsed.port);
    EXPECT_EQ!(443, announce_list.at(0).announce_parsed.port);
//|     EXPECT_EQ(80, announce_list.at(1).announce_parsed.port);
    EXPECT_EQ!(80, announce_list.at(1).announce_parsed.port);
//|     EXPECT_EQ(999, announce_list.at(2).announce_parsed.port);
    EXPECT_EQ!(999, announce_list.at(2).announce_parsed.port);
//|     EXPECT_EQ("example.org"sv, announce_list.at(0).announce_parsed.authority);
    // SAFETY: the parsed authority points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*announce_list.at(0).announce_parsed.authority };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ("example.org"sv, announce_list.at(1).announce_parsed.authority);
    // SAFETY: the parsed authority points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*announce_list.at(1).announce_parsed.authority };
    EXPECT_EQ!(sv!("example.org"), uv);
//|     EXPECT_EQ("example.org:999"sv, announce_list.at(2).announce_parsed.authority);
    // SAFETY: the parsed authority points into the announce URL owned by the tracker, which is alive for this assertion.
    let uv = unsafe { &*announce_list.at(2).announce_parsed.authority };
    EXPECT_EQ!(sv!("example.org:999"), uv);
//| }
});
//|
//| TEST_F(AnnounceListTest, canAddWithoutScrape)
//| {
TEST_F!(AnnounceListTest, canAddWithoutScrape, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 2 };
    let Tier: tr_tracker_tier_t = 2;
//|     auto constexpr Announce = "https://example.org/foo"sv;
    let Announce = sv!("https://example.org/foo");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce, Tier));
//|     auto const tracker = announce_list.at(0);
    let tracker = announce_list.at(0).clone();
//|     EXPECT_EQ(Announce, tracker.announce.sv());
    EXPECT_EQ!(Announce, tracker.announce.sv());
//|     EXPECT_TRUE(std::empty(tracker.scrape));
    EXPECT_TRUE!(tracker.scrape.empty());
//|     EXPECT_EQ(Tier, tracker.tier);
    EXPECT_EQ!(Tier, tracker.tier);
//| }
});
//|
//| TEST_F(AnnounceListTest, canAddUdp)
//| {
TEST_F!(AnnounceListTest, canAddUdp, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 2 };
    let Tier: tr_tracker_tier_t = 2;
//|     auto constexpr Announce = "udp://example.org/"sv;
    let Announce = sv!("udp://example.org/");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce, Tier));
//|     auto const tracker = announce_list.at(0);
    let tracker = announce_list.at(0).clone();
//|     EXPECT_EQ(Announce, tracker.announce.sv());
    EXPECT_EQ!(Announce, tracker.announce.sv());
//|     EXPECT_EQ("udp://example.org/"sv, tracker.scrape.sv());
    EXPECT_EQ!(sv!("udp://example.org/"), tracker.scrape.sv());
//|     EXPECT_EQ(Tier, tracker.tier);
    EXPECT_EQ!(Tier, tracker.tier);
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotAddDuplicateAnnounce)
//| {
TEST_F!(AnnounceListTest, canNotAddDuplicateAnnounce, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 2 };
    let Tier: tr_tracker_tier_t = 2;
//|     auto constexpr Announce = "https://example.org/announce"sv;
    let Announce = sv!("https://example.org/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce, Tier));
//|     EXPECT_EQ(1U, announce_list.size());
    EXPECT_EQ!(1, announce_list.size());
//|     EXPECT_FALSE(announce_list.add(Announce, Tier));
    EXPECT_FALSE!(announce_list.add__2(Announce, Tier));
//|     EXPECT_EQ(1U, announce_list.size());
    EXPECT_EQ!(1, announce_list.size());
//|
//|     auto constexpr Announce2 = "https://example.org:443/announce"sv;
    let Announce2 = sv!("https://example.org:443/announce");
//|     EXPECT_FALSE(announce_list.add(Announce2, Tier));
    EXPECT_FALSE!(announce_list.add__2(Announce2, Tier));
//|     EXPECT_EQ(1U, announce_list.size());
    EXPECT_EQ!(1, announce_list.size());
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotAddInvalidUrl)
//| {
TEST_F!(AnnounceListTest, canNotAddInvalidUrl, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 2 };
    let Tier: tr_tracker_tier_t = 2;
//|     auto constexpr Announce = "telnet://example.org/announce"sv;
    let Announce = sv!("telnet://example.org/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_FALSE(announce_list.add(Announce, Tier));
    EXPECT_FALSE!(announce_list.add__2(Announce, Tier));
//|     EXPECT_EQ(0U, announce_list.size());
    EXPECT_EQ!(0, announce_list.size());
//| }
});
//|
//| TEST_F(AnnounceListTest, canSet)
//| {
TEST_F!(AnnounceListTest, canSet, |this| {
//|     auto constexpr Urls = std::array<char const*, 3>{
//|         "https://www.example.com/a/announce",
//|         "https://www.example.com/b/announce",
//|         "https://www.example.com/c/announce",
//|     };
    let Urls: [&std::ffi::CStr; 3] = [
        c"https://www.example.com/a/announce",
        c"https://www.example.com/b/announce",
        c"https://www.example.com/c/announce",
    ];
//|     auto constexpr Tiers = std::array<tr_tracker_tier_t, 3>{ 1, 2, 3 };
    let Tiers: [tr_tracker_tier_t; 3] = [1, 2, 3];
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_EQ(3U, announce_list.set(std::data(Urls), std::data(Tiers), 3));
    EXPECT_EQ!(3, announce_list.set(&Urls, &Tiers));
//|     EXPECT_EQ(3U, announce_list.size());
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ(Tiers[0], announce_list.at(0).tier);
    EXPECT_EQ!(Tiers[0], announce_list.at(0).tier);
//|     EXPECT_EQ(Tiers[1], announce_list.at(1).tier);
    EXPECT_EQ!(Tiers[1], announce_list.at(1).tier);
//|     EXPECT_EQ(Tiers[2], announce_list.at(2).tier);
    EXPECT_EQ!(Tiers[2], announce_list.at(2).tier);
//|     EXPECT_EQ(Urls[0], announce_list.at(0).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[0].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(0).announce.sv());
//|     EXPECT_EQ(Urls[1], announce_list.at(1).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[1].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(1).announce.sv());
//|     EXPECT_EQ(Urls[2], announce_list.at(2).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[2].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(2).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canSetUnsortedWithBackupsInTiers)
//| {
TEST_F!(AnnounceListTest, canSetUnsortedWithBackupsInTiers, |this| {
//|     auto constexpr Urls = std::array<char const*, 6>{
//|         "https://www.backup-a.com/announce",  "https://www.backup-b.com/announce",  "https://www.backup-c.com/announce",
//|         "https://www.primary-a.com/announce", "https://www.primary-b.com/announce", "https://www.primary-c.com/announce",
//|     };
    let Urls: [&std::ffi::CStr; 6] = [
        c"https://www.backup-a.com/announce",
        c"https://www.backup-b.com/announce",
        c"https://www.backup-c.com/announce",
        c"https://www.primary-a.com/announce",
        c"https://www.primary-b.com/announce",
        c"https://www.primary-c.com/announce",
    ];
//|     auto constexpr Tiers = std::array<tr_tracker_tier_t, 6>{ 0, 1, 2, 0, 1, 2 };
    let Tiers: [tr_tracker_tier_t; 6] = [0, 1, 2, 0, 1, 2];
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_EQ(6U, announce_list.set(std::data(Urls), std::data(Tiers), 6));
    EXPECT_EQ!(6, announce_list.set(&Urls, &Tiers));
//|     EXPECT_EQ(6U, announce_list.size());
    EXPECT_EQ!(6, announce_list.size());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ(0U, announce_list.at(1).tier);
    EXPECT_EQ!(0, announce_list.at(1).tier);
//|     EXPECT_EQ(1U, announce_list.at(2).tier);
    EXPECT_EQ!(1, announce_list.at(2).tier);
//|     EXPECT_EQ(1U, announce_list.at(3).tier);
    EXPECT_EQ!(1, announce_list.at(3).tier);
//|     EXPECT_EQ(2U, announce_list.at(4).tier);
    EXPECT_EQ!(2, announce_list.at(4).tier);
//|     EXPECT_EQ(2U, announce_list.at(5).tier);
    EXPECT_EQ!(2, announce_list.at(5).tier);
//|     EXPECT_EQ(Urls[0], announce_list.at(0).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[0].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(0).announce.sv());
//|     EXPECT_EQ(Urls[3], announce_list.at(1).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[3].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(1).announce.sv());
//|     EXPECT_EQ(Urls[1], announce_list.at(2).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[1].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(2).announce.sv());
//|     EXPECT_EQ(Urls[4], announce_list.at(3).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[4].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(3).announce.sv());
//|     EXPECT_EQ(Urls[2], announce_list.at(4).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[2].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(4).announce.sv());
//|     EXPECT_EQ(Urls[5], announce_list.at(5).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[5].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(5).announce.sv());
//|
//|     // confirm that each has a unique id
//|     auto ids = std::set<tr_tracker_id_t>{};
    let mut ids: std::collections::BTreeSet<tr_tracker_id_t> = std::collections::BTreeSet::new();
//|     for (auto const& tracker : announce_list)
//|     {
    for tracker in announce_list.iter() {
//|         ids.insert(tracker.id);
        ids.insert(tracker.id);
//|     }
    }
//|     EXPECT_EQ(std::size(announce_list), std::size(ids));
    EXPECT_EQ!(announce_list.size(), ids.len());
//| }
});
//|
//| TEST_F(AnnounceListTest, canSetExceptDuplicate)
//| {
TEST_F!(AnnounceListTest, canSetExceptDuplicate, |this| {
//|     auto constexpr Urls = std::array<char const*, 3>{
//|         "https://www.example.com/a/announce",
//|         "https://www.example.com/b/announce",
//|         "https://www.example.com/b/announce",
//|     };
    let Urls: [&std::ffi::CStr; 3] = [
        c"https://www.example.com/a/announce",
        c"https://www.example.com/b/announce",
        c"https://www.example.com/b/announce",
    ];
//|     auto constexpr Tiers = std::array<tr_tracker_tier_t, 3>{ 3, 2, 1 };
    let Tiers: [tr_tracker_tier_t; 3] = [3, 2, 1];
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_EQ(2U, announce_list.set(std::data(Urls), std::data(Tiers), 3));
    EXPECT_EQ!(2, announce_list.set(&Urls, &Tiers));
//|     EXPECT_EQ(2U, announce_list.size());
    EXPECT_EQ!(2, announce_list.size());
//|     EXPECT_EQ(Tiers[0], announce_list.at(1).tier);
    EXPECT_EQ!(Tiers[0], announce_list.at(1).tier);
//|     EXPECT_EQ(Tiers[1], announce_list.at(0).tier);
    EXPECT_EQ!(Tiers[1], announce_list.at(0).tier);
//|     EXPECT_EQ(Urls[0], announce_list.at(1).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[0].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(1).announce.sv());
//|     EXPECT_EQ(Urls[1], announce_list.at(0).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[1].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canSetExceptInvalid)
//| {
TEST_F!(AnnounceListTest, canSetExceptInvalid, |this| {
//|     auto constexpr Urls = std::array<char const*, 3>{
//|         "https://www.example.com/a/announce",
//|         "telnet://www.example.com/b/announce",
//|         "https://www.example.com/c/announce",
//|     };
    let Urls: [&std::ffi::CStr; 3] = [
        c"https://www.example.com/a/announce",
        c"telnet://www.example.com/b/announce",
        c"https://www.example.com/c/announce",
    ];
//|     auto constexpr Tiers = std::array<tr_tracker_tier_t, 3>{ 1, 2, 3 };
    let Tiers: [tr_tracker_tier_t; 3] = [1, 2, 3];
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_EQ(2U, announce_list.set(std::data(Urls), std::data(Tiers), 3));
    EXPECT_EQ!(2, announce_list.set(&Urls, &Tiers));
//|     EXPECT_EQ(2U, announce_list.size());
    EXPECT_EQ!(2, announce_list.size());
//|     EXPECT_EQ(Tiers[0], announce_list.at(0).tier);
    EXPECT_EQ!(Tiers[0], announce_list.at(0).tier);
//|     EXPECT_EQ(Tiers[2], announce_list.at(1).tier);
    EXPECT_EQ!(Tiers[2], announce_list.at(1).tier);
//|     EXPECT_EQ(Urls[0], announce_list.at(0).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[0].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(0).announce.sv());
//|     EXPECT_EQ(Urls[2], announce_list.at(1).announce.sv());
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[2].as_ptr()) };
    EXPECT_EQ!(uv, announce_list.at(1).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canRemoveById)
//| {
TEST_F!(AnnounceListTest, canRemoveById, |this| {
//|     auto constexpr Announce = "https://www.example.com/announce"sv;
    let Announce = sv!("https://www.example.com/announce");
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.add(Announce, Tier);
    announce_list.add__2(Announce, Tier);
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//|     auto const id = announce_list.at(0).id;
    let id = announce_list.at(0).id;
//|
//|     EXPECT_TRUE(announce_list.remove(id));
    EXPECT_TRUE!(announce_list.remove__2(id));
//|     EXPECT_EQ(0U, std::size(announce_list));
    EXPECT_EQ!(0, announce_list.size());
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotRemoveByInvalidId)
//| {
TEST_F!(AnnounceListTest, canNotRemoveByInvalidId, |this| {
//|     auto constexpr Announce = "https://www.example.com/announce"sv;
    let Announce = sv!("https://www.example.com/announce");
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.add(Announce, Tier);
    announce_list.add__2(Announce, Tier);
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//|     auto const id = announce_list.at(0).id;
    let id = announce_list.at(0).id;
//|
//|     EXPECT_FALSE(announce_list.remove(id + 1));
    EXPECT_FALSE!(announce_list.remove__2(id.wrapping_add(1)));
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//|     EXPECT_EQ(Announce, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canRemoveByAnnounce)
//| {
TEST_F!(AnnounceListTest, canRemoveByAnnounce, |this| {
//|     auto constexpr Announce = "https://www.example.com/announce"sv;
    let Announce = sv!("https://www.example.com/announce");
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.add(Announce, Tier);
    announce_list.add__2(Announce, Tier);
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//|
//|     EXPECT_TRUE(announce_list.remove(Announce));
    EXPECT_TRUE!(announce_list.remove(Announce));
//|     EXPECT_EQ(0U, std::size(announce_list));
    EXPECT_EQ!(0, announce_list.size());
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotRemoveByInvalidAnnounce)
//| {
TEST_F!(AnnounceListTest, canNotRemoveByInvalidAnnounce, |this| {
//|     auto constexpr Announce = "https://www.example.com/announce"sv;
    let Announce = sv!("https://www.example.com/announce");
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.add(Announce, Tier);
    announce_list.add__2(Announce, Tier);
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//|
//|     EXPECT_FALSE(announce_list.remove("https://www.not-example.com/announce"sv));
    EXPECT_FALSE!(announce_list.remove(sv!("https://www.not-example.com/announce")));
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//| }
});
//|
//| TEST_F(AnnounceListTest, canReplace)
//| {
TEST_F!(AnnounceListTest, canReplace, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|     auto constexpr Announce1 = "https://www.example.com/1/announce"sv;
    let Announce1 = sv!("https://www.example.com/1/announce");
//|     auto constexpr Announce2 = "https://www.example.com/2/announce"sv;
    let Announce2 = sv!("https://www.example.com/2/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce1, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce1, Tier));
//|     EXPECT_TRUE(announce_list.replace(announce_list.at(0).id, Announce2));
    EXPECT_TRUE!(announce_list.replace(announce_list.at(0).id, Announce2));
//|     EXPECT_EQ(Announce2, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce2, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canReplaceWithDiffQuery)
//| {
TEST_F!(AnnounceListTest, canReplaceWithDiffQuery, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|     auto constexpr Announce1 = "https://www.example.com/1/announce"sv;
    let Announce1 = sv!("https://www.example.com/1/announce");
//|     auto constexpr Announce2 = "https://www.example.com/2/announce?pass=1999"sv;
    let Announce2 = sv!("https://www.example.com/2/announce?pass=1999");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce1, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce1, Tier));
//|     EXPECT_TRUE(announce_list.replace(announce_list.at(0).id, Announce2));
    EXPECT_TRUE!(announce_list.replace(announce_list.at(0).id, Announce2));
//|     EXPECT_EQ(Announce2, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce2, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotReplaceInvalidId)
//| {
TEST_F!(AnnounceListTest, canNotReplaceInvalidId, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|     auto constexpr Announce1 = "https://www.example.com/1/announce"sv;
    let Announce1 = sv!("https://www.example.com/1/announce");
//|     auto constexpr Announce2 = "https://www.example.com/2/announce"sv;
    let Announce2 = sv!("https://www.example.com/2/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce1, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce1, Tier));
//|     EXPECT_FALSE(announce_list.replace(announce_list.at(0).id + 1, Announce2));
    EXPECT_FALSE!(announce_list.replace(announce_list.at(0).id.wrapping_add(1), Announce2));
//|     EXPECT_EQ(Announce1, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce1, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotReplaceWithInvalidAnnounce)
//| {
TEST_F!(AnnounceListTest, canNotReplaceWithInvalidAnnounce, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|     auto constexpr Announce1 = "https://www.example.com/1/announce"sv;
    let Announce1 = sv!("https://www.example.com/1/announce");
//|     auto constexpr Announce2 = "telnet://www.example.com/2/announce"sv;
    let Announce2 = sv!("telnet://www.example.com/2/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce1, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce1, Tier));
//|     EXPECT_FALSE(announce_list.replace(announce_list.at(0).id, Announce2));
    EXPECT_FALSE!(announce_list.replace(announce_list.at(0).id, Announce2));
//|     EXPECT_EQ(Announce1, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce1, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, canNotReplaceWithDuplicate)
//| {
TEST_F!(AnnounceListTest, canNotReplaceWithDuplicate, |this| {
//|     auto constexpr Tier = tr_tracker_tier_t{ 1 };
    let Tier: tr_tracker_tier_t = 1;
//|     auto constexpr Announce = "https://www.example.com/announce"sv;
    let Announce = sv!("https://www.example.com/announce");
//|
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Announce, Tier));
    EXPECT_TRUE!(announce_list.add__2(Announce, Tier));
//|     EXPECT_FALSE(announce_list.replace(announce_list.at(0).id, Announce));
    EXPECT_FALSE!(announce_list.replace(announce_list.at(0).id, Announce));
//|     EXPECT_EQ(Announce, announce_list.at(0).announce.sv());
    EXPECT_EQ!(Announce, announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, announceToScrape)
//| {
TEST_F!(AnnounceListTest, announceToScrape, |this| {
//|     struct ScrapeTest
//|     {
//|         std::string_view announce;
// [no-equivalent: field; see struct ScrapeTest below]
//|         std::string_view expected_scrape;
// [no-equivalent: field; see struct ScrapeTest below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ScrapeTest {
    pub announce: &'static [u8],
    pub expected_scrape: &'static [u8],
}
//|
//|     auto constexpr Tests = std::array<ScrapeTest, 3>{ {
//|         { "https://www.example.com/announce"sv, "https://www.example.com/scrape"sv },
//|         { "https://www.example.com/foo"sv, ""sv },
//|         { "udp://www.example.com:999/"sv, "udp://www.example.com:999/"sv },
//|     } };
    let Tests: [ScrapeTest; 3] = [
        ScrapeTest { announce: sv!("https://www.example.com/announce"), expected_scrape: sv!("https://www.example.com/scrape") },
        ScrapeTest { announce: sv!("https://www.example.com/foo"), expected_scrape: sv!("") },
        ScrapeTest { announce: sv!("udp://www.example.com:999/"), expected_scrape: sv!("udp://www.example.com:999/") },
    ];
//|
//|     for (auto const& test : Tests)
//|     {
    for test in Tests.iter() {
//|         auto const scrape = tr_announce_list::announce_to_scrape(test.announce);
        let scrape = tr_announce_list::announce_to_scrape(test.announce);
//|         EXPECT_EQ(test.expected_scrape, scrape.value_or(""));
        EXPECT_EQ!(test.expected_scrape, scrape.unwrap_or(b"".to_vec()));
//|     }
    }
//| }
});
//|
//| TEST_F(AnnounceListTest, save)
//| {
TEST_F!(AnnounceListTest, save, |this| {
//|     auto constexpr Urls = std::array<char const*, 3>{
//|         "https://www.example.com/a/announce",
//|         "https://www.example.com/b/announce",
//|         "https://www.example.com/c/announce",
//|     };
    let Urls: [&std::ffi::CStr; 3] = [
        c"https://www.example.com/a/announce",
        c"https://www.example.com/b/announce",
        c"https://www.example.com/c/announce",
    ];
//|     auto constexpr Tiers = std::array<tr_tracker_tier_t, 3>{ 0, 1, 2 };
    let Tiers: [tr_tracker_tier_t; 3] = [0, 1, 2];
//|
//|     // first, set up a scratch torrent
//|     auto constexpr* const OriginalFile = LIBTRANSMISSION_TEST_ASSETS_DIR "/Android-x86 8.1 r6 iso.torrent";
    let OriginalFile = format!("{}/Android-x86 8.1 r6 iso.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR);
//|     auto original_content = std::vector<char>{};
    let mut original_content: Vec<u8> = Vec::new();
//|     auto const sandbox = libtransmission::test::Sandbox::createSandbox(::testing::TempDir(), "transmission-test-XXXXXX");
    let sandbox = Sandbox::createSandbox(&shim::gtest::TempDir(), &b"transmission-test-XXXXXX".to_vec());
//|     auto const test_file = tr_pathbuf{ sandbox, "transmission-announce-list-test.torrent"sv };
    let test_file = tr_pathbuf::new__2((&sandbox, &sv!("transmission-announce-list-test.torrent")));
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_file_read(OriginalFile, original_content, &error));
    EXPECT_TRUE!(tr_file_read(OriginalFile.as_bytes(), &mut original_content, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_TRUE(tr_file_save(test_file.sv(), original_content, &error));
    EXPECT_TRUE!(tr_file_save__2(test_file.sv(), &original_content, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // make an announce_list for it
//|     auto announce_list = tr_announce_list();
    let mut announce_list = tr_announce_list::new();
//|     EXPECT_TRUE(announce_list.add(Urls[0], Tiers[0]));
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[0].as_ptr()) };
    EXPECT_TRUE!(announce_list.add__2(uv, Tiers[0]));
//|     EXPECT_TRUE(announce_list.add(Urls[1], Tiers[1]));
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[1].as_ptr()) };
    EXPECT_TRUE!(announce_list.add__2(uv, Tiers[1]));
//|     EXPECT_TRUE(announce_list.add(Urls[2], Tiers[2]));
    // SAFETY: Urls entries are NUL-terminated string literals
    let uv = unsafe { cstr_to_sv(Urls[2].as_ptr()) };
    EXPECT_TRUE!(announce_list.add__2(uv, Tiers[2]));
//|
//|     // try saving to a nonexistent torrent file
//|     EXPECT_FALSE(announce_list.save("/this/path/does/not/exist", &error));
    EXPECT_FALSE!(announce_list.save(b"/this/path/does/not/exist", Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_NE(0, error.code());
    EXPECT_NE!(0, error.code());
//|     error = {};
    error = tr_error::new();
//|
//|     // now save to a real torrent file
//|     EXPECT_TRUE(announce_list.save(std::string{ test_file.sv() }, &error));
    EXPECT_TRUE!(announce_list.save(&test_file.sv().to_vec(), Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // load the original
//|     auto original_tm = tr_torrent_metainfo{};
    let mut original_tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(original_tm.parse_benc({ std::data(original_content), std::size(original_content) }));
    // SAFETY: ptr and len describe original_content, which is alive and not resized here
    let uv = unsafe { slice_from_raw_parts(original_content.as_ptr(), original_content.len()) };
    EXPECT_TRUE!(original_tm.parse_benc(uv, None));
//|
//|     // load the scratch that we saved to
//|     auto modified_tm = tr_torrent_metainfo{};
    let mut modified_tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(modified_tm.parse_torrent_file(test_file.sv()));
    EXPECT_TRUE!(modified_tm.parse_torrent_file(test_file.sv(), None, None));
//|
//|     // test that non-announce parts of the metainfo are the same
//|     EXPECT_EQ(original_tm.name(), modified_tm.name());
    EXPECT_EQ!(original_tm.base.name(), modified_tm.base.name());
//|     EXPECT_EQ(original_tm.file_count(), modified_tm.file_count());
    EXPECT_EQ!(original_tm.file_count(), modified_tm.file_count());
//|     EXPECT_EQ(original_tm.date_created(), modified_tm.date_created());
    EXPECT_EQ!(original_tm.date_created(), modified_tm.date_created());
//|     EXPECT_EQ(original_tm.piece_count(), modified_tm.piece_count());
    EXPECT_EQ!(original_tm.piece_count(), modified_tm.piece_count());
//|
//|     // test that the saved version has the updated announce list
//|     EXPECT_TRUE(
//|         std::equal(
//|             std::begin(announce_list),
//|             std::end(announce_list),
//|             std::begin(modified_tm.announce_list()),
//|             std::end(modified_tm.announce_list())));
    EXPECT_TRUE!(announce_list.iter().eq(modified_tm.base.announce_list().iter()));
//|
//|     // cleanup
//|     (void)std::remove(test_file.c_str());
    // SAFETY: test_file.c_str() is a NUL-terminated copy of the scratch path
    let _ = unsafe { libc::remove(test_file.c_str() as *const c_char) };
//| }
});
//|
//| TEST_F(AnnounceListTest, SingleAnnounce)
//| {
TEST_F!(AnnounceListTest, SingleAnnounce, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text = "https://www.example.com/a/announce";
    let Text = b"https://www.example.com/a/announce";
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(1U, std::size(announce_list));
    EXPECT_EQ!(1, announce_list.size());
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseThreeTier)
//| {
TEST_F!(AnnounceListTest, parseThreeTier, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce\n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce"sv;
    let Text = sv!("https://www.example.com/a/announce\n\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce");
//|
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(3U, std::size(announce_list));
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ("https://www.example.com/b/announce", announce_list.at(1).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/b/announce", announce_list.at(1).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(1).tier);
    EXPECT_EQ!(1, announce_list.at(1).tier);
//|     EXPECT_EQ("https://www.example.com/c/announce", announce_list.at(2).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/c/announce", announce_list.at(2).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(2).tier);
    EXPECT_EQ!(2, announce_list.at(2).tier);
//|     EXPECT_EQ(fmt::format("{:s}\n", Text), announce_list.to_string());
    // [deviation: announce_list_test.001]
    EXPECT_EQ!(bformat!("{}\n", B(&Text)), announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseThreeTierWithTrailingLf)
//| {
TEST_F!(AnnounceListTest, parseThreeTierWithTrailingLf, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce\n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"sv;
    let Text = sv!("https://www.example.com/a/announce\n\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce\n");
//|
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(3U, std::size(announce_list));
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ("https://www.example.com/b/announce", announce_list.at(1).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/b/announce", announce_list.at(1).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(1).tier);
    EXPECT_EQ!(1, announce_list.at(1).tier);
//|     EXPECT_EQ("https://www.example.com/c/announce", announce_list.at(2).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/c/announce", announce_list.at(2).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(2).tier);
    EXPECT_EQ!(2, announce_list.at(2).tier);
//|     EXPECT_EQ(Text, announce_list.to_string());
    EXPECT_EQ!(Text, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseThreeTierWithExcessLf)
//| {
TEST_F!(AnnounceListTest, parseThreeTierWithExcessLf, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"sv;
    let Text = sv!("https://www.example.com/a/announce\n\n\n\nhttps://www.example.com/b/announce\n\n\n\n\n\n\n\n\nhttps://www.example.com/c/announce\n");
//|
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(3U, std::size(announce_list));
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ("https://www.example.com/b/announce", announce_list.at(1).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/b/announce", announce_list.at(1).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(1).tier);
    EXPECT_EQ!(1, announce_list.at(1).tier);
//|     EXPECT_EQ("https://www.example.com/c/announce", announce_list.at(2).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/c/announce", announce_list.at(2).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(2).tier);
    EXPECT_EQ!(2, announce_list.at(2).tier);
//|
//|     auto constexpr ExpectedText =
//|         "https://www.example.com/a/announce\n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"sv;
    let ExpectedText = sv!("https://www.example.com/a/announce\n\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce\n");
//|     EXPECT_EQ(ExpectedText, announce_list.to_string());
    EXPECT_EQ!(ExpectedText, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseThreeTierWithWhitespace)
//| {
TEST_F!(AnnounceListTest, parseThreeTierWithWhitespace, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce  \n"
//|         "\n"
//|         "  \n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "\n"
//|         "\n"
//|         "  https://www.example.com/c/announce\n"sv;
    let Text = sv!("https://www.example.com/a/announce  \n\n  \n\nhttps://www.example.com/b/announce\n\n\n\n  https://www.example.com/c/announce\n");
//|
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(3U, std::size(announce_list));
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ("https://www.example.com/b/announce", announce_list.at(1).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/b/announce", announce_list.at(1).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(1).tier);
    EXPECT_EQ!(1, announce_list.at(1).tier);
//|     EXPECT_EQ("https://www.example.com/c/announce", announce_list.at(2).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/c/announce", announce_list.at(2).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(2).tier);
    EXPECT_EQ!(2, announce_list.at(2).tier);
//|
//|     auto constexpr ExpectedText =
//|         "https://www.example.com/a/announce\n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"sv;
    let ExpectedText = sv!("https://www.example.com/a/announce\n\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce\n");
//|     EXPECT_EQ(ExpectedText, announce_list.to_string());
    EXPECT_EQ!(ExpectedText, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseThreeTierCrLf)
//| {
TEST_F!(AnnounceListTest, parseThreeTierCrLf, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce\r\n"
//|         "\r\n"
//|         "https://www.example.com/b/announce\r\n"
//|         "\r\n"
//|         "https://www.example.com/c/announce\r\n"sv;
    let Text = sv!("https://www.example.com/a/announce\r\n\r\nhttps://www.example.com/b/announce\r\n\r\nhttps://www.example.com/c/announce\r\n");
//|
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(3U, std::size(announce_list));
    EXPECT_EQ!(3, announce_list.size());
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ("https://www.example.com/b/announce", announce_list.at(1).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/b/announce", announce_list.at(1).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(1).tier);
    EXPECT_EQ!(1, announce_list.at(1).tier);
//|     EXPECT_EQ("https://www.example.com/c/announce", announce_list.at(2).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/c/announce", announce_list.at(2).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(2).tier);
    EXPECT_EQ!(2, announce_list.at(2).tier);
//|
//|     auto constexpr ExpectedText =
//|         "https://www.example.com/a/announce\n"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"sv;
    let ExpectedText = sv!("https://www.example.com/a/announce\n\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce\n");
//|     EXPECT_EQ(ExpectedText, announce_list.to_string());
    EXPECT_EQ!(ExpectedText, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseMultiTrackerInTier)
//| {
TEST_F!(AnnounceListTest, parseMultiTrackerInTier, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"
//|         "https://www.example.com/d/announce\n"
//|         "https://www.example.com/e/announce\n"
//|         "https://www.example.com/f/announce\n"
//|         "\n"
//|         "https://www.example.com/g/announce\n"
//|         "https://www.example.com/h/announce\n"
//|         "https://www.example.com/i/announce\n"sv;
    let Text = sv!("https://www.example.com/a/announce\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce\nhttps://www.example.com/d/announce\nhttps://www.example.com/e/announce\nhttps://www.example.com/f/announce\n\nhttps://www.example.com/g/announce\nhttps://www.example.com/h/announce\nhttps://www.example.com/i/announce\n");
//|
//|     EXPECT_TRUE(announce_list.parse(Text));
    EXPECT_TRUE!(announce_list.parse(Text));
//|     EXPECT_EQ(9U, std::size(announce_list));
    EXPECT_EQ!(9, announce_list.size());
//|
//|     EXPECT_EQ("https://www.example.com/a/announce", announce_list.at(0).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/a/announce", announce_list.at(0).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(0).tier);
    EXPECT_EQ!(0, announce_list.at(0).tier);
//|     EXPECT_EQ("https://www.example.com/b/announce", announce_list.at(1).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/b/announce", announce_list.at(1).announce.sv());
//|     EXPECT_EQ(0U, announce_list.at(1).tier);
    EXPECT_EQ!(0, announce_list.at(1).tier);
//|
//|     EXPECT_EQ("https://www.example.com/c/announce", announce_list.at(2).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/c/announce", announce_list.at(2).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(2).tier);
    EXPECT_EQ!(1, announce_list.at(2).tier);
//|     EXPECT_EQ("https://www.example.com/d/announce", announce_list.at(3).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/d/announce", announce_list.at(3).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(3).tier);
    EXPECT_EQ!(1, announce_list.at(3).tier);
//|     EXPECT_EQ("https://www.example.com/e/announce", announce_list.at(4).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/e/announce", announce_list.at(4).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(4).tier);
    EXPECT_EQ!(1, announce_list.at(4).tier);
//|     EXPECT_EQ("https://www.example.com/f/announce", announce_list.at(5).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/f/announce", announce_list.at(5).announce.sv());
//|     EXPECT_EQ(1U, announce_list.at(5).tier);
    EXPECT_EQ!(1, announce_list.at(5).tier);
//|
//|     EXPECT_EQ("https://www.example.com/g/announce", announce_list.at(6).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/g/announce", announce_list.at(6).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(6).tier);
    EXPECT_EQ!(2, announce_list.at(6).tier);
//|     EXPECT_EQ("https://www.example.com/h/announce", announce_list.at(7).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/h/announce", announce_list.at(7).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(7).tier);
    EXPECT_EQ!(2, announce_list.at(7).tier);
//|     EXPECT_EQ("https://www.example.com/i/announce", announce_list.at(8).announce.sv());
    EXPECT_EQ!(b"https://www.example.com/i/announce", announce_list.at(8).announce.sv());
//|     EXPECT_EQ(2U, announce_list.at(8).tier);
    EXPECT_EQ!(2, announce_list.at(8).tier);
//|
//|     EXPECT_EQ(Text, announce_list.to_string());
    EXPECT_EQ!(Text, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, parseInvalidUrl)
//| {
TEST_F!(AnnounceListTest, parseInvalidUrl, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "siojfaiojf"
//|         "\n"
//|         "https://www.example.com/b/announce\n"
//|         "\n"
//|         "https://www.example.com/c/announce\n"sv;
    let Text = sv!("siojfaiojf\nhttps://www.example.com/b/announce\n\nhttps://www.example.com/c/announce\n");
//|     EXPECT_FALSE(announce_list.parse(Text));
    EXPECT_FALSE!(announce_list.parse(Text));
//| }
});
//|
//| TEST_F(AnnounceListTest, parseDuplicateUrl)
//| {
TEST_F!(AnnounceListTest, parseDuplicateUrl, |this| {
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|
//|     auto constexpr Text =
//|         "https://www.example.com/a/announce\n"
//|         "\r\n"
//|         "https://www.example.com/a/announce"sv;
    let Text = sv!("https://www.example.com/a/announce\n\r\nhttps://www.example.com/a/announce");
//|
//|     EXPECT_FALSE(announce_list.parse(Text));
    EXPECT_FALSE!(announce_list.parse(Text));
//| }
});
//|
//| TEST_F(AnnounceListTest, addAnnounceListWithSingleTracker)
//| {
TEST_F!(AnnounceListTest, addAnnounceListWithSingleTracker, |this| {
//|     auto constexpr Trackers =
//|         "https://www.foo.com/announce\n"
//|         "\n"
//|         "https://www.bar.com/announce\n"sv;
    let Trackers = sv!("https://www.foo.com/announce\n\nhttps://www.bar.com/announce\n");
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.parse(Trackers);
    announce_list.parse(Trackers);
//|
//|     auto constexpr AddStr = "https://www.baz.com/announce"sv;
    let AddStr = sv!("https://www.baz.com/announce");
//|     auto tmp = tr_announce_list{};
    let mut tmp = tr_announce_list::new();
//|     tmp.parse(AddStr);
    tmp.parse(AddStr);
//|
//|     announce_list.add(tmp);
    announce_list.add__3(&tmp);
//|
//|     auto constexpr Expected =
//|         "https://www.foo.com/announce\n"
//|         "\n"
//|         "https://www.bar.com/announce\n"
//|         "\n"
//|         "https://www.baz.com/announce\n"sv;
    let Expected = sv!("https://www.foo.com/announce\n\nhttps://www.bar.com/announce\n\nhttps://www.baz.com/announce\n");
//|     EXPECT_EQ(Expected, announce_list.to_string());
    EXPECT_EQ!(Expected, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, addAnnounceWithSingleTier)
//| {
TEST_F!(AnnounceListTest, addAnnounceWithSingleTier, |this| {
//|     auto constexpr Trackers =
//|         "https://www.foo.com/announce\n"
//|         "\n"
//|         "https://www.bar.com/announce\n"sv;
    let Trackers = sv!("https://www.foo.com/announce\n\nhttps://www.bar.com/announce\n");
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.parse(Trackers);
    announce_list.parse(Trackers);
//|
//|     auto constexpr AddStr =
//|         "https://www.baz.com/announce\n"
//|         "https://www.qux.com/announce\n"sv;
    let AddStr = sv!("https://www.baz.com/announce\nhttps://www.qux.com/announce\n");
//|     auto tmp = tr_announce_list{};
    let mut tmp = tr_announce_list::new();
//|     tmp.parse(AddStr);
    tmp.parse(AddStr);
//|
//|     announce_list.add(tmp);
    announce_list.add__3(&tmp);
//|
//|     auto constexpr Expected =
//|         "https://www.foo.com/announce\n"
//|         "\n"
//|         "https://www.bar.com/announce\n"
//|         "\n"
//|         "https://www.baz.com/announce\n"
//|         "https://www.qux.com/announce\n"sv;
    let Expected = sv!("https://www.foo.com/announce\n\nhttps://www.bar.com/announce\n\nhttps://www.baz.com/announce\nhttps://www.qux.com/announce\n");
//|     EXPECT_EQ(Expected, announce_list.to_string());
    EXPECT_EQ!(Expected, announce_list.to_string());
//| }
});
//|
//| TEST_F(AnnounceListTest, addAnnounceListWithMultiTier)
//| {
TEST_F!(AnnounceListTest, addAnnounceListWithMultiTier, |this| {
//|     auto constexpr Trackers =
//|         "https://www.foo.com/announce\n"
//|         "\n"
//|         "https://www.bar.com/announce\n"sv;
    let Trackers = sv!("https://www.foo.com/announce\n\nhttps://www.bar.com/announce\n");
//|     auto announce_list = tr_announce_list{};
    let mut announce_list = tr_announce_list::new();
//|     announce_list.parse(Trackers);
    announce_list.parse(Trackers);
//|
//|     auto constexpr AddStr =
//|         "https://www.baz.com/announce\n"
//|         "\n"
//|         "https://www.qux.com/announce\n"sv;
    let AddStr = sv!("https://www.baz.com/announce\n\nhttps://www.qux.com/announce\n");
//|     auto tmp = tr_announce_list{};
    let mut tmp = tr_announce_list::new();
//|     tmp.parse(AddStr);
    tmp.parse(AddStr);
//|
//|     announce_list.add(tmp);
    announce_list.add__3(&tmp);
//|
//|     auto constexpr Expected =
//|         "https://www.foo.com/announce\n"
//|         "\n"
//|         "https://www.bar.com/announce\n"
//|         "\n"
//|         "https://www.baz.com/announce\n"
//|         "\n"
//|         "https://www.qux.com/announce\n"sv;
    let Expected = sv!("https://www.foo.com/announce\n\nhttps://www.bar.com/announce\n\nhttps://www.baz.com/announce\n\nhttps://www.qux.com/announce\n");
//|     EXPECT_EQ(Expected, announce_list.to_string());
    EXPECT_EQ!(Expected, announce_list.to_string());
//| }
});

// BUG-69: concurrent tr_announce_list::add must keep each tracker's interned announce URL (quark race).
#[test]
fn bug69_concurrent_add_keeps_announce_urls() {
    let hs: Vec<_> = (0..8)
        .map(|t| {
            std::thread::spawn(move || {
                for i in 0..300 {
                    let own = format!("https://bug69-{t}-{i}.example.org/announce");
                    let mut list = tr_announce_list::new();
                    assert!(list.add__2(own.as_bytes(), 0));
                    assert!(list.add__2(b"https://example.org/announce", 1));
                    assert_eq!(list.at(0).announce.sv(), own.as_bytes());
                    assert_eq!(list.at(1).announce.sv(), b"https://example.org/announce");
                }
            })
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
}
