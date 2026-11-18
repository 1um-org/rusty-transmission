use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: tests/libtransmission/makemeta-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t, std::byte
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint32_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/announce-list.h>
use crate::announce_list::*;
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/makemeta.h>
use crate::makemeta::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/session.h> // TR_NAME
use crate::session::*;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class MakemetaTest : public SandboxedTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static auto constexpr DefaultMaxFileCount = size_t{ 16 };
impl MakemetaTest {
    pub(crate) const DefaultMaxFileCount: usize = 16;
}
//|     static auto constexpr DefaultMaxFileSize = size_t{ 1024 };
impl MakemetaTest {
    pub(crate) const DefaultMaxFileSize: usize = 1024;
}
//|
//|     static auto makeRandomFiles(
//|         std::string_view top,
//|         size_t n_files = std::max(size_t{ 1U }, tr_rand_int(DefaultMaxFileCount)),
//|         size_t max_size = DefaultMaxFileSize)
//|     {
impl MakemetaTest {
    pub(crate) fn makeRandomFiles(top: &[u8], n_files: usize, max_size: usize) -> Vec<(Vec<u8>, Vec<u8>)> {
//|         auto files = std::vector<std::pair<std::string, std::vector<std::byte>>>{};
        let mut files: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
//|
//|         for (size_t i = 0U; i < n_files; ++i)
//|         {
        { let mut i: usize = 0; while i < n_files {
//|             auto payload = std::vector<std::byte>{};
            let mut payload: Vec<u8> = Vec::new();
//|             payload.resize(tr_rand_int(max_size) + 1U);
            payload.resize(tr_rand_int(max_size).wrapping_add(1), 0);
//|             tr_rand_buffer(std::data(payload), std::size(payload));
            tr_rand_buffer(payload.as_mut_ptr() as *mut c_void, payload.len());
//|
//|             auto filename = tr_pathbuf{ top, '/', "test.XXXXXX" };
            let mut filename = tr_pathbuf::new__2((top, &b'/', b"test.XXXXXX"));
//|             createTmpfileWithContents(std::data(filename), std::data(payload), std::size(payload));
            SandboxedTest::createTmpfileWithContents(filename.data() as *mut c_char, payload.as_ptr() as *const c_void, payload.len());
//|             tr_sys_path_native_separators(std::data(filename));
            tr_sys_path_native_separators(filename.data() as *mut c_char);
//|
//|             files.emplace_back(std::string{ filename.sv() }, payload);
            files.push((filename.sv().to_vec(), payload.clone()));
//|         }
            i = i.wrapping_add(1); } }
//|
//|         return files;
        return files;
//|     }
    }
}
//|
//|     static auto testBuilder(tr_metainfo_builder& builder)
//|     {
impl MakemetaTest {
    pub(crate) fn testBuilder(builder: &mut tr_metainfo_builder) -> tr_torrent_metainfo {
//|         auto error = builder.make_checksums().get();
        let error = builder.make_checksums().get();
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         auto metainfo = tr_torrent_metainfo{};
        let mut metainfo = tr_torrent_metainfo::new();
//|         EXPECT_TRUE(metainfo.parse_benc(builder.benc()));
        EXPECT_TRUE!(metainfo.parse_benc(&builder.benc(None), None));
//|         EXPECT_EQ(builder.file_count(), metainfo.file_count());
        EXPECT_EQ!(builder.file_count(), metainfo.file_count());
//|         EXPECT_EQ(builder.piece_size(), metainfo.piece_size());
        EXPECT_EQ!(builder.piece_size(), metainfo.piece_size());
//|         EXPECT_EQ(builder.total_size(), metainfo.total_size());
        EXPECT_EQ!(builder.total_size(), metainfo.total_size());
//|         EXPECT_EQ(builder.total_size(), metainfo.total_size());
        EXPECT_EQ!(builder.total_size(), metainfo.total_size());
//|         for (size_t i = 0, n = std::min(builder.file_count(), metainfo.file_count()); i < n; ++i)
//|         {
        { let mut i: usize = 0; let n: usize = std::cmp::min(builder.file_count(), metainfo.file_count()); while i < n {
//|             EXPECT_EQ(builder.file_size(i), metainfo.files().file_size(i));
            EXPECT_EQ!(builder.file_size(i), metainfo.files().file_size(i));
//|             EXPECT_EQ(builder.path(i), metainfo.files().path(i));
            EXPECT_EQ!(builder.path(i), metainfo.files().path(i));
//|         }
            i = i.wrapping_add(1); } }
//|         EXPECT_EQ(builder.name(), metainfo.name());
        EXPECT_EQ!(builder.name(), metainfo.base.name());
//|         EXPECT_EQ(builder.comment(), metainfo.comment());
        EXPECT_EQ!(builder.comment(), metainfo.comment());
//|         EXPECT_EQ(builder.is_private(), metainfo.is_private());
        EXPECT_EQ!(builder.is_private(), metainfo.is_private());
//|         EXPECT_EQ(builder.announce_list().to_string(), metainfo.announce_list().to_string());
        EXPECT_EQ!(builder.announce_list().to_string(), metainfo.base.announce_list().to_string());
//|         return metainfo;
        return metainfo;
//|     }
    }
}
//| };
#[repr(C)]
pub struct MakemetaTest {
    pub base: SandboxedTest,
}
impl Fixture for MakemetaTest {
    fn __new() -> Self {
        MakemetaTest { base: SandboxedTest::__new() }
    }
    fn SetUpTestSuite() { SandboxedTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(MakemetaTest, comment)
//| {
TEST_F!(MakemetaTest, comment, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|
//|     static auto constexpr Comment = "This is the comment"sv;
    const Comment: &[u8] = sv!("This is the comment");
//|     builder.set_comment(Comment);
    builder.set_comment(Comment);
//|
//|     EXPECT_EQ(Comment, testBuilder(builder).comment());
    EXPECT_EQ!(Comment, MakemetaTest::testBuilder(&mut builder).comment());
//| }
});
//|
//| TEST_F(MakemetaTest, source)
//| {
TEST_F!(MakemetaTest, source, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|
//|     static auto constexpr Source = "This is the source"sv;
    const Source: &[u8] = sv!("This is the source");
//|     builder.set_source(Source);
    builder.set_source(Source);
//|
//|     EXPECT_EQ(Source, testBuilder(builder).source());
    EXPECT_EQ!(Source, MakemetaTest::testBuilder(&mut builder).source());
//| }
});
//|
//| TEST_F(MakemetaTest, isPrivate)
//| {
TEST_F!(MakemetaTest, isPrivate, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|
//|     for (bool const is_private : { true, false })
//|     {
    for is_private in [true, false].iter().copied() {
//|         auto builder = tr_metainfo_builder{ filename };
        let mut builder = tr_metainfo_builder::new(filename);
//|         builder.set_private(is_private);
        builder.set_private(is_private);
//|         EXPECT_EQ(is_private, testBuilder(builder).is_private());
        EXPECT_EQ!(is_private, MakemetaTest::testBuilder(&mut builder).is_private());
//|     }
    }
//| }
});
//|
//| TEST_F(MakemetaTest, pieceSize)
//| {
TEST_F!(MakemetaTest, pieceSize, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|
//|     for (uint32_t const piece_size : { 16384, 32768 })
//|     {
    for piece_size in [16384, 32768].iter().copied() {
//|         auto builder = tr_metainfo_builder{ filename };
        let mut builder = tr_metainfo_builder::new(filename);
//|         builder.set_piece_size(piece_size);
        builder.set_piece_size(piece_size);
//|         EXPECT_EQ(piece_size, testBuilder(builder).piece_size());
        EXPECT_EQ!(piece_size, MakemetaTest::testBuilder(&mut builder).piece_size());
//|     }
    }
//| }
});
//|
//| TEST_F(MakemetaTest, webseeds)
//| {
TEST_F!(MakemetaTest, webseeds, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|
//|     static auto constexpr Webseed = "https://www.example.com/linux.iso"sv;
    const Webseed: &[u8] = sv!("https://www.example.com/linux.iso");
//|     builder.set_webseeds(std::vector<std::string>{ std::string{ Webseed } });
    builder.set_webseeds(vec![Webseed.to_vec()]);
//|
//|     auto const metainfo = testBuilder(builder);
    let metainfo = MakemetaTest::testBuilder(&mut builder);
//|     EXPECT_EQ(1U, metainfo.webseed_count());
    EXPECT_EQ!(1, metainfo.base.webseed_count());
//|     EXPECT_EQ(Webseed, metainfo.webseed(0));
    EXPECT_EQ!(Webseed, metainfo.base.webseed(0));
//| }
});
//|
//| TEST_F(MakemetaTest, nameIsRootSingleFile)
//| {
TEST_F!(MakemetaTest, nameIsRootSingleFile, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|     EXPECT_EQ(tr_sys_path_basename(filename), testBuilder(builder).name());
    EXPECT_EQ!(tr_sys_path_basename(filename, None), MakemetaTest::testBuilder(&mut builder).base.name());
//| }
});
//|
//| TEST_F(MakemetaTest, anonymizeTrue)
//| {
TEST_F!(MakemetaTest, anonymizeTrue, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|     builder.set_anonymize(true);
    builder.set_anonymize(true);
//|     auto const metainfo = testBuilder(builder);
    let metainfo = MakemetaTest::testBuilder(&mut builder);
//|     EXPECT_EQ(""sv, metainfo.creator());
    EXPECT_EQ!(sv!(""), metainfo.creator());
//|     EXPECT_EQ(time_t{}, metainfo.date_created());
    EXPECT_EQ!(0i64, *metainfo.date_created());
//| }
});
//|
//| TEST_F(MakemetaTest, anonymizeFalse)
//| {
TEST_F!(MakemetaTest, anonymizeFalse, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|     builder.set_anonymize(false);
    builder.set_anonymize(false);
//|     auto const metainfo = testBuilder(builder);
    let metainfo = MakemetaTest::testBuilder(&mut builder);
//|     EXPECT_TRUE(tr_strv_contains(metainfo.creator(), TR_NAME)) << metainfo.creator();
    EXPECT_TRUE!(tr_strv_contains(metainfo.creator(), TR_NAME); metainfo.creator());
//|     auto const now = time(nullptr);
    let now = shim::time_now();
//|     EXPECT_LE(metainfo.date_created(), now);
    EXPECT_LE!(*metainfo.date_created(), now);
//|     EXPECT_LE(now - 60, metainfo.date_created());
    EXPECT_LE!(now - 60, *metainfo.date_created());
//| }
});
//|
//| TEST_F(MakemetaTest, nameIsRootMultifile)
//| {
TEST_F!(MakemetaTest, nameIsRootMultifile, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 10);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 10, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|     EXPECT_EQ(tr_sys_path_basename(filename), testBuilder(builder).name());
    EXPECT_EQ!(tr_sys_path_basename(filename, None), MakemetaTest::testBuilder(&mut builder).base.name());
//| }
});
//|
//| TEST_F(MakemetaTest, singleFile)
//| {
TEST_F!(MakemetaTest, singleFile, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|
//|     auto trackers = tr_announce_list{};
    let mut trackers = tr_announce_list::new();
//|     trackers.add("udp://tracker.openbittorrent.com:80"sv, trackers.nextTier());
    trackers.add__2(sv!("udp://tracker.openbittorrent.com:80"), trackers.nextTier());
//|     trackers.add("udp://tracker.publicbt.com:80"sv, trackers.nextTier());
    trackers.add__2(sv!("udp://tracker.publicbt.com:80"), trackers.nextTier());
//|     builder.set_announce_list(std::move(trackers));
    builder.set_announce_list(trackers);
//|
//|     static auto constexpr Comment = "This is the comment"sv;
    const Comment: &[u8] = sv!("This is the comment");
//|     builder.set_comment(Comment);
    builder.set_comment(Comment);
//|
//|     static auto constexpr IsPrivate = false;
    const IsPrivate: bool = false;
//|     builder.set_private(IsPrivate);
    builder.set_private(IsPrivate);
//|
//|     static auto constexpr Anonymize = false;
    const Anonymize: bool = false;
//|     builder.set_anonymize(Anonymize);
    builder.set_anonymize(Anonymize);
//|
//|     testBuilder(builder);
    MakemetaTest::testBuilder(&mut builder);
//| }
});
//|
//| TEST_F(MakemetaTest, announceSingleTracker)
//| {
TEST_F!(MakemetaTest, announceSingleTracker, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|
//|     // add a tracker
    // add a tracker
//|     static auto constexpr SingleAnnounce = "udp://tracker.openbittorrent.com:80"sv;
    const SingleAnnounce: &[u8] = sv!("udp://tracker.openbittorrent.com:80");
//|     auto trackers = tr_announce_list{};
    let mut trackers = tr_announce_list::new();
//|     trackers.add(SingleAnnounce, trackers.nextTier());
    trackers.add__2(SingleAnnounce, trackers.nextTier());
//|     builder.set_announce_list(std::move(trackers));
    builder.set_announce_list(trackers);
//|
//|     // generate the torrent and parse it as a variant
    // generate the torrent and parse it as a variant
//|     EXPECT_FALSE(builder.make_checksums().get().has_value());
    EXPECT_FALSE!(builder.make_checksums().get().has_value());
//|     auto top = tr_variant_serde::benc().parse(builder.benc());
    let mut top = tr_variant_serde::benc().parse(&builder.benc(None));
//|     ASSERT_TRUE(top);
    ASSERT_TRUE!(top.is_some());
//|     auto* map = top->get_if<tr_variant::Map>();
    let map = top.as_mut().unwrap().get_if::<tr_variant__Map>().unwrap();
//|
//|     // confirm there's an "announce" entry
    // confirm there's an "announce" entry
//|     auto single_announce = map->value_if<std::string_view>(TR_KEY_announce);
    let single_announce = map.value_if::<&[u8]>(TR_KEY_announce);
//|     ASSERT_TRUE(single_announce);
    ASSERT_TRUE!(single_announce.is_some());
//|     EXPECT_EQ(SingleAnnounce, *single_announce);
    EXPECT_EQ!(SingleAnnounce, single_announce.unwrap());
//|
//|     // confirm there's not an "announce-list" entry
    // confirm there's not an "announce-list" entry
//|     EXPECT_EQ(map->find(TR_KEY_announce_list), std::end(*map));
    EXPECT_EQ!(map.find(TR_KEY_announce_list), map.size());
//| }
});
//|
//| TEST_F(MakemetaTest, announceMultiTracker)
//| {
TEST_F!(MakemetaTest, announceMultiTracker, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|
//|     // add the trackers
    // add the trackers
//|     auto trackers = tr_announce_list{};
    let mut trackers = tr_announce_list::new();
//|     for (auto const& url : { "udp://tracker.openbittorrent.com:80"sv, "udp://tracker.publicbt.com:80"sv })
//|     {
    for url in [sv!("udp://tracker.openbittorrent.com:80"), sv!("udp://tracker.publicbt.com:80")].iter() {
//|         trackers.add(url, trackers.nextTier());
        trackers.add__2(url, trackers.nextTier());
//|     }
    }
//|     builder.set_announce_list(std::move(trackers));
    builder.set_announce_list(trackers);
//|
//|     // generate the torrent and parse it as a variant
    // generate the torrent and parse it as a variant
//|     EXPECT_FALSE(builder.make_checksums().get().has_value());
    EXPECT_FALSE!(builder.make_checksums().get().has_value());
//|     auto top = tr_variant_serde::benc().parse(builder.benc());
    let mut top = tr_variant_serde::benc().parse(&builder.benc(None));
//|     ASSERT_TRUE(top);
    ASSERT_TRUE!(top.is_some());
//|     auto* map = top->get_if<tr_variant::Map>();
    let map = top.as_mut().unwrap().get_if::<tr_variant__Map>().unwrap();
//|
//|     // confirm there's an "announce" entry
    // confirm there's an "announce" entry
//|     auto single_announce = map->value_if<std::string_view>(TR_KEY_announce);
    let single_announce = map.value_if::<&[u8]>(TR_KEY_announce);
//|     ASSERT_TRUE(single_announce);
    ASSERT_TRUE!(single_announce.is_some());
//|     EXPECT_EQ(builder.announce_list().at(0).announce.sv(), *single_announce);
    EXPECT_EQ!(builder.announce_list().at(0).announce.sv(), single_announce.unwrap());
//|
//|     // confirm there's an "announce-list" entry
    // confirm there's an "announce-list" entry
//|     auto* announce_list_variant = map->find_if<tr_variant::Vector>(TR_KEY_announce_list);
    let announce_list_variant = map.find_if::<tr_variant__Vector>(TR_KEY_announce_list);
//|     ASSERT_NE(announce_list_variant, nullptr);
    ASSERT_TRUE!(announce_list_variant.is_some());
//|     EXPECT_EQ(std::size(builder.announce_list()), std::size(*announce_list_variant));
    EXPECT_EQ!(builder.announce_list().size(), announce_list_variant.unwrap().len());
//| }
});
//|
//| TEST_F(MakemetaTest, privateAndSourceHasDifferentInfoHash)
//| {
TEST_F!(MakemetaTest, privateAndSourceHasDifferentInfoHash, |this| {
//|     auto const files = makeRandomFiles(sandboxDir(), 1);
    let files = MakemetaTest::makeRandomFiles(&this.base.sandboxDir(), 1, MakemetaTest::DefaultMaxFileSize);
//|     auto const [filename, payload] = files.front();
    let (filename, payload) = files.first().unwrap();
//|     auto builder = tr_metainfo_builder{ filename };
    let mut builder = tr_metainfo_builder::new(filename);
//|     auto trackers = tr_announce_list{};
    let mut trackers = tr_announce_list::new();
//|     trackers.add("udp://tracker.openbittorrent.com:80"sv, trackers.nextTier());
    trackers.add__2(sv!("udp://tracker.openbittorrent.com:80"), trackers.nextTier());
//|     builder.set_announce_list(std::move(trackers));
    builder.set_announce_list(trackers);
//|     auto base_metainfo = testBuilder(builder);
    let base_metainfo = MakemetaTest::testBuilder(&mut builder);
//|
//|     builder.set_private(true);
    builder.set_private(true);
//|     auto private_metainfo = testBuilder(builder);
    let private_metainfo = MakemetaTest::testBuilder(&mut builder);
//|     EXPECT_NE(base_metainfo.info_hash(), private_metainfo.info_hash());
    EXPECT_NE!(base_metainfo.base.info_hash(), private_metainfo.base.info_hash());
//|
//|     builder.set_source("FOO");
    builder.set_source(b"FOO");
//|     auto private_source_metainfo = testBuilder(builder);
    let private_source_metainfo = MakemetaTest::testBuilder(&mut builder);
//|     EXPECT_NE(base_metainfo.info_hash(), private_source_metainfo.info_hash());
    EXPECT_NE!(base_metainfo.base.info_hash(), private_source_metainfo.base.info_hash());
//|     EXPECT_NE(private_metainfo.info_hash(), private_source_metainfo.info_hash());
    EXPECT_NE!(private_metainfo.base.info_hash(), private_source_metainfo.base.info_hash());
//| }
});
//|
// regression tests for BUG-29 (not upstream tests)
TEST_F!(MakemetaTest, saveRefusesEmptyBenc, |this| {
    // save() before makeChecksums(): benc() is empty, so nothing may be written
    let top = this.base.sandboxDir();
    let files = MakemetaTest::makeRandomFiles(&top, 1, MakemetaTest::DefaultMaxFileSize);
    let (filename, _payload) = files.first().unwrap();
    let builder = tr_metainfo_builder::new(filename);
    let out = [top.as_slice(), b"/unbuilt.torrent"].concat();
    let out_path = String::from_utf8(out.clone()).unwrap();
    let _ = std::fs::remove_file(&out_path);
    let mut error = crate::error::tr_error::new();
    EXPECT_FALSE!(builder.save(&out, Some(&mut error)));
    EXPECT_TRUE!(error.operator_bool());
    EXPECT_FALSE!(std::path::Path::new(&out_path).exists());
});
TEST_F!(MakemetaTest, cancelMidHashIsObserved, |this| {
    // a 64 MiB file takes far longer to hash than the cancel below needs to arrive
    let top = this.base.sandboxDir();
    let big = [top.as_slice(), b"/big.bin"].concat();
    let big_path = String::from_utf8(big.clone()).unwrap();
    std::fs::write(&big_path, vec![7u8; 64 << 20]).unwrap();
    let mut builder = tr_metainfo_builder::new(&big);
    let fut = builder.make_checksums();
    builder.cancel_checksums();
    let error = fut.get();
    EXPECT_TRUE!(error.operator_bool());
    EXPECT_EQ!(error.code(), libc::ECANCELED);
});
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// PORT-01: a file size above 2^32 is kept (sparse file, no 5 GiB write).
#[test]
fn port01_builder_keeps_5gib_file_size() {
    let dir = std::env::temp_dir().join(format!("port01-makemeta-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("big.bin");
    let size: u64 = 5 << 30;
    std::fs::File::create(&path).unwrap().set_len(size).unwrap();
    let builder = tr_metainfo_builder::new(path.to_str().unwrap().as_bytes());
    let (n, total, first) = (builder.file_count(), builder.total_size(), builder.file_size(0));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(n, 1);
    assert_eq!(first, size);
    assert_eq!(total, size);
}
