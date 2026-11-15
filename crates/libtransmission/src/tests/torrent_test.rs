use crate::*;
//@ upstream: tests/libtransmission/torrent-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C/C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
use crate::torrent_ctor::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using TorrentTest = libtransmission::test::SessionTest;
pub type TorrentTest = SessionTest;
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| auto constexpr TorFilenames = std::array{
//|     "Android-x86 8.1 r6 iso.torrent"sv,
//|     "debian-11.2.0-amd64-DVD-1.iso.torrent"sv,
//|     "ubuntu-18.04.6-desktop-amd64.iso.torrent"sv,
//|     "ubuntu-20.04.4-desktop-amd64.iso.torrent"sv,
//| };
const TorFilenames: [&'static [u8]; 4] = [
    sv!("Android-x86 8.1 r6 iso.torrent"),
    sv!("debian-11.2.0-amd64-DVD-1.iso.torrent"),
    sv!("ubuntu-18.04.6-desktop-amd64.iso.torrent"),
    sv!("ubuntu-20.04.4-desktop-amd64.iso.torrent"),
];
//| }
// [no-equivalent: anonymous namespace; items are private]
//|
//| TEST_F(TorrentTest, queueMoveUp)
//| {
TEST_F!(TorrentTest, queueMoveUp, |this| {
//|     static constexpr auto ExpectedQueuePosition = std::array{ 0, 1, 3, 2 };
    const ExpectedQueuePosition: [i32; 4] = [0, 1, 3, 2];
//|     auto ctor = tr_ctor{ session_ };
    let ctor = tr_ctor::new(this.session_);
//|     auto torrents = std::array<tr_torrent*, TorFilenames.size()>{};
    let mut torrents: [*mut tr_torrent; 4] = [std::ptr::null_mut(); 4];
//|     std::transform(
//|         TorFilenames.begin(),
//|         TorFilenames.end(),
//|         torrents.begin(),
//|         [this](auto const filename) { return torrentInitFromFile(filename); });
    for i in 0..TorFilenames.len() { torrents[i] = this.torrentInitFromFile(TorFilenames[i]); }
//|     auto const move_torrents = std::array{ torrents[0], torrents[1], torrents[3] };
    let move_torrents: [*mut tr_torrent; 3] = [torrents[0], torrents[1], torrents[3]];
//|
//|     // Pre-test sanity checks
//|     for (size_t i = 0; i < torrents.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < torrents.len() {
//|         ASSERT_EQ(i, torrents[i]->queue_position());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        ASSERT_EQ!(i, qp);
//|         ASSERT_EQ(i + 1U, torrents[i]->id());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let id = unsafe { (*torrents[i]).id() };
        ASSERT_EQ!(i.wrapping_add(1), id as usize);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     tr_torrentsQueueMoveUp(move_torrents.data(), move_torrents.size());
    tr_torrentsQueueMoveUp(move_torrents.as_ptr(), move_torrents.len());
//|
//|     for (size_t i = 0; i < ExpectedQueuePosition.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < ExpectedQueuePosition.len() {
//|         EXPECT_EQ(ExpectedQueuePosition[i], torrents[i]->queue_position()) << i;
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        EXPECT_EQ!(ExpectedQueuePosition[i] as usize, qp; i);
//|     }
        i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(TorrentTest, queueMoveDown)
//| {
TEST_F!(TorrentTest, queueMoveDown, |this| {
//|     static constexpr auto ExpectedQueuePosition = std::array{ 1, 0, 2, 3 };
    const ExpectedQueuePosition: [i32; 4] = [1, 0, 2, 3];
//|     auto ctor = tr_ctor{ session_ };
    let ctor = tr_ctor::new(this.session_);
//|     auto torrents = std::array<tr_torrent*, TorFilenames.size()>{};
    let mut torrents: [*mut tr_torrent; 4] = [std::ptr::null_mut(); 4];
//|     std::transform(
//|         TorFilenames.begin(),
//|         TorFilenames.end(),
//|         torrents.begin(),
//|         [this](auto const filename) { return torrentInitFromFile(filename); });
    for i in 0..TorFilenames.len() { torrents[i] = this.torrentInitFromFile(TorFilenames[i]); }
//|     auto const move_torrents = std::array{ torrents[0], torrents[2], torrents[3] };
    let move_torrents: [*mut tr_torrent; 3] = [torrents[0], torrents[2], torrents[3]];
//|
//|     // Pre-test sanity checks
//|     for (size_t i = 0; i < torrents.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < torrents.len() {
//|         ASSERT_EQ(i, torrents[i]->queue_position());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        ASSERT_EQ!(i, qp);
//|         ASSERT_EQ(i + 1U, torrents[i]->id());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let id = unsafe { (*torrents[i]).id() };
        ASSERT_EQ!(i.wrapping_add(1), id as usize);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     tr_torrentsQueueMoveDown(move_torrents.data(), move_torrents.size());
    tr_torrentsQueueMoveDown(move_torrents.as_ptr(), move_torrents.len());
//|
//|     for (size_t i = 0; i < ExpectedQueuePosition.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < ExpectedQueuePosition.len() {
//|         EXPECT_EQ(ExpectedQueuePosition[i], torrents[i]->queue_position()) << i;
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        EXPECT_EQ!(ExpectedQueuePosition[i] as usize, qp; i);
//|     }
        i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(TorrentTest, useSessionLimitsAffectsBothDirections)
//| {
TEST_F!(TorrentTest, useSessionLimitsAffectsBothDirections, |this| {
//|     auto* const tor = torrentInitFromFile(TorFilenames[0]);
    let tor = this.torrentInitFromFile(TorFilenames[0]);
//|     ASSERT_NE(nullptr, tor);
    ASSERT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
//|
//|     EXPECT_TRUE(tor->bandwidth().are_parent_limits_honored(TR_UP));
    // SAFETY: tor is the live torrent created above.
    let up_honored = unsafe { (*tor).bandwidth().are_parent_limits_honored(TR_UP) };
    EXPECT_TRUE!(up_honored);
//|     EXPECT_TRUE(tor->bandwidth().are_parent_limits_honored(TR_DOWN));
    // SAFETY: tor is the live torrent created above.
    let down_honored = unsafe { (*tor).bandwidth().are_parent_limits_honored(TR_DOWN) };
    EXPECT_TRUE!(down_honored);
//|
//|     tr_torrentUseSessionLimits(tor, false);
    tr_torrentUseSessionLimits(tor, false);
//|     EXPECT_FALSE(tor->bandwidth().are_parent_limits_honored(TR_UP));
    // SAFETY: tor is the live torrent created above.
    let up_honored = unsafe { (*tor).bandwidth().are_parent_limits_honored(TR_UP) };
    EXPECT_FALSE!(up_honored);
//|     EXPECT_FALSE(tor->bandwidth().are_parent_limits_honored(TR_DOWN));
    // SAFETY: tor is the live torrent created above.
    let down_honored = unsafe { (*tor).bandwidth().are_parent_limits_honored(TR_DOWN) };
    EXPECT_FALSE!(down_honored);
//|
//|     tr_torrentUseSessionLimits(tor, true);
    tr_torrentUseSessionLimits(tor, true);
//|     EXPECT_TRUE(tor->bandwidth().are_parent_limits_honored(TR_UP));
    // SAFETY: tor is the live torrent created above.
    let up_honored = unsafe { (*tor).bandwidth().are_parent_limits_honored(TR_UP) };
    EXPECT_TRUE!(up_honored);
//|     EXPECT_TRUE(tor->bandwidth().are_parent_limits_honored(TR_DOWN));
    // SAFETY: tor is the live torrent created above.
    let down_honored = unsafe { (*tor).bandwidth().are_parent_limits_honored(TR_DOWN) };
    EXPECT_TRUE!(down_honored);
//| }
});
//|
//| TEST_F(TorrentTest, queueMoveTop)
//| {
TEST_F!(TorrentTest, queueMoveTop, |this| {
//|     static constexpr auto ExpectedQueuePosition = std::array{ 0, 3, 1, 2 };
    const ExpectedQueuePosition: [i32; 4] = [0, 3, 1, 2];
//|     auto ctor = tr_ctor{ session_ };
    let ctor = tr_ctor::new(this.session_);
//|     auto torrents = std::array<tr_torrent*, TorFilenames.size()>{};
    let mut torrents: [*mut tr_torrent; 4] = [std::ptr::null_mut(); 4];
//|     std::transform(
//|         TorFilenames.begin(),
//|         TorFilenames.end(),
//|         torrents.begin(),
//|         [this](auto const filename) { return torrentInitFromFile(filename); });
    for i in 0..TorFilenames.len() { torrents[i] = this.torrentInitFromFile(TorFilenames[i]); }
//|     auto const move_torrents = std::array{ torrents[0], torrents[2], torrents[3] };
    let move_torrents: [*mut tr_torrent; 3] = [torrents[0], torrents[2], torrents[3]];
//|
//|     // Pre-test sanity checks
//|     for (size_t i = 0; i < torrents.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < torrents.len() {
//|         ASSERT_EQ(i, torrents[i]->queue_position());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        ASSERT_EQ!(i, qp);
//|         ASSERT_EQ(i + 1U, torrents[i]->id());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let id = unsafe { (*torrents[i]).id() };
        ASSERT_EQ!(i.wrapping_add(1), id as usize);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     tr_torrentsQueueMoveTop(move_torrents.data(), move_torrents.size());
    tr_torrentsQueueMoveTop(move_torrents.as_ptr(), move_torrents.len());
//|
//|     for (size_t i = 0; i < ExpectedQueuePosition.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < ExpectedQueuePosition.len() {
//|         EXPECT_EQ(ExpectedQueuePosition[i], torrents[i]->queue_position()) << i;
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        EXPECT_EQ!(ExpectedQueuePosition[i] as usize, qp; i);
//|     }
        i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(TorrentTest, queueMoveBottom)
//| {
TEST_F!(TorrentTest, queueMoveBottom, |this| {
//|     static constexpr auto ExpectedQueuePosition = std::array{ 1, 2, 0, 3 };
    const ExpectedQueuePosition: [i32; 4] = [1, 2, 0, 3];
//|     auto ctor = tr_ctor{ session_ };
    let ctor = tr_ctor::new(this.session_);
//|     auto torrents = std::array<tr_torrent*, TorFilenames.size()>{};
    let mut torrents: [*mut tr_torrent; 4] = [std::ptr::null_mut(); 4];
//|     std::transform(
//|         TorFilenames.begin(),
//|         TorFilenames.end(),
//|         torrents.begin(),
//|         [this](auto const filename) { return torrentInitFromFile(filename); });
    for i in 0..TorFilenames.len() { torrents[i] = this.torrentInitFromFile(TorFilenames[i]); }
//|     auto const move_torrents = std::array{ torrents[0], torrents[1], torrents[3] };
    let move_torrents: [*mut tr_torrent; 3] = [torrents[0], torrents[1], torrents[3]];
//|
//|     // Pre-test sanity checks
//|     for (size_t i = 0; i < torrents.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < torrents.len() {
//|         ASSERT_EQ(i, torrents[i]->queue_position());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        ASSERT_EQ!(i, qp);
//|         ASSERT_EQ(i + 1U, torrents[i]->id());
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let id = unsafe { (*torrents[i]).id() };
        ASSERT_EQ!(i.wrapping_add(1), id as usize);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     tr_torrentsQueueMoveBottom(move_torrents.data(), move_torrents.size());
    tr_torrentsQueueMoveBottom(move_torrents.as_ptr(), move_torrents.len());
//|
//|     for (size_t i = 0; i < ExpectedQueuePosition.size(); ++i)
//|     {
    { let mut i: usize = 0; while i < ExpectedQueuePosition.len() {
//|         EXPECT_EQ(ExpectedQueuePosition[i], torrents[i]->queue_position()) << i;
        // SAFETY: torrents[i] is a live torrent created by torrentInitFromFile above.
        let qp = unsafe { (*torrents[i]).queue_position() };
        EXPECT_EQ!(ExpectedQueuePosition[i] as usize, qp; i);
//|     }
        i = i.wrapping_add(1); } }
//| }
});
