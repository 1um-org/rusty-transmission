use crate::*;
use std::ffi::{c_char, OsStr};
//@ upstream: tests/libtransmission/subprocess-test.cc
//| // This file Copyright (C) 2017-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use crate::shim::*;
//| #include <cstdlib> // setenv
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cstring> // strerror
// [no-equivalent: #include of C/C++ standard library]
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::os::unix::ffi::OsStrExt;
//| #include <map>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeMap;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/subprocess.h>
use crate::subprocess::*;
//| #include <libtransmission/tr-macros.h>
use crate::tr_macros::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #define setenv(key, value, unused) SetEnvironmentVariableA(key, value)
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::string getTestProgramPath(std::string_view const filename)
//| {
fn getTestProgramPath(filename: &[u8]) -> Vec<u8> {
//|     auto const exe_path = tr_sys_path_resolve(testing::internal::GetArgvs().front());
// [gap: testing::internal::GetArgvs() is gtest internals with no shim row; argv[0] is read from std::env]
    let argv0: Vec<u8> = std::os::unix::ffi::OsStringExt::into_vec(std::env::args_os().next().unwrap_or_default());
    let exe_path: Vec<u8> = tr_sys_path_resolve(&argv0, None);
//|     auto const exe_dir = tr_sys_path_dirname(exe_path);
    // [deviation: subprocess_test.001]
    let exe_dir: &[u8] = {
        let mut dir: &[u8] = tr_sys_path_dirname(&exe_path);
        // cargo keeps the test binary under target/<profile>/deps/ or target/<profile>/build/<pkg>/<hash>/out/,
        // and the subprocess-test binary target in target/<profile>/: walk up to the profile directory
        for _ in 0..8 {
            if dir.ends_with(b"/debug") || dir.ends_with(b"/release") {
                break;
            }
            dir = tr_sys_path_dirname(dir);
        }
        dir
    };
//|     return fmt::format("{:s}/{:s}", exe_dir, filename);
    return bformat!("{}/{}", B(exe_dir), B(filename));
//| }
}
// [deviation: subprocess_test.002]
fn ifstream_open(path: &[u8]) -> Option<BufReader<File>> {
    File::open(OsStr::from_bytes(path)).ok().map(BufReader::new)
}
// [deviation: subprocess_test.002]
fn getline(in_: &mut Option<BufReader<File>>, line: &mut Vec<u8>) -> bool {
    let Some(reader) = in_.as_mut() else {
        return false;
    };
    line.clear();
    let mut buf: Vec<u8> = Vec::new();
    match reader.read_until(b'\n', &mut buf) {
        Ok(n) if n > 0 => {
            if buf.last() == Some(&b'\n') {
                buf.pop();
            }
            *line = buf;
            true
        }
        _ => false,
    }
}
//|
// [no-equivalent: anonymous namespace; items are private]
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| class SubprocessTest
//|     : public ::libtransmission::test::TransmissionTest
//|     , public testing::WithParamInterface<std::string>
//| {
//| protected:
// [no-equivalent: access specifier]
//|     Sandbox sandbox_;
// [no-equivalent: field; see struct SubprocessTest below]
//|
//|     [[nodiscard]] std::string buildSandboxPath(std::string const& filename) const
//|     {
impl SubprocessTest {
    pub(crate) fn buildSandboxPath(&self, filename: &[u8]) -> Vec<u8> {
//|         auto path = fmt::format("{:s}/{:s}", sandbox_.path(), filename);
        let mut path: Vec<u8> = bformat!("{}/{}", B(self.sandbox_.path()), B(filename));
//|         tr_sys_path_native_separators(&path.front());
        tr_sys_path_native_separators(path.as_mut_ptr() as *mut c_char);
//|         return path;
        return path;
//|     }
    }
}
//|
//|     [[nodiscard]] static std::string nativeCwd()
//|     {
impl SubprocessTest {
    pub(crate) fn nativeCwd() -> Vec<u8> {
//|         auto path = tr_sys_dir_get_current();
        let mut path: Vec<u8> = tr_sys_dir_get_current(None);
//|         tr_sys_path_native_separators(path.data());
        tr_sys_path_native_separators(path.as_mut_ptr() as *mut c_char);
//|         return path;
        return path;
//|     }
    }
}
//|
//|     std::string const arg_dump_args_{ "--dump-args" };
// [no-equivalent: field; see struct SubprocessTest below]
//|     std::string const arg_dump_env_{ "--dump-env" };
// [no-equivalent: field; see struct SubprocessTest below]
//|     std::string const arg_dump_cwd_{ "--dump-cwd" };
// [no-equivalent: field; see struct SubprocessTest below]
//|
//|     std::string self_path_;
// [no-equivalent: field; see struct SubprocessTest below]
//|
//|     static void waitForFileToBeReadable(std::string const& path)
//|     {
impl SubprocessTest {
    pub(crate) fn waitForFileToBeReadable(path: &Vec<u8>) {
//|         auto const test = [&path]()
//|         {
        let mut test = || -> bool {
//|             return std::ifstream{ path, std::ios_base::in }.is_open();
            return ifstream_open(path).is_some();
//|         };
        };
//|         EXPECT_TRUE(waitFor(test, 30000));
        EXPECT_TRUE!(waitFor__2(&mut test, 30000));
//|     }
    }
}
//|
//|     void SetUp() override
//|     {
impl SubprocessTest {
    pub(crate) fn SetUp(&mut self) {
//|         self_path_ = GetParam();
        self.self_path_ = self.GetParam().clone();
//|     }
    }
}
//| };
#[repr(C)]
pub struct SubprocessTest {
    pub base: TransmissionTest,
    pub(crate) sandbox_: Sandbox,
    pub(crate) arg_dump_args_: Vec<u8>,
    pub(crate) arg_dump_env_: Vec<u8>,
    pub(crate) arg_dump_cwd_: Vec<u8>,
    pub(crate) self_path_: Vec<u8>,
    pub(crate) param: Vec<u8>,
}
impl Fixture for SubprocessTest {
    fn __new() -> Self {
        SubprocessTest {
            base: TransmissionTest::__new(),
            sandbox_: Sandbox::new(),
            arg_dump_args_: b"--dump-args".to_vec(),
            arg_dump_env_: b"--dump-env".to_vec(),
            arg_dump_cwd_: b"--dump-cwd".to_vec(),
            self_path_: Vec::new(),
            param: Vec::new(),
        }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        SubprocessTest::SetUp(self)
    }
}
impl WithParam<Vec<u8>> for SubprocessTest {
    fn GetParam(&self) -> &Vec<u8> {
        &self.param
    }
    fn set_param(&mut self, p: Vec<u8>) {
        self.param = p;
    }
}
//|
//| TEST_P(SubprocessTest, SpawnAsyncMissingExec)
//| {
TEST_P!(SubprocessTest, SpawnAsyncMissingExec, |this| {
//|     auto const missing_exe_path = std::string{ TR_IF_WIN32("C:\\", "/") "tr-missing-test-exe" TR_IF_WIN32(".exe", "") };
    let missing_exe_path: Vec<u8> = [&TR_IF_WIN32!(b"C:\\", b"/")[..], &b"tr-missing-test-exe"[..], &TR_IF_WIN32!(b".exe", b"")[..]].concat();
//|
//|     auto args = std::array<char const*, 2>{ missing_exe_path.data(), nullptr };
    let missing_exe_path_c = shim::c_str(&missing_exe_path);
    let mut args: [*const c_char; 2] = [missing_exe_path_c.as_ptr(), std::ptr::null()];
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const ret = tr_spawn_async(std::data(args), {}, {}, &error);
    let ret: bool = match tr_spawn_async(args.as_ptr(), &BTreeMap::new(), b"") { Ok(()) => true, Err(e) => { error = e; false } };
//|     EXPECT_FALSE(ret);
    EXPECT_FALSE!(ret);
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_NE(0, error.code());
    EXPECT_NE!(0, error.code());
//|     EXPECT_NE(""sv, error.message());
    EXPECT_NE!(sv!(""), error.message());
//| }
});
//|
//| TEST_P(SubprocessTest, SpawnAsyncArgs)
//| {
TEST_P!(SubprocessTest, SpawnAsyncArgs, |this| {
//|     auto const result_path = buildSandboxPath("result.txt");
    let result_path: Vec<u8> = this.buildSandboxPath(b"result.txt");
//|     bool const allow_batch_metachars = TR_IF_WIN32(false, true) || !tr_strv_ends_with(tr_strlower(self_path_), ".cmd"sv);
    let allow_batch_metachars: bool = TR_IF_WIN32!(false, true) || !tr_strv_ends_with(&tr_strlower(&this.self_path_), sv!(".cmd"));
//|
//|     auto const test_arg1 = std::string{ "arg1 " };
    let test_arg1: Vec<u8> = b"arg1 ".to_vec();
//|     auto const test_arg2 = std::string{ " arg2" };
    let test_arg2: Vec<u8> = b" arg2".to_vec();
//|     auto const test_arg3 = std::string{};
    let test_arg3: Vec<u8> = Vec::new();
//|     auto const test_arg4 = std::string{ "\"arg3'^! $PATH %PATH% \\" };
    let test_arg4: Vec<u8> = b"\"arg3'^! $PATH %PATH% \\".to_vec();
//|
//|     auto const args = std::array<char const*, 8>{ self_path_.c_str(),
//|                                                   result_path.data(),
//|                                                   arg_dump_args_.data(),
//|                                                   test_arg1.data(),
//|                                                   test_arg2.data(),
//|                                                   test_arg3.data(),
//|                                                   allow_batch_metachars ? test_arg4.data() : nullptr,
//|                                                   nullptr };
    let self_path_c = shim::c_str(&this.self_path_);
    let result_path_c = shim::c_str(&result_path);
    let arg_dump_args_c = shim::c_str(&this.arg_dump_args_);
    let test_arg1_c = shim::c_str(&test_arg1);
    let test_arg2_c = shim::c_str(&test_arg2);
    let test_arg3_c = shim::c_str(&test_arg3);
    let test_arg4_c = shim::c_str(&test_arg4);
    let args: [*const c_char; 8] = [
        self_path_c.as_ptr(),
        result_path_c.as_ptr(),
        arg_dump_args_c.as_ptr(),
        test_arg1_c.as_ptr(),
        test_arg2_c.as_ptr(),
        test_arg3_c.as_ptr(),
        if allow_batch_metachars { test_arg4_c.as_ptr() } else { std::ptr::null() },
        std::ptr::null(),
    ];
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     bool const ret = tr_spawn_async(std::data(args), {}, {}, &error);
    let ret: bool = match tr_spawn_async(args.as_ptr(), &BTreeMap::new(), b"") { Ok(()) => true, Err(e) => { error = e; false } };
//|     EXPECT_TRUE(ret) << args[0] << ' ' << args[1];
    EXPECT_TRUE!(ret; B(&this.self_path_), ' ', B(&result_path));
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     waitForFileToBeReadable(result_path);
    SubprocessTest::waitForFileToBeReadable(&result_path);
//|
//|     auto in = std::ifstream{ result_path, std::ios_base::in };
    let mut in_ = ifstream_open(&result_path);
//|     EXPECT_TRUE(in.is_open()) << strerror(errno);
    // SAFETY: strerror returns a valid NUL-terminated string, read at once
    let strerror_text = unsafe { cstr_to_sv(libc::strerror(errno()) as *const c_char) };
    EXPECT_TRUE!(in_.is_some(); B(strerror_text));
//|
//|     auto line = std::string{};
    let mut line: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_arg1, line);
    EXPECT_EQ!(test_arg1, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_arg2, line);
    EXPECT_EQ!(test_arg2, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_arg3, line);
    EXPECT_EQ!(test_arg3, line);
//|
//|     if (allow_batch_metachars)
//|     {
    if allow_batch_metachars {
//|         EXPECT_TRUE(std::getline(in, line));
        EXPECT_TRUE!(getline(&mut in_, &mut line));
//|         EXPECT_EQ(test_arg4, line);
        EXPECT_EQ!(test_arg4, line);
//|     }
    }
//|
//|     EXPECT_FALSE(std::getline(in, line));
    EXPECT_FALSE!(getline(&mut in_, &mut line));
//| }
});
//|
//| TEST_P(SubprocessTest, SpawnAsyncEnv)
//| {
TEST_P!(SubprocessTest, SpawnAsyncEnv, |this| {
//|     auto const result_path = buildSandboxPath("result.txt");
    let result_path: Vec<u8> = this.buildSandboxPath(b"result.txt");
//|
//|     auto const test_env_key1 = std::string{ "VAR1" };
    let test_env_key1: Vec<u8> = b"VAR1".to_vec();
//|     auto const test_env_key2 = std::string{ "_VAR_2_" };
    let test_env_key2: Vec<u8> = b"_VAR_2_".to_vec();
//|     auto const test_env_key3 = std::string{ "vAr#" };
    let test_env_key3: Vec<u8> = b"vAr#".to_vec();
//|     auto const test_env_key4 = std::string{ "FOO" };
    let test_env_key4: Vec<u8> = b"FOO".to_vec();
//|     auto const test_env_key5 = std::string{ "ZOO" };
    let test_env_key5: Vec<u8> = b"ZOO".to_vec();
//|     auto const test_env_key6 = std::string{ "TR_MISSING_TEST_ENV_KEY" };
    let test_env_key6: Vec<u8> = b"TR_MISSING_TEST_ENV_KEY".to_vec();
//|
//|     auto const test_env_value1 = std::string{ "value1 " };
    let test_env_value1: Vec<u8> = b"value1 ".to_vec();
//|     auto const test_env_value2 = std::string{ " value2" };
    let test_env_value2: Vec<u8> = b" value2".to_vec();
//|     auto const test_env_value3 = std::string{ " \"value3'^! $PATH %PATH% " };
    let test_env_value3: Vec<u8> = b" \"value3'^! $PATH %PATH% ".to_vec();
//|     auto const test_env_value4 = std::string{ "bar" };
    let test_env_value4: Vec<u8> = b"bar".to_vec();
//|     auto const test_env_value5 = std::string{ "jar" };
    let test_env_value5: Vec<u8> = b"jar".to_vec();
//|
//|     auto args = std::array<char const*, 10>{
//|         self_path_.c_str(), //
//|         result_path.data(), //
//|         arg_dump_env_.data(), //
//|         test_env_key1.data(), //
//|         test_env_key2.data(), //
//|         test_env_key3.data(), //
//|         test_env_key4.data(), //
//|         test_env_key5.data(), //
//|         test_env_key6.data(), //
//|         nullptr, //
//|     };
    let self_path_c = shim::c_str(&this.self_path_);
    let result_path_c = shim::c_str(&result_path);
    let arg_dump_env_c = shim::c_str(&this.arg_dump_env_);
    let test_env_key1_c = shim::c_str(&test_env_key1);
    let test_env_key2_c = shim::c_str(&test_env_key2);
    let test_env_key3_c = shim::c_str(&test_env_key3);
    let test_env_key4_c = shim::c_str(&test_env_key4);
    let test_env_key5_c = shim::c_str(&test_env_key5);
    let test_env_key6_c = shim::c_str(&test_env_key6);
    let mut args: [*const c_char; 10] = [
        self_path_c.as_ptr(),
        result_path_c.as_ptr(),
        arg_dump_env_c.as_ptr(),
        test_env_key1_c.as_ptr(),
        test_env_key2_c.as_ptr(),
        test_env_key3_c.as_ptr(),
        test_env_key4_c.as_ptr(),
        test_env_key5_c.as_ptr(),
        test_env_key6_c.as_ptr(),
        std::ptr::null(),
    ];
//|
//|     auto const env = std::map<std::string_view, std::string_view>{
//|         { test_env_key1, test_env_value1 },
//|         { test_env_key2, test_env_value2 },
//|         { test_env_key3, test_env_value3 },
//|         { test_env_key5, test_env_value5 },
//|     };
    let env: BTreeMap<&[u8], &[u8]> = BTreeMap::from([
        (&test_env_key1[..], &test_env_value1[..]),
        (&test_env_key2[..], &test_env_value2[..]),
        (&test_env_key3[..], &test_env_value3[..]),
        (&test_env_key5[..], &test_env_value5[..]),
    ]);
//|
//|     setenv("FOO", "bar", 1 /*true*/); // inherited
    // SAFETY: the arguments are NUL-terminated literals; setenv copies them. Other test threads are not synchronised here, as upstream.
    unsafe { libc::setenv(c"FOO".as_ptr(), c"bar".as_ptr(), 1) };
//|     setenv("ZOO", "tar", 1 /*true*/); // overridden
    // SAFETY: the arguments are NUL-terminated literals; setenv copies them. Other test threads are not synchronised here, as upstream.
    unsafe { libc::setenv(c"ZOO".as_ptr(), c"tar".as_ptr(), 1) };
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     bool const ret = tr_spawn_async(std::data(args), env, {}, &error);
    let ret: bool = match tr_spawn_async(args.as_ptr(), &env, b"") { Ok(()) => true, Err(e) => { error = e; false } };
//|     EXPECT_TRUE(ret);
    EXPECT_TRUE!(ret);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     waitForFileToBeReadable(result_path);
    SubprocessTest::waitForFileToBeReadable(&result_path);
//|
//|     auto in = std::ifstream{ result_path, std::ios_base::in };
    let mut in_ = ifstream_open(&result_path);
//|     EXPECT_TRUE(in.is_open()) << strerror(errno);
    // SAFETY: strerror returns a valid NUL-terminated string, read at once
    let strerror_text = unsafe { cstr_to_sv(libc::strerror(errno()) as *const c_char) };
    EXPECT_TRUE!(in_.is_some(); B(strerror_text));
//|
//|     auto line = std::string{};
    let mut line: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_env_value1, line);
    EXPECT_EQ!(test_env_value1, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_env_value2, line);
    EXPECT_EQ!(test_env_value2, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_env_value3, line);
    EXPECT_EQ!(test_env_value3, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_env_value4, line);
    EXPECT_EQ!(test_env_value4, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ(test_env_value5, line);
    EXPECT_EQ!(test_env_value5, line);
//|
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     EXPECT_EQ("<null>"sv, line);
    EXPECT_EQ!(sv!("<null>"), line);
//|
//|     EXPECT_FALSE(std::getline(in, line));
    EXPECT_FALSE!(getline(&mut in_, &mut line));
//| }
});
//|
//| TEST_P(SubprocessTest, SpawnAsyncCwdExplicit)
//| {
TEST_P!(SubprocessTest, SpawnAsyncCwdExplicit, |this| {
//|     auto const test_dir = sandbox_.path();
    let test_dir: Vec<u8> = this.sandbox_.path().clone();
//|     auto const result_path = buildSandboxPath("result.txt");
    let result_path: Vec<u8> = this.buildSandboxPath(b"result.txt");
//|
//|     auto const args = std::array<char const*, 4>{ self_path_.c_str(), result_path.c_str(), arg_dump_cwd_.c_str(), nullptr };
    let self_path_c = shim::c_str(&this.self_path_);
    let result_path_c = shim::c_str(&result_path);
    let arg_dump_cwd_c = shim::c_str(&this.arg_dump_cwd_);
    let args: [*const c_char; 4] = [self_path_c.as_ptr(), result_path_c.as_ptr(), arg_dump_cwd_c.as_ptr(), std::ptr::null()];
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     bool const ret = tr_spawn_async(std::data(args), {}, test_dir, &error);
    let ret: bool = match tr_spawn_async(args.as_ptr(), &BTreeMap::new(), &test_dir) { Ok(()) => true, Err(e) => { error = e; false } };
//|     EXPECT_TRUE(ret);
    EXPECT_TRUE!(ret);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     waitForFileToBeReadable(result_path);
    SubprocessTest::waitForFileToBeReadable(&result_path);
//|
//|     auto in = std::ifstream{ result_path, std::ios_base::in };
    let mut in_ = ifstream_open(&result_path);
//|     EXPECT_TRUE(in.is_open()) << strerror(errno);
    // SAFETY: strerror returns a valid NUL-terminated string, read at once
    let strerror_text = unsafe { cstr_to_sv(libc::strerror(errno()) as *const c_char) };
    EXPECT_TRUE!(in_.is_some(); B(strerror_text));
//|
//|     auto line = std::string{};
    let mut line: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     auto expected = std::string{ test_dir };
    let mut expected: Vec<u8> = test_dir.clone();
//|     tr_sys_path_native_separators(std::data(expected));
    tr_sys_path_native_separators(expected.as_mut_ptr() as *mut c_char);
//|     auto actual = line;
    let mut actual: Vec<u8> = line.clone();
//|     tr_sys_path_native_separators(std::data(actual));
    tr_sys_path_native_separators(actual.as_mut_ptr() as *mut c_char);
//|     EXPECT_EQ(expected, actual);
    EXPECT_EQ!(expected, actual);
//|
//|     EXPECT_FALSE(std::getline(in, line));
    EXPECT_FALSE!(getline(&mut in_, &mut line));
//| }
});
//|
//| TEST_P(SubprocessTest, SpawnAsyncCwdInherit)
//| {
TEST_P!(SubprocessTest, SpawnAsyncCwdInherit, |this| {
//|     auto const result_path = buildSandboxPath("result.txt");
    let result_path: Vec<u8> = this.buildSandboxPath(b"result.txt");
//|     auto const expected_cwd = nativeCwd();
    let expected_cwd: Vec<u8> = SubprocessTest::nativeCwd();
//|
//|     auto const args = std::array<char const*, 4>{ self_path_.c_str(), result_path.data(), arg_dump_cwd_.data(), nullptr };
    let self_path_c = shim::c_str(&this.self_path_);
    let result_path_c = shim::c_str(&result_path);
    let arg_dump_cwd_c = shim::c_str(&this.arg_dump_cwd_);
    let args: [*const c_char; 4] = [self_path_c.as_ptr(), result_path_c.as_ptr(), arg_dump_cwd_c.as_ptr(), std::ptr::null()];
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const ret = tr_spawn_async(std::data(args), {}, {}, &error);
    let ret: bool = match tr_spawn_async(args.as_ptr(), &BTreeMap::new(), b"") { Ok(()) => true, Err(e) => { error = e; false } };
//|     EXPECT_TRUE(ret);
    EXPECT_TRUE!(ret);
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|
//|     waitForFileToBeReadable(result_path);
    SubprocessTest::waitForFileToBeReadable(&result_path);
//|
//|     auto in = std::ifstream{ result_path, std::ios_base::in };
    let mut in_ = ifstream_open(&result_path);
//|     EXPECT_TRUE(in.is_open()) << strerror(errno);
    // SAFETY: strerror returns a valid NUL-terminated string, read at once
    let strerror_text = unsafe { cstr_to_sv(libc::strerror(errno()) as *const c_char) };
    EXPECT_TRUE!(in_.is_some(); B(strerror_text));
//|
//|     auto line = std::string{};
    let mut line: Vec<u8> = Vec::new();
//|     EXPECT_TRUE(std::getline(in, line));
    EXPECT_TRUE!(getline(&mut in_, &mut line));
//|     auto actual = line;
    let mut actual: Vec<u8> = line.clone();
//|     tr_sys_path_native_separators(std::data(actual));
    tr_sys_path_native_separators(actual.as_mut_ptr() as *mut c_char);
//|     EXPECT_EQ(expected_cwd, actual);
    EXPECT_EQ!(expected_cwd, actual);
//|
//|     EXPECT_FALSE(std::getline(in, line));
    EXPECT_FALSE!(getline(&mut in_, &mut line));
//| }
});
//|
//| TEST_P(SubprocessTest, SpawnAsyncCwdMissing)
//| {
TEST_P!(SubprocessTest, SpawnAsyncCwdMissing, |this| {
//|     auto const result_path = buildSandboxPath("result.txt");
    let result_path: Vec<u8> = this.buildSandboxPath(b"result.txt");
//|
//|     auto const args = std::array<char const*, 4>{ self_path_.c_str(), result_path.data(), arg_dump_cwd_.data(), nullptr };
    let self_path_c = shim::c_str(&this.self_path_);
    let result_path_c = shim::c_str(&result_path);
    let arg_dump_cwd_c = shim::c_str(&this.arg_dump_cwd_);
    let args: [*const c_char; 4] = [self_path_c.as_ptr(), result_path_c.as_ptr(), arg_dump_cwd_c.as_ptr(), std::ptr::null()];
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const ret = tr_spawn_async(std::data(args), {}, TR_IF_WIN32("C:\\", "/") "tr-missing-test-work-dir", &error);
    let ret: bool = match tr_spawn_async(args.as_ptr(), &BTreeMap::new(), &[&TR_IF_WIN32!(b"C:\\", b"/")[..], &b"tr-missing-test-work-dir"[..]].concat()) { Ok(()) => true, Err(e) => { error = e; false } };
//|     EXPECT_FALSE(ret);
    EXPECT_FALSE!(ret);
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_NE(0, error.code());
    EXPECT_NE!(0, error.code());
//|     EXPECT_NE(""sv, error.message());
    EXPECT_NE!(sv!(""), error.message());
//| }
});
//|
//| INSTANTIATE_TEST_SUITE_P(
//|     Subprocess,
//|     SubprocessTest,
//|     TR_IF_WIN32(
//|         ::testing::Values( //
//|             getTestProgramPath("subprocess-test.exe"),
//|             getTestProgramPath("subprocess-test.cmd")),
//|         ::testing::Values( //
//|             getTestProgramPath("subprocess-test"))));
// The Windows arm (subprocess-test.exe, subprocess-test.cmd) is inactive on this platform (R4.27).
INSTANTIATE_TEST_SUITE_P!(
    Subprocess,
    SubprocessTest,
    [SpawnAsyncMissingExec, SpawnAsyncArgs, SpawnAsyncEnv, SpawnAsyncCwdExplicit, SpawnAsyncCwdInherit, SpawnAsyncCwdMissing],
    [getTestProgramPath(b"subprocess-test")]
);
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
