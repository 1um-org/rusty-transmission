use crate::*;
use std::ffi::{CStr, c_char, c_void};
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
    tr_option { val: b'p' as i32, longName: b"private", description: b"Allow this torrent to only be used with the specified tracker(s)", shortName: b"p", arg: tr_option__Arg::None, argName: b"" },
    tr_option { val: b'o' as i32, longName: b"outfile", description: b"Save the generated .torrent to this filename", shortName: b"o", arg: tr_option__Arg::Required, argName: b"<file>" },
    tr_option { val: b's' as i32, longName: b"piecesize", description: b"Set how many KiB each piece should be, overriding the preferred default", shortName: b"s", arg: tr_option__Arg::Required, argName: b"<size in KiB>" },
    tr_option { val: b'c' as i32, longName: b"comment", description: b"Add a comment", shortName: b"c", arg: tr_option__Arg::Required, argName: b"<comment>" },
    tr_option { val: b't' as i32, longName: b"tracker", description: b"Add a tracker's announce URL", shortName: b"t", arg: tr_option__Arg::Required, argName: b"<url>" },
    tr_option { val: b'q' as i32, longName: b"pooka", description: b"Pooka", shortName: b"pk", arg: tr_option__Arg::None, argName: b"" },
    tr_option { val: b'V' as i32, longName: b"version", description: b"Show version number and exit", shortName: b"V", arg: tr_option__Arg::None, argName: b"" },
    tr_option { val: 994, longName: b"sequential-download", description: b"Download the torrent sequentially", shortName: b"seq", arg: tr_option__Arg::Optional, argName: b"<piece>" },
    tr_option { val: 0, longName: b"", description: b"", shortName: b"", arg: tr_option__Arg::None, argName: b"" },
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
    pub(crate) fn runTest(args: &[&CStr], expected_n: i32, expected_c: &[i32], expected_args: &[Option<&CStr>]) {
//|         auto n = int{};
        let mut n: i32 = 0;
        // BUG-69: tr_optind is process-global; serialise every test that drives it.
        static OPTIND_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _optind_guard = OPTIND_LOCK.lock().unwrap_or_else(|e| e.into_inner());
//|         tr_optind = 1;
        tr_optind.store(1, std::sync::atomic::Ordering::Relaxed);
//|
//|         auto c = int{};
        let mut c: i32;
//|         char const* argstr = nullptr;
        let mut argstr: Option<&CStr> = None;
//|         while ((c = tr_getopt("summary", argc, argv, Options.data(), &argstr)) != TR_OPT_DONE)
//|         {
        loop {
            c = tr_getopt(c"summary".to_bytes(), args, &Options, &mut argstr);
            if c == TR_OPT_DONE as i32 {
                break;
            }
//|             EXPECT_LT(n, expected_n);
            EXPECT_LT!(n, expected_n);
//|             EXPECT_EQ(expected_c[n], c);
            // [upstream-bug: UB-getopt_test-001]
            // UB-getopt_test-001 fix: bounds-checked read; past expected_n the EXPECT_LT above has already failed.
            EXPECT_EQ!(expected_c.get(n as usize).copied().unwrap_or(i32::MIN), c);
//|             EXPECT_STREQ(expected_args[n], argstr);
            EXPECT_STREQ!(expected_args.get(n as usize).copied().flatten(), argstr);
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
    const Args: [&CStr; 1] = [c"/some/path/tr-getopt-test"];
//|     static auto constexpr ExpectedN = 0;
    const ExpectedN: i32 = 0;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{};
    const ExpectedC: [i32; 0] = [];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{};
    const ExpectedOptArg: [Option<&CStr>; 0] = [];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortNoarg)
//| {
TEST_F!(GetoptTest, shortNoarg, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-p" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-p"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'p' };
    const ExpectedC: [i32; 1] = [b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [Option<&CStr>; 1] = [None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longNoarg)
//| {
TEST_F!(GetoptTest, longNoarg, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--private" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"--private"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'p' };
    const ExpectedC: [i32; 1] = [b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [Option<&CStr>; 1] = [None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortWithRequiredArg)
//| {
TEST_F!(GetoptTest, shortWithRequiredArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-o", "/tmp/outfile" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"-o", c"/tmp/outfile"];
//|     auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"/tmp/outfile")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longWithRequiredArg)
//| {
TEST_F!(GetoptTest, longWithRequiredArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "--outfile", "/tmp/outfile" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"--outfile", c"/tmp/outfile"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"/tmp/outfile")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortWithRequiredArgAfterEq)
//| {
TEST_F!(GetoptTest, shortWithRequiredArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-o=/tmp/outfile" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-o=/tmp/outfile"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"/tmp/outfile")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longWithRequiredArgAfterEq)
//| {
TEST_F!(GetoptTest, longWithRequiredArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--outfile=/tmp/outfile" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"--outfile=/tmp/outfile"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'o' };
    const ExpectedC: [i32; 1] = [b'o' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "/tmp/outfile" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"/tmp/outfile")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, unknownOption)
//| {
TEST_F!(GetoptTest, unknownOption, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-z" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-z"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ TR_OPT_UNK };
    const ExpectedC: [i32; 1] = [TR_OPT_UNK as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "-z" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"-z")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, missingArgEnd)
//| {
TEST_F!(GetoptTest, missingArgEnd, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-o" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-o"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ TR_OPT_ERR };
    const ExpectedC: [i32; 1] = [TR_OPT_ERR as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [Option<&CStr>; 1] = [None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, missingArgMiddle)
//| {
TEST_F!(GetoptTest, missingArgMiddle, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-o", "-p" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"-o", c"-p"];
//|     static auto constexpr ExpectedN = 2;
    const ExpectedN: i32 = 2;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ TR_OPT_ERR, 'p' };
    const ExpectedC: [i32; 2] = [TR_OPT_ERR as i32, b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr, nullptr };
    const ExpectedOptArg: [Option<&CStr>; 2] = [None, None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, lotsOfOptions)
//| {
TEST_F!(GetoptTest, lotsOfOptions, |this| {
//|     static auto constexpr Args = std::array<char const*, 6>{
//|         "/some/path/tr-getopt-test", "--piecesize=4", "-c", "hello world", "-p", "--tracker=foo"
//|     };
    const Args: [&CStr; 6] = [c"/some/path/tr-getopt-test", c"--piecesize=4", c"-c", c"hello world", c"-p", c"--tracker=foo"];
//|     static auto constexpr ExpectedN = 4;
    const ExpectedN: i32 = 4;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 's', 'c', 'p', 't' };
    const ExpectedC: [i32; 4] = [b's' as i32, b'c' as i32, b'p' as i32, b't' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "4", "hello world", nullptr, "foo" };
    const ExpectedOptArg: [Option<&CStr>; 4] = [Some(c"4"), Some(c"hello world"), None, Some(c"foo")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, matchLongerKey)
//| {
TEST_F!(GetoptTest, matchLongerKey, |this| {
//|     // confirm that this resolves to 'q' and not 'p'
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-pk" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-pk"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 'q' };
    const ExpectedC: [i32; 1] = [b'q' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [Option<&CStr>; 1] = [None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortWithOptionalArg)
//| {
TEST_F!(GetoptTest, shortWithOptionalArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-seq", "12" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"-seq", c"12"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"12")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longWithOptionalArg)
//| {
TEST_F!(GetoptTest, longWithOptionalArg, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "--sequential-download", "12" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"--sequential-download", c"12"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"12")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortWithOptionalArgAfterEq)
//| {
TEST_F!(GetoptTest, shortWithOptionalArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-seq=12" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-seq=12"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"12")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longWithOptionalArgAfterEq)
//| {
TEST_F!(GetoptTest, longWithOptionalArgAfterEq, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--sequential-download=12" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"--sequential-download=12"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ "12" };
    const ExpectedOptArg: [Option<&CStr>; 1] = [Some(c"12")];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortWithoutOptionalArgEnd)
//| {
TEST_F!(GetoptTest, shortWithoutOptionalArgEnd, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "-seq" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"-seq"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [Option<&CStr>; 1] = [None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longWithoutOptionalArgEnd)
//| {
TEST_F!(GetoptTest, longWithoutOptionalArgEnd, |this| {
//|     static auto constexpr Args = std::array<char const*, 2>{ "/some/path/tr-getopt-test", "--sequential-download" };
    const Args: [&CStr; 2] = [c"/some/path/tr-getopt-test", c"--sequential-download"];
//|     static auto constexpr ExpectedN = 1;
    const ExpectedN: i32 = 1;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994 };
    const ExpectedC: [i32; 1] = [994];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr };
    const ExpectedOptArg: [Option<&CStr>; 1] = [None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, shortWithoutOptionalArgMiddle)
//| {
TEST_F!(GetoptTest, shortWithoutOptionalArgMiddle, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "-seq", "-p" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"-seq", c"-p"];
//|     static auto constexpr ExpectedN = 2;
    const ExpectedN: i32 = 2;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994, 'p' };
    const ExpectedC: [i32; 2] = [994, b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr, nullptr };
    const ExpectedOptArg: [Option<&CStr>; 2] = [None, None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});
//|
//| TEST_F(GetoptTest, longWithoutOptionalArgMiddle)
//| {
TEST_F!(GetoptTest, longWithoutOptionalArgMiddle, |this| {
//|     static auto constexpr Args = std::array<char const*, 3>{ "/some/path/tr-getopt-test", "--sequential-download", "-p" };
    const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"--sequential-download", c"-p"];
//|     static auto constexpr ExpectedN = 2;
    const ExpectedN: i32 = 2;
//|     static auto constexpr ExpectedC = std::array<int, ExpectedN>{ 994, 'p' };
    const ExpectedC: [i32; 2] = [994, b'p' as i32];
//|     static auto constexpr ExpectedOptArg = std::array<char const*, ExpectedN>{ nullptr, nullptr };
    const ExpectedOptArg: [Option<&CStr>; 2] = [None, None];
//|     runTest(Args.size(), Args.data(), ExpectedN, ExpectedC.data(), ExpectedOptArg.data());
    GetoptTest::runTest(&Args, ExpectedN, &ExpectedC, &ExpectedOptArg);
//| }
});

// BUG-69: runTest resets and advances the global tr_optind; concurrent runs must not disturb each other.
#[test]
fn bug69_concurrent_getopt_runs_do_not_share_optind() {
    let hs: Vec<_> = (0..8)
        .map(|t| {
            std::thread::Builder::new()
                .name(format!("bug69-getopt-{t}"))
                .spawn(|| {
                    for i in 0..200 {
                        crate::shim::gtest::run_test("Bug69Getopt", &format!("n{i}"), || {
                            const Args: [&CStr; 3] = [c"/some/path/tr-getopt-test", c"-p", c"--private"];
                            const ExpectedC: [i32; 2] = [b'p' as i32, b'p' as i32];
                            const ExpectedOptArg: [Option<&CStr>; 2] = [None, None];
                            GetoptTest::runTest(&Args, 2, &ExpectedC, &ExpectedOptArg);
                        });
                    }
                })
                .unwrap()
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
}
