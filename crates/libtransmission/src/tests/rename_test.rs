use crate::*;
//@ upstream: tests/libtransmission/rename-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
use libc;
use std::ffi::{c_char, c_void};
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint32_t, uint64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
use crate::shim::strings::*;
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/resume.h>
use crate::resume::*;
//| #include <libtransmission/torrent.h> // tr_isTorrent()
use crate::torrent::*;
use crate::torrent_ctor::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| struct tr_ctor;
// [no-equivalent: forward declaration]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class RenameTest : public SessionTest
//| {
//|     static auto constexpr MaxWaitMsec = 3000;
impl RenameTest {
    pub const MaxWaitMsec: i32 = 3000;
}
//|
//| protected:
// [no-equivalent: access specifier]
//|     void torrentRemoveAndWait(tr_torrent* tor, size_t expected_torrent_count)
//|     {
impl RenameTest {
    pub(crate) fn torrentRemoveAndWait(&mut self, tor: *mut tr_torrent, expected_torrent_count: usize) {
//|         tr_torrentRemove(tor, false, nullptr, nullptr);
        tr_torrentRemove(tor, false, None, std::ptr::null_mut());
//|         auto const test = [this, expected_torrent_count]()
//|         {
        let mut test = || -> bool {
//|             return std::size(session_->torrents()) == expected_torrent_count;
        // SAFETY: self.base.session_ is the session the fixture opened in SetUp; it stays open until TearDown.
            return unsafe { (*self.base.session_).torrents() }.size() == expected_torrent_count;
//|         };
        };
//|         EXPECT_TRUE(waitFor(test, MaxWaitMsec));
        EXPECT_TRUE!(waitFor__2(&mut test, Self::MaxWaitMsec));
//|     }
    }
}
//|
//|     static void createSingleFileTorrentContents(std::string_view top)
//|     {
impl RenameTest {
    pub(crate) fn createSingleFileTorrentContents(top: &[u8]) {
//|         auto const path = tr_pathbuf{ top, "/hello-world.txt" };
        let path = tr_pathbuf::new__2((top, sv!("/hello-world.txt")));
//|         createFileWithContents(path, "hello, world!\n");
        SandboxedTest::createFileWithContents__3(path.sv(), c"hello, world!\n".as_ptr() as *const c_void);
//|     }
    }
}
//|
//|     static void createMultifileTorrentContents(std::string_view top)
//|     {
impl RenameTest {
    pub(crate) fn createMultifileTorrentContents(top: &[u8]) {
//|         auto path = tr_pathbuf{ top, "/Felidae/Felinae/Acinonyx/Cheetah/Chester"sv };
        let mut path = tr_pathbuf::new__2((top, sv!("/Felidae/Felinae/Acinonyx/Cheetah/Chester")));
//|         createFileWithContents(path, "It ain't easy bein' cheesy.\n");
        SandboxedTest::createFileWithContents__3(path.sv(), c"It ain't easy bein' cheesy.\n".as_ptr() as *const c_void);
//|
//|         path.assign(top, "/Felidae/Pantherinae/Panthera/Tiger/Tony"sv);
        path.assign((top, sv!("/Felidae/Pantherinae/Panthera/Tiger/Tony")));
//|         createFileWithContents(path, "They’re Grrrrreat!\n");
        SandboxedTest::createFileWithContents__3(path.sv(), c"They’re Grrrrreat!\n".as_ptr() as *const c_void);
//|
//|         path.assign(top, "/Felidae/Felinae/Felis/catus/Kyphi"sv);
        path.assign((top, sv!("/Felidae/Felinae/Felis/catus/Kyphi")));
//|         createFileWithContents(path, "Inquisitive\n");
        SandboxedTest::createFileWithContents__3(path.sv(), c"Inquisitive\n".as_ptr() as *const c_void);
//|
//|         path.assign(top, "/Felidae/Felinae/Felis/catus/Saffron"sv);
        path.assign((top, sv!("/Felidae/Felinae/Felis/catus/Saffron")));
//|         createFileWithContents(path, "Tough\n");
        SandboxedTest::createFileWithContents__3(path.sv(), c"Tough\n".as_ptr() as *const c_void);
//|
//|         sync();
        SandboxedTest::sync();
//|     }
    }
}
//|
//|     tr_torrent* createTorrentFromBase64Metainfo(tr_ctor* ctor, char const* benc_base64)
//|     {
impl RenameTest {
    pub(crate) fn createTorrentFromBase64Metainfo(&mut self, ctor: *mut tr_ctor, benc_base64: *const c_char) -> *mut tr_torrent {
//|         // create the torrent ctor
//|         auto const benc = tr_base64_decode(benc_base64);
        // SAFETY: benc_base64 is a NUL-terminated literal that the caller passes in and that outlives this call.
        let benc = tr_base64_decode(unsafe { cstr_to_sv(benc_base64) });
//|         EXPECT_LT(0U, std::size(benc));
        EXPECT_LT!(0, benc.len());
//|         auto error = tr_error{};
        let mut error = tr_error::new();
//|         EXPECT_TRUE(tr_ctorSetMetainfo(ctor, std::data(benc), std::size(benc), &error));
        // SAFETY: ctor is the live ctor the caller passes in; it is freed only after this helper returns.
        let ctor_mut = unsafe { &mut *ctor };
        EXPECT_TRUE!(tr_ctorSetMetainfo(ctor_mut, benc.as_ptr() as *const c_char, benc.len(), Some(&mut error)));
//|         EXPECT_FALSE(error) << error;
        EXPECT_FALSE!(error.operator_bool(); error);
//|         tr_ctorSetPaused(ctor, TR_FORCE, true);
        // SAFETY: same ctor as above; it is still live.
        tr_ctorSetPaused(unsafe { &mut *ctor }, TR_FORCE, true);
//|
//|         // create the torrent
//|         auto* const tor = createTorrentAndWaitForVerifyDone(ctor);
        // SAFETY: same ctor as above; it is still live.
        let tor: *mut tr_torrent = self.base.createTorrentAndWaitForVerifyDone(unsafe { &mut *ctor });
//|         EXPECT_NE(nullptr, tor);
        EXPECT_NE!(std::ptr::null_mut(), tor);
//|         return tor;
        return tor;
//|     }
    }
}
//|
//|     static bool testFileExistsAndConsistsOfThisString(tr_torrent const* tor, tr_file_index_t file_index, std::string_view str)
//|     {
impl RenameTest {
    pub(crate) fn testFileExistsAndConsistsOfThisString(tor: *const tr_torrent, file_index: tr_file_index_t, str: &[u8]) -> bool {
//|         if (auto const found = tor->find_file(file_index); found)
//|         {
        // SAFETY: tor is the live torrent the caller passes in.
        { let found = unsafe { (*tor).find_file(file_index) }; if found.is_some() {
//|             EXPECT_TRUE(tr_sys_path_exists(found->filename()));
            EXPECT_TRUE!(tr_sys_path_exists__2(found.as_ref().unwrap().filename(), None));
//|             auto contents = std::vector<char>{};
            let mut contents: Vec<u8> = Vec::new();
//|             return tr_file_read(found->filename(), contents) &&
//|                 std::string_view{ std::data(contents), std::size(contents) } == str;
            return tr_file_read(found.as_ref().unwrap().filename().sv(), &mut contents, None) && &contents[..] == str;
//|         }
        } }
//|
//|         return false;
        return false;
//|     }
    }
}
//|
//|     static void expectHaveNone(tr_torrent* tor, uint64_t total_size)
//|     {
impl RenameTest {
    pub(crate) fn expectHaveNone(tor: *mut tr_torrent, total_size: u64) {
//|         auto const* tst = tr_torrentStat(tor);
        // SAFETY: tr_torrentStat returns the stat block of tor, which stays valid while the caller keeps tor alive.
        let tst = unsafe { &*tr_torrentStat(tor) };
//|         EXPECT_EQ(TR_STATUS_STOPPED, tst->activity);
        EXPECT_EQ!(TR_STATUS_STOPPED, tst.activity);
//|         EXPECT_EQ(TR_STAT_OK, tst->error);
        EXPECT_EQ!(TR_STAT_OK, tst.error);
//|         EXPECT_EQ(total_size, tst->sizeWhenDone);
        EXPECT_EQ!(total_size, tst.sizeWhenDone);
//|         EXPECT_EQ(total_size, tst->leftUntilDone);
        EXPECT_EQ!(total_size, tst.leftUntilDone);
//|         EXPECT_EQ(total_size, tor->total_size());
        // SAFETY: tor is the live torrent the caller passes in.
        let total_size_now = unsafe { (*tor).total_size() };
        EXPECT_EQ!(total_size, total_size_now);
//|         EXPECT_EQ(0, tst->haveValid);
        EXPECT_EQ!(0, tst.haveValid);
//|     }
    }
}
//|
//|     static int torrentRenameAndWait(tr_torrent* tor, char const* oldpath, char const* newname)
//|     {
impl RenameTest {
    pub(crate) fn torrentRenameAndWait(tor: *mut tr_torrent, oldpath: *const c_char, newname: *const c_char) -> i32 {
//|         auto const on_rename_done =
//|             [](tr_torrent* /*tor*/, char const* /*oldpath*/, char const* /*newname*/, int error, void* user_data) noexcept
//|         {
        let on_rename_done = |_tor: *mut tr_torrent, _oldpath: *const c_char, _newname: *const c_char, error: i32, user_data: *mut c_void| {
//|             *static_cast<int*>(user_data) = error;
            // [upstream-bug: UB-rename_test-200]
            // SAFETY: user_data is error_p, the pointer to the local error handed to tr_torrentRenamePath below; the write is valid while the test waits (valid once the wait returned true), and on a timed-out wait the test has already failed and a late write is the upstream hazard of UB-rename_test-200.
            unsafe { *(user_data as *mut i32) = error; }
//|         };
        };
//|
//|         int error = -1;
        let mut error: i32 = -1;
//|         tr_torrentRenamePath(tor, oldpath, newname, on_rename_done, &error);
        let error_p: *mut i32 = &mut error;
        tr_torrentRenamePath(tor, oldpath, newname, Some(Box::new(on_rename_done)), error_p as *mut c_void);
//|         auto test = [&error]()
//|         {
        let mut test = || -> bool {
//|             return error != -1;
        // SAFETY: error_p points at the local error, which outlives the wait; the session thread writes it through the same pointer in on_rename_done, and no plain access to error is made until the wait is over.
        return unsafe { *error_p } != -1;
//|         };
        };
//|         EXPECT_TRUE(waitFor(test, MaxWaitMsec));
        EXPECT_TRUE!(waitFor__2(&mut test, Self::MaxWaitMsec));
//|         return error;
        // [upstream-bug: UB-rename_test-200]
        // SAFETY: error_p points at the local error, and the callback has finished writing it once the wait returned true; on a timed-out wait the test has already failed and this read races the late write of the upstream hazard UB-rename_test-200.
        return unsafe { *error_p };
//|     }
    }
}
//| };
#[repr(C)]
pub struct RenameTest {
    pub base: SessionTest,
}
impl Fixture for RenameTest {
    fn __new() -> Self {
        RenameTest { base: SessionTest::__new() }
    }
    fn SetUpTestSuite() { SessionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(RenameTest, singleFilenameTorrent)
//| {
TEST_F!(RenameTest, singleFilenameTorrent, |this| {
//|     static auto constexpr TotalSize = size_t{ 14 };
    const TotalSize: usize = 14;
//|
//|     // this is a single-file torrent whose file is hello-world.txt, holding the string "hello, world!"
//|     auto* ctor = tr_ctorNew(session_);
    let mut ctor = tr_ctorNew(this.base.session_);
//|     auto* tor = createTorrentFromBase64Metainfo(
//|         ctor,
//|         "ZDEwOmNyZWF0ZWQgYnkyNTpUcmFuc21pc3Npb24vMi42MSAoMTM0MDcpMTM6Y3JlYXRpb24gZGF0"
//|         "ZWkxMzU4NTQ5MDk4ZTg6ZW5jb2Rpbmc1OlVURi04NDppbmZvZDY6bGVuZ3RoaTE0ZTQ6bmFtZTE1"
//|         "OmhlbGxvLXdvcmxkLnR4dDEyOnBpZWNlIGxlbmd0aGkzMjc2OGU2OnBpZWNlczIwOukboJcrkFUY"
//|         "f6LvqLXBVvSHqCk6Nzpwcml2YXRlaTBlZWU=");
    let mut tor = this.createTorrentFromBase64Metainfo(ctor, c"ZDEwOmNyZWF0ZWQgYnkyNTpUcmFuc21pc3Npb24vMi42MSAoMTM0MDcpMTM6Y3JlYXRpb24gZGF0ZWkxMzU4NTQ5MDk4ZTg6ZW5jb2Rpbmc1OlVURi04NDppbmZvZDY6bGVuZ3RoaTE0ZTQ6bmFtZTE1OmhlbGxvLXdvcmxkLnR4dDEyOnBpZWNlIGxlbmd0aGkzMjc2OGU2OnBpZWNlczIwOukboJcrkFUYf6LvqLXBVvSHqCk6Nzpwcml2YXRlaTBlZWU=".as_ptr());
//|     EXPECT_TRUE(tr_isTorrent(tor));
    EXPECT_TRUE!(tr_isTorrent(tor));
//|
//|     // sanity check the info
//|     EXPECT_EQ(tr_file_index_t{ 1 }, tor->file_count());
    // SAFETY: tor is the live torrent returned by createTorrentFromBase64Metainfo above.
    let file_count_now = unsafe { (*tor).file_count() };
    EXPECT_EQ!(1, file_count_now);
//|     EXPECT_STREQ("hello-world.txt", tr_torrentFile(tor, 0).name);
    EXPECT_STREQ!(c"hello-world.txt", cs_opt(tr_torrentFile(tor, 0).name));
//|
//|     // sanity check the (empty) stats
//|     blockingTorrentVerify(tor);
    this.base.blockingTorrentVerify(tor);
//|     expectHaveNone(tor, TotalSize);
    RenameTest::expectHaveNone(tor, TotalSize as u64);
//|
//|     createSingleFileTorrentContents(tor->current_dir().sv());
    // SAFETY: tor is live; current_dir() returns the interned directory string by value.
    RenameTest::createSingleFileTorrentContents(unsafe { (*tor).current_dir() }.sv());
//|
//|     // sanity check the stats again, now that we've added the file
//|     blockingTorrentVerify(tor);
    this.base.blockingTorrentVerify(tor);
//|     auto const* st = tr_torrentStat(tor);
    // SAFETY: tr_torrentStat returns the stat block of tor, which stays valid while tor is alive.
    let st = unsafe { &*tr_torrentStat(tor) };
//|     EXPECT_EQ(TR_STATUS_STOPPED, st->activity);
    EXPECT_EQ!(TR_STATUS_STOPPED, st.activity);
//|     EXPECT_EQ(TR_STAT_OK, st->error);
    EXPECT_EQ!(TR_STAT_OK, st.error);
//|     EXPECT_EQ(0, st->leftUntilDone);
    EXPECT_EQ!(0, st.leftUntilDone);
//|     EXPECT_EQ(0, st->haveUnchecked);
    EXPECT_EQ!(0, st.haveUnchecked);
//|     EXPECT_EQ(0, st->desiredAvailable);
    EXPECT_EQ!(0, st.desiredAvailable);
//|     EXPECT_EQ(TotalSize, st->sizeWhenDone);
    EXPECT_EQ!(TotalSize as u64, st.sizeWhenDone);
//|     EXPECT_EQ(TotalSize, st->haveValid);
    EXPECT_EQ!(TotalSize as u64, st.haveValid);
//|
//|     /**
//|     ***  okay! we've finally put together all the scaffolding to test
//|     ***  renaming a single-file torrent
//|     **/
//|
//|     // confirm that bad inputs get caught
//|
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "hello-world.txt", nullptr));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"hello-world.txt".as_ptr(), std::ptr::null()));
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "hello-world.txt", ""));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"hello-world.txt".as_ptr(), c"".as_ptr()));
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "hello-world.txt", "."));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"hello-world.txt".as_ptr(), c".".as_ptr()));
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "hello-world.txt", ".."));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"hello-world.txt".as_ptr(), c"..".as_ptr()));
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "hello-world.txt", "hello-world.txt"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"hello-world.txt".as_ptr(), c"hello-world.txt".as_ptr()));
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "hello-world.txt", "hello/world.txt"));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"hello-world.txt".as_ptr(), c"hello/world.txt".as_ptr()));
//|     EXPECT_STREQ("hello-world.txt", tr_torrentFile(tor, 0).name);
    EXPECT_STREQ!(c"hello-world.txt", cs_opt(tr_torrentFile(tor, 0).name));
//|
//|     /***
//|     ****  Now try a rename that should succeed
//|     ***/
//|
//|     auto tmpstr = tr_pathbuf{ tor->current_dir(), "/hello-world.txt" };
    // SAFETY: tor is live; current_dir() returns the interned directory string by value.
    let mut tmpstr = tr_pathbuf::new__2((unsafe { (*tor).current_dir() }.sv(), sv!("/hello-world.txt")));
//|     EXPECT_TRUE(tr_sys_path_exists(tmpstr));
    EXPECT_TRUE!(tr_sys_path_exists__2(&tmpstr, None));
//|     EXPECT_STREQ("hello-world.txt", tr_torrentName(tor));
    EXPECT_STREQ!(c"hello-world.txt", cs_opt(tr_torrentName(tor)));
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, tr_torrentName(tor), "foobar"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, tr_torrentName(tor), c"foobar".as_ptr()));
//|     EXPECT_FALSE(tr_sys_path_exists(tmpstr)); // confirm the old filename can't be found
    EXPECT_FALSE!(tr_sys_path_exists__2(&tmpstr, None));
//|     EXPECT_STREQ("foobar", tr_torrentName(tor)); // confirm the torrent's name is now 'foobar'
    EXPECT_STREQ!(c"foobar", cs_opt(tr_torrentName(tor)));
//|     EXPECT_STREQ("foobar", tr_torrentFile(tor, 0).name); // confirm the file's name is now 'foobar'
    EXPECT_STREQ!(c"foobar", cs_opt(tr_torrentFile(tor, 0).name));
//|     auto const torrent_filename = tr_torrentFilename(tor);
    let torrent_filename = tr_torrentFilename(tor);
//|     EXPECT_EQ(std::string::npos, torrent_filename.find("foobar")); // confirm torrent file hasn't changed
    EXPECT_EQ!(SV_NPOS, sv_find(&torrent_filename, sv!("foobar")));
//|     tmpstr.assign(tor->current_dir(), "/foobar");
    // SAFETY: tor is live; current_dir() returns the interned directory string by value.
    tmpstr.assign((unsafe { (*tor).current_dir() }.sv(), sv!("/foobar")));
//|     EXPECT_TRUE(tr_sys_path_exists(tmpstr)); // confirm the file's name is now 'foobar' on the disk
    EXPECT_TRUE!(tr_sys_path_exists__2(&tmpstr, None));
//|     EXPECT_TRUE(testFileExistsAndConsistsOfThisString(tor, 0, "hello, world!\n")); // confirm the contents are right
    EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, 0, sv!("hello, world!\n")));
//|
//|     // (while it's renamed: confirm that the .resume file remembers the changes)
//|     auto resume_helper = tr_torrent::ResumeHelper{ *tor };
    // SAFETY: tor is live; the helper only keeps the pointer and is used while the test holds tor.
    let mut resume_helper = tr_torrent__ResumeHelper::new(unsafe { &mut *tor });
//|     tr_resume::save(tor, resume_helper);
    resume::save(tor, &resume_helper);
//|     sync();
    SandboxedTest::sync();
//|     auto const loaded = tr_resume::load(tor, resume_helper, tr_resume::All, *ctor);
    // SAFETY: ctor is live; it is freed only in the cleanup at the end of the test.
    let loaded = resume::load(tor, &mut resume_helper, resume::All, unsafe { &*ctor });
//|     EXPECT_STREQ("foobar", tr_torrentName(tor));
    EXPECT_STREQ!(c"foobar", cs_opt(tr_torrentName(tor)));
//|     EXPECT_NE(decltype(loaded){ 0 }, (loaded & tr_resume::Name));
    EXPECT_NE!(0, loaded & resume::Name);
//|
//|     /***
//|     ****  ...and rename it back again
//|     ***/
//|
//|     tmpstr.assign(tor->current_dir(), "/foobar");
    // SAFETY: tor is live; current_dir() returns the interned directory string by value.
    tmpstr.assign((unsafe { (*tor).current_dir() }.sv(), sv!("/foobar")));
//|     EXPECT_TRUE(tr_sys_path_exists(tmpstr));
    EXPECT_TRUE!(tr_sys_path_exists__2(&tmpstr, None));
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "foobar", "hello-world.txt"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"foobar".as_ptr(), c"hello-world.txt".as_ptr()));
//|     EXPECT_FALSE(tr_sys_path_exists(tmpstr));
    EXPECT_FALSE!(tr_sys_path_exists__2(&tmpstr, None));
//|     EXPECT_STREQ("hello-world.txt", tr_torrentName(tor));
    EXPECT_STREQ!(c"hello-world.txt", cs_opt(tr_torrentName(tor)));
//|     EXPECT_STREQ("hello-world.txt", tr_torrentFile(tor, 0).name);
    EXPECT_STREQ!(c"hello-world.txt", cs_opt(tr_torrentFile(tor, 0).name));
//|     EXPECT_TRUE(testFileExistsAndConsistsOfThisString(tor, 0, "hello, world!\n"));
    EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, 0, sv!("hello, world!\n")));
//|
//|     // cleanup
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//|     torrentRemoveAndWait(tor, 0);
    this.torrentRemoveAndWait(tor, 0);
//| }
});
//|
//| /***
//| ****
//| ****
//| ****
//| ***/
//|
//| TEST_F(RenameTest, multifileTorrent)
//| {
TEST_F!(RenameTest, multifileTorrent, |this| {
//|     auto constexpr TotalSize = size_t{ 67 };
    const TotalSize: usize = 67;
//|     auto constexpr ExpectedFiles = std::array<std::string_view, 4>{
//|         "Felidae/Felinae/Acinonyx/Cheetah/Chester"sv,
//|         "Felidae/Felinae/Felis/catus/Kyphi"sv,
//|         "Felidae/Felinae/Felis/catus/Saffron"sv,
//|         "Felidae/Pantherinae/Panthera/Tiger/Tony"sv,
//|     };
    const ExpectedFiles: [&[u8]; 4] = [
        sv!("Felidae/Felinae/Acinonyx/Cheetah/Chester"),
        sv!("Felidae/Felinae/Felis/catus/Kyphi"),
        sv!("Felidae/Felinae/Felis/catus/Saffron"),
        sv!("Felidae/Pantherinae/Panthera/Tiger/Tony"),
    ];
//|     auto constexpr ExpectedContents = std::array<std::string_view, 4>{
//|         "It ain't easy bein' cheesy.\n"sv,
//|         "Inquisitive\n"sv,
//|         "Tough\n"sv,
//|         "They’re Grrrrreat!\n"sv,
//|     };
    const ExpectedContents: [&[u8]; 4] = [
        sv!("It ain't easy bein' cheesy.\n"),
        sv!("Inquisitive\n"),
        sv!("Tough\n"),
        sv!("They’re Grrrrreat!\n"),
    ];
//|
//|     auto* ctor = tr_ctorNew(session_);
    let mut ctor = tr_ctorNew(this.base.session_);
//|     auto* tor = createTorrentFromBase64Metainfo(
//|         ctor,
//|         "ZDEwOmNyZWF0ZWQgYnkyNTpUcmFuc21pc3Npb24vMi42MSAoMTM0MDcpMTM6Y3JlYXRpb24gZGF0"
//|         "ZWkxMzU4NTU1NDIwZTg6ZW5jb2Rpbmc1OlVURi04NDppbmZvZDU6ZmlsZXNsZDY6bGVuZ3RoaTI4"
//|         "ZTQ6cGF0aGw3OkZlbGluYWU4OkFjaW5vbnl4NzpDaGVldGFoNzpDaGVzdGVyZWVkNjpsZW5ndGhp"
//|         "MTJlNDpwYXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNTpLeXBoaWVlZDY6bGVuZ3RoaTZlNDpw"
//|         "YXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNzpTYWZmcm9uZWVkNjpsZW5ndGhpMjFlNDpwYXRo"
//|         "bDExOlBhbnRoZXJpbmFlODpQYW50aGVyYTU6VGlnZXI0OlRvbnllZWU0Om5hbWU3OkZlbGlkYWUx"
//|         "MjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXMyMDp27buFkmy8ICfNX4nsJmt0Ckm2Ljc6cHJp"
//|         "dmF0ZWkwZWVl");
    let mut tor = this.createTorrentFromBase64Metainfo(ctor, c"ZDEwOmNyZWF0ZWQgYnkyNTpUcmFuc21pc3Npb24vMi42MSAoMTM0MDcpMTM6Y3JlYXRpb24gZGF0ZWkxMzU4NTU1NDIwZTg6ZW5jb2Rpbmc1OlVURi04NDppbmZvZDU6ZmlsZXNsZDY6bGVuZ3RoaTI4ZTQ6cGF0aGw3OkZlbGluYWU4OkFjaW5vbnl4NzpDaGVldGFoNzpDaGVzdGVyZWVkNjpsZW5ndGhpMTJlNDpwYXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNTpLeXBoaWVlZDY6bGVuZ3RoaTZlNDpwYXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNzpTYWZmcm9uZWVkNjpsZW5ndGhpMjFlNDpwYXRobDExOlBhbnRoZXJpbmFlODpQYW50aGVyYTU6VGlnZXI0OlRvbnllZWU0Om5hbWU3OkZlbGlkYWUxMjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXMyMDp27buFkmy8ICfNX4nsJmt0Ckm2Ljc6cHJpdmF0ZWkwZWVl".as_ptr());
//|     EXPECT_TRUE(tr_isTorrent(tor));
    EXPECT_TRUE!(tr_isTorrent(tor));
//|
//|     // sanity check the info
//|     EXPECT_STREQ("Felidae", tr_torrentName(tor));
    EXPECT_STREQ!(c"Felidae", cs_opt(tr_torrentName(tor)));
//|     EXPECT_EQ(TotalSize, tor->total_size());
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let total_size_now = unsafe { (*tor).total_size() };
    EXPECT_EQ!(TotalSize as u64, total_size_now);
//|     EXPECT_EQ(tr_file_index_t{ 4 }, tor->file_count());
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let file_count_now = unsafe { (*tor).file_count() };
    EXPECT_EQ!(4, file_count_now);
//|
//|     for (tr_file_index_t i = 0; i < 4; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 4 {
//|         EXPECT_EQ(ExpectedFiles[i], tr_torrentFile(tor, i).name);
        // SAFETY: the name is a NUL-terminated string that the live torrent owns.
        let name_i = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, i).name) };
        EXPECT_EQ!(ExpectedFiles[i], name_i.to_bytes());
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     // sanity check the (empty) stats
//|     blockingTorrentVerify(tor);
    this.base.blockingTorrentVerify(tor);
//|     expectHaveNone(tor, TotalSize);
    RenameTest::expectHaveNone(tor, TotalSize as u64);
//|
//|     // build the local data
//|     createMultifileTorrentContents(tor->current_dir().sv());
    // SAFETY: tor is live; current_dir() returns the interned directory string by value.
    RenameTest::createMultifileTorrentContents(unsafe { (*tor).current_dir() }.sv());
//|
//|     // sanity check the (full) stats
//|     blockingTorrentVerify(tor);
    this.base.blockingTorrentVerify(tor);
//|     auto const* st = tr_torrentStat(tor);
    // SAFETY: tr_torrentStat returns the stat block of tor, which stays valid while tor is alive.
    let st = unsafe { &*tr_torrentStat(tor) };
//|     EXPECT_EQ(TR_STATUS_STOPPED, st->activity);
    EXPECT_EQ!(TR_STATUS_STOPPED, st.activity);
//|     EXPECT_EQ(TR_STAT_OK, st->error);
    EXPECT_EQ!(TR_STAT_OK, st.error);
//|     EXPECT_EQ(0, st->leftUntilDone);
    EXPECT_EQ!(0, st.leftUntilDone);
//|     EXPECT_EQ(0, st->haveUnchecked);
    EXPECT_EQ!(0, st.haveUnchecked);
//|     EXPECT_EQ(0, st->desiredAvailable);
    EXPECT_EQ!(0, st.desiredAvailable);
//|     EXPECT_EQ(TotalSize, st->sizeWhenDone);
    EXPECT_EQ!(TotalSize as u64, st.sizeWhenDone);
//|     EXPECT_EQ(TotalSize, st->haveValid);
    EXPECT_EQ!(TotalSize as u64, st.haveValid);
//|
//|     /**
//|     ***  okay! let's test renaming.
//|     **/
//|
//|     // rename a leaf...
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/catus/Kyphi", "placeholder"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/catus/Kyphi".as_ptr(), c"placeholder".as_ptr()));
//|     EXPECT_STREQ("Felidae/Felinae/Felis/catus/placeholder", tr_torrentFile(tor, 1).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/catus/placeholder", cs_opt(tr_torrentFile(tor, 1).name));
//|     EXPECT_TRUE(testFileExistsAndConsistsOfThisString(tor, 1, "Inquisitive\n"));
    EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, 1, sv!("Inquisitive\n")));
//|
//|     // ...and back again
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/catus/placeholder", "Kyphi"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/catus/placeholder".as_ptr(), c"Kyphi".as_ptr()));
//|     EXPECT_STREQ("Felidae/Felinae/Felis/catus/Kyphi", tr_torrentFile(tor, 1).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/catus/Kyphi", cs_opt(tr_torrentFile(tor, 1).name));
//|     testFileExistsAndConsistsOfThisString(tor, 1, "Inquisitive\n");
    RenameTest::testFileExistsAndConsistsOfThisString(tor, 1, sv!("Inquisitive\n"));
//|
//|     // rename a branch...
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/catus", "placeholder"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/catus".as_ptr(), c"placeholder".as_ptr()));
//|     EXPECT_EQ(ExpectedFiles[0], tr_torrentFile(tor, 0).name);
    // SAFETY: the name is a NUL-terminated string that the live torrent owns.
    let name0 = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, 0).name) };
    EXPECT_EQ!(ExpectedFiles[0], name0.to_bytes());
//|     EXPECT_STREQ("Felidae/Felinae/Felis/placeholder/Kyphi", tr_torrentFile(tor, 1).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/placeholder/Kyphi", cs_opt(tr_torrentFile(tor, 1).name));
//|     EXPECT_STREQ("Felidae/Felinae/Felis/placeholder/Saffron", tr_torrentFile(tor, 2).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/placeholder/Saffron", cs_opt(tr_torrentFile(tor, 2).name));
//|     EXPECT_EQ(ExpectedFiles[3], tr_torrentFile(tor, 3).name);
    // SAFETY: the name is a NUL-terminated string that the live torrent owns.
    let name3 = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, 3).name) };
    EXPECT_EQ!(ExpectedFiles[3], name3.to_bytes());
//|     EXPECT_TRUE(testFileExistsAndConsistsOfThisString(tor, 1, ExpectedContents[1]));
    EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, 1, ExpectedContents[1]));
//|     EXPECT_TRUE(testFileExistsAndConsistsOfThisString(tor, 2, ExpectedContents[2]));
    EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, 2, ExpectedContents[2]));
//|
//|     // (while the branch is renamed: confirm that the .resume file remembers the changes)
//|     auto resume_helper = tr_torrent::ResumeHelper{ *tor };
    // SAFETY: tor is live; the helper keeps the pointer and is used while the test holds tor.
    let mut resume_helper = tr_torrent__ResumeHelper::new(unsafe { &mut *tor });
//|     tr_resume::save(tor, resume_helper);
    resume::save(tor, &resume_helper);
//|     // this is a bit dodgy code-wise, but let's make sure the .resume file got the name
//|     tor->set_file_subpath(1, "gabba gabba hey"sv);
    // SAFETY: tor is live; resume_helper still refers to *tor, as upstream does, and is not used again before resume::load below.
    unsafe { (*tor).set_file_subpath(1, sv!("gabba gabba hey")) };
//|     auto const loaded = tr_resume::load(tor, resume_helper, tr_resume::All, *ctor);
    // SAFETY: ctor is live; it is freed only in the cleanup at the end of this test.
    let loaded = resume::load(tor, &mut resume_helper, resume::All, unsafe { &*ctor });
//|     EXPECT_NE(decltype(loaded){ 0 }, (loaded & tr_resume::Filenames));
    EXPECT_NE!(0, loaded & resume::Filenames);
//|     EXPECT_EQ(ExpectedFiles[0], tr_torrentFile(tor, 0).name);
    // SAFETY: the name is a NUL-terminated string that the live torrent owns.
    let name0 = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, 0).name) };
    EXPECT_EQ!(ExpectedFiles[0], name0.to_bytes());
//|     EXPECT_STREQ("Felidae/Felinae/Felis/placeholder/Kyphi", tr_torrentFile(tor, 1).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/placeholder/Kyphi", cs_opt(tr_torrentFile(tor, 1).name));
//|     EXPECT_STREQ("Felidae/Felinae/Felis/placeholder/Saffron", tr_torrentFile(tor, 2).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/placeholder/Saffron", cs_opt(tr_torrentFile(tor, 2).name));
//|     EXPECT_EQ(ExpectedFiles[3], tr_torrentFile(tor, 3).name);
    // SAFETY: the name is a NUL-terminated string that the live torrent owns.
    let name3 = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, 3).name) };
    EXPECT_EQ!(ExpectedFiles[3], name3.to_bytes());
//|
//|     // ...and back again
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/placeholder", "catus"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/placeholder".as_ptr(), c"catus".as_ptr()));
//|
//|     for (tr_file_index_t i = 0; i < 4; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 4 {
//|         EXPECT_EQ(ExpectedFiles[i], tr_torrentFile(tor, i).name);
        // SAFETY: the name is a NUL-terminated string that the live torrent owns.
        let name_i = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, i).name) };
        EXPECT_EQ!(ExpectedFiles[i], name_i.to_bytes());
//|         EXPECT_TRUE(testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]));
        EXPECT_TRUE!(RenameTest::testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]));
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     /***
//|     ****  Test it an incomplete torrent...
//|     ***/
//|
//|     // remove the directory Felidae/Felinae/Felis/catus
//|     auto str = tr_torrentFindFile(tor, 1);
    let mut str = tr_torrentFindFile(tor, 1);
//|     EXPECT_NE(""sv, str);
    EXPECT_NE!(sv!(""), str);
//|     tr_sys_path_remove(str);
    tr_sys_path_remove__2(&str, None);
//|     str = tr_torrentFindFile(tor, 2);
    str = tr_torrentFindFile(tor, 2);
//|     EXPECT_NE(""sv, str);
    EXPECT_NE!(sv!(""), str);
//|     tr_sys_path_remove(str);
    tr_sys_path_remove__2(&str, None);
//|     tr_sys_path_remove(std::string{ tr_sys_path_dirname(str) });
    tr_sys_path_remove__2(&tr_sys_path_dirname(&str).to_vec(), None);
//|     sync();
    SandboxedTest::sync();
//|     blockingTorrentVerify(tor);
    this.base.blockingTorrentVerify(tor);
//|     testFileExistsAndConsistsOfThisString(tor, 0, ExpectedContents[0]);
    RenameTest::testFileExistsAndConsistsOfThisString(tor, 0, ExpectedContents[0]);
//|
//|     for (tr_file_index_t i = 1; i <= 2; ++i)
//|     {
    let mut i: tr_file_index_t = 1;
    while i <= 2 {
//|         str = tr_torrentFindFile(tor, i);
        str = tr_torrentFindFile(tor, i);
//|         EXPECT_EQ(""sv, str);
        EXPECT_EQ!(sv!(""), str);
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     testFileExistsAndConsistsOfThisString(tor, 3, ExpectedContents[3]);
    RenameTest::testFileExistsAndConsistsOfThisString(tor, 3, ExpectedContents[3]);
//|
//|     // rename a branch...
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/catus", "foo"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/catus".as_ptr(), c"foo".as_ptr()));
//|     EXPECT_EQ(ExpectedFiles[0], tr_torrentFile(tor, 0).name);
    // SAFETY: the name is a NUL-terminated string that the live torrent owns.
    let name0 = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, 0).name) };
    EXPECT_EQ!(ExpectedFiles[0], name0.to_bytes());
//|     EXPECT_STREQ("Felidae/Felinae/Felis/foo/Kyphi", tr_torrentFile(tor, 1).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/foo/Kyphi", cs_opt(tr_torrentFile(tor, 1).name));
//|     EXPECT_STREQ("Felidae/Felinae/Felis/foo/Saffron", tr_torrentFile(tor, 2).name);
    EXPECT_STREQ!(c"Felidae/Felinae/Felis/foo/Saffron", cs_opt(tr_torrentFile(tor, 2).name));
//|     EXPECT_EQ(ExpectedFiles[3], tr_torrentFile(tor, 3).name);
    // SAFETY: the name is a NUL-terminated string that the live torrent owns.
    let name3 = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, 3).name) };
    EXPECT_EQ!(ExpectedFiles[3], name3.to_bytes());
//|
//|     // ...and back again
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/foo", "catus"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/foo".as_ptr(), c"catus".as_ptr()));
//|
//|     for (tr_file_index_t i = 0; i < 4; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 4 {
//|         EXPECT_EQ(ExpectedFiles[i], tr_torrentFile(tor, i).name);
        // SAFETY: the name is a NUL-terminated string that the live torrent owns.
        let name_i = unsafe { std::ffi::CStr::from_ptr(tr_torrentFile(tor, i).name) };
        EXPECT_EQ!(ExpectedFiles[i], name_i.to_bytes());
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae", "gabba"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae".as_ptr(), c"gabba".as_ptr()));
//|     auto strings = std::array<char const*, 4>{};
    let mut strings: [*const c_char; 4] = [std::ptr::null(); 4];
//|     strings[0] = "gabba/Felinae/Acinonyx/Cheetah/Chester";
    strings[0] = c"gabba/Felinae/Acinonyx/Cheetah/Chester".as_ptr();
//|     strings[1] = "gabba/Felinae/Felis/catus/Kyphi";
    strings[1] = c"gabba/Felinae/Felis/catus/Kyphi".as_ptr();
//|     strings[2] = "gabba/Felinae/Felis/catus/Saffron";
    strings[2] = c"gabba/Felinae/Felis/catus/Saffron".as_ptr();
//|     strings[3] = "gabba/Pantherinae/Panthera/Tiger/Tony";
    strings[3] = c"gabba/Pantherinae/Panthera/Tiger/Tony".as_ptr();
//|
//|     for (tr_file_index_t i = 0; i < 4; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 4 {
//|         EXPECT_STREQ(strings[i], tr_torrentFile(tor, i).name);
        EXPECT_STREQ!(cs_opt(strings[i]), cs_opt(tr_torrentFile(tor, i).name));
//|         testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]);
        RenameTest::testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]);
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     // rename the root, then a branch, and then a leaf...
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "gabba", "Felidae"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"gabba".as_ptr(), c"Felidae".as_ptr()));
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Pantherinae/Panthera/Tiger", "Snow Leopard"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Pantherinae/Panthera/Tiger".as_ptr(), c"Snow Leopard".as_ptr()));
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "Felidae/Pantherinae/Panthera/Snow Leopard/Tony", "10.6"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"Felidae/Pantherinae/Panthera/Snow Leopard/Tony".as_ptr(), c"10.6".as_ptr()));
//|     strings[0] = "Felidae/Felinae/Acinonyx/Cheetah/Chester";
    strings[0] = c"Felidae/Felinae/Acinonyx/Cheetah/Chester".as_ptr();
//|     strings[1] = "Felidae/Felinae/Felis/catus/Kyphi";
    strings[1] = c"Felidae/Felinae/Felis/catus/Kyphi".as_ptr();
//|     strings[2] = "Felidae/Felinae/Felis/catus/Saffron";
    strings[2] = c"Felidae/Felinae/Felis/catus/Saffron".as_ptr();
//|     strings[3] = "Felidae/Pantherinae/Panthera/Snow Leopard/10.6";
    strings[3] = c"Felidae/Pantherinae/Panthera/Snow Leopard/10.6".as_ptr();
//|
//|     for (tr_file_index_t i = 0; i < 4; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 4 {
//|         EXPECT_STREQ(strings[i], tr_torrentFile(tor, i).name);
        EXPECT_STREQ!(cs_opt(strings[i]), cs_opt(tr_torrentFile(tor, i).name));
//|         testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]);
        RenameTest::testFileExistsAndConsistsOfThisString(tor, i, ExpectedContents[i]);
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//|     torrentRemoveAndWait(tor, 0);
    this.torrentRemoveAndWait(tor, 0);
//|
//|     /**
//|     ***  Test renaming prefixes (shouldn't work)
//|     **/
//|
//|     ctor = tr_ctorNew(session_);
    ctor = tr_ctorNew(this.base.session_);
//|     tor = createTorrentFromBase64Metainfo(
//|         ctor,
//|         "ZDEwOmNyZWF0ZWQgYnkyNTpUcmFuc21pc3Npb24vMi42MSAoMTM0MDcpMTM6Y3JlYXRpb24gZGF0"
//|         "ZWkxMzU4NTU1NDIwZTg6ZW5jb2Rpbmc1OlVURi04NDppbmZvZDU6ZmlsZXNsZDY6bGVuZ3RoaTI4"
//|         "ZTQ6cGF0aGw3OkZlbGluYWU4OkFjaW5vbnl4NzpDaGVldGFoNzpDaGVzdGVyZWVkNjpsZW5ndGhp"
//|         "MTJlNDpwYXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNTpLeXBoaWVlZDY6bGVuZ3RoaTZlNDpw"
//|         "YXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNzpTYWZmcm9uZWVkNjpsZW5ndGhpMjFlNDpwYXRo"
//|         "bDExOlBhbnRoZXJpbmFlODpQYW50aGVyYTU6VGlnZXI0OlRvbnllZWU0Om5hbWU3OkZlbGlkYWUx"
//|         "MjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXMyMDp27buFkmy8ICfNX4nsJmt0Ckm2Ljc6cHJp"
//|         "dmF0ZWkwZWVl");
    tor = this.createTorrentFromBase64Metainfo(ctor, c"ZDEwOmNyZWF0ZWQgYnkyNTpUcmFuc21pc3Npb24vMi42MSAoMTM0MDcpMTM6Y3JlYXRpb24gZGF0ZWkxMzU4NTU1NDIwZTg6ZW5jb2Rpbmc1OlVURi04NDppbmZvZDU6ZmlsZXNsZDY6bGVuZ3RoaTI4ZTQ6cGF0aGw3OkZlbGluYWU4OkFjaW5vbnl4NzpDaGVldGFoNzpDaGVzdGVyZWVkNjpsZW5ndGhpMTJlNDpwYXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNTpLeXBoaWVlZDY6bGVuZ3RoaTZlNDpwYXRobDc6RmVsaW5hZTU6RmVsaXM1OmNhdHVzNzpTYWZmcm9uZWVkNjpsZW5ndGhpMjFlNDpwYXRobDExOlBhbnRoZXJpbmFlODpQYW50aGVyYTU6VGlnZXI0OlRvbnllZWU0Om5hbWU3OkZlbGlkYWUxMjpwaWVjZSBsZW5ndGhpMzI3NjhlNjpwaWVjZXMyMDp27buFkmy8ICfNX4nsJmt0Ckm2Ljc6cHJpdmF0ZWkwZWVl".as_ptr());
//|     EXPECT_TRUE(tr_isTorrent(tor));
    EXPECT_TRUE!(tr_isTorrent(tor));
//|
//|     // rename prefix of top
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "Feli", "FelidaeX"));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"Feli".as_ptr(), c"FelidaeX".as_ptr()));
//|     EXPECT_STREQ("Felidae", tr_torrentName(tor));
    EXPECT_STREQ!(c"Felidae", cs_opt(tr_torrentName(tor)));
//|
//|     // rename false path
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "Felidae/FelinaeX", "Genus Felinae"));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"Felidae/FelinaeX".as_ptr(), c"Genus Felinae".as_ptr()));
//|     EXPECT_STREQ("Felidae", tr_torrentName(tor));
    EXPECT_STREQ!(c"Felidae", cs_opt(tr_torrentName(tor)));
//|
//|     // rename filename collision
//|     EXPECT_EQ(EINVAL, torrentRenameAndWait(tor, "Felidae/Felinae/Felis/catus/Kyphi", "Saffron"));
    EXPECT_EQ!(libc::EINVAL, RenameTest::torrentRenameAndWait(tor, c"Felidae/Felinae/Felis/catus/Kyphi".as_ptr(), c"Saffron".as_ptr()));
//|     EXPECT_STREQ("Felidae", tr_torrentName(tor));
    EXPECT_STREQ!(c"Felidae", cs_opt(tr_torrentName(tor)));
//|     /***
//|     ****
//|     ***/
//|
//|     // cleanup
//|     tr_ctorFree(ctor);
    tr_ctorFree(ctor);
//|     torrentRemoveAndWait(tor, 0);
    this.torrentRemoveAndWait(tor, 0);
//| }
});
//|
//| /***
//| ****
//| ***/
//|
//| TEST_F(RenameTest, partialFile)
//| {
TEST_F!(RenameTest, partialFile, |this| {
//|     auto constexpr PieceCount = uint32_t{ 33 };
    const PieceCount: u32 = 33;
//|     auto constexpr PieceSize = uint32_t{ 32768 };
    const PieceSize: u32 = 32768;
//|     auto constexpr Length = std::array<uint32_t, 3>{ 1048576, 4096, 512 };
    const Length: [u32; 3] = [1048576, 4096, 512];
//|     auto constexpr TotalSize = uint64_t{ Length[0] } + Length[1] + Length[2];
    const TotalSize: u64 = (Length[0] as u64).wrapping_add(Length[1] as u64).wrapping_add(Length[2] as u64);
//|
//|     /***
//|     ****  create our test torrent with an incomplete .part file
//|     ***/
//|
//|     tr_sessionSetIncompleteFileNamingEnabled(session_, true);
    tr_sessionSetIncompleteFileNamingEnabled(this.base.session_, true);
//|
//|     auto* tor = zeroTorrentInit(ZeroTorrentState::Partial);
    let mut tor = this.base.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
//|     EXPECT_EQ(TotalSize, tor->total_size());
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let total_size_now = unsafe { (*tor).total_size() };
    EXPECT_EQ!(TotalSize, total_size_now);
//|     EXPECT_EQ(PieceSize, tor->piece_size());
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let piece_size_now = unsafe { (*tor).piece_size() };
    EXPECT_EQ!(PieceSize, piece_size_now);
//|     EXPECT_EQ(PieceCount, tor->piece_count());
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let piece_count_now = unsafe { (*tor).piece_count() };
    EXPECT_EQ!(PieceCount, piece_count_now);
//|     EXPECT_EQ("files-filled-with-zeroes/1048576"sv, tor->file_subpath(0));
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let subpath0 = unsafe { (*tor).file_subpath(0) };
    EXPECT_EQ!(sv!("files-filled-with-zeroes/1048576"), subpath0);
//|     EXPECT_EQ("files-filled-with-zeroes/4096"sv, tor->file_subpath(1));
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let subpath1 = unsafe { (*tor).file_subpath(1) };
    EXPECT_EQ!(sv!("files-filled-with-zeroes/4096"), subpath1);
//|     EXPECT_EQ("files-filled-with-zeroes/512"sv, tor->file_subpath(2));
    // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
    let subpath2 = unsafe { (*tor).file_subpath(2) };
    EXPECT_EQ!(sv!("files-filled-with-zeroes/512"), subpath2);
//|     EXPECT_NE(0, tr_torrentFile(tor, 0).have);
    EXPECT_NE!(0, tr_torrentFile(tor, 0).have);
//|     EXPECT_EQ(Length[0], tr_torrentFile(tor, 0).have + PieceSize);
    EXPECT_EQ!(Length[0] as u64, tr_torrentFile(tor, 0).have.wrapping_add(PieceSize as u64));
//|     EXPECT_EQ(Length[1], tr_torrentFile(tor, 1).have);
    EXPECT_EQ!(Length[1] as u64, tr_torrentFile(tor, 1).have);
//|     EXPECT_EQ(Length[2], tr_torrentFile(tor, 2).have);
    EXPECT_EQ!(Length[2] as u64, tr_torrentFile(tor, 2).have);
//|     auto const* st = tr_torrentStat(tor);
    // SAFETY: tr_torrentStat returns the stat block of tor, which stays valid while tor is alive.
    let st = unsafe { &*tr_torrentStat(tor) };
//|     EXPECT_EQ(TotalSize, st->sizeWhenDone);
    EXPECT_EQ!(TotalSize, st.sizeWhenDone);
//|     EXPECT_EQ(PieceSize, st->leftUntilDone);
    EXPECT_EQ!(PieceSize as u64, st.leftUntilDone);
//|
//|     /***
//|     ****
//|     ***/
//|
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "files-filled-with-zeroes", "foo"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"files-filled-with-zeroes".as_ptr(), c"foo".as_ptr()));
//|     EXPECT_EQ(0, torrentRenameAndWait(tor, "foo/1048576", "bar"));
    EXPECT_EQ!(0, RenameTest::torrentRenameAndWait(tor, c"foo/1048576".as_ptr(), c"bar".as_ptr()));
//|     auto strings = std::array<std::string_view, 3>{};
    let mut strings: [&[u8]; 3] = [sv!(""); 3];
//|     strings[0] = "foo/bar"sv;
    strings[0] = sv!("foo/bar");
//|     strings[1] = "foo/4096"sv;
    strings[1] = sv!("foo/4096");
//|     strings[2] = "foo/512"sv;
    strings[2] = sv!("foo/512");
//|
//|     for (tr_file_index_t i = 0; i < 3; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 3 {
//|         EXPECT_EQ(strings[i], tor->file_subpath(i));
        // SAFETY: tor is the live torrent from the setup above; it is removed only at the end of this test.
        let subpath_i = unsafe { (*tor).file_subpath(i) };
        EXPECT_EQ!(strings[i], subpath_i);
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     strings[0] = "foo/bar.part";
    strings[0] = sv!("foo/bar.part");
//|
//|     for (tr_file_index_t i = 0; i < 3; ++i)
//|     {
    let mut i: tr_file_index_t = 0;
    while i < 3 {
//|         auto const expected = tr_pathbuf{ tor->current_dir(), '/', strings[i] };
        // SAFETY: tor is live; current_dir() returns the interned directory string by value.
        let expected = tr_pathbuf::new__2((unsafe { (*tor).current_dir() }.sv(), b'/', strings[i]));
//|         auto const actual = tr_torrentFindFile(tor, i);
        let actual = tr_torrentFindFile(tor, i);
//|         EXPECT_EQ(expected, actual);
        EXPECT_EQ!(expected.sv(), actual);
//|     }
        i = i.wrapping_add(1);
    }
//|
//|     torrentRemoveAndWait(tor, 0);
    this.torrentRemoveAndWait(tor, 0);
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
