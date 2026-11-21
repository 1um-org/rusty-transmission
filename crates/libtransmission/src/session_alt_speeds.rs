use crate::*;
//@ upstream: libtransmission/session-alt-speeds.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <bitset>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // for time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h" // for TR_SCHED_ALL
use crate::transmission::*;
//|
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/serializer.h"
use crate::serializer::*;
//| #include "libtransmission/values.h"
use crate::values::*;
//|
//| struct tr_variant;
// [no-equivalent: forward declaration]
use crate::variant::*;
//|
//| /** Manages alternate speed limits and a scheduler to auto-toggle them. */
//| class tr_session_alt_speeds
//| {
//|     using Speed = libtransmission::Values::Speed;
pub type tr_session_alt_speeds__Speed = Speed;
//|
//| public:
// [no-equivalent: access specifier]
//|     class Settings final
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         Settings() = default;
impl tr_session_alt_speeds__Settings {
    pub fn new() -> Self {
        let mut this = Self {
            is_active: false,
            scheduler_enabled: false,
            minute_begin: 540,
            minute_end: 1020,
            speed_down_kbyps: 50,
            speed_up_kbyps: 50,
            use_on_these_weekdays: TR_SCHED_ALL.0 as usize,
        };
        this
    }
}
//|
//|         explicit Settings(tr_variant const& src)
//|         {
impl tr_session_alt_speeds__Settings {
    pub fn new__2(src: &tr_variant) -> Self {
        let mut this = Self {
            is_active: false,
            scheduler_enabled: false,
            minute_begin: 540,
            minute_end: 1020,
            speed_down_kbyps: 50,
            speed_up_kbyps: 50,
            use_on_these_weekdays: TR_SCHED_ALL.0 as usize,
        };
//|             load(src);
        this.load(src);
//|         }
        this
    }
}
//|
//|         void load(tr_variant const& src)
//|         {
impl tr_session_alt_speeds__Settings {
    pub fn load(&mut self, src: &tr_variant) {
//|             libtransmission::serializer::load(*this, Fields, src);
        load(self, &tr_session_alt_speeds__Settings::Fields, src);
//|         }
    }
}
//|
//|         [[nodiscard]] tr_variant::Map save() const
//|         {
impl tr_session_alt_speeds__Settings {
    pub fn save(&self) -> tr_variant__Map {
//|             return libtransmission::serializer::save(*this, Fields);
        return save(self, &tr_session_alt_speeds__Settings::Fields);
//|         }
    }
}
//|
//|         // NB: When adding a field here, you must also add it to
//|         // `Fields` if you want it to be in session-settings.json
//|         bool is_active = false;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|         bool scheduler_enabled = false; // whether alt speeds toggle on and off on schedule
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|         size_t minute_begin = 540U; // minutes past midnight; 9AM
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|         size_t minute_end = 1020U; // minutes past midnight; 5PM
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|         size_t speed_down_kbyps = 50U;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|         size_t speed_up_kbyps = 50U;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|         size_t use_on_these_weekdays = TR_SCHED_ALL;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|
//|     private:
// [no-equivalent: access specifier]
//|         template<auto MemberPtr>
//|         using Field = libtransmission::serializer::Field<MemberPtr>;
pub type tr_session_alt_speeds__Settings__Field<MemberPtr> = Field<MemberPtr>;
//|
//|         static constexpr auto Fields = std::tuple{
//|             Field<&Settings::is_active>{ TR_KEY_alt_speed_enabled },
//|             Field<&Settings::speed_up_kbyps>{ TR_KEY_alt_speed_up },
//|             Field<&Settings::speed_down_kbyps>{ TR_KEY_alt_speed_down },
//|             Field<&Settings::scheduler_enabled>{ TR_KEY_alt_speed_time_enabled },
//|             Field<&Settings::use_on_these_weekdays>{ TR_KEY_alt_speed_time_day },
//|             Field<&Settings::minute_begin>{ TR_KEY_alt_speed_time_begin },
//|             Field<&Settings::minute_end>{ TR_KEY_alt_speed_time_end },
//|         };
// [gap: constexpr Field(Key) constructor; Field::new is not a const fn in Rust, so the const Fields tuple is built from Field struct literals]
impl tr_session_alt_speeds__Settings {
    // [deviation: session_alt_speeds.003]
    const Fields: (
        Field<tr_session_alt_speeds__Settings__is_active>,
        Field<tr_session_alt_speeds__Settings__speed_up_kbyps>,
        Field<tr_session_alt_speeds__Settings__speed_down_kbyps>,
        Field<tr_session_alt_speeds__Settings__scheduler_enabled>,
        Field<tr_session_alt_speeds__Settings__use_on_these_weekdays>,
        Field<tr_session_alt_speeds__Settings__minute_begin>,
        Field<tr_session_alt_speeds__Settings__minute_end>,
    ) = (
        Field { key: TR_KEY_alt_speed_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_alt_speed_up, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_alt_speed_down, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_alt_speed_time_enabled, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_alt_speed_time_day, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_alt_speed_time_begin, _phantom: std::marker::PhantomData },
        Field { key: TR_KEY_alt_speed_time_end, _phantom: std::marker::PhantomData },
    );
}
struct tr_session_alt_speeds__Settings__is_active;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__is_active {
    type Owner = tr_session_alt_speeds__Settings;
    type T = bool;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &bool {
        &owner.is_active
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut bool {
        &mut owner.is_active
    }
}
struct tr_session_alt_speeds__Settings__speed_up_kbyps;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__speed_up_kbyps {
    type Owner = tr_session_alt_speeds__Settings;
    type T = usize;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &usize {
        &owner.speed_up_kbyps
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut usize {
        &mut owner.speed_up_kbyps
    }
}
struct tr_session_alt_speeds__Settings__speed_down_kbyps;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__speed_down_kbyps {
    type Owner = tr_session_alt_speeds__Settings;
    type T = usize;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &usize {
        &owner.speed_down_kbyps
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut usize {
        &mut owner.speed_down_kbyps
    }
}
struct tr_session_alt_speeds__Settings__scheduler_enabled;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__scheduler_enabled {
    type Owner = tr_session_alt_speeds__Settings;
    type T = bool;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &bool {
        &owner.scheduler_enabled
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut bool {
        &mut owner.scheduler_enabled
    }
}
struct tr_session_alt_speeds__Settings__use_on_these_weekdays;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__use_on_these_weekdays {
    type Owner = tr_session_alt_speeds__Settings;
    type T = usize;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &usize {
        &owner.use_on_these_weekdays
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut usize {
        &mut owner.use_on_these_weekdays
    }
}
struct tr_session_alt_speeds__Settings__minute_begin;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__minute_begin {
    type Owner = tr_session_alt_speeds__Settings;
    type T = usize;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &usize {
        &owner.minute_begin
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut usize {
        &mut owner.minute_begin
    }
}
struct tr_session_alt_speeds__Settings__minute_end;
impl Field__MemberPtr for tr_session_alt_speeds__Settings__minute_end {
    type Owner = tr_session_alt_speeds__Settings;
    type T = usize;
    fn member(owner: &tr_session_alt_speeds__Settings) -> &usize {
        &owner.minute_end
    }
    fn member_mut(owner: &mut tr_session_alt_speeds__Settings) -> &mut usize {
        &mut owner.minute_end
    }
}
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_session_alt_speeds__Settings {
    pub is_active: bool,
    pub scheduler_enabled: bool,
    pub minute_begin: usize,
    pub minute_end: usize,
    pub speed_down_kbyps: usize,
    pub speed_up_kbyps: usize,
    pub use_on_these_weekdays: usize,
}
impl Default for tr_session_alt_speeds__Settings {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     enum class ChangeReason : uint8_t
//|     {
//|         User,
impl tr_session_alt_speeds__ChangeReason {
    pub const User: tr_session_alt_speeds__ChangeReason = tr_session_alt_speeds__ChangeReason(0);
}
//|         Scheduler,
impl tr_session_alt_speeds__ChangeReason {
    pub const Scheduler: tr_session_alt_speeds__ChangeReason = tr_session_alt_speeds__ChangeReason(tr_session_alt_speeds__ChangeReason::User.0 + 1);
}
//|         LoadSettings
impl tr_session_alt_speeds__ChangeReason {
    pub const LoadSettings: tr_session_alt_speeds__ChangeReason = tr_session_alt_speeds__ChangeReason(tr_session_alt_speeds__ChangeReason::Scheduler.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_session_alt_speeds__ChangeReason(pub u8);
//|
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         virtual ~Mediator() noexcept = default;
// [no-equivalent: destructor is implicit]
//|
//|         using ChangeReason = tr_session_alt_speeds::ChangeReason;
pub type tr_session_alt_speeds__Mediator__ChangeReason = tr_session_alt_speeds__ChangeReason;
//|         virtual void is_active_changed(bool is_active, ChangeReason reason) = 0;
// [no-equivalent: pure virtual; implemented in tr_session__AltSpeedMediator]
//|
//|         [[nodiscard]] virtual time_t time() = 0;
// [no-equivalent: pure virtual; implemented in tr_session__AltSpeedMediator]
//|     };
pub trait tr_session_alt_speeds__Mediator {
    // [deviation: session_alt_speeds.007] RW-19b S1 (32c): `&self`, so a callback that re-enters the object reborrows the mediator shared only
    fn is_active_changed(&self, is_active: bool, reason: tr_session_alt_speeds__Mediator__ChangeReason);
    fn time(&mut self) -> i64;
}
//|
//|     explicit tr_session_alt_speeds(Mediator& mediator) noexcept
//|         : mediator_{ mediator }
//|     {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.007] SESSION-B11 (BUG-16c Miri): the object owns its mediator, no erased-lifetime pointer
    pub fn new(mediator: Box<dyn tr_session_alt_speeds__Mediator>) -> Self {
        let mut this = Self {
            // [deviation: session_alt_speeds.002]
            // [deviation: session_alt_speeds.002] SESSION-B11: the 'static bound on the trait object makes this a plain pointer cast, no lifetime-erasing transmute
            mediator_: mediator,
            settings_: tr_session_alt_speeds__Settings::new(),
            minutes_: [false; 10080],
            scheduler_set_is_active_to_: None,
        };
//|     }
        this
    } }
//|
//|     void load(Settings&& settings);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& settings() const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn settings(&self) -> &tr_session_alt_speeds__Settings {
//|         return settings_;
        return &self.settings_;
//|     }
    } }
//|
//|     [[nodiscard]] constexpr bool is_active() const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn is_active(&self) -> bool {
//|         return settings().is_active;
        return self.settings().is_active;
//|     }
    } }
//|
//|     void check_scheduler();
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_scheduler_enabled(bool enabled)
//|     {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.009] RW-19b S1 (item 32): the session's field goes through `set_scheduler_enabled_decide` and the
    // raw caller applies the decision (no `&mut Self` protected across the mediator); this is decide + apply
    pub fn set_scheduler_enabled(&mut self, enabled: bool) {
        let d = self.set_scheduler_enabled_decide(enabled);
        if let Some(a) = d {
            self.set_active(a, tr_session_alt_speeds__ChangeReason::Scheduler);
        }
    }
    // [deviation: session_alt_speeds.009] field write, then update_scheduler, same order; returns the scheduler's decision
    #[must_use]
    pub(crate) fn set_scheduler_enabled_decide(&mut self, enabled: bool) -> Option<bool> {
//|         settings_.scheduler_enabled = enabled;
        self.settings_.scheduler_enabled = enabled;
//|         update_scheduler();
        self.update_scheduler()
//|     }
    } }
//|
//|     // return true iff the scheduler will turn alt speeds on/off
//|     [[nodiscard]] constexpr auto is_scheduler_enabled() const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn is_scheduler_enabled(&self) -> bool {
//|         return settings().scheduler_enabled;
        return self.settings().scheduler_enabled;
//|     }
    } }
//|
//|     void set_start_minute(size_t minute)
//|     {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.009] RW-19b S1 (item 32): the session's field goes through `set_start_minute_decide` and the
    // raw caller applies the decision (no `&mut Self` protected across the mediator); this is decide + apply
    pub fn set_start_minute(&mut self, minute: usize) {
        let d = self.set_start_minute_decide(minute);
        if let Some(a) = d {
            self.set_active(a, tr_session_alt_speeds__ChangeReason::Scheduler);
        }
    }
    // [deviation: session_alt_speeds.009] field write, then update_scheduler, same order; returns the scheduler's decision
    #[must_use]
    pub(crate) fn set_start_minute_decide(&mut self, minute: usize) -> Option<bool> {
//|         settings_.minute_begin = minute;
        self.settings_.minute_begin = minute;
//|         update_scheduler();
        self.update_scheduler()
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto start_minute() const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn start_minute(&self) -> usize {
//|         return settings().minute_begin;
        return self.settings().minute_begin;
//|     }
    } }
//|
//|     void set_end_minute(size_t minute)
//|     {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.009] RW-19b S1 (item 32): the session's field goes through `set_end_minute_decide` and the
    // raw caller applies the decision (no `&mut Self` protected across the mediator); this is decide + apply
    pub fn set_end_minute(&mut self, minute: usize) {
        let d = self.set_end_minute_decide(minute);
        if let Some(a) = d {
            self.set_active(a, tr_session_alt_speeds__ChangeReason::Scheduler);
        }
    }
    // [deviation: session_alt_speeds.009] field write, then update_scheduler, same order; returns the scheduler's decision
    #[must_use]
    pub(crate) fn set_end_minute_decide(&mut self, minute: usize) -> Option<bool> {
//|         settings_.minute_end = minute;
        self.settings_.minute_end = minute;
//|         update_scheduler();
        self.update_scheduler()
//|     }
    } }
//|
//|     [[nodiscard]] constexpr auto end_minute() const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn end_minute(&self) -> usize {
//|         return settings().minute_end;
        return self.settings().minute_end;
//|     }
    } }
//|
//|     void set_weekdays(tr_sched_day days)
//|     {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.009] RW-19b S1 (item 32): the session's field goes through `set_weekdays_decide` and the
    // raw caller applies the decision (no `&mut Self` protected across the mediator); this is decide + apply
    pub fn set_weekdays(&mut self, days: tr_sched_day) {
        let d = self.set_weekdays_decide(days);
        if let Some(a) = d {
            self.set_active(a, tr_session_alt_speeds__ChangeReason::Scheduler);
        }
    }
    // [deviation: session_alt_speeds.009] field write, then update_scheduler, same order; returns the scheduler's decision
    #[must_use]
    pub(crate) fn set_weekdays_decide(&mut self, days: tr_sched_day) -> Option<bool> {
//|         settings_.use_on_these_weekdays = days;
        self.settings_.use_on_these_weekdays = days.0 as usize;
//|         update_scheduler();
        self.update_scheduler()
//|     }
    } }
//|
//|     [[nodiscard]] constexpr tr_sched_day weekdays() const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn weekdays(&self) -> tr_sched_day {
//|         return static_cast<tr_sched_day>(settings().use_on_these_weekdays);
        return tr_sched_day(self.settings().use_on_these_weekdays as u8);
//|     }
    } }
//|
//|     [[nodiscard]] auto speed_limit(tr_direction const dir) const noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn speed_limit(&self, dir: tr_direction) -> tr_session_alt_speeds__Speed {
//|         auto const kbyps = dir == TR_DOWN ? settings().speed_down_kbyps : settings().speed_up_kbyps;
        let kbyps: usize = if dir == TR_DOWN { self.settings().speed_down_kbyps } else { self.settings().speed_up_kbyps };
//|         return Speed{ kbyps, Speed::Units::KByps };
        return tr_session_alt_speeds__Speed::new__2(kbyps as u64, SpeedUnits::KByps);
//|     }
    } }
//|
//|     constexpr void set_speed_limit(tr_direction dir, Speed const limit) noexcept
//|     {
impl tr_session_alt_speeds {
    pub fn set_speed_limit(&mut self, dir: tr_direction, limit: tr_session_alt_speeds__Speed) {
//|         if (dir == TR_DOWN)
//|         {
        if dir == TR_DOWN {
//|             settings_.speed_down_kbyps = limit.count(Speed::Units::KByps);
            self.settings_.speed_down_kbyps = limit.count(SpeedUnits::KByps) as usize;
//|         }
//|         else
//|         {
        } else {
//|             settings_.speed_up_kbyps = limit.count(Speed::Units::KByps);
            self.settings_.speed_up_kbyps = limit.count(SpeedUnits::KByps) as usize;
//|         }
        }
//|     }
    } }
//|
//|     void set_active(bool active, ChangeReason reason)
//|     {
impl tr_session_alt_speeds {
    pub fn set_active(&mut self, active: bool, reason: tr_session_alt_speeds__ChangeReason) {
//|         set_active(active, reason, false);
        // [deviation: session_alt_speeds.004]
        // SAFETY: `self` is the live object and is not used again after this call (D-075(e))
        unsafe { Self::set_active__2(self as *mut Self, active, reason, false) };
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|
//|     Settings settings_;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|
//|     void update_scheduler();
// [no-equivalent: declaration; definition in source section]
//|     void update_minutes();
// [no-equivalent: declaration; definition in source section]
//|     void set_active(bool active, ChangeReason reason, bool force);
// [no-equivalent: declaration; definition in source section]
//|
//|     // whether `time` hits in one of the `minutes_` that is true
//|     [[nodiscard]] bool is_active_minute(time_t time) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     static int constexpr MinutesPerHour = 60;
impl tr_session_alt_speeds {
    const MinutesPerHour: i32 = 60;
}
//|     static int constexpr MinutesPerDay = MinutesPerHour * 24;
impl tr_session_alt_speeds {
    const MinutesPerDay: i32 = tr_session_alt_speeds::MinutesPerHour * 24;
}
//|     static int constexpr MinutesPerWeek = MinutesPerDay * 7;
impl tr_session_alt_speeds {
    const MinutesPerWeek: i32 = tr_session_alt_speeds::MinutesPerDay * 7;
}
//|
//|     // bitfield of all the minutes in a week.
//|     // Each bit's value indicates whether the scheduler wants
//|     // alt speeds on or off at that given minute.
//|     std::bitset<10080> minutes_;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//|
//|     // recent change that was made by the scheduler
//|     std::optional<bool> scheduler_set_is_active_to_;
// [no-equivalent: field; see struct tr_session_alt_speeds__Settings below]
//| };
// [gap: stl std::bitset<10080>; a fixed bool array with set/reset/test as array writes and reads]
#[repr(C)]
pub struct tr_session_alt_speeds {
    // [deviation: session_alt_speeds.007] owned; the type is no longer Copy/Clone/Debug
    mediator_: Box<dyn tr_session_alt_speeds__Mediator>,
    settings_: tr_session_alt_speeds__Settings,
    minutes_: [bool; 10080],
    scheduler_set_is_active_to_: Option<bool>,
}

//@ upstream: libtransmission/session-alt-speeds.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
use libc;
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/chrono.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/session-alt-speeds.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/utils.h" // for _()
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| void tr_session_alt_speeds::load(Settings&& settings)
//| {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.008] raw receiver: the forced set_active__2 calls the mediator, which reaches this
    // object through its owner (the session), so no `&mut Self` is held across it (RW-19 S3, item 31).
    /// # Safety
    /// `this` must point at a live object with no reference to it live across the call.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub(crate) unsafe fn load(this: *mut Self, settings: tr_session_alt_speeds__Settings) {
        // [deviation: session_alt_speeds.004]
        // SAFETY: `this` is live (fn contract); the field write and update_scheduler's `&mut` end with their statements,
        // and both set_active__2 calls take the raw pointer (D-075(e))
        unsafe {
//|     settings_ = std::move(settings);
        (*this).settings_ = settings;
//|     update_scheduler();
        // [deviation: session_alt_speeds.009] the scheduler's decision is applied here, on the raw pointer, before the forced set
        let d = (*this).update_scheduler();
        if let Some(a) = d {
            Self::set_active__2(this, a, tr_session_alt_speeds__ChangeReason::Scheduler, false);
        }
//|     set_active(settings_.is_active, ChangeReason::LoadSettings, true);
        Self::set_active__2(this, (*this).settings_.is_active, tr_session_alt_speeds__ChangeReason::LoadSettings, true);
        }
//| }
    } }
//|
//| void tr_session_alt_speeds::update_minutes()
//| {
impl tr_session_alt_speeds {
    fn update_minutes(&mut self) {
//|     minutes_.reset();
        self.minutes_ = [false; 10080];
//|
//|     for (int day = 0; day < 7; ++day)
//|     {
        { let mut day: i32 = 0; while day < 7 {
//|         if ((static_cast<tr_sched_day>(settings_.use_on_these_weekdays) & (1 << day)) != 0)
//|         {
            if ((tr_sched_day(self.settings_.use_on_these_weekdays as u8).0 as i32) & (1 << day)) != 0 {
//|             auto const begin = settings_.minute_begin;
            // [deviation: session_alt_speeds.005]
            // [p6-fix: UB-rpc-400] a negative RPC value arrives as a huge size_t; upstream arithmetic is kept (values above 1440 wrap into the next day) and only the loop end is bounded below
            let minute_begin_c: usize = self.settings_.minute_begin;
            let minute_end_c: usize = self.settings_.minute_end;
            let begin: usize = minute_begin_c;
//|             auto const end = settings_.minute_end > settings_.minute_begin ? settings_.minute_end :
//|                                                                              settings_.minute_end + MinutesPerDay;
            let end: usize = if minute_end_c > minute_begin_c { minute_end_c } else { minute_end_c.wrapping_add(tr_session_alt_speeds::MinutesPerDay as usize) }; // [p6-fix: UB-rpc-400]
            let end: usize = end.min(begin.saturating_add(tr_session_alt_speeds::MinutesPerWeek as usize)); // [deviation: session_alt_speeds.005] SESSION-B10: bounded loop end.min(begin + MinutesPerWeek); extra iterations repeat modulo the week, so the bitset equals upstream
//|             for (auto i = begin; i < end; ++i)
//|             {
            { let mut i: usize = begin; while i < end {
//|                 minutes_.set((i + day * MinutesPerDay) % MinutesPerWeek);
                self.minutes_[(i.wrapping_add((day * tr_session_alt_speeds::MinutesPerDay) as usize)) % (tr_session_alt_speeds::MinutesPerWeek as usize)] = true;
//|             }
                i = i.wrapping_add(1); } }
//|         }
            }
//|     }
        day += 1; } }
//| }
    } }
//|
//| void tr_session_alt_speeds::update_scheduler()
//| {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.009] returns the scheduler's decision; the caller applies it
    #[must_use]
    fn update_scheduler(&mut self) -> Option<bool> {
//|     update_minutes();
        self.update_minutes();
//|     scheduler_set_is_active_to_.reset();
        self.scheduler_set_is_active_to_ = None;
//|     check_scheduler();
        self.check_scheduler_decide_()
//| }
    } }
//|
//| void tr_session_alt_speeds::check_scheduler()
//| {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.009] RW-19b S1 (item 32): today's check_scheduler body, returning the decision
    // where set_active stood; check_scheduler below applies it, the session's raw callers apply it on the field place
    #[must_use]
    pub(crate) fn check_scheduler_decide_(&mut self) -> Option<bool> {
//|     if (!is_scheduler_enabled())
//|     {
        if !self.is_scheduler_enabled() {
//|         return;
            return None;
//|     }
        }
//|
//|     if (auto const active = is_active_minute(mediator_.time());
//|         !scheduler_set_is_active_to_ || scheduler_set_is_active_to_ != active)
//|     {
        // [deviation: session_alt_speeds.006] BUG-16c: decision is the pure scheduler_change(); this only applies it
        // [deviation: session_alt_speeds.007] the mediator is owned, no raw deref
        let now: i64 = self.mediator_.time();
        if let Some(active) = self.scheduler_change(now) {
//|         tr_logAddInfo(active ? _("Time to turn on turtle mode") : _("Time to turn off turtle mode"));
        // [deviation: session_alt_speeds.001]
        tr_logAddInfo!(if active { bformat!("Time to turn on turtle mode") } else { bformat!("Time to turn off turtle mode") });
//|         scheduler_set_is_active_to_ = active;
            self.scheduler_set_is_active_to_ = Some(active);
//|         set_active(active, ChangeReason::Scheduler);
            // [deviation: session_alt_speeds.009] the decision is returned; the caller runs set_active(active, Scheduler)
            return Some(active);
//|     }
        }
        None
//| }
    }
    // [deviation: session_alt_speeds.009] upstream check_scheduler for a standalone object: decide + apply. The
    // session's field goes through check_scheduler_decide_ (on_now_timer applies it on the raw pointer)
    pub fn check_scheduler(&mut self) {
        let d = self.check_scheduler_decide_();
        if let Some(a) = d {
            self.set_active(a, tr_session_alt_speeds__ChangeReason::Scheduler);
        }
    }
}
//|
// [deviation: session_alt_speeds.006] pure decision for check_scheduler: Some(new state) when the schedule wants a change at `now_local`
impl tr_session_alt_speeds {
    pub(crate) fn scheduler_change(&self, now_local: i64) -> Option<bool> {
        if !self.is_scheduler_enabled() {
            return None;
        }
        let active = self.is_active_minute(now_local);
        if self.scheduler_set_is_active_to_ != Some(active) { Some(active) } else { None }
    }
    // RW-19b S0 test hook (golden G32c): forgets the scheduler's last decision, as update_scheduler's reset does.
    #[cfg(test)]
    pub(crate) fn rw19b_forget_scheduler_record(&mut self) {
        self.scheduler_set_is_active_to_ = None;
    }
}
//| void tr_session_alt_speeds::set_active(bool active, ChangeReason reason, bool force)
//| {
impl tr_session_alt_speeds {
    // [deviation: session_alt_speeds.004]
    /// # Safety
    /// `this` must point at a live object; no reference to the whole object may be live across the call (the mediator
    /// may reach it through another pointer).
    // SAFETY: callers pass a pointer to a live object; only field place expressions are used and no `&mut` to the whole object is live across the mediator call, which may reach this object through another pointer (D-075(e))
    pub(crate) unsafe fn set_active__2(this: *mut Self, active: bool, reason: tr_session_alt_speeds__ChangeReason, force: bool) {
//|     if (auto& tgt = settings_.is_active; force || tgt != active)
//|     {
        // SAFETY: `this` points to a live object (see the function note)
        if force || unsafe { (*this).settings_.is_active } != active {
//|         tgt = active;
            // SAFETY: `this` points to a live object (see the function note)
            unsafe { (*this).settings_.is_active = active };
//|         mediator_.is_active_changed(tgt, reason);
            // SAFETY: `this` is live; only the owned mediator field is borrowed across the call (the flag is read first), so a mediator reaching other fields through another pointer does not alias it
            // [deviation: session_alt_speeds.007] the mediator is owned
            unsafe {
                let is_active = (*this).settings_.is_active;
                (*this).mediator_.is_active_changed(is_active, reason)
            };
//|     }
        }
//| }
    } }
//|
//| [[nodiscard]] bool tr_session_alt_speeds::is_active_minute(time_t time) const noexcept
//| {
impl tr_session_alt_speeds {
    pub(crate) fn is_active_minute(&self, time: i64) -> bool {
//|     auto const tm = *std::localtime(&time);
    // [upstream-bug: UB-session_alt_speeds-001]
    // [deviation: session_alt_speeds.006] BUG-16c / SESSION-B12: localtime_r into a zeroed tm, time converted to time_t without assuming 64 bits, any failure is "not active"
    let Ok(t) = libc::time_t::try_from(time) else { return false };
    // SAFETY: tm is a valid zeroed out-parameter owned by this frame; localtime_r returns null on failure and then tm is not used
    let tm = unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&t, &mut tm).is_null() {
            return false;
        }
        tm
    };
//|
//|     size_t minute_of_the_week = (tm.tm_wday * MinutesPerDay) + (tm.tm_hour * MinutesPerHour) + tm.tm_min;
    let mut minute_of_the_week: usize = ((tm.tm_wday * tr_session_alt_speeds::MinutesPerDay) + (tm.tm_hour * tr_session_alt_speeds::MinutesPerHour) + tm.tm_min) as usize;
//|
//|     if (minute_of_the_week >= MinutesPerWeek) /* leap minutes? */
//|     {
    if minute_of_the_week >= tr_session_alt_speeds::MinutesPerWeek as usize {
//|         minute_of_the_week = MinutesPerWeek - 1;
        minute_of_the_week = (tr_session_alt_speeds::MinutesPerWeek - 1) as usize;
//|     }
    }
//|
//|     return minutes_.test(minute_of_the_week);
    return self.minutes_[minute_of_the_week];
//| }
} }
