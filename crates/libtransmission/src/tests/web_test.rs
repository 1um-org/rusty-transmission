use crate::*;
//@ upstream: tests/libtransmission/web-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <cstdlib> // std::abort()
// [no-equivalent: #include of C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/web.h>
use crate::web::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class WebTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     // A tr_web destructor asks its curl thread to stop and then joins it.
//|     // The request races the thread's decision to sleep, and roughly one
//|     // run in 1500 lands in the window where the request can be missed.
//|     // Keep this high enough that a stuck curl thread fails every run.
//|     static auto constexpr Reps = 10000;
impl WebTest {
    pub const Reps: i32 = 10000;
}
//|
//|     // How long the reps get before the test calls the curl thread stuck.
//|     // The slowest CI machines take thirty times longer than the fastest.
//|     // This only has to be short enough to beat ctest's own timeout.
//|     static auto constexpr StuckBudget = std::chrono::seconds{ 120 };
impl WebTest {
    pub const StuckBudget: seconds = seconds(120);
}
//|
//|     // Run func on a helper thread and end the process if it overruns.
//|     // A curl thread that never notices the shutdown request leaves the
//|     // helper blocked in join(), and that helper can't be cancelled.
//|     // Aborting turns a stalled CI job into a reported failure.
//|     // func counts the reps it finishes so that the message can tell a
//|     // stuck curl thread apart from a slow machine.
//|     template<typename Func>
//|     static void runWithinBudget(Func&& func)
//|     {
impl WebTest {
    // [deviation: web_test.001]
    pub fn runWithinBudget<Func: FnOnce(&std::sync::atomic::AtomicI32) + Send + 'static>(func: Func) {
//|         auto n_done = std::atomic<int>{};
        let n_done = std::sync::atomic::AtomicI32::new(0);
//|         auto promise = std::promise<void>{};
        let mut promise = shim::Promise::<()>::new();
//|         auto future = promise.get_future();
        let future = promise.get_future();
//|         auto thread = std::thread{ [&n_done, promise = std::move(promise), func = std::forward<Func>(func)]() mutable
//|                                    {
//|                                        func(n_done);
//|                                        promise.set_value();
//|                                    } };
        // SAFETY: n_done outlives the helper thread: it is joined below, or the process aborts first (as upstream)
        let captured = shim::AssertSend((&n_done as *const std::sync::atomic::AtomicI32, promise, func));
        let thread = std::thread::spawn(move || {
            let captured = captured;
            let (n_done_ptr, mut promise, func) = captured.0;
            // SAFETY: n_done lives in the caller's frame, which joins this thread before returning
            func(unsafe { &*n_done_ptr });
            promise.set_value(());
        });
//|
//|         if (future.wait_for(StuckBudget) == std::future_status::timeout)
//|         {
        if !future.wait_for(WebTest::StuckBudget) {
//|             std::cerr << "tr_web did not finish within " << StuckBudget.count() << " seconds (" << n_done.load()
//|                       << " reps done)\n";
            beprint!(
                "tr_web did not finish within {} seconds ({} reps done)\n",
                WebTest::StuckBudget.count(),
                n_done.load(std::sync::atomic::Ordering::SeqCst)
            );
//|             thread.detach();
            drop(thread);
//|             std::abort();
            std::process::abort();
//|         }
        }
//|
//|         thread.join();
        thread.join().unwrap();
//|     }
    }
}
//| };
pub struct WebTest {
    pub base: TransmissionTest,
}
impl Fixture for WebTest {
    fn __new() -> Self {
        WebTest { base: TransmissionTest }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
}
//|
//| TEST_F(WebTest, destroyWhileIdleDoesNotHang)
//| {
TEST_F!(WebTest, destroyWhileIdleDoesNotHang, |this| {
//|     runWithinBudget(
//|         [](std::atomic<int>& n_done)
//|         {
//|             auto mediator = tr_web::Mediator{};
            WebTest::runWithinBudget(|n_done: &std::sync::atomic::AtomicI32| {
                let mut mediator = tr_web__Mediator__Default; // [gap: default-constructed tr_web::Mediator (all methods defaulted); concrete type below]
//|
//|             for (auto i = 0; i < Reps; ++i)
//|             {
                { let mut i: i32 = 0; while i < WebTest::Reps {
//|                 auto const web = tr_web::create(mediator);
                    // [deviation: web_test.002]
                    let mut web = tr_web::create(&mut mediator);
//|                 EXPECT_TRUE(web->is_idle());
                    EXPECT_TRUE!(web.as_ref().unwrap().is_idle()); // [gap: EXPECT on a helper thread; shim failure list is thread-local]
//|                 ++n_done;
                    n_done.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
//|             }
                    i = i.wrapping_add(1); } }
//|         });
            });
//| }
});
//|
//| TEST_F(WebTest, startShutdownThenDestroyDoesNotHang)
//| {
TEST_F!(WebTest, startShutdownThenDestroyDoesNotHang, |this| {
//|     runWithinBudget(
//|         [](std::atomic<int>& n_done)
//|         {
//|             auto mediator = tr_web::Mediator{};
            WebTest::runWithinBudget(|n_done: &std::sync::atomic::AtomicI32| {
                let mut mediator = tr_web__Mediator__Default; // [gap: default-constructed tr_web::Mediator (all methods defaulted); concrete type below]
//|
//|             for (auto i = 0; i < Reps; ++i)
//|             {
                { let mut i: i32 = 0; while i < WebTest::Reps {
//|                 auto const web = tr_web::create(mediator);
                    // [deviation: web_test.002]
                    let mut web = tr_web::create(&mut mediator);
//|                 web->startShutdown(0ms);
                    web.as_mut().unwrap().startShutdown(milliseconds(0));
//|                 ++n_done;
                    n_done.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
//|             }
                    i = i.wrapping_add(1); } }
//|         });
            });
//| }
});
//|
//| TEST_F(WebTest, destroyWithTaskInFlightDoesNotHang)
//| {
TEST_F!(WebTest, destroyWithTaskInFlightDoesNotHang, |this| {
//|     // A tr_web with work in flight takes the other path out of the loop,
//|     // where the curl thread cancels the task instead of waiting for one.
//|     runWithinBudget(
//|         [](std::atomic<int>& n_done)
//|         {
//|             auto mediator = tr_web::Mediator{};
            WebTest::runWithinBudget(|n_done: &std::sync::atomic::AtomicI32| {
                let mut mediator = tr_web__Mediator__Default; // [gap: default-constructed tr_web::Mediator (all methods defaulted); concrete type below]
//|             auto const web = tr_web::create(mediator);
                // [deviation: web_test.002]
                    let mut web = tr_web::create(&mut mediator);
//|
//|             // TEST-NET-1 (RFC 5737) has no route, so this fetch is still
//|             // in flight when the tr_web is destroyed.
//|             web->fetch({ "http://192.0.2.1/"sv, [](tr_web::FetchResponse const&) {}, nullptr, 60s });
                web.as_mut().unwrap().fetch(tr_web__FetchOptions::new(
                    sv!("http://192.0.2.1/"),
                    Box::new(|_: &tr_web__FetchResponse| {}),
                    std::ptr::null_mut(),
                    seconds(60),
                ));
//|             ++n_done;
                n_done.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
//|         });
            });
//| }
});
// [gap: default-constructed tr_web::Mediator; the upstream interface has only defaulted virtuals, so a unit struct implements it]
pub struct tr_web__Mediator__Default;
impl tr_web__Mediator for tr_web__Mediator__Default {}
