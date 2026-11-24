use crate::*;
//@ upstream: tests/libtransmission/test-fixtures.h
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdlib> // getenv()
use libc;
use std::os::raw::{c_char, c_void};
//| #include <cstring> // strlen()
// [no-equivalent: already imported]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex> // std::once_flag()
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <event2/event.h>
use crate::ev_loop::evcompat::*;
//|
//| #include <libtransmission/crypto-utils.h> // tr_base64_decode()
use crate::crypto_utils::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h> // tr_sys_file_*()
use crate::file::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/torrent-ctor.h>
use crate::torrent_ctor::*;
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
// [gap: names used here come from headers this file reaches only transitively (transmission.h, log.h, session.h, torrent-metainfo.h, tr-strbuf.h)]
use crate::transmission::*;
use crate::log::*;
use crate::session::*;
use crate::torrent_metainfo::*;
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
use crate::shim::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| inline std::ostream& operator<<(std::ostream& os, tr_error const& err)
//| {
impl std::fmt::Display for tr_error {
    fn fmt(&self, os: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let err = self;
//|     os << err.message() << ' ' << err.code();
        write!(os, "{}{}{}", B(err.message()), ' ', err.code())?;
//|     return os;
        return Ok(());
//| }
    }
}
// SHIM-B10: the Display above writes escaped text (through B); bformat! passes it through.
impl crate::shim::strings::BEscaped for tr_error {}
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
//|
//| using file_func_t = std::function<void(char const* filename)>;
pub type file_func_t = Box<dyn FnMut(&[u8])>;
//|
//| static void depthFirstWalk(char const* path, file_func_t const& func)
//| {
pub fn depthFirstWalk(path: &[u8], func: &mut dyn FnMut(&[u8])) {
//|     if (auto const info = tr_sys_path_get_info(path); info && info->isFolder())
//|     {
{
    let info = tr_sys_path_get_info(path, 0, None);
    if info.is_some() && info.as_ref().unwrap().isFolder() {
//|         if (auto const odir = tr_sys_dir_open(path); odir != TR_BAD_SYS_DIR)
//|         {
{
    let odir = tr_sys_dir_open(path, None);
    if odir != TR_BAD_SYS_DIR {
//|             for (;;)
//|             {
loop {
//|                 char const* const name = tr_sys_dir_read_name(odir);
let mut odir_h = odir;
let name = tr_sys_dir_read_name(&mut odir_h, None);
//|                 if (name == nullptr)
//|                 {
let Some(name) = name else {
//|                     break;
break;
//|                 }
};
//|
//|                 if ("."sv != name && ".."sv != name)
//|                 {
let name_sv: &[u8] = name.to_bytes();
if sv!(".") != name_sv && sv!("..") != name_sv {
//|                     auto const child = fmt::format("{:s}/{:s}"sv, path, name);
let child: Vec<u8> = [path, b"/", name_sv].concat();
//|                     depthFirstWalk(child.c_str(), func);
depthFirstWalk(&child, func);
//|                 }
}
//|             }
}
//|
//|             tr_sys_dir_close(odir);
tr_sys_dir_close(odir, None);
//|         }
} }
//|     }
} }
//|
//|     func(path);
func(path);
//| }
}
//|
// HK-22: wait-for deadlines (the longest a test waits for an event) are multiplied by TR_TEST_DEADLINE_SCALE
// (integer 1..=20, default 1; scripts/asan.sh exports 5). Never used for intervals, timer periods,
// expected elapsed times, tolerances or asserted values. Not in upstream: test harness only.
// waitFor/waitFor__2 are scaled; waitFor__3 (event-loop pump) is NOT: callers also use it as an exact sleep (timer_test sleepMsec, dht_test waitFor).
pub fn test_deadline_scale() -> u32 {
    static SCALE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *SCALE.get_or_init(|| {
        parse_deadline_scale(std::env::var("TR_TEST_DEADLINE_SCALE").ok().as_deref())
    })
}
fn parse_deadline_scale(v: Option<&str>) -> u32 {
    v.and_then(|v| v.trim().parse::<u32>().ok()).map_or(1, |n| n.clamp(1, 20))
}
#[test]
fn hk22_deadline_scale_parse() {
    assert_eq!(parse_deadline_scale(None), 1);
    assert_eq!(parse_deadline_scale(Some("5")), 5);
    assert_eq!(parse_deadline_scale(Some(" 3 ")), 3);
    assert_eq!(parse_deadline_scale(Some("garbage")), 1);
    assert_eq!(parse_deadline_scale(Some("0")), 1);
    assert_eq!(parse_deadline_scale(Some("-2")), 1);
    assert_eq!(parse_deadline_scale(Some("999")), 20);
}
pub fn test_deadline(d: std::time::Duration) -> std::time::Duration {
    d * test_deadline_scale()
}
pub fn test_deadline_ms(m: milliseconds) -> milliseconds {
    m * i64::from(test_deadline_scale())
}
// RW-29: the one loop of waitFor and waitFor__3 (the two upstream bodies differ only in the deadline scale and the
// pump between checks). Upstream order: test first, then the strict `now > deadline`, then the pump.
pub(crate) fn wait_until(deadline: time_point<steady_clock>, test: &mut dyn FnMut() -> bool, pump: &mut dyn FnMut()) -> bool {
    loop {
        if test() {
            return true;
        }
        if steady_clock::now() > deadline {
            return false;
        }
        pump();
    }
}
//| inline bool waitFor(std::function<bool()> const& test, std::chrono::milliseconds msec)
//| {
pub fn waitFor(test: &mut dyn FnMut() -> bool, msec: milliseconds) -> bool {
//|     auto const deadline = std::chrono::steady_clock::now() + msec;
let deadline = steady_clock::now() + test_deadline_ms(msec); // HK-22
//|
//|     for (;;)
//|     {
// RW-29: the loop is wait_until; the lines below are its pieces in upstream order.
//|         if (test())
//|         {
//|             return true;
//|         }
//|
//|         if (std::chrono::steady_clock::now() > deadline)
//|         {
//|             return false;
//|         }
//|
//|         std::this_thread::sleep_for(10ms);
return wait_until(deadline, test, &mut || sleep_for(milliseconds(10)));
//|     }
//| }
}
//|
//| inline bool waitFor(std::function<bool()> const& test, int msec)
//| {
pub fn waitFor__2(test: &mut dyn FnMut() -> bool, msec: i32) -> bool {
//|     return waitFor(test, std::chrono::milliseconds{ msec });
return waitFor(test, milliseconds(msec as i64));
//| }
}
//|
//| inline bool waitFor(
//|     struct event_base* evb,
//|     std::function<bool()> const& test,
//|     std::chrono::milliseconds msec = std::chrono::seconds{ 5 })
//| {
pub fn waitFor__3(evb: *mut event_base, test: &mut dyn FnMut() -> bool, msec: milliseconds) -> bool {
//|     auto const deadline = std::chrono::steady_clock::now() + msec;
let deadline = steady_clock::now() + msec;
//|
//|     for (;;)
//|     {
// RW-29: the loop is wait_until; the lines below are its pieces in upstream order.
//|         if (test())
//|         {
//|             return true;
//|         }
//|
//|         if (std::chrono::steady_clock::now() > deadline)
//|         {
//|             return false;
//|         }
//|
//|         event_base_loop(evb, EVLOOP_ONCE | EVLOOP_NONBLOCK);
return wait_until(deadline, test, &mut || {
    // SAFETY: `evb` is a live event_base supplied by the caller, as in upstream.
    unsafe { event_base_loop(evb, (EVLOOP_ONCE | EVLOOP_NONBLOCK) as i32); }
});
//|     }
//| }
}
//|
//| class TransmissionTest : public ::testing::Test
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static void SetUpTestSuite()
//|     {
impl TransmissionTest {
    // [gap: protected members are used by derived test classes in other test modules; written pub(crate)]
    pub(crate) fn SetUpTestSuite() {
//|         tr_lib_init();
tr_lib_init();
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TransmissionTest;
impl Fixture for TransmissionTest {
    fn __new() -> Self { TransmissionTest }
    fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
}
//|
//| class Sandbox
//| {
//| public:
// [no-equivalent: access specifier]
//|     Sandbox()
//|         : parent_dir_{ getDefaultParentDir() }
//|         , sandbox_dir_{ createSandbox(parent_dir_, "transmission-test-XXXXXX") }
//|     {
impl Sandbox {
    pub fn new() -> Self {
        // [gap: mem-initialiser refers to an earlier member; both are computed first]
        let parent_dir_ = Sandbox::getDefaultParentDir();
        let sandbox_dir_ = Sandbox::createSandbox(&parent_dir_, &b"transmission-test-XXXXXX".to_vec());
        let mut this = Self { parent_dir_, sandbox_dir_ };
//|     }
        this
    }
}
//|
//|     ~Sandbox()
//|     {
impl Drop for Sandbox {
    fn drop(&mut self) {
//|         rimraf(sandbox_dir_);
        Sandbox::rimraf(&self.sandbox_dir_, false);
//|     }
    }
}
//|
//|     Sandbox(Sandbox const&) = delete;
// [no-equivalent: deleted special member]
//|     Sandbox(Sandbox&&) = delete;
// [no-equivalent: deleted special member]
//|     Sandbox& operator=(Sandbox const&) = delete;
// [no-equivalent: deleted special member]
//|     Sandbox& operator=(Sandbox&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     [[nodiscard]] constexpr std::string const& path() const
//|     {
impl Sandbox {
    pub fn path(&self) -> &Vec<u8> {
//|         return sandbox_dir_;
        return &self.sandbox_dir_;
//|     }
    }
}
//|
//|     static std::string createSandbox(std::string const& parent_dir, std::string const& tmpl)
//|     {
impl Sandbox {
    pub fn createSandbox(parent_dir: &Vec<u8>, tmpl: &Vec<u8>) -> Vec<u8> {
//|         auto path = fmt::format(FMT_STRING("{:s}/{:s}"sv), tr_sys_path_resolve(parent_dir), tmpl);
        // [deviation: test_fixtures.002]
        let mut path = format!("{}/{}", B(&tr_sys_path_resolve(parent_dir, None)), B(tmpl)).into_bytes();
        // [deviation: test_fixtures.005]
        path.push(0);
//|         tr_sys_dir_create_temp(std::data(path));
        let tmpl_len = path.len() - 1;
        if !tr_sys_dir_create_temp(&mut path[..tmpl_len], None) {
            panic!("createSandbox: cannot create a temp dir from {}", String::from_utf8_lossy(&path));
        }
//|         tr_sys_path_native_separators(std::data(path));
        tr_sys_path_native_separators(path.as_mut_ptr() as *mut c_char);
        // [deviation: test_fixtures.006]
        path.pop();
//|         return path;
        return path;
//|     }
    }
}
//|
//| protected:
// [no-equivalent: access specifier]
//|     static std::string getDefaultParentDir()
//|     {
impl Sandbox {
    fn getDefaultParentDir() -> Vec<u8> {
//|         if (auto* const path = getenv("TMPDIR"); path != nullptr)
//|         {
        {
            let path = std::env::var_os("TMPDIR");
            if let Some(path) = path {
//|             return path;
                return path.as_encoded_bytes().to_vec();
//|         }
            } }
//|
//|         auto error = tr_error{};
//|         return tr_sys_dir_get_current(&error);
        // [deviation: test_fixtures.013]
        // Fallback is the system temp dir, not the cwd, so test litter stays out of the repo.
        return std::env::temp_dir().as_os_str().as_encoded_bytes().to_vec();
//|     }
    }
}
//|
//|     static void rimraf(std::string const& path, bool verbose = false)
//|     {
impl Sandbox {
    pub(crate) fn rimraf(path: &Vec<u8>, verbose: bool) {
//|         auto remove = [verbose](char const* filename)
//|         {
        let mut remove = move |filename: &[u8]| {
//|             if (verbose)
//|             {
            if verbose {
//|                 std::cerr << "cleanup: removing '" << filename << "'\n";
                eprint!("cleanup: removing '{}'\n", B(filename));
//|             }
            }
//|
//|             tr_sys_path_remove(filename);
            tr_sys_path_remove__2(&filename.to_vec(), None);
//|         };
        };
//|
//|         depthFirstWalk(path.c_str(), remove);
        depthFirstWalk(path, &mut remove);
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     std::string const parent_dir_;
// [no-equivalent: field; see struct Sandbox below]
//|     std::string const sandbox_dir_;
// [no-equivalent: field; see struct Sandbox below]
//| };
#[repr(C)]
#[derive(Debug)]
pub struct Sandbox {
    parent_dir_: Vec<u8>,
    sandbox_dir_: Vec<u8>,
}
//|
//| class SandboxedTest : public TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     [[nodiscard]] std::string sandboxDir() const
//|     {
impl SandboxedTest {
    pub(crate) fn sandboxDir(&self) -> Vec<u8> {
//|         return sandbox_.path();
        return self.sandbox_.path().clone();
//|     }
    }
}
//|
//|     [[nodiscard]] static auto currentTestName()
//|     {
impl SandboxedTest {
    pub(crate) fn currentTestName() -> Vec<u8> {
//|         auto const* i = ::testing::UnitTest::GetInstance()->current_test_info();
        let i = current_test_info();
//|         auto child = std::string(i->test_suite_name());
        let mut child = i.test_suite_name().to_bytes().to_vec();
//|         child += '_';
        child.push(b'_');
//|         child += i->name();
        child.extend_from_slice(i.name().to_bytes());
//|         return child;
        return child;
//|     }
    }
}
//|
//|     static void buildParentDir(std::string_view path)
//|     {
impl SandboxedTest {
    pub(crate) fn buildParentDir(path: &[u8]) {
//|         auto const tmperr = errno;
        let tmperr = errno();
//|
//|         auto dir = tr_pathbuf{ path };
        let mut dir = tr_pathbuf::from_parts(&[path]);
//|         dir.popdir();
        dir.popdir();
//|         if (auto const info = tr_sys_path_get_info(path); !info)
//|         {
        {
            let info = tr_sys_path_get_info(path, 0, None);
            if info.is_none() {
//|             auto error = tr_error{};
                let mut error = tr_error::new();
//|             tr_sys_dir_create(dir, TR_SYS_DIR_CREATE_PARENTS, 0700, &error);
                tr_sys_dir_create__2(&dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, Some(&mut error));
//|             EXPECT_FALSE(error) << "path[" << path << "] dir[" << dir << "] " << error;
                EXPECT_FALSE!(error.operator_bool(); "path[", B(path), "] dir[", dir, "] ", error);
//|         }
            } }
//|
//|         errno = tmperr;
        set_errno(tmperr);
//|     }
    }
}
//|
//|     static void blockingFileWrite(tr_sys_file_t fd, void const* data, size_t data_len, tr_error* error = nullptr)
//|     {
impl SandboxedTest {
    pub(crate) fn blockingFileWrite(fd: tr_sys_file_t, data: &[u8], data_len: usize, error: Option<&mut tr_error>) {
//|         auto local_error = tr_error{};
        let mut local_error = tr_error::new();
        // [deviation: test_fixtures.010]
        let mut error = error;
//|         if (error == nullptr)
//|         {
        if error.is_none() {
//|             error = &local_error;
            error = Some(&mut local_error);
//|         }
        }
//|
//|         uint64_t n_left = data_len;
        let mut n_left: u64 = data_len as u64;
//|         auto const* left = static_cast<uint8_t const*>(data);
        // RW-29: the caller's slice; data_len bytes of it are written (a shorter slice is a caller bug and panics here).
        let mut left: &[u8] = &data[..data_len];
//|         while (n_left > 0)
//|         {
        while n_left > 0 {
//|             uint64_t n = {};
            let mut n: u64 = 0;
//|             if (!tr_sys_file_write(fd, left, n_left, &n, error))
//|             {
            if !tr_sys_file_write(fd, &left[..n_left as usize], Some(&mut n), error.as_deref_mut()) {
//|                 fmt::print(stderr, "Error writing file: '{:s}'\n", error->message());
                // [deviation: test_fixtures.003]
                eprint!("Error writing file: '{}'\n", B(error.as_ref().unwrap().message()));
//|                 break;
                break;
//|             }
            }
//|
//|             left += n;
            left = &left[n as usize..];
//|             n_left -= n;
            n_left = n_left.wrapping_sub(n);
//|         }
        }
//|     }
    }
}
//|
//|     static void createTmpfileWithContents(char* tmpl, void const* payload, size_t n)
//|     {
impl SandboxedTest {
    pub(crate) fn createTmpfileWithContents(tmpl: *mut c_char, payload: &[u8], n: usize) {
//|         auto const tmperr = errno;
        let tmperr = errno();
//|
//|         buildParentDir(tmpl);
        SandboxedTest::buildParentDir(c_sv(tmpl));
//|
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         auto const fd = tr_sys_file_open_temp(tmpl, &error);
        // SAFETY: tmpl is the NUL-terminated, writable template built above (moved unsafe: the callee became `unsafe fn`, RS-18)
        let fd = unsafe { tr_sys_file_open_temp(tmpl, Some(&mut error)) };
//|         blockingFileWrite(fd, payload, n, &error);
        SandboxedTest::blockingFileWrite(fd, payload, n, Some(&mut error));
//|         tr_sys_file_close(fd, &error);
        tr_sys_file_close(fd, Some(&mut error));
//|         if (error)
//|         {
        if error.operator_bool() {
//|             fmt::print(
//|                 "Couldn't create '{path}': {error} ({error_code})\n",
//|                 fmt::arg("path", tmpl),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code()));
            // [deviation: test_fixtures.004]
            print!("Couldn't create '{path}': {error} ({error_code})\n", path = B(c_sv(tmpl)), error = B(error.message()), error_code = error.code());
//|         }
        }
//|         sync();
        SandboxedTest::sync();
//|
//|         errno = tmperr;
        set_errno(tmperr);
//|     }
    }
}
//|
//|     static void createFileWithContents(std::string_view path, void const* payload, size_t n)
//|     {
impl SandboxedTest {
    pub(crate) fn createFileWithContents(path: &[u8], payload: &[u8], n: usize) {
//|         auto const tmperr = errno;
        let tmperr = errno();
//|
//|         buildParentDir(path);
        SandboxedTest::buildParentDir(path);
//|
//|         auto const fd = tr_sys_file_open(
//|             tr_pathbuf{ path },
//|             TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE | TR_SYS_FILE_TRUNCATE,
//|             0600,
//|             nullptr);
        let fd = tr_sys_file_open(tr_pathbuf::from_parts(&[path]).c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, None);
//|         blockingFileWrite(fd, payload, n);
        SandboxedTest::blockingFileWrite(fd, payload, n, None);
//|         tr_sys_file_close(fd);
        tr_sys_file_close(fd, None);
//|         sync();
        SandboxedTest::sync();
//|
//|         errno = tmperr;
        set_errno(tmperr);
//|     }
    }
}
//|
//|     static void createFileWithContents(std::string_view path, std::string_view payload)
//|     {
impl SandboxedTest {
    pub(crate) fn createFileWithContents__2(path: &[u8], payload: &[u8]) {
//|         createFileWithContents(path, std::data(payload), std::size(payload));
        SandboxedTest::createFileWithContents(path, payload, payload.len());
//|     }
    }
}
//|
//|     static void createFileWithContents(std::string_view path, void const* payload)
//|     {
impl SandboxedTest {
    pub(crate) fn createFileWithContents__3(path: &[u8], payload: *const c_void) {
//|         createFileWithContents(path, payload, strlen(static_cast<char const*>(payload)));
        let payload = c_sv(payload as *const c_char);
        SandboxedTest::createFileWithContents(path, payload, payload.len());
//|     }
    }
}
//|
//|     bool verbose_ = false;
// [no-equivalent: field; see struct SandboxedTest below]
//|
//|     static void sync()
//|     {
impl SandboxedTest {
    pub(crate) fn sync() {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|         ::sync();
        // SAFETY: sync() takes no arguments and has no preconditions.
        unsafe { libc::sync(); }
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     Sandbox sandbox_;
// [no-equivalent: field; see struct SandboxedTest below]
//| };
#[repr(C)]
#[derive(Debug)]
pub struct SandboxedTest {
    pub base: TransmissionTest,
    pub(crate) verbose_: bool,
    sandbox_: Sandbox,
}
impl Fixture for SandboxedTest {
    fn __new() -> Self {
        SandboxedTest { base: TransmissionTest::__new(), verbose_: false, sandbox_: Sandbox::new() }
    }
    fn SetUpTestSuite() { TransmissionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| class SessionTest : public SandboxedTest
//| {
//| private:
// [no-equivalent: access specifier]
//|     std::shared_ptr<tr_variant> settings_;
// [no-equivalent: field; see struct SessionTest below]
//|
//|     tr_session* sessionInit(tr_variant& settings)
//|     {
impl SessionTest {
    // RW-29: an associated fn over the SandboxedTest base, so SetUp can lend it next to the settings field.
    fn sessionInit(base: &SandboxedTest, settings: &mut tr_variant) -> *mut tr_session {
//|         auto* const settings_map = settings.get_if<tr_variant::Map>();
        // [deviation: test_fixtures.011]
        let Some(settings_map) = settings.get_if::<tr_variant__Map>() else {
//|         EXPECT_NE(settings_map, nullptr);
            // SHIM-B16: fatal (ASSERT semantics); the map is used below.
            panic!("sessionInit: settings is not a map");
        };
//|
//|         // download dir
//|         auto key = TR_KEY_download_dir;
        let mut key = TR_KEY_download_dir;
//|         auto val = settings_map->value_if<std::string_view>(key).value_or("Downloads"sv);
        let mut val: &[u8] = settings_map.value_if::<&[u8]>(key as tr_quark).unwrap_or(sv!("Downloads"));
//|         auto const download_dir = tr_pathbuf{ sandboxDir(), '/', val };
        let download_dir = tr_pathbuf::from_parts(&[&base.sandboxDir(), b"/", &val]);
//|         tr_sys_dir_create(download_dir, TR_SYS_DIR_CREATE_PARENTS, 0700);
        tr_sys_dir_create__2(&download_dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None);
//|         (*settings_map)[key] = download_dir.sv();
        settings_map.operator_index(&(key as tr_quark)).operator_assign(download_dir.sv());
//|
//|         // incomplete dir
//|         key = TR_KEY_incomplete_dir;
        key = TR_KEY_incomplete_dir;
//|         val = settings_map->value_if<std::string_view>(key).value_or("Incomplete"sv);
        val = settings_map.value_if::<&[u8]>(key as tr_quark).unwrap_or(sv!("Incomplete"));
//|         auto const incomplete_dir = tr_pathbuf{ sandboxDir(), '/', val };
        let incomplete_dir = tr_pathbuf::from_parts(&[&base.sandboxDir(), b"/", &val]);
//|         (*settings_map)[key] = incomplete_dir.sv();
        settings_map.operator_index(&(key as tr_quark)).operator_assign(incomplete_dir.sv());
//|
//|         // blocklists
//|         tr_sys_dir_create(tr_pathbuf{ sandboxDir(), "/blocklists" }, TR_SYS_DIR_CREATE_PARENTS, 0700);
        tr_sys_dir_create__2(&tr_pathbuf::from_parts(&[&base.sandboxDir(), b"/blocklists"]), TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None);
//|
//|         applyQuietDefaults(*settings_map);
        SessionTest::apply_quiet_defaults(base.verbose_, settings_map);
//|
//|         return tr_sessionInit(sandboxDir(), !verbose_, settings);
        // [BUG-78] tr_sessionInit writes the process-global log level/queue: serialize it with the log-state tests (scoped, so a test body holding the lock never nests)
        let _g = crate::shim::gtest::global_state_lock();
        return tr_sessionInit(&base.sandboxDir(), !base.verbose_, settings);
//|     }
    }
}
//|
//| protected:
// [no-equivalent: access specifier]
//|     enum class ZeroTorrentState : uint8_t
//|     {
//|         NoFiles,
//|         Partial,
//|         Complete
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct SessionTest__ZeroTorrentState(pub u8);
impl SessionTest__ZeroTorrentState {
    pub const NoFiles: SessionTest__ZeroTorrentState = SessionTest__ZeroTorrentState(0);
    pub const Partial: SessionTest__ZeroTorrentState = SessionTest__ZeroTorrentState(SessionTest__ZeroTorrentState::NoFiles.0 + 1);
    pub const Complete: SessionTest__ZeroTorrentState = SessionTest__ZeroTorrentState(SessionTest__ZeroTorrentState::Partial.0 + 1);
}
//|
//|     [[nodiscard]] tr_torrent* createTorrentAndWaitForVerifyDone(tr_ctor* ctor)
//|     {
impl SessionTest {
    pub(crate) fn createTorrentAndWaitForVerifyDone(&mut self, ctor: &mut tr_ctor) -> *mut tr_torrent {
        // [deviation: test_fixtures.017]
        let notifier = self.verified_.clone();
//|         auto verified_lock = std::unique_lock(verified_mutex_);
        // [deviation: test_fixtures.019] HK-46: the lock covers only the snapshot; it is released before tr_torrentNew (form B: the add waits for the session thread, where a verify-done callback queued ahead needs this lock) and taken again before the wait
//|         auto const n_previously_verified = std::size(verified_);
        let n_previously_verified: usize = verify_lock(&notifier).len();
//|
//|         ctor->set_verify_done_callback(
//|             [this](tr_torrent* const tor)
//|             {
        let callback_notifier = notifier.clone();
        ctor.set_verify_done_callback(Some(Box::new(move |tor: *mut tr_torrent| {
//|                 auto lambda_verified_lock = std::lock_guard{ verified_mutex_ };
//|                 verified_.emplace_back(tor);
//|                 verified_cv_.notify_one();
            verify_notify(&callback_notifier, tor);
//|             });
        })));
//|
//|         auto* const tor = tr_torrentNew(ctor, nullptr);
        let tor: *mut tr_torrent = tr_torrentNew(Some(ctor), None);
//|         auto const stop_waiting = [this, tor, n_previously_verified]()
//|         {
//|             return std::size(verified_) > n_previously_verified && verified_.back() == tor;
//|         };
        // RW-29: stop_waiting is verify_wait's predicate (verify_stop_waiting).
//|
//|         EXPECT_NE(nullptr, tor);
        EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
        let verified_lock = verify_lock(&notifier);
//|         verified_cv_.wait_for(verified_lock, 20s, stop_waiting);
        // SHIM-B17: a timed-out verify is reported as such, not as a later misleading failure.
        if !verify_wait(&notifier, verified_lock, tor, n_previously_verified, std::time::Duration::from_secs(20 * u64::from(test_deadline_scale()))) {
            panic!("verify did not finish in {} s", 20 * test_deadline_scale());
        }
//|         return tor;
        return tor;
//|     }
    }
}
//|
//|     [[nodiscard]] tr_torrent* zeroTorrentInit(ZeroTorrentState state)
//|     {
impl SessionTest {
    pub(crate) fn zeroTorrentInit(&mut self, state: SessionTest__ZeroTorrentState) -> *mut tr_torrent {
//|         // 1048576 files-filled-with-zeroes/1048576
//|         //    4096 files-filled-with-zeroes/4096
//|         //     512 files-filled-with-zeroes/512
//|         static auto constexpr BencBase64 =
//|             "ZDg6YW5ub3VuY2UzMTpodHRwOi8vd3d3LmV4YW1wbGUuY29tL2Fubm91bmNlMTA6Y3JlYXRlZCBi"
//|             "eTI1OlRyYW5zbWlzc2lvbi8yLjYxICgxMzQwNykxMzpjcmVhdGlvbiBkYXRlaTEzNTg3MDQwNzVl"
//|             "ODplbmNvZGluZzU6VVRGLTg0OmluZm9kNTpmaWxlc2xkNjpsZW5ndGhpMTA0ODU3NmU0OnBhdGhs"
//|             "NzoxMDQ4NTc2ZWVkNjpsZW5ndGhpNDA5NmU0OnBhdGhsNDo0MDk2ZWVkNjpsZW5ndGhpNTEyZTQ6"
//|             "cGF0aGwzOjUxMmVlZTQ6bmFtZTI0OmZpbGVzLWZpbGxlZC13aXRoLXplcm9lczEyOnBpZWNlIGxl"
//|             "bmd0aGkzMjc2OGU2OnBpZWNlczY2MDpRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj"
//|             "/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv17"
//|             "26aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGEx"
//|             "Uv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJ"
//|             "tGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GI"
//|             "QxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZC"
//|             "S1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8K"
//|             "T9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9um"
//|             "o/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9"
//|             "e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRh"
//|             "MVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMY"
//|             "SbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLOlf5A+Tz30nMBVuNM2hpV3wg/103"
//|             "OnByaXZhdGVpMGVlZQ==";
        const BencBase64: &[u8] = concat!(
            "ZDg6YW5ub3VuY2UzMTpodHRwOi8vd3d3LmV4YW1wbGUuY29tL2Fubm91bmNlMTA6Y3JlYXRlZCBi",
            "eTI1OlRyYW5zbWlzc2lvbi8yLjYxICgxMzQwNykxMzpjcmVhdGlvbiBkYXRlaTEzNTg3MDQwNzVl",
            "ODplbmNvZGluZzU6VVRGLTg0OmluZm9kNTpmaWxlc2xkNjpsZW5ndGhpMTA0ODU3NmU0OnBhdGhs",
            "NzoxMDQ4NTc2ZWVkNjpsZW5ndGhpNDA5NmU0OnBhdGhsNDo0MDk2ZWVkNjpsZW5ndGhpNTEyZTQ6",
            "cGF0aGwzOjUxMmVlZTQ6bmFtZTI0OmZpbGVzLWZpbGxlZC13aXRoLXplcm9lczEyOnBpZWNlIGxl",
            "bmd0aGkzMjc2OGU2OnBpZWNlczY2MDpRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj",
            "/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv17",
            "26aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJtGEx",
            "Uv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GIQxhJ",
            "tGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZCS1GI",
            "QxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8KT9ZC",
            "S1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9umo/8K",
            "T9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9e9um",
            "o/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRhMVL9",
            "e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMYSbRh",
            "MVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLUYhDGEm0YTFS/XvbpqP/Ck/WQktRiEMY",
            "SbRhMVL9e9umo/8KT9ZCS1GIQxhJtGExUv1726aj/wpP1kJLOlf5A+Tz30nMBVuNM2hpV3wg/103",
            "OnByaXZhdGVpMGVlZQ=="
        ).as_bytes();
//|
//|         // create the torrent ctor
//|         auto const benc = tr_base64_decode(BencBase64);
        let benc: Vec<u8> = tr_base64_decode(BencBase64);
//|         EXPECT_LT(0U, std::size(benc));
        EXPECT_LT!(0, benc.len());
//|         auto* ctor = tr_ctorNew(session_);
        let mut ctor = tr_ctorNew(self.session());
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         EXPECT_TRUE(tr_ctorSetMetainfo(ctor, std::data(benc), std::size(benc), &error));
        let uv = &mut ctor;
        EXPECT_TRUE!(tr_ctorSetMetainfo(uv, benc.as_ptr() as *const c_char, benc.len(), Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         tr_ctorSetPaused(ctor, TR_FORCE, true);
        tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
//|
//|         // maybe create the files
//|         if (state != ZeroTorrentState::NoFiles)
//|         {
        if state != SessionTest__ZeroTorrentState::NoFiles {
//|             auto const* const metainfo = tr_ctorGetMetainfo(ctor);
            let metainfo_ptr: *const tr_torrent_metainfo = tr_ctorGetMetainfo(&ctor);
            // SHIM-B16: upstream dereferences this pointer; null is fatal here before any use.
            assert!(!metainfo_ptr.is_null(), "zeroTorrentInit: ctor has no metainfo");
            // [deviation: test_fixtures.016]
            let metainfo: &tr_torrent_metainfo = ctor.metainfo();
            assert!(std::ptr::eq(metainfo_ptr, metainfo));
//|             for (tr_file_index_t i = 0, n = metainfo->file_count(); i < n; ++i)
//|             {
            {
                let mut i: tr_file_index_t = 0;
                let n: tr_file_index_t = metainfo.file_count();
                while i < n {
//|                 auto const base = state == ZeroTorrentState::Partial && tr_sessionIsIncompleteDirEnabled(session_) ?
//|                     tr_sessionGetIncompleteDir(session_) :
//|                     tr_sessionGetDownloadDir(session_);
                    let base: *const c_char = if state == SessionTest__ZeroTorrentState::Partial && tr_sessionIsIncompleteDirEnabled(self.session()) { tr_sessionGetIncompleteDir(self.session()) } else { tr_sessionGetDownloadDir(self.session()) };
//|                 auto const& subpath = metainfo->file_subpath(i);
                    let subpath: &Vec<u8> = metainfo.file_subpath(i);
//|                 auto const partial = state == ZeroTorrentState::Partial && i == 0;
                    let partial: bool = state == SessionTest__ZeroTorrentState::Partial && i == 0;
//|                 auto const suffix = std::string_view{ partial ? ".part" : "" };
                    let suffix: &[u8] = if partial { b".part" } else { b"" };
//|                 auto const filename = tr_pathbuf{ base, '/', subpath, suffix };
                    let filename = tr_pathbuf::from_parts(&[cs(base).to_bytes(), b"/", subpath, suffix]);
//|
//|                 auto dirname = tr_pathbuf{ filename.sv() };
                    let mut dirname = tr_pathbuf::from_parts(&[filename.sv()]);
//|                 dirname.popdir();
                    dirname.popdir();
//|                 tr_sys_dir_create(dirname, TR_SYS_DIR_CREATE_PARENTS, 0700);
                    tr_sys_dir_create__2(&dirname, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None);
//|
//|                 auto fd = tr_sys_file_open(filename, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE | TR_SYS_FILE_TRUNCATE, 0600);
                    let fd = tr_sys_file_open(filename.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, None);
                    // SHIM-B17: a failed fixture open is reported here, not as a later misleading failure.
                    assert!(fd >= 0, "fixture: cannot create file");
//|                 auto const file_size = metainfo->file_size(i);
                    let file_size: u64 = metainfo.file_size(i);
//|                 for (uint64_t j = 0; j < file_size; ++j)
//|                 {
                    // [deviation: test_fixtures.018] chunked write from one buffer; same file bytes as the byte-wise loop
                    let mut buf = vec![0u8; file_size as usize];
                    if partial {
                        let n = file_size.min(metainfo.piece_size() as u64) as usize;
                        buf[..n].fill(1);
                    }
                    let mut off = 0usize;
                    // [folded: buf above holds every ch]
//|                     auto const ch = partial && j < metainfo->piece_size() ? '\1' : '\0';
//|                     tr_sys_file_write(fd, &ch, 1, nullptr);
                    while off < buf.len() {
                        let mut n = 0u64;
                        assert!(tr_sys_file_write(fd, &buf[off..], Some(&mut n), None), "fixture: cannot write file");
                        assert!(n > 0, "fixture: zero-byte write");
                        off += n as usize;
                    }
//|                 }
//|
//|                 tr_sys_file_close(fd);
                    tr_sys_file_close(fd, None);
                    // [deviation: test_fixtures.014] BUG-63: tr_torrent::on_metainfo_completed() skips the verify (and so never calls the verify-done callback this fixture waits for) when is_new_torrent_a_seed() holds, i.e. when every file's mtime second is older than date_added_. The files used to be written byte by byte (~1 s per MiB; now chunked, test_fixtures.018), and under load the one-second clock can tick between the last write and tr_torrentNew(), which made the 20 s wait below time out. The mtime is moved one hour ahead so "modified after it was added" always holds and the verify always runs.
                    {
                        let mtime = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
                        let path_buf = std::path::PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(filename.sv()));
                        let f = std::fs::OpenOptions::new().write(true).open(&path_buf).expect("fixture: cannot reopen file");
                        f.set_modified(mtime).expect("fixture: cannot set file mtime");
                    }
//|                 sync();
                    SandboxedTest::sync();
//|             }
                    i = i.wrapping_add(1);
                }
            }
//|         }
        }
//|
//|         auto* const tor = createTorrentAndWaitForVerifyDone(ctor);
        let tor: *mut tr_torrent = self.createTorrentAndWaitForVerifyDone(&mut ctor);
//|         tr_ctorFree(ctor);
        tr_ctorFree(ctor);
//|         return tor;
        return tor;
//|     }
    }
}
//|
//|     [[nodiscard]] tr_torrent* zeroTorrentMagnetInit()
//|     {
impl SessionTest {
    pub(crate) fn zeroTorrentMagnetInit(&mut self) -> *mut tr_torrent {
//|         static auto constexpr V1Hash = "fa5794674a18241bec985ddc3390e3cb171345e4";
        const V1Hash: &[u8] = b"fa5794674a18241bec985ddc3390e3cb171345e4";
//|
//|         auto ctor = tr_ctorNew(session_);
        let mut ctor = tr_ctorNew(self.session());
//|         ctor->set_metainfo_from_magnet_link(V1Hash);
        ctor.set_metainfo_from_magnet_link(V1Hash, None);
//|         tr_ctorSetPaused(ctor, TR_FORCE, true);
        tr_ctorSetPaused(&mut ctor, TR_FORCE, true);
//|
//|         auto* const tor = tr_torrentNew(ctor, nullptr);
        let tor: *mut tr_torrent = tr_torrentNew(Some(&mut ctor), None);
//|         EXPECT_NE(nullptr, tor);
        EXPECT_NE!(std::ptr::null_mut::<tr_torrent>(), tor);
//|         tr_ctorFree(ctor);
        tr_ctorFree(ctor);
//|         return tor;
        return tor;
//|     }
    }
}
//|
//|     [[nodiscard]] tr_torrent* torrentInitFromFile(std::string_view filename)
//|     {
impl SessionTest {
    pub(crate) fn torrentInitFromFile(&mut self, filename: &[u8]) -> *mut tr_torrent {
//|         auto* const ctor = tr_ctorNew(session_);
        let mut ctor = tr_ctorNew(self.session());
//|
//|         auto const path = tr_pathbuf{ LIBTRANSMISSION_TEST_ASSETS_DIR, '/', filename };
        let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", filename]);
//|         EXPECT_TRUE(ctor->set_metainfo_from_file(path));
        let uv = ctor.set_metainfo_from_file(path.sv(), None);
        EXPECT_TRUE!(uv);
//|
//|         auto* const tor = createTorrentAndWaitForVerifyDone(ctor);
        let tor: *mut tr_torrent = self.createTorrentAndWaitForVerifyDone(&mut ctor);
//|         tr_ctorFree(ctor);
        tr_ctorFree(ctor);
//|         return tor;
        return tor;
//|     }
    }
}
//|
//|     void blockingTorrentVerify(tr_torrent* tor)
//|     {
impl SessionTest {
    pub(crate) fn blockingTorrentVerify(&mut self, tor: *mut tr_torrent) {
//|         EXPECT_NE(nullptr, tor->session);
        // SHIM-B16: fatal before any dereference of `tor` or its session.
        ASSERT_NE!(std::ptr::null_mut::<tr_torrent>(), tor; "blockingTorrentVerify: null torrent");
        let uv = torr(tor).session;
        ASSERT_NE!(std::ptr::null_mut::<tr_session>(), uv; "blockingTorrentVerify: torrent has no session");
//|         EXPECT_FALSE(tor->session->am_in_session_thread());
        let uv = session_ref(torr(tor).session).am_in_session_thread();
        EXPECT_FALSE!(uv);
//|
//|         auto verified_lock = std::unique_lock(verified_mutex_);
        // [deviation: test_fixtures.017]
        let notifier = self.verified_.clone();
        let verified_lock = verify_lock(&notifier);
//|
//|         auto const n_previously_verified = std::size(verified_);
        let n_previously_verified: usize = verified_lock.len();
//|         auto const stop_waiting = [this, tor, n_previously_verified]()
//|         {
//|             return std::size(verified_) > n_previously_verified && verified_.back() == tor;
//|         };
        // RW-29: stop_waiting is verify_wait's predicate (verify_stop_waiting).
//|         tr_torrentVerify(tor);
        // SAFETY: tor is the live torrent checked above (tr_torrentVerify takes the raw pointer)
        unsafe { tr_torrentVerify(tor) };
//|         verified_cv_.wait_for(verified_lock, 20s, stop_waiting);
        // SHIM-B17: a timed-out verify is reported as such, not as a later misleading failure.
        ASSERT_TRUE!(verify_wait(&notifier, verified_lock, tor, n_previously_verified, std::time::Duration::from_secs(20 * u64::from(test_deadline_scale()))); "verify did not finish in {} s", 20 * test_deadline_scale());
//|     }
    }
}
//|
//|     tr_session* session_ = nullptr;
// [no-equivalent: field; see struct SessionTest below]
//|
//|     tr_variant* settings()
//|     {
impl SessionTest {
    pub(crate) fn settings(&mut self) -> *mut tr_variant {
//|         if (!settings_)
//|         {
        if self.settings_.is_none() {
//|             settings_ = std::make_shared<tr_variant>(tr_variant::make_map(10U));
            self.settings_ = Some(Box::new(tr_variant::make_map(10)));
//|         }
        }
//|
//|         return settings_.get();
        // RW-29: the pointer is made from the safe settings_variant(); the variant stays at one address in its Box.
        return self.settings_variant() as *mut tr_variant;
//|     }
    }
}
// RW-29: the safe form of settings() (lazy, the same variant every time). Derived fixtures write keys through it
// before SessionTest::SetUp (IncompleteDirTest pattern) without a raw pointer.
impl SessionTest {
    fn settings_slot(slot: &mut Option<Box<tr_variant>>) -> &mut tr_variant {
        slot.get_or_insert_with(|| Box::new(tr_variant::make_map(10)))
    }
    pub(crate) fn settings_variant(&mut self) -> &mut tr_variant {
        SessionTest::settings_slot(&mut self.settings_)
    }
}
//|
//|     // Fills in any missing setting with one that keeps a session quiet and off the network.
//|     // Tests that start one of their own want the same treatment.
//|     void applyQuietDefaults(tr_variant::Map& settings_map) const
//|     {
impl SessionTest {
    pub(crate) fn applyQuietDefaults(&self, settings_map: &mut tr_variant__Map) {
        SessionTest::apply_quiet_defaults(self.base.verbose_, settings_map);
    }
    // RW-29: the body, over the verbose flag alone, so sessionInit (an associated fn) can call it.
    fn apply_quiet_defaults(verbose_: bool, settings_map: &mut tr_variant__Map) {
//|         settings_map.try_emplace(TR_KEY_port_forwarding_enabled, false);
        settings_map.try_emplace(TR_KEY_port_forwarding_enabled as tr_quark, false);
//|         settings_map.try_emplace(TR_KEY_dht_enabled, false);
        settings_map.try_emplace(TR_KEY_dht_enabled as tr_quark, false);
//|         settings_map.try_emplace(TR_KEY_message_level, verbose_ ? TR_LOG_DEBUG : TR_LOG_ERROR);
        settings_map.try_emplace(TR_KEY_message_level as tr_quark, (if verbose_ { TR_LOG_DEBUG } else { TR_LOG_ERROR }).0 as i64);
//|     }
    }
}
//|
//|     // Settings for a test that starts a second session, quieted the same way the fixture's own session is.
//|     // Only the settings named here are set. The quiet ones are left missing for
//|     // applyQuietDefaults() to fill in, and tr_sessionInit() supplies the rest.
//|     // The port is randomized so the two sessions do not contend for one.
//|     [[nodiscard]] tr_variant quietSettings() const
//|     {
impl SessionTest {
    pub(crate) fn quietSettings(&self) -> tr_variant {
//|         auto settings = tr_variant::make_map();
        let mut settings = tr_variant::make_map(0);
//|         auto* const settings_map = settings.get_if<tr_variant::Map>();
        // [deviation: test_fixtures.012]
        let Some(settings_map) = settings.get_if::<tr_variant__Map>() else {
            // SHIM-B16: fatal (ASSERT semantics); the map is used below.
            panic!("quietSettings: settings is not a map");
        };
//|         settings_map->insert_or_assign(TR_KEY_peer_port_random_on_start, true);
        settings_map.insert_or_assign(TR_KEY_peer_port_random_on_start as tr_quark, true);
//|         applyQuietDefaults(*settings_map);
        self.applyQuietDefaults(settings_map);
//|         return settings;
        return settings;
//|     }
    }
}
//|
//|     // Ends the fixture's session, releasing its hold on the config dir.
//|     void closeSession()
//|     {
impl SessionTest {
    pub(crate) fn closeSession(&mut self) {
//|         static auto constexpr DeadlineSecs = size_t{ 1 };
        const DeadlineSecs: usize = 1;
//|
//|         if (session_ != nullptr)
//|         {
        if !self.session_.is_null() {
//|             tr_sessionClose(session_, DeadlineSecs);
            // SAFETY: session_ is the live session created in SetUp().
            unsafe { tr_sessionClose(self.session_, DeadlineSecs) };
//|             session_ = nullptr;
            self.session_ = std::ptr::null_mut();
//|         }
        }
//|
//|         tr_logFreeQueue(tr_logGetQueue());
        // [BUG-69]: the log queue is process-global; free it under the shared log-state lock
        {
            let _g = crate::shim::gtest::global_state_lock();
            let _ = tr_logGetQueue_vec();
        }
//|     }
    }
}
//|
//|     void SetUp() override
//|     {
impl SessionTest {
    pub(crate) fn SetUp(&mut self) {
//|         SandboxedTest::SetUp();
        self.base.SetUp();
//|
//|         session_ = sessionInit(*settings());
        // [deviation: test_fixtures.009]
        let settings = SessionTest::settings_slot(&mut self.settings_);
        self.session_ = SessionTest::sessionInit(&self.base, settings);
//|     }
    }
}
//|
//|     void TearDown() override
//|     {
impl SessionTest {
    pub(crate) fn TearDown(&mut self) {
//|         closeSession();
        self.closeSession();
//|         settings_.reset();
        self.settings_ = None;
//|
//|         SandboxedTest::TearDown();
        self.base.TearDown();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     std::mutex verified_mutex_;
// [no-equivalent: field; see struct SessionTest below]
//|     std::condition_variable verified_cv_;
// [no-equivalent: field; see struct SessionTest below]
//|     std::vector<tr_torrent*> verified_;
// [no-equivalent: field; see struct SessionTest below]
//| };
#[repr(C)]
pub struct SessionTest {
    pub base: SandboxedTest,
    settings_: Option<Box<tr_variant>>,
    pub(crate) session_: *mut tr_session,
    // RW-29: upstream's verified_mutex_, verified_cv_ and verified_ in one shared notifier (DEV test_fixtures.017).
    verified_: VerifyNotifier,
}
impl Fixture for SessionTest {
    fn __new() -> Self {
        SessionTest {
            base: SandboxedTest::__new(),
            settings_: None,
            session_: std::ptr::null_mut(),
            verified_: Default::default(),
        }
    }
    fn SetUpTestSuite() { SandboxedTest::SetUpTestSuite() }
    fn SetUp(&mut self) { SessionTest::SetUp(self) }
    fn TearDown(&mut self) { SessionTest::TearDown(self) }
}
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// RW-29: the verify-done notifier of SessionTest (upstream verified_mutex_, verified_cv_, verified_ in one shared
// pair). A torrent is kept as its address: only compared, never dereferenced, so the state holds no raw pointer and
// is Send + Sync. Both fixture waits (createTorrentAndWaitForVerifyDone, blockingTorrentVerify) and the
// verify-done callback go through the helpers below; tests/rw29_regress.rs tests them.
pub(crate) type VerifyNotifier = std::sync::Arc<(std::sync::Mutex<Vec<usize>>, std::sync::Condvar)>;

/// `std::unique_lock(verified_mutex_)`: taken before the verify starts and held until the wait parks, as upstream.
/// A poisoned lock (a panic in another holder) is read through, so it never turns into a second panic here.
pub(crate) fn verify_lock(notifier: &VerifyNotifier) -> std::sync::MutexGuard<'_, Vec<usize>> {
    notifier.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The verify-done callback body: `lock_guard{ verified_mutex_ }; verified_.emplace_back(tor); verified_cv_.notify_one();`
pub(crate) fn verify_notify(notifier: &VerifyNotifier, tor: *mut tr_torrent) {
    let mut verified = verify_lock(notifier);
    verified.push(tor as usize);
    notifier.1.notify_one();
}

/// Upstream's `stop_waiting`: `std::size(verified_) > n_previously_verified && verified_.back() == tor`.
pub(crate) fn verify_stop_waiting(verified: &[usize], tor: *mut tr_torrent, n_previously_verified: usize) -> bool {
    verified.len() > n_previously_verified && verified.last() == Some(&(tor as usize))
}

/// `verified_cv_.wait_for(verified_lock, timeout, stop_waiting)`: waits (spurious wakeups re-check) until the
/// predicate holds or the timeout passes; returns the predicate, as std::condition_variable::wait_for does.
pub(crate) fn verify_wait(
    notifier: &VerifyNotifier,
    verified_lock: std::sync::MutexGuard<'_, Vec<usize>>,
    tor: *mut tr_torrent,
    n_previously_verified: usize,
    timeout: std::time::Duration,
) -> bool {
    let (verified, _) = notifier
        .1
        .wait_timeout_while(verified_lock, timeout, |v| !verify_stop_waiting(v, tor, n_previously_verified))
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    verify_stop_waiting(&verified, tor, n_previously_verified)
}

// Safe accessors for the raw pointers the C-shaped fixtures hand out (UNS-13c, B31): one place each for the unsafe,
// so the tests that use them carry none. The session owns the torrent and outlives the test body.
pub(crate) fn torr<'a>(tor: *const tr_torrent) -> &'a tr_torrent {
    // SAFETY: tor is a live torrent the test created; the session that owns it outlives the test body.
    unsafe { &*tor }
}
pub(crate) fn session_ref<'a>(session: *mut tr_session) -> &'a tr_session {
    // SAFETY: the session is the one the fixture opened in SetUp; it outlives the test body.
    unsafe { &*session }
}
pub(crate) fn torr_mut<'a>(tor: *mut tr_torrent) -> &'a mut tr_torrent {
    // SAFETY: as torr; the test body is the only user of the torrent at that point.
    unsafe { &mut *tor }
}
pub(crate) fn tor_stat<'a>(tor: *mut tr_torrent) -> &'a tr_stat {
    // SAFETY: tr_torrentStat returns a pointer to the torrent's own live stat block.
    unsafe { &*tr_torrentStat(torr_mut(tor)) }
}
pub(crate) fn tor_file_name<'a>(tor: *const tr_torrent, file: tr_file_index_t) -> &'a std::ffi::CStr {
    // SAFETY: tr_torrentFile returns a view whose name is a NUL-terminated string owned by the live torrent.
    unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(torr(tor), file).name) }
}
/// The bytes of a NUL-terminated C string handed out by the C-shaped test APIs.
pub(crate) fn c_sv<'a>(p: *const c_char) -> &'a [u8] {
    // SAFETY: callers pass a NUL-terminated string that outlives the borrow (test-only helper).
    unsafe { cstr_to_sv(p) }
}
impl SessionTest {
    /// RW-29: the fixture's verify notifier (for tests/rw29_regress.rs).
    pub(crate) fn verified_notifier(&self) -> VerifyNotifier {
        self.verified_.clone()
    }
    pub(crate) fn session(&self) -> &tr_session {
        // SAFETY: session_ is set by SetUp and stays live until TearDown.
        unsafe { &*self.session_ }
    }
    pub(crate) fn session_mut(&mut self) -> &mut tr_session {
        // SAFETY: as session; the fixture is borrowed mutably, so this is the only reference from the test thread.
        unsafe { &mut *self.session_ }
    }
}

/// Borrow a C string from a raw `char*` produced by the C-shaped test APIs; null is `None` (for `EXPECT_STREQ`).
pub(crate) fn cs_opt<'a>(p: *const c_char) -> Option<&'a std::ffi::CStr> {
    // SAFETY: callers pass null or a NUL-terminated string that outlives the borrow (test-only helper).
    if p.is_null() { None } else { Some(unsafe { std::ffi::CStr::from_ptr(p) }) }
}

/// `cs_opt` with null read as "".
pub(crate) fn cs<'a>(p: *const c_char) -> &'a std::ffi::CStr {
    cs_opt(p).unwrap_or(c"")
}

/// A connected socket pair for tests that hand one end to the peer manager: our end, and the other end as a
/// non-blocking `OwnedFd`. The fd leaves the `OwnedFd` only through `.into_raw_fd()` on the line that gives it to
/// `tr_peer_socket::new__2` (which then owns and closes it).
pub(crate) fn peer_socket_pair() -> (std::os::unix::net::UnixStream, std::os::fd::OwnedFd) {
    let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
    theirs.set_nonblocking(true).unwrap();
    (ours, theirs.into())
}
