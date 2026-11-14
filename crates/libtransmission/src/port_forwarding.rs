use crate::*;
//@ upstream: libtransmission/port-forwarding.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #include <memory> // for std::unique_ptr
// [no-equivalent: #include of C++ standard library]
use crate::timer::*;
//|
//| #include "libtransmission/transmission.h" // for tr_port_forwarding_state
use crate::transmission::*;
//|
//| #include "libtransmission/net.h"
use crate::net::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| class TimerMaker;
// [no-equivalent: forward declaration]
//| }
// [no-equivalent: namespace flattened]
//|
//| class tr_port_forwarding
//| {
//| public:
// [no-equivalent: access specifier]
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] virtual tr_port advertised_peer_port() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding__Mediator below]
//|         [[nodiscard]] virtual tr_port local_peer_port() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding__Mediator below]
//|         [[nodiscard]] virtual tr_address incoming_peer_address() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding__Mediator below]
//|         [[nodiscard]] virtual libtransmission::TimerMaker& timer_maker() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding__Mediator below]
//|         virtual void on_port_forwarded(tr_port advertised_port) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding__Mediator below]
//|     };
pub trait tr_port_forwarding__Mediator {
    fn advertised_peer_port(&self) -> tr_port;
    fn local_peer_port(&self) -> tr_port;
    fn incoming_peer_address(&self) -> tr_address;
    fn timer_maker(&mut self) -> &mut dyn TimerMaker;
    fn on_port_forwarded(&mut self, advertised_port: tr_port);
}
//|
//|     [[nodiscard]] static std::unique_ptr<tr_port_forwarding> create(Mediator& mediator);
// [no-equivalent: declaration; definition in source section]
//|     virtual ~tr_port_forwarding() = default;
// [no-equivalent: destructor is implicit]
//|
//|     [[nodiscard]] virtual bool is_enabled() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding below]
//|     [[nodiscard]] virtual tr_port_forwarding_state state() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding below]
//|
//|     virtual void local_port_changed() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding below]
//|     virtual void set_enabled(bool enabled) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_port_forwarding below]
//| };
pub trait tr_port_forwarding {
    fn is_enabled(&self) -> bool;
    fn state(&self) -> tr_port_forwarding_state;
    fn local_port_changed(&mut self);
    fn set_enabled(&mut self, enabled: bool);
}

//@ upstream: libtransmission/port-forwarding.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #define LIBTRANSMISSION_PORT_FORWARDING_MODULE
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/port-forwarding-natpmp.h"
use crate::port_forwarding_natpmp::*;
//| #include "libtransmission/port-forwarding-upnp.h"
use crate::port_forwarding_upnp::*;
//| #include "libtransmission/port-forwarding.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/timer.h"
// [no-equivalent: already imported]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h" // for _()
use crate::utils::*;
// [deviation: port_forwarding.003]
use crate::shim::{cstr_to_sv, milliseconds, minutes, seconds, B};
use std::ffi::c_char;
//|
//| struct tr_upnp;
// [no-equivalent: forward declaration]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| class tr_port_forwarding_impl final : public tr_port_forwarding
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_port_forwarding_impl(Mediator& mediator)
//|         : mediator_{ mediator }
//|     {
impl tr_port_forwarding_impl {
    pub fn new(mediator: &mut dyn tr_port_forwarding__Mediator) -> Self {
        let mut this = Self {
            // [deviation: port_forwarding.004]
            // SAFETY: the mediator outlives this object, as upstream; only the lifetime is erased
            mediator_: unsafe { std::mem::transmute::<*mut (dyn tr_port_forwarding__Mediator + '_), *mut dyn tr_port_forwarding__Mediator>(mediator as *mut (dyn tr_port_forwarding__Mediator + '_)) },
            is_enabled_: false,
            is_shutting_down_: false,
            do_port_check_: false,
            natpmp_state_: TR_PORT_UNMAPPED,
            upnp_state_: TR_PORT_UNMAPPED,
            upnp_: std::ptr::null_mut(),
            natpmp_: None,
            timer_: None,
        };
//|     }
        this
    }
}
//|
//|     ~tr_port_forwarding_impl() override
//|     {
impl Drop for tr_port_forwarding_impl {
    fn drop(&mut self) {
//|         is_shutting_down_ = true;
        self.is_shutting_down_ = true;
//|         stopForwarding();
        self.stopForwarding();
//|     }
    }
}
//|
//|     tr_port_forwarding_impl(tr_port_forwarding_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_port_forwarding_impl(tr_port_forwarding_impl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_port_forwarding_impl& operator=(tr_port_forwarding_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_port_forwarding_impl& operator=(tr_port_forwarding_impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     void local_port_changed() override
//|     {
impl tr_port_forwarding_impl {
    pub fn local_port_changed(&mut self) {
//|         if (!is_enabled_)
//|         {
        if !self.is_enabled_ {
//|             return;
            return;
//|         }
        }
//|
//|         stopTimer();
        self.stopTimer();
//|         natPulse(false);
        // [deviation: port_forwarding.007]
        // SAFETY: self is the live object and is not used while natPulse runs.
        unsafe { Self::natPulse(self as *mut Self, false) };
//|         startTimer();
        self.startTimer();
//|     }
    } }
//|
//|     void set_enabled(bool enabled) override
//|     {
impl tr_port_forwarding_impl {
    pub fn set_enabled(&mut self, enabled: bool) {
//|         if (enabled)
//|         {
        if enabled {
//|             is_enabled_ = true;
            self.is_enabled_ = true;
//|             startTimer();
            self.startTimer();
//|         }
//|         else
//|         {
        } else {
//|             is_enabled_ = false;
            self.is_enabled_ = false;
//|             stopForwarding();
            self.stopForwarding();
//|         }
        }
//|     }
    } }
//|
//|     [[nodiscard]] bool is_enabled() const noexcept override
//|     {
impl tr_port_forwarding_impl {
    pub fn is_enabled(&self) -> bool {
//|         return is_enabled_;
        return self.is_enabled_;
//|     }
    } }
//|
//|     [[nodiscard]] tr_port_forwarding_state state() const noexcept override
//|     {
impl tr_port_forwarding_impl {
    pub fn state(&self) -> tr_port_forwarding_state {
//|         return std::max(natpmp_state_, upnp_state_);
        return std::cmp::max(self.natpmp_state_, self.upnp_state_);
//|     }
    } }
//|
//| private:
// [no-equivalent: access specifier]
//|     void stopTimer()
//|     {
impl tr_port_forwarding_impl {
    fn stopTimer(&mut self) {
//|         timer_.reset();
        self.timer_ = None;
//|     }
    } }
//|
//|     void stopForwarding()
//|     {
impl tr_port_forwarding_impl {
    fn stopForwarding(&mut self) {
//|         tr_logAddTrace("stopped");
        tr_logAddTrace!(b"stopped".to_vec());
//|         natPulse(false);
        // [deviation: port_forwarding.007]
        // SAFETY: self is the live object and is not used while natPulse runs.
        unsafe { Self::natPulse(self as *mut Self, false) };
//|
//|         natpmp_.reset();
        self.natpmp_ = None;
//|         natpmp_state_ = TR_PORT_UNMAPPED;
        self.natpmp_state_ = TR_PORT_UNMAPPED;
//|
//|         tr_upnpClose(upnp_);
        tr_upnpClose(self.upnp_);
//|         upnp_ = nullptr;
        self.upnp_ = std::ptr::null_mut();
//|         upnp_state_ = TR_PORT_UNMAPPED;
        self.upnp_state_ = TR_PORT_UNMAPPED;
//|
//|         stopTimer();
        self.stopTimer();
//|     }
    } }
//|
//|     void startTimer()
//|     {
impl tr_port_forwarding_impl {
    fn startTimer(&mut self) {
//|         timer_ = mediator_.timer_maker().create([this]() { this->onTimer(); });
        let this__p: *mut Self = self as *mut Self;
        // SAFETY: mediator_ outlives this object, as upstream, so timer_maker() is called on the live mediator
        self.timer_ = unsafe { (*self.mediator_).timer_maker() }.create__2(Box::new(move || {
            // [deviation: port_forwarding.007]
            // SAFETY: this__p points to this object, which owns the timer that calls this closure and so outlives it; the pointer comes from the &mut self of the call that started the timer, and onTimer reaches the object only through it with field place expressions. Strict stacked-borrows provenance across later &mut self calls is a Miri item (RULEBOOK 12).
            unsafe { Self::onTimer(this__p) }
        }));
//|         restartTimer();
        self.restartTimer();
//|     }
    } }
//|
//|     void restartTimer()
//|     {
impl tr_port_forwarding_impl {
    fn restartTimer(&mut self) {
//|         if (!timer_)
//|         {
        if self.timer_.is_none() {
//|             return;
            return;
//|         }
        }
//|
//|         // when to wake up again
//|         switch (state())
//|         {
        match self.state() {
//|         case TR_PORT_MAPPED:
//|             // if we're mapped, everything is fine... check back at `renew_time`
//|             // to renew the port forwarding if it's expired
//|             do_port_check_ = true;
            TR_PORT_MAPPED => {
                self.do_port_check_ = true;
//|             if (auto const now = tr_time(); natpmp_->renewTime() > now)
//|             {
                {
                    let now = tr_time();
                    if self.natpmp_.as_ref().unwrap().renewTime() > now {
//|                 timer_->start_single_shot(std::chrono::seconds{ natpmp_->renewTime() - now });
                        // [deviation: port_forwarding.006]
                        self.timer_.as_mut().unwrap().start_single_shot(milliseconds::from(seconds(self.natpmp_.as_ref().unwrap().renewTime() - now)));
//|             }
//|             else // ???
//|             {
                    } else {
//|                 timer_->start_single_shot(1min);
                        // [deviation: port_forwarding.006]
                        self.timer_.as_mut().unwrap().start_single_shot(milliseconds::from(minutes(1)));
//|             }
                    }
                }
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         case TR_PORT_ERROR:
//|             // some kind of an error. wait a minute and retry
//|             timer_->start_single_shot(1min);
            TR_PORT_ERROR => {
                // [deviation: port_forwarding.006]
                self.timer_.as_mut().unwrap().start_single_shot(milliseconds::from(minutes(1)));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|
//|         default:
//|             // in progress. pulse frequently.
//|             timer_->start_single_shot(333ms);
            _ => {
                self.timer_.as_mut().unwrap().start_single_shot(milliseconds(333));
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
            }
//|         }
        }
//|     }
    } }
//|
//|     void onTimer()
//|     {
impl tr_port_forwarding_impl {
    // [deviation: port_forwarding.007]
    // SAFETY: this is the live object that owns the timer calling this; no whole-object &mut is live across natPulse.
    unsafe fn onTimer(this: *mut Self) {
//|         TR_ASSERT(timer_);
        TR_ASSERT!((*this).timer_.is_some());
//|
//|         // do something
//|         natPulse(do_port_check_);
        Self::natPulse(this, (*this).do_port_check_);
//|         do_port_check_ = false;
        (*this).do_port_check_ = false;
//|
//|         // set up the timer for the next pulse
//|         restartTimer();
        (*this).restartTimer();
//|     }
    } }
//|
//|     static constexpr char const* getNatStateStr(int state)
//|     {
impl tr_port_forwarding_impl {
    fn getNatStateStr(state: tr_port_forwarding_state) -> *const c_char {
//|         switch (state)
//|         {
        match state {
//|         case TR_PORT_MAPPING:
//|             return _("Starting");
            TR_PORT_MAPPING => {
                return __!(c"Starting".as_ptr());
            }
//|
//|         case TR_PORT_MAPPED:
//|             return _("Forwarded");
            TR_PORT_MAPPED => {
                return __!(c"Forwarded".as_ptr());
            }
//|
//|         case TR_PORT_UNMAPPING:
//|             return _("Stopping");
            TR_PORT_UNMAPPING => {
                return __!(c"Stopping".as_ptr());
            }
//|
//|         case TR_PORT_UNMAPPED:
//|             return _("Not forwarded");
            TR_PORT_UNMAPPED => {
                return __!(c"Not forwarded".as_ptr());
            }
//|
//|         default:
//|             return "???";
            _ => {
                return c"???".as_ptr();
            }
//|         }
        }
//|     }
    } }
//|
//|     void natPulse(bool do_check)
//|     {
impl tr_port_forwarding_impl {
    // [deviation: port_forwarding.007]
    // SAFETY: this is the live object; only field place expressions are used through it, so no whole-object &mut is live while the mediator callbacks (which may re-enter) run.
    unsafe fn natPulse(this: *mut Self, do_check: bool) {
//|         auto const is_enabled = is_enabled_ && !is_shutting_down_;
        let is_enabled = (*this).is_enabled_ && !(*this).is_shutting_down_;
//|
//|         if (!natpmp_)
//|         {
        if (*this).natpmp_.is_none() {
//|             natpmp_ = std::make_unique<tr_natpmp>();
            (*this).natpmp_ = Some(Box::new(tr_natpmp::new()));
//|         }
        }
//|
//|         if (upnp_ == nullptr)
//|         {
        if (*this).upnp_.is_null() {
//|             upnp_ = tr_upnpInit();
            (*this).upnp_ = tr_upnpInit();
//|         }
        }
//|
//|         auto const old_state = state();
        let old_state = (*this).state();
//|
//|         auto const result = natpmp_->pulse(mediator_.local_peer_port(), is_enabled);
        // SAFETY: mediator_ outlives this object, as upstream
        let result = (*this).natpmp_.as_mut().unwrap().pulse(unsafe { (*(*this).mediator_).local_peer_port() }, is_enabled);
//|         natpmp_state_ = result.state;
        (*this).natpmp_state_ = result.state;
//|         if (!std::empty(result.local_port) && !std::empty(result.advertised_port))
//|         {
        if !result.local_port.empty() && !result.advertised_port.empty() {
//|             mediator_.on_port_forwarded(result.advertised_port);
            // SAFETY: mediator_ outlives this object, as upstream
            unsafe { (*(*this).mediator_).on_port_forwarded(result.advertised_port) };
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("Mapped private port {private_port} to public port {public_port}")),
//|                     fmt::arg("private_port", result.local_port.host()),
//|                     fmt::arg("public_port", result.advertised_port.host())));
            // [deviation: port_forwarding.001]
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Mapped private port {private_port} to public port {public_port}"), &[("private_port", &result.local_port.host() as &dyn std::fmt::Display), ("public_port", &result.advertised_port.host() as &dyn std::fmt::Display)]));
//|         }
        }
//|
//|         upnp_state_ = tr_upnpPulse(
//|             upnp_,
//|             mediator_.advertised_peer_port(),
//|             mediator_.local_peer_port(),
//|             is_enabled,
//|             do_check,
//|             mediator_.incoming_peer_address().display_name());
        (*this).upnp_state_ = tr_upnpPulse(
            // [deviation: port_forwarding.005]
            // SAFETY: upnp_ is the live upnp object owned by this object, as upstream
            unsafe { &mut *(*this).upnp_ },
            // SAFETY: mediator_ outlives this object, as upstream
            unsafe { (*(*this).mediator_).advertised_peer_port() },
            // SAFETY: mediator_ outlives this object, as upstream
            unsafe { (*(*this).mediator_).local_peer_port() },
            is_enabled,
            do_check,
            // SAFETY: mediator_ outlives this object, as upstream
            unsafe { (*(*this).mediator_).incoming_peer_address() }.display_name__2(),
        );
//|
//|         if (auto const new_state = state(); new_state != old_state)
//|         {
        {
            let new_state = (*this).state();
            if new_state != old_state {
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("State changed from '{old_state}' to '{state}'")),
//|                     fmt::arg("old_state", getNatStateStr(old_state)),
//|                     fmt::arg("state", getNatStateStr(new_state))));
                // SAFETY: getNatStateStr returns a static NUL-terminated string
                let old_state_str = unsafe { cstr_to_sv(Self::getNatStateStr(old_state)) };
                // SAFETY: getNatStateStr returns a static NUL-terminated string
                let new_state_str = unsafe { cstr_to_sv(Self::getNatStateStr(new_state)) };
                // [deviation: port_forwarding.002]
                tr_logAddInfo!(shim::fmt_runtime(__!(b"State changed from '{old_state}' to '{state}'"), &[("old_state", &B(old_state_str) as &dyn std::fmt::Display), ("state", &B(new_state_str) as &dyn std::fmt::Display)]));
//|         }
            }
        }
//|     }
    } }
//|
//|     Mediator& mediator_;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|
//|     bool is_enabled_ = false;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|     bool is_shutting_down_ = false;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|     bool do_port_check_ = false;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|
//|     tr_port_forwarding_state natpmp_state_ = TR_PORT_UNMAPPED;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|     tr_port_forwarding_state upnp_state_ = TR_PORT_UNMAPPED;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|
//|     tr_upnp* upnp_ = nullptr;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|     std::unique_ptr<tr_natpmp> natpmp_;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//|
//|     std::unique_ptr<libtransmission::Timer> timer_;
// [no-equivalent: field; see struct tr_port_forwarding_impl below]
//| };
// [gap: drop order]
#[repr(C)]
pub struct tr_port_forwarding_impl {
    timer_: Option<Box<dyn Timer>>,
    natpmp_: Option<Box<tr_natpmp>>,
    upnp_: *mut tr_upnp,
    upnp_state_: tr_port_forwarding_state,
    natpmp_state_: tr_port_forwarding_state,
    do_port_check_: bool,
    is_shutting_down_: bool,
    is_enabled_: bool,
    mediator_: *mut dyn tr_port_forwarding__Mediator,
}
impl tr_port_forwarding for tr_port_forwarding_impl {
    fn local_port_changed(&mut self) {
        tr_port_forwarding_impl::local_port_changed(self)
    }
    fn set_enabled(&mut self, enabled: bool) {
        tr_port_forwarding_impl::set_enabled(self, enabled)
    }
    fn is_enabled(&self) -> bool {
        tr_port_forwarding_impl::is_enabled(self)
    }
    fn state(&self) -> tr_port_forwarding_state {
        tr_port_forwarding_impl::state(self)
    }
}

//|
//| std::unique_ptr<tr_port_forwarding> tr_port_forwarding::create(Mediator& mediator)
//| {
impl dyn tr_port_forwarding {
    pub fn create(mediator: &mut dyn tr_port_forwarding__Mediator) -> Option<Box<dyn tr_port_forwarding>> {
//|     return std::make_unique<tr_port_forwarding_impl>(mediator);
        return Some(Box::new(tr_port_forwarding_impl::new(mediator)) as Box<dyn tr_port_forwarding>);
//| }
    } }
