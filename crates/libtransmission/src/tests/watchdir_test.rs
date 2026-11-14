use crate::*;
//@ upstream: tests/libtransmission/watchdir-test.cc
//| // This file Copyright (C) 2015-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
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
// [no-equivalent: Windows header; inactive on this target (R4.27)]
//| #include <ws2tcpip.h>
// [no-equivalent: Windows header; inactive on this target (R4.27)]
//| #else
//| #include <sys/time.h> // timeval
use libc;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
// [no-equivalent: replaced library libevent]
use tr_libevent_sys::*;
//|
//| #define LIBTRANSMISSION_WATCHDIR_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include <libtransmission/file.h>
use crate::file::*;
//| #include <libtransmission/timer.h>
use crate::timer::*;
//| #include <libtransmission/timer-ev.h>
use crate::timer_ev::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//| #include <libtransmission/utils.h>
use crate::utils::*;
//| #include <libtransmission/watchdir.h>
use crate::watchdir::*;
//| #include <libtransmission/watchdir-base.h>
use crate::watchdir_base::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
// [gap: names used from gtest and the C++ std headers above come from the shim]
use crate::shim::gtest::*;
use crate::shim::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| static auto constexpr GenericRescanInterval = 100ms;
const GenericRescanInterval: milliseconds = milliseconds(100);
//| static auto constexpr RetryDuration = 100ms;
const RetryDuration: milliseconds = milliseconds(100);
//|
//| // should be at least 2x the watchdir-generic size to ensure that
//| // we have time to pump all events at least once in processEvents()
//| static auto constexpr ProcessEventsTimeout = 300ms;
const ProcessEventsTimeout: milliseconds = milliseconds(300);
//| static_assert(ProcessEventsTimeout > GenericRescanInterval);
const _: () = assert!(ProcessEventsTimeout.count() > GenericRescanInterval.count());
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
//|
//| enum class WatchMode : uint8_t
//| {
//|     NATIVE,
impl WatchMode {
    pub const NATIVE: WatchMode = WatchMode(0);
}
//|     GENERIC
impl WatchMode {
    pub const GENERIC: WatchMode = WatchMode(1);
}
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WatchMode(pub u8);
//|
//| class WatchDirTest
//|     : public SandboxedTest
//|     , public ::testing::WithParamInterface<WatchMode>
//| {
//| private:
// [no-equivalent: access specifier]
//|     std::shared_ptr<struct event_base> ev_base_;
// [no-equivalent: field; see struct WatchDirTest below]
//|     std::unique_ptr<libtransmission::TimerMaker> timer_maker_;
// [no-equivalent: field; see struct WatchDirTest below]
//|
//| protected:
// [no-equivalent: access specifier]
//|     void SetUp() override
//|     {
impl WatchDirTest {
    pub fn SetUp(&mut self) {
//|         SandboxedTest::SetUp();
        self.base.SetUp();
//|         ev_base_.reset(event_base_new(), event_base_free);
        // SAFETY: event_base_new() takes no pointer arguments.
        // [deviation: watchdir_test.001]
        self.ev_base_ = Some(std::sync::Arc::new(EvBaseOwner(unsafe { event_base_new() }))); // [gap: shared_ptr with custom deleter event_base_free]
//|         timer_maker_ = std::make_unique<libtransmission::EvTimerMaker>(ev_base_.get());
        self.timer_maker_ = Some(Box::new(EvTimerMaker::new(self.ev_base_.as_ref().unwrap().get())));
//|         Watchdir::set_generic_rescan_interval(GenericRescanInterval);
        <dyn Watchdir>::set_generic_rescan_interval(GenericRescanInterval);
//|     }
    }
}
//|
//|     void TearDown() override
//|     {
impl WatchDirTest {
    pub fn TearDown(&mut self) {
//|         ev_base_.reset();
        self.ev_base_ = None;
//|
//|         SandboxedTest::TearDown();
        self.base.TearDown();
//|     }
    }
}
//|
//|     auto createWatchDir(std::string_view path, Watchdir::Callback callback)
//|     {
impl WatchDirTest {
    pub fn createWatchDir(&mut self, path: &[u8], callback: Watchdir__Callback) -> Option<Box<dyn Watchdir>> {
//|         auto const force_generic = GetParam() == WatchMode::GENERIC;
        let force_generic = *self.GetParam() == WatchMode::GENERIC;
//|         auto watchdir = force_generic ?
//|             Watchdir::create_generic(path, std::move(callback), *timer_maker_, GenericRescanInterval) :
//|             Watchdir::create(path, std::move(callback), *timer_maker_, ev_base_.get());
        let watchdir = if force_generic {
            <dyn Watchdir>::create_generic(path, callback, self.timer_maker_.as_deref_mut().unwrap(), GenericRescanInterval)
        } else {
            <dyn Watchdir>::create(path, callback, self.timer_maker_.as_deref_mut().unwrap(), self.ev_base_.as_ref().unwrap().get())
        };
//|
//|         if (auto* const base_watchdir = dynamic_cast<impl::BaseWatchdir*>(watchdir.get()); base_watchdir != nullptr)
//|         {
        let mut watchdir = watchdir;
        // [gap: dynamic_cast to impl::BaseWatchdir via as_any_mut on the Watchdir trait object]
        // [deviation: watchdir_test.002]
        if let Some(base_watchdir) = watchdir.as_mut().and_then(|w| base_watchdir_of(&mut **w)) {
//|             base_watchdir->setRetryDuration(RetryDuration);
            base_watchdir.setRetryDuration(RetryDuration);
//|         }
        }
//|
//|         return watchdir;
        return watchdir;
//|     }
    }
}
//|
//|     static void createFile(std::string_view dirname, std::string_view basename, std::string_view contents = ""sv)
//|     {
impl WatchDirTest {
    pub fn createFile(dirname: &[u8], basename: &[u8], contents: &[u8]) {
//|         createFileWithContents(tr_pathbuf{ dirname, '/', basename }, contents);
        // [deviation: watchdir_test.003]
        let path = tr_pathbuf::new__2((&dirname, &b'/', &basename));
        SandboxedTest::createFileWithContents__2(path.as_ref(), contents);
//|     }
    }
}
//|
//|     static std::string createDir(std::string_view dirname, std::string_view basename)
//|     {
impl WatchDirTest {
    pub fn createDir(dirname: &[u8], basename: &[u8]) -> Vec<u8> {
//|         auto path = fmt::format("{:s}/{:s}", dirname, basename);
        let path = format!("{}/{}", B(dirname), B(basename)).into_bytes();
//|         tr_sys_dir_create(path, 0, 0700);
        tr_sys_dir_create__2(&path, 0, 0o700, None);
//|         return path;
        return path;
//|     }
    }
}
//|
//|     void processEvents(std::chrono::milliseconds wait_interval = ProcessEventsTimeout)
//|     {
impl WatchDirTest {
    pub fn processEvents(&mut self, mut wait_interval: milliseconds) {
//|         auto tv = timeval{};
        let mut tv = libc::timeval { tv_sec: 0, tv_usec: 0 };
//|         auto const seconds = std::chrono::duration_cast<std::chrono::seconds>(wait_interval);
        // [deviation: watchdir_test.004]
        let seconds__v = duration_cast::<seconds>(wait_interval);
//|         tv.tv_sec = static_cast<decltype(tv.tv_sec)>(seconds.count());
        tv.tv_sec = seconds__v.count() as _;
//|
//|         wait_interval -= seconds;
        // [deviation: watchdir_test.004]
        wait_interval -= milliseconds::from(seconds__v);
//|         auto const usec = std::chrono::duration_cast<std::chrono::microseconds>(wait_interval);
        let usec = duration_cast::<microseconds>(wait_interval);
//|         tv.tv_usec = static_cast<decltype(tv.tv_usec)>(usec.count());
        tv.tv_usec = usec.count() as _;
//|
//|         event_base_loopexit(ev_base_.get(), &tv);
        // SAFETY: ev_base_ is a live event_base owned by this fixture, as in upstream; libc::timeval and the bindgen timeval have the same layout.
        unsafe { event_base_loopexit(self.ev_base_.as_ref().unwrap().get(), &tv as *const libc::timeval as *const tr_libevent_sys::timeval) };
//|         event_base_dispatch(ev_base_.get());
        // SAFETY: as above.
        unsafe { event_base_dispatch(self.ev_base_.as_ref().unwrap().get()) };
//|     }
    }
}
//| };
pub struct WatchDirTest {
    pub base: SandboxedTest,
    pub param: WatchMode,
    ev_base_: Option<std::sync::Arc<EvBaseOwner>>,
    timer_maker_: Option<Box<dyn TimerMaker>>,
}
// [deviation: watchdir_test.001]
pub struct EvBaseOwner(*mut event_base);
impl EvBaseOwner {
    pub fn get(&self) -> *mut event_base {
        self.0
    }
}
impl Drop for EvBaseOwner {
    fn drop(&mut self) {
        // SAFETY: the pointer came from event_base_new() and is freed exactly once, by the last owner (event_base_free deleter).
        unsafe { event_base_free(self.0) };
    }
}
// [deviation: watchdir_test.002]
fn base_watchdir_of(w: &mut dyn Watchdir) -> Option<&mut crate::watchdir_base::r#impl::BaseWatchdir> {
    // SAFETY: every Watchdir implementation (GenericWatchdir, INotifyWatchdir) is #[repr(C)] with a `Box<BaseWatchdir>` as its first field, so the data pointer addresses that box; stands in for dynamic_cast<impl::BaseWatchdir*>.
    let b = unsafe { &mut *(w as *mut dyn Watchdir as *mut Box<crate::watchdir_base::r#impl::BaseWatchdir>) };
    Some(&mut **b)
}
// [deviation: watchdir_test.005]
impl WithParam<WatchMode> for WatchDirTest {
    fn GetParam(&self) -> &WatchMode {
        &self.param
    }
    fn set_param(&mut self, p: WatchMode) {
        self.param = p;
    }
}
impl Fixture for WatchDirTest {
    fn __new() -> Self {
        WatchDirTest { base: SandboxedTest::__new(), param: WatchMode::NATIVE, ev_base_: None, timer_maker_: None }
    }
    fn SetUpTestSuite() {
        SandboxedTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        WatchDirTest::SetUp(self)
    }
    fn TearDown(&mut self) {
        WatchDirTest::TearDown(self)
    }
}
//|
//| TEST_P(WatchDirTest, construct)
//| {
TEST_P!(WatchDirTest, construct, |this| {
//|     auto const path = sandboxDir();
    let path = this.base.sandboxDir();
//|
//|     auto callback = [](std::string_view /*dirname*/, std::string_view /*basename*/)
//|     {
//|         return Watchdir::Action::Done;
//|     };
    let callback = |_dirname: &[u8], _basename: &[u8]| Watchdir__Action::Done;
//|     auto watchdir = createWatchDir(path, callback);
    let watchdir = this.createWatchDir(&path, Box::new(callback));
//|     EXPECT_TRUE(watchdir);
    EXPECT_TRUE!(watchdir.is_some());
//|     EXPECT_EQ(path, watchdir->dirname());
    EXPECT_EQ!(path, watchdir.as_ref().unwrap().dirname());
//|
//|     processEvents();
    this.processEvents(ProcessEventsTimeout);
//| }
});
//|
//| TEST_P(WatchDirTest, initialScan)
//| {
TEST_P!(WatchDirTest, initialScan, |this| {
//|     auto const path = sandboxDir();
    let path = this.base.sandboxDir();
//|
//|     // setup: start with an empty directory.
//|     // this block confirms that it's empty
//|     {
    {
//|         auto called = false;
        let mut called = false;
//|         auto callback = [&called](std::string_view /*dirname*/, std::string_view /*basename*/)
//|         {
//|             called = true;
//|             return Watchdir::Action::Done;
//|         };
        let called__p: *mut bool = &mut called;
        let callback = move |_dirname: &[u8], _basename: &[u8]| {
            // SAFETY: called outlives every call of the closure, as in upstream
            unsafe { *called__p = true; }
            Watchdir__Action::Done
        };
//|         auto watchdir = createWatchDir(path, callback);
        let watchdir = this.createWatchDir(&path, Box::new(callback));
//|         EXPECT_TRUE(watchdir);
        EXPECT_TRUE!(watchdir.is_some());
//|         processEvents();
        this.processEvents(ProcessEventsTimeout);
//|         EXPECT_FALSE(called);
        EXPECT_FALSE!(called);
//|     }
    }
//|
//|     // add a file
//|     auto const base_name = "test.txt"sv;
    let base_name = sv!("test.txt");
//|     createFile(path, base_name);
    WatchDirTest::createFile(&path, base_name, sv!(""));
//|
//|     // confirm that a wd will pick up the file that
//|     // was created before the wd was instantiated
//|     {
    {
//|         auto names = std::set<std::string>{};
        let mut names = std::collections::BTreeSet::<Vec<u8>>::new();
//|         auto callback = [&names](std::string_view /*dirname*/, std::string_view basename)
//|         {
//|             names.insert(std::string{ basename });
//|             return Watchdir::Action::Done;
//|         };
        let names__p: *mut std::collections::BTreeSet<Vec<u8>> = &mut names;
        let callback = move |_dirname: &[u8], basename: &[u8]| {
            // SAFETY: names outlives every call of the closure, as in upstream
            unsafe { (*names__p).insert(basename.to_vec()); }
            Watchdir__Action::Done
        };
//|         auto watchdir = createWatchDir(path, callback);
        let watchdir = this.createWatchDir(&path, Box::new(callback));
//|         EXPECT_TRUE(watchdir);
        EXPECT_TRUE!(watchdir.is_some());
//|         processEvents();
        this.processEvents(ProcessEventsTimeout);
//|         EXPECT_EQ(1U, std::size(names));
        EXPECT_EQ!(1usize, names.len());
//|         EXPECT_EQ(base_name, *names.begin());
        EXPECT_EQ!(base_name, names.iter().next().unwrap().as_slice());
//|     }
    }
//| }
});
//|
//| TEST_P(WatchDirTest, watch)
//| {
TEST_P!(WatchDirTest, watch, |this| {
//|     auto const dirname = sandboxDir();
    let dirname = this.base.sandboxDir();
//|
//|     // create a new watchdir and confirm it's empty
//|     auto names = std::vector<std::string>{};
    let mut names: Vec<Vec<u8>> = Vec::new();
//|     auto callback = [&names](std::string_view /*dirname*/, std::string_view basename)
//|     {
//|         names.emplace_back(basename);
//|         return Watchdir::Action::Done;
//|     };
    let names__p: *mut Vec<Vec<u8>> = &mut names;
    let callback = move |_dirname: &[u8], basename: &[u8]| {
        // SAFETY: names outlives every call of the closure, as in upstream
        unsafe { (*names__p).push(basename.to_vec()); }
        Watchdir__Action::Done
    };
//|     auto watchdir = createWatchDir(dirname, callback);
    let watchdir = this.createWatchDir(&dirname, Box::new(callback));
//|     processEvents();
    this.processEvents(ProcessEventsTimeout);
//|     EXPECT_TRUE(watchdir);
    EXPECT_TRUE!(watchdir.is_some());
//|     EXPECT_TRUE(std::empty(names));
    EXPECT_TRUE!(names.is_empty());
//|
//|     // test that a new file in an empty directory shows up
//|     auto const file1 = "test1"sv;
    let file1 = sv!("test1");
//|     createFile(dirname, file1);
    WatchDirTest::createFile(&dirname, file1, sv!(""));
//|     processEvents();
    this.processEvents(ProcessEventsTimeout);
//|     EXPECT_EQ(1U, std::size(names));
    EXPECT_EQ!(1usize, names.len());
//|     if (!std::empty(names))
//|     {
    if !names.is_empty() {
//|         EXPECT_EQ(file1, names.front());
        EXPECT_EQ!(file1, names.first().unwrap().as_slice());
//|     }
    }
//|
//|     // test that a new file in a nonempty directory shows up
//|     names.clear();
    names.clear();
//|     auto const file2 = "test2"sv;
    let file2 = sv!("test2");
//|     createFile(dirname, file2);
    WatchDirTest::createFile(&dirname, file2, sv!(""));
//|     processEvents();
    this.processEvents(ProcessEventsTimeout);
//|     processEvents();
    this.processEvents(ProcessEventsTimeout);
//|     EXPECT_EQ(1U, std::size(names));
    EXPECT_EQ!(1usize, names.len());
//|     if (!std::empty(names))
//|     {
    if !names.is_empty() {
//|         EXPECT_EQ(file2, names.front());
        EXPECT_EQ!(file2, names.first().unwrap().as_slice());
//|     }
    }
//|
//|     // test that folders don't trigger the callback
//|     names.clear();
    names.clear();
//|     createDir(dirname, "test3"sv);
    WatchDirTest::createDir(&dirname, sv!("test3"));
//|     processEvents();
    this.processEvents(ProcessEventsTimeout);
//|     EXPECT_TRUE(std::empty(names));
    EXPECT_TRUE!(names.is_empty());
//| }
});
//|
//| // TODO(ckerr): flaky test should be fixed instead of disabled
//| TEST_P(WatchDirTest, DISABLED_retry)
//| {
TEST_P!(#[ignore] WatchDirTest, DISABLED_retry, |this| {
//|     auto const path = sandboxDir();
    let path = this.base.sandboxDir();
//|
//|     // test setup:
//|     // Start watching the test directory.
//|     // Create a file and return 'retry' back to the watchdir code from our callback.
//|     // This should cause the wd to wait a bit and try again.
//|     auto names = std::vector<std::string>{};
    let mut names: Vec<Vec<u8>> = Vec::new();
//|     auto callback = [&names](std::string_view /*dirname*/, std::string_view basename)
//|     {
//|         names.emplace_back(basename);
//|         return Watchdir::Action::Retry;
//|     };
    let names__p: *mut Vec<Vec<u8>> = &mut names;
    let callback = move |_dirname: &[u8], basename: &[u8]| {
        // SAFETY: names outlives every call of the closure, as in upstream
        unsafe { (*names__p).push(basename.to_vec()); }
        Watchdir__Action::Retry
    };
//|     auto watchdir = createWatchDir(path, callback);
    let mut watchdir = this.createWatchDir(&path, Box::new(callback));
//|     auto constexpr FastRetryWaitTime = 20ms;
    let FastRetryWaitTime: milliseconds = milliseconds(20);
//|     auto constexpr SlowRetryWaitTime = 200ms;
    let SlowRetryWaitTime: milliseconds = milliseconds(200);
//|     auto* const base_watchdir = dynamic_cast<impl::BaseWatchdir*>(watchdir.get());
    // [gap: dynamic_cast to impl::BaseWatchdir via as_any_mut on the Watchdir trait object]
    // [deviation: watchdir_test.002]
    let base_watchdir = base_watchdir_of(&mut **watchdir.as_mut().unwrap());
//|     ASSERT_TRUE(base_watchdir != nullptr);
    ASSERT_TRUE!(base_watchdir.is_some());
//|     base_watchdir->setRetryDuration(FastRetryWaitTime);
    base_watchdir.unwrap().setRetryDuration(FastRetryWaitTime);
//|
//|     processEvents(SlowRetryWaitTime);
    this.processEvents(SlowRetryWaitTime);
//|     EXPECT_EQ(0U, std::size(names));
    EXPECT_EQ!(0usize, names.len());
//|
//|     auto const test_file = "test.txt"sv;
    let test_file = sv!("test.txt");
//|     createFile(path, test_file);
    WatchDirTest::createFile(&path, test_file, sv!(""));
//|     processEvents(SlowRetryWaitTime);
    this.processEvents(SlowRetryWaitTime);
//|     EXPECT_LE(2U, std::size(names));
    EXPECT_LE!(2usize, names.len());
//|     for (auto const& name : names)
//|     {
    for name in names.iter() {
//|         EXPECT_EQ(test_file, name);
        EXPECT_EQ!(test_file, name.as_slice());
//|     }
    }
//| }
});
//|
//| INSTANTIATE_TEST_SUITE_P( //
//|     WatchDir,
//|     WatchDirTest,
//|     ::testing::Values( //
//|         WatchMode::NATIVE,
//|         WatchMode::GENERIC));
INSTANTIATE_TEST_SUITE_P!(
    WatchDir,
    WatchDirTest,
    [construct, initialScan, watch, DISABLED_retry],
    [WatchMode::NATIVE, WatchMode::GENERIC]
);
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
