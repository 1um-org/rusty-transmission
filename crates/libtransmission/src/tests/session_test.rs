use crate::*;
//@ upstream: tests/libtransmission/session-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdlib>
use libc;
use std::ffi::{c_char};
//| #include <cstring>
// [no-equivalent: already imported]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <initializer_list>
// [no-equivalent: #include of C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/file.h>
use crate::file::*;
use crate::error::tr_error;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/session-id.h>
use crate::session_id::*;
//| #include <libtransmission/session.h>
use crate::session::*;
use crate::config_dir_lock::tr_config_dir_lock__Status;
//| #include <libtransmission/utils.h>
use crate::utils::*;
use crate::tr_strbuf::tr_pathbuf;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//| #include <libtransmission/version.h>
use crate::version::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
use crate::shim::strings::{B, c_str, cstr_to_sv};
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| TEST_F(SessionTest, propertiesApi)
//| {
TEST_F!(SessionTest, propertiesApi, |this| {
//|     // Note, this test is just for confirming that the getters/setters
//|     // in both the tr_session class and in the C API bindings all work,
//|     // e.g. you can get back the same value you set in.
//|     //
//|     // Confirming that each of these settings _does_ something in the session
//|     // is a much broader scope and left to other tests :)
//|
//|     auto* const session = session_;
    let session: *mut tr_session = this.session_;
//|
//|     // download dir
//|
//|     for (auto const& value : { "foo"sv, "bar"sv, ""sv })
//|     {
    for value in [sv!("foo"), sv!("bar"), sv!("")] {
//|         session->setDownloadDir(value);
        // SAFETY: session is the live session created in SetUp().
        unsafe { (*session).setDownloadDir(value) };
//|         EXPECT_EQ(value, session->downloadDir());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).downloadDir() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_sessionGetDownloadDir(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetDownloadDir(&*session)) };
        EXPECT_EQ!(value, got);
//|
//|         tr_sessionSetDownloadDir(session, std::string(value).c_str());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetDownloadDir(&mut *session, Some(&value[..])) };
//|         EXPECT_EQ(value, session->downloadDir());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).downloadDir() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_sessionGetDownloadDir(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetDownloadDir(&*session)) };
        EXPECT_EQ!(value, got);
//|     }
    }
//|
//|     tr_sessionSetDownloadDir(session, nullptr);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetDownloadDir(&mut *session, None) };
//|     EXPECT_EQ(""sv, session->downloadDir());
    // SAFETY: session is the live session created in SetUp().
    let got = unsafe { (*session).downloadDir() };
    EXPECT_EQ!(sv!(""), got);
//|     EXPECT_EQ(""sv, tr_sessionGetDownloadDir(session));
    // SAFETY: the session returns a NUL-terminated string that it owns.
    let got = unsafe { shim::cstr_to_sv(tr_sessionGetDownloadDir(&*session)) };
    EXPECT_EQ!(sv!(""), got);
//|
//|     // incomplete dir
//|
//|     for (auto const& value : { "foo"sv, "bar"sv, ""sv })
//|     {
    for value in [sv!("foo"), sv!("bar"), sv!("")] {
//|         session->setIncompleteDir(value);
        // SAFETY: session is the live session created in SetUp().
        unsafe { (*session).setIncompleteDir(value) };
//|         EXPECT_EQ(value, session->incompleteDir());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).incompleteDir() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_sessionGetIncompleteDir(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetIncompleteDir(&*session)) };
        EXPECT_EQ!(value, got);
//|
//|         tr_sessionSetIncompleteDir(session, std::string(value).c_str());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetIncompleteDir(&mut *session, Some(&value[..])) };
//|         EXPECT_EQ(value, session->incompleteDir());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).incompleteDir() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_sessionGetIncompleteDir(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetIncompleteDir(&*session)) };
        EXPECT_EQ!(value, got);
//|     }
    }
//|
//|     tr_sessionSetIncompleteDir(session, nullptr);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetIncompleteDir(&mut *session, None) };
//|     EXPECT_EQ(""sv, session->incompleteDir());
    // SAFETY: session is the live session created in SetUp().
    let got = unsafe { (*session).incompleteDir() };
    EXPECT_EQ!(sv!(""), got);
//|     EXPECT_EQ(""sv, tr_sessionGetIncompleteDir(session));
    // SAFETY: the session returns a NUL-terminated string that it owns.
    let got = unsafe { shim::cstr_to_sv(tr_sessionGetIncompleteDir(&*session)) };
    EXPECT_EQ!(sv!(""), got);
//|
//|     // script
//|
//|     for (auto const& type : { TR_SCRIPT_ON_TORRENT_ADDED, TR_SCRIPT_ON_TORRENT_DONE })
//|     {
    for r#type in [TR_SCRIPT_ON_TORRENT_ADDED, TR_SCRIPT_ON_TORRENT_DONE] {
//|         for (auto const& value : { "foo"sv, "bar"sv, ""sv })
//|         {
        for value in [sv!("foo"), sv!("bar"), sv!("")] {
//|             session->setScript(type, value);
            // SAFETY: session is the live session created in SetUp().
            unsafe { (*session).setScript(r#type, value) };
//|             EXPECT_EQ(value, session->script(type));
            // SAFETY: session is the live session created in SetUp().
            let got = unsafe { (*session).script(r#type) };
            EXPECT_EQ!(value, got);
//|             EXPECT_EQ(value, tr_sessionGetScript(session, type));
            // SAFETY: the session returns a NUL-terminated string that it owns.
            let got = unsafe { shim::cstr_to_sv(tr_sessionGetScript(&*session, r#type)) };
            EXPECT_EQ!(value, got);
//|
//|             tr_sessionSetScript(session, type, std::string(value).c_str());
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            unsafe { tr_sessionSetScript(&mut *session, r#type, Some(&value[..])) };
//|             EXPECT_EQ(value, session->script(type));
            // SAFETY: session is the live session created in SetUp().
            let got = unsafe { (*session).script(r#type) };
            EXPECT_EQ!(value, got);
//|             EXPECT_EQ(value, tr_sessionGetScript(session, type));
            // SAFETY: the session returns a NUL-terminated string that it owns.
            let got = unsafe { shim::cstr_to_sv(tr_sessionGetScript(&*session, r#type)) };
            EXPECT_EQ!(value, got);
//|         }
        }
//|
//|         tr_sessionSetScript(session, type, nullptr);
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetScript(&mut *session, r#type, None) };
//|         EXPECT_EQ(""sv, session->script(type));
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).script(r#type) };
        EXPECT_EQ!(sv!(""), got);
//|         EXPECT_EQ(""sv, tr_sessionGetScript(session, type));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetScript(&*session, r#type)) };
        EXPECT_EQ!(sv!(""), got);
//|
//|         for (auto const value : { true, false })
//|         {
        for value in [true, false] {
//|             session->useScript(type, value);
            // SAFETY: session is the live session created in SetUp().
            unsafe { (*session).useScript(r#type, value) };
//|             EXPECT_EQ(value, session->useScript(type));
            // SAFETY: session is the live session created in SetUp().
            let got = unsafe { (*session).useScript__2(r#type) };
            EXPECT_EQ!(value, got);
//|             EXPECT_EQ(value, tr_sessionIsScriptEnabled(session, type));
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            EXPECT_EQ!(value, unsafe { tr_sessionIsScriptEnabled(&*session, r#type) });
//|
//|             tr_sessionSetScriptEnabled(session, type, value);
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            unsafe { tr_sessionSetScriptEnabled(&mut *session, r#type, value) };
//|             EXPECT_EQ(value, session->useScript(type));
            // SAFETY: session is the live session created in SetUp().
            let got = unsafe { (*session).useScript__2(r#type) };
            EXPECT_EQ!(value, got);
//|             EXPECT_EQ(value, tr_sessionIsScriptEnabled(session, type));
            // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
            EXPECT_EQ!(value, unsafe { tr_sessionIsScriptEnabled(&*session, r#type) });
//|         }
        }
//|     }
    }
//|
//|     // incomplete dir enabled
//|
//|     for (auto const value : { true, false })
//|     {
    for value in [true, false] {
//|         session->useIncompleteDir(value);
        // SAFETY: session is the live session created in SetUp().
        unsafe { (*session).useIncompleteDir__2(value) };
//|         EXPECT_EQ(value, session->useIncompleteDir());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).useIncompleteDir() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_sessionIsIncompleteDirEnabled(session));
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_EQ!(value, tr_sessionIsIncompleteDirEnabled(unsafe { &*session }));
//|
//|         tr_sessionSetIncompleteDirEnabled(session, value);
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetIncompleteDirEnabled(session, value) };
//|         EXPECT_EQ(value, session->useIncompleteDir());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).useIncompleteDir() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_sessionIsIncompleteDirEnabled(session));
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_EQ!(value, tr_sessionIsIncompleteDirEnabled(unsafe { &*session }));
//|     }
    }
//|
//|     // blocklist url
//|
//|     for (auto const& value : { "foo"sv, "bar"sv, ""sv })
//|     {
    for value in [sv!("foo"), sv!("bar"), sv!("")] {
//|         session->setBlocklistUrl(value);
        // SAFETY: session is the live session created in SetUp().
        unsafe { (*session).setBlocklistUrl(value) };
//|         EXPECT_EQ(value, session->blocklistUrl());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).blocklistUrl() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_blocklistGetURL(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_blocklistGetURL(&*session)) };
        EXPECT_EQ!(value, got);
//|
//|         tr_blocklistSetURL(session, std::string(value).c_str());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_blocklistSetURL(&mut *session, Some(&value[..])) };
//|         EXPECT_EQ(value, session->blocklistUrl());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).blocklistUrl() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_blocklistGetURL(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_blocklistGetURL(&*session)) };
        EXPECT_EQ!(value, got);
//|     }
    }
//|
//|     tr_blocklistSetURL(session, nullptr);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_blocklistSetURL(&mut *session, None) };
//|     EXPECT_EQ(""sv, session->blocklistUrl());
    // SAFETY: session is the live session created in SetUp().
    let got = unsafe { (*session).blocklistUrl() };
    EXPECT_EQ!(sv!(""), got);
//|     EXPECT_EQ(""sv, tr_blocklistGetURL(session));
    // SAFETY: the session returns a NUL-terminated string that it owns.
    let got = unsafe { shim::cstr_to_sv(tr_blocklistGetURL(&*session)) };
    EXPECT_EQ!(sv!(""), got);
//|
//|     // rpc username
//|
//|     for (auto const& value : { "foo"sv, "bar"sv, ""sv })
//|     {
    for value in [sv!("foo"), sv!("bar"), sv!("")] {
//|         tr_sessionSetRPCUsername(session, std::string{ value }.c_str());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetRPCUsername(&mut *session, Some(&value[..])) };
//|         EXPECT_EQ(value, tr_sessionGetRPCUsername(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetRPCUsername(&*session)) };
        EXPECT_EQ!(value, got);
//|     }
    }
//|
//|     tr_sessionSetRPCUsername(session, nullptr);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCUsername(&mut *session, None) };
//|     EXPECT_EQ(""sv, tr_sessionGetRPCUsername(session));
    // SAFETY: the session returns a NUL-terminated string that it owns.
    let got = unsafe { shim::cstr_to_sv(tr_sessionGetRPCUsername(&*session)) };
    EXPECT_EQ!(sv!(""), got);
//|
//|     // rpc password (unsalted)
//|
//|     {
    {
//|         auto const value = "foo"sv;
        let value = sv!("foo");
//|         tr_sessionSetRPCPassword(session, std::string{ value }.c_str());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetRPCPassword(&mut *session, Some(&value[..])) };
//|         EXPECT_NE(value, tr_sessionGetRPCPassword(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetRPCPassword(&*session)) };
        EXPECT_NE!(value, got);
//|         EXPECT_EQ('{', tr_sessionGetRPCPassword(session)[0]);
        // SAFETY: the session returns a NUL-terminated string, and index 0 is in bounds of it.
        let first = unsafe { *tr_sessionGetRPCPassword(&*session).add(0) } as u8;
        EXPECT_EQ!(b'{', first);
//|     }
    }
//|
//|     // rpc password (salted)
//|
//|     {
    {
//|         auto const plaintext = "foo"sv;
        let plaintext = sv!("foo");
//|         auto const salted = tr_ssha1(plaintext);
        let salted = tr_ssha1(plaintext);
//|         tr_sessionSetRPCPassword(session, salted.c_str());
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetRPCPassword(&mut *session, Some(&salted[..])) };
//|         EXPECT_EQ(salted, tr_sessionGetRPCPassword(session));
        // SAFETY: the session returns a NUL-terminated string that it owns.
        let got = unsafe { shim::cstr_to_sv(tr_sessionGetRPCPassword(&*session)) };
        EXPECT_EQ!(salted, got);
//|     }
    }
//|
//|     // blocklist enabled
//|
//|     for (auto const value : { true, false })
//|     {
    for value in [true, false] {
//|         session->set_blocklist_enabled(value);
        // SAFETY: session is the live session created in SetUp().
        unsafe {
            (*session).set_blocklist_enabled_quiet(value);
            (*session).blocklists_.emit_changed();
        };
//|         EXPECT_EQ(value, session->blocklist_enabled());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).blocklist_enabled() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_blocklistIsEnabled(session));
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_EQ!(value, unsafe { tr_blocklistIsEnabled(&*session) });
//|
//|         tr_sessionSetIncompleteDirEnabled(session, value);
        // [deviation: session_test.014] upstream calls tr_sessionSetIncompleteDirEnabled here (copy-paste slip); the loop must exercise tr_blocklistSetEnabled.
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_blocklistSetEnabled(session, value) };
//|         EXPECT_EQ(value, session->blocklist_enabled());
        // SAFETY: session is the live session created in SetUp().
        let got = unsafe { (*session).blocklist_enabled() };
        EXPECT_EQ!(value, got);
//|         EXPECT_EQ(value, tr_blocklistIsEnabled(session));
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_EQ!(value, unsafe { tr_blocklistIsEnabled(&*session) });
//|     }
    }
//| }
});
//|
//| TEST_F(SessionTest, peerId)
//| {
TEST_F!(SessionTest, peerId, |_this| {
//|     auto const peer_id_prefix = std::string{ PEERID_PREFIX };
    let peer_id_prefix: Vec<u8> = PEERID_PREFIX.to_vec();
//|
//|     for (int i = 0; i < 100000; ++i)
//|     {
    let mut i: i32 = 0;
    while i < 100000 {
//|         // get a new peer-id
//|         auto const buf = tr_peerIdInit();
        let buf = tr_peerIdInit();
//|
//|         // confirm that it begins with peer_id_prefix
//|         auto const peer_id = std::string_view{ reinterpret_cast<char const*>(buf.data()), std::size(buf) };
        let peer_id: &[u8] = &buf[..];
//|         EXPECT_EQ(peer_id_prefix, peer_id.substr(0, peer_id_prefix.size()));
        EXPECT_EQ!(peer_id_prefix, &peer_id[0..peer_id_prefix.len()]);
//|
//|         // confirm that its total is evenly divisible by 36
//|         int val = 0;
        let mut val: i32 = 0;
//|         auto const suffix = peer_id.substr(peer_id_prefix.size());
        let suffix: &[u8] = &peer_id[peer_id_prefix.len()..];
//|         for (char const ch : suffix)
//|         {
        for ch in suffix.iter().copied() {
//|             auto const tmp = std::array<char, 2>{ ch, '\0' };
            let tmp: [u8; 2] = [ch, b'\0'];
//|             val += strtoul(tmp.data(), nullptr, 36);
            // SAFETY: tmp is a NUL-terminated two-byte array and a null end pointer is allowed.
            let parsed = unsafe { libc::strtoul(tmp.as_ptr() as *const c_char, std::ptr::null_mut(), 36) };
            val = (val as u64).wrapping_add(parsed) as i32;
//|         }
        }
//|
//|         EXPECT_EQ(0, val % 36);
        EXPECT_EQ!(0, val % 36);
//|     }
        i += 1;
    }
//| }
});
//|
//| namespace current_time_mock
//| {
// [gap: anonymous namespace nested in a named namespace; its items are pub(crate) so the parent module can call get/set (RULEBOOK covers only the reverse case)]
pub mod current_time_mock {
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| auto value = time_t{};
static value: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
//|
//| time_t get()
//| {
pub(crate) fn get() -> i64 {
//|     return value;
    return value.load(std::sync::atomic::Ordering::Relaxed);
//| }
}
//|
//| void set(time_t now)
//| {
pub(crate) fn set(now: i64) {
//|     value = now;
    value.store(now, std::sync::atomic::Ordering::Relaxed);
//| }
}
//|
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//| } // namespace current_time_mock
}
//|
//| TEST_F(SessionTest, sessionId)
//| {
TEST_F!(SessionTest, sessionId, |_this| {
//| #ifdef __sun
// [no-equivalent-block: out-of-scope platform]
//|     // FIXME: File locking doesn't work as expected
//|     GTEST_SKIP();
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     EXPECT_FALSE(tr_session_id::is_local(""));
    EXPECT_FALSE!(tr_session_id::is_local(sv!("")));
//|     EXPECT_FALSE(tr_session_id::is_local("test"));
    EXPECT_FALSE!(tr_session_id::is_local(sv!("test")));
//|
//|     current_time_mock::set(0U);
    current_time_mock::set(0);
//|     auto session_id = std::make_unique<tr_session_id>(current_time_mock::get);
    let mut session_id: Option<Box<tr_session_id>> = Some(Box::new(tr_session_id::new(Some(current_time_mock::get))));
//|
//|     EXPECT_NE(""sv, session_id->sv());
    EXPECT_NE!(sv!(""), session_id.as_ref().unwrap().sv());
//|     EXPECT_EQ(session_id->sv(), session_id->c_str()) << session_id->sv() << ", " << session_id->c_str();
    // SAFETY: c_str() points at the NUL-terminated session id that session_id owns.
    let cs = unsafe { shim::cstr_to_sv(session_id.as_ref().unwrap().c_str()) };
    EXPECT_EQ!(session_id.as_ref().unwrap().sv(), cs; shim::B(&session_id.as_ref().unwrap().sv()), ", ", shim::B(cs));
//|     EXPECT_EQ(48U, strlen(session_id->c_str()));
    // SAFETY: c_str() points at the NUL-terminated session id that session_id owns.
    let len = unsafe { libc::strlen(session_id.as_ref().unwrap().c_str()) };
    EXPECT_EQ!(48, len);
//|     auto session_id_str_1 = std::string{ session_id->sv() };
    let session_id_str_1: Vec<u8> = session_id.as_ref().unwrap().sv().to_vec();
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_1));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_1));
//|
//|     current_time_mock::set(current_time_mock::get() + (3600U - 1U));
    current_time_mock::set(current_time_mock::get() + (3600u32.wrapping_sub(1) as i64));
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_1));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_1));
//|     auto session_id_str_2 = std::string{ session_id->sv() };
    let mut session_id_str_2: Vec<u8> = session_id.as_ref().unwrap().sv().to_vec();
//|     EXPECT_EQ(session_id_str_1, session_id_str_2);
    EXPECT_EQ!(session_id_str_1, session_id_str_2);
//|
//|     current_time_mock::set(3600U);
    current_time_mock::set(3600);
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_1));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_1));
//|     session_id_str_2 = std::string{ session_id->sv() };
    session_id_str_2 = session_id.as_ref().unwrap().sv().to_vec();
//|     EXPECT_NE(session_id_str_1, session_id_str_2);
    EXPECT_NE!(session_id_str_1, session_id_str_2);
//|     EXPECT_EQ(session_id_str_2, session_id->c_str());
    // SAFETY: c_str() points at the NUL-terminated session id that session_id owns.
    let cs = unsafe { shim::cstr_to_sv(session_id.as_ref().unwrap().c_str()) };
    EXPECT_EQ!(session_id_str_2, cs);
//|     EXPECT_EQ(48U, strlen(session_id->c_str()));
    // SAFETY: c_str() points at the NUL-terminated session id that session_id owns.
    let len = unsafe { libc::strlen(session_id.as_ref().unwrap().c_str()) };
    EXPECT_EQ!(48, len);
//|
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_2));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_2));
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_1));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_1));
//|     current_time_mock::set(7200U);
    current_time_mock::set(7200);
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_2));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_2));
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_1));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_1));
//|
//|     auto const session_id_str_3 = std::string{ session_id->sv() };
    let session_id_str_3: Vec<u8> = session_id.as_ref().unwrap().sv().to_vec();
//|     EXPECT_EQ(48U, std::size(session_id_str_3));
    EXPECT_EQ!(48, session_id_str_3.len());
//|     EXPECT_NE(session_id_str_2, session_id_str_3);
    EXPECT_NE!(session_id_str_2, session_id_str_3);
//|     EXPECT_NE(session_id_str_1, session_id_str_3);
    EXPECT_NE!(session_id_str_1, session_id_str_3);
//|
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_3));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_3));
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_2));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_2));
//|     EXPECT_FALSE(tr_session_id::is_local(session_id_str_1));
    EXPECT_FALSE!(tr_session_id::is_local(&session_id_str_1));
//|
//|     current_time_mock::set(36000U);
    current_time_mock::set(36000);
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_3));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_3));
//|     EXPECT_TRUE(tr_session_id::is_local(session_id_str_2));
    EXPECT_TRUE!(tr_session_id::is_local(&session_id_str_2));
//|     EXPECT_FALSE(tr_session_id::is_local(session_id_str_1));
    EXPECT_FALSE!(tr_session_id::is_local(&session_id_str_1));
//|
//|     session_id.reset();
    session_id = None;
//|     EXPECT_FALSE(tr_session_id::is_local(session_id_str_3));
    EXPECT_FALSE!(tr_session_id::is_local(&session_id_str_3));
//|     EXPECT_FALSE(tr_session_id::is_local(session_id_str_2));
    EXPECT_FALSE!(tr_session_id::is_local(&session_id_str_2));
//|     EXPECT_FALSE(tr_session_id::is_local(session_id_str_1));
    EXPECT_FALSE!(tr_session_id::is_local(&session_id_str_1));
//| }
});
// [no-equivalent: Rust-only regression test for SESSION-B8, deviation session_id.008]
TEST_F!(SessionTest, sessionIdValueSurvivesExpiry, |_this| {
    current_time_mock::set(0);
    let session_id = tr_session_id::new(Some(current_time_mock::get));
    let snapshot: Vec<u8> = session_id.sv().to_vec();
    // hold the first result across an expiry and a second sv() call
    let held = session_id.sv();
    current_time_mock::set(3600);
    let second = session_id.sv();
    EXPECT_NE!(snapshot, second.to_vec());
    EXPECT_EQ!(snapshot, held[..].to_vec());
});
//|
//| TEST_F(SessionTest, getDefaultSettingsIncludesSubmodules)
//| {
TEST_F!(SessionTest, getDefaultSettingsIncludesSubmodules, |_this| {
//|     auto settings = tr_sessionGetDefaultSettings();
    let mut settings = tr_sessionGetDefaultSettings();
//|     auto* settings_map = settings.get_if<tr_variant::Map>();
    let settings_map = settings.get_if::<tr_variant__Map>();
//|     ASSERT_NE(settings_map, nullptr);
    ASSERT_TRUE!(settings_map.is_some());
//|
//|     // Choose a setting from each of [tr_session, tr_session_alt_speeds, tr_rpc_server] to test all of them.
//|     // These are all `false` by default
//|     for (auto const& key : { TR_KEY_peer_port_random_on_start, TR_KEY_alt_speed_time_enabled, TR_KEY_rpc_enabled })
//|     {
    for key in [TR_KEY_peer_port_random_on_start, TR_KEY_alt_speed_time_enabled, TR_KEY_rpc_enabled].iter().copied() {
//|         auto flag = settings_map->value_if<bool>(key);
    let flag = settings_map.as_ref().unwrap().value_if::<bool>(key);
//|         ASSERT_TRUE(flag);
    ASSERT_TRUE!(flag.is_some());
//|         EXPECT_FALSE(*flag);
    EXPECT_FALSE!(flag.unwrap());
//|     }
    }
//| }
});
//|
//| TEST_F(SessionTest, honorsSettings)
//| {
TEST_F!(SessionTest, honorsSettings, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
//|     // Baseline: confirm that these settings are disabled by default
//|     EXPECT_FALSE(session_->isPortRandom());
    // SAFETY: session_ is the live session created in SetUp().
    let port_random = unsafe { (*this.session_).isPortRandom() };
    EXPECT_FALSE!(port_random);
//|     EXPECT_FALSE(tr_sessionUsesAltSpeedTime(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_sessionUsesAltSpeedTime(&*this.session_) });
//|     EXPECT_FALSE(tr_sessionIsRPCEnabled(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_sessionIsRPCEnabled(&*this.session_) });
//|
//|     // Choose a setting from each of [tr_session, tr_session_alt_speeds, tr_rpc_server] to test all of them.
//|     // These are all `false` by default
//|     auto settings = tr_sessionGetDefaultSettings();
    let mut settings = tr_sessionGetDefaultSettings();
//|     auto* settings_map = settings.get_if<tr_variant::Map>();
    let mut settings_map = settings.get_if::<tr_variant__Map>();
//|     ASSERT_NE(settings_map, nullptr);
    ASSERT_TRUE!(settings_map.is_some());
//|     for (auto const& key : { TR_KEY_peer_port_random_on_start, TR_KEY_alt_speed_time_enabled, TR_KEY_rpc_enabled })
//|     {
    for key in [TR_KEY_peer_port_random_on_start, TR_KEY_alt_speed_time_enabled, TR_KEY_rpc_enabled].iter().copied() {
//|         settings_map->insert_or_assign(key, true);
    settings_map.as_mut().unwrap().insert_or_assign(key, true);
//|     }
    }
//|     auto* session = tr_sessionInit(sandboxDir(), false, settings);
    let session = tr_sessionInit(&this.base.sandboxDir(), false, &settings);
//|
//|     // confirm that these settings were enabled
//|     EXPECT_TRUE(session->isPortRandom());
    // SAFETY: session is the live session returned by tr_sessionInit() above.
    let port_random = unsafe { (*session).isPortRandom() };
    EXPECT_TRUE!(port_random);
//|     EXPECT_TRUE(tr_sessionUsesAltSpeedTime(session));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_TRUE!(unsafe { tr_sessionUsesAltSpeedTime(&*session) });
//|     EXPECT_TRUE(tr_sessionIsRPCEnabled(session));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_TRUE!(unsafe { tr_sessionIsRPCEnabled(&*session) });
//|
//|     tr_sessionClose(session);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 15) };
//| }
});
//|
//| TEST_F(SessionTest, savesSettings)
//| {
TEST_F!(SessionTest, savesSettings, |this| {
//|     // Baseline: confirm that these settings are disabled by default
//|     EXPECT_FALSE(session_->isPortRandom());
    // SAFETY: session_ is the live session created in SetUp().
    let port_random = unsafe { (*this.session_).isPortRandom() };
    EXPECT_FALSE!(port_random);
//|     EXPECT_FALSE(tr_sessionUsesAltSpeedTime(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_sessionUsesAltSpeedTime(&*this.session_) });
//|     EXPECT_FALSE(tr_sessionIsRPCEnabled(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_sessionIsRPCEnabled(&*this.session_) });
//|
//|     tr_sessionSetPeerPortRandomOnStart(session_, true);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetPeerPortRandomOnStart(&mut *this.session_, true) };
//|     tr_sessionUseAltSpeedTime(session_, true);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionUseAltSpeedTime(this.session_, true) };
//|     tr_sessionSetRPCEnabled(session_, true);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetRPCEnabled(this.session_, true) };
//|
//|     // Choose a setting from each of [tr_session, tr_session_alt_speeds, tr_rpc_server] to test all of them.
//|     auto settings = tr_sessionGetSettings(session_);
    // SAFETY: session_ is the live session created in SetUp().
    let mut settings = tr_sessionGetSettings(&*unsafe { &*this.session_ });
//|     auto* settings_map = settings.get_if<tr_variant::Map>();
    let settings_map = settings.get_if::<tr_variant__Map>();
//|     ASSERT_NE(settings_map, nullptr);
    ASSERT_TRUE!(settings_map.is_some());
//|     for (auto const& key : { TR_KEY_peer_port_random_on_start, TR_KEY_alt_speed_time_enabled, TR_KEY_rpc_enabled })
//|     {
    for key in [TR_KEY_peer_port_random_on_start, TR_KEY_alt_speed_time_enabled, TR_KEY_rpc_enabled].iter().copied() {
//|         auto flag = settings_map->value_if<bool>(key);
    let flag = settings_map.as_ref().unwrap().value_if::<bool>(key);
//|         ASSERT_TRUE(flag);
    ASSERT_TRUE!(flag.is_some());
//|         EXPECT_TRUE(*flag);
    EXPECT_TRUE!(flag.unwrap());
//|     }
    }
//| }
});
//|
//| TEST_F(SessionTest, loadTorrentsThenMagnets)
//| {
TEST_F!(SessionTest, loadTorrentsThenMagnets, |this| {
//|     static auto constexpr TorrentFile = LIBTRANSMISSION_TEST_ASSETS_DIR "/archlinux-2025.05.01-x86_64.iso.torrent";
    let TorrentFile = format!("{}/archlinux-2025.05.01-x86_64.iso.torrent", LIBTRANSMISSION_TEST_ASSETS_DIR);
//|     static auto constexpr MagnetFile = LIBTRANSMISSION_TEST_ASSETS_DIR "/archlinux-2025.05.01-x86_64.iso.magnet";
    let MagnetFile = format!("{}/archlinux-2025.05.01-x86_64.iso.magnet", LIBTRANSMISSION_TEST_ASSETS_DIR);
//|
//|     if (auto error = tr_error{};
//|         !tr_sys_path_copy(
//|             TorrentFile,
//|             tr_pathbuf{ session_->torrentDir(), "/2e34989b1c60df821b2d046c884d8f4d1858b97a.torrent"sv },
//|             &error) ||
//|         !tr_sys_path_copy(
//|             MagnetFile,
//|             tr_pathbuf{ session_->torrentDir(), "/2e34989b1c60df821b2d046c884d8f4d1858b97a.magnet"sv },
//|             &error))
//|     {
    { let mut error = tr_error::new();
    // SAFETY: session_ is the live session created in SetUp(); torrentDir() returns a reference into it.
    if !tr_sys_path_copy(c_str(TorrentFile.as_bytes()).as_ptr(), tr_pathbuf::new__2((unsafe { (*this.session_).torrentDir() }, &sv!("/2e34989b1c60df821b2d046c884d8f4d1858b97a.torrent"))).c_str() as *const std::ffi::c_char, Some(&mut error))
        // SAFETY: same session_ as above; torrentDir() returns a reference into it.
        || !tr_sys_path_copy(c_str(MagnetFile.as_bytes()).as_ptr(), tr_pathbuf::new__2((unsafe { (*this.session_).torrentDir() }, &sv!("/2e34989b1c60df821b2d046c884d8f4d1858b97a.magnet"))).c_str() as *const std::ffi::c_char, Some(&mut error)) {
//|         GTEST_SKIP() << fmt::format("Failed to setup torrents dir: {} ({})", error.message(), error.code());
    // [deviation: session_test.050]
    GTEST_SKIP!(; B(&bformat!("Failed to setup torrents dir: {} ({})", B(error.message()), error.code())));
//|     }
    } }
//|
//|     auto* const ctor = tr_ctorNew(session_);
    let mut ctor = tr_ctorNew(this.session());
//|     ctor->set_paused(TR_FORCE, false);
    // SAFETY: ctor was just returned by tr_ctorNew() above and is freed below.
    unsafe { (*ctor).set_paused(TR_FORCE, false) };
//|     EXPECT_EQ(tr_sessionLoadTorrents(session_, ctor), 1U);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(unsafe { tr_sessionLoadTorrents(this.session_, &mut *ctor) }, 1);
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//|
//|     auto* const tor = session_->torrents().get(1U);
    // SAFETY: session_ is the live session created in SetUp().
    let tor = unsafe { (*this.session_).torrents() }.get(1);
//|     ASSERT_NE(tor, nullptr);
    ASSERT_NE!(tor, std::ptr::null_mut());
//|
//|     EXPECT_TRUE(tor->has_metainfo());
    // SAFETY: tor is non-null (checked by the ASSERT_NE above) and the session owns it.
    let has_metainfo = unsafe { (*tor).has_metainfo() };
    EXPECT_TRUE!(has_metainfo);
//| }
});
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| [[nodiscard]] bool configDirIsContended(std::string_view const config_dir, tr_variant const& settings)
//| {
fn configDirIsContended(config_dir: &[u8], settings: &tr_variant) -> bool {
let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
//|     auto* const session = tr_sessionInit(config_dir, false, settings);
let session = tr_sessionInit(config_dir, false, settings);
//|     auto const is_contended = tr_sessionConfigDirIsContended(session);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
let is_contended = unsafe { tr_sessionConfigDirIsContended(session) };
//|     tr_sessionClose(session, 1);
// SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
unsafe { tr_sessionClose(session, 1) };
//|     return is_contended;
return is_contended;
//| }
}
//|
//| // Every regular file under `dir`, path to contents,
//| // for asserting that a directory was left as it was found.
//| // Every file under `dir` and what is in it, so a later snapshot says what changed.
//| void snapshotDir(std::string const& dir, std::map<std::string, std::string>& out)
//| {
fn snapshotDir(dir: &Vec<u8>, out: &mut std::collections::BTreeMap<Vec<u8>, Vec<u8>>) {
//|     libtransmission::test::depthFirstWalk(
//|         dir.c_str(),
//|         [&out](char const* const path)
//|         {
depthFirstWalk(c_str(dir).as_ptr(), &mut |path: *const std::ffi::c_char| {
//|             if (auto const info = tr_sys_path_get_info(path); !info || !info->isFile())
//|             {
{
    // SAFETY: path is the NUL-terminated entry name that depthFirstWalk passes to this callback.
    let info = tr_sys_path_get_info(unsafe { cstr_to_sv(path) }, 0, None);
    if !info.is_some() || !info.as_ref().unwrap().isFile() {
//|                 return;
return;
//|             }
} }
//|
//|             auto contents = std::vector<char>{};
let mut contents = Vec::<u8>::new();
//|             tr_file_read(path, contents);
// SAFETY: path is the NUL-terminated entry name that depthFirstWalk passes to this callback.
ASSERT_TRUE!(tr_file_read(unsafe { cstr_to_sv(path) }, &mut contents, None));
//|             out.try_emplace(path, std::data(contents), std::size(contents));
// SAFETY: path is the NUL-terminated entry name that depthFirstWalk passes to this callback.
let key = unsafe { cstr_to_sv(path) }.to_vec();
let value = contents.clone();
match out.entry(key) { std::collections::btree_map::Entry::Vacant(e) => { e.insert(value); true } std::collections::btree_map::Entry::Occupied(_) => false };
//|         });
});
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // The second session still starts. It takes the lock to find out the dir is not its own.
//| // `session_` already holds this dir.
//| TEST_F(SessionTest, doesNotOwnAConfigDirAnotherSessionHolds)
//| {
TEST_F!(SessionTest, doesNotOwnAConfigDirAnotherSessionHolds, |this| {
//|     EXPECT_TRUE(configDirIsContended(sandboxDir(), quietSettings()));
    EXPECT_TRUE!(configDirIsContended(&this.base.sandboxDir(), &this.quietSettings()));
//| }
});
//|
//| // A session that found the config dir contended must not write there at all.
//| // Its settings, stats, resume data and queue would all clobber the owner's copies.
//| // `session_` already holds this dir.
//| TEST_F(SessionTest, doesNotWriteToAConfigDirAnotherSessionHolds)
//| {
TEST_F!(SessionTest, doesNotWriteToAConfigDirAnotherSessionHolds, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
//|     auto before = std::map<std::string, std::string>{};
    let mut before = std::collections::BTreeMap::<Vec<u8>, Vec<u8>>::new();
//|     snapshotDir(sandboxDir(), before);
    snapshotDir(&this.base.sandboxDir(), &mut before);
//|
//|     auto const settings = quietSettings();
    let settings = this.quietSettings();
//|     auto* const session = tr_sessionInit(sandboxDir(), false, settings);
    let session = tr_sessionInit(&this.base.sandboxDir(), false, &settings);
//|     ASSERT_TRUE(tr_sessionConfigDirIsContended(session));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    ASSERT_TRUE!(unsafe { tr_sessionConfigDirIsContended(session) });
//|     tr_sessionSaveSettings(session, sandboxDir().c_str(), settings);
    // SAFETY: session is the live session created above and is closed below.
    unsafe { tr_sessionSaveSettings(&*session, this.base.sandboxDir().as_ref(), &settings) };
//|     tr_sessionClose(session, 1);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 1) };
//|
//|     auto after = std::map<std::string, std::string>{};
    let mut after = std::collections::BTreeMap::<Vec<u8>, Vec<u8>>::new();
//|     snapshotDir(sandboxDir(), after);
    snapshotDir(&this.base.sandboxDir(), &mut after);
//|
//|     for (auto const& [path, contents] : after)
//|     {
    for (path, contents) in after.iter() {
//|         if (auto const it = before.find(path); it == std::end(before))
//|         {
    { let it = before.get_key_value(path); if it.is_none() {
//|             ADD_FAILURE() << "created " << path;
    ADD_FAILURE!(; "created ", B(path));
//|         }
    }
//|         else if (it->second != contents)
//|         {
    else if it.unwrap().1 != contents {
//|             ADD_FAILURE() << "modified " << path;
    ADD_FAILURE!(; "modified ", B(path));
//|         }
    } }
//|     }
    }
//|
//|     for (auto const& [path, contents] : before)
//|     {
    for (path, contents) in before.iter() {
//|         if (after.count(path) == 0U)
//|         {
    if after.contains_key(path) as usize == 0 {
//|             ADD_FAILURE() << "removed " << path;
    ADD_FAILURE!(; "removed ", B(path));
//|         }
    }
//|     }
    }
//| }
});
//|
//| TEST_F(SessionTest, releasesTheConfigDirWhenItCloses)
//| {
TEST_F!(SessionTest, releasesTheConfigDirWhenItCloses, |this| {
//|     closeSession();
    this.closeSession();
//|
//|     EXPECT_FALSE(configDirIsContended(sandboxDir(), quietSettings()));
    EXPECT_FALSE!(configDirIsContended(&this.base.sandboxDir(), &this.quietSettings()));
//| }
});
//|
//| TEST_F(SessionTest, claimsAConfigDirItHadToCreate)
//| {
TEST_F!(SessionTest, claimsAConfigDirItHadToCreate, |this| {
//|     EXPECT_FALSE(configDirIsContended(sandboxDir() + "/brand-new", quietSettings()));
    EXPECT_FALSE!(configDirIsContended(&[this.base.sandboxDir(), b"/brand-new".to_vec()].concat(), &this.quietSettings()));
//| }
});
//|
//| TEST_F(SessionTest, startsOnAConfigDirItCannotLock)
//| {
TEST_F!(SessionTest, startsOnAConfigDirItCannotLock, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
//|     // A lock that is a directory can never be opened as a file.
//|     // Every real "could not be locked at all" behaves the same way.
//|     auto const dir = sandboxDir() + "/unlockable";
    let dir: Vec<u8> = [this.base.sandboxDir(), b"/unlockable".to_vec()].concat();
//|     ASSERT_TRUE(tr_sys_dir_create(dir, TR_SYS_DIR_CREATE_PARENTS, 0700));
    ASSERT_TRUE!(tr_sys_dir_create__2(&dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None));
//|     ASSERT_TRUE(tr_sys_dir_create(dir + "/lock", TR_SYS_DIR_CREATE_PARENTS, 0700));
    ASSERT_TRUE!(tr_sys_dir_create__2(&[dir.clone(), b"/lock".to_vec()].concat(), TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None));
//|
//|     auto* const session = tr_sessionInit(dir, false, quietSettings());
    let session = tr_sessionInit(&dir, false, &this.quietSettings());
//|     EXPECT_EQ(tr_config_dir_lock::Status::Unavailable, session->configDirLockStatus());
    // SAFETY: session is the live session created above and is closed below.
    let status = unsafe { (*session).configDirLockStatus() };
    EXPECT_EQ!(tr_config_dir_lock__Status::Unavailable, status);
//|     EXPECT_FALSE(tr_sessionConfigDirIsContended(session));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_sessionConfigDirIsContended(session) });
//|     tr_sessionClose(session, 1);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 1) };
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

use crate::bandwidth::*;
use crate::values::*;

// [p6-fix: UB-session-552] Phase 6 regression test (not translated from upstream): bandwidth group limits are
// saved as doubles and used to be read back as 0 after a restart (read with the int64 accessor only).
TEST_F!(SessionTest, p6BandwidthGroupLimitsSurviveRestart, |this| {
    let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
    let dir: Vec<u8> = [this.base.sandboxDir(), b"/p6-bandwidth-groups".to_vec()].concat();
    let settings = this.quietSettings();
    let session = tr_sessionInit(&dir, false, &settings);
    let mut limits = tr_bandwidth_limits::new();
    limits.down_limit = Speed::new__3(77, SpeedUnits::KByps);
    limits.down_limited = true;
    limits.up_limit = Speed::new__3(33, SpeedUnits::KByps);
    limits.up_limited = true;
    // SAFETY: session is the live session created above; no other reference to it is held during this call.
    unsafe { (*session).getBandwidthGroup(b"p6group").set_limits(&limits); }
    // SAFETY: session is the live session created above.
    unsafe { tr_sessionSaveSettings(&*session, dir.as_ref(), &settings) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 1) };
    let session = tr_sessionInit(&dir, false, &settings);
    // SAFETY: session is the live session created above and is closed below.
    let (down, up) = unsafe { (*session).bandwidthGroups().iter().find(|(name, _)| name.sv() == b"p6group").map(|(_, g)| { let l = g.as_deref().unwrap().get_limits(); (l.down_limit.count(SpeedUnits::KByps), l.up_limit.count(SpeedUnits::KByps)) }).unwrap_or((-1.0, -1.0)) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionClose(session, 1) };
    EXPECT_EQ!(77.0, down);
    EXPECT_EQ!(33.0, up);
});

// [p6-fix: BUG-19 tail] not translated from upstream: out-of-range values reaching the two session setters (RPC
// session_set, C API) are rejected and the old value kept; they used to abort in debug and wrap to usize::MAX in release.
TEST_F!(SessionTest, bug19TailRejectsNonPositiveNarrowing, |this| {
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetQueueStalledMinutes(&mut *this.session_, 7) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetAntiBruteForceThreshold(&mut *this.session_, 9) };
    for bad in [0, -1, i32::MIN] {
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetQueueStalledMinutes(&mut *this.session_, bad) };
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        unsafe { tr_sessionSetAntiBruteForceThreshold(&mut *this.session_, bad) };
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_EQ!(7usize, unsafe { tr_sessionGetQueueStalledMinutes(&*this.session_) });
        // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
        EXPECT_EQ!(9, unsafe { tr_sessionGetAntiBruteForceThreshold(&*this.session_) });
    }
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetQueueStalledMinutes(&mut *this.session_, i32::MAX) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetAntiBruteForceThreshold(&mut *this.session_, i32::MAX) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(i32::MAX as usize, unsafe { tr_sessionGetQueueStalledMinutes(&*this.session_) });
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(i32::MAX, unsafe { tr_sessionGetAntiBruteForceThreshold(&*this.session_) });
});
// [deviation: session_test.051] Rust-only regression test for BUG-17 (alphabet modulo bias)
#[test]
fn session_id_alphabet_is_unbiased() {
    const POOL: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const IDS: usize = 52_000;
    let mut counts = [0u64; 256];
    for _ in 0..IDS {
        let id = tr_session_id::make_session_id();
        for &c in &id[..48] {
            counts[c as usize] += 1;
        }
    }
    let total = (IDS * 48) as u64;
    assert_eq!(counts.iter().sum::<u64>(), total);
    let mean = total as f64 / POOL.len() as f64;
    for &c in POOL {
        let n = counts[c as usize] as f64;
        assert!((n - mean).abs() < 0.1 * mean, "char {} count {n} mean {mean}", c as char);
    }
}

// RW-17 golden tests (not translated from upstream): pin the C-API behaviour that the reference form of the session
// API must keep: the four session-thread toggles, tr_sessionInit completion, the nullable inputs (null == "") and the
// null-tolerant getters.
mod rw17 {
    use super::*;
    use crate::transmission::{TR_UP, TR_SCRIPT_ON_TORRENT_DONE};

    // the only lines that change with the call shape of the nullable inputs / Option getter
    fn arg(s: &'static std::ffi::CStr) -> Option<&'static [u8]> { Some(s.to_bytes()) }
    fn arg_none() -> Option<&'static [u8]> { None }
    fn raw_speed_none() -> f64 { tr_sessionGetRawSpeed_KBps(None, TR_UP) }

    fn wait(mut f: impl FnMut() -> bool) -> bool { waitFor__2(&mut f, 5000) }

    TEST_F!(SessionTest, rw17_togglesApplyOnSessionThread, |this| {
        let s = this.session_;
        // SAFETY: s is the fixture's live session for the whole test; the setters hop to the session thread, the
        // getters read it as the upstream tests do.
        unsafe {
            let dht = || tr_sessionIsDHTEnabled(&*s);
            let utp = || tr_sessionIsUTPEnabled(&*s);
            let lpd = || tr_sessionIsLPDEnabled(&*s);
            for _ in 0..2 {
                let (d, u, l) = (!dht(), !utp(), !lpd());
                // queued twice: the second closure compares on the session thread, sees the new value, is a no-op
                tr_sessionSetDHTEnabled(s, d);
                tr_sessionSetDHTEnabled(s, d);
                tr_sessionSetUTPEnabled(s, u);
                tr_sessionSetUTPEnabled(s, u);
                tr_sessionSetLPDEnabled(s, l);
                tr_sessionSetLPDEnabled(s, l);
                EXPECT_TRUE!(wait(|| dht() == d && utp() == u && lpd() == l));
                EXPECT_EQ!(d, dht());
                EXPECT_EQ!(u, utp());
                EXPECT_EQ!(l, lpd());
            }
            let port0 = tr_sessionGetPeerPort(s);
            let port1 = if port0 == 51777 { 51778 } else { 51777 };
            tr_sessionSetPeerPort(s, port1);
            tr_sessionSetPeerPort(s, port1);
            EXPECT_TRUE!(wait(|| tr_sessionGetPeerPort(s) == port1));
            tr_sessionSetPeerPort(s, port0);
            EXPECT_TRUE!(wait(|| tr_sessionGetPeerPort(s) == port0));
            // the settings snapshot sees the applied values
            let mut settings = tr_sessionGetSettings(&*s);
            let map = settings.get_if::<tr_variant__Map>().unwrap();
            EXPECT_EQ!(Some(port0 as i64), map.value_if::<i64>(TR_KEY_peer_port));
            EXPECT_EQ!(Some(dht()), map.value_if::<bool>(TR_KEY_dht_enabled));
            EXPECT_EQ!(Some(utp()), map.value_if::<bool>(TR_KEY_utp_enabled));
            EXPECT_EQ!(Some(lpd()), map.value_if::<bool>(TR_KEY_lpd_enabled));
        }
    });

    TEST_F!(SessionTest, rw17_initReturnsAfterSettingsApplied, |this| {
        let _g = crate::shim::gtest::global_state_lock(); // [BUG-78] tr_sessionInit writes the process-global log level/queue
        let dir: Vec<u8> = [this.base.sandboxDir(), b"/rw17-init".to_vec()].concat();
        let dl: Vec<u8> = [dir.clone(), b"/dl".to_vec()].concat();
        let mut settings = this.quietSettings();
        {
            let map = settings.get_if::<tr_variant__Map>().unwrap();
            map.insert_or_assign(TR_KEY_download_dir, &dl[..]);
            map.insert_or_assign(TR_KEY_dht_enabled, false);
            map.insert_or_assign(TR_KEY_utp_enabled, true);
        }
        let session = tr_sessionInit(&dir, false, &settings);
        // no wait: tr_sessionInit returns only after initImpl ran setSettings on the session thread
        // SAFETY: session is the live session created above; it is closed (and not used again) at the end.
        unsafe {
            EXPECT_EQ!(&dl[..], cs(tr_sessionGetDownloadDir(&*session)).to_bytes());
            EXPECT_EQ!(&dir[..], cs(tr_sessionGetConfigDir(session)).to_bytes());
            EXPECT_FALSE!(tr_sessionIsDHTEnabled(&*session));
            EXPECT_TRUE!(tr_sessionIsUTPEnabled(&*session));
            tr_sessionClose(session, 1);
        }
        // the caller's settings are not consumed or changed by init
        EXPECT_EQ!(Some(&dl[..]), settings.get_if::<tr_variant__Map>().unwrap().value_if::<&[u8]>(TR_KEY_download_dir));
    });

    TEST_F!(SessionTest, rw17_nullableInputsAreEmpty, |this| {
        let s = this.session_;
        // SAFETY: s is the fixture's live session for the whole test; the calls run on the test thread, as upstream.
        unsafe {
            macro_rules! check {
                ($set:expr, $get:expr) => {{
                    $set(arg(c"rw17-abc"));
                    EXPECT_EQ!(&b"rw17-abc"[..], cs($get).to_bytes());
                    $set(arg_none());
                    EXPECT_EQ!(&b""[..], cs($get).to_bytes());
                    $set(arg(c"rw17-abc"));
                    $set(arg(c""));
                    EXPECT_EQ!(&b""[..], cs($get).to_bytes());
                }};
            }
            check!(|a| tr_sessionSetDownloadDir(&mut *s, a), tr_sessionGetDownloadDir(&*s));
            check!(|a| tr_sessionSetIncompleteDir(&mut *s, a), tr_sessionGetIncompleteDir(&*s));
            check!(|a| tr_sessionSetScript(&mut *s, TR_SCRIPT_ON_TORRENT_DONE, a), tr_sessionGetScript(&*s, TR_SCRIPT_ON_TORRENT_DONE));
            check!(|a| tr_sessionSetRPCWhitelist(&mut *s, a), tr_sessionGetRPCWhitelist(&*s));
            check!(|a| tr_sessionSetRPCUsername(&mut *s, a), tr_sessionGetRPCUsername(&*s));
            check!(|a| tr_blocklistSetURL(&mut *s, a), tr_blocklistGetURL(&*s));
            // a null password is stored like "" (salted, so compared through tr_ssha1_matches)
            let pw = |s: *mut tr_session| cs(tr_sessionGetRPCPassword(&*s)).to_bytes().to_vec();
            tr_sessionSetRPCPassword(&mut *s, arg(c"rw17-pw"));
            EXPECT_TRUE!(tr_ssha1_matches(&pw(s), b"rw17-pw"));
            tr_sessionSetRPCPassword(&mut *s, arg_none());
            EXPECT_TRUE!(tr_ssha1_matches(&pw(s), b""));
            tr_sessionSetRPCPassword(&mut *s, arg(c"rw17-pw"));
            tr_sessionSetRPCPassword(&mut *s, arg(c""));
            EXPECT_TRUE!(tr_ssha1_matches(&pw(s), b""));
            // blocklist content: null == ""
            let n_empty = tr_blocklistSetContent(s, arg(c""));
            EXPECT_EQ!(n_empty, tr_blocklistSetContent(s, arg_none()));
        }
    });

    TEST_F!(SessionTest, rw17_nullTolerantGetters, |_this| {
        EXPECT_EQ!(0.0, raw_speed_none());
        // SAFETY: a null session is accepted by this getter (as upstream)
        EXPECT_EQ!(0u16, unsafe { tr_sessionGetPeerPort(std::ptr::null()) });
    });
}
