//@ upstream: tests/libtransmission/platform-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstdlib>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::*;
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/platform.h>
use crate::platform::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use super::utils_test::EnvGuard;
use std::os::unix::ffi::OsStrExt;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using PlatformTest = ::libtransmission::test::SessionTest;
pub type PlatformTest = SessionTest;
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #define setenv(key, value, unused) SetEnvironmentVariableA(key, value)
//| #define unsetenv(key) SetEnvironmentVariableA(key, nullptr)
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| TEST_F(PlatformTest, defaultDownloadDirXdg)
//| {
TEST_F!(PlatformTest, defaultDownloadDirXdg, |this| {
//|     setenv("HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|     setenv("XDG_CONFIG_HOME", LIBTRANSMISSION_TEST_ASSETS_DIR, 1);
    let _g2 = EnvGuard::set("XDG_CONFIG_HOME", std::ffi::OsStr::from_bytes(LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes()));
//|
//|     auto const expected = fmt::format("{:s}/UserDirsDownloads"sv, sandboxDir());
    // [deviation: platform_test.001]
    let expected = bformat!("{}/UserDirsDownloads", shim::B(&this.base.sandboxDir()));
//|     auto const actual = tr_getDefaultDownloadDir();
    let actual = tr_getDefaultDownloadDir();
//|     EXPECT_EQ(expected, actual);
    EXPECT_EQ!(expected, actual);
//|
//|     unsetenv("XDG_CONFIG_HOME");
//|     unsetenv("HOME");
//| }
});
//|
//| #if !defined(_WIN32) && !defined(__HAIKU__)
// [no-equivalent: preprocessor directive]
//| TEST_F(PlatformTest, defaultDownloadDir)
//| {
TEST_F!(PlatformTest, defaultDownloadDir, |this| {
//|     setenv("HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|
//|     auto const expected = fmt::format("{:s}/Downloads"sv, sandboxDir());
    // [deviation: platform_test.002]
    let expected = bformat!("{}/Downloads", shim::B(&this.base.sandboxDir()));
//|     auto const actual = tr_getDefaultDownloadDir();
    let actual = tr_getDefaultDownloadDir();
//|     EXPECT_EQ(expected, actual);
    EXPECT_EQ!(expected, actual);
//|
//|     unsetenv("HOME");
//| }
});
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| TEST_F(PlatformTest, defaultConfigDirEnv)
//| {
TEST_F!(PlatformTest, defaultConfigDirEnv, |this| {
//|     setenv("TRANSMISSION_HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("TRANSMISSION_HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|
//|     auto const expected = sandboxDir();
    let expected = this.base.sandboxDir();
//|     auto const actual = tr_getDefaultConfigDir("appname");
    let actual = tr_getDefaultConfigDir(sv!("appname"));
//|     EXPECT_EQ(expected, actual);
    EXPECT_EQ!(expected, actual);
//|
//|     unsetenv("TRANSMISSION_HOME");
//| }
});
//|
//| #if !defined(__APPLE__) && !defined(_WIN32) && !defined(__HAIKU__)
// [no-equivalent: preprocessor directive]
//|
//| TEST_F(PlatformTest, defaultConfigDirXdgConfig)
//| {
TEST_F!(PlatformTest, defaultConfigDirXdgConfig, |this| {
//|     setenv("XDG_CONFIG_HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("XDG_CONFIG_HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|
//|     auto const expected = fmt::format("{:s}/appname", sandboxDir());
    // [deviation: platform_test.003]
    let expected = bformat!("{}/appname", shim::B(&this.base.sandboxDir()));
//|     auto const actual = tr_getDefaultConfigDir("appname");
    let actual = tr_getDefaultConfigDir(sv!("appname"));
//|     EXPECT_EQ(expected, actual);
    EXPECT_EQ!(expected, actual);
//|
//|     unsetenv("XDG_CONFIG_HOME");
//| }
});
//|
//| TEST_F(PlatformTest, defaultConfigDirXdgConfigHome)
//| {
TEST_F!(PlatformTest, defaultConfigDirXdgConfigHome, |this| {
//|     unsetenv("TRANSMISSION_HOME");
    let _g1 = EnvGuard::unset("TRANSMISSION_HOME");
//|     unsetenv("XDG_CONFIG_HOME");
    let _g2 = EnvGuard::unset("XDG_CONFIG_HOME");
//|     auto const home = tr_pathbuf{ sandboxDir(), "/home/user" };
    let home = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/home/user")]);
//|     setenv("HOME", home, 1);
    let _g3 = EnvGuard::set("HOME", std::ffi::OsStr::from_bytes(home.sv()));
//|
//|     auto const expected = fmt::format("{:s}/.config/appname", home.sv());
    // [deviation: platform_test.004]
    let expected = bformat!("{}/.config/appname", shim::B(home.sv()));
//|     auto const actual = tr_getDefaultConfigDir("appname");
    let actual = tr_getDefaultConfigDir(sv!("appname"));
//|     EXPECT_EQ(expected, actual);
    EXPECT_EQ!(expected, actual);
//|
//|     unsetenv("HOME");
//| }
});
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| TEST_F(PlatformTest, webClientDirEnvClutch)
//| {
TEST_F!(PlatformTest, webClientDirEnvClutch, |this| {
//|     setenv("CLUTCH_HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("CLUTCH_HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|
//|     EXPECT_EQ(sandboxDir(), tr_getWebClientDir(session_));
    EXPECT_EQ!(this.base.sandboxDir(), tr_getWebClientDir(this.session_));
//|
//|     unsetenv("CLUTCH_HOME");
//| }
});
//|
//| TEST_F(PlatformTest, webClientDirEnvTr)
//| {
TEST_F!(PlatformTest, webClientDirEnvTr, |this| {
//|     setenv("TRANSMISSION_WEB_HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("TRANSMISSION_WEB_HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|
//|     EXPECT_EQ(sandboxDir(), tr_getWebClientDir(session_));
    EXPECT_EQ!(this.base.sandboxDir(), tr_getWebClientDir(this.session_));
//|
//|     unsetenv("TRANSMISSION_WEB_HOME");
//| }
});
//|
//| #if !defined(BUILD_MAC_CLIENT) && !defined(_WIN32)
// [no-equivalent: preprocessor directive]
//| TEST_F(PlatformTest, webClientDirXdgDataHome)
//| {
TEST_F!(PlatformTest, webClientDirXdgDataHome, |this| {
//|     setenv("XDG_DATA_HOME", sandboxDir().c_str(), 1);
    let _g1 = EnvGuard::set("XDG_DATA_HOME", std::ffi::OsStr::from_bytes(&this.base.sandboxDir()));
//|
//|     auto const expected = tr_pathbuf{ sandboxDir(), "/transmission/public_html"sv };
    let expected = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/transmission/public_html")]);
//|     auto const index_html = tr_pathbuf{ expected, "/index.html"sv };
    let index_html = tr_pathbuf::from_parts(&[&expected, sv!("/index.html")]);
//|     EXPECT_TRUE(tr_sys_dir_create(expected, TR_SYS_DIR_CREATE_PARENTS, 0777));
    EXPECT_TRUE!(tr_sys_dir_create__2(&expected, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, None));
//|     EXPECT_TRUE(tr_file_save(index_html, "<html></html>"sv));
    EXPECT_TRUE!(tr_file_save(index_html.sv(), sv!("<html></html>"), None));
//|
//|     EXPECT_EQ(expected, tr_getWebClientDir(session_));
    EXPECT_EQ!(expected.sv(), tr_getWebClientDir(this.session_).as_slice());
//|
//|     unsetenv("XDG_DATA_HOME");
//| }
});
//| #endif
// [no-equivalent: preprocessor directive]
