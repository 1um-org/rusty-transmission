use crate::*;
//@ upstream: tests/libtransmission/torrents-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <ctime> // time, size_t, time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
//| #include <libtransmission/torrents.h>
use crate::torrents::*;
use crate::log::*;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using TorrentsTest = ::libtransmission::test::TransmissionTest;
pub type TorrentsTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(TorrentsTest, invalidArgsAreLogged)
//| {
TEST_F!(TorrentsTest, invalidArgsAreLogged, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] the log level/queue are process-global
    // BUG-13: the torrent C-API takes references, so the torrent argument cannot be null. A torrent that belongs to no session fails `tr_isTorrent` the same way, so every call below logs once, as the null probes did. The unknown-id lookups return `None` (c40_regress.rs).
    let mut orphan = tr_torrent::new(tr_torrent_metainfo::new());
//|     tr_logFreeQueue(tr_logGetQueue());

    let _ = tr_logGetQueue_vec();
//|     tr_logSetLevel(TR_LOG_WARN);
    tr_logSetLevel(TR_LOG_WARN);
//|     tr_logSetQueueEnabled(true);
    tr_logSetQueueEnabled(true);
//|
//|     auto expected_log_size = size_t{};
    let mut expected_log_size: usize = 0;
//|
//|     tr_torrentSetSpeedLimit_KBps(nullptr, TR_UP, 0);
    tr_torrentSetSpeedLimit_KBps(&mut orphan, TR_UP, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentGetSpeedLimit_KBps(nullptr, TR_UP));
    EXPECT_EQ!(0, tr_torrentGetSpeedLimit_KBps(&orphan, TR_UP));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentUseSpeedLimit(nullptr, TR_UP, true);
    tr_torrentUseSpeedLimit(&mut orphan, TR_UP, true);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_FALSE(tr_torrentUsesSpeedLimit(nullptr, TR_UP));
    EXPECT_FALSE!(tr_torrentUsesSpeedLimit(&orphan, TR_UP));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentUseSessionLimits(nullptr, false);
    tr_torrentUseSessionLimits(&mut orphan, false);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_FALSE(tr_torrentUsesSessionLimits(nullptr));
    EXPECT_FALSE!(tr_torrentUsesSessionLimits(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetRatioMode(nullptr, TR_RATIOLIMIT_UNLIMITED);
    tr_torrentSetRatioMode(&mut orphan, TR_RATIOLIMIT_UNLIMITED);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetRatioLimit(nullptr, 0.0);
    tr_torrentSetRatioLimit(&mut orphan, 0.0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_DOUBLE_EQ(0.0, tr_torrentGetRatioLimit(nullptr));
    EXPECT_DOUBLE_EQ!(0.0, tr_torrentGetRatioLimit(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_FALSE(tr_torrentGetSeedRatio(nullptr, nullptr));
    EXPECT_FALSE!(tr_torrentGetSeedRatio(&orphan).is_some());
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetIdleMode(nullptr, TR_IDLELIMIT_GLOBAL);
    tr_torrentSetIdleMode(&mut orphan, TR_IDLELIMIT_GLOBAL);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(TR_IDLELIMIT_GLOBAL, tr_torrentGetIdleMode(nullptr));
    EXPECT_EQ!(TR_IDLELIMIT_GLOBAL, tr_torrentGetIdleMode(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetIdleLimit(nullptr, 0);
    tr_torrentSetIdleLimit(&mut orphan, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentGetIdleLimit(nullptr));
    EXPECT_EQ!(0, tr_torrentGetIdleLimit(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetQueuePosition(nullptr, 0);
    tr_torrentSetQueuePosition(&mut orphan, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentRemove(nullptr, false, {}, nullptr);
    // SAFETY: orphan is a live local torrent with a null session (the null-session check is the case under test)
    unsafe { tr_torrentRemove(&mut *orphan as *mut tr_torrent, false, None, std::ptr::null_mut()) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetLocation(nullptr, nullptr, false, nullptr);
    // SAFETY: orphan is a live local torrent with a null session (the null-session check is the case under test)
    unsafe { tr_torrentSetLocation(&mut *orphan as *mut tr_torrent, None, false, None) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetDownloadDir(nullptr, nullptr);
    // SAFETY: orphan is a live local torrent with a null session (the null-session check is the case under test)
    unsafe { tr_torrentSetDownloadDir(&mut *orphan as *mut tr_torrent, None) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_STREQ("", tr_torrentGetDownloadDir(nullptr));
    EXPECT_STREQ!(c"", cs_opt(tr_torrentGetDownloadDir(&orphan)));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_STREQ("", tr_torrentGetCurrentDir(nullptr));
    EXPECT_STREQ!(c"", cs_opt(tr_torrentGetCurrentDir(&orphan)));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentChangeMyPort(nullptr);
    tr_torrentChangeMyPort(&mut orphan);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentManualUpdate(nullptr);
    tr_torrentManualUpdate(&mut orphan);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(nullptr, tr_torrentStat(nullptr));
    EXPECT_EQ!(std::ptr::null(), tr_torrentStat(&mut orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentFile(nullptr, 0);
    tr_torrentFile(&orphan, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentFileCount(nullptr));
    EXPECT_EQ!(0, tr_torrentFileCount(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentWebseed(nullptr, 0);
    tr_torrentWebseed(&orphan, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentWebseedCount(nullptr));
    EXPECT_EQ!(0, tr_torrentWebseedCount(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentTracker(nullptr, 0);
    tr_torrentTracker(&orphan, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentTrackerCount(nullptr));
    EXPECT_EQ!(0, tr_torrentTrackerCount(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentView(nullptr);
    tr_torrentView(&orphan);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(""s, tr_torrentFilename(nullptr));
    EXPECT_EQ!(b"".to_vec(), tr_torrentFilename(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentFilenameToBuf(nullptr, nullptr, 0));
    EXPECT_EQ!(0, tr_torrentFilenameToBuf(&orphan, &mut []));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(nullptr, tr_torrentPeers(nullptr, nullptr));
    EXPECT_EQ!(0, tr_torrentPeers(&orphan).len());
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentAvailability(nullptr, nullptr, 0);
    tr_torrentAvailability(&orphan, &mut []);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentAmountFinished(nullptr, nullptr, 0);
    tr_torrentAmountFinished(&orphan, &mut []);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentStart(nullptr);
    // SAFETY: orphan is a live local torrent with a null session (the null-session check is the case under test)
    unsafe { tr_torrentStart(&mut *orphan as *mut tr_torrent) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentStartNow(nullptr);
    // SAFETY: orphan is a live local torrent with a null session (the null-session check is the case under test)
    unsafe { tr_torrentStartNow(&mut *orphan as *mut tr_torrent) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentVerify(nullptr);
    // SAFETY: orphan is a live torrent with a null session (tr_torrentVerify takes the raw pointer)
    unsafe { tr_torrentVerify(&mut *orphan as *mut tr_torrent) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetFileDLs(nullptr, nullptr, 0, false);
    // SAFETY: orphan is a live local torrent with a null session (the null-session check is the case under test)
    unsafe { tr_torrentSetFileDLs(&mut *orphan as *mut tr_torrent, &[], false) };
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(TR_PRI_NORMAL, tr_torrentGetPriority(nullptr));
    EXPECT_EQ!(TR_PRI_NORMAL, tr_torrentGetPriority(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetPriority(nullptr, TR_PRI_NORMAL);
    tr_torrentSetPriority(&mut orphan, TR_PRI_NORMAL);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetPeerLimit(nullptr, 0);
    tr_torrentSetPeerLimit(&mut orphan, 0);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentGetPeerLimit(nullptr));
    EXPECT_EQ!(0, tr_torrentGetPeerLimit(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_FALSE(tr_torrentSetTrackerList(nullptr, nullptr));
    EXPECT_FALSE!(tr_torrentSetTrackerList(&mut orphan, None));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(""s, tr_torrentGetTrackerList(nullptr));
    EXPECT_EQ!(b"".to_vec(), tr_torrentGetTrackerList(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentGetTrackerListToBuf(nullptr, nullptr, 0));
    EXPECT_EQ!(0, tr_torrentGetTrackerListToBuf(&orphan, &mut []));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(0, tr_torrentGetBytesLeftToAllocate(nullptr));
    EXPECT_EQ!(0, tr_torrentGetBytesLeftToAllocate(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_EQ(""s, tr_torrentFindFile(nullptr, 0));
    EXPECT_EQ!(b"".to_vec(), tr_torrentFindFile(&orphan, 0));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentRenamePath(nullptr, nullptr, nullptr, {}, nullptr);
    tr_torrentRenamePath(&mut orphan, b"", b"", None);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     tr_torrentSetFilePriorities(nullptr, nullptr, 0, TR_PRI_NORMAL);
    tr_torrentSetFilePriorities(&mut orphan, &[], TR_PRI_NORMAL);
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     EXPECT_FALSE(tr_torrentHasMetadata(nullptr));
    EXPECT_FALSE!(tr_torrentHasMetadata(&orphan));
//|     ++expected_log_size;
    expected_log_size += 1;
//|
//|     auto actual_log_size = size_t{};
    let mut actual_log_size: usize = 0;
//|     tr_log_message* const msgs = tr_logGetQueue();
    let msgs: Vec<tr_log_message> = tr_logGetQueue_vec();
//|     for (auto* walk = msgs; walk != nullptr; walk = walk->next)
//|     {
    for _walk in &msgs {
//|         ++actual_log_size;
        actual_log_size += 1;
//|     }
    }
//|     EXPECT_EQ(actual_log_size, expected_log_size);
    EXPECT_EQ!(actual_log_size, expected_log_size);
//|
//|     // cleanup
//|     tr_logFreeQueue(msgs);
    drop(msgs);
//|     tr_logSetQueueEnabled(false);
    tr_logSetQueueEnabled(false);
//| }
});
//|
//| TEST_F(TorrentsTest, simpleTests)
//| {
TEST_F!(TorrentsTest, simpleTests, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] the log queue is process-global
//|     auto constexpr* const TorrentFile = LIBTRANSMISSION_TEST_ASSETS_DIR "/Android-x86 8.1 r6 iso.torrent";
    let TorrentFile = format!("{}/Android-x86 8.1 r6 iso.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR);
//|
//|     auto owned = std::vector<std::unique_ptr<tr_torrent>>{};
    let mut owned: Vec<Box<tr_torrent>> = Vec::new();
//|
//|     auto tm = tr_torrent_metainfo{};
    let mut tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(TorrentFile));
    EXPECT_TRUE!(tm.parse_torrent_file(TorrentFile.as_bytes(), None, None));
//|     owned.emplace_back(std::make_unique<tr_torrent>(std::move(tm)));
    owned.push(tr_torrent::new(tm));
//|     auto* const tor = owned.back().get();
    let tor: *mut tr_torrent = owned.last_mut().unwrap().as_mut();
//|
//|     auto torrents = tr_torrents{};
    let mut torrents = tr_torrents::new();
//|     EXPECT_TRUE(std::empty(torrents));
    EXPECT_TRUE!(torrents.empty());
//|     EXPECT_EQ(0U, std::size(torrents));
    EXPECT_EQ!(0, torrents.size());
//|
//|     auto const id = torrents.add(tor);
    let id = torrents.add(tor);
//|     EXPECT_GT(id, 0);
    EXPECT_GT!(id, 0);
//|     tor->init_id(id);
    // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
    unsafe { (*tor).init_id(id) };
//|
//|     EXPECT_TRUE(std::empty(torrents.removedSince(0)));
    EXPECT_TRUE!(torrents.removedSince(0).is_empty());
//|     EXPECT_FALSE(std::empty(torrents));
    EXPECT_FALSE!(torrents.empty());
//|     EXPECT_EQ(1U, std::size(torrents));
    EXPECT_EQ!(1, torrents.size());
//|
//|     EXPECT_EQ(tor, torrents.get(id));
    EXPECT_EQ!(tor, torrents.get(id));
//|     EXPECT_EQ(tor, torrents.get(tor->info_hash()));
    // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
    let uv = unsafe { (*tor).info_hash() };
    EXPECT_EQ!(tor, torrents.get__2(uv));
//|     EXPECT_EQ(tor, torrents.get(tor->magnet()));
    // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
    let uv = unsafe { (*tor).magnet() };
    EXPECT_EQ!(tor, torrents.get__4(&uv));
//|
//|     tm = tr_torrent_metainfo{};
    tm = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(tm.parse_torrent_file(TorrentFile));
    EXPECT_TRUE!(tm.parse_torrent_file(TorrentFile.as_bytes(), None, None));
//|     EXPECT_EQ(tor, torrents.get(tm));
    EXPECT_EQ!(tor, torrents.get__3(&tm));
//|
//|     // cleanup
//|     torrents.remove(tor, time(nullptr));
    torrents.remove(torr(tor), shim::time_now());
//| }
});
//|
//| TEST_F(TorrentsTest, rangedLoop)
//| {
TEST_F!(TorrentsTest, rangedLoop, |this| {
//|     auto constexpr Filenames = std::array<std::string_view, 4>{ "Android-x86 8.1 r6 iso.torrent"sv,
//|                                                                 "debian-11.2.0-amd64-DVD-1.iso.torrent"sv,
//|                                                                 "ubuntu-18.04.6-desktop-amd64.iso.torrent"sv,
//|                                                                 "ubuntu-20.04.4-desktop-amd64.iso.torrent"sv };
    let Filenames: [&[u8]; 4] = [
        sv!("Android-x86 8.1 r6 iso.torrent"),
        sv!("debian-11.2.0-amd64-DVD-1.iso.torrent"),
        sv!("ubuntu-18.04.6-desktop-amd64.iso.torrent"),
        sv!("ubuntu-20.04.4-desktop-amd64.iso.torrent"),
    ];
//|
//|     auto owned = std::vector<std::unique_ptr<tr_torrent>>{};
    let mut owned: Vec<Box<tr_torrent>> = Vec::new();
//|     auto torrents = tr_torrents{};
    let mut torrents = tr_torrents::new();
//|     auto torrents_set = std::set<tr_torrent const*>{};
    let mut torrents_set = std::collections::BTreeSet::<*const tr_torrent>::new();
//|
//|     for (auto const& name : Filenames)
//|     {
    for name in Filenames {
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         EXPECT_TRUE(tm.parse_torrent_file(path));
        EXPECT_TRUE!(tm.parse_torrent_file(path.sv(), None, None));
//|         owned.emplace_back(std::make_unique<tr_torrent>(std::move(tm)));
        owned.push(tr_torrent::new(tm));
//|
//|         auto* const tor = owned.back().get();
        let tor: *mut tr_torrent = owned.last_mut().unwrap().as_mut();
//|         tor->init_id(torrents.add(tor));
        let id = torrents.add(tor);
        // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
        unsafe { (*tor).init_id(id) };
//|         EXPECT_EQ(tor, torrents.get(tor->id()));
        // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
        let uv = unsafe { (*tor).id() };
        EXPECT_EQ!(tor, torrents.get(uv));
//|         torrents_set.insert(tor);
        torrents_set.insert(tor as *const tr_torrent);
//|     }
    }
//|
//|     for (auto* const tor : torrents)
//|     {
    for tor in torrents.iter().copied() {
//|         EXPECT_EQ(1U, torrents_set.erase(tor));
        EXPECT_EQ!(1, torrents_set.remove(&(tor as *const tr_torrent)) as usize);
//|     }
    }
//|     EXPECT_EQ(0U, std::size(torrents_set));
    EXPECT_EQ!(0, torrents_set.len());
//| }
});
//|
//| TEST_F(TorrentsTest, removedSince)
//| {
TEST_F!(TorrentsTest, removedSince, |this| {
//|     auto constexpr Filenames = std::array<std::string_view, 4>{ "Android-x86 8.1 r6 iso.torrent"sv,
//|                                                                 "debian-11.2.0-amd64-DVD-1.iso.torrent"sv,
//|                                                                 "ubuntu-18.04.6-desktop-amd64.iso.torrent"sv,
//|                                                                 "ubuntu-20.04.4-desktop-amd64.iso.torrent"sv };
    let Filenames: [&[u8]; 4] = [
        sv!("Android-x86 8.1 r6 iso.torrent"),
        sv!("debian-11.2.0-amd64-DVD-1.iso.torrent"),
        sv!("ubuntu-18.04.6-desktop-amd64.iso.torrent"),
        sv!("ubuntu-20.04.4-desktop-amd64.iso.torrent"),
    ];
//|
//|     auto owned = std::vector<std::unique_ptr<tr_torrent>>{};
    let mut owned: Vec<Box<tr_torrent>> = Vec::new();
//|     auto torrents = tr_torrents{};
    let mut torrents = tr_torrents::new();
//|     auto torrents_v = std::vector<tr_torrent const*>{};
    let mut torrents_v: Vec<*mut tr_torrent> = Vec::new();
//|     torrents_v.reserve(std::size(Filenames));
    torrents_v.reserve(Filenames.len());
//|
//|     // setup: add the torrents
//|     for (auto const& name : Filenames)
//|     {
    for name in Filenames {
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', name };
        let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);
//|         auto tm = tr_torrent_metainfo{};
        let mut tm = tr_torrent_metainfo::new();
//|         EXPECT_TRUE(tm.parse_torrent_file(path));
        EXPECT_TRUE!(tm.parse_torrent_file(path.sv(), None, None));
//|         owned.emplace_back(std::make_unique<tr_torrent>(std::move(tm)));
        owned.push(tr_torrent::new(tm));
//|
//|         auto* const tor = owned.back().get();
        let tor: *mut tr_torrent = owned.last_mut().unwrap().as_mut();
//|         tor->init_id(torrents.add(tor));
        let id = torrents.add(tor);
        // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
        unsafe { (*tor).init_id(id) };
//|         torrents_v.push_back(tor);
        torrents_v.push(tor);
//|     }
    }
//|
//|     // setup: remove them at the given timestamp
//|     auto constexpr TimeRemoved = std::array<time_t, 4>{ 100, 200, 200, 300 };
    let TimeRemoved: [i64; 4] = [100, 200, 200, 300];
//|     for (size_t i = 0; i < 4; ++i)
//|     {
    for i in 0..4usize {
//|         auto* const tor = torrents_v[i];
        let tor = torrents_v[i];
//|         EXPECT_EQ(tor, torrents.get(tor->id()));
        // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
        let uv = unsafe { (*tor).id() };
        EXPECT_EQ!(tor, torrents.get(uv));
//|         torrents.remove(torrents_v[i], TimeRemoved[i]);
        torrents.remove(torr(torrents_v[i]), TimeRemoved[i]);
//|         EXPECT_EQ(nullptr, torrents.get(tor->id()));
        // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
        let uv = unsafe { (*tor).id() };
        EXPECT_EQ!(std::ptr::null_mut(), torrents.get(uv));
//|     }
    }
//|
//|     auto remove = std::vector<tr_torrent_id_t>{};
    let mut remove: Vec<tr_torrent_id_t> = Vec::new();
//|     remove = { torrents_v[3]->id() };
    // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
    remove = vec![unsafe { (*torrents_v[3]).id() }];
//|     EXPECT_EQ(remove, torrents.removedSince(300));
    EXPECT_EQ!(remove, torrents.removedSince(300));
//|     EXPECT_EQ(remove, torrents.removedSince(201));
    EXPECT_EQ!(remove, torrents.removedSince(201));
//|     remove = { torrents_v[1]->id(), torrents_v[2]->id(), torrents_v[3]->id() };
    // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
    remove = vec![unsafe { (*torrents_v[1]).id() }, unsafe { (*torrents_v[2]).id() }, unsafe { (*torrents_v[3]).id() }];
//|     EXPECT_EQ(remove, torrents.removedSince(200));
    EXPECT_EQ!(remove, torrents.removedSince(200));
//|     remove = { torrents_v[0]->id(), torrents_v[1]->id(), torrents_v[2]->id(), torrents_v[3]->id() };
    // SAFETY: the torrent pointers come from this test's fixtures and stay live until the test ends (as upstream).
    remove = vec![unsafe { (*torrents_v[0]).id() }, unsafe { (*torrents_v[1]).id() }, unsafe { (*torrents_v[2]).id() }, unsafe { (*torrents_v[3]).id() }];
//|     EXPECT_EQ(remove, torrents.removedSince(50));
    EXPECT_EQ!(remove, torrents.removedSince(50));
//| }
});
//|
//| using TorrentsPieceSpanTest = libtransmission::test::SessionTest;
pub type TorrentsPieceSpanTest = SessionTest;
//|
//| TEST_F(TorrentsPieceSpanTest, exposesFilePieceSpan)
//| {
TEST_F!(TorrentsPieceSpanTest, exposesFilePieceSpan, |this| {
//|     auto tor = zeroTorrentInit(ZeroTorrentState::Complete);
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
//|     auto file_view = tr_torrentFile(tor, 0);
    let file_view = tr_torrentFile(torr(tor), 0);

//|     EXPECT_EQ(file_view.beginPiece, 0);
    EXPECT_EQ!(file_view.beginPiece, 0);
//|     EXPECT_EQ(file_view.endPiece, 32);
    EXPECT_EQ!(file_view.endPiece, 32);
//| }
});
