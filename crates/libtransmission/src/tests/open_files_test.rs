use crate::*;
//@ upstream: tests/libtransmission/open-files-test.cc
//| // This file copyright Transmission authors and contributors.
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
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
use std::ffi::c_void;
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/open-files.h>
use crate::open_files::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| using OpenFilesTest = libtransmission::test::SessionTest;
pub type OpenFilesTest = SessionTest;
//|
//| static auto constexpr PreallocateFull = tr_open_files::Preallocation::Full;
const PreallocateFull: tr_open_files__Preallocation = tr_open_files__Preallocation::Full;
//|
//| TEST_F(OpenFilesTest, getCachedFailsIfNotCached)
//| {
TEST_F!(OpenFilesTest, getCachedFailsIfNotCached, |this| {
//|     auto const fd = session_->openFiles().get(0, 0, false);
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let fd = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
//|     EXPECT_FALSE(fd);
EXPECT_FALSE!(fd.is_some());
//| }
});
//|
//| TEST_F(OpenFilesTest, getOpensIfNotCached)
//| {
TEST_F!(OpenFilesTest, getOpensIfNotCached, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|
//|     // confirm that it's not pre-cached
//|     EXPECT_FALSE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_FALSE!(cached.is_some());
//|
//|     // confirm that we can cache the file
//|     auto fd = session_->openFiles().get(0, 0, false, filename, PreallocateFull, std::size(Contents));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut fd = unsafe { (*this.session_).openFiles() }.get__2(0, 0, false, filename.sv(), PreallocateFull, Contents.len() as u64);
//|     EXPECT_TRUE(fd.has_value());
EXPECT_TRUE!(fd.is_some());
//|     assert(fd.has_value());
debug_assert!(fd.is_some());
//|     EXPECT_NE(TR_BAD_SYS_FILE, *fd);
EXPECT_NE!(TR_BAD_SYS_FILE, fd.unwrap());
//|
//|     // test the file contents to confirm that fd points to the right file
//|     auto buf = std::array<char, std::size(Contents) + 1>{};
let mut buf: [u8; Contents.len() + 1] = [0; Contents.len() + 1];
//|     auto bytes_read = uint64_t{};
let mut bytes_read: u64 = 0;
//|     EXPECT_TRUE(tr_sys_file_read_at(*fd, std::data(buf), std::size(Contents), 0, &bytes_read));
EXPECT_TRUE!(tr_sys_file_read_at(fd.unwrap(), buf.as_mut_ptr() as *mut c_void, Contents.len() as u64, 0, Some(&mut bytes_read), None));
//|     auto const contents = std::string_view{ std::data(buf), static_cast<size_t>(bytes_read) };
let contents: &[u8] = &buf[..bytes_read as usize];
//|     EXPECT_EQ(Contents, contents);
EXPECT_EQ!(Contents, contents);
//| }
});
//|
//| TEST_F(OpenFilesTest, getCacheSucceedsIfCached)
//| {
TEST_F!(OpenFilesTest, getCacheSucceedsIfCached, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|
//|     EXPECT_FALSE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_FALSE!(cached.is_some());
//|     EXPECT_TRUE(session_->openFiles().get(0, 0, false, filename, PreallocateFull, std::size(Contents)));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get__2(0, 0, false, filename.sv(), PreallocateFull, Contents.len() as u64);
EXPECT_TRUE!(cached.is_some());
//|     EXPECT_TRUE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_TRUE!(cached.is_some());
//| }
});
//|
//| TEST_F(OpenFilesTest, getCachedReturnsTheSameFd)
//| {
TEST_F!(OpenFilesTest, getCachedReturnsTheSameFd, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|
//|     EXPECT_FALSE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_FALSE!(cached.is_some());
//|     auto const fd1 = session_->openFiles().get(0, 0, false, filename, PreallocateFull, std::size(Contents));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let fd1 = unsafe { (*this.session_).openFiles() }.get__2(0, 0, false, filename.sv(), PreallocateFull, Contents.len() as u64);
//|     auto const fd2 = session_->openFiles().get(0, 0, false);
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let fd2 = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
//|     EXPECT_TRUE(fd1.has_value());
EXPECT_TRUE!(fd1.is_some());
//|     EXPECT_TRUE(fd2.has_value());
EXPECT_TRUE!(fd2.is_some());
//|     assert(fd1.has_value());
debug_assert!(fd1.is_some());
//|     assert(fd2.has_value());
debug_assert!(fd2.is_some());
//|     EXPECT_EQ(*fd1, *fd2);
EXPECT_EQ!(fd1.unwrap(), fd2.unwrap());
//| }
});
//|
//| TEST_F(OpenFilesTest, getCachedFailsIfWrongPermissions)
//| {
TEST_F!(OpenFilesTest, getCachedFailsIfWrongPermissions, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|
//|     // cache it in ro mode
//|     EXPECT_FALSE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_FALSE!(cached.is_some());
//|     EXPECT_TRUE(session_->openFiles().get(0, 0, false, filename, PreallocateFull, std::size(Contents)));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get__2(0, 0, false, filename.sv(), PreallocateFull, Contents.len() as u64);
EXPECT_TRUE!(cached.is_some());
//|
//|     // now try to get it in r/w mode
//|     EXPECT_TRUE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_TRUE!(cached.is_some());
//|     EXPECT_FALSE(session_->openFiles().get(0, 0, true));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, true);
EXPECT_FALSE!(cached.is_some());
//| }
});
//|
//| TEST_F(OpenFilesTest, opensInReadOnlyUnlessWritableIsRequested)
//| {
TEST_F!(OpenFilesTest, opensInReadOnlyUnlessWritableIsRequested, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|
//|     // cache a file read-only mode
//|     auto fd = session_->openFiles().get(0, 0, false, filename, PreallocateFull, std::size(Contents));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut fd = unsafe { (*this.session_).openFiles() }.get__2(0, 0, false, filename.sv(), PreallocateFull, Contents.len() as u64);
//|     EXPECT_TRUE(fd.has_value());
EXPECT_TRUE!(fd.is_some());
//|     assert(fd.has_value());
debug_assert!(fd.is_some());
//|
//|     // confirm that writing to it fails
//|     auto error = tr_error{};
let mut error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_file_write(*fd, std::data(Contents), std::size(Contents), nullptr, &error));
EXPECT_FALSE!(tr_sys_file_write(fd.unwrap(), Contents.as_ptr() as *const c_void, Contents.len() as u64, None, Some(&mut error)));
//|     EXPECT_TRUE(error);
EXPECT_TRUE!(error.operator_bool());
//| }
});
//|
//| TEST_F(OpenFilesTest, createsMissingFileIfWriteRequested)
//| {
TEST_F!(OpenFilesTest, createsMissingFileIfWriteRequested, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     EXPECT_FALSE(tr_sys_path_exists(filename));
EXPECT_FALSE!(tr_sys_path_exists__2(&filename, None));
//|
//|     auto fd = session_->openFiles().get(0, 0, false);
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let mut fd = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
//|     EXPECT_FALSE(fd);
EXPECT_FALSE!(fd.is_some());
//|     EXPECT_FALSE(tr_sys_path_exists(filename));
EXPECT_FALSE!(tr_sys_path_exists__2(&filename, None));
//|
//|     fd = session_->openFiles().get(0, 0, true, filename, PreallocateFull, std::size(Contents));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
fd = unsafe { (*this.session_).openFiles() }.get__2(0, 0, true, filename.sv(), PreallocateFull, Contents.len() as u64);
//|     EXPECT_TRUE(fd.has_value());
EXPECT_TRUE!(fd.is_some());
//|     assert(fd.has_value());
debug_assert!(fd.is_some());
//|     EXPECT_NE(TR_BAD_SYS_FILE, *fd);
EXPECT_NE!(TR_BAD_SYS_FILE, fd.unwrap());
//|     EXPECT_TRUE(tr_sys_path_exists(filename));
EXPECT_TRUE!(tr_sys_path_exists__2(&filename, None));
//| }
});
//|
//| TEST_F(OpenFilesTest, closeFileClosesTheFile)
//| {
TEST_F!(OpenFilesTest, closeFileClosesTheFile, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     auto filename = tr_pathbuf{ sandboxDir(), "/test-file.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|
//|     // cache a file read-only mode
//|     EXPECT_TRUE(session_->openFiles().get(0, 0, false, filename, PreallocateFull, std::size(Contents)));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get__2(0, 0, false, filename.sv(), PreallocateFull, Contents.len() as u64);
EXPECT_TRUE!(cached.is_some());
//|     EXPECT_TRUE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_TRUE!(cached.is_some());
//|
//|     // close the file
//|     session_->openFiles().close_file(0, 0);
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
unsafe { (*this.session_).openFiles() }.close_file(0, 0);
//|
//|     // confirm that its fd is no longer cached
//|     EXPECT_FALSE(session_->openFiles().get(0, 0, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(0, 0, false);
EXPECT_FALSE!(cached.is_some());
//| }
});
//|
//| TEST_F(OpenFilesTest, closeTorrentClosesTheTorrentFiles)
//| {
TEST_F!(OpenFilesTest, closeTorrentClosesTheTorrentFiles, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     static auto constexpr TorId = tr_torrent_id_t{ 0 };
const TorId: tr_torrent_id_t = 0;
//|
//|     auto filename = tr_pathbuf{ sandboxDir(), "/a.txt" };
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/a.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|     EXPECT_TRUE(session_->openFiles().get(TorId, 1, false, filename, PreallocateFull, std::size(Contents)));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get__2(TorId, 1, false, filename.sv(), PreallocateFull, Contents.len() as u64);
EXPECT_TRUE!(cached.is_some());
//|
//|     filename.assign(sandboxDir(), "/b.txt");
filename.assign((&this.base.sandboxDir(), sv!("/b.txt")));
//|     createFileWithContents(filename, Contents);
SandboxedTest::createFileWithContents__2(filename.sv(), Contents);
//|     EXPECT_TRUE(session_->openFiles().get(TorId, 3, false, filename, PreallocateFull, std::size(Contents)));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get__2(TorId, 3, false, filename.sv(), PreallocateFull, Contents.len() as u64);
EXPECT_TRUE!(cached.is_some());
//|
//|     // confirm that closing a different torrent does not affect these files
//|     session_->openFiles().close_torrent(TorId + 1);
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
unsafe { (*this.session_).openFiles() }.close_torrent(TorId + 1);
//|     EXPECT_TRUE(session_->openFiles().get(TorId, 1, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(TorId, 1, false);
EXPECT_TRUE!(cached.is_some());
//|     EXPECT_TRUE(session_->openFiles().get(TorId, 3, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(TorId, 3, false);
EXPECT_TRUE!(cached.is_some());
//|
//|     // confirm that closing this torrent closes and uncaches the files
//|     session_->openFiles().close_torrent(TorId);
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
unsafe { (*this.session_).openFiles() }.close_torrent(TorId);
//|     EXPECT_FALSE(session_->openFiles().get(TorId, 1, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(TorId, 1, false);
EXPECT_FALSE!(cached.is_some());
//|     EXPECT_FALSE(session_->openFiles().get(TorId, 3, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get(TorId, 3, false);
EXPECT_FALSE!(cached.is_some());
//| }
});
//|
//| TEST_F(OpenFilesTest, closesLeastRecentlyUsedFile)
//| {
TEST_F!(OpenFilesTest, closesLeastRecentlyUsedFile, |this| {
//|     static auto constexpr Contents = "Hello, World!\n"sv;
const Contents: &[u8] = sv!("Hello, World!\n");
//|     static auto constexpr TorId = tr_torrent_id_t{ 0 };
const TorId: tr_torrent_id_t = 0;
//|     static auto constexpr LargerThanCacheLimit = 100;
const LargerThanCacheLimit: i32 = 100;
//|
//|     // Walk through a number of files. Confirm that they all succeed
//|     // even when the number exhausts the cache size, and newer files
//|     // supplant older ones.
//|     for (int i = 0; i < LargerThanCacheLimit; ++i)
//|     {
{
let mut i: i32 = 0;
while i < LargerThanCacheLimit {
//|         auto filename = tr_pathbuf{ sandboxDir(), fmt::format("/file-{:d}.txt"sv, i) };
// [deviation: open_files_test.001]
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), &bformat!("/file-{}.txt", i)));
//|         EXPECT_TRUE(session_->openFiles().get(TorId, i, true, filename, PreallocateFull, std::size(Contents)));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
let cached = unsafe { (*this.session_).openFiles() }.get__2(TorId, i as usize, true, filename.sv(), PreallocateFull, Contents.len() as u64);
EXPECT_TRUE!(cached.is_some());
//|     }
i += 1;
}
}
//|
//|     // Do a lookup-only for the files again *in the same order*. By following the
//|     // order, the first files we check will be the oldest from the last pass and
//|     // should have aged out. So we should have a nonzero number of failures; but
//|     // once we get a success, all the remaining should also succeed.
//|     auto results = std::array<bool, LargerThanCacheLimit>{};
let mut results = [false; LargerThanCacheLimit as usize];
//|     auto sorted = std::array<bool, LargerThanCacheLimit>{};
let mut sorted = [false; LargerThanCacheLimit as usize];
//|     for (int i = 0; i < LargerThanCacheLimit; ++i)
//|     {
{
let mut i: i32 = 0;
while i < LargerThanCacheLimit {
//|         auto filename = tr_pathbuf{ sandboxDir(), fmt::format("/file-{:d}.txt"sv, i) };
// [deviation: open_files_test.002]
let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), &bformat!("/file-{}.txt", i)));
//|         results[i] = static_cast<bool>(session_->openFiles().get(TorId, i, false));
// SAFETY: this.session_ is the session opened in SetUp, which stays alive until TearDown
results[i as usize] = unsafe { (*this.session_).openFiles() }.get(TorId, i as usize, false).is_some();
//|     }
i += 1;
}
}
//|     sorted = results;
sorted = results;
//|     std::sort(std::begin(sorted), std::end(sorted));
sorted.sort_unstable_by(|a, b| a.cmp(b));
//|     EXPECT_EQ(sorted, results);
EXPECT_EQ!(sorted, results);
//|     EXPECT_GT(std::count(std::begin(results), std::end(results), true), 0);
EXPECT_GT!(results.iter().filter(|e| **e == true).count(), 0);
//| }
});
