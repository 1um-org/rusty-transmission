use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: tests/libtransmission/getopt-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/tr-getopt.h>
use crate::tr_getopt::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| using Arg = tr_option::Arg;
type Arg = tr_option__Arg;
//| auto constexpr Options = std::array<tr_option, 9>{ {
//|     { 'p', "private", "Allow this torrent to only be used with the specified tracker(s)", "p", Arg::None, nullptr },
//|     { 'o', "outfile", "Save the generated .torrent to this filename", "o", Arg::Required, "<file>" },
//|     { 's',
//|       "piecesize",
//|       "Set how many KiB each piece should be, overriding the preferred default",
//|       "s",
//|       Arg::Required,
//|       "<size in KiB>" },
//|     { 'c', "comment", "Add a comment", "c", Arg::Required, "<comment>" },
//|     { 't', "tracker", "Add a tracker's announce URL", "t", Arg::Required, "<url>" },
//|     { 'q', "pooka", "Pooka", "pk", Arg::None, nullptr },
//|     { 'V', "version", "Show version number and exit", "V", Arg::None, nullptr },
//|     { 994, "sequential-download", "Download the torrent sequentially", "seq", Arg::Optional, "<piece>" },
//|     { 0, nullptr, nullptr, nullptr, Arg::None, nullptr },
//| } };
const Options: [tr_option; 9] = [
    tr_option { val: b'p' as i32, longName: c"private".as_ptr(), description: c"Allow this torrent to only be used with the specified tracker(s)".as_ptr(), shortName: c"p".as_ptr(), arg: tr_option__Arg::None, argName: std::ptr::null() },
    tr_option { val: b'o' as i32, longName: c"outfile".as_ptr(), description: c"Save the generated .torrent to this filename".as_ptr(), shortName: c"o".as_ptr(), arg: tr_option__Arg::Required, argName: c"<file>".as_ptr() },
    tr_option { val: b's' as i32, longName: c"piecesize".as_ptr(), description: c"Set how many KiB each piece should be, overriding the preferred default".as_ptr(), shortName: c"s".as_ptr(), arg: tr_option__Arg::Required, argName: c"<size in KiB>".as_ptr() },
    tr_option { val: b'c' as i32, longName: c"comment".as_ptr(), description: c"Add a comment".as_ptr(), shortName: c"c".as_ptr(), arg: tr_option__Arg::Required, argName: c"<comment>".as_ptr() },
    tr_option { val: b't' as i32, longName: c"tracker".as_ptr(), description: c"Add a tracker's announce URL".as_ptr(), shortName: c"t".as_ptr(), arg: tr_option__Arg::Required, argName: c"<url>".as_ptr() },
    tr_option { val: b'q' as i32, longName: c"pooka".as_ptr(), description: c"Pooka".as_ptr(), shortName: c"pk".as_ptr(), arg: tr_option__Arg::None, argName: std::ptr::null() },
    tr_option { val: b'V' as i32, longName: c"version".as_ptr(), description: c"Show version number and exit".as_ptr(), shortName: c"V".as_ptr(), arg: tr_option__Arg::None, argName: std::ptr::null() },
    tr_option { val: 994, longName: c"sequential-download".as_ptr(), description: c"Download the torrent sequentially".as_ptr(), shortName: c"seq".as_ptr(), arg: tr_option__Arg::Optional, argName: c"<piece>".as_ptr() },
    tr_option { val: 0, longName: std::ptr::null(), description: std::ptr::null(), shortName: std::ptr::null(), arg: tr_option__Arg::None, argName: std::ptr::null() },
];
//| static_assert(Options[std::size(Options) - 2].val != 0);
const _: () = assert!(Options[Options.len().wrapping_sub(2)].val != 0);
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| class GetoptTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static void runTest( //
//|         int argc,
//|         char const* const* argv,
//|         int expected_n,
//|         int const* expected_c,
//|         char const* const* expected_args)
//|     {
impl GetoptTest {
    pub(crate) fn runTest(argc: i32, argv: *const *const c_char, expected_n: i32, expected_c: *const i32, expected_args: *const *const c_char) {
//|         auto n = int{};
        let mut n: i32 = 0;
//|         tr_optind = 1;
        // SAFETY: tr_optind is the process-wide option index; the test runs on one thread, as upstream.
        unsafe { *tr_optind.get() = 1; }
//|
//|         auto c = int{};
        let mut c: i32 = 0;
//|         char const* argstr = nullptr;
        let mut argstr: *const c_char = std::ptr::null();
//|         while ((c = tr_getopt("summary", argc, argv, Options.data(), &argstr)) != TR_OPT_DONE)
//|         {
        // SAFETY: argv holds argc entries, each NUL-terminated, and Options is the static option table, as upstream.
        while { c = unsafe { tr_getopt(c"summary".as_ptr(), argc, argv, Options.as_ptr(), &mut argstr) }; c != TR_OPT_DONE as i32 } {
//|             EXPECT_LT(n, expected_n);
            EXPECT_LT!(n, expected_n);
//|             EXPECT_EQ(expected_c[n], c);
            // [upstream-bug: UB-getopt_test-001]
            // SAFETY: as upstream, the read is in bounds while the EXPECT_LT above holds; it is past expected_n only after that expectation has already failed (UB-getopt_test-001).
            let uv = unsafe { *expected_c.add(n as usize) };
            EXPECT_EQ!(uv, c);
//|             EXPECT_STREQ(expected_args[n], argstr);
            // SAFETY: as upstream, the read is in bounds while the EXPECT_LT above holds; it is past expected_n only after that expectation has already failed (UB-getopt_test-001).
            let uv = unsafe { *expected_args.add(n as usize) };
            EXPECT_STREQ!(uv, argstr);
//|             ++n;
            n += 1;
//|         }
        }
//|
//|         EXPECT_EQ(expected_n, n);
        EXPECT_EQ!(expected_n, n);
//|     }
} }
//| };
#[repr(C)]
pub struct GetoptTest {
    pub base: TransmissionTest,
}
impl crate::shim::gtest::Fixture for GetoptTest {
    fn __new() -> Self { Self { base: TransmissionTest } }
    fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
}
//|
//| TEST_F(GetoptTest, noOptions)
//| {
TEST_F!(GetoptTest, noOptions, |this| {
//|     static auto constexpr Args = std::array<char const*, 1>{ "/some/path/tr-getopt-test" };
    const Args: [*const c_char; 1] = [c"/some/path/tr-getopt-test".as_ptr()];
//|     static auto constexpr ExpectedN = 0;
    const ExpectedN: i32 = 0;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{};
    const ExpectedC: [i32; 0] = [];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{};
    const ExpectedOptArg: [*const c_char; 0] = [];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortNoarg)
//| {
TEST_F!(GetoptTest, shortNoarg, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-p" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-p".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'p' };
    const ExpectedC: [i32; 1] = [b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [*const c_char; 1] = [std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longNoarg)
//| {
TEST_F!(GetoptTest, longNoarg, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--private" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"--private".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'p' };
    const ExpectedC: [i32; 1] = [b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [*const c_char; 1] = [std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortWithRequiredArg)
//| {
TEST_F!(GetoptTest, shortWithRequiredArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-o", "/tmp/outfile" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"-o".as_ptr(), c"/tmp/outfile".as_ptr()];
//|     auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [*const c_char; 1] = [c"/tmp/outfile".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longWithRequiredArg)
//| {
TEST_F!(GetoptTest, longWithRequiredArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "--outfile", "/tmp/outfile" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"--outfile".as_ptr(), c"/tmp/outfile".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [*const c_char; 1] = [c"/tmp/outfile".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortWithRequiredArgAfterEq)
//| {
TEST_F!(GetoptTest, shortWithRequiredArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-o=/tmp/outfile" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-o=/tmp/outfile".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [*const c_char; 1] = [c"/tmp/outfile".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longWithRequiredArgAfterEq)
//| {
TEST_F!(GetoptTest, longWithRequiredArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--outfile=/tmp/outfile" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"--outfile=/tmp/outfile".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [*const c_char; 1] = [c"/tmp/outfile".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, unknownOption)
//| {
TEST_F!(GetoptTest, unknownOption, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-z" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-z".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ TR_OPT_UNK };
    const ExpectedC: [i32; 1] = [TR_OPT_UNK as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "-z" };
    const ExpectedOptArg: [*const c_char; 1] = [c"-z".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, missingArgEnd)
//| {
TEST_F!(GetoptTest, missingArgEnd, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-o" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-o".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ TR_OPT_ERR };
    const ExpectedC: [i32; 1] = [TR_OPT_ERR as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [*const c_char; 1] = [std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, missingArgMiddle)
//| {
TEST_F!(GetoptTest, missingArgMiddle, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-o", "-p" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"-o".as_ptr(), c"-p".as_ptr()];
//|     static auto constexpr ExpectedN = 2;
    const ExpectedN: i32 = 2;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ TR_OPT_ERR, 'p' };
    const ExpectedC: [i32; 2] = [TR_OPT_ERR as i32, b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr, nullptr };
    const ExpectedOptArg: [*const c_char; 2] = [std::ptr::null(), std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, lotsOfOptions)
//| {
TEST_F!(GetoptTest, lotsOfOptions, |this| {
//|     static auto constexpr Args = std::array<char const*, 6>{
//|         "/some/path/tr-getopt-test", "--piecesize=4", "-c", "hello world", "-p", "--tracker=foo"
//|     };
    const Args: [*const c_char; 6] = [c"/some/path/tr-getopt-test".as_ptr(), c"--piecesize=4".as_ptr(), c"-c".as_ptr(), c"hello world".as_ptr(), c"-p".as_ptr(), c"--tracker=foo".as_ptr()];
//|     static auto constexpr ExpectedN = 4;
    const ExpectedN: i32 = 4;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 's', 'c', 'p', 't' };
    const ExpectedC: [i32; 4] = [b's' as i32, b'c' as i32, b'p' as i32, b't' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "4", "hello world", nullptr, "foo" };
    const ExpectedOptArg: [*const c_char; 4] = [c"4".as_ptr(), c"hello world".as_ptr(), std::ptr::null(), c"foo".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, matchLongerKey)
//| {
TEST_F!(GetoptTest, matchLongerKey, |this| {
//|     // confirm that this resolves to 'q' and not 'p'
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-pk" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-pk".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'q' };
    const ExpectedC: [i32; 1] = [b'q' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [*const c_char; 1] = [std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortWithOptionalArg)
//| {
TEST_F!(GetoptTest, shortWithOptionalArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-seq", "12" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"-seq".as_ptr(), c"12".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [*const c_char; 1] = [c"12".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longWithOptionalArg)
//| {
TEST_F!(GetoptTest, longWithOptionalArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "--sequential-download", "12" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"--sequential-download".as_ptr(), c"12".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [*const c_char; 1] = [c"12".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortWithOptionalArgAfterEq)
//| {
TEST_F!(GetoptTest, shortWithOptionalArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-seq=12" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-seq=12".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [*const c_char; 1] = [c"12".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longWithOptionalArgAfterEq)
//| {
TEST_F!(GetoptTest, longWithOptionalArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--sequential-download=12" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"--sequential-download=12".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [*const c_char; 1] = [c"12".as_ptr()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortWithoutOptionalArgEnd)
//| {
TEST_F!(GetoptTest, shortWithoutOptionalArgEnd, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-seq" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"-seq".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [*const c_char; 1] = [std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longWithoutOptionalArgEnd)
//| {
TEST_F!(GetoptTest, longWithoutOptionalArgEnd, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--sequential-download" };
    const Args: [*const c_char; 2] = [c"/some/path/tr-getopt-test".as_ptr(), c"--sequential-download".as_ptr()];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [*const c_char; 1] = [std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, shortWithoutOptionalArgMiddle)
//| {
TEST_F!(GetoptTest, shortWithoutOptionalArgMiddle, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-seq", "-p" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"-seq".as_ptr(), c"-p".as_ptr()];
//|     static auto constexpr ExpectedN = 2;
    const ExpectedN: i32 = 2;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994, 'p' };
    const ExpectedC: [i32; 2] = [994, b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr, nullptr };
    const ExpectedOptArg: [*const c_char; 2] = [std::ptr::null(), std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
//|
//| TEST_F(GetoptTest, longWithoutOptionalArgMiddle)
//| {
TEST_F!(GetoptTest, longWithoutOptionalArgMiddle, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "--sequential-download", "-p" };
    const Args: [*const c_char; 3] = [c"/some/path/tr-getopt-test".as_ptr(), c"--sequential-download".as_ptr(), c"-p".as_ptr()];
//|     static auto constexpr ExpectedN = 2;
    const ExpectedN: i32 = 2;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994, 'p' };
    const ExpectedC: [i32; 2] = [994, b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr, nullptr };
    const ExpectedOptArg: [*const c_char; 2] = [std::ptr::null(), std::ptr::null()];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(Args.len() as i32, Args.as_ptr(), ExpectedN, ExpectedC.as_ptr(), ExpectedOptArg.as_ptr());
//| }
});
