use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: tests/libtransmission/copy-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstring>
use libc;
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class CopyTest : public SandboxedTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     void testImpl(char const* filename1, char const* filename2, size_t const file_length)
//|     {
impl CopyTest {
    pub(crate) fn testImpl(&mut self, filename1: *const c_char, filename2: *const c_char, file_length: usize) {
//|         auto const path1 = tr_pathbuf{ sandboxDir(), '/', filename1 };
        let path1 = tr_pathbuf::new__2((&self.base.sandboxDir(), &b'/', &(filename1 as *const u8)));
//|
//|         /* Create a file. */
//|         auto contents = std::vector<char>{};
        let mut contents: Vec<u8> = Vec::new();
//|         contents.resize(file_length);
        contents.resize(file_length, 0);
//|         tr_rand_buffer(std::data(contents), std::size(contents));
        tr_rand_buffer(contents.as_mut_ptr() as *mut c_void, contents.len());
//|         createFileWithContents(path1, std::data(contents), std::size(contents));
        SandboxedTest::createFileWithContents(path1.sv(), contents.as_ptr() as *const c_void, contents.len());
//|
//|         auto const path2 = tr_pathbuf{ sandboxDir(), '/', filename2 };
        let path2 = tr_pathbuf::new__2((&self.base.sandboxDir(), &b'/', &(filename2 as *const u8)));
//|
//|         /* Copy it. */
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         EXPECT_TRUE(tr_sys_path_copy(path1, path2, &error));
        EXPECT_TRUE!(tr_sys_path_copy(path1.c_str() as *const c_char, path2.c_str() as *const c_char, Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|
//|         EXPECT_TRUE(filesAreIdentical(path1, path2));
        EXPECT_TRUE!(CopyTest::filesAreIdentical(path1.sv(), path2.sv()));
//|
//|         /* Dispose of those files that we created. */
//|         tr_sys_path_remove(path1);
        tr_sys_path_remove__2(&path1, None);
//|         tr_sys_path_remove(path2);
        tr_sys_path_remove__2(&path2, None);
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     static uint64_t fillBufferFromFd(tr_sys_file_t fd, uint64_t bytes_remaining, char* buf, size_t buf_len)
//|     {
impl CopyTest {
    fn fillBufferFromFd(fd: tr_sys_file_t, mut bytes_remaining: u64, buf: *mut u8, buf_len: usize) -> u64 {
//|         memset(buf, 0, buf_len);
        // SAFETY: buf points to buf_len writable bytes, as the caller guarantees.
        unsafe { libc::memset(buf as *mut c_void, 0, buf_len) };
//|
//|         size_t buf_pos = 0;
        let mut buf_pos: usize = 0;
//|         while (buf_pos < buf_len && bytes_remaining > 0)
//|         {
        while buf_pos < buf_len && bytes_remaining > 0 {
//|             uint64_t const chunk_size = std::min(uint64_t{ buf_len - buf_pos }, bytes_remaining);
            let chunk_size: u64 = std::cmp::min(buf_len.wrapping_sub(buf_pos) as u64, bytes_remaining);
//|             uint64_t bytes_read = 0;
            let mut bytes_read: u64 = 0;
//|
//|             tr_sys_file_read(fd, buf + buf_pos, chunk_size, &bytes_read);
            // SAFETY: buf_pos < buf_len, so buf.add(buf_pos) stays inside the buffer.
            tr_sys_file_read(fd, unsafe { buf.add(buf_pos) } as *mut c_void, chunk_size, Some(&mut bytes_read), None);
//|
//|             EXPECT_LE(buf_pos + bytes_read, buf_len);
            EXPECT_LE!(buf_pos.wrapping_add(bytes_read as usize), buf_len);
//|             EXPECT_LE(bytes_read, bytes_remaining);
            EXPECT_LE!(bytes_read, bytes_remaining);
//|             buf_pos += bytes_read;
            buf_pos = buf_pos.wrapping_add(bytes_read as usize);
//|             bytes_remaining -= bytes_read;
            bytes_remaining = bytes_remaining.wrapping_sub(bytes_read);
//|         }
        }
//|
//|         return bytes_remaining;
        return bytes_remaining;
//|     }
    }
}
//|
//|     static bool filesAreIdentical(std::string_view filename1, std::string_view filename2)
//|     {
impl CopyTest {
    fn filesAreIdentical(filename1: &[u8], filename2: &[u8]) -> bool {
//|         auto contents1 = std::vector<char>{};
        let mut contents1: Vec<u8> = Vec::new();
//|         auto contents2 = std::vector<char>{};
        let mut contents2: Vec<u8> = Vec::new();
//|         return tr_file_read(filename1, contents1) && tr_file_read(filename2, contents2) && contents1 == contents2;
        return tr_file_read(filename1, &mut contents1, None) && tr_file_read(filename2, &mut contents2, None) && contents1 == contents2;
//|     }
    }
}
//| };
#[repr(C)]
pub struct CopyTest {
    pub base: SandboxedTest,
}
impl Fixture for CopyTest {
    fn __new() -> Self {
        CopyTest { base: SandboxedTest::__new() }
    }
    fn SetUpTestSuite() { SandboxedTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(CopyTest, copy)
//| {
TEST_F!(CopyTest, copy, |this| {
//|     char const* filename1 = "orig-blob.txt";
    let filename1: *const c_char = c"orig-blob.txt".as_ptr();
//|     char const* filename2 = "copy-blob.txt";
    let filename2: *const c_char = c"copy-blob.txt".as_ptr();
//|     auto const random_file_length = 1024 * 1024 * 10;
    let random_file_length = 1024 * 1024 * 10;
//|
//|     testImpl(filename1, filename2, random_file_length);
    this.testImpl(filename1, filename2, random_file_length as usize);
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
