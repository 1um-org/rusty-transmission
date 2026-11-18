use crate::*;
//@ upstream: tests/libtransmission/timer-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::time::*;
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//|
//| #include <event2/event.h>
// [no-equivalent: replaced library libevent]
use tr_libevent_sys::*;
//|
//| #include <libtransmission/timer.h>
use crate::timer::*;
//| #include <libtransmission/timer-ev.h>
use crate::timer_ev::*;
//| #include <libtransmission/utils-ev.h>
use crate::utils_ev::*;
use crate::utils_ev::evhelpers;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| class TimerTest : public TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     // setup + teardown to manage an event_base
//|
//|     void SetUp() override
//|     {
impl TimerTest {
    pub fn SetUp(&mut self) {
//|         ::testing::Test::SetUp();
        self.base.SetUp();
//|         evbase_.reset(event_base_new());
        // SAFETY: event_base_new() takes no pointer arguments. The fresh event is owned by nothing else, so the handle may take it over (EvOwned contract).
        self.evbase_ = unsafe { evhelpers::evbase_unique_ptr::new(event_base_new()) }; // [gap: evbase_unique_ptr constructor name is set by the utils-ev translation]
//|     }
    }
}
//|
//|     void TearDown() override
//|     {
impl TimerTest {
    pub fn TearDown(&mut self) {
//|         evbase_.reset();
        self.evbase_.clear(); // [gap: evbase_unique_ptr null value; reset() drops the old base]
//|         ::testing::Test::TearDown();
        self.base.TearDown();
//|     }
    }
}
//|
//|     static auto constexpr AsMSec = [](auto val)
//|     {
// [gap: generic lambda (auto parameter) in a static member; translated as a generic associated fn]
impl TimerTest {
    pub fn AsMSec(val: impl ChronoDuration) -> milliseconds {
//|         return std::chrono::duration_cast<std::chrono::milliseconds>(val);
        return duration_cast::<milliseconds>(val);
//|     };
    }
}
//|
//|     void sleepMsec(std::chrono::milliseconds msec)
//|     {
impl TimerTest {
    pub fn sleepMsec(&mut self, msec: milliseconds) {
//|         EXPECT_FALSE(waitFor(evbase_.get(), []() { return false; }, msec));
        EXPECT_FALSE!(waitFor__3(self.evbase_.get(), &mut || false, msec));
//|     }
    }
}
//|
//|     static void expectTime(
//|         std::chrono::milliseconds expected,
//|         std::chrono::milliseconds actual,
//|         std::chrono::milliseconds allowed_deviation)
//|     {
impl TimerTest {
    pub fn expectTime(expected: milliseconds, actual: milliseconds, allowed_deviation: milliseconds) {
//|         auto const lower_bound = expected - allowed_deviation;
        let lower_bound = expected - allowed_deviation;
//|         EXPECT_LT(lower_bound, actual) << "lower_bound:" << lower_bound.count() << " actual:" << actual.count();
        EXPECT_LT!(lower_bound, actual; "lower_bound:", lower_bound.count(), " actual:", actual.count());
//|
//|         auto const upper_bound = expected + allowed_deviation;
        let upper_bound = expected + allowed_deviation;
//|         EXPECT_LT(actual, upper_bound) << "actual:" << actual.count() << " upper_bound:" << upper_bound.count();
        EXPECT_LT!(actual, upper_bound; "actual:", actual.count(), " upper_bound:", upper_bound.count());
//|     }
    }
}
//|
//|     // This checks that `actual` is in the bounds of [expected/2 ... expected*1.5]
//|     // to confirm that the timer didn't kick too close to the previous or next interval.
//|     static void expectInterval(std::chrono::milliseconds expected, std::chrono::milliseconds actual)
//|     {
impl TimerTest {
    pub fn expectInterval(expected: milliseconds, actual: milliseconds) {
//|         expectTime(expected, actual, expected / 2);
        TimerTest::expectTime(expected, actual, expected / 2);
//|     }
    }
}
//|
//|     [[nodiscard]] static auto currentTime()
//|     {
impl TimerTest {
    pub fn currentTime() -> time_point<steady_clock> {
//|         return std::chrono::steady_clock::now();
        return steady_clock::now();
//|     }
    }
}
//|
//|     evhelpers::evbase_unique_ptr evbase_;
// [no-equivalent: field; see struct TimerTest below]
//| };
pub struct TimerTest {
    pub base: TransmissionTest,
    pub evbase_: evhelpers::evbase_unique_ptr,
}
impl Fixture for TimerTest {
    fn __new() -> Self {
        TimerTest { base: TransmissionTest, evbase_: evhelpers::evbase_unique_ptr::default() }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
    fn SetUp(&mut self) {
        TimerTest::SetUp(self)
    }
    fn TearDown(&mut self) {
        TimerTest::TearDown(self)
    }
}
//|
//| TEST_F(TimerTest, canInstantiate)
//| {
TEST_F!(TimerTest, canInstantiate, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//| }
});
//|
//| TEST_F(TimerTest, singleShotCallsCallback)
//| {
TEST_F!(TimerTest, singleShotCallsCallback, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto called = false;
    let mut called = false;
//|     auto callback = [&called]()
//|     {
//|         called = true;
//|     };
    let called__p: *mut bool = &mut called;
    let callback = move || {
        // SAFETY: called outlives every call of the closure, as in upstream
        unsafe { *called__p = true; }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     static auto constexpr Interval = 100ms;
    const Interval: milliseconds = milliseconds(100);
//|     timer->start_single_shot(Interval);
    timer.as_mut().unwrap().start_single_shot(Interval);
//|
//|     waitFor(evbase_.get(), [&called] { return called; });
    waitFor__3(this.evbase_.get(), &mut || called, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     EXPECT_TRUE(called);
    EXPECT_TRUE!(called);
//| }
});
//|
//| TEST_F(TimerTest, repeatingCallsCallback)
//| {
TEST_F!(TimerTest, repeatingCallsCallback, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto called = false;
    let mut called = false;
//|     auto callback = [&called]()
//|     {
//|         called = true;
//|     };
    let called__p: *mut bool = &mut called;
    let callback = move || {
        // SAFETY: called outlives every call of the closure, as in upstream
        unsafe { *called__p = true; }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     static auto constexpr Interval = 100ms;
    const Interval: milliseconds = milliseconds(100);
//|     timer->start_repeating(Interval);
    timer.as_mut().unwrap().start_repeating(Interval);
//|
//|     waitFor(evbase_.get(), [&called] { return called; });
    waitFor__3(this.evbase_.get(), &mut || called, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     EXPECT_TRUE(called);
    EXPECT_TRUE!(called);
//| }
});
//|
//| TEST_F(TimerTest, singleShotHonorsInterval)
//| {
TEST_F!(TimerTest, singleShotHonorsInterval, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto called = false;
    let mut called = false;
//|     auto callback = [&called]()
//|     {
//|         called = true;
//|     };
    let called__p: *mut bool = &mut called;
    let callback = move || {
        // SAFETY: called outlives every call of the closure, as in upstream
        unsafe { *called__p = true; }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     // run a single-shot timer
//|     auto const begin_time = currentTime();
    let begin_time = TimerTest::currentTime();
//|     static auto constexpr Interval = 100ms;
    const Interval: milliseconds = milliseconds(100);
//|     timer->start_single_shot(Interval);
    timer.as_mut().unwrap().start_single_shot(Interval);
//|     EXPECT_FALSE(timer->is_repeating());
    EXPECT_FALSE!(timer.as_ref().unwrap().is_repeating());
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     waitFor(evbase_.get(), [&called] { return called; });
    waitFor__3(this.evbase_.get(), &mut || called, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     auto const end_time = currentTime();
    let end_time = TimerTest::currentTime();
//|
//|     // confirm that it kicked at the right interval
//|     EXPECT_TRUE(called);
    EXPECT_TRUE!(called);
//|     expectInterval(Interval, AsMSec(end_time - begin_time));
    TimerTest::expectInterval(Interval, TimerTest::AsMSec(end_time - begin_time));
//| }
});
//|
//| TEST_F(TimerTest, repeatingHonorsInterval)
//| {
TEST_F!(TimerTest, repeatingHonorsInterval, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     // start a repeating timer
//|     auto const begin_time = currentTime();
    let begin_time = TimerTest::currentTime();
//|     static auto constexpr Interval = 100ms;
    const Interval: milliseconds = milliseconds(100);
//|     static auto constexpr DesiredLoops = 3;
    const DesiredLoops: i32 = 3;
//|     timer->start_repeating(Interval);
    timer.as_mut().unwrap().start_repeating(Interval);
//|     EXPECT_TRUE(timer->is_repeating());
    EXPECT_TRUE!(timer.as_ref().unwrap().is_repeating());
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     waitFor(evbase_.get(), [&n_calls] { return n_calls >= DesiredLoops; });
    waitFor__3(this.evbase_.get(), &mut || n_calls >= DesiredLoops as usize, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     auto const end_time = currentTime();
    let end_time = TimerTest::currentTime();
//|
//|     // confirm that it kicked the right number of times
//|     expectInterval(Interval * DesiredLoops, AsMSec(end_time - begin_time));
    TimerTest::expectInterval(Interval * (DesiredLoops as i64), TimerTest::AsMSec(end_time - begin_time));
//|     EXPECT_EQ(DesiredLoops, n_calls);
    EXPECT_EQ!(DesiredLoops as usize, n_calls);
//| }
});
//|
//| // TODO(ckerr): flaky test should be fixed instead of disabled
//| TEST_F(TimerTest, DISABLED_restartWithDifferentInterval)
//| {
TEST_F!(TimerTest, DISABLED_restartWithDifferentInterval, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     auto const test = [this, &n_calls, &timer](auto interval)
//|     {
// [gap: generic lambda (auto parameter); translated with milliseconds parameter]
    let timer__p: *mut Option<Box<dyn Timer>> = &mut timer;
    let test = |interval: milliseconds| {
//|         auto const next = n_calls + 1;
        let next = n_calls.wrapping_add(1);
//|         auto const begin_time = currentTime();
        let begin_time = TimerTest::currentTime();
//|         timer->start_single_shot(interval);
        // SAFETY: timer outlives every call of the closure, as in upstream
        unsafe { (*timer__p).as_mut().unwrap().start_single_shot(interval) };
//|         waitFor(evbase_.get(), [&n_calls, next]() { return n_calls >= next; });
        waitFor__3(this.evbase_.get(), &mut || n_calls >= next, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|         auto const end_time = currentTime();
        let end_time = TimerTest::currentTime();
//|
//|         expectInterval(interval, AsMSec(end_time - begin_time));
        TimerTest::expectInterval(interval, TimerTest::AsMSec(end_time - begin_time));
//|     };
    };
//|
//|     test(200ms);
    test(milliseconds(200));
//|     test(400ms);
    test(milliseconds(400));
//|     test(200ms);
    test(milliseconds(200));
//| }
});
//|
//| // TODO(ckerr): flaky test should be fixed instead of disabled
//| TEST_F(TimerTest, DISABLED_restartWithSameInterval)
//| {
TEST_F!(TimerTest, DISABLED_restartWithSameInterval, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     auto const test = [this, &n_calls, &timer](auto interval)
//|     {
// [gap: generic lambda (auto parameter); translated with milliseconds parameter]
    let timer__p: *mut Option<Box<dyn Timer>> = &mut timer;
    let test = |interval: milliseconds| {
//|         auto const next = n_calls + 1;
        let next = n_calls.wrapping_add(1);
//|         auto const begin_time = currentTime();
        let begin_time = TimerTest::currentTime();
//|         timer->start_single_shot(interval);
        // SAFETY: timer outlives every call of the closure, as in upstream
        unsafe { (*timer__p).as_mut().unwrap().start_single_shot(interval) };
//|         waitFor(evbase_.get(), [&n_calls, next]() { return n_calls >= next; });
        waitFor__3(this.evbase_.get(), &mut || n_calls >= next, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|         auto const end_time = currentTime();
        let end_time = TimerTest::currentTime();
//|
//|         expectInterval(interval, AsMSec(end_time - begin_time));
        TimerTest::expectInterval(interval, TimerTest::AsMSec(end_time - begin_time));
//|     };
    };
//|
//|     test(timer->interval());
    test(timer.as_ref().unwrap().interval());
//|     test(timer->interval());
    test(timer.as_ref().unwrap().interval());
//|     test(timer->interval());
    test(timer.as_ref().unwrap().interval());
//| }
});
//|
//| // TODO(ckerr): flaky test should be fixed instead of disabled
//| TEST_F(TimerTest, DISABLED_repeatingThenSingleShot)
//| {
TEST_F!(#[ignore] TimerTest, DISABLED_repeatingThenSingleShot, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     // start a repeating timer and confirm that it's running
//|     auto begin_time = currentTime();
    let mut begin_time = TimerTest::currentTime();
//|     static auto constexpr RepeatingInterval = 100ms;
    const RepeatingInterval: milliseconds = milliseconds(100);
//|     static auto constexpr DesiredLoops = 2;
    const DesiredLoops: i32 = 2;
//|     timer->start_repeating(RepeatingInterval);
    timer.as_mut().unwrap().start_repeating(RepeatingInterval);
//|     EXPECT_EQ(RepeatingInterval, timer->interval());
    EXPECT_EQ!(RepeatingInterval, timer.as_ref().unwrap().interval());
//|     EXPECT_TRUE(timer->is_repeating());
    EXPECT_TRUE!(timer.as_ref().unwrap().is_repeating());
//|     waitFor(evbase_.get(), [&n_calls]() { return n_calls >= DesiredLoops; });
    waitFor__3(this.evbase_.get(), &mut || n_calls >= DesiredLoops as usize, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     auto end_time = currentTime();
    let mut end_time = TimerTest::currentTime();
//|     expectTime(RepeatingInterval * DesiredLoops, AsMSec(end_time - begin_time), RepeatingInterval / 2);
    TimerTest::expectTime(RepeatingInterval * (DesiredLoops as i64), TimerTest::AsMSec(end_time - begin_time), RepeatingInterval / 2);
//|
//|     // now restart it as a single shot
//|     auto const baseline = n_calls;
    let baseline = n_calls;
//|     begin_time = currentTime();
    begin_time = TimerTest::currentTime();
//|     static auto constexpr SingleShotInterval = 200ms;
    const SingleShotInterval: milliseconds = milliseconds(200);
//|     timer->start_single_shot(SingleShotInterval);
    timer.as_mut().unwrap().start_single_shot(SingleShotInterval);
//|     EXPECT_EQ(SingleShotInterval, timer->interval());
    EXPECT_EQ!(SingleShotInterval, timer.as_ref().unwrap().interval());
//|     EXPECT_FALSE(timer->is_repeating());
    EXPECT_FALSE!(timer.as_ref().unwrap().is_repeating());
//|     waitFor(evbase_.get(), [&n_calls]() { return n_calls >= DesiredLoops + 1; });
    waitFor__3(this.evbase_.get(), &mut || n_calls >= (DesiredLoops + 1) as usize, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     end_time = currentTime();
    end_time = TimerTest::currentTime();
//|
//|     // confirm that the single shot interval was honored
//|     expectInterval(SingleShotInterval, AsMSec(end_time - begin_time));
    TimerTest::expectInterval(SingleShotInterval, TimerTest::AsMSec(end_time - begin_time));
//|
//|     // confirm that the timer only kicks once, since it was converted into single-shot
//|     sleepMsec(SingleShotInterval * 3);
    this.sleepMsec(SingleShotInterval * 3);
//|     EXPECT_EQ(baseline + 1, n_calls);
    EXPECT_EQ!(baseline.wrapping_add(1), n_calls);
//| }
});
//|
//| // TODO(ckerr): flaky test should be fixed instead of disabled
//| TEST_F(TimerTest, DISABLED_singleShotStop)
//| {
TEST_F!(#[ignore] TimerTest, DISABLED_singleShotStop, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     // start a single-shot timer
//|     static auto constexpr Interval = 200ms;
    const Interval: milliseconds = milliseconds(200);
//|     timer->start_single_shot(Interval);
    timer.as_mut().unwrap().start_single_shot(Interval);
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     EXPECT_FALSE(timer->is_repeating());
    EXPECT_FALSE!(timer.as_ref().unwrap().is_repeating());
//|
//|     // wait half the interval, then stop the timer
//|     sleepMsec(Interval / 2);
    this.sleepMsec(Interval / 2);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls);
//|     timer->stop();
    timer.as_mut().unwrap().stop();
//|
//|     // wait until the timer has gone past.
//|     // since we stopped it, callback should not have been called.
//|     sleepMsec(Interval);
    this.sleepMsec(Interval);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls);
//| }
});
//|
//| TEST_F(TimerTest, repeatingStop)
//| {
TEST_F!(TimerTest, repeatingStop, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     // start a repeating timer
//|     static auto constexpr Interval = 200ms;
    const Interval: milliseconds = milliseconds(200);
//|     timer->start_repeating(Interval);
    timer.as_mut().unwrap().start_repeating(Interval);
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     EXPECT_TRUE(timer->is_repeating());
    EXPECT_TRUE!(timer.as_ref().unwrap().is_repeating());
//|
//|     // wait half the interval, then stop the timer
//|     sleepMsec(Interval / 2);
    this.sleepMsec(Interval / 2);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls);
//|     timer->stop();
    timer.as_mut().unwrap().stop();
//|
//|     // wait until the timer has gone past.
//|     // since we stopped it, callback should not have been called.
//|     sleepMsec(Interval);
    this.sleepMsec(Interval);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls);
//| }
});
//|
//| TEST_F(TimerTest, destroyedTimersStop)
//| {
TEST_F!(TimerTest, destroyedTimersStop, |this| {
//|     auto timer_maker = EvTimerMaker{ evbase_.get() };
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
//|     auto timer = timer_maker.create();
    let mut timer = timer_maker.create();
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let mut n_calls = 0usize;
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    let n_calls__p: *mut usize = &mut n_calls;
    let callback = move || {
        // SAFETY: n_calls outlives every call of the closure, as in upstream
        unsafe { *n_calls__p = (*n_calls__p).wrapping_add(1); }
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(Box::new(callback));
//|
//|     // start a repeating timer
//|     static auto constexpr Interval = 200ms;
    const Interval: milliseconds = milliseconds(200);
//|     timer->start_repeating(Interval);
    timer.as_mut().unwrap().start_repeating(Interval);
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     EXPECT_TRUE(timer->is_repeating());
    EXPECT_TRUE!(timer.as_ref().unwrap().is_repeating());
//|
//|     // wait half the interval, then destroy the timer
//|     sleepMsec(Interval / 2);
    this.sleepMsec(Interval / 2);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls);
//|     timer.reset();
    timer = None;
//|
//|     // wait until the timer has gone past.
//|     // since we destroyed it, callback should not have been called.
//|     sleepMsec(Interval);
    this.sleepMsec(Interval);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls);
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// [BUG-16a] regression tests (no upstream counterpart)
// DHT-UDP-B10: a failed event_add (event without a base) must not leave the timer marked as running
TEST_F!(TimerTest, BUG16a_failedEventAddKeepsTimerStopped, |_this| {
    // [deviation: timer_ev.003] EvTimer::new became new_raw (the root pointer); same assertions
    let timer = EvTimer::new_raw(std::ptr::null_mut());
    // SAFETY: timer is the live root pointer returned by new_raw; it is reclaimed exactly once, at the end of this block (BUG-69).
    let running = unsafe {
        (*timer).set_callback(Box::new(|| {}));
        (*timer).start();
        let running = (*timer).isRunning();
        // BUG-69: reclaim the root and the event. A null base makes event_del dereference NULL (SIGSEGV), so the event is detached first and returned to the allocator directly (event_new allocates it with malloc and nothing else refers to it).
        let ev = (*timer).take_event_for_test();
        drop(Box::from_raw(timer));
        libc::free(ev.cast());
        running
    };
    EXPECT_FALSE!(running);
});

// DHT-UDP-B1: a callback that restarts its own timer through a second pointer keeps the timer alive
TEST_F!(TimerTest, BUG16a_restartFromCallback, |this| {
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
    let mut timer = timer_maker.create();
    let timer__p: *mut Box<dyn Timer> = timer.as_mut().unwrap();
    let mut n_calls = 0usize;
    let n_calls__p: *mut usize = &mut n_calls;
    timer.as_mut().unwrap().set_callback(Box::new(move || {
        // SAFETY: timer and n_calls outlive the callbacks (the wait below ends before they drop)
        unsafe {
            *n_calls__p += 1;
            if *n_calls__p < 3 {
                (*timer__p).start_single_shot(milliseconds(10));
            }
        }
    }));
    timer.as_mut().unwrap().start_single_shot(milliseconds(10));
    waitFor__3(this.evbase_.get(), &mut || n_calls >= 3, milliseconds(5000));
    EXPECT_EQ!(3usize, n_calls);
});

// DHT-UDP-B2 (BUG-43a): fire each timer kind after owner `&mut` calls (set_interval, set_repeating, start/stop) that reconfigure the event; the libevent userdata must still be the root pointer. Only Miri Stacked Borrows distinguishes the old pattern.
TEST_F!(TimerTest, BUG43a_fireAfterOwnerMutCall, |this| {
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
    let mut timer = timer_maker.create();
    let mut n_calls = 0usize;
    let n_calls__p: *mut usize = &mut n_calls;
    timer.as_mut().unwrap().set_callback(Box::new(move || {
        // SAFETY: n_calls outlives the callbacks (the waits below end before it drops)
        unsafe { *n_calls__p += 1 }
    }));
    // single shot after owner reconfiguration
    timer.as_mut().unwrap().set_interval(milliseconds(20));
    timer.as_mut().unwrap().set_repeating(true);
    timer.as_mut().unwrap().set_repeating(false);
    timer.as_mut().unwrap().start();
    waitFor__3(this.evbase_.get(), &mut || n_calls >= 1, milliseconds(5000));
    EXPECT_EQ!(1usize, n_calls);
    // repeating after owner calls
    timer.as_mut().unwrap().set_interval(milliseconds(10));
    timer.as_mut().unwrap().set_repeating(true);
    timer.as_mut().unwrap().start();
    timer.as_mut().unwrap().stop();
    timer.as_mut().unwrap().start();
    waitFor__3(this.evbase_.get(), &mut || n_calls >= 3, milliseconds(5000));
    EXPECT_TRUE!(n_calls >= 3);
    timer.as_mut().unwrap().stop();
});
