use crate::*;
//@ upstream: tests/libtransmission/move-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
use std::ffi::{c_char, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
//|
//| #include <libtransmission/block-info.h>
use crate::block_info::*;
//| #include <libtransmission/cache.h> // tr_cacheWriteBlock()
use crate::cache::*;
//| #include <libtransmission/file.h> // tr_sys_path_*()
use crate::file::*;
//| #include <libtransmission/quark.h>
use crate::quark::*;
//| #include <libtransmission/torrent.h>
use crate::torrent::*;
use crate::session::*;
//| #include <libtransmission/torrent-files.h>
use crate::torrent_files::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/variant.h>
use crate::variant::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
use crate::shim::gtest::*;
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| auto constexpr MaxWaitMsec = 5000;
const MaxWaitMsec: i32 = 5000;
//|
//| class IncompleteDirTest
//|     : public SessionTest
//|     , public ::testing::WithParamInterface<std::pair<std::string, std::string>>
//| {
//| protected:
// [no-equivalent: access specifier]
//|     void SetUp() override
//|     {
impl IncompleteDirTest {
    pub(crate) fn SetUp(&mut self) {
//|         if (auto* map = settings()->get_if<tr_variant::Map>(); map != nullptr)
//|         {
        // SAFETY: settings() returns the settings variant owned by this fixture, which is live during SetUp.
        { let map = unsafe { (*self.base.settings()).get_if::<tr_variant__Map>() }; if map.is_some() { let map = map.unwrap();
//|             auto const download_dir = GetParam().second;
            let download_dir = self.GetParam().1.clone();
//|             map->insert_or_assign(TR_KEY_download_dir, download_dir);
            map.insert_or_assign(TR_KEY_download_dir, download_dir);
//|             auto const incomplete_dir = GetParam().first;
            let incomplete_dir = self.GetParam().0.clone();
//|             map->insert_or_assign(TR_KEY_incomplete_dir, incomplete_dir);
            map.insert_or_assign(TR_KEY_incomplete_dir, incomplete_dir);
//|             map->insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
            map.insert_or_assign(TR_KEY_incomplete_dir_enabled, true);
//|         }
        } }
//|
//|         SessionTest::SetUp();
        self.base.SetUp();
//|     }
    }
}
//|
//|     static auto constexpr MaxWaitMsec = 3000;
impl IncompleteDirTest {
    pub const MaxWaitMsec: i32 = 3000;
}
//| };
#[repr(C)]
pub struct IncompleteDirTest {
    pub base: SessionTest,
    pub(crate) param: (Vec<u8>, Vec<u8>),
}
impl Fixture for IncompleteDirTest {
    fn __new() -> Self {
        IncompleteDirTest { base: SessionTest::__new(), param: Default::default() }
    }
    fn SetUpTestSuite() { SessionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { IncompleteDirTest::SetUp(self) }
    fn TearDown(&mut self) { self.base.TearDown() }
}
impl WithParam<(Vec<u8>, Vec<u8>)> for IncompleteDirTest {
    fn GetParam(&self) -> &(Vec<u8>, Vec<u8>) {
        &self.param
    }
    fn set_param(&mut self, p: (Vec<u8>, Vec<u8>)) {
        self.param = p;
    }
}
//|
//| TEST_P(IncompleteDirTest, incompleteDir)
//| {
TEST_P!(IncompleteDirTest, incompleteDir, |this| {
//|     auto const* download_dir = tr_sessionGetDownloadDir(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    let download_dir = unsafe { tr_sessionGetDownloadDir(&*this.base.session_) };
//|     auto const* incomplete_dir = tr_sessionGetIncompleteDir(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    let incomplete_dir = unsafe { tr_sessionGetIncompleteDir(&*this.base.session_) };
//|
//|     // init an incomplete torrent.
//|     // the test zero_torrent will be missing its first piece.
//|     tr_sessionSetIncompleteFileNamingEnabled(session_, true);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionSetIncompleteFileNamingEnabled(&mut *this.base.session_, true) };
//|     auto* const tor = zeroTorrentInit(ZeroTorrentState::Partial);
    let tor = this.base.zeroTorrentInit(SessionTest__ZeroTorrentState::Partial);
//|     auto path = tr_pathbuf{};
    let mut path = tr_pathbuf::new();
//|
//|     path.assign(incomplete_dir, '/', tr_torrentFile(tor, 0).name, tr_torrent_files::PartialFileSuffix);
    path.assign(&[cs(incomplete_dir).to_bytes(), b"/", cs(tr_torrentFile(torr(tor), 0).name).to_bytes(), tr_torrent_files::PartialFileSuffix]);
//|     EXPECT_EQ(path, tr_torrentFindFile(tor, 0));
    // [deviation: move_test.001] tr_torrentFindFile returns Vec<u8> and path is tr_pathbuf; byte-slice comparison (&[u8] vs Vec<u8>) of the same bytes as upstream std::string
    EXPECT_EQ!(path.sv(), tr_torrentFindFile(torr(tor), 0));
//|     path.assign(incomplete_dir, '/', tr_torrentFile(tor, 1).name);
    path.assign(&[cs(incomplete_dir).to_bytes(), b"/", cs(tr_torrentFile(torr(tor), 1).name).to_bytes()]);
//|     EXPECT_EQ(path, tr_torrentFindFile(tor, 1));
    // [deviation: move_test.001] tr_torrentFindFile returns Vec<u8> and path is tr_pathbuf; byte-slice comparison (&[u8] vs Vec<u8>) of the same bytes as upstream std::string
    EXPECT_EQ!(path.sv(), tr_torrentFindFile(torr(tor), 1));
//|     EXPECT_EQ(tor->piece_size(), tr_torrentStat(tor)->leftUntilDone);
    // SAFETY: tor is the live torrent returned by zeroTorrentInit above.
    let piece_size = torr(tor).piece_size();
    // SAFETY: tr_torrentStat returns the stat block of tor, which is valid while tor is alive.
    let tst = tor_stat(tor);
    EXPECT_EQ!(piece_size as u64, tst.leftUntilDone);
//|
//|     auto completeness = TR_LEECH;
    let completeness = Arc::new(AtomicI32::new(TR_LEECH.0 as i32));
//|     auto const zeroes_completeness_func =
//|         [](tr_torrent* /*torrent*/, tr_completeness c, bool /*was_running*/, void* vc) noexcept
//|     {
        let zeroes_completeness_func = |_torrent: *mut tr_torrent, c: tr_completeness, _was_running: bool, vc: *mut c_void| {
//|         *static_cast<tr_completeness*>(vc) = c;
            // [upstream-bug: UB-move_test-202] fixed: vc is an Arc<AtomicI32> clone, kept alive by ManuallyDrop; the clone is reclaimed only on the session thread, after the callback is unregistered there, so no callback can still hold it
            // SAFETY: vc is Arc::into_raw of a clone of completeness, registered below and reclaimed (after unregistering) in a session-thread round trip before the test body returns.
            let s = std::mem::ManuallyDrop::new(unsafe { Arc::from_raw(vc as *const AtomicI32) });
            s.store(c.0 as i32, Ordering::SeqCst);
//|     };
        };
//|     tr_sessionSetCompletenessCallback(session_, zeroes_completeness_func, &completeness);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    let completeness_raw: *const AtomicI32 = Arc::into_raw(Arc::clone(&completeness));
    unsafe { tr_sessionSetCompletenessCallback(&mut *this.base.session_, Some(zeroes_completeness_func), completeness_raw as *mut c_void) };
//|
//|     struct TestIncompleteDirData
//|     {
//|         tr_session* session = {};
// [no-equivalent: field; see struct TestIncompleteDirData below]
//|         tr_torrent* tor = {};
// [no-equivalent: field; see struct TestIncompleteDirData below]
//|         tr_block_index_t block = {};
// [no-equivalent: field; see struct TestIncompleteDirData below]
//|         tr_piece_index_t pieceIndex = {};
// [no-equivalent: field; see struct TestIncompleteDirData below]
//|         std::unique_ptr<Cache::BlockData> buf;
// [no-equivalent: field; see struct TestIncompleteDirData below]
//|         bool done = {};
// [no-equivalent: field; see struct TestIncompleteDirData below]
//|     };
#[derive(Debug)]
struct TestIncompleteDirData {
    session: *mut tr_session,
    tor: *mut tr_torrent,
    block: tr_block_index_t,
    pieceIndex: tr_piece_index_t,
    buf: Option<Box<Cache__BlockData>>,
    done: Arc<AtomicBool>,
}
//|
//|     auto const test_incomplete_dir_threadfunc = [](TestIncompleteDirData* data) noexcept
//|     {
        let test_incomplete_dir_threadfunc = |data: *mut TestIncompleteDirData| {
//|         data->session->cache->write_block(data->tor->id(), data->block, std::move(data->buf));
            // [upstream-bug: UB-move_test-201]
            // SAFETY: data is the pointer to the local TestIncompleteDirData of this test; the session thread uses it while the test waits for done (valid once the wait returned true; see UB-move_test-201 for a timed-out wait).
            unsafe { tr_session::cache_write_block((*data).session, (*(*data).tor).id(), (*data).block, (*data).buf.take()); }
//|         data->tor->on_block_received(data->block);
            // [upstream-bug: UB-move_test-201]
            // SAFETY: data is the live pointer described above; tor is the live torrent it names.
            unsafe { tr_torrent::on_block_received((*data).session, (*(*data).tor).id(), (*data).block); }
//|         data->done = true;
            // [upstream-bug: UB-move_test-201]
            // SAFETY: data is the live pointer described above.
            unsafe { (*data).done.store(true, Ordering::SeqCst); }
//|     };
        };
//|
//|     // now finish writing it
//|     {
    {
//|         auto data = TestIncompleteDirData{};
        // [upstream-bug: UB-move_test-201] fixed: data is handed out as a raw pointer and freed only after every wait below returned true (on a failed wait the body returns early and data stays unfreed, so a late session-thread write never dangles); done is an Arc<AtomicBool>
        let mut data: Box<TestIncompleteDirData> = Box::new(TestIncompleteDirData { session: std::ptr::null_mut(), tor: std::ptr::null_mut(), block: 0, pieceIndex: 0, buf: None, done: Arc::new(AtomicBool::new(false)) });
//|         data.session = session_;
        data.session = this.base.session_;
//|         data.tor = tor;
        data.tor = tor;
        let done_flag = Arc::clone(&data.done);
        let data_p: *mut TestIncompleteDirData = Box::into_raw(data);
//|
//|         auto const [begin, end] = tor->block_span_for_piece(data.pieceIndex);
        // SAFETY: tor is the live torrent returned by zeroTorrentInit above; data_p is the live local data.
        let tr_block_span_t { begin, end } = unsafe { (*tor).block_span_for_piece((*data_p).pieceIndex) };
//|
//|         for (tr_block_index_t block_index = begin; block_index < end; ++block_index)
//|         {
        { let mut block_index: tr_block_index_t = begin; while block_index < end {
//|             data.buf = std::make_unique<Cache::BlockData>(tr_block_info::BlockSize);
            // SAFETY: data_p is the live local data, written here before the session thread is given it.
            unsafe { (*data_p).buf = Some(Box::new(vec![0u8; tr_block_info::BlockSize as usize])); }
//|             std::fill_n(std::data(*data.buf), tr_block_info::BlockSize, '\0');
            // SAFETY: buf was just set to BlockSize bytes, so the BlockSize writes stay in bounds.
            unsafe { let p = (*data_p).buf.as_mut().unwrap().as_mut_ptr(); for i in 0..(tr_block_info::BlockSize as usize) { *p.add(i) = 0u8; } }
//|             data.block = block_index;
            // SAFETY: data_p is the live local data.
            unsafe { (*data_p).block = block_index; }
//|             data.done = false;
            done_flag.store(false, Ordering::SeqCst);
//|             session_->run_in_session_thread(test_incomplete_dir_threadfunc, &data);
            // SAFETY: session_ is live for the whole test; the callback is non-capturing and runs on the session thread with data_p, as upstream.
            { let data_s = crate::session::SessionPtr::new(data_p); unsafe { tr_session::run_in_session_thread(this.base.session_, move || test_incomplete_dir_threadfunc(data_s.get()), ()) } };
//|
//|             auto const test = [&data]()
//|             {
            let mut test = || -> bool {
//|                 return data.done;
                // [upstream-bug: UB-move_test-201]
                // SAFETY: data_p is the live local data; the flag is read on the test thread (valid once the wait returned true; see UB-move_test-201 for a timed-out wait).
                return done_flag.load(Ordering::SeqCst);
//|             };
            };
//|             EXPECT_TRUE(waitFor(test, MaxWaitMsec));
            ASSERT_TRUE!(waitFor__2(&mut test, IncompleteDirTest::MaxWaitMsec));
//|         }
            block_index = block_index.wrapping_add(1); } }
        // SAFETY: data_p came from Box::into_raw above and is freed once, here; every wait returned true, so each callback had stored done as its last access to data and no session-thread closure still uses it.
        drop(unsafe { Box::from_raw(data_p) });
//|     }
    }
//|
//|     blockingTorrentVerify(tor);
    this.base.blockingTorrentVerify(tor);
//|     EXPECT_EQ(0, tr_torrentStat(tor)->leftUntilDone);
    // SAFETY: tr_torrentStat returns the stat block of tor, which is valid while tor is alive.
    let tst = tor_stat(tor);
    EXPECT_EQ!(0, tst.leftUntilDone);
//|
//|     auto test = [&completeness]()
//|     {
    let mut test = || -> bool {
//|         return completeness != TR_LEECH;
        return completeness.load(Ordering::SeqCst) != TR_LEECH.0 as i32;
//|     };
    };
//|     EXPECT_TRUE(waitFor(test, MaxWaitMsec));
    ASSERT_TRUE!(waitFor__2(&mut test, IncompleteDirTest::MaxWaitMsec));
//|     EXPECT_EQ(TR_SEED, completeness);
    let completeness_now = completeness.load(Ordering::SeqCst);
    EXPECT_EQ!(TR_SEED.0 as i32, completeness_now);
    // unregister so no callback can run after this body returns
    // The unregister and the reclaim of the callback's Arc run on the session thread, which is the only thread that runs the callback; the test thread waits for the round trip, so no callback can still hold the pointer afterwards (UB-move_test-202).
    {
        let session_s = crate::session::SessionPtr::new(this.base.session_);
        let raw_s = crate::session::SessionPtr::new(completeness_raw as *mut AtomicI32);
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        // SAFETY: session_ is live for the whole test; the closure runs on the session thread, unregisters the callback there (no callback can run after that), and reclaims the one Arc::into_raw made above exactly once.
        unsafe {
            tr_session::run_in_session_thread(this.base.session_, move || {
                tr_sessionSetCompletenessCallback(&mut *session_s.get(), None, std::ptr::null_mut());
                drop(Arc::from_raw(raw_s.get() as *const AtomicI32));
                let _ = tx.send(());
            }, ())
        };
        assert!(rx.recv_timeout(std::time::Duration::from_secs(30)).is_ok(), "completeness callback unregister round trip timed out");
    }
//|
//|     auto const n = tr_torrentFileCount(tor);
    let n = tr_torrentFileCount(torr(tor));
//|     for (tr_file_index_t i = 0; i < n; ++i)
//|     {
    { let mut i: tr_file_index_t = 0; while i < n {
//|         auto const expected = tr_pathbuf{ download_dir, '/', tr_torrentFile(tor, i).name };
        let expected = tr_pathbuf::from_parts(&[cs(download_dir).to_bytes(), b"/", cs(tr_torrentFile(torr(tor), i).name).to_bytes()]);
//|         EXPECT_EQ(expected, tr_torrentFindFile(tor, i));
        // [deviation: move_test.001] tr_torrentFindFile returns Vec<u8> and path is tr_pathbuf; byte-slice comparison (&[u8] vs Vec<u8>) of the same bytes as upstream std::string
        EXPECT_EQ!(expected.sv(), tr_torrentFindFile(torr(tor), i));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     // cleanup
//|     tr_torrentRemove(tor, true, nullptr, nullptr);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, true, None, std::ptr::null_mut()) };
//| }
});
//|
//| INSTANTIATE_TEST_SUITE_P(
//|     IncompleteDir,
//|     IncompleteDirTest,
//|     ::testing::Values(
//|         // what happens when incompleteDir is a subdir of downloadDir
//|         std::make_pair(std::string{ "Downloads/Incomplete" }, std::string{ "Downloads" }),
//|         // test what happens when downloadDir is a subdir of incompleteDir
//|         std::make_pair(std::string{ "Downloads" }, std::string{ "Downloads/Complete" }),
//|         // test what happens when downloadDir and incompleteDir are siblings
//|         std::make_pair(std::string{ "Incomplete" }, std::string{ "Downloads" })));
// The values are the (incomplete, download) directory pairs of upstream, in value order.
INSTANTIATE_TEST_SUITE_P!(
    IncompleteDir,
    IncompleteDirTest,
    [incompleteDir],
    [
        (sv!("Downloads/Incomplete").to_vec(), sv!("Downloads").to_vec()),
        (sv!("Downloads").to_vec(), sv!("Downloads/Complete").to_vec()),
        (sv!("Incomplete").to_vec(), sv!("Downloads").to_vec()),
    ]
);
//|
//| /***
//| ****
//| ***/
//|
//| using MoveTest = SessionTest;
pub type MoveTest = SessionTest;
//|
//| TEST_F(MoveTest, setLocation)
//| {
TEST_F!(MoveTest, setLocation, |this| {
//|     auto const target_dir = tr_pathbuf{ session_->configDir(), "/target"sv };
    // SAFETY: session_ is the live session of this fixture.
    let target_dir = tr_pathbuf::from_parts(&[this.session().configDir(), sv!("/target")]);
//|     tr_sys_dir_create(target_dir.data(), TR_SYS_DIR_CREATE_PARENTS, 0777, nullptr);
    tr_sys_dir_create__2(&target_dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, None);
//|
//|     // init a torrent.
//|     auto* const tor = zeroTorrentInit(ZeroTorrentState::Complete);
    let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
//|     blockingTorrentVerify(tor);
    this.blockingTorrentVerify(tor);
//|     EXPECT_EQ(0, tr_torrentStat(tor)->leftUntilDone);
    // SAFETY: tr_torrentStat returns the stat block of tor, which is valid while tor is alive.
    let tst = tor_stat(tor);
    EXPECT_EQ!(0, tst.leftUntilDone);
//|
//|     // now move it
//|     auto state = -1;
    // a function-local static, not freed: a late write from the session thread after a timed-out wait must not hit freed memory, and no heap object is left
    static STATE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(-1);
    let state_p: &'static std::sync::atomic::AtomicI32 = &STATE;
//|     tr_torrentSetLocation(tor, target_dir, true, &state);
    // SAFETY: tor is the fixture's live torrent; no reference to it is live across the call
    unsafe { tr_torrentSetLocation(tor, Some(std::ffi::CString::new(target_dir.sv()).unwrap().as_c_str()), true, Some(state_p)) };


//|     auto test = [&state]()
//|     {
    let mut test = || -> bool {
//|         return state == TR_LOC_DONE;
        return state_p.load(std::sync::atomic::Ordering::SeqCst) == TR_LOC_DONE as i32;
//|     };
    };
//|     EXPECT_TRUE(waitFor(test, MaxWaitMsec));
    ASSERT_TRUE!(waitFor__2(&mut test, MaxWaitMsec));
//|     EXPECT_EQ(TR_LOC_DONE, state);
    let state_now = state_p.load(std::sync::atomic::Ordering::SeqCst);

    EXPECT_EQ!(TR_LOC_DONE as i32, state_now);
//|
//|     // confirm the torrent is still complete after being moved
//|     blockingTorrentVerify(tor);
    this.blockingTorrentVerify(tor);
//|     EXPECT_EQ(0, tr_torrentStat(tor)->leftUntilDone);
    // SAFETY: tr_torrentStat returns the stat block of tor, which is valid while tor is alive.
    let tst = tor_stat(tor);
    EXPECT_EQ!(0, tst.leftUntilDone);
//|
//|     // confirm the files really got moved
//|     sync();
    SandboxedTest::sync();
//|     auto const n = tr_torrentFileCount(tor);
    let n = tr_torrentFileCount(torr(tor));
//|     for (tr_file_index_t i = 0; i < n; ++i)
//|     {
    { let mut i: tr_file_index_t = 0; while i < n {
//|         auto const expected = tr_pathbuf{ target_dir, '/', tr_torrentFile(tor, i).name };
        let expected = tr_pathbuf::from_parts(&[&target_dir, b"/", cs(tr_torrentFile(torr(tor), i).name).to_bytes()]);
//|         EXPECT_EQ(expected, tr_torrentFindFile(tor, i));
        // [deviation: move_test.001] tr_torrentFindFile returns Vec<u8> and path is tr_pathbuf; byte-slice comparison (&[u8] vs Vec<u8>) of the same bytes as upstream std::string
        EXPECT_EQ!(expected.sv(), tr_torrentFindFile(torr(tor), i));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     // cleanup
//|     tr_torrentRemove(tor, true, nullptr, nullptr);
    // SAFETY: tor is a live torrent of the test with no reference to it live across the call (the fn's contract)
    unsafe { tr_torrentRemove(tor, true, None, std::ptr::null_mut()) };
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
