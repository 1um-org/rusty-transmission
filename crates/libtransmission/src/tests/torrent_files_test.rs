use crate::*;
use std::ffi::c_void;
//@ upstream: tests/libtransmission/torrent-files-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cassert>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstddef> // size_t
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
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/torrent-files.h>
use crate::torrent_files::*;
//| #include <libtransmission/torrent-metainfo.h>
use crate::torrent_metainfo::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
use crate::shim::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class TorrentFilesTest : public ::libtransmission::test::SandboxedTest
//| {
//| };
#[repr(C)]
#[derive(Debug)]
pub struct TorrentFilesTest {
    pub base: SandboxedTest,
}
impl Fixture for TorrentFilesTest {
    fn __new() -> Self { TorrentFilesTest { base: SandboxedTest::__new() } }
    fn SetUpTestSuite() { SandboxedTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(TorrentFilesTest, add)
//| {
TEST_F!(TorrentFilesTest, add, |this| {
//|     auto constexpr Path = "/hello/world"sv;
    const Path: &[u8] = sv!("/hello/world");
//|     auto constexpr Size = size_t{ 1024 };
    const Size: usize = 1024;
//|
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     EXPECT_EQ(size_t{ 0U }, files.file_count());
    EXPECT_EQ!(0usize, files.file_count());
//|     EXPECT_TRUE(std::empty(files));
    EXPECT_TRUE!(files.empty());
//|
//|     auto const file_index = files.add(Path, Size);
    let file_index = files.add(Path, Size as u64);
//|     EXPECT_EQ(tr_file_index_t{ 0U }, file_index);
    EXPECT_EQ!(0 as tr_file_index_t, file_index);
//|     EXPECT_EQ(size_t{ 1U }, files.file_count());
    EXPECT_EQ!(1usize, files.file_count());
//|     EXPECT_EQ(Size, files.file_size(file_index));
    EXPECT_EQ!(Size as u64, files.file_size(file_index));
//|     EXPECT_EQ(Path, files.path(file_index));
    EXPECT_EQ!(Path, files.path(file_index));
//|     EXPECT_FALSE(std::empty(files));
    EXPECT_FALSE!(files.empty());
//| }
});
//|
//| TEST_F(TorrentFilesTest, setPath)
//| {
TEST_F!(TorrentFilesTest, setPath, |this| {
//|     auto constexpr Path1 = "/hello/world"sv;
    const Path1: &[u8] = sv!("/hello/world");
//|     auto constexpr Path2 = "/hello/there"sv;
    const Path2: &[u8] = sv!("/hello/there");
//|     auto constexpr Size = size_t{ 2048 };
    const Size: usize = 2048;
//|
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     auto const file_index = files.add(Path1, Size);
    let file_index = files.add(Path1, Size as u64);
//|     EXPECT_EQ(Path1, files.path(file_index));
    EXPECT_EQ!(Path1, files.path(file_index));
//|     EXPECT_EQ(Size, files.file_size(file_index));
    EXPECT_EQ!(Size as u64, files.file_size(file_index));
//|
//|     files.set_path(file_index, Path2);
    files.set_path(file_index, Path2);
//|     EXPECT_EQ(Path2, files.path(file_index));
    EXPECT_EQ!(Path2, files.path(file_index));
//|     EXPECT_EQ(Size, files.file_size(file_index));
    EXPECT_EQ!(Size as u64, files.file_size(file_index));
//| }
});
//|
//| TEST_F(TorrentFilesTest, clear)
//| {
TEST_F!(TorrentFilesTest, clear, |this| {
//|     auto constexpr Path1 = "/hello/world"sv;
    const Path1: &[u8] = sv!("/hello/world");
//|     auto constexpr Path2 = "/hello/there"sv;
    const Path2: &[u8] = sv!("/hello/there");
//|     auto constexpr Size = size_t{ 2048 };
    const Size: usize = 2048;
//|
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     files.add(Path1, Size);
    files.add(Path1, Size as u64);
//|     EXPECT_EQ(size_t{ 1U }, files.file_count());
    EXPECT_EQ!(1usize, files.file_count());
//|     files.add(Path2, Size);
    files.add(Path2, Size as u64);
//|     EXPECT_EQ(size_t{ 2U }, files.file_count());
    EXPECT_EQ!(2usize, files.file_count());
//|
//|     files.clear();
    files.clear();
//|     EXPECT_TRUE(std::empty(files));
    EXPECT_TRUE!(files.empty());
//|     EXPECT_EQ(size_t{ 0U }, files.file_count());
    EXPECT_EQ!(0usize, files.file_count());
//| }
});
//|
//| TEST_F(TorrentFilesTest, find)
//| {
TEST_F!(TorrentFilesTest, find, |this| {
//|     static auto constexpr Contents = "hello"sv;
    const Contents: &[u8] = sv!("hello");
//|     auto const filename = tr_pathbuf{ sandboxDir(), "/first_dir/hello.txt"sv };
    let filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/first_dir/hello.txt")));
//|     createFileWithContents(std::string{ filename }, std::data(Contents), std::size(Contents));
    SandboxedTest::createFileWithContents(filename.sv(), Contents.as_ptr() as *const c_void, Contents.len());
//|
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     auto const file_index = files.add("first_dir/hello.txt", 1024);
    let file_index = files.add(b"first_dir/hello.txt", 1024);
//|
//|     auto const search_path_1 = tr_pathbuf{ sandboxDir() };
    let search_path_1 = tr_pathbuf::new__2((&this.base.sandboxDir(),));
//|     auto const search_path_2 = tr_pathbuf{ "/tmp"sv };
    let search_path_2 = tr_pathbuf::new__2((sv!("/tmp"),));
//|
//|     auto search_path = std::vector<std::string_view>{ search_path_1.sv(), search_path_2.sv() };
    let mut search_path: Vec<&[u8]> = vec![search_path_1.sv(), search_path_2.sv()];
//|     auto found = files.find(file_index, std::data(search_path), std::size(search_path));
    let mut found = files.find(file_index, &search_path);
//|     EXPECT_TRUE(found.has_value());
    EXPECT_TRUE!(found.is_some());
//|     assert(found.has_value());
    debug_assert!(found.is_some());
//|     EXPECT_EQ(filename, found->filename());
    EXPECT_EQ!(filename, *found.as_ref().unwrap().filename());
//|
//|     // same search, but with the search paths reversed
//|     search_path = std::vector<std::string_view>{ search_path_2.sv(), search_path_1.sv() };
    search_path = vec![search_path_2.sv(), search_path_1.sv()];
//|     found = files.find(file_index, std::data(search_path), std::size(search_path));
    found = files.find(file_index, &search_path);
//|     EXPECT_TRUE(found.has_value());
    EXPECT_TRUE!(found.is_some());
//|     assert(found.has_value());
    debug_assert!(found.is_some());
//|     EXPECT_EQ(filename, found->filename());
    EXPECT_EQ!(filename, *found.as_ref().unwrap().filename());
//|
//|     // now make it an incomplete file
//|     auto const partial_filename = tr_pathbuf{ filename, tr_torrent_files::PartialFileSuffix };
    let partial_filename = tr_pathbuf::new__2((&filename, tr_torrent_files::PartialFileSuffix));
//|     EXPECT_TRUE(tr_sys_path_rename(filename, partial_filename));
    EXPECT_TRUE!(tr_sys_path_rename__2(&filename, &partial_filename, None));
//|     search_path = std::vector<std::string_view>{ search_path_1.sv(), search_path_2.sv() };
    search_path = vec![search_path_1.sv(), search_path_2.sv()];
//|     found = files.find(file_index, std::data(search_path), std::size(search_path));
    found = files.find(file_index, &search_path);
//|     EXPECT_TRUE(found.has_value());
    EXPECT_TRUE!(found.is_some());
//|     assert(found.has_value());
    debug_assert!(found.is_some());
//|     EXPECT_EQ(partial_filename, found->filename());
    EXPECT_EQ!(partial_filename, *found.as_ref().unwrap().filename());
//|
//|     // same search, but with the search paths reversed
//|     search_path = std::vector<std::string_view>{ search_path_2.sv(), search_path_1.sv() };
    search_path = vec![search_path_2.sv(), search_path_1.sv()];
//|     found = files.find(file_index, std::data(search_path), std::size(search_path));
    found = files.find(file_index, &search_path);
//|     EXPECT_TRUE(found.has_value());
    EXPECT_TRUE!(found.is_some());
//|     assert(found.has_value());
    debug_assert!(found.is_some());
//|     EXPECT_EQ(partial_filename, found->filename());
    EXPECT_EQ!(partial_filename, *found.as_ref().unwrap().filename());
//|
//|     // what about if we look for a file that does not exist
//|     EXPECT_TRUE(tr_sys_path_remove(partial_filename));
    EXPECT_TRUE!(tr_sys_path_remove__2(&partial_filename, None));
//|     EXPECT_FALSE(files.find(file_index, std::data(search_path), std::size(search_path)));
    EXPECT_FALSE!(files.find(file_index, &search_path).is_some());
//| }
});
//|
//| TEST_F(TorrentFilesTest, hasAnyLocalData)
//| {
TEST_F!(TorrentFilesTest, hasAnyLocalData, |this| {
//|     static auto constexpr Contents = "hello"sv;
    const Contents: &[u8] = sv!("hello");
//|     auto const filename = tr_pathbuf{ sandboxDir(), "/first_dir/hello.txt"sv };
    let filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/first_dir/hello.txt")));
//|     createFileWithContents(std::string{ filename }, std::data(Contents), std::size(Contents));
    SandboxedTest::createFileWithContents(filename.sv(), Contents.as_ptr() as *const c_void, Contents.len());
//|
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     files.add("first_dir/hello.txt", 1024);
    files.add(b"first_dir/hello.txt", 1024);
//|
//|     auto const search_path_1 = tr_pathbuf{ sandboxDir() };
    let search_path_1 = tr_pathbuf::new__2((&this.base.sandboxDir(),));
//|     auto const search_path_2 = tr_pathbuf{ "/tmp"sv };
    let search_path_2 = tr_pathbuf::new__2((sv!("/tmp"),));
//|
//|     auto search_path = std::vector<std::string_view>{ search_path_1.sv(), search_path_2.sv() };
    let search_path: Vec<&[u8]> = vec![search_path_1.sv(), search_path_2.sv()];
//|     EXPECT_TRUE(files.has_any_local_data(std::data(search_path), 2U));
    EXPECT_TRUE!(files.has_any_local_data(&search_path[..2]));
//|     EXPECT_TRUE(files.has_any_local_data(std::data(search_path), 1U));
    EXPECT_TRUE!(files.has_any_local_data(&search_path[..1]));
//|     EXPECT_FALSE(files.has_any_local_data(std::data(search_path) + 1, 1U));
    EXPECT_FALSE!(files.has_any_local_data(&search_path[1..2]));
//|     EXPECT_FALSE(files.has_any_local_data(std::data(search_path), 0U));
    EXPECT_FALSE!(files.has_any_local_data(&search_path[..0]));
//| }
});
//|
//| TEST_F(TorrentFilesTest, mimeType)
//| {
TEST_F!(TorrentFilesTest, mimeType, |this| {
//|     auto const filename = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, "/alice_in_wonderland_librivox_archive.torrent"sv };
    let filename = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), sv!("/alice_in_wonderland_librivox_archive.torrent")));
//|     auto metainfo = tr_torrent_metainfo{};
    let mut metainfo = tr_torrent_metainfo::new();
//|     EXPECT_TRUE(metainfo.parse_torrent_file(filename));
    EXPECT_TRUE!(metainfo.parse_torrent_file(filename.operator_string_view(), None, None));
//|     EXPECT_EQ("audio/mpeg"sv, metainfo.files().primary_mime_type());
    EXPECT_EQ!(sv!("audio/mpeg"), metainfo.files().primary_mime_type());
//| }
});
//|
//| TEST_F(TorrentFilesTest, mimeTypeVideoMp4)
//| {
TEST_F!(TorrentFilesTest, mimeTypeVideoMp4, |this| {
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     files.add("name/name.mp4"sv, 4'500'000'000U);
    files.add(sv!("name/name.mp4"), 4_500_000_000);
//|     files.add("name/name.info"sv, 2048U);
    files.add(sv!("name/name.info"), 2048);
//|     files.add("name/SHA512sum"sv, 139U);
    files.add(sv!("name/SHA512sum"), 139);
//|     EXPECT_EQ("video/mp4"sv, files.primary_mime_type());
    EXPECT_EQ!(sv!("video/mp4"), files.primary_mime_type());
//| }
});
//|
//| TEST_F(TorrentFilesTest, isSubpathPortable)
//| {
TEST_F!(TorrentFilesTest, isSubpathPortable, |this| {
//|     static auto constexpr NotWin32 = TR_IF_WIN32(false, true);
    const NotWin32: bool = true;
//|
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, bool>, 18>{ {
//|         // never portable
//|         { ".", false },
//|         { "..", false },
//|
//|         // don't end with periods
//|         { "foo.", NotWin32 },
//|         { "foo..", NotWin32 },
//|
//|         // don't begin or end with whitespace
//|         { " foo ", NotWin32 },
//|         { " foo", NotWin32 },
//|         { "foo ", NotWin32 },
//|
//|         // reserved names
//|         { "COM1", NotWin32 },
//|         { "COM1.txt", NotWin32 },
//|         { "Com1", NotWin32 },
//|         { "com1", NotWin32 },
//|
//|         // reserved characters
//|         { "hell:o.txt", NotWin32 },
//|         { "hell\to.txt", NotWin32 },
//|
//|         // everything else
//|         { ".foo", true },
//|         { "com99.txt", true },
//|         { "foo", true },
//|         { "hello.txt", true },
//|         { "hello#.txt", true },
//|     } };
    const Tests: [(&[u8], bool); 18] = [
        (b".", false),
        (b"..", false),
        (b"foo.", NotWin32),
        (b"foo..", NotWin32),
        (b" foo ", NotWin32),
        (b" foo", NotWin32),
        (b"foo ", NotWin32),
        (b"COM1", NotWin32),
        (b"COM1.txt", NotWin32),
        (b"Com1", NotWin32),
        (b"com1", NotWin32),
        (b"hell:o.txt", NotWin32),
        (b"hell\to.txt", NotWin32),
        (b".foo", true),
        (b"com99.txt", true),
        (b"foo", true),
        (b"hello.txt", true),
        (b"hello#.txt", true),
    ];
//|
//|     for (auto const& [subpath, expected] : Tests)
//|     {
    for &(subpath, expected) in Tests.iter() {
//|         EXPECT_EQ(expected, tr_torrent_files::is_subpath_sanitized(subpath)) << " subpath " << subpath;
        EXPECT_EQ!(expected, tr_torrent_files::is_subpath_sanitized(subpath, true); " subpath ", B(subpath));
//|     }
    }
//| }
});

// BUG-30 regression (UB-torrent_files-002): an empty path must leave append_me untouched.
#[test]
fn bug30_sanitize_subpath_empty_path_keeps_append_me() {
    let mut a = tr_pathbuf::new__2((sv!("abc"),));
    tr_torrent_files::sanitize_subpath(b"", &mut a, false);
    assert_eq!(sv!("abc"), a.sv());
    let mut b = tr_pathbuf::new__2((sv!(""),));
    tr_torrent_files::sanitize_subpath(b"a/b", &mut b, false);
    assert_eq!(sv!("a/b"), b.sv());
}

// BUG-30 regression (UB-torrent_files-001): the move trace names the destination.
#[test]
fn bug30_move_trace_names_destination() {
    use crate::log::{tr_logGetLevel, tr_logGetQueue_vec, tr_logSetLevel, tr_logSetQueueEnabled, TR_LOG_TRACE};
    let base = std::env::temp_dir().join(format!("bug30-mv-{}", std::process::id()));
    let (old, new) = (base.join("old"), base.join("new"));
    std::fs::create_dir_all(old.join("d")).unwrap();
    std::fs::write(old.join("d/f.txt"), b"hi").unwrap();
    let mut files = tr_torrent_files::new();
    files.add(b"d/f.txt", 2);
    let old_b = old.as_os_str().as_encoded_bytes().to_vec();
    let new_b = new.as_os_str().as_encoded_bytes().to_vec();
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-69] log level/queue are process-global
    let old_level = tr_logGetLevel();
    tr_logSetLevel(TR_LOG_TRACE);
    tr_logSetQueueEnabled(true);
    let name = b"bug30-unique-name";
    assert!(files.r#move(&old_b, &new_b, name, None));
    let mut found = false;
    for m in tr_logGetQueue_vec() {
        if m.name == name {
            let msg = String::from_utf8_lossy(&m.message).into_owned();
            if msg.starts_with("Moving file #0 from '") {
                found = msg.contains(new.to_str().unwrap());
            }
        }
    }
    tr_logSetQueueEnabled(false);
    tr_logSetLevel(old_level);
    assert!(found, "move trace must name the destination");
    let _ = std::fs::remove_dir_all(&base);
}

// PORT-01: per-mime sums are u64; sums above 2^32 pick the right mime type.
#[test]
fn port01_primary_mime_type_sums_above_4gib() {
    use crate::utils::tr_get_mime_type_for_filename;
    const GIB: u64 = 1 << 30;
    let mut files = tr_torrent_files::new();
    files.add(b"a/one.txt", 3 * GIB);
    files.add(b"a/two.txt", 3 * GIB);
    files.add(b"a/movie.mkv", 5 * GIB);
    let txt = tr_get_mime_type_for_filename(b"one.txt");
    let mkv = tr_get_mime_type_for_filename(b"movie.mkv");
    assert_ne!(txt, mkv);
    // text sums to 6 GiB (above 2^32), video to 5 GiB: text wins
    assert_eq!(files.primary_mime_type(), txt);
    // a 4 GiB + 4 GiB sum would wrap to 0 in 32 bits and lose against a small file
    let mut files = tr_torrent_files::new();
    files.add(b"x/a.txt", 4 * GIB);
    files.add(b"x/b.txt", 4 * GIB);
    files.add(b"x/c.mkv", 1 << 20);
    assert_eq!(files.primary_mime_type(), txt);
}

// UNS-11 golden test (Rust-only): move() carries the data over and leaves the old (empty) directory in place
// (pins the path through the remove_empty_directories callback that tr_torrent_files::move hands to remove()).
#[test]
fn uns11_move_carries_data_over() {
    let base = std::env::temp_dir().join(format!("uns11-mv-{}", std::process::id()));
    let (old, new) = (base.join("old"), base.join("new"));
    std::fs::create_dir_all(old.join("d")).unwrap();
    std::fs::write(old.join("d/f.txt"), b"hi").unwrap();
    let mut files = tr_torrent_files::new();
    files.add(b"d/f.txt", 2);
    let old_b = old.as_os_str().as_encoded_bytes().to_vec();
    let new_b = new.as_os_str().as_encoded_bytes().to_vec();
    assert!(files.r#move(&old_b, &new_b, b"uns11-name", None));
    assert_eq!(std::fs::read(new.join("d/f.txt")).unwrap(), b"hi");
    assert!(!old.join("d/f.txt").exists());
    let leftover = old.join("d").exists();
    let _ = std::fs::remove_dir_all(&base);
    assert!(leftover, "behaviour pinned from the base: the (now empty) old directory d is left in place");
}
