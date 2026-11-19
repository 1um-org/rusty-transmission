use crate::*;
use std::os::unix::ffi::OsStrExt;
//@ upstream: tests/libtransmission/file-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cassert>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdio> // stderr
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstring>
use libc;
use std::ffi::{c_char, c_void};
//| #include <ctime> // time()
// [no-equivalent: #include of C/C++ standard library]
//| #include <ostream>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #include <sys/stat.h>
// [no-equivalent: already imported]
//| #include <unistd.h>
// [no-equivalent: already imported]
//| #else
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| #if !defined(__OpenBSD__)
// [no-equivalent: preprocessor directive]
//| #define HAVE_UNIFIED_BUFFER_CACHE
// [no-equivalent: preprocessor directive]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #define NATIVE_PATH_SEP "/"
pub const NATIVE_PATH_SEP: &[u8] = b"/";
//| #else
// [no-equivalent-block: out-of-scope platform]
//| #define NATIVE_PATH_SEP "\\"
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class FileTest : public SessionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     auto createTestDir(std::string const& child_name)
//|     {
impl FileTest {
    pub(crate) fn createTestDir(&mut self, child_name: &[u8]) -> tr_pathbuf {
//|         auto test_dir = tr_pathbuf{ session_->configDir(), '/', child_name };
        // SAFETY: session_ is set by SessionTest::SetUp and stays valid for the whole test body.
        let mut test_dir = tr_pathbuf::new__2((unsafe { &*self.base.session_ }.configDir(), &b'/', child_name));
//|         tr_sys_dir_create(test_dir, 0, 0777);
        tr_sys_dir_create__2(&test_dir, 0, 0o777, None);
//|         return test_dir;
        return test_dir;
//|     }
    }
}
//|
//|     static bool createSymlink(char const* dst_path, char const* src_path, [[maybe_unused]] bool dst_is_dir)
//|     {
impl FileTest {
    pub(crate) fn createSymlink(dst_path: *const c_char, src_path: *const c_char, dst_is_dir: bool) -> bool {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|         return symlink(src_path, dst_path) != -1;
        // SAFETY: src_path and dst_path are NUL-terminated strings, as the callers pass them.
        let (src, dst) = unsafe { (std::ffi::CStr::from_ptr(src_path), std::ffi::CStr::from_ptr(dst_path)) };
        return std::os::unix::fs::symlink(std::ffi::OsStr::from_bytes(src.to_bytes()), std::ffi::OsStr::from_bytes(dst.to_bytes())).is_ok();
//| #else
// [no-equivalent-block: out-of-scope platform]
//|         auto const wide_src_path = tr_win32_utf8_to_native(src_path);
//|         auto const wide_dst_path = tr_win32_utf8_to_native(dst_path);
//|         return CreateSymbolicLinkW(
//|                    wide_dst_path.c_str(),
//|                    wide_src_path.c_str(),
//|                    dst_is_dir ? SYMBOLIC_LINK_FLAG_DIRECTORY : 0) != 0U;
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
    }
}
//|
//|     static bool createHardlink(char const* dst_path, char const* src_path)
//|     {
impl FileTest {
    pub(crate) fn createHardlink(dst_path: *const c_char, src_path: *const c_char) -> bool {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|         return link(src_path, dst_path) != -1;
        // SAFETY: src_path and dst_path are NUL-terminated strings, as the callers pass them.
        let (src, dst) = unsafe { (std::ffi::CStr::from_ptr(src_path), std::ffi::CStr::from_ptr(dst_path)) };
        return std::fs::hard_link(std::ffi::OsStr::from_bytes(src.to_bytes()), std::ffi::OsStr::from_bytes(dst.to_bytes())).is_ok();
//| #else
// [no-equivalent-block: out-of-scope platform]
//|         auto const wide_src_path = tr_win32_utf8_to_native(src_path);
//|         auto const wide_dst_path = tr_win32_utf8_to_native(dst_path);
//|         return CreateHardLinkW(wide_dst_path.c_str(), wide_src_path.c_str(), nullptr) != 0;
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
    }
}
//|
//|     static void clearPathInfo(tr_sys_path_info* info)
//|     {
impl FileTest {
    pub(crate) fn clearPathInfo(info: &mut tr_sys_path_info) {
//|         *info = {};
        *info = tr_sys_path_info::new();
//|     }
    }
}
//|
//|     static bool pathContainsNoSymlinks(char const* path)
//|     {
impl FileTest {
    pub(crate) fn pathContainsNoSymlinks(path: *const c_char) -> bool {
//|         char const* p = path;
        let mut p: *const c_char = path;
//|
//|         while (*p != '\0')
//|         {
        // SAFETY: p stays inside the NUL-terminated path, and it is only advanced past a found separator.
        while unsafe { *p != 0 } {
//|             char const* slash_pos = strchr(p, '/');
            // SAFETY: p is a NUL-terminated string inside path.
            let mut slash_pos: *const c_char = unsafe { libc::strchr(p, b'/' as i32) } as *const c_char;
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|             char const* backslash_pos = strchr(p, '\\');
//|
//|             if (slash_pos == nullptr || (backslash_pos != nullptr && backslash_pos < slash_pos))
//|             {
//|                 slash_pos = backslash_pos;
//|             }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|             if (slash_pos == nullptr)
//|             {
            if slash_pos.is_null() {
//|                 slash_pos = p + strlen(p) - 1;
                // SAFETY: *p is not NUL, so strlen(p) is at least 1 and the result is the last byte of path.
                slash_pos = unsafe { p.add(libc::strlen(p)).sub(1) };
//|             }
            }
//|
//|             auto const path_part = std::string{ path, static_cast<size_t>(slash_pos - path + 1) };
            // SAFETY: slash_pos lies in the same NUL-terminated string as path, at or after path.
            let path_part: Vec<u8> = unsafe { shim::slice_from_raw_parts(path as *const u8, (slash_pos.offset_from(path) + 1) as usize) }.to_vec();
//|             auto const info = tr_sys_path_get_info(path_part, TR_SYS_PATH_NO_FOLLOW);
            let info = tr_sys_path_get_info(&path_part, TR_SYS_PATH_NO_FOLLOW.0 as i32, None);
//|             if (!info || (!info->isFile() && !info->isFolder()))
//|             {
            if info.is_none() || (!info.as_ref().unwrap().isFile() && !info.as_ref().unwrap().isFolder()) {
//|                 return false;
                return false;
//|             }
            }
//|
//|             p = slash_pos + 1;
            // SAFETY: slash_pos is inside the path, so slash_pos + 1 is at most its NUL.
            p = unsafe { slash_pos.add(1) };
//|         }
        }
//|
//|         return true;
        return true;
//|     }
    }
}
//|
//|     static bool validatePermissions([[maybe_unused]] char const* path, [[maybe_unused]] unsigned int permissions)
//|     {
impl FileTest {
    pub(crate) fn validatePermissions(path: *const c_char, permissions: u32) -> bool {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|         struct stat sb = {};
        // SAFETY: path is a NUL-terminated string, as the callers pass it.
        let path = unsafe { std::ffi::CStr::from_ptr(path) };
//|         return stat(path, &sb) != -1 && (sb.st_mode & 0777) == permissions;
        return match std::fs::metadata(std::ffi::OsStr::from_bytes(path.to_bytes())) { Ok(m) => (std::os::unix::fs::PermissionsExt::mode(&m.permissions()) & 0o777) == permissions, Err(_) => false };
//| #else
// [no-equivalent-block: out-of-scope platform]
//|         /* No UNIX permissions on Windows */
//|         return true;
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
    }
}
//|
//|     struct XnameTestData
//|     {
//|         std::string_view input;
// [no-equivalent: field; see struct FileTest__XnameTestData below]
//|         std::string_view output;
// [no-equivalent: field; see struct FileTest__XnameTestData below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FileTest__XnameTestData {
    pub input: &'static [u8],
    pub output: &'static [u8],
}
//|
//|     static void testPathXname(
//|         XnameTestData const* data,
//|         size_t data_size,
//|         std::string_view (*func)(std::string_view, tr_error*))
//|     {
impl FileTest {
    pub(crate) fn testPathXname(
        data: *const FileTest__XnameTestData,
        data_size: usize,
        func: for<'a> fn(&'a [u8], Option<&mut tr_error>) -> &'a [u8],
    ) {
//|         for (size_t i = 0; i < data_size; ++i)
//|         {
        { let mut i: usize = 0; while i < data_size {
//|             auto error = tr_error{};
            let mut error = tr_error::new();
//|             auto const& [input, output] = data[i];
            // SAFETY: data points to data_size valid elements, and i is below data_size.
            let (input, output) = unsafe { ((*data.add(i)).input, (*data.add(i)).output) };
//|             auto const name = func(input, &error);
            let name = func(input, Some(&mut error));
//|
//|             if (!std::empty(data[i].output))
//|             {
            if !output.is_empty() {
//|                 EXPECT_NE(""sv, name);
                EXPECT_NE!(sv!(""), name);
//|                 EXPECT_FALSE(error) << error;
                EXPECT_FALSE!(error.operator_bool(); error);
//|                 EXPECT_EQ(output, name) << " in [" << input << ']';
                EXPECT_EQ!(output, name; " in [", shim::B(input), ']');
//|             }
            }
//|             else
//|             {
            else {
//|                 EXPECT_EQ(""sv, name) << " in [" << input << ']';
                EXPECT_EQ!(sv!(""), name; " in [", shim::B(input), ']');
//|                 EXPECT_TRUE(error);
                EXPECT_TRUE!(error.operator_bool());
//|             }
            }
//|         }
            i = i.wrapping_add(1); } }
//|     }
    }
}
//|
//|     static void testDirReadImpl(tr_pathbuf const& path, bool* have1, bool* have2)
//|     {
impl FileTest {
    pub(crate) fn testDirReadImpl(path: &tr_pathbuf, have1: &mut bool, have2: &mut bool) {
//|         *have1 = *have2 = false;
        *have2 = false; *have1 = false;
//|
//|         auto err = tr_error{};
        let mut err = tr_error::new();
//|         auto dd = tr_sys_dir_open(path, &err);
        let mut dd = tr_sys_dir_open(path.sv(), Some(&mut err));
//|         EXPECT_NE(TR_BAD_SYS_DIR, dd);
        EXPECT_NE!(TR_BAD_SYS_DIR, dd);
//|         EXPECT_FALSE(err) << err;
        EXPECT_FALSE!(err.operator_bool(); err);
//|
//|         for (;;)
//|         {
        loop {
//|             char const* name = tr_sys_dir_read_name(dd, &err);
            let mut dd_h = dd;
            let name = tr_sys_dir_read_name(&mut dd_h, Some(&mut err));
//|             if (name == nullptr)
//|             {
            let Some(name) = name else {
//|                 break;
                break;
//|             }
            };
//|
//|             EXPECT_FALSE(err) << err;
            EXPECT_FALSE!(err.operator_bool(); err);
//|
//|             if (strcmp(name, ".") == 0 || strcmp(name, "..") == 0)
//|             {
            if name == c"." || name == c".." {
//|                 continue;
                continue;
//|             }
            }
//|
//|             if (strcmp(name, "a") == 0)
//|             {
            if name == c"a" {
//|                 *have1 = true;
                *have1 = true;
//|             }
            }
//|             else if (strcmp(name, "b") == 0)
//|             {
            else if name == c"b" {
//|                 *have2 = true;
                *have2 = true;
//|             }
            }
//|             else
//|             {
            else {
//|                 FAIL();
                FAIL!();
//|             }
            }
//|         }
        }
//|
//|         EXPECT_FALSE(err) << err;
        EXPECT_FALSE!(err.operator_bool(); err);
//|
//|         EXPECT_TRUE(tr_sys_dir_close(dd, &err));
        EXPECT_TRUE!(tr_sys_dir_close(dd, Some(&mut err)));
//|         EXPECT_FALSE(err) << err;
        EXPECT_FALSE!(err.operator_bool(); err);
//|     }
    }
}
//| };
#[repr(C)]
pub struct FileTest {
    pub base: SessionTest,
}
impl Fixture for FileTest {
    fn __new() -> Self {
        FileTest { base: SessionTest::__new() }
    }
    fn SetUpTestSuite() { SessionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(FileTest, getInfo)
//| {
TEST_F!(FileTest, getInfo, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|
//|     // Can't get info of non-existent file/directory
//|     auto err = tr_error{};
    let mut err = tr_error::new();
//|     auto info = tr_sys_path_get_info(path1, 0, &err);
    let mut info = tr_sys_path_get_info(path1.sv(), 0, Some(&mut err));
//|     EXPECT_FALSE(info.has_value());
    EXPECT_FALSE!(info.is_some());
//|     EXPECT_TRUE(err);
    EXPECT_TRUE!(err.operator_bool());
//|     err = {};
    err = tr_error::new();
//|
//|     auto t = time(nullptr);
    let mut t = shim::time_now();
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|
//|     // Good file info
//|     info = tr_sys_path_get_info(path1, 0, &err);
    info = tr_sys_path_get_info(path1.sv(), 0, Some(&mut err));
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_FALSE(err) << err;
    EXPECT_FALSE!(err.operator_bool(); err);
//|     EXPECT_EQ(TR_SYS_PATH_IS_FILE, info->type);
    EXPECT_EQ!(TR_SYS_PATH_IS_FILE, info.as_ref().unwrap().r#type);
//|     EXPECT_EQ(4U, info->size);
    EXPECT_EQ!(4, info.as_ref().unwrap().size);
//|     EXPECT_GE(info->last_modified_at, t - 1);
    EXPECT_GE!(info.as_ref().unwrap().last_modified_at, t - 1);
//|     EXPECT_LE(info->last_modified_at, time(nullptr) + 1);
    EXPECT_LE!(info.as_ref().unwrap().last_modified_at, shim::time_now() + 1);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     // Good directory info
//|     t = time(nullptr);
    t = shim::time_now();
//|     tr_sys_dir_create(path1, 0, 0777);
    tr_sys_dir_create__2(&path1, 0, 0o777, None);
//|     info = tr_sys_path_get_info(path1, 0, &err);
    info = tr_sys_path_get_info(path1.sv(), 0, Some(&mut err));
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_FALSE(err) << err;
    EXPECT_FALSE!(err.operator_bool(); err);
//|     EXPECT_EQ(TR_SYS_PATH_IS_DIRECTORY, info->type);
    EXPECT_EQ!(TR_SYS_PATH_IS_DIRECTORY, info.as_ref().unwrap().r#type);
//|     EXPECT_NE(uint64_t(-1), info->size);
    EXPECT_NE!((-1i64) as u64, info.as_ref().unwrap().size);
//|     EXPECT_GE(info->last_modified_at, t - 1);
    EXPECT_GE!(info.as_ref().unwrap().last_modified_at, t - 1);
//|     EXPECT_LE(info->last_modified_at, time(nullptr) + 1);
    EXPECT_LE!(info.as_ref().unwrap().last_modified_at, shim::time_now() + 1);
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     if (createSymlink(path1, path2, false))
//|     {
    if FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, false) {
//|         // Can't get info of non-existent file/directory
//|         info = tr_sys_path_get_info(path1, 0, &err);
        info = tr_sys_path_get_info(path1.sv(), 0, Some(&mut err));
//|         EXPECT_FALSE(info.has_value());
        EXPECT_FALSE!(info.is_some());
//|         EXPECT_TRUE(err);
        EXPECT_TRUE!(err.operator_bool());
//|         err = {};
        err = tr_error::new();
//|
//|         t = time(nullptr);
        t = shim::time_now();
//|         createFileWithContents(path2, "test");
        SandboxedTest::createFileWithContents__3(path2.sv(), c"test".as_ptr() as *const c_void);
//|
//|         // Good file info
//|         info = tr_sys_path_get_info(path1, 0, &err);
        info = tr_sys_path_get_info(path1.sv(), 0, Some(&mut err));
//|         EXPECT_TRUE(info.has_value());
        EXPECT_TRUE!(info.is_some());
//|         assert(info.has_value());
        debug_assert!(info.is_some());
//|         EXPECT_FALSE(err) << err;
        EXPECT_FALSE!(err.operator_bool(); err);
//|         EXPECT_EQ(TR_SYS_PATH_IS_FILE, info->type);
        EXPECT_EQ!(TR_SYS_PATH_IS_FILE, info.as_ref().unwrap().r#type);
//|         EXPECT_EQ(4, info->size);
        EXPECT_EQ!(4, info.as_ref().unwrap().size);
//|         EXPECT_GE(info->last_modified_at, t - 1);
        EXPECT_GE!(info.as_ref().unwrap().last_modified_at, t - 1);
//|         EXPECT_LE(info->last_modified_at, time(nullptr) + 1);
        EXPECT_LE!(info.as_ref().unwrap().last_modified_at, shim::time_now() + 1);
//|
//|         // Symlink
//|         info = tr_sys_path_get_info(path1, TR_SYS_PATH_NO_FOLLOW, &err);
        info = tr_sys_path_get_info(path1.sv(), TR_SYS_PATH_NO_FOLLOW.0 as i32, Some(&mut err));
//|         EXPECT_TRUE(info.has_value());
        EXPECT_TRUE!(info.is_some());
//|         assert(info.has_value());
        debug_assert!(info.is_some());
//|         EXPECT_FALSE(err) << err;
        EXPECT_FALSE!(err.operator_bool(); err);
//|         EXPECT_EQ(TR_SYS_PATH_IS_OTHER, info->type);
        EXPECT_EQ!(TR_SYS_PATH_IS_OTHER, info.as_ref().unwrap().r#type);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|
//|         // Good directory info
//|         t = time(nullptr);
        t = shim::time_now();
//|         tr_sys_dir_create(path2, 0, 0777);
        tr_sys_dir_create__2(&path2, 0, 0o777, None);
//|         EXPECT_TRUE(createSymlink(path1, path2, true)); /* Win32: directory and file symlinks differ :( */
        EXPECT_TRUE!(FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, true));
//|         info = tr_sys_path_get_info(path1, 0, &err);
        info = tr_sys_path_get_info(path1.sv(), 0, Some(&mut err));
//|         EXPECT_TRUE(info.has_value());
        EXPECT_TRUE!(info.is_some());
//|         assert(info.has_value());
        debug_assert!(info.is_some());
//|         EXPECT_FALSE(err) << err;
        EXPECT_FALSE!(err.operator_bool(); err);
//|         EXPECT_EQ(TR_SYS_PATH_IS_DIRECTORY, info->type);
        EXPECT_EQ!(TR_SYS_PATH_IS_DIRECTORY, info.as_ref().unwrap().r#type);
//|         EXPECT_NE(uint64_t(-1), info->size);
        EXPECT_NE!((-1i64) as u64, info.as_ref().unwrap().size);
//|         EXPECT_GE(info->last_modified_at, t - 1);
        EXPECT_GE!(info.as_ref().unwrap().last_modified_at, t - 1);
//|         EXPECT_LE(info->last_modified_at, time(nullptr) + 1);
        EXPECT_LE!(info.as_ref().unwrap().last_modified_at, shim::time_now() + 1);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run symlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.001]
        beprint!("WARNING: [{}] unable to run symlink tests\n", "TestBody");
//|     }
    }
//| }
});
//|
//| TEST_F(FileTest, readFile)
//| {
TEST_F!(FileTest, readFile, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path = tr_pathbuf{ test_dir, "/a.txt"sv };
    let path = tr_pathbuf::new__2((&test_dir, sv!("/a.txt")));
//|     auto constexpr Contents = "hello, world!"sv;
    const Contents: &[u8] = sv!("hello, world!");
//|     createFileWithContents(path, Contents);
    SandboxedTest::createFileWithContents__2(path.sv(), Contents);
//|
//|     auto n_read = uint64_t{};
    let mut n_read: u64 = 0;
//|     auto buf = std::array<char, 64>{};
    let mut buf: [u8; 64] = [0; 64];
//|     auto fd = tr_sys_file_open(path, TR_SYS_FILE_READ, 0);
    let mut fd = tr_sys_file_open(path.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0, None);
//|     EXPECT_NE(TR_BAD_SYS_FILE, fd);
    EXPECT_NE!(TR_BAD_SYS_FILE, fd);
//|
//|     // successful read
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_sys_file_read(fd, std::data(buf), std::size(buf), &n_read, &error));
    EXPECT_TRUE!(tr_sys_file_read(fd, &mut buf[..], Some(&mut n_read), Some(&mut error)));
//|     EXPECT_EQ(Contents, std::string_view(std::data(buf), n_read));
    EXPECT_EQ!(Contents, &buf[..n_read as usize]);
//|     EXPECT_EQ(std::size(Contents), n_read);
    EXPECT_EQ!(Contents.len() as u64, n_read);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // successful read_at
//|     auto const offset = 1U;
    let offset: u32 = 1;
//|     EXPECT_TRUE(tr_sys_file_read_at(fd, std::data(buf), std::size(buf), offset, &n_read, &error));
    EXPECT_TRUE!(tr_sys_file_read_at_slice(fd, &mut buf[..], offset as u64, Some(&mut n_read), Some(&mut error)));
//|     auto constexpr Expected = Contents.substr(offset);
    let Expected: &[u8] = &Contents[offset as usize..];
//|     EXPECT_EQ(Expected, std::string_view(std::data(buf), n_read));
    EXPECT_EQ!(Expected, &buf[..n_read as usize]);
//|     EXPECT_EQ(std::size(Expected), n_read);
    EXPECT_EQ!(Expected.len() as u64, n_read);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//| }
});
//|
//| TEST_F(FileTest, pathExists)
//| {
TEST_F!(FileTest, pathExists, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|
//|     // Non-existent file does not exist
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_path_exists(path1, &error));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // Create file and see that it exists
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|     EXPECT_TRUE(tr_sys_path_exists(path1, &error));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     // Create directory and see that it exists
//|     tr_sys_dir_create(path1, 0, 0777);
    tr_sys_dir_create__2(&path1, 0, 0o777, None);
//|     EXPECT_TRUE(tr_sys_path_exists(path1, &error));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     if (createSymlink(path1, path2, false))
//|     {
    if FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, false) {
//|         // Non-existent file does not exist (via symlink)
//|         EXPECT_FALSE(tr_sys_path_exists(path1, &error));
        EXPECT_FALSE!(tr_sys_path_exists__2(&path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         // Create file and see that it exists (via symlink)
//|         createFileWithContents(path2, "test");
        SandboxedTest::createFileWithContents__3(path2.sv(), c"test".as_ptr() as *const c_void);
//|         EXPECT_TRUE(tr_sys_path_exists(path1, &error));
        EXPECT_TRUE!(tr_sys_path_exists__2(&path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|
//|         /* Create directory and see that it exists (via symlink) */
//|         tr_sys_dir_create(path2, 0, 0777);
        tr_sys_dir_create__2(&path2, 0, 0o777, None);
//|         EXPECT_TRUE(createSymlink(path1, path2, true)); /* Win32: directory and file symlinks differ :( */
        EXPECT_TRUE!(FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, true));
//|         EXPECT_TRUE(tr_sys_path_exists(path1, &error));
        EXPECT_TRUE!(tr_sys_path_exists__2(&path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run symlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.002]
        beprint!("WARNING: [{}] unable to run symlink tests\n", "TestBody");
//|     }
    }
//| }
});
//|
//| TEST_F(FileTest, pathIsRelative)
//| {
TEST_F!(FileTest, pathIsRelative, |_this| {
//|     EXPECT_TRUE(tr_sys_path_is_relative(""));
    EXPECT_TRUE!(tr_sys_path_is_relative(sv!("")));
//|     EXPECT_TRUE(tr_sys_path_is_relative("."));
    EXPECT_TRUE!(tr_sys_path_is_relative(sv!(".")));
//|     EXPECT_TRUE(tr_sys_path_is_relative(".."));
    EXPECT_TRUE!(tr_sys_path_is_relative(sv!("..")));
//|     EXPECT_TRUE(tr_sys_path_is_relative("x"));
    EXPECT_TRUE!(tr_sys_path_is_relative(sv!("x")));
//|     EXPECT_TRUE(tr_sys_path_is_relative("\\"));
    EXPECT_TRUE!(tr_sys_path_is_relative(sv!("\\")));
//|     EXPECT_TRUE(tr_sys_path_is_relative(":"));
    EXPECT_TRUE!(tr_sys_path_is_relative(sv!(":")));
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     EXPECT_TRUE(tr_sys_path_is_relative("/"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("\\x"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("/x"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("\\x\\y"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("/x/y"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("C:x"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("C:x\\y"));
//|     EXPECT_TRUE(tr_sys_path_is_relative("C:x/y"));
//|
//|     EXPECT_FALSE(tr_sys_path_is_relative("\\\\"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("//"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("\\\\x"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("//x"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("\\\\x\\y"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("//x/y"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("\\\\.\\x"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("//./x"));
//|
//|     EXPECT_FALSE(tr_sys_path_is_relative("a:"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("a:\\"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("a:/"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("Z:"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("Z:\\"));
//|     EXPECT_FALSE(tr_sys_path_is_relative("Z:/"));
//| #else /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|     EXPECT_FALSE(tr_sys_path_is_relative("/"));
    EXPECT_FALSE!(tr_sys_path_is_relative(sv!("/")));
//|     EXPECT_FALSE(tr_sys_path_is_relative("/x"));
    EXPECT_FALSE!(tr_sys_path_is_relative(sv!("/x")));
//|     EXPECT_FALSE(tr_sys_path_is_relative("/x/y"));
    EXPECT_FALSE!(tr_sys_path_is_relative(sv!("/x/y")));
//|     EXPECT_FALSE(tr_sys_path_is_relative("//x"));
    EXPECT_FALSE!(tr_sys_path_is_relative(sv!("//x")));
//| #endif /* _WIN32 */
// [no-equivalent: preprocessor directive]
//| }
});
//|
//| TEST_F(FileTest, pathIsSame)
//| {
TEST_F!(FileTest, pathIsSame, |this| {
//|     // NOLINTBEGIN(readability-suspicious-call-argument)
//|
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|     auto path3 = tr_pathbuf{ path2, "/c"sv };
    let mut path3 = tr_pathbuf::new__2((&path2, sv!("/c")));
//|
//|     /* Two non-existent files are not the same */
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_path_is_same(path1, path1, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     /* Two same files are the same */
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|     EXPECT_TRUE(tr_sys_path_is_same(path1, path1, &error));
    EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     /* Existent and non-existent files are not the same */
//|     EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(tr_sys_path_is_same(path2, path1, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path2, &path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     /* Two separate files (even with same content) are not the same */
//|     createFileWithContents(path2, "test");
    SandboxedTest::createFileWithContents__3(path2.sv(), c"test".as_ptr() as *const c_void);
//|     EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     /* Two same directories are the same */
//|     tr_sys_dir_create(path1, 0, 0777);
    tr_sys_dir_create__2(&path1, 0, 0o777, None);
//|     EXPECT_TRUE(tr_sys_path_is_same(path1, path1, &error));
    EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     /* File and directory are not the same */
//|     EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(tr_sys_path_is_same(path2, path1, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path2, &path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//|
//|     /* Two separate directories are not the same */
//|     tr_sys_dir_create(path2, 0, 0777);
    tr_sys_dir_create__2(&path2, 0, 0o777, None);
//|     EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//|
//|     if (createSymlink(path1, ".", true))
//|     {
    if FileTest::createSymlink(path1.operator_auto() as *const c_char, c".".as_ptr() as *const c_char, true) {
//|         /* Directory and symlink pointing to it are the same */
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, test_dir.data(), &error));
        EXPECT_TRUE!(tr_sys_path_is_same(path1.operator_auto() as *const c_char, test_dir.c_str() as *const c_char, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_TRUE(tr_sys_path_is_same(test_dir.data(), path1, &error));
        EXPECT_TRUE!(tr_sys_path_is_same(test_dir.c_str() as *const c_char, path1.operator_auto() as *const c_char, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         /* Non-existent file and symlink are not the same */
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path2, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path2, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         /* Symlinks pointing to different directories are not the same */
//|         createSymlink(path2, "..", true);
        FileTest::createSymlink(path2.operator_auto() as *const c_char, c"..".as_ptr() as *const c_char, true);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path2, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path2, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|
//|         /* Symlinks pointing to same directory are the same */
//|         createSymlink(path2, ".", true);
        FileTest::createSymlink(path2.operator_auto() as *const c_char, c".".as_ptr() as *const c_char, true);
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path2, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|
//|         /* Directory and symlink pointing to another directory are not the same */
//|         tr_sys_dir_create(path2, 0, 0777);
        tr_sys_dir_create__2(&path2, 0, 0o777, None);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path2, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path2, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         /* Symlinks pointing to same directory are the same */
//|         createSymlink(path3, "..", true);
        FileTest::createSymlink(path3.operator_auto() as *const c_char, c"..".as_ptr() as *const c_char, true);
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|
//|         /* File and symlink pointing to directory are not the same */
//|         createFileWithContents(path1, "test");
        SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path3, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path3, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|
//|         /* File and symlink pointing to same file are the same */
//|         createSymlink(path3, path1, false);
        FileTest::createSymlink(path3.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false);
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_TRUE(tr_sys_path_is_same(path3, path1, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path3, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         /* Symlinks pointing to non-existent files are not the same */
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|         createSymlink(path1, "missing", false);
        FileTest::createSymlink(path1.operator_auto() as *const c_char, c"missing".as_ptr() as *const c_char, false);
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|         createSymlink(path3, "missing", false);
        FileTest::createSymlink(path3.operator_auto() as *const c_char, c"missing".as_ptr() as *const c_char, false);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path3, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path3, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|
//|         /* Symlinks pointing to same non-existent file are not the same */
//|         createSymlink(path3.c_str(), ".." NATIVE_PATH_SEP "missing", false);
        FileTest::createSymlink(path3.c_str() as *const c_char, [sv!(".."), NATIVE_PATH_SEP, sv!("missing"), sv!("\0")].concat().as_ptr() as *const c_char, false);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path3, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path3, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         /* Non-existent file and symlink pointing to non-existent file are not the same */
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path3, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path3, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run symlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.003]
        beprint!("WARNING: [{}] unable to run symlink tests\n", "TestBody");
//|     }
    }
//|
//|     path3.assign(test_dir, "/c"sv);
    path3.assign((&test_dir, sv!("/c")));
//|
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|
//|     if (createHardlink(path2, path1))
//|     {
    if FileTest::createHardlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char) {
//|         /* File and hardlink to it are the same */
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path2, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         /* Two hardlinks to the same file are the same */
//|         createHardlink(path3, path2);
        FileTest::createHardlink(path3.operator_auto() as *const c_char, path2.operator_auto() as *const c_char);
//|         EXPECT_TRUE(tr_sys_path_is_same(path2, path3, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path2, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path3, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|
//|         /* File and hardlink to another file are not the same */
//|         createFileWithContents(path3, "test");
        SandboxedTest::createFileWithContents__3(path3.sv(), c"test".as_ptr() as *const c_void);
//|         createHardlink(path2, path3);
        FileTest::createHardlink(path2.operator_auto() as *const c_char, path3.operator_auto() as *const c_char);
//|         EXPECT_FALSE(tr_sys_path_is_same(path1, path2, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path1, &path2, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_is_same(path2, path1, &error));
        EXPECT_FALSE!(tr_sys_path_is_same__2(&path2, &path1, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run symlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.004]
        beprint!("WARNING: [{}] unable to run symlink tests\n", "TestBody");
//|     }
    }
//|
//|     if (createSymlink(path2, path1, false) && createHardlink(path3, path1))
//|     {
    if FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false) && FileTest::createHardlink(path3.operator_auto() as *const c_char, path1.operator_auto() as *const c_char) {
//|         EXPECT_TRUE(tr_sys_path_is_same(path2, path3, &error));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path2, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run combined symlink and hardlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.005]
        beprint!("WARNING: [{}] unable to run combined symlink and hardlink tests\n", "TestBody");
//|     }
    }
//|
//|     tr_sys_path_remove(path3);
    tr_sys_path_remove__2(&path3, None);
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     // NOLINTEND(readability-suspicious-call-argument)
//| }
});
//|
//| TEST_F(FileTest, pathResolve)
//| {
TEST_F!(FileTest, pathResolve, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|
//|     if (createSymlink(path2, path1, false))
//|     {
    if FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false) {
//|         auto resolved = tr_sys_path_resolve(path2, &error);
        let mut resolved = tr_sys_path_resolve(path2.sv(), Some(&mut error));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_TRUE(pathContainsNoSymlinks(resolved.c_str()));
        EXPECT_TRUE!(FileTest::pathContainsNoSymlinks(shim::c_str(&resolved).as_ptr()));
//|
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|
//|         tr_sys_dir_create(path1, 0, 0755);
        tr_sys_dir_create__2(&path1, 0, 0o755, None);
//|         EXPECT_TRUE(createSymlink(path2, path1, true)); /* Win32: directory and file symlinks differ :( */
        EXPECT_TRUE!(FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, true));
//|         resolved = tr_sys_path_resolve(path2, &error);
        resolved = tr_sys_path_resolve(path2.sv(), Some(&mut error));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_TRUE(pathContainsNoSymlinks(resolved.c_str()));
        EXPECT_TRUE!(FileTest::pathContainsNoSymlinks(shim::c_str(&resolved).as_ptr()));
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run symlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.006]
        beprint!("WARNING: [{}] unable to run symlink tests\n", "TestBody");
//|     }
    }
//|
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     auto resolved = tr_sys_path_resolve(R"(\\127.0.0.1\NonExistent)"sv, &error);
//|     EXPECT_EQ(""sv, resolved);
//|     EXPECT_TRUE(error);
//|     error = {};
//|
//|     resolved = tr_sys_path_resolve(R"(\\127.0.0.1\ADMIN$\NonExistent)"sv, &error);
//|     EXPECT_EQ(""sv, resolved);
//|     EXPECT_TRUE(error);
//|     error = {};
//|
//|     for (auto const& input : { R"(\\127.0.0.1\ADMIN$\System32)"sv,
//|                                R"(\\127.0.0.1\ADMIN$\\System32)"sv,
//|                                R"(\\127.0.0.1\\ADMIN$\System32)"sv,
//|                                R"(\\127.0.0.1\\ADMIN$\\System32)"sv,
//|                                R"(\\127.0.0.1\ADMIN$/System32)"sv })
//|     {
//|         resolved = tr_sys_path_resolve(input, &error);
//|         EXPECT_EQ(R"(\\127.0.0.1\ADMIN$\System32)"sv, resolved);
//|         EXPECT_FALSE(error) << error;
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//| }
});
//|
//| TEST_F(FileTest, pathBasename)
//| {
TEST_F!(FileTest, pathBasename, |_this| {
//|     auto const common_xname_tests = std::vector<XnameTestData>{
//|         XnameTestData{ "/", "/" },
//|         { "", "." },
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|         { "\\", "/" },
//|         /* Invalid paths */
//|         { R"(\\\)", "" },
//|         { "123:", "" },
//|         /* Reserved characters */
//|         { "<", "" },
//|         { ">", "" },
//|         { ":", "" },
//|         { "\"", "" },
//|         { "|", "" },
//|         { "?", "" },
//|         { "*", "" },
//|         { "a\\<", "" },
//|         { "a\\>", "" },
//|         { "a\\:", "" },
//|         { "a\\\"", "" },
//|         { "a\\|", "" },
//|         { "a\\?", "" },
//|         { "a\\*", "" },
//|         { R"(c:\a\b<c\d)", "" },
//|         { R"(c:\a\b>c\d)", "" },
//|         { R"(c:\a\b:c\d)", "" },
//|         { R"(c:\a\b"c\d)", "" },
//|         { R"(c:\a\b|c\d)", "" },
//|         { R"(c:\a\b?c\d)", "" },
//|         { R"(c:\a\b*c\d)", "" },
//| #else
// [no-equivalent: preprocessor directive]
//|         { "////", "/" },
//| #endif
// [no-equivalent: preprocessor directive]
//|     };
    let common_xname_tests: Vec<FileTest__XnameTestData> = vec![
        FileTest__XnameTestData { input: sv!("/"), output: sv!("/") },
        FileTest__XnameTestData { input: sv!(""), output: sv!(".") },
        FileTest__XnameTestData { input: sv!("////"), output: sv!("/") },
    ];
//|
//|     testPathXname(common_xname_tests.data(), common_xname_tests.size(), tr_sys_path_basename);
    FileTest::testPathXname(common_xname_tests.as_ptr(), common_xname_tests.len(), tr_sys_path_basename);
//|     // testPathXname(common_xname_tests.data(), common_xname_tests.size(), tr_sys_path_dirname);
//|
//|     auto const basename_tests = std::vector<XnameTestData>{
//|         XnameTestData{ "a", "a" },
//|         { "aa", "aa" },
//|         { "/aa", "aa" },
//|         { "/a/b/c", "c" },
//|         { "/a/b/c/", "c" },
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|         { R"(c:\a\b\c)", "c" },
//|         { "c:", "/" },
//|         { "c:/", "/" },
//|         { "c:\\", "/" },
//|         { "c:a/b", "b" },
//|         { "c:a", "a" },
//|         { R"(\\a\b\c)", "c" },
//|         { "//a/b", "b" },
//|         { "//1.2.3.4/b", "b" },
//|         { "\\\\a", "a" },
//|         { "\\\\1.2.3.4", "1.2.3.4" },
//|         { "\\", "/" },
//|         { "\\a", "a" },
//| #endif
// [no-equivalent: preprocessor directive]
//|     };
    let basename_tests: Vec<FileTest__XnameTestData> = vec![
        FileTest__XnameTestData { input: sv!("a"), output: sv!("a") },
        FileTest__XnameTestData { input: sv!("aa"), output: sv!("aa") },
        FileTest__XnameTestData { input: sv!("/aa"), output: sv!("aa") },
        FileTest__XnameTestData { input: sv!("/a/b/c"), output: sv!("c") },
        FileTest__XnameTestData { input: sv!("/a/b/c/"), output: sv!("c") },
    ];
//|
//|     testPathXname(basename_tests.data(), basename_tests.size(), tr_sys_path_basename);
    FileTest::testPathXname(basename_tests.as_ptr(), basename_tests.len(), tr_sys_path_basename);
//| }
});
//|
//| TEST_F(FileTest, pathDirname)
//| {
TEST_F!(FileTest, pathDirname, |_this| {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     static auto constexpr DirnameTests = std::array<std::pair<std::string_view, std::string_view>, 48>{ {
//|         { R"(C:\a/b\c)"sv, R"(C:\a/b)"sv },
//|         { R"(C:\a/b\c\)"sv, R"(C:\a/b)"sv },
//|         { R"(C:\a/b)"sv, R"(C:\a)"sv },
//|         { "C:/a"sv, "C:/"sv },
//|         { "C:"sv, "C:"sv },
//|         { "C:/"sv, "C:/"sv },
//|         { "c:a/b"sv, "c:a"sv },
//|         { "c:a"sv, "c:"sv },
//|         { R"(\\a)"sv, R"(\)"sv },
//|         { R"(\\1.2.3.4)"sv, R"(\)"sv },
//|         { R"(\\)"sv, R"(\)"sv },
//|         { R"(a/b\c)"sv, "a/b"sv },
//|         // taken from Node.js unit tests
//|         // https://github.com/nodejs/node/blob/e46c680bf2b211bbd52cf959ca17ee98c7f657f5/test/parallel/test-path-dirname.js
//|         { R"(c:\)"sv, R"(c:\)"sv },
//|         { R"(c:\foo)"sv, R"(c:\)"sv },
//|         { R"(c:\foo\)"sv, R"(c:\)"sv },
//|         { R"(c:\foo\bar)"sv, R"(c:\foo)"sv },
//|         { R"(c:\foo\bar\)"sv, R"(c:\foo)"sv },
//|         { R"(c:\foo\bar\baz)"sv, R"(c:\foo\bar)"sv },
//|         { R"(c:\foo bar\baz)"sv, R"(c:\foo bar)"sv },
//|         { R"(\)"sv, R"(\)"sv },
//|         { R"(\foo)"sv, R"(\)"sv },
//|         { R"(\foo\)"sv, R"(\)"sv },
//|         { R"(\foo\bar)"sv, R"(\foo)"sv },
//|         { R"(\foo\bar\)"sv, R"(\foo)"sv },
//|         { R"(\foo\bar\baz)"sv, R"(\foo\bar)"sv },
//|         { R"(\foo bar\baz)"sv, R"(\foo bar)"sv },
//|         { "c:"sv, "c:"sv },
//|         { "c:foo"sv, "c:"sv },
//|         { R"(c:foo\)"sv, "c:"sv },
//|         { R"(c:foo\bar)"sv, "c:foo"sv },
//|         { R"(c:foo\bar\)"sv, "c:foo"sv },
//|         { R"(c:foo\bar\baz)"sv, R"(c:foo\bar)"sv },
//|         { R"(c:foo bar\baz)"sv, "c:foo bar"sv },
//|         { "file:stream"sv, "."sv },
//|         { R"(dir\file:stream)"sv, "dir"sv },
//|         { R"(\\unc\share)"sv, R"(\\unc\share)"sv },
//|         { R"(\\unc\share\foo)"sv, R"(\\unc\share\)"sv },
//|         { R"(\\unc\share\foo\)"sv, R"(\\unc\share\)"sv },
//|         { R"(\\unc\share\foo\bar)"sv, R"(\\unc\share\foo)"sv },
//|         { R"(\\unc\share\foo\bar\)"sv, R"(\\unc\share\foo)"sv },
//|         { R"(\\unc\share\foo\bar\baz)"sv, R"(\\unc\share\foo\bar)"sv },
//|         { "/a/b/"sv, "/a"sv },
//|         { "/a/b"sv, "/a"sv },
//|         { "/a"sv, "/"sv },
//|         { ""sv, "."sv },
//|         { "/"sv, "/"sv },
//|         { "////"sv, "/"sv },
//|         { "foo"sv, "."sv },
//|     } };
//| #else
// [no-equivalent: preprocessor directive]
//|     static auto constexpr DirnameTests = std::array<std::pair<std::string_view, std::string_view>, 15>{ {
//|         // taken from Node.js unit tests
//|         // https://github.com/nodejs/node/blob/e46c680bf2b211bbd52cf959ca17ee98c7f657f5/test/parallel/test-path-dirname.js
//|         { "/a/b/"sv, "/a"sv },
//|         { "/a/b"sv, "/a"sv },
//|         { "/a"sv, "/"sv },
//|         { ""sv, "."sv },
//|         { "/"sv, "/"sv },
//|         { "////"sv, "/"sv },
//|         { "//a"sv, "//"sv },
//|         { "foo"sv, "."sv },
//|         // taken from dirname(3) manpage
//|         { "usr"sv, "."sv },
//|         { "/usr/lib", "/usr"sv },
//|         { "/usr/"sv, "/"sv },
//|         { "/usr/"sv, "/"sv },
//|         { "/"sv, "/"sv },
//|         { "."sv, "."sv },
//|         { ".."sv, "."sv },
//|     } };
    const DirnameTests: [(&[u8], &[u8]); 15] = [
        (sv!("/a/b/"), sv!("/a")),
        (sv!("/a/b"), sv!("/a")),
        (sv!("/a"), sv!("/")),
        (sv!(""), sv!(".")),
        (sv!("/"), sv!("/")),
        (sv!("////"), sv!("/")),
        (sv!("//a"), sv!("//")),
        (sv!("foo"), sv!(".")),
        (sv!("usr"), sv!(".")),
        (sv!("/usr/lib"), sv!("/usr")),
        (sv!("/usr/"), sv!("/")),
        (sv!("/usr/"), sv!("/")),
        (sv!("/"), sv!("/")),
        (sv!("."), sv!(".")),
        (sv!(".."), sv!(".")),
    ];
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     for (auto const& [input, expected] : DirnameTests)
//|     {
    for &(input, expected) in DirnameTests.iter() {
//|         EXPECT_EQ(expected, tr_sys_path_dirname(input))
//|             << "input[" << input << "] expected [" << expected << "] actual [" << tr_sys_path_dirname(input) << "]\n";
        EXPECT_EQ!(expected, tr_sys_path_dirname(input); "input[", shim::B(input), "] expected [", shim::B(expected), "] actual [", shim::B(tr_sys_path_dirname(input)), "]\n");
//|
//|         auto path = tr_pathbuf{ input };
        let mut path = tr_pathbuf::new__2((input,));
//|         path.popdir();
        path.popdir();
//|         EXPECT_EQ(expected, path) << "input[" << input << "] expected [" << expected << "] actual [" << path << "]\n";
        EXPECT_EQ!(expected, path.sv(); "input[", shim::B(input), "] expected [", shim::B(expected), "] actual [", shim::B(path.sv()), "]\n");
//|     }
    }
//|
//|     /* TODO: is_same(dirname(x) + '/' + basename(x), x) */
//| }
});
//|
//| TEST_F(FileTest, pathRename)
//| {
TEST_F!(FileTest, pathRename, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|     auto path3 = tr_pathbuf{ path2, "/c"sv };
    let mut path3 = tr_pathbuf::new__2((&path2, sv!("/c")));
//|
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|
//|     /* Preconditions */
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_FALSE(tr_sys_path_exists(path2));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path2, None));
//|
//|     /* Forward rename works */
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_sys_path_rename(path1, path2, &error));
    EXPECT_TRUE!(tr_sys_path_rename__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_TRUE(tr_sys_path_exists(path2));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path2, None));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     /* Backward rename works */
//|     EXPECT_TRUE(tr_sys_path_rename(path2, path1, &error));
    EXPECT_TRUE!(tr_sys_path_rename__2(&path2, &path1, Some(&mut error)));
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_FALSE(tr_sys_path_exists(path2));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path2, None));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     /* Another backward rename [of non-existent file] does not work */
//|     EXPECT_FALSE(tr_sys_path_rename(path2, path1, &error));
    EXPECT_FALSE!(tr_sys_path_rename__2(&path2, &path1, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     /* Rename to file which couldn't be created does not work */
//|     EXPECT_FALSE(tr_sys_path_rename(path1, path3, &error));
    EXPECT_FALSE!(tr_sys_path_rename__2(&path1, &path3, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     /* Rename of non-existent file does not work */
//|     EXPECT_FALSE(tr_sys_path_rename(path3, path2, &error));
    EXPECT_FALSE!(tr_sys_path_rename__2(&path3, &path2, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     createFileWithContents(path2, "test");
    SandboxedTest::createFileWithContents__3(path2.sv(), c"test".as_ptr() as *const c_void);
//|
//|     /* Renaming file does overwrite existing file */
//|     EXPECT_TRUE(tr_sys_path_rename(path2, path1, &error));
    EXPECT_TRUE!(tr_sys_path_rename__2(&path2, &path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_dir_create(path2, 0, 0777);
    tr_sys_dir_create__2(&path2, 0, 0o777, None);
//|
//|     /* Renaming file does not overwrite existing directory, and vice versa */
//|     EXPECT_FALSE(tr_sys_path_rename(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_rename__2(&path1, &path2, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_path_rename(path2, path1, &error));
    EXPECT_FALSE!(tr_sys_path_rename__2(&path2, &path1, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//|
//|     path3.assign(test_dir, "/c"sv);
    path3.assign((&test_dir, sv!("/c")));
//|
//|     if (createSymlink(path2, path1, false))
//|     {
    if FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false) {
//|         /* Preconditions */
//|         EXPECT_TRUE(tr_sys_path_exists(path2));
        EXPECT_TRUE!(tr_sys_path_exists__2(&path2, None));
//|         EXPECT_FALSE(tr_sys_path_exists(path3));
        EXPECT_FALSE!(tr_sys_path_exists__2(&path3, None));
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path2));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path2, None));
//|
//|         /* Rename of symlink works, files stay the same */
//|         EXPECT_TRUE(tr_sys_path_rename(path2, path3, &error));
        EXPECT_TRUE!(tr_sys_path_rename__2(&path2, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_exists(path2));
        EXPECT_FALSE!(tr_sys_path_exists__2(&path2, None));
//|         EXPECT_TRUE(tr_sys_path_exists(path3));
        EXPECT_TRUE!(tr_sys_path_exists__2(&path3, None));
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path3));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path3, None));
//|
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run symlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.007]
        beprint!("WARNING: [{}] unable to run symlink tests\n", "TestBody");
//|     }
    }
//|
//|     if (createHardlink(path2, path1))
//|     {
    if FileTest::createHardlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char) {
//|         /* Preconditions */
//|         EXPECT_TRUE(tr_sys_path_exists(path2));
        EXPECT_TRUE!(tr_sys_path_exists__2(&path2, None));
//|         EXPECT_FALSE(tr_sys_path_exists(path3));
        EXPECT_FALSE!(tr_sys_path_exists__2(&path3, None));
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path2));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path2, None));
//|
//|         /* Rename of hardlink works, files stay the same */
//|         EXPECT_TRUE(tr_sys_path_rename(path2, path3, &error));
        EXPECT_TRUE!(tr_sys_path_rename__2(&path2, &path3, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         EXPECT_FALSE(tr_sys_path_exists(path2));
        EXPECT_FALSE!(tr_sys_path_exists__2(&path2, None));
//|         EXPECT_TRUE(tr_sys_path_exists(path3));
        EXPECT_TRUE!(tr_sys_path_exists__2(&path3, None));
//|         EXPECT_TRUE(tr_sys_path_is_same(path1, path3));
        EXPECT_TRUE!(tr_sys_path_is_same__2(&path1, &path3, None));
//|
//|         tr_sys_path_remove(path3);
        tr_sys_path_remove__2(&path3, None);
//|     }
    }
//|     else
//|     {
    else {
//|         fmt::print(stderr, "WARNING: [{:s}] unable to run hardlink tests\n", __FUNCTION__);
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.008]
        beprint!("WARNING: [{}] unable to run hardlink tests\n", "TestBody");
//|     }
    }
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//| }
});
//|
//| TEST_F(FileTest, pathRemove)
//| {
TEST_F!(FileTest, pathRemove, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|     auto const path3 = tr_pathbuf{ path2, "/c"sv };
    let path3 = tr_pathbuf::new__2((&path2, sv!("/c")));
//|
//|     /* Can't remove non-existent file/directory */
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_path_remove(path1, &error));
    EXPECT_FALSE!(tr_sys_path_remove__2(&path1, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|     error = {};
    error = tr_error::new();
//|
//|     /* Removing file works */
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_TRUE(tr_sys_path_remove(path1, &error));
    EXPECT_TRUE!(tr_sys_path_remove__2(&path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|
//|     /* Removing empty directory works */
//|     tr_sys_dir_create(path1, 0, 0777);
    tr_sys_dir_create__2(&path1, 0, 0o777, None);
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_TRUE(tr_sys_path_remove(path1, &error));
    EXPECT_TRUE!(tr_sys_path_remove__2(&path1, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|
//|     /* Removing non-empty directory fails */
//|     tr_sys_dir_create(path2, 0, 0777);
    tr_sys_dir_create__2(&path2, 0, 0o777, None);
//|     createFileWithContents(path3, "test");
    SandboxedTest::createFileWithContents__3(path3.sv(), c"test".as_ptr() as *const c_void);
//|     EXPECT_TRUE(tr_sys_path_exists(path2));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path2, None));
//|     EXPECT_TRUE(tr_sys_path_exists(path3));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path3, None));
//|     EXPECT_FALSE(tr_sys_path_remove(path2, &error));
    EXPECT_FALSE!(tr_sys_path_remove__2(&path2, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(tr_sys_path_exists(path2));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path2, None));
//|     EXPECT_TRUE(tr_sys_path_exists(path3));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path3, None));
//|     error = {};
    error = tr_error::new();
//|
//|     tr_sys_path_remove(path3);
    tr_sys_path_remove__2(&path3, None);
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//| }
});
//|
//| TEST_F(FileTest, pathNativeSeparators)
//| {
TEST_F!(FileTest, pathNativeSeparators, |_this| {
//|     EXPECT_EQ(nullptr, tr_sys_path_native_separators(nullptr));
    EXPECT_EQ!(std::ptr::null_mut(), tr_sys_path_native_separators(std::ptr::null_mut()));
//|
//|     static auto constexpr Tests = std::array<std::pair<std::string_view, std::string_view>, 5>{ {
//|         { "", "" },
//|         { "a", TR_IF_WIN32("a", "a") },
//|         { "/", TR_IF_WIN32("\\", "/") },
//|         { "/a/b/c", TR_IF_WIN32("\\a\\b\\c", "/a/b/c") },
//|         { "C:\\a/b\\c", TR_IF_WIN32("C:\\a\\b\\c", "C:\\a/b\\c") },
//|     } };
    const Tests: [(&[u8], &[u8]); 5] = [
        (sv!(""), sv!("")),
        (sv!("a"), TR_IF_WIN32!(sv!("a"), sv!("a"))),
        (sv!("/"), TR_IF_WIN32!(sv!("\\"), sv!("/"))),
        (sv!("/a/b/c"), TR_IF_WIN32!(sv!("\\a\\b\\c"), sv!("/a/b/c"))),
        (sv!("C:\\a/b\\c"), TR_IF_WIN32!(sv!("C:\\a\\b\\c"), sv!("C:\\a/b\\c"))),
    ];
//|
//|     for (auto const& [input, expected] : Tests)
//|     {
    for &(input, expected) in Tests.iter() {
//|         auto buf = tr_pathbuf{ input };
        let mut buf = tr_pathbuf::new__2((input,));
//|         EXPECT_EQ(expected, tr_sys_path_native_separators(std::data(buf)));
        // SAFETY: buf is a NUL-terminated path buffer, and tr_sys_path_native_separators returns its argument.
        let uv = unsafe { shim::cstr_to_sv(tr_sys_path_native_separators(buf.data() as *mut c_char) as *const c_char) };
        EXPECT_EQ!(expected, uv);
//|     }
    }
//| }
});
//|
//| TEST_F(FileTest, fileCopy)
//| {
TEST_F!(FileTest, fileCopy, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a.txt" };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a.txt")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b.txt" };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b.txt")));
//|     auto constexpr Contents = "hello, world!"sv;
    const Contents: &[u8] = sv!("hello, world!");
//|
//|     // no source file
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_path_copy(path1, path2, &error));
    EXPECT_FALSE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     createFileWithContents(path1, Contents);
    SandboxedTest::createFileWithContents__2(path1.sv(), Contents);
//|
//|     // source file exists but is inaccessible
//|     (void)chmod(path1, 0);
    let _ = std::fs::set_permissions(std::str::from_utf8(path1.sv()).unwrap(), std::os::unix::fs::PermissionsExt::from_mode(0));
//|     EXPECT_FALSE(tr_sys_path_copy(path1, test_dir, &error));
    EXPECT_FALSE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, test_dir.operator_auto() as *const c_char, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|     (void)chmod(path1, 0600);
    let _ = std::fs::set_permissions(std::str::from_utf8(path1.sv()).unwrap(), std::os::unix::fs::PermissionsExt::from_mode(0o600));
//|
//|     // source file exists but target is invalid
//|     EXPECT_FALSE(tr_sys_path_copy(path1, test_dir, &error));
    EXPECT_FALSE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, test_dir.operator_auto() as *const c_char, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     // source and target are valid
//|     createFileWithContents(path1, Contents);
    SandboxedTest::createFileWithContents__2(path1.sv(), Contents);
//|     EXPECT_TRUE(tr_sys_path_copy(path1, path2, &error));
    EXPECT_TRUE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//| }
});
//|
//| TEST_F(FileTest, fileOpen)
//| {
TEST_F!(FileTest, fileOpen, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     // can't open non-existent file
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_EQ(TR_BAD_SYS_FILE, tr_sys_file_open(path1, TR_SYS_FILE_READ, 0600, &error));
    EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0o600, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|     error = {};
    error = tr_error::new();
//|     EXPECT_EQ(TR_BAD_SYS_FILE, tr_sys_file_open(path1, TR_SYS_FILE_WRITE, 0600, &error));
    EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_FALSE(tr_sys_path_exists(path1));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path1, None));
//|     error = {};
    error = tr_error::new();
//|
//|     // can't open directory
//|     tr_sys_dir_create(path1, 0, 0777);
    tr_sys_dir_create__2(&path1, 0, 0o777, None);
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     // this works on *NIX
//|     EXPECT_EQ(TR_BAD_SYS_FILE, tr_sys_file_open(path1, TR_SYS_FILE_READ, 0600, &error));
//|     EXPECT_TRUE(error);
//|     error = {};
//| #endif
// [no-equivalent: preprocessor directive]
//|     EXPECT_EQ(TR_BAD_SYS_FILE, tr_sys_file_open(path1, TR_SYS_FILE_WRITE, 0600, &error));
    EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     // can create non-existent file
//|     auto fd = tr_sys_file_open(path1, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0640, &error);
    let mut fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o640, Some(&mut error));
//|     EXPECT_NE(TR_BAD_SYS_FILE, fd);
    EXPECT_NE!(TR_BAD_SYS_FILE, fd);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_TRUE(validatePermissions(path1, 0640));
    EXPECT_TRUE!(FileTest::validatePermissions(path1.operator_auto() as *const c_char, 0o640));
//|
//|     // can open existing file
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     fd = tr_sys_file_open(path1, TR_SYS_FILE_READ, 0600, &error);
    fd = tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0o600, Some(&mut error));
//|     EXPECT_NE(TR_BAD_SYS_FILE, fd);
    EXPECT_NE!(TR_BAD_SYS_FILE, fd);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|     fd = tr_sys_file_open(path1, TR_SYS_FILE_WRITE, 0600, &error);
    fd = tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error));
//|     EXPECT_NE(TR_BAD_SYS_FILE, fd);
    EXPECT_NE!(TR_BAD_SYS_FILE, fd);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|
//|     /* File gets truncated */
//|     auto info = tr_sys_path_get_info(path1, TR_SYS_PATH_NO_FOLLOW);
    let mut info = tr_sys_path_get_info(path1.sv(), TR_SYS_PATH_NO_FOLLOW.0 as i32, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(4U, info->size);
    EXPECT_EQ!(4, info.as_ref().unwrap().size);
//|     fd = tr_sys_file_open(path1, TR_SYS_FILE_WRITE | TR_SYS_FILE_TRUNCATE, 0600, &error);
    fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, Some(&mut error));
//|     EXPECT_NE(TR_BAD_SYS_FILE, fd);
    EXPECT_NE!(TR_BAD_SYS_FILE, fd);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     info = tr_sys_path_get_info(path1);
    info = tr_sys_path_get_info(path1.sv(), 0, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(0U, info->size);
    EXPECT_EQ!(0, info.as_ref().unwrap().size);
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|     info = tr_sys_path_get_info(path1, TR_SYS_PATH_NO_FOLLOW);
    info = tr_sys_path_get_info(path1.sv(), TR_SYS_PATH_NO_FOLLOW.0 as i32, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(0U, info->size);
    EXPECT_EQ!(0, info.as_ref().unwrap().size);
//|
//|     /* TODO: symlink and hardlink tests */
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//| }
});
//|
//| TEST_F(FileTest, fileTruncate)
//| {
TEST_F!(FileTest, fileTruncate, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path = tr_pathbuf{ test_dir, "/a"sv };
    let path = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto fd = tr_sys_file_open(path, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0600);
    let mut fd = tr_sys_file_open(path.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_sys_file_truncate(fd, 10, &error));
    EXPECT_TRUE!(tr_sys_file_truncate(fd, 10, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     auto info = tr_sys_path_get_info(path);
    let mut info = tr_sys_path_get_info(path.sv(), 0, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(10U, info->size);
    EXPECT_EQ!(10, info.as_ref().unwrap().size);
//|
//|     EXPECT_TRUE(tr_sys_file_truncate(fd, 20, &error));
    EXPECT_TRUE!(tr_sys_file_truncate(fd, 20, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     info = tr_sys_path_get_info(path);
    info = tr_sys_path_get_info(path.sv(), 0, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(20U, info->size);
    EXPECT_EQ!(20, info.as_ref().unwrap().size);
//|
//|     EXPECT_TRUE(tr_sys_file_truncate(fd, 0, &error));
    EXPECT_TRUE!(tr_sys_file_truncate(fd, 0, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     info = tr_sys_path_get_info(path);
    info = tr_sys_path_get_info(path.sv(), 0, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(0U, info->size);
    EXPECT_EQ!(0, info.as_ref().unwrap().size);
//|
//|     EXPECT_TRUE(tr_sys_file_truncate(fd, 50, &error));
    EXPECT_TRUE!(tr_sys_file_truncate(fd, 50, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|
//|     info = tr_sys_path_get_info(path);
    info = tr_sys_path_get_info(path.sv(), 0, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(50U, info->size);
    EXPECT_EQ!(50, info.as_ref().unwrap().size);
//|
//|     fd = tr_sys_file_open(path, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0600);
    fd = tr_sys_file_open(path.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);
//|
//|     EXPECT_TRUE(tr_sys_file_truncate(fd, 25, &error));
    EXPECT_TRUE!(tr_sys_file_truncate(fd, 25, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|
//|     info = tr_sys_path_get_info(path);
    info = tr_sys_path_get_info(path.sv(), 0, None);
//|     EXPECT_TRUE(info.has_value());
    EXPECT_TRUE!(info.is_some());
//|     assert(info.has_value());
    debug_assert!(info.is_some());
//|     EXPECT_EQ(25U, info->size);
    EXPECT_EQ!(25, info.as_ref().unwrap().size);
//|
//|     // try to truncate a closed file
//|     EXPECT_FALSE(tr_sys_file_truncate(fd, 10, &error)); // coverity[USE_AFTER_FREE]
    let ro_fd = tr_sys_file_open(path.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0, None);
    EXPECT_FALSE!(tr_sys_file_truncate(ro_fd, 10, Some(&mut error)));
    tr_sys_file_close(ro_fd, None);
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
    // added (HK-20b, D-7803): the baseline closed-descriptor case, race-free. A closed descriptor number can be reused by a
    // concurrent test thread, so the descriptor is instead i32::MAX, above the kernel's maximum descriptor number on Linux
    // (nr_open max 2147483584) and macOS (int dtable limit): it can never be open, so ftruncate must fail with EBADF.
    // with_fd's File::from_raw_fd on a never-open number breaks only std's "must be open" precondition (ManuallyDrop, no
    // alias possible), not language UB.
    {
        let beyond: i32 = i32::MAX;
        EXPECT_FALSE!(tr_sys_file_truncate(beyond, 10, Some(&mut error)));
        EXPECT_TRUE!(error.operator_bool());
        EXPECT_EQ!(libc::EBADF, error.code());
        error = tr_error::new();
    }
//|
//|     tr_sys_path_remove(path);
    tr_sys_path_remove__2(&path, None);
//| }
});
//|
//| TEST_F(FileTest, filePreallocate)
//| {
TEST_F!(FileTest, filePreallocate, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto fd = tr_sys_file_open(path1, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0600);
    let mut fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto prealloc_size = size_t{ 50 };
    let mut prealloc_size: usize = 50;
//|     if (tr_sys_file_preallocate(fd, prealloc_size, 0, &error))
//|     {
    if tr_sys_file_preallocate(fd, prealloc_size as u64, 0, Some(&mut error)) {
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         auto info = tr_sys_path_get_info(path1);
        let info = tr_sys_path_get_info(path1.sv(), 0, None);
//|         EXPECT_TRUE(info.has_value());
        EXPECT_TRUE!(info.is_some());
//|         assert(info.has_value());
        debug_assert!(info.is_some());
//|         EXPECT_EQ(prealloc_size, info->size);
        EXPECT_EQ!(prealloc_size as u64, info.as_ref().unwrap().size);
//|     }
    }
//|     else
//|     {
    else {
//|         EXPECT_TRUE(error);
        EXPECT_TRUE!(error.operator_bool());
//|         fmt::print(
//|             stderr,
//|             "WARNING: [{:s}] unable to preallocate file (full): {:s} ({:d})\n",
//|             __FUNCTION__,
//|             error.message(),
//|             error.code());
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.009]
        beprint!("WARNING: [{}] unable to preallocate file (full): {} ({})\n", "TestBody", shim::B(error.message()), error.code());
//|         error = {};
        error = tr_error::new();
//|     }
    }
//|
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     fd = tr_sys_file_open(path1, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0600);
    fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);
//|
//|     prealloc_size = size_t{ 500U } * 1024U * 1024U;
    prealloc_size = 500 * 1024 * 1024;
//|     if (tr_sys_file_preallocate(fd, prealloc_size, TR_SYS_FILE_PREALLOC_SPARSE, &error))
//|     {
    if tr_sys_file_preallocate(fd, prealloc_size as u64, TR_SYS_FILE_PREALLOC_SPARSE.0 as i32, Some(&mut error)) {
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         auto info = tr_sys_path_get_info(path1);
        let info = tr_sys_path_get_info(path1.sv(), 0, None);
//|         EXPECT_TRUE(info.has_value());
        EXPECT_TRUE!(info.is_some());
//|         assert(info.has_value());
        debug_assert!(info.is_some());
//|         EXPECT_EQ(prealloc_size, info->size);
        EXPECT_EQ!(prealloc_size as u64, info.as_ref().unwrap().size);
//|     }
    }
//|     else
//|     {
    else {
//|         EXPECT_TRUE(error);
        EXPECT_TRUE!(error.operator_bool());
//|         fmt::print(
//|             stderr,
//|             "WARNING: [{:s}] unable to preallocate file (sparse): {:s} ({:d})\n",
//|             __FUNCTION__,
//|             error.message(),
//|             error.code());
        // [gap: __FUNCTION__ is the gtest method name TestBody; written as that literal]
        // [deviation: file_test.010]
        beprint!("WARNING: [{}] unable to preallocate file (sparse): {} ({})\n", "TestBody", shim::B(error.message()), error.code());
//|         error = {};
        error = tr_error::new();
//|     }
    }
//|
//|     tr_sys_file_close(fd);
    tr_sys_file_close(fd, None);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//| }
});
//|
//| TEST_F(FileTest, dirCreate)
//| {
TEST_F!(FileTest, dirCreate, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ path1, "/b"sv };
    let path2 = tr_pathbuf::new__2((&path1, sv!("/b")));
//|
//|     // Can create directory which has parent
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_sys_dir_create(path1, 0, 0700, &error));
    EXPECT_TRUE!(tr_sys_dir_create__2(&path1, 0, 0o700, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_TRUE(validatePermissions(path1, 0700));
    EXPECT_TRUE!(FileTest::validatePermissions(path1.operator_auto() as *const c_char, 0o700));
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|
//|     // Can't create directory where file already exists
//|     EXPECT_FALSE(tr_sys_dir_create(path1, 0, 0700, &error));
    EXPECT_FALSE!(tr_sys_dir_create__2(&path1, 0, 0o700, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|     EXPECT_FALSE(tr_sys_dir_create(path1, TR_SYS_DIR_CREATE_PARENTS, 0700, &error));
    EXPECT_FALSE!(tr_sys_dir_create__2(&path1, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     error = {};
    error = tr_error::new();
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|
//|     // Can't create directory which has no parent
//|     EXPECT_FALSE(tr_sys_dir_create(path2, 0, 0700, &error));
    EXPECT_FALSE!(tr_sys_dir_create__2(&path2, 0, 0o700, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_FALSE(tr_sys_path_exists(path2));
    EXPECT_FALSE!(tr_sys_path_exists__2(&path2, None));
//|     error = {};
    error = tr_error::new();
//|
//|     // Can create directory with parent directories
//|     EXPECT_TRUE(tr_sys_dir_create(path2, TR_SYS_DIR_CREATE_PARENTS, 0751, &error));
    EXPECT_TRUE!(tr_sys_dir_create__2(&path2, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o751, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_TRUE(tr_sys_path_exists(path1));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path1, None));
//|     EXPECT_TRUE(tr_sys_path_exists(path2));
    EXPECT_TRUE!(tr_sys_path_exists__2(&path2, None));
//|     EXPECT_TRUE(validatePermissions(path1, 0751));
    EXPECT_TRUE!(FileTest::validatePermissions(path1.operator_auto() as *const c_char, 0o751));
//|     EXPECT_TRUE(validatePermissions(path2, 0751));
    EXPECT_TRUE!(FileTest::validatePermissions(path2.operator_auto() as *const c_char, 0o751));
//|
//|     // Can create existing directory (no-op)
//|     EXPECT_TRUE(tr_sys_dir_create(path1, 0, 0700, &error));
    EXPECT_TRUE!(tr_sys_dir_create__2(&path1, 0, 0o700, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_TRUE(tr_sys_dir_create(path1, TR_SYS_DIR_CREATE_PARENTS, 0700, &error));
    EXPECT_TRUE!(tr_sys_dir_create__2(&path1, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     tr_sys_path_remove(path2);
    tr_sys_path_remove__2(&path2, None);
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//| }
});
//|
//| TEST_F(FileTest, dirCreateTemp)
//| {
TEST_F!(FileTest, dirCreateTemp, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto path = tr_pathbuf{ test_dir, "/test-XXXXXX" };
    let mut path = tr_pathbuf::new__2((&test_dir, sv!("/test-XXXXXX")));
//|     EXPECT_TRUE(tr_sys_dir_create_temp(std::data(path), &error));
    let mut tmpl: Vec<u8> = path.sv().to_vec();
    let created = tr_sys_dir_create_temp(&mut tmpl, Some(&mut error));
    path.assign((&tmpl[..],));
    EXPECT_TRUE!(created);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     tr_sys_path_remove(path);
    tr_sys_path_remove__2(&path, None);
//|
//|     path.assign(test_dir, "/path-does-not-exist/test-XXXXXX");
    path.assign((&test_dir, sv!("/path-does-not-exist/test-XXXXXX")));
//|     EXPECT_FALSE(tr_sys_dir_create_temp(std::data(path), &error));
    let mut tmpl: Vec<u8> = path.sv().to_vec();
    EXPECT_FALSE!(tr_sys_dir_create_temp(&mut tmpl, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//| }
});
//|
//| TEST_F(FileTest, dirRead)
//| {
TEST_F!(FileTest, dirRead, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const path1 = tr_pathbuf{ test_dir, "/a"sv };
    let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));
//|     auto const path2 = tr_pathbuf{ test_dir, "/b"sv };
    let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));
//|
//|     auto have1 = bool{};
    let mut have1: bool = false;
//|     auto have2 = bool{};
    let mut have2: bool = false;
//|     testDirReadImpl(test_dir, &have1, &have2);
    FileTest::testDirReadImpl(&test_dir, &mut have1, &mut have2);
//|     EXPECT_FALSE(have1);
    EXPECT_FALSE!(have1);
//|     EXPECT_FALSE(have2);
    EXPECT_FALSE!(have2);
//|
//|     createFileWithContents(path1, "test");
    SandboxedTest::createFileWithContents__3(path1.sv(), c"test".as_ptr() as *const c_void);
//|     testDirReadImpl(test_dir, &have1, &have2);
    FileTest::testDirReadImpl(&test_dir, &mut have1, &mut have2);
//|     EXPECT_TRUE(have1);
    EXPECT_TRUE!(have1);
//|     EXPECT_FALSE(have2);
    EXPECT_FALSE!(have2);
//|
//|     createFileWithContents(path2, "test");
    SandboxedTest::createFileWithContents__3(path2.sv(), c"test".as_ptr() as *const c_void);
//|     testDirReadImpl(test_dir, &have1, &have2);
    FileTest::testDirReadImpl(&test_dir, &mut have1, &mut have2);
//|     EXPECT_TRUE(have1);
    EXPECT_TRUE!(have1);
//|     EXPECT_TRUE(have2);
    EXPECT_TRUE!(have2);
//|
//|     tr_sys_path_remove(path1);
    tr_sys_path_remove__2(&path1, None);
//|     testDirReadImpl(test_dir, &have1, &have2);
    FileTest::testDirReadImpl(&test_dir, &mut have1, &mut have2);
//|     EXPECT_FALSE(have1);
    EXPECT_FALSE!(have1);
//|     EXPECT_TRUE(have2);
    EXPECT_TRUE!(have2);
//| }
});
//|
//| TEST_F(FileTest, dirOpen)
//| {
TEST_F!(FileTest, dirOpen, |this| {
//|     auto const test_dir = createTestDir(currentTestName());
    let test_dir = this.createTestDir(&SandboxedTest::currentTestName());
//|
//|     auto const file = tr_pathbuf{ test_dir, "/foo.fxt" };
    let file = tr_pathbuf::new__2((&test_dir, sv!("/foo.fxt")));
//|     auto constexpr Contents = "hello, world!"sv;
    const Contents: &[u8] = sv!("hello, world!");
//|     createFileWithContents(file, std::data(Contents), std::size(Contents));
    SandboxedTest::createFileWithContents(file.sv(), Contents.as_ptr() as *const c_void, Contents.len());
//|
//|     // path does not exist
//|     auto err = tr_error{};
    let mut err = tr_error::new();
//|     auto odir = tr_sys_dir_open("/no/such/path", &err);
    let mut odir = tr_sys_dir_open(sv!("/no/such/path"), Some(&mut err));
//|     EXPECT_EQ(TR_BAD_SYS_DIR, odir);
    EXPECT_EQ!(TR_BAD_SYS_DIR, odir);
//|     EXPECT_TRUE(err);
    EXPECT_TRUE!(err.operator_bool());
//|     err = {};
    err = tr_error::new();
//|
//|     // path is not a directory
//|     odir = tr_sys_dir_open(file, &err);
    odir = tr_sys_dir_open(file.sv(), Some(&mut err));
//|     EXPECT_EQ(TR_BAD_SYS_DIR, odir);
    EXPECT_EQ!(TR_BAD_SYS_DIR, odir);
//|     EXPECT_TRUE(err);
    EXPECT_TRUE!(err.operator_bool());
//|     err = {};
    err = tr_error::new();
//|
//|     // path exists and is readable
//|     odir = tr_sys_dir_open(test_dir, &err);
    odir = tr_sys_dir_open(test_dir.sv(), Some(&mut err));
//|     EXPECT_NE(TR_BAD_SYS_DIR, odir);
    EXPECT_NE!(TR_BAD_SYS_DIR, odir);
//|     EXPECT_FALSE(err);
    EXPECT_FALSE!(err.operator_bool());
//|     auto files = std::set<std::string>{};
    let mut files = std::collections::BTreeSet::<Vec<u8>>::new();
//|     for (;;)
//|     {
    loop {
//|         char const* const filename = tr_sys_dir_read_name(odir, &err);
        let mut odir_h = odir;
        let filename = tr_sys_dir_read_name(&mut odir_h, Some(&mut err));
//|         if (filename == nullptr)
//|         {
        let Some(filename) = filename else {
//|             break;
            break;
//|         }
        };
//|         files.insert(filename);
        files.insert(filename.to_bytes().to_vec());
//|     }
    }
//|     EXPECT_EQ(3U, std::size(files));
    EXPECT_EQ!(3, files.len());
//|     EXPECT_FALSE(err) << err;
    EXPECT_FALSE!(err.operator_bool(); err);
//|     EXPECT_TRUE(tr_sys_dir_close(odir, &err));
    EXPECT_TRUE!(tr_sys_dir_close(odir, Some(&mut err)));
//|     EXPECT_FALSE(err) << err;
    EXPECT_FALSE!(err.operator_bool(); err);
//| }
});
//|
//| } // namespace libtransmission::test
