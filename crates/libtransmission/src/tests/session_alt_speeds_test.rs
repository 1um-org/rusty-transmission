use crate::*;
//@ upstream: tests/libtransmission/session-alt-speeds-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//| #include <libtransmission/session-alt-speeds.h>
use crate::session_alt_speeds::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class SessionAltSpeedsTest : public ::libtransmission::test::TransmissionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     using ChangeReason = tr_session_alt_speeds::ChangeReason;
pub type SessionAltSpeedsTest__ChangeReason = tr_session_alt_speeds__ChangeReason;
//|
//|     class MockMediator final : public tr_session_alt_speeds::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         void is_active_changed(bool is_active, ChangeReason reason) override
//|         {
impl SessionAltSpeedsTest__MockMediator {
    pub fn is_active_changed(&mut self, is_active: bool, reason: SessionAltSpeedsTest__ChangeReason) {
//|             changelog_.emplace_back(is_active, reason, time());
        let t = self.time();
        self.changelog_.borrow_mut().push(SessionAltSpeedsTest__MockMediator__Change::new__2(is_active, reason, t));
//|         }
    }
}
//|
//|         [[nodiscard]] time_t time() override
//|         {
impl SessionAltSpeedsTest__MockMediator {
    pub fn time(&mut self) -> i64 {
//|             return current_time_;
        return self.current_time_.get();
//|         }
    }
}
//|
//|         time_t current_time_ = 0;
// [no-equivalent: field; see struct SessionAltSpeedsTest__MockMediator below]
//|
//|         struct Change
//|         {
//|             Change() = default;
impl SessionAltSpeedsTest__MockMediator__Change {
    pub fn new() -> Self {
        Self { is_active: false, reason: SessionAltSpeedsTest__ChangeReason::User, timestamp: 0 }
    }
}
impl Default for SessionAltSpeedsTest__MockMediator__Change {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|             Change(bool is_active_in, ChangeReason reason_in, time_t timestamp_in)
//|                 : is_active{ is_active_in }
//|                 , reason{ reason_in }
//|                 , timestamp{ timestamp_in }
//|             {
impl SessionAltSpeedsTest__MockMediator__Change {
    pub fn new__2(is_active_in: bool, reason_in: SessionAltSpeedsTest__ChangeReason, timestamp_in: i64) -> Self {
        let mut this = Self { is_active: is_active_in, reason: reason_in, timestamp: timestamp_in };
//|             }
        this
    }
}
//|
//|             bool is_active = false;
// [no-equivalent: field; see struct SessionAltSpeedsTest__MockMediator__Change below]
//|             ChangeReason reason = ChangeReason::User;
// [no-equivalent: field; see struct SessionAltSpeedsTest__MockMediator__Change below]
//|             time_t timestamp = 0;
// [no-equivalent: field; see struct SessionAltSpeedsTest__MockMediator__Change below]
//|         };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SessionAltSpeedsTest__MockMediator__Change {
    pub is_active: bool,
    pub reason: SessionAltSpeedsTest__ChangeReason,
    pub timestamp: i64,
}
//|
//|         std::vector<Change> changelog_;
// [no-equivalent: field; see struct SessionAltSpeedsTest__MockMediator below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
pub(crate) struct SessionAltSpeedsTest__MockMediator {
    // [deviation: session_alt_speeds_test.100] BUG-16c / SESSION-B11: shared with the test, since the alt-speeds object owns its mediator
    pub current_time_: std::rc::Rc<std::cell::Cell<i64>>,
    pub changelog_: std::rc::Rc<std::cell::RefCell<Vec<SessionAltSpeedsTest__MockMediator__Change>>>,
}
impl SessionAltSpeedsTest__MockMediator {
    pub fn new() -> Self {
        Self { current_time_: Default::default(), changelog_: Default::default() }
    }
}
impl Default for SessionAltSpeedsTest__MockMediator {
    fn default() -> Self {
        Self::new()
    }
}
impl tr_session_alt_speeds__Mediator for SessionAltSpeedsTest__MockMediator {
    fn is_active_changed(&mut self, is_active: bool, reason: tr_session_alt_speeds__Mediator__ChangeReason) {
        SessionAltSpeedsTest__MockMediator::is_active_changed(self, is_active, reason)
    }
    fn time(&mut self) -> i64 {
        SessionAltSpeedsTest__MockMediator::time(self)
    }
}
//|
//|     static auto constexpr ArbitraryTimestamp1 = time_t{ 666 };
impl SessionAltSpeedsTest {
    pub(crate) const ArbitraryTimestamp1: i64 = 666;
}
//|
//|     static auto midnightSundayMorning()
//|     {
impl SessionAltSpeedsTest {
    pub(crate) fn midnightSundayMorning() -> i64 {
//|         // new year's, Sun Jan 1 2023
//|         auto tmdate = tm{};
        // SAFETY: a zeroed struct tm is the value-initialised tm{} of upstream
        let mut tmdate: libc::tm = unsafe { std::mem::zeroed() };
//|         tmdate.tm_sec = 0;
        tmdate.tm_sec = 0;
//|         tmdate.tm_min = 0;
        tmdate.tm_min = 0;
//|         tmdate.tm_hour = 0;
        tmdate.tm_hour = 0;
//|         tmdate.tm_mday = 1;
        tmdate.tm_mday = 1;
//|         tmdate.tm_mon = 0;
        tmdate.tm_mon = 0;
//|         tmdate.tm_year = 2023 - 1900;
        tmdate.tm_year = 2023 - 1900;
//|         tmdate.tm_wday = 0; // Sunday
        tmdate.tm_wday = 0;
//|         tmdate.tm_yday = 0;
        tmdate.tm_yday = 0;
//|         tmdate.tm_isdst = 0;
        tmdate.tm_isdst = 0;
//|         return mktime(&tmdate);
        // SAFETY: tmdate is a live local struct tm, as upstream
        return unsafe { libc::mktime(&mut tmdate) };
//|     }
    }
}
//| };
#[repr(C)]
pub struct SessionAltSpeedsTest {
    pub base: TransmissionTest,
}
impl Fixture for SessionAltSpeedsTest {
    fn __new() -> Self {
        SessionAltSpeedsTest { base: TransmissionTest::__new() }
    }
    fn SetUpTestSuite() {
        TransmissionTest::SetUpTestSuite()
    }
}
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| TEST_F(SessionAltSpeedsTest, canInstantiate)
//| {
TEST_F!(SessionAltSpeedsTest, canInstantiate, |this| {
//|     auto mediator = MockMediator{};
    let mediator = SessionAltSpeedsTest__MockMediator::new();
//|     auto alt_speeds = tr_session_alt_speeds{ mediator };
    let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator.clone()));
//|     EXPECT_FALSE(alt_speeds.is_active());
    EXPECT_FALSE!(alt_speeds.is_active());
//| }
});
//|
//| TEST_F(SessionAltSpeedsTest, canActivate)
//| {
TEST_F!(SessionAltSpeedsTest, canActivate, |this| {
//|     static auto constexpr Now = ArbitraryTimestamp1;
    const Now: i64 = SessionAltSpeedsTest::ArbitraryTimestamp1;
//|     auto mediator = MockMediator{};
    let mediator = SessionAltSpeedsTest__MockMediator::new();
//|     mediator.current_time_.set(Now);
    mediator.current_time_.set(Now);
//|
//|     auto alt_speeds = tr_session_alt_speeds{ mediator };
    let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator.clone()));
//|     auto const changed_value = !alt_speeds.is_active();
    let changed_value = !alt_speeds.is_active();
//|     EXPECT_EQ(0U, std::size(mediator.changelog_));
    EXPECT_EQ!(0, mediator.changelog_.borrow().len());
//|
//|     static auto constexpr Reason = ChangeReason::User;
    const Reason: SessionAltSpeedsTest__ChangeReason = SessionAltSpeedsTest__ChangeReason::User;
//|     alt_speeds.set_active(changed_value, Reason);
    alt_speeds.set_active(changed_value, Reason);
//|     EXPECT_EQ(changed_value, alt_speeds.is_active());
    EXPECT_EQ!(changed_value, alt_speeds.is_active());
//|     ASSERT_EQ(1U, std::size(mediator.changelog_));
    ASSERT_EQ!(1, mediator.changelog_.borrow().len());
//|     EXPECT_EQ(changed_value, mediator.changelog_.borrow()[0].is_active);
    EXPECT_EQ!(changed_value, mediator.changelog_.borrow()[0].is_active);
//|     EXPECT_EQ(Reason, mediator.changelog_.borrow()[0].reason);
    EXPECT_EQ!(Reason, mediator.changelog_.borrow()[0].reason);
//|     EXPECT_EQ(Now, mediator.changelog_.borrow()[0].timestamp);
    EXPECT_EQ!(Now, mediator.changelog_.borrow()[0].timestamp);
//| }
});
//|
//| TEST_F(SessionAltSpeedsTest, canSchedule)
//| {
TEST_F!(SessionAltSpeedsTest, canSchedule, |this| {
//|     auto mediator = MockMediator{};
    let mediator = SessionAltSpeedsTest__MockMediator::new();
//|
//|     auto now = midnightSundayMorning(); // midnight
    let mut now = SessionAltSpeedsTest::midnightSundayMorning();
//|     mediator.current_time_.set(now);
    mediator.current_time_.set(now);
//|
//|     auto alt_speeds = tr_session_alt_speeds{ mediator };
    let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator.clone()));
//|     alt_speeds.set_start_minute(60); // start at 1AM
    alt_speeds.set_start_minute(60);
//|     alt_speeds.set_end_minute(120); // end at 2AM
    alt_speeds.set_end_minute(120);
//|     alt_speeds.set_weekdays(TR_SCHED_ALL); // every day
    alt_speeds.set_weekdays(TR_SCHED_ALL);
//|     alt_speeds.set_scheduler_enabled(true);
    alt_speeds.set_scheduler_enabled(true);
//|     auto n_changes = std::size(mediator.changelog_);
    let mut n_changes = mediator.changelog_.borrow().len();
//|     EXPECT_EQ(0U, n_changes);
    EXPECT_EQ!(0, n_changes);
//|
//|     // Confirm that walking up to the threshold, but not crossing it, does not enable
//|     now += std::chrono::duration_cast<std::chrono::seconds>(59min).count();
    now += duration_cast::<seconds>(minutes(59)).count();
//|     mediator.current_time_.set(now);
    mediator.current_time_.set(now);
//|     alt_speeds.check_scheduler();
    alt_speeds.check_scheduler();
//|     EXPECT_EQ(n_changes, std::size(mediator.changelog_));
    EXPECT_EQ!(n_changes, mediator.changelog_.borrow().len());
//|
//|     // Confirm that crossing the threshold does enable
//|     now += std::chrono::duration_cast<std::chrono::seconds>(1min).count();
    now += duration_cast::<seconds>(minutes(1)).count();
//|     mediator.current_time_.set(now);
    mediator.current_time_.set(now);
//|     alt_speeds.check_scheduler();
    alt_speeds.check_scheduler();
//|     ASSERT_EQ(n_changes + 1, std::size(mediator.changelog_));
    ASSERT_EQ!(n_changes.wrapping_add(1), mediator.changelog_.borrow().len());
//|     EXPECT_EQ(true, mediator.changelog_.borrow()[n_changes].is_active);
    EXPECT_EQ!(true, mediator.changelog_.borrow()[n_changes].is_active);
//|     EXPECT_EQ(ChangeReason::Scheduler, mediator.changelog_.borrow()[n_changes].reason);
    EXPECT_EQ!(SessionAltSpeedsTest__ChangeReason::Scheduler, mediator.changelog_.borrow()[n_changes].reason);
//|     EXPECT_EQ(now, mediator.changelog_.borrow()[n_changes].timestamp);
    EXPECT_EQ!(now, mediator.changelog_.borrow()[n_changes].timestamp);
//|     ++n_changes;
    n_changes = n_changes.wrapping_add(1);
//|
//|     // Confirm that walking up to the threshold, but not crossing it, does not disable
//|     now += std::chrono::duration_cast<std::chrono::seconds>(59min).count();
    now += duration_cast::<seconds>(minutes(59)).count();
//|     mediator.current_time_.set(now);
    mediator.current_time_.set(now);
//|     alt_speeds.check_scheduler();
    alt_speeds.check_scheduler();
//|     EXPECT_EQ(n_changes, std::size(mediator.changelog_));
    EXPECT_EQ!(n_changes, mediator.changelog_.borrow().len());
//|
//|     // Confirm that crossing the threshold does disable
//|     now += std::chrono::duration_cast<std::chrono::seconds>(1min).count();
    now += duration_cast::<seconds>(minutes(1)).count();
//|     mediator.current_time_.set(now);
    mediator.current_time_.set(now);
//|     alt_speeds.check_scheduler();
    alt_speeds.check_scheduler();
//|     ASSERT_EQ(n_changes + 1, std::size(mediator.changelog_));
    ASSERT_EQ!(n_changes.wrapping_add(1), mediator.changelog_.borrow().len());
//|     EXPECT_EQ(false, mediator.changelog_.borrow()[n_changes].is_active);
    EXPECT_EQ!(false, mediator.changelog_.borrow()[n_changes].is_active);
//|     EXPECT_EQ(ChangeReason::Scheduler, mediator.changelog_.borrow()[n_changes].reason);
    EXPECT_EQ!(SessionAltSpeedsTest__ChangeReason::Scheduler, mediator.changelog_.borrow()[n_changes].reason);
//|     EXPECT_EQ(now, mediator.changelog_.borrow()[n_changes].timestamp);
    EXPECT_EQ!(now, mediator.changelog_.borrow()[n_changes].timestamp);
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// [deviation: session_alt_speeds.006] BUG-16c: the scheduler decision is a pure query (scheduler_change) that does not change state
#[test]
fn scheduler_change_is_pure_decision() {
    let base = SessionAltSpeedsTest::midnightSundayMorning();
    let noon = base + 12 * 3600;
    let mediator = SessionAltSpeedsTest__MockMediator::new();
    mediator.current_time_.set(noon);
    let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator.clone()));
    alt_speeds.set_weekdays(TR_SCHED_ALL);
    alt_speeds.set_start_minute(540);
    alt_speeds.set_end_minute(1020);
    alt_speeds.set_scheduler_enabled(true);
    assert!(alt_speeds.is_active());
    assert_eq!(alt_speeds.scheduler_change(noon), None);
    assert_eq!(alt_speeds.scheduler_change(base + 2 * 3600), Some(false));
    assert!(alt_speeds.is_active());
    assert_eq!(alt_speeds.scheduler_change(base + 2 * 3600), Some(false));
}

// [deviation: session_alt_speeds.005] BUG-16c / SESSION-B10: begin=1380, end=1500 wraps past midnight (23:00-01:00) as upstream
#[test]
fn scheduler_window_wraps_past_midnight() {
    let base = SessionAltSpeedsTest::midnightSundayMorning();
    let mediator = SessionAltSpeedsTest__MockMediator::new();
    let mut alt_speeds = tr_session_alt_speeds::new(Box::new(mediator.clone()));
    alt_speeds.set_weekdays(TR_SCHED_ALL);
    alt_speeds.set_start_minute(1380);
    alt_speeds.set_end_minute(1500);
    assert!(alt_speeds.is_active_minute(base + 30 * 60));
    assert!(alt_speeds.is_active_minute(base + 23 * 3600 + 60));
    assert!(!alt_speeds.is_active_minute(base + 2 * 3600));
}

// [deviation: session_alt_speeds.006] BUG-16c / SESSION-B12, UB-session_alt_speeds-001: an unrepresentable time is not active, no panic
#[test]
fn is_active_minute_unrepresentable_time_is_false() {
    let mediator = SessionAltSpeedsTest__MockMediator::new();
    let alt_speeds = tr_session_alt_speeds::new(Box::new(mediator.clone()));
    assert!(!alt_speeds.is_active_minute(i64::MAX));
    assert!(!alt_speeds.is_active_minute(i64::MIN));
}
