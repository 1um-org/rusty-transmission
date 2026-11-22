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
use crate::ev_loop::evcompat::*;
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
    // counting callback shared by the timer tests (same wrapping_add as the original lambda)
    fn counting_callback() -> (std::rc::Rc<std::cell::Cell<usize>>, impl FnMut() + 'static) {
        let n_calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let n_calls__p = n_calls.clone();
        (n_calls, move || {
            n_calls__p.set(n_calls__p.get().wrapping_add(1));
        })
    }
    pub fn SetUp(&mut self) {
//|         ::testing::Test::SetUp();
        self.base.SetUp();
//|         evbase_.reset(event_base_new());
        // RW-31b: libevent locking on, as in the daemon (tr_session_thread::tr_evthread_init), so timers can be started and dropped from other threads
        <dyn crate::session_thread::tr_session_thread>::tr_evthread_init();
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
    let called = std::rc::Rc::new(std::cell::Cell::new(false));
//|     auto callback = [&called]()
//|     {
//|         called = true;
//|     };
    let called__p = called.clone();
    let callback = move || {
        called__p.set(true);
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     static auto constexpr Interval = 100ms;
    const Interval: milliseconds = milliseconds(100);
//|     timer->start_single_shot(Interval);
    timer.as_mut().unwrap().start_single_shot(Interval);
//|
//|     waitFor(evbase_.get(), [&called] { return called; });
    waitFor__3(this.evbase_.get(), &mut || called.get(), milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     EXPECT_TRUE(called);
    EXPECT_TRUE!(called.get());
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
    let called = std::rc::Rc::new(std::cell::Cell::new(false));
//|     auto callback = [&called]()
//|     {
//|         called = true;
//|     };
    let called__p = called.clone();
    let callback = move || {
        called__p.set(true);
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     static auto constexpr Interval = 100ms;
    const Interval: milliseconds = milliseconds(100);
//|     timer->start_repeating(Interval);
    timer.as_mut().unwrap().start_repeating(Interval);
//|
//|     waitFor(evbase_.get(), [&called] { return called; });
    waitFor__3(this.evbase_.get(), &mut || called.get(), milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     EXPECT_TRUE(called);
    EXPECT_TRUE!(called.get());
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
    let called = std::rc::Rc::new(std::cell::Cell::new(false));
//|     auto callback = [&called]()
//|     {
//|         called = true;
//|     };
    let called__p = called.clone();
    let callback = move || {
        called__p.set(true);
    };
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     // run a single-shot timer
//|     auto const begin_time = currentTime();
    let begin_time = TimerTest::currentTime();
//|     static auto constexpr Interval = 100ms;
    // HK-22b: every timing value times TR_TEST_DEADLINE_SCALE (k, 5 under asan.sh, 1 by default); ratios, lower bounds and assertions unchanged, so the tolerated lateness grows with k.
    let k = i64::from(test_deadline_scale());
    #[allow(non_snake_case)]
    let Interval = milliseconds(100 * k);
//|     timer->start_single_shot(Interval);
    timer.as_mut().unwrap().start_single_shot(Interval);
//|     EXPECT_FALSE(timer->is_repeating());
    EXPECT_FALSE!(timer.as_ref().unwrap().is_repeating());
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     waitFor(evbase_.get(), [&called] { return called; });
    waitFor__3(this.evbase_.get(), &mut || called.get(), milliseconds(5000 * k)); // default timeout: std::chrono::seconds{ 5 }
//|     auto const end_time = currentTime();
    let end_time = TimerTest::currentTime();
//|
//|     // confirm that it kicked at the right interval
//|     EXPECT_TRUE(called);
    EXPECT_TRUE!(called.get());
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
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     // start a repeating timer
//|     auto const begin_time = currentTime();
    let begin_time = TimerTest::currentTime();
//|     static auto constexpr Interval = 100ms;
    // HK-22b: every timing value times TR_TEST_DEADLINE_SCALE (k, 5 under asan.sh, 1 by default); ratios, lower bounds and assertions unchanged, so the tolerated lateness grows with k.
    let k = i64::from(test_deadline_scale());
    #[allow(non_snake_case)]
    let Interval = milliseconds(100 * k);
//|     static auto constexpr DesiredLoops = 3;
    const DesiredLoops: i32 = 3;
//|     timer->start_repeating(Interval);
    timer.as_mut().unwrap().start_repeating(Interval);
//|     EXPECT_TRUE(timer->is_repeating());
    EXPECT_TRUE!(timer.as_ref().unwrap().is_repeating());
//|     EXPECT_EQ(Interval, timer->interval());
    EXPECT_EQ!(Interval, timer.as_ref().unwrap().interval());
//|     waitFor(evbase_.get(), [&n_calls] { return n_calls >= DesiredLoops; });
    waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= DesiredLoops as usize, milliseconds(5000 * k)); // default timeout: std::chrono::seconds{ 5 }
//|     auto const end_time = currentTime();
    let end_time = TimerTest::currentTime();
//|
//|     // confirm that it kicked the right number of times
//|     expectInterval(Interval * DesiredLoops, AsMSec(end_time - begin_time));
    TimerTest::expectInterval(Interval * (DesiredLoops as i64), TimerTest::AsMSec(end_time - begin_time));
//|     EXPECT_EQ(DesiredLoops, n_calls);
    EXPECT_EQ!(DesiredLoops as usize, n_calls.get());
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
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     auto const test = [this, &n_calls, &timer](auto interval)
//|     {
// [gap: generic lambda (auto parameter); translated with milliseconds parameter]
    // HK-22b: every timing value times TR_TEST_DEADLINE_SCALE (k, 5 under asan.sh, 1 by default); ratios, lower bounds and assertions unchanged.
    let k = i64::from(test_deadline_scale());
    let mut test = |interval: milliseconds| {
//|         auto const next = n_calls + 1;
        let next = n_calls.get().wrapping_add(1);
//|         auto const begin_time = currentTime();
        let begin_time = TimerTest::currentTime();
//|         timer->start_single_shot(interval);
        timer.as_mut().unwrap().start_single_shot(interval);
//|         waitFor(evbase_.get(), [&n_calls, next]() { return n_calls >= next; });
        waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= next, milliseconds(5000 * k)); // default timeout: std::chrono::seconds{ 5 }
//|         auto const end_time = currentTime();
        let end_time = TimerTest::currentTime();
//|
//|         expectInterval(interval, AsMSec(end_time - begin_time));
        TimerTest::expectInterval(interval, TimerTest::AsMSec(end_time - begin_time));
//|     };
    };
//|
//|     test(200ms);
    test(milliseconds(200 * k));
//|     test(400ms);
    test(milliseconds(400 * k));
//|     test(200ms);
    test(milliseconds(200 * k));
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
    let timer = std::cell::RefCell::new(timer_maker.create());
//|     EXPECT_TRUE(timer);
    EXPECT_TRUE!(timer.borrow().is_some());
//|
//|     auto n_calls = size_t{ 0U };
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.borrow_mut().as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     auto const test = [this, &n_calls, &timer](auto interval)
//|     {
// [gap: generic lambda (auto parameter); translated with milliseconds parameter]
    // HK-22b: every timing value times TR_TEST_DEADLINE_SCALE (k, 5 under asan.sh, 1 by default); ratios, lower bounds and assertions unchanged.
    let k = i64::from(test_deadline_scale());
    let mut test = |interval: milliseconds| {
//|         auto const next = n_calls + 1;
        let next = n_calls.get().wrapping_add(1);
//|         auto const begin_time = currentTime();
        let begin_time = TimerTest::currentTime();
//|         timer->start_single_shot(interval);
        timer.borrow_mut().as_mut().unwrap().start_single_shot(interval);
//|         waitFor(evbase_.get(), [&n_calls, next]() { return n_calls >= next; });
        waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= next, milliseconds(5000 * k)); // default timeout: std::chrono::seconds{ 5 }
//|         auto const end_time = currentTime();
        let end_time = TimerTest::currentTime();
//|
//|         expectInterval(interval, AsMSec(end_time - begin_time));
        TimerTest::expectInterval(interval, TimerTest::AsMSec(end_time - begin_time));
//|     };
    };
//|
    // HK-22b: the default interval (100 ms) is scaled by k, so the three restarts use the same scaled interval
    timer.borrow_mut().as_mut().unwrap().set_interval(milliseconds(100 * k));
//|     test(timer->interval());
    let interval_ = timer.borrow().as_ref().unwrap().interval();
    test(interval_);
//|     test(timer->interval());
    let interval_ = timer.borrow().as_ref().unwrap().interval();
    test(interval_);
//|     test(timer->interval());
    let interval_ = timer.borrow().as_ref().unwrap().interval();
    test(interval_);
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
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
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
    waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= DesiredLoops as usize, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
//|     auto end_time = currentTime();
    let mut end_time = TimerTest::currentTime();
//|     expectTime(RepeatingInterval * DesiredLoops, AsMSec(end_time - begin_time), RepeatingInterval / 2);
    TimerTest::expectTime(RepeatingInterval * (DesiredLoops as i64), TimerTest::AsMSec(end_time - begin_time), RepeatingInterval / 2);
//|
//|     // now restart it as a single shot
//|     auto const baseline = n_calls;
    let baseline = n_calls.get();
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
    waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= (DesiredLoops + 1) as usize, milliseconds(5000)); // default timeout: std::chrono::seconds{ 5 }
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
    EXPECT_EQ!(baseline.wrapping_add(1), n_calls.get());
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
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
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
    EXPECT_EQ!(0usize, n_calls.get());
//|     timer->stop();
    timer.as_mut().unwrap().stop();
//|
//|     // wait until the timer has gone past.
//|     // since we stopped it, callback should not have been called.
//|     sleepMsec(Interval);
    this.sleepMsec(Interval);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls.get());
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
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     // start a repeating timer
//|     static auto constexpr Interval = 200ms;
    // HK-22b: every timing value times TR_TEST_DEADLINE_SCALE (k, 5 under asan.sh, 1 by default); ratios, lower bounds and assertions unchanged, so the tolerated lateness grows with k.
    let k = i64::from(test_deadline_scale());
    #[allow(non_snake_case)]
    let Interval = milliseconds(200 * k);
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
    EXPECT_EQ!(0usize, n_calls.get());
//|     timer->stop();
    timer.as_mut().unwrap().stop();
//|
//|     // wait until the timer has gone past.
//|     // since we stopped it, callback should not have been called.
//|     sleepMsec(Interval);
    this.sleepMsec(Interval);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls.get());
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
    let (n_calls, callback) = TimerTest::counting_callback();
//|     auto callback = [&n_calls]()
//|     {
//|         ++n_calls;
//|     };
    // [folded: TimerTest::counting_callback]
//|     timer->set_callback(callback);
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(callback));
//|
//|     // start a repeating timer
//|     static auto constexpr Interval = 200ms;
    // HK-22b: every timing value times TR_TEST_DEADLINE_SCALE (k, 5 under asan.sh, 1 by default); ratios, lower bounds and assertions unchanged, so the tolerated lateness grows with k.
    let k = i64::from(test_deadline_scale());
    #[allow(non_snake_case)]
    let Interval = milliseconds(200 * k);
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
    EXPECT_EQ!(0usize, n_calls.get());
//|     timer.reset();
    timer = None;
//|
//|     // wait until the timer has gone past.
//|     // since we destroyed it, callback should not have been called.
//|     sleepMsec(Interval);
    this.sleepMsec(Interval);
//|     EXPECT_EQ(0U, n_calls);
    EXPECT_EQ!(0usize, n_calls.get());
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
        // RW-31b: a timer has no libevent event of its own any more (a null base has no bridge), so dropping the root is all there is to reclaim
        drop(Box::from_raw(timer));
        running
    };
    EXPECT_FALSE!(running);
});

// DHT-UDP-B1: a callback that restarts its own timer through a second pointer keeps the timer alive
TEST_F!(TimerTest, BUG16a_restartFromCallback, |this| {
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
    let mut timer = timer_maker.create();
    let timer = std::rc::Rc::new(std::cell::RefCell::new(timer.unwrap()));
    let timer__w = std::rc::Rc::downgrade(&timer);
    let n_calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let n_calls__p = n_calls.clone();
    timer.borrow_mut().set_callback(crate::tests::bug95_regress::local_callback(move || {
        n_calls__p.set(n_calls__p.get() + 1);
        if n_calls__p.get() < 3 {
            timer__w.upgrade().unwrap().borrow_mut().start_single_shot(milliseconds(10));
        }
    }));
    timer.borrow_mut().start_single_shot(milliseconds(10));
    waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= 3, milliseconds(5000));
    EXPECT_EQ!(3usize, n_calls.get());
});

// DHT-UDP-B2 (BUG-43a): fire each timer kind after owner `&mut` calls (set_interval, set_repeating, start/stop) that reconfigure the event; the libevent userdata must still be the root pointer. Only Miri Stacked Borrows distinguishes the old pattern.
TEST_F!(TimerTest, BUG43a_fireAfterOwnerMutCall, |this| {
    let mut timer_maker = EvTimerMaker::new(this.evbase_.get());
    let mut timer = timer_maker.create();
    let n_calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let n_calls__p = n_calls.clone();
    timer.as_mut().unwrap().set_callback(crate::tests::bug95_regress::local_callback(move || {
        n_calls__p.set(n_calls__p.get() + 1);
    }));
    // single shot after owner reconfiguration
    timer.as_mut().unwrap().set_interval(milliseconds(20));
    timer.as_mut().unwrap().set_repeating(true);
    timer.as_mut().unwrap().set_repeating(false);
    timer.as_mut().unwrap().start();
    waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= 1, milliseconds(5000));
    EXPECT_EQ!(1usize, n_calls.get());
    // repeating after owner calls
    timer.as_mut().unwrap().set_interval(milliseconds(10));
    timer.as_mut().unwrap().set_repeating(true);
    timer.as_mut().unwrap().start();
    timer.as_mut().unwrap().stop();
    timer.as_mut().unwrap().start();
    waitFor__3(this.evbase_.get(), &mut || n_calls.get() >= 3, milliseconds(5000));
    EXPECT_TRUE!(n_calls.get() >= 3);
    timer.as_mut().unwrap().stop();
});

// RW-31b golden tests (pinned on the libevent timers before the mio bridge; same assertions afterwards)
type Rw31Log = std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>;
fn rw31_timer(maker: &mut EvTimerMaker, log: &Rw31Log, name: &'static str) -> Box<dyn Timer> {
    let mut t = maker.create().unwrap();
    let log = log.clone();
    t.set_callback(crate::tests::bug95_regress::local_callback(move || log.borrow_mut().push(name)));
    t
}

// the earlier deadline fires first whatever the start order
TEST_F!(TimerTest, RW31_earlierDeadlineFiresFirst, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let mut a = rw31_timer(&mut maker, &log, "a");
    let mut b = rw31_timer(&mut maker, &log, "b");
    let mut c = rw31_timer(&mut maker, &log, "c");
    a.start_single_shot(milliseconds(90));
    b.start_single_shot(milliseconds(30));
    c.start_single_shot(milliseconds(60));
    waitFor__3(this.evbase_.get(), &mut || log.borrow().len() >= 3, milliseconds(5000));
    EXPECT_EQ!(vec!["b", "c", "a"], log.borrow().clone());
});

// timers with the same interval started one after the other: all fire, the first started fires first. (libevent runs timers whose
// deadlines tie on its coarse clock in min-heap order, which observed as a, c, b; the bridge's strict start-order is tested separately.)
TEST_F!(TimerTest, RW31_sameIntervalFiresInStartOrder, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let mut a = rw31_timer(&mut maker, &log, "a");
    let mut b = rw31_timer(&mut maker, &log, "b");
    let mut c = rw31_timer(&mut maker, &log, "c");
    a.start_single_shot(milliseconds(30));
    b.start_single_shot(milliseconds(30));
    c.start_single_shot(milliseconds(30));
    waitFor__3(this.evbase_.get(), &mut || log.borrow().len() >= 3, milliseconds(5000));
    let got = log.borrow().clone();
    EXPECT_EQ!("a", got[0]);
    let mut sorted = got.clone();
    sorted.sort();
    EXPECT_EQ!(vec!["a", "b", "c"], sorted);
});

// a repeating timer keeps firing until stopped, a single shot fires once, and both interleave by deadline
TEST_F!(TimerTest, RW31_repeatingAndSingleShotInterleave, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let mut r = rw31_timer(&mut maker, &log, "r");
    let mut s = rw31_timer(&mut maker, &log, "s");
    // C77 (D-8301): intervals scaled 7.5x (ratio 2.5 kept). The test fails only if the first repeat
    // fires after the second one's deadline: the bridge then re-arms it at now+interval
    // (timer_ev.rs, repeat arm in fire), so tolerated lateness of r1 = one interval, 40 -> 300 ms.
    // Measured max 84.4 ms (ci-logs/C69-timer-compare.txt).
    // ci-logs/C69-timer-compare.txt: lateness under load max 77.3 ms (base) and 84.4 ms (head), none over 100 ms in 2x200 calls.
    // C77 (D-8306, HK-22): interval, shot, wait deadline and quiet sleep times TR_TEST_DEADLINE_SCALE (k); ratio 2.5 and order kept,
    // tolerated lateness of r1 = 300*k ms. Values in comments are at k = 1.
    let k = i64::from(test_deadline_scale());
    r.start_repeating(milliseconds(300 * k));
    s.start_single_shot(milliseconds(750 * k));
    waitFor__3(this.evbase_.get(), &mut || log.borrow().iter().filter(|n| **n == "r").count() >= 4, milliseconds(5000 * k));
    r.stop();
    let got = log.borrow().clone();
    EXPECT_EQ!(1usize, got.iter().filter(|n| **n == "s").count());
    // the single shot (deadline 750 ms) sits after the 300 ms and 600 ms repeats and before the 900 ms one
    let pos = got.iter().position(|n| *n == "s").unwrap();
    EXPECT_EQ!(vec!["r", "r"], got[..pos].to_vec());
    let n_before = got.len();
    this.sleepMsec(milliseconds(120 * k));
    EXPECT_EQ!(n_before, log.borrow().len());
});

// stop() before the deadline cancels the shot; start() again fires once
TEST_F!(TimerTest, RW31_stopThenRestart, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let mut a = rw31_timer(&mut maker, &log, "a");
    a.start_single_shot(milliseconds(30));
    a.stop();
    this.sleepMsec(milliseconds(100));
    EXPECT_TRUE!(log.borrow().is_empty());
    a.start_single_shot(milliseconds(30));
    waitFor__3(this.evbase_.get(), &mut || !log.borrow().is_empty(), milliseconds(5000));
    this.sleepMsec(milliseconds(100));
    EXPECT_EQ!(vec!["a"], log.borrow().clone());
});

// changing the interval of a running timer re-arms it with the new interval
TEST_F!(TimerTest, RW31_setIntervalWhileRunningRearms, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let mut a = rw31_timer(&mut maker, &log, "a");
    a.start_single_shot(milliseconds(5000));
    a.set_interval(milliseconds(20));
    EXPECT_TRUE!(waitFor__3(this.evbase_.get(), &mut || !log.borrow().is_empty(), milliseconds(1000)));
    EXPECT_EQ!(vec!["a"], log.borrow().clone());
});

// a callback starts other timers and stops/restarts itself: order and counts are pinned
TEST_F!(TimerTest, RW31_timerSetFromInsideCallback, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let b = std::rc::Rc::new(std::cell::RefCell::new(rw31_timer(&mut maker, &log, "b")));
    let a = std::rc::Rc::new(std::cell::RefCell::new(maker.create().unwrap()));
    let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    // C77 (D-8306, HK-22): b's delay, a's interval, wait deadline and quiet sleep times TR_TEST_DEADLINE_SCALE (k); ratio 500/200 and
    // order kept, tolerated lateness of a1 = 300*k ms. Values in comments are at k = 1.
    let k = i64::from(test_deadline_scale());
    {
        let (b, log, calls, aw) = (b.clone(), log.clone(), calls.clone(), std::rc::Rc::downgrade(&a));
        a.borrow_mut().set_callback(crate::tests::bug95_regress::local_callback(move || {
            calls.set(calls.get() + 1);
            log.borrow_mut().push("a");
            if calls.get() == 1 {
                // C77: timing scaled 10x (was 20 ms and 50 ms). The order breaks only if a1 runs later than a2's deadline minus
                // b's delay: tolerated lateness 500 - 200 = 300 ms (was 30 ms); measured max 84.4 ms (ci-logs/C69-timer-compare.txt).
                // Reasoning: target/sched/c77-1c-analysis.md (a2 is re-armed at the scheduled time + interval, b at now + delay).
                b.borrow_mut().start_single_shot(milliseconds(200 * k));
            } else {
                // the repeating timer stops itself from its own callback
                aw.upgrade().unwrap().borrow_mut().stop();
            }
        }));
    }
    a.borrow_mut().start_repeating(milliseconds(500 * k));
    waitFor__3(this.evbase_.get(), &mut || log.borrow().len() >= 3, milliseconds(5000 * k));
    this.sleepMsec(milliseconds(150 * k));
    // a at 500 ms, b 200 ms later, a again at 1000 ms and then stopped
    EXPECT_EQ!(vec!["a", "b", "a"], log.borrow().clone());
    EXPECT_EQ!(2usize, calls.get());
});

// C77, DEV timer_ev.005: a relative timer armed inside a callback counts from the current time, not from the loop's cached wake time
// (libevent). a repeats every 100 ms; its first callback takes 80 ms and then arms b for 40 ms. Bridge: b is due >= 120 ms after the
// callback began, a2 is due 100 ms after a1's deadline, so a2 comes first whatever the load (libevent: b at wake + 40 ms, a, b, a).
// Margin: a2 = T0 + 200 (or, if a1 ran > 100 ms late, fire's now + 100); b = callback start + 120 >= fire's now + 120. Either way b is
// >= 20 ms after a2, and more lateness only moves b further out.
TEST_F!(TimerTest, RW31_timerArmedInCallbackUsesCurrentTime, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let b = std::rc::Rc::new(std::cell::RefCell::new(rw31_timer(&mut maker, &log, "b")));
    let a = std::rc::Rc::new(std::cell::RefCell::new(maker.create().unwrap()));
    let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    {
        let (b, log, calls, aw) = (b.clone(), log.clone(), calls.clone(), std::rc::Rc::downgrade(&a));
        a.borrow_mut().set_callback(crate::tests::bug95_regress::local_callback(move || {
            calls.set(calls.get() + 1);
            log.borrow_mut().push("a");
            if calls.get() == 1 {
                std::thread::sleep(std::time::Duration::from_millis(80));
                b.borrow_mut().start_single_shot(milliseconds(40));
            } else {
                aw.upgrade().unwrap().borrow_mut().stop();
            }
        }));
    }
    a.borrow_mut().start_repeating(milliseconds(100));
    waitFor__3(this.evbase_.get(), &mut || log.borrow().len() >= 3, milliseconds(5000));
    this.sleepMsec(milliseconds(150));
    EXPECT_EQ!(vec!["a", "a", "b"], log.borrow().clone());
    EXPECT_EQ!(2usize, calls.get());
});

// RW-31b (new with the bridge): timers armed one after the other with the same interval fire in start order, every time
// (libevent ran such a tie in min-heap order, observed as a, c, b)
TEST_F!(TimerTest, RW31_bridgeTiesFireInStartOrder, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let log: Rw31Log = Default::default();
    let mut a = rw31_timer(&mut maker, &log, "a");
    let mut b = rw31_timer(&mut maker, &log, "b");
    let mut c = rw31_timer(&mut maker, &log, "c");
    let mut d = rw31_timer(&mut maker, &log, "d");
    for t in [&mut a, &mut b, &mut c, &mut d] {
        t.start_single_shot(milliseconds(0));
    }
    waitFor__3(this.evbase_.get(), &mut || log.borrow().len() >= 4, milliseconds(5000));
    EXPECT_EQ!(vec!["a", "b", "c", "d"], log.borrow().clone());
});

// RW-31b: readiness dispatch of a watched socket through the bridge: one callback per readable round while data is left (level-triggered),
// and none after the watch is dropped
TEST_F!(TimerTest, RW31_fdWatchLevelTriggeredDispatchAndDrop, |this| {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let rx = std::sync::Arc::new(std::net::UdpSocket::bind("127.0.0.1:0").unwrap());
    rx.set_nonblocking(true).unwrap();
    let to = rx.local_addr().unwrap();
    let fd = std::os::fd::AsRawFd::as_raw_fd(&*rx);
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let (rx2, calls2) = (rx.clone(), calls.clone());
    let watch = FdWatch::new(
        this.evbase_.get(),
        fd,
        Box::new(move |cb_fd| {
            assert_eq!(cb_fd, fd);
            let mut one = [0u8; 8];
            rx2.recv(&mut one).unwrap(); // reads ONE datagram per callback
            calls2.fetch_add(1, Ordering::SeqCst);
        }),
    );
    EXPECT_TRUE!(watch.is_some());
    let tx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    for _ in 0..3 {
        tx.send_to(b"x", to).unwrap();
    }
    EXPECT_TRUE!(waitFor__3(this.evbase_.get(), &mut || calls.load(Ordering::SeqCst) >= 3, milliseconds(5000)));
    EXPECT_EQ!(3usize, calls.load(Ordering::SeqCst));
    drop(watch);
    tx.send_to(b"y", to).unwrap();
    this.sleepMsec(milliseconds(100));
    EXPECT_EQ!(3usize, calls.load(Ordering::SeqCst));
    // a null base or an fd mio refuses gives no watch
    EXPECT_TRUE!(FdWatch::new(std::ptr::null_mut(), fd, Box::new(|_| {})).is_none());
    EXPECT_TRUE!(FdWatch::new(this.evbase_.get(), -1, Box::new(|_| {})).is_none());
});

// RW-31b review fix-ups: the bridge is one per event_base for the whole process, whatever thread a timer is made on
// a timer started on another thread runs its callback on the loop thread
TEST_F!(TimerTest, RW31_timerStartedOnAnotherThreadFiresOnTheLoopThread, |this| {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    let base = this.evbase_.get() as usize;
    let fired_on: Arc<Mutex<Option<std::thread::ThreadId>>> = Arc::new(Mutex::new(None));
    let started = Arc::new(AtomicBool::new(false));
    let stop = Arc::new(AtomicBool::new(false));
    let (fired_on2, started2, stop2) = (fired_on.clone(), started.clone(), stop.clone());
    let th = std::thread::spawn(move || {
        let mut maker = EvTimerMaker::new(base as *mut event_base);
        let mut t = maker.create().unwrap();
        t.set_callback(Box::new(move || *fired_on2.lock().unwrap() = Some(std::thread::current().id())));
        t.start_single_shot(milliseconds(30));
        started2.store(true, Ordering::SeqCst);
        while !stop2.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    });
    EXPECT_TRUE!(waitFor__3(this.evbase_.get(), &mut || fired_on.lock().unwrap().is_some(), milliseconds(5000)));
    stop.store(true, Ordering::SeqCst);
    th.join().unwrap();
    EXPECT_TRUE!(started.load(Ordering::SeqCst));
    EXPECT_EQ!(Some(std::thread::current().id()), *fired_on.lock().unwrap());
});

// dropping a timer from another thread while its callback runs waits for the callback to return (as libevent's event_del did)
TEST_F!(TimerTest, RW31_dropFromAnotherThreadWaitsForTheRunningCallback, |this| {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let base = this.evbase_.get() as usize;
    let in_callback = Arc::new(AtomicBool::new(false));
    let callback_done = Arc::new(AtomicBool::new(false));
    let done_when_drop_returned = Arc::new(AtomicBool::new(false));
    let (in2, done2, ret2) = (in_callback.clone(), callback_done.clone(), done_when_drop_returned.clone());
    let th = std::thread::spawn(move || {
        let mut maker = EvTimerMaker::new(base as *mut event_base);
        let mut t = maker.create().unwrap();
        let (in3, done3) = (in2.clone(), done2.clone());
        t.set_callback(Box::new(move || {
            in3.store(true, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(300));
            done3.store(true, Ordering::SeqCst);
        }));
        t.start_single_shot(milliseconds(10));
        while !in2.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(t);
        ret2.store(done2.load(Ordering::SeqCst), Ordering::SeqCst);
    });
    EXPECT_TRUE!(waitFor__3(this.evbase_.get(), &mut || done_when_drop_returned.load(Ordering::SeqCst) || callback_done.load(Ordering::SeqCst), milliseconds(5000)));
    th.join().unwrap();
    EXPECT_TRUE!(callback_done.load(Ordering::SeqCst));
    EXPECT_TRUE!(done_when_drop_returned.load(Ordering::SeqCst));
});

// stop and restart from inside the timer's own callback (on the loop thread) never waits for itself
TEST_F!(TimerTest, RW31_stopAndRestartFromInsideOwnCallback, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    let t = std::rc::Rc::new(std::cell::RefCell::new(maker.create().unwrap()));
    let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
    {
        let (tw, calls) = (std::rc::Rc::downgrade(&t), calls.clone());
        t.borrow_mut().set_callback(crate::tests::bug95_regress::local_callback(move || {
            calls.set(calls.get() + 1);
            if calls.get() < 3 {
                let t = tw.upgrade().unwrap();
                t.borrow_mut().stop();
                t.borrow_mut().start_single_shot(milliseconds(10));
            }
        }));
    }
    t.borrow_mut().start_single_shot(milliseconds(10));
    EXPECT_TRUE!(waitFor__3(this.evbase_.get(), &mut || calls.get() >= 3, milliseconds(5000)));
    this.sleepMsec(milliseconds(60));
    EXPECT_EQ!(3usize, calls.get());
});

// stop/restart leaves stale entries in the deadline queue; they are compacted once they outnumber the live ones twice over
TEST_F!(TimerTest, RW31_staleQueueEntriesAreCompacted, |this| {
    let mut maker = EvTimerMaker::new(this.evbase_.get());
    // `early` stays armed at the head of the queue, so the stale entries of `t` sit behind it and are not popped by the head check
    let mut early = maker.create().unwrap();
    early.set_callback(Box::new(|| {}));
    early.start_single_shot(milliseconds(30_000));
    let mut t = maker.create().unwrap();
    t.set_callback(Box::new(|| {}));
    let bridge = Bridge::for_base(this.evbase_.get());
    for _ in 0..50 {
        t.start_single_shot(milliseconds(60_000));
        t.stop();
        EXPECT_TRUE!(bridge.queued_for_test() <= 3); // one live timer: at most two stale entries
    }
    t.start_single_shot(milliseconds(60_000));
    for _ in 0..50 {
        t.stop();
        t.start_single_shot(milliseconds(60_000));
        EXPECT_TRUE!(bridge.queued_for_test() <= 6); // two live timers: at most four stale entries
    }
});

// RW-31b second review: a non-loop thread that removes the last armed timer / the last socket watch while the loop thread is inside a
// bridge callback must not deadlock (libevent's event_del waits for a running callback; the bridge must not hold its state lock then).
// The loop runs on its own thread and the test thread is the watchdog: a deadlock fails the test (process exit) instead of hanging the suite.
fn rw31_watchdog(rx: &std::sync::mpsc::Receiver<()>, what: &str) {
    if rx.recv_timeout(std::time::Duration::from_secs(10)).is_err() {
        eprintln!("RW31 watchdog: {what} deadlocked");
        std::process::exit(1);
    }
}
fn rw31_loop_thread(base: usize, finished: std::sync::Arc<std::sync::atomic::AtomicBool>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        waitFor__3(base as *mut event_base, &mut || finished.load(std::sync::atomic::Ordering::SeqCst), milliseconds(30_000));
    })
}

TEST_F!(TimerTest, RW31_dropLastArmedTimerWhileLoopRunsCallback, |this| {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    let base = this.evbase_.get() as usize;
    let in_callback = Arc::new(AtomicBool::new(false));
    let finished = Arc::new(AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::channel();
    let in2 = in_callback.clone();
    let dropper = std::thread::spawn(move || {
        let mut maker = EvTimerMaker::new(base as *mut event_base);
        let mut t1 = maker.create().unwrap();
        let in3 = in2.clone();
        t1.set_callback(Box::new(move || {
            in3.store(true, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(400));
        }));
        let mut t2 = maker.create().unwrap();
        t2.set_callback(Box::new(|| {}));
        t2.start_single_shot(milliseconds(60_000)); // the last armed timer once t1 has fired
        t1.start_single_shot(milliseconds(10));
        while !in2.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(t2); // the loop thread is inside on_timeout
        drop(t1);
        let _ = tx.send(());
    });
    let looper = rw31_loop_thread(base, finished.clone());
    rw31_watchdog(&rx, "dropping the last armed timer");
    finished.store(true, Ordering::SeqCst);
    looper.join().unwrap();
    dropper.join().unwrap();
});

TEST_F!(TimerTest, RW31_dropLastFdWatchWhileLoopRunsCallback, |this| {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    let base = this.evbase_.get() as usize;
    let a = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let b = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let fd_a = std::os::fd::AsRawFd::as_raw_fd(&a);
    let fd_b = std::os::fd::AsRawFd::as_raw_fd(&b);
    let in_callback = Arc::new(AtomicBool::new(false));
    let finished = Arc::new(AtomicBool::new(false));
    // the callback of `a` drops its own watch (on the loop thread: no wait), then runs long; `b` is then the last watch
    let slot: Arc<Mutex<Option<FdWatch>>> = Arc::new(Mutex::new(None));
    let (slot2, in2) = (slot.clone(), in_callback.clone());
    let watch_a = FdWatch::new(
        base as *mut event_base,
        fd_a,
        Box::new(move |_| {
            let mine = slot2.lock().unwrap().take();
            drop(mine);
            in2.store(true, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(400));
        }),
    );
    EXPECT_TRUE!(watch_a.is_some());
    *slot.lock().unwrap() = watch_a;
    let watch_b = FdWatch::new(base as *mut event_base, fd_b, Box::new(|_| {})).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let in3 = in_callback.clone();
    let dropper = std::thread::spawn(move || {
        while !in3.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(watch_b); // the loop thread is inside on_poll
        let _ = tx.send(());
    });
    let looper = rw31_loop_thread(base, finished.clone());
    let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    sender.send_to(b"x", a.local_addr().unwrap()).unwrap();
    rw31_watchdog(&rx, "dropping the last fd watch");
    finished.store(true, Ordering::SeqCst);
    looper.join().unwrap();
    dropper.join().unwrap();
});
