use crate::*;
use std::ffi::{c_char, c_void};
use crate::shim::*;

// [no-equivalent: BUG-49 (A12-B18) EnvGuard] Sets or unsets one environment variable and restores the previous value on drop (also on panic).
// The guards of all threads share one process-wide lock (re-entrant per thread, so one test may hold several guards), which
// makes tests that change HOME, XDG_*, TZ and so on safe under RUST_TEST_THREADS > 1. std::env::set_var is a safe fn in edition 2021.
pub struct EnvGuard {
    key: std::ffi::OsString,
    previous: Option<std::ffi::OsString>,
}

static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static ENV_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ENV_HELD: std::cell::RefCell<Option<std::sync::MutexGuard<'static, ()>>> = const { std::cell::RefCell::new(None) };
}

impl EnvGuard {
    fn acquire(key: &std::ffi::OsStr) -> Self {
        if ENV_DEPTH.with(|d| d.get()) == 0 {
            let g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            ENV_HELD.with(|h| *h.borrow_mut() = Some(g));
        }
        ENV_DEPTH.with(|d| d.set(d.get() + 1));
        Self { key: key.to_os_string(), previous: std::env::var_os(key) }
    }

    pub fn set<K: AsRef<std::ffi::OsStr>, V: AsRef<std::ffi::OsStr>>(key: K, value: V) -> Self {
        let guard = Self::acquire(key.as_ref());
        std::env::set_var(key.as_ref(), value.as_ref());
        guard
    }

    pub fn unset<K: AsRef<std::ffi::OsStr>>(key: K) -> Self {
        let guard = Self::acquire(key.as_ref());
        std::env::remove_var(key.as_ref());
        guard
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.previous {
            Some(v) => std::env::set_var(&self.key, v),
            None => std::env::remove_var(&self.key),
        }
        ENV_DEPTH.with(|d| d.set(d.get() - 1));
        if ENV_DEPTH.with(|d| d.get()) == 0 {
            ENV_HELD.with(|h| *h.borrow_mut() = None);
        }
    }
}
//@ upstream: tests/libtransmission/utils-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cmath> // sqrt()
// [no-equivalent: #include of C++ standard library]
//| #include <cstdlib> // setenv(), unsetenv()
use libc;
//| #include <cstring>
// [no-equivalent: already imported]
//| #include <iostream>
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
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #define setenv(key, value, unused) SetEnvironmentVariableA(key, value)
//| #define unsetenv(key) SetEnvironmentVariableA(key, nullptr)
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h> // tr_rand_int()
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
//| using UtilsTest = ::libtransmission::test::TransmissionTest;
pub type UtilsTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(UtilsTest, trStrvContains)
//| {
TEST_F!(UtilsTest, trStrvContains, |this| {
//|     EXPECT_FALSE(tr_strv_contains("a test is this"sv, "TEST"sv));
    EXPECT_FALSE!(tr_strv_contains(sv!("a test is this"), sv!("TEST")));
//|     EXPECT_FALSE(tr_strv_contains("test"sv, "testt"sv));
    EXPECT_FALSE!(tr_strv_contains(sv!("test"), sv!("testt")));
//|     EXPECT_FALSE(tr_strv_contains("test"sv, "this is a test"sv));
    EXPECT_FALSE!(tr_strv_contains(sv!("test"), sv!("this is a test")));
//|     EXPECT_TRUE(tr_strv_contains(" test "sv, "tes"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!(" test "), sv!("tes")));
//|     EXPECT_TRUE(tr_strv_contains(" test"sv, "test"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!(" test"), sv!("test")));
//|     EXPECT_TRUE(tr_strv_contains("a test is this"sv, "test"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("a test is this"), sv!("test")));
//|     EXPECT_TRUE(tr_strv_contains("test "sv, "test"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("test "), sv!("test")));
//|     EXPECT_TRUE(tr_strv_contains("test"sv, ""sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("test"), sv!("")));
//|     EXPECT_TRUE(tr_strv_contains("test"sv, "t"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("test"), sv!("t")));
//|     EXPECT_TRUE(tr_strv_contains("test"sv, "te"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("test"), sv!("te")));
//|     EXPECT_TRUE(tr_strv_contains("test"sv, "test"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("test"), sv!("test")));
//|     EXPECT_TRUE(tr_strv_contains("this is a test"sv, "test"sv));
    EXPECT_TRUE!(tr_strv_contains(sv!("this is a test"), sv!("test")));
//|     EXPECT_TRUE(tr_strv_contains(""sv, ""sv));
    EXPECT_TRUE!(tr_strv_contains(sv!(""), sv!("")));
//| }
});
//|
//| TEST_F(UtilsTest, trStrvStartsWith)
//| {
TEST_F!(UtilsTest, trStrvStartsWith, |this| {
//|     EXPECT_FALSE(tr_strv_starts_with(""sv, "this is a string"sv));
    EXPECT_FALSE!(tr_strv_starts_with__2(sv!(""), sv!("this is a string")));
//|     EXPECT_FALSE(tr_strv_starts_with("this is a strin"sv, "this is a string"sv));
    EXPECT_FALSE!(tr_strv_starts_with__2(sv!("this is a strin"), sv!("this is a string")));
//|     EXPECT_FALSE(tr_strv_starts_with("this is a strin"sv, "this is a string"sv));
    EXPECT_FALSE!(tr_strv_starts_with__2(sv!("this is a strin"), sv!("this is a string")));
//|     EXPECT_FALSE(tr_strv_starts_with("this is a string"sv, " his is a string"sv));
    EXPECT_FALSE!(tr_strv_starts_with__2(sv!("this is a string"), sv!(" his is a string")));
//|     EXPECT_FALSE(tr_strv_starts_with("this is a string"sv, "his is a string"sv));
    EXPECT_FALSE!(tr_strv_starts_with__2(sv!("this is a string"), sv!("his is a string")));
//|     EXPECT_FALSE(tr_strv_starts_with("this is a string"sv, "string"sv));
    EXPECT_FALSE!(tr_strv_starts_with__2(sv!("this is a string"), sv!("string")));
//|     EXPECT_TRUE(tr_strv_starts_with(""sv, ""sv));
    EXPECT_TRUE!(tr_strv_starts_with__2(sv!(""), sv!("")));
//|     EXPECT_TRUE(tr_strv_starts_with("this is a string"sv, ""sv));
    EXPECT_TRUE!(tr_strv_starts_with__2(sv!("this is a string"), sv!("")));
//|     EXPECT_TRUE(tr_strv_starts_with("this is a string"sv, "this "sv));
    EXPECT_TRUE!(tr_strv_starts_with__2(sv!("this is a string"), sv!("this ")));
//|     EXPECT_TRUE(tr_strv_starts_with("this is a string"sv, "this is"sv));
    EXPECT_TRUE!(tr_strv_starts_with__2(sv!("this is a string"), sv!("this is")));
//|     EXPECT_TRUE(tr_strv_starts_with("this is a string"sv, "this"sv));
    EXPECT_TRUE!(tr_strv_starts_with__2(sv!("this is a string"), sv!("this")));
//| }
});
//|
//| TEST_F(UtilsTest, trStrvEndsWith)
//| {
TEST_F!(UtilsTest, trStrvEndsWith, |this| {
//|     EXPECT_FALSE(tr_strv_ends_with(""sv, "string"sv));
    EXPECT_FALSE!(tr_strv_ends_with(sv!(""), sv!("string")));
//|     EXPECT_FALSE(tr_strv_ends_with("this is a string"sv, "alphabet"sv));
    EXPECT_FALSE!(tr_strv_ends_with(sv!("this is a string"), sv!("alphabet")));
//|     EXPECT_FALSE(tr_strv_ends_with("this is a string"sv, "strin"sv));
    EXPECT_FALSE!(tr_strv_ends_with(sv!("this is a string"), sv!("strin")));
//|     EXPECT_FALSE(tr_strv_ends_with("this is a string"sv, "this is"sv));
    EXPECT_FALSE!(tr_strv_ends_with(sv!("this is a string"), sv!("this is")));
//|     EXPECT_FALSE(tr_strv_ends_with("this is a string"sv, "this"sv));
    EXPECT_FALSE!(tr_strv_ends_with(sv!("this is a string"), sv!("this")));
//|     EXPECT_FALSE(tr_strv_ends_with("tring"sv, "string"sv));
    EXPECT_FALSE!(tr_strv_ends_with(sv!("tring"), sv!("string")));
//|     EXPECT_TRUE(tr_strv_ends_with(""sv, ""sv));
    EXPECT_TRUE!(tr_strv_ends_with(sv!(""), sv!("")));
//|     EXPECT_TRUE(tr_strv_ends_with("this is a string"sv, " string"sv));
    EXPECT_TRUE!(tr_strv_ends_with(sv!("this is a string"), sv!(" string")));
//|     EXPECT_TRUE(tr_strv_ends_with("this is a string"sv, ""sv));
    EXPECT_TRUE!(tr_strv_ends_with(sv!("this is a string"), sv!("")));
//|     EXPECT_TRUE(tr_strv_ends_with("this is a string"sv, "a string"sv));
    EXPECT_TRUE!(tr_strv_ends_with(sv!("this is a string"), sv!("a string")));
//|     EXPECT_TRUE(tr_strv_ends_with("this is a string"sv, "g"sv));
    EXPECT_TRUE!(tr_strv_ends_with(sv!("this is a string"), sv!("g")));
//|     EXPECT_TRUE(tr_strv_ends_with("this is a string"sv, "string"sv));
    EXPECT_TRUE!(tr_strv_ends_with(sv!("this is a string"), sv!("string")));
//| }
});
//|
//| TEST_F(UtilsTest, trStrvSep)
//| {
TEST_F!(UtilsTest, trStrvSep, |this| {
//|     auto constexpr Delim = ',';
    const Delim: u8 = b',';
//|
//|     auto sv = "token1,token2,token3"sv;
    let mut sv: &[u8] = sv!("token1,token2,token3");
//|     EXPECT_EQ("token1"sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!("token1"), tr_strv_sep__3(&mut sv, Delim));
//|     EXPECT_EQ("token2"sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!("token2"), tr_strv_sep__3(&mut sv, Delim));
//|     EXPECT_EQ("token3"sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!("token3"), tr_strv_sep__3(&mut sv, Delim));
//|     EXPECT_EQ(""sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!(""), tr_strv_sep__3(&mut sv, Delim));
//|
//|     sv = " token1,token2"sv;
    sv = sv!(" token1,token2");
//|     EXPECT_EQ(" token1"sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!(" token1"), tr_strv_sep__3(&mut sv, Delim));
//|     EXPECT_EQ("token2"sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!("token2"), tr_strv_sep__3(&mut sv, Delim));
//|
//|     sv = "token1;token2"sv;
    sv = sv!("token1;token2");
//|     EXPECT_EQ("token1;token2"sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!("token1;token2"), tr_strv_sep__3(&mut sv, Delim));
//|     EXPECT_EQ(""sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!(""), tr_strv_sep__3(&mut sv, Delim));
//|
//|     sv = ""sv;
    sv = sv!("");
//|     EXPECT_EQ(""sv, tr_strv_sep(&sv, Delim));
    EXPECT_EQ!(sv!(""), tr_strv_sep__3(&mut sv, Delim));
//| }
});
//|
//| TEST_F(UtilsTest, trStrvStrip)
//| {
TEST_F!(UtilsTest, trStrvStrip, |this| {
//|     EXPECT_EQ(""sv, tr_strv_strip("              "sv));
    EXPECT_EQ!(sv!(""), tr_strv_strip(sv!("              ")));
//|     EXPECT_EQ("test test"sv, tr_strv_strip("    test test     "sv));
    EXPECT_EQ!(sv!("test test"), tr_strv_strip(sv!("    test test     ")));
//|     EXPECT_EQ("test"sv, tr_strv_strip("   test     "sv));
    EXPECT_EQ!(sv!("test"), tr_strv_strip(sv!("   test     ")));
//|     EXPECT_EQ("test"sv, tr_strv_strip("   test "sv));
    EXPECT_EQ!(sv!("test"), tr_strv_strip(sv!("   test ")));
//|     EXPECT_EQ("test"sv, tr_strv_strip(" test       "sv));
    EXPECT_EQ!(sv!("test"), tr_strv_strip(sv!(" test       ")));
//|     EXPECT_EQ("test"sv, tr_strv_strip(" test "sv));
    EXPECT_EQ!(sv!("test"), tr_strv_strip(sv!(" test ")));
//|     EXPECT_EQ("test"sv, tr_strv_strip("test"sv));
    EXPECT_EQ!(sv!("test"), tr_strv_strip(sv!("test")));
//| }
});
//|
//| TEST_F(UtilsTest, strvReplaceInvalid)
//| {
TEST_F!(UtilsTest, strvReplaceInvalid, |this| {
//|     auto in = "hello world"sv;
    let mut r#in: &[u8] = sv!("hello world");
//|     auto out = tr_strv_replace_invalid(in);
    let mut out = tr_strv_replace_invalid(r#in, 0xFFFD);
//|     EXPECT_EQ(in, out);
    EXPECT_EQ!(r#in, out);
//|
//|     in = "hello world"sv;
    r#in = sv!("hello world");
//|     out = tr_strv_replace_invalid(in.substr(0, 5));
    out = tr_strv_replace_invalid(&r#in[0..5], 0xFFFD);
//|     EXPECT_EQ("hello"sv, out);
    EXPECT_EQ!(sv!("hello"), out);
//|
//|     // this version is not utf-8 (but cp866)
//|     in = "\x92\xE0\xE3\xA4\xAD\xAE \xA1\xEB\xE2\xEC \x81\xAE\xA3\xAE\xAC"sv;
    r#in = b"\x92\xE0\xE3\xA4\xAD\xAE \xA1\xEB\xE2\xEC \x81\xAE\xA3\xAE\xAC";
//|     out = tr_strv_replace_invalid(in, '?');
    out = tr_strv_replace_invalid(r#in, b'?' as u32);
//|     EXPECT_EQ(17U, std::size(out));
    EXPECT_EQ!(17, out.len());
//|     EXPECT_EQ(out, tr_strv_replace_invalid(out));
    EXPECT_EQ!(out, tr_strv_replace_invalid(&out, 0xFFFD));
//|
//|     // same string, but utf-8 clean
//|     in = "Трудно быть Богом"sv;
    r#in = sv!("Трудно быть Богом");
//|     out = tr_strv_replace_invalid(in);
    out = tr_strv_replace_invalid(r#in, 0xFFFD);
//|     EXPECT_NE(0U, std::size(out));
    EXPECT_NE!(0, out.len());
//|     EXPECT_EQ(out, tr_strv_replace_invalid(out));
    EXPECT_EQ!(out, tr_strv_replace_invalid(&out, 0xFFFD));
//|     EXPECT_EQ(in, out);
    EXPECT_EQ!(r#in, out);
//|
//|     // https://trac.transmissionbt.com/ticket/6064
//|     // This was a fuzzer-generated string that crashed Transmission.
//|     // Even invalid strings shouldn't cause a crash.
//|     in = "\xF4\x00\x81\x82"sv;
    r#in = b"\xF4\x00\x81\x82";
//|     out = tr_strv_replace_invalid(in);
    out = tr_strv_replace_invalid(r#in, 0xFFFD);
//|     EXPECT_NE(0U, std::size(out));
    EXPECT_NE!(0, out.len());
//|     EXPECT_EQ(out, tr_strv_replace_invalid(out));
    EXPECT_EQ!(out, tr_strv_replace_invalid(&out, 0xFFFD));
//|
//|     in = "\xF4\x33\x81\x82"sv;
    r#in = b"\xF4\x33\x81\x82";
//|     out = tr_strv_replace_invalid(in, '?');
    out = tr_strv_replace_invalid(r#in, b'?' as u32);
//|     EXPECT_NE(nullptr, out.data());
    EXPECT_NE!(std::ptr::null::<u8>(), out.as_ptr());
//|     EXPECT_EQ(4U, std::size(out));
    EXPECT_EQ!(4, out.len());
//|     EXPECT_EQ(out, tr_strv_replace_invalid(out));
    EXPECT_EQ!(out, tr_strv_replace_invalid(&out, 0xFFFD));
//| }
});
//|
//| TEST_F(UtilsTest, strvConvertUtf8Fuzz)
//| {
TEST_F!(UtilsTest, strvConvertUtf8Fuzz, |this| {
//|     auto buf = std::vector<char>{};
    let mut buf: Vec<u8> = Vec::new();
//|     for (size_t i = 0; i < 1000; ++i)
//|     {
    for _ in 0..1000 {
//|         buf.resize(tr_rand_int(4096U));
        buf.resize(tr_rand_int::<u32>(4096) as usize, 0);
//|         tr_rand_buffer(std::data(buf), std::size(buf));
        tr_rand_buffer_slice(&mut buf);
//|         auto const out = tr_strv_convert_utf8({ std::data(buf), std::size(buf) });
        let out = tr_strv_convert_utf8(&buf);
//|         EXPECT_EQ(out, tr_strv_convert_utf8(out));
        EXPECT_EQ!(out, tr_strv_convert_utf8(&out));
//|     }
}
//| }
});
//|
//| TEST_F(UtilsTest, trParseNumberRange)
//| {
TEST_F!(UtilsTest, trParseNumberRange, |this| {
//|     auto const tostring = [](std::vector<int> const& v)
//|     {
    let tostring = |v: &Vec<i32>| -> Vec<u8> {
//|         std::stringstream ss;
        let mut ss: Vec<u8> = Vec::new();
//|         for (auto const& i : v)
//|         {
        for i in v.iter() {
//|             ss << i << ' ';
            bwrite!(ss, "{} ", i);
//|         }
        }
//|         return ss.str();
        return ss;
//|     };
    };
//|
//|     auto numbers = tr_num_parse_range("1-10,13,16-19"sv);
    let mut numbers = tr_num_parse_range(sv!("1-10,13,16-19"), usize::MAX);
//|     EXPECT_EQ(std::string("1 2 3 4 5 6 7 8 9 10 13 16 17 18 19 "), tostring(numbers));
    EXPECT_EQ!(b"1 2 3 4 5 6 7 8 9 10 13 16 17 18 19 ".to_vec(), tostring(&numbers));
//|
//|     numbers = tr_num_parse_range("1-5,3-7,2-6"sv);
    numbers = tr_num_parse_range(sv!("1-5,3-7,2-6"), usize::MAX);
//|     EXPECT_EQ(std::string("1 2 3 4 5 6 7 "), tostring(numbers));
    EXPECT_EQ!(b"1 2 3 4 5 6 7 ".to_vec(), tostring(&numbers));
//|
//|     numbers = tr_num_parse_range("1-Hello"sv);
    numbers = tr_num_parse_range(sv!("1-Hello"), usize::MAX);
//|     auto const empty_string = std::string{};
    let empty_string: Vec<u8> = Vec::new();
//|     EXPECT_EQ(empty_string, tostring(numbers));
    EXPECT_EQ!(empty_string, tostring(&numbers));
//|
//|     numbers = tr_num_parse_range("1-"sv);
    numbers = tr_num_parse_range(sv!("1-"), usize::MAX);
//|     EXPECT_EQ(empty_string, tostring(numbers));
    EXPECT_EQ!(empty_string, tostring(&numbers));
//|
//|     numbers = tr_num_parse_range("Hello"sv);
    numbers = tr_num_parse_range(sv!("Hello"), usize::MAX);
//|     EXPECT_EQ(empty_string, tostring(numbers));
    EXPECT_EQ!(empty_string, tostring(&numbers));
//| }
});
//|
//| TEST_F(UtilsTest, trStrlower)
//| {
TEST_F!(UtilsTest, trStrlower, |this| {
//|     EXPECT_EQ(""sv, tr_strlower(""sv));
    EXPECT_EQ!(sv!(""), tr_strlower(sv!("")));
//|     EXPECT_EQ("apple"sv, tr_strlower("APPLE"sv));
    EXPECT_EQ!(sv!("apple"), tr_strlower(sv!("APPLE")));
//|     EXPECT_EQ("apple"sv, tr_strlower("Apple"sv));
    EXPECT_EQ!(sv!("apple"), tr_strlower(sv!("Apple")));
//|     EXPECT_EQ("apple"sv, tr_strlower("aPPLe"sv));
    EXPECT_EQ!(sv!("apple"), tr_strlower(sv!("aPPLe")));
//|     EXPECT_EQ("apple"sv, tr_strlower("applE"sv));
    EXPECT_EQ!(sv!("apple"), tr_strlower(sv!("applE")));
//|     EXPECT_EQ("hello"sv, tr_strlower("HELLO"sv));
    EXPECT_EQ!(sv!("hello"), tr_strlower(sv!("HELLO")));
//|     EXPECT_EQ("hello"sv, tr_strlower("hello"sv));
    EXPECT_EQ!(sv!("hello"), tr_strlower(sv!("hello")));
//| }
});
//|
//| TEST_F(UtilsTest, truncd)
//| {
TEST_F!(UtilsTest, truncd, |this| {
//|     EXPECT_EQ("100.00%"sv, fmt::format("{:.2f}%", 99.999));
    EXPECT_EQ!(sv!("100.00%"), bformat!("{:.2}%", 99.999));
//|     EXPECT_EQ("99.99%"sv, fmt::format("{:.2f}%", tr_truncd(99.999, 2)));
    EXPECT_EQ!(sv!("99.99%"), bformat!("{:.2}%", tr_truncd(99.999, 2)));
//|     EXPECT_EQ("403650.6562"sv, fmt::format("{:.4f}", tr_truncd(403650.656250, 4)));
    EXPECT_EQ!(sv!("403650.6562"), bformat!("{:.4}", tr_truncd(403650.656250, 4)));
//|     EXPECT_EQ("2.15"sv, fmt::format("{:.2f}", tr_truncd(2.15, 2)));
    EXPECT_EQ!(sv!("2.15"), bformat!("{:.2}", tr_truncd(2.15, 2)));
//|     EXPECT_EQ("2.05"sv, fmt::format("{:.2f}", tr_truncd(2.05, 2)));
    EXPECT_EQ!(sv!("2.05"), bformat!("{:.2}", tr_truncd(2.05, 2)));
//|     EXPECT_EQ("3.33"sv, fmt::format("{:.2f}", tr_truncd(3.333333, 2)));
    EXPECT_EQ!(sv!("3.33"), bformat!("{:.2}", tr_truncd(3.333333, 2)));
//|     EXPECT_EQ("3"sv, fmt::format("{:.0f}", tr_truncd(3.333333, 0)));
    EXPECT_EQ!(sv!("3"), bformat!("{:.0}", tr_truncd(3.333333, 0)));
//|     EXPECT_EQ("3"sv, fmt::format("{:.0f}", tr_truncd(3.9999, 0)));
    EXPECT_EQ!(sv!("3"), bformat!("{:.0}", tr_truncd(3.9999, 0)));
//|
//| #if !(defined(_MSC_VER) || (defined(__MINGW32__) && defined(__MSVCRT__)))
// [no-equivalent: preprocessor directive]
//|     /* FIXME: MSCVRT behaves differently in case of nan */
//|     auto const nan = sqrt(-1.0);
    let nan = (-1.0f64).sqrt();
//|     auto const nanstr = fmt::format("{:.2f}", tr_truncd(nan, 2));
    let nanstr = bformat!("{:.2}", tr_truncd(nan, 2));
//|     EXPECT_TRUE(strstr(nanstr.c_str(), "nan") != nullptr || strstr(nanstr.c_str(), "NaN") != nullptr);
    // [gap: libc strstr on a text with no NUL is a window search]
    let uv1 = nanstr.windows(3).any(|w| w == b"nan");
    let uv2 = nanstr.windows(3).any(|w| w == b"NaN");
    EXPECT_TRUE!(uv1 || uv2);
//| #endif
// [no-equivalent: preprocessor directive]
//| }
});
//|
//| TEST_F(UtilsTest, env)
//| {
TEST_F!(UtilsTest, env, |this| {
//|     char const* test_key = "TR_TEST_ENV";
    let test_key: *const c_char = c"TR_TEST_ENV".as_ptr();
    let test_key_sv: &[u8] = c"TR_TEST_ENV".to_bytes();
//|
//|     unsetenv(test_key);
    // EnvGuard restores the value TR_TEST_ENV had before the test, also when an assertion panics (A12-B18)
    let _g1 = EnvGuard::unset("TR_TEST_ENV");
//|
//|     EXPECT_FALSE(tr_env_key_exists(test_key));
    EXPECT_FALSE!(tr_env_key_exists_cstr(c"TR_TEST_ENV"));
//|     EXPECT_EQ(""sv, tr_env_get_string(test_key));
    EXPECT_EQ!(sv!(""), tr_env_get_string(test_key_sv, sv!("")));
//|     EXPECT_EQ("a"sv, tr_env_get_string(test_key, "a"sv));
    EXPECT_EQ!(sv!("a"), tr_env_get_string(test_key_sv, sv!("a")));
//|
//|     setenv(test_key, "", 1);
    let _g2 = EnvGuard::set("TR_TEST_ENV", "");
//|
//|     EXPECT_TRUE(tr_env_key_exists(test_key));
    EXPECT_TRUE!(tr_env_key_exists_cstr(c"TR_TEST_ENV"));
//|     EXPECT_EQ("", tr_env_get_string(test_key, ""));
    EXPECT_EQ!(b"".to_vec(), tr_env_get_string(test_key_sv, sv!("")));
//|     EXPECT_EQ("", tr_env_get_string(test_key, "b"));
    EXPECT_EQ!(b"".to_vec(), tr_env_get_string(test_key_sv, sv!("b")));
//|
//|     setenv(test_key, "135", 1);
    let _g3 = EnvGuard::set("TR_TEST_ENV", "135");
//|
//|     EXPECT_TRUE(tr_env_key_exists(test_key));
    EXPECT_TRUE!(tr_env_key_exists_cstr(c"TR_TEST_ENV"));
//|     EXPECT_EQ("135", tr_env_get_string(test_key, ""));
    EXPECT_EQ!(b"135".to_vec(), tr_env_get_string(test_key_sv, sv!("")));
//|     EXPECT_EQ("135", tr_env_get_string(test_key, "c"));
    EXPECT_EQ!(b"135".to_vec(), tr_env_get_string(test_key_sv, sv!("c")));
//| }
});
//|
//| TEST_F(UtilsTest, mimeTypes)
//| {
TEST_F!(UtilsTest, mimeTypes, |this| {
//|     EXPECT_EQ("audio/x-flac"sv, tr_get_mime_type_for_filename("music.flac"sv));
    EXPECT_EQ!(sv!("audio/x-flac"), tr_get_mime_type_for_filename(sv!("music.flac")));
//|     EXPECT_EQ("audio/x-flac"sv, tr_get_mime_type_for_filename("music.FLAC"sv));
    EXPECT_EQ!(sv!("audio/x-flac"), tr_get_mime_type_for_filename(sv!("music.FLAC")));
//|     EXPECT_EQ("video/x-msvideo"sv, tr_get_mime_type_for_filename(".avi"sv));
    EXPECT_EQ!(sv!("video/x-msvideo"), tr_get_mime_type_for_filename(sv!(".avi")));
//|     EXPECT_EQ("video/x-msvideo"sv, tr_get_mime_type_for_filename("/path/to/FILENAME.AVI"sv));
    EXPECT_EQ!(sv!("video/x-msvideo"), tr_get_mime_type_for_filename(sv!("/path/to/FILENAME.AVI")));
//|     EXPECT_EQ("application/octet-stream"sv, tr_get_mime_type_for_filename("music.ajoijfeisfe"sv));
    EXPECT_EQ!(sv!("application/octet-stream"), tr_get_mime_type_for_filename(sv!("music.ajoijfeisfe")));
//| }
});
//|
//| TEST_F(UtilsTest, saveFile)
//| {
TEST_F!(UtilsTest, saveFile, |this| {
//|     auto filename = tr_pathbuf{};
    let mut filename = tr_pathbuf::new();
//|
//|     // save a file to GoogleTest's temp dir
//|     auto const sandbox = libtransmission::test::Sandbox::createSandbox(::testing::TempDir(), "transmission-test-XXXXXX");
    let sandbox = Sandbox::createSandbox(&TempDir(), &b"transmission-test-XXXXXX".to_vec());
//|     filename.assign(sandbox, "filename.txt"sv);
    filename.assign(&[&sandbox, sv!("filename.txt")]);
//|     auto contents = "these are the contents"sv;
    let contents = sv!("these are the contents");
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_TRUE(tr_file_save(filename.sv(), contents, &error));
    EXPECT_TRUE!(tr_file_save(filename.sv(), contents, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // now read the file back in and confirm the contents are the same
//|     auto buf = std::vector<char>{};
    let mut buf: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(tr_file_read(filename.sv(), buf, &error));
    EXPECT_TRUE!(tr_file_read(filename.sv(), &mut buf, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     auto sv = std::string_view{ std::data(buf), std::size(buf) };
    let sv: &[u8] = &buf;
//|     EXPECT_EQ(contents, sv);
    EXPECT_EQ!(contents, sv);
//|
//|     // remove the tempfile
//|     EXPECT_TRUE(tr_sys_path_remove(filename, &error));
    EXPECT_TRUE!(tr_sys_path_remove__2(&filename, Some(&mut error)));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     // try saving a file to a path that doesn't exist
//|     filename = "/this/path/does/not/exist/foo.txt";
    filename.assign(&[sv!("/this/path/does/not/exist/foo.txt")]);
//|     EXPECT_FALSE(tr_file_save(filename.sv(), contents, &error));
    EXPECT_FALSE!(tr_file_save(filename.sv(), contents, Some(&mut error)));
//|     ASSERT_TRUE(error);
    ASSERT_TRUE!(error.operator_bool());
//|     EXPECT_NE(0, error.code());
    EXPECT_NE!(0, error.code());
//| }
});
//|
//| TEST_F(UtilsTest, ratioToString)
//| {
TEST_F!(UtilsTest, ratioToString, |this| {
//|     // Testpairs contain ratio as a double and a string
//|     static auto constexpr Tests = std::array<std::pair<double, std::string_view>, 16>{ { { 0.0, "0.00" },
//|                                                                                          { 0.01, "0.01" },
//|                                                                                          { 0.1, "0.10" },
//|                                                                                          { 1.0, "1.00" },
//|                                                                                          { 1.015, "1.01" },
//|                                                                                          { 4.99, "4.99" },
//|                                                                                          { 4.996, "4.99" },
//|                                                                                          { 5.0, "5.0" },
//|                                                                                          { 5.09999, "5.0" },
//|                                                                                          { 5.1, "5.1" },
//|                                                                                          { 99.99, "99.9" },
//|                                                                                          { 100.0, "100" },
//|                                                                                          { 4000.4, "4000" },
//|                                                                                          { 600000.0, "600000" },
//|                                                                                          { 900000000.0, "900000000" },
//|                                                                                          { TR_RATIO_INF, "inf" } } };
    const Tests: [(f64, &[u8]); 16] = [
        (0.0, sv!("0.00")),
        (0.01, sv!("0.01")),
        (0.1, sv!("0.10")),
        (1.0, sv!("1.00")),
        (1.015, sv!("1.01")),
        (4.99, sv!("4.99")),
        (4.996, sv!("4.99")),
        (5.0, sv!("5.0")),
        (5.09999, sv!("5.0")),
        (5.1, sv!("5.1")),
        (99.99, sv!("99.9")),
        (100.0, sv!("100")),
        (4000.4, sv!("4000")),
        (600000.0, sv!("600000")),
        (900000000.0, sv!("900000000")),
        (TR_RATIO_INF as f64, sv!("inf")),
    ];
//|     char const nullchar = '\0';
    let nullchar: c_char = 0;
//|
//|     ASSERT_EQ(tr_strratio(TR_RATIO_NA, "None", "Ratio is NaN"), "None");
    ASSERT_EQ!(tr_strratio(TR_RATIO_NA as f64, sv!("None"), sv!("Ratio is NaN")), b"None".to_vec());
//|     ASSERT_EQ(tr_strratio(TR_RATIO_INF, "None", "A bit longer text for infinity"), "A bit longer text for infinity");
    ASSERT_EQ!(tr_strratio(TR_RATIO_INF as f64, sv!("None"), sv!("A bit longer text for infinity")), b"A bit longer text for infinity".to_vec());
//|     // Inf contains only null character
//|     ASSERT_EQ(tr_strratio(TR_RATIO_INF, "None", &nullchar), "");
    // the C string `&nullchar` is the empty view
    let uv: &[u8] = if nullchar == 0 { &[] } else { unreachable!() };
    ASSERT_EQ!(tr_strratio(TR_RATIO_INF as f64, sv!("None"), uv), b"".to_vec());
//|
//|     for (auto const& [input, expected] : Tests)
//|     {
    for &(input, expected) in Tests.iter() {
//|         ASSERT_EQ(tr_strratio(input, "None", "inf"), expected);
        ASSERT_EQ!(tr_strratio(input, sv!("None"), sv!("inf")), expected);
//|     }
    }
//| }
});

// ---- Rust-only section: Phase 4 regression test, not translated from upstream (U9c, fixes U9a A1).
// fmt prints a NaN as `nan` / `-nan` (sign bit) and an infinity as `inf` / `-inf` for `{:.0Lf}`;
// tr_strpercent(100.0 * 0 / 0) is what `transmission-remote -f` prints for a zero-length file.
TEST!(Utils, phase4_strpercent_nan_and_inf_print_like_fmt, {
    EXPECT_EQ!(b"nan".to_vec(), tr_strpercent(f64::NAN));
    EXPECT_EQ!(b"-nan".to_vec(), tr_strpercent(-f64::NAN));
    EXPECT_EQ!(b"inf".to_vec(), tr_strpercent(f64::INFINITY));
    EXPECT_EQ!(b"-inf".to_vec(), tr_strpercent(f64::NEG_INFINITY));
});

// tr_truncd formats through fmt and parses the text back: `-nan` parses to a NaN with the sign bit set.
TEST!(Utils, phase4_truncd_keeps_nan_sign, {
    EXPECT_TRUE!(tr_truncd(f64::NAN, 2).is_nan() && !tr_truncd(f64::NAN, 2).is_sign_negative());
    EXPECT_TRUE!(tr_truncd(-f64::NAN, 2).is_nan() && tr_truncd(-f64::NAN, 2).is_sign_negative());
    EXPECT_EQ!(1.23f64, tr_truncd(1.239, 2));
});

// ---- Rust-only section: BUG-41 regression tests (NW-B4), not translated from upstream.
// tr_get_mime_type_for_filename bisects MimeTypeSuffixes with a bytewise compare, so the table must be strictly sorted
// bytewise; upstream's generator sorted with localeCompare and put `x_b`/`x_t` before `x32`/`x3d*`.
TEST!(Utils, bug41_mime_table_is_sorted_bytewise, {
    let table = &crate::mime_types::MimeTypeSuffixes;
    for pair in table.windows(2) {
        EXPECT_TRUE!(pair[0].suffix < pair[1].suffix);
    }
});

// Every suffix in the table maps to its own MIME type (`application/mp4` is reported as `video/mp4`).
TEST!(Utils, bug41_every_mime_suffix_maps_to_its_type, {
    for entry in crate::mime_types::MimeTypeSuffixes.iter() {
        let mut filename = b"file.".to_vec();
        filename.extend_from_slice(entry.suffix);
        let expected: &[u8] = if entry.mime_type == sv!("application/mp4") { sv!("video/mp4") } else { entry.mime_type };
        EXPECT_EQ!(expected, tr_get_mime_type_for_filename(&filename));
    }
});

// ---- Rust-only section: BUG-44 regression tests (A12-B2, A12-B5, A12-B6, A12-B7, A12-B16, UB-utils-002), not translated from upstream.
fn bug44_scratch_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("bug44-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    return std::fs::canonicalize(&dir).unwrap();
}

fn bug44_path_bytes(p: &std::path::Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    return p.as_os_str().as_bytes().to_vec();
}

// A12-B2: the fixed-point text of a huge value puts '.' near the end of the 128-byte buffer and a negative
// decimal_places used to index before or far past it; both now return the (finite) truncated value.
TEST!(Utils, bug44_truncd_huge_value_and_negative_places, {
    EXPECT_EQ!(1.5e125f64, tr_truncd(1.5e125, 2));
    EXPECT_EQ!(-1.5e125f64, tr_truncd(-1.5e125, 2));
    EXPECT_EQ!(1.0f64, tr_truncd(1.0, -3));
    EXPECT_EQ!(1000.0f64, tr_truncd(1000.25, -1));
    EXPECT_EQ!(3.0f64, tr_truncd(3.75, i32::MIN));
});

// A12-B5: a failed rename (the target is a directory) leaves no `.tmp.XXXXXX` file behind.
TEST!(Utils, bug44_file_save_removes_temp_file_on_failure, {
    let dir = bug44_scratch_dir("save-fail");
    let target = dir.join("target");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("keep"), b"x").unwrap();
    let mut error = tr_error::new();
    EXPECT_FALSE!(tr_file_save(&bug44_path_bytes(&target), sv!("contents"), Some(&mut error)));
    EXPECT_TRUE!(error.operator_bool());
    let leftovers: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.contains(".tmp.")).collect();
    EXPECT_TRUE!(leftovers.is_empty(); format!("{:?}", leftovers));
    let _ = std::fs::remove_dir_all(&dir);
});

// A12-B5: the saved file gets 0666 minus the umask from the kernel (no process-wide umask(0) window).
TEST!(Utils, bug44_file_save_mode_follows_umask, {
    use std::os::unix::fs::PermissionsExt;
    let dir = bug44_scratch_dir("save-mode");
    let file = dir.join("saved.txt");
    let mut error = tr_error::new();
    EXPECT_TRUE!(tr_file_save(&bug44_path_bytes(&file), sv!("contents"), Some(&mut error)));
    EXPECT_FALSE!(error.operator_bool(); error);
    let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
    EXPECT_EQ!(0o600, mode & 0o600);
    EXPECT_EQ!(0, mode & 0o111);
    EXPECT_EQ!(sv!("contents").to_vec(), std::fs::read(&file).unwrap());
    let _ = std::fs::remove_dir_all(&dir);
});

// A12-B6: a stale error in the caller's tr_error does not make a good read fail.
TEST!(Utils, bug44_file_read_ignores_stale_error, {
    let dir = bug44_scratch_dir("read-stale");
    let file = dir.join("data.txt");
    std::fs::write(&file, b"hello").unwrap();
    let mut error = tr_error::new();
    error.set_from_errno(libc::ENOENT);
    let mut buf: Vec<u8> = Vec::new();
    EXPECT_TRUE!(tr_file_read(&bug44_path_bytes(&file), &mut buf, Some(&mut error)));
    EXPECT_EQ!(sv!("hello").to_vec(), buf);
    let _ = std::fs::remove_dir_all(&dir);
});

// UB-utils-002: only the exact sentinels map to the none / infinity texts.
TEST!(Utils, bug44_strratio_exact_sentinels, {
    EXPECT_EQ!(b"None".to_vec(), tr_strratio(-1.0, sv!("None"), sv!("Inf")));
    EXPECT_EQ!(b"Inf".to_vec(), tr_strratio(-2.0, sv!("None"), sv!("Inf")));
    EXPECT_NE!(b"None".to_vec(), tr_strratio(-1.5, sv!("None"), sv!("Inf")));
    EXPECT_NE!(b"Inf".to_vec(), tr_strratio(-2.5, sv!("None"), sv!("Inf")));
    EXPECT_NE!(b"None".to_vec(), tr_strratio(-1.25, sv!("None"), sv!("Inf")));
});

// A12-B7 (type-level: tr_num_parse_range takes a cap): a malformed fragment anywhere empties the result.
TEST!(Utils, bug44_num_parse_range_rejects_malformed_fragment, {
    EXPECT_TRUE!(tr_num_parse_range(sv!("1-3,x"), usize::MAX).is_empty());
    EXPECT_TRUE!(tr_num_parse_range(sv!("1-5,,7"), usize::MAX).is_empty());
    EXPECT_TRUE!(tr_num_parse_range(sv!("1,2-"), usize::MAX).is_empty());
    EXPECT_EQ!(vec![1, 2, 3, 7], tr_num_parse_range(sv!("1-3,7"), usize::MAX));
    EXPECT_EQ!(vec![1], tr_num_parse_range(sv!("1,"), usize::MAX));
});

// A12-B7 (type-level): the expansion is capped, so `1-2147483647` cannot allocate gigabytes.
TEST!(Utils, bug44_num_parse_range_caps_expansion, {
    EXPECT_TRUE!(tr_num_parse_range(sv!("1-2147483647"), 1 << 20).is_empty());
    EXPECT_TRUE!(tr_num_parse_range(sv!("-2147483648-2147483647"), 1 << 20).is_empty());
    EXPECT_EQ!(vec![1, 2, 3, 4], tr_num_parse_range(sv!("1-4"), 4));
    EXPECT_TRUE!(tr_num_parse_range(sv!("1-4,5"), 4).is_empty());
    EXPECT_EQ!(vec![-1], tr_num_parse_range(sv!("-1"), 1));
});

// A12-B16 (type-level: tr_strerror returns owned bytes): same text as strerror, and well-formed from many threads.
TEST!(Utils, bug44_strerror_owned_and_thread_safe, {
    EXPECT_EQ!(sv!("No such file or directory").to_vec(), tr_strerror(libc::ENOENT));
    let unknown = tr_strerror(9999);
    EXPECT_TRUE!(unknown.starts_with(b"Unknown error"); String::from_utf8_lossy(&unknown));
    let threads: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(move || {
                for _ in 0..10_000 {
                    assert_eq!(tr_strerror(9999), b"Unknown error 9999".to_vec());
                    assert_eq!(tr_strerror(libc::EACCES), b"Permission denied".to_vec());
                }
            })
        })
        .collect();
    for t in threads {
        EXPECT_TRUE!(t.join().is_ok());
    }
});

// BUG-49 (A12-B1): the slice, &CStr and Vec forms are the safe API
#[test]
fn bug49_strv_to_buf_slice_never_leaves_the_buffer() {
    let mut buf = [0xAAu8; 8];
    // fits with the NUL
    assert_eq!(tr_strv_to_buf_slice(b"abc", &mut buf[..4]), 3);
    assert_eq!(&buf[..4], b"abc\0");
    assert_eq!(buf[4], 0xAA);
    // fits exactly, no NUL (as upstream)
    let mut buf = [0xAAu8; 8];
    assert_eq!(tr_strv_to_buf_slice(b"abc", &mut buf[..3]), 3);
    assert_eq!(&buf[..4], b"abc\xAA");
    // too small: nothing written, the needed length is returned
    let mut buf = [0xAAu8; 8];
    assert_eq!(tr_strv_to_buf_slice(b"abcdef", &mut buf[..2]), 6);
    assert!(buf.iter().all(|&b| b == 0xAA));
}

#[test]
fn bug49_env_guard_restores_and_cstr_form_agrees() {
    const KEY: &str = "TR_BUG49_ENV_GUARD";
    let _outer = EnvGuard::set(KEY, "outer");
    {
        let _g = EnvGuard::set(KEY, "inner");
        assert_eq!(std::env::var(KEY).unwrap(), "inner");
        assert!(tr_env_key_exists_cstr(c"TR_BUG49_ENV_GUARD"));
        let _u = EnvGuard::unset(KEY);
        assert!(!tr_env_key_exists_cstr(c"TR_BUG49_ENV_GUARD"));
    }
    assert_eq!(std::env::var(KEY).unwrap(), "outer");
    // a panic inside a guarded scope still restores the value
    let r = std::panic::catch_unwind(|| {
        let _g = EnvGuard::set(KEY, "panicking");
        panic!("boom");
    });
    assert!(r.is_err());
    assert_eq!(std::env::var(KEY).unwrap(), "outer");
}

// BUG-114: a read of a pipe that gets its data in chunks is short; tr_file_read_full continues until the buffer is full or EOF
#[test]
fn bug114_file_read_full_continues_short_reads_on_a_pipe() {
    use std::io::Write;
    use std::os::fd::AsRawFd;
    let (reader, mut wr) = std::io::pipe().unwrap();
    let rd = reader.as_raw_fd();
    let expected: Vec<u8> = (0u8..40).collect();
    let data = expected.clone();
    let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
    let writer = std::thread::spawn(move || {
        // first chunk only; the rest is held back until the reader has done its first single read
        wr.write_all(&data[..7]).unwrap();
        go_rx.recv().unwrap();
        wr.write_all(&data[7..]).unwrap();
        // wr is dropped here: EOF for the reader
    });
    // one tr_sys_file_read on the pipe is short (documents what upstream's single read would take for the whole file)
    let mut first = [0u8; 40];
    let mut n_first: u64 = 0;
    assert!(tr_sys_file_read(rd, &mut first[..], Some(&mut n_first), None));
    assert_eq!(n_first, 7); // only the first chunk was in the pipe: deterministic short read
    go_tx.send(()).unwrap();
    // the helper reads the rest: 40 bytes in all
    let mut buf = vec![0u8; 40 - n_first as usize];
    let (filled, ok) = tr_file_read_full(rd, &mut buf[..], None);
    assert!(ok);
    assert_eq!(filled, buf.len());
    let mut all = first[..n_first as usize].to_vec();
    all.extend_from_slice(&buf);
    assert_eq!(all, expected);
    writer.join().unwrap();
    // at EOF with room left: the bytes read so far, no error
    let mut more = [0u8; 8];
    assert_eq!(tr_file_read_full(rd, &mut more[..], None), (0, true));
    drop(reader);
}
