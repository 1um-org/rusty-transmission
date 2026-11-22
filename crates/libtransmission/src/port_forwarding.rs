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
    // [deviation: timer.001] RW-19 S5 (RW-17b): `&self` returning `&dyn TimerMaker` (upstream non-const pure virtual)
    fn timer_maker(&self) -> &dyn TimerMaker;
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
use crate::shim::{milliseconds, minutes, seconds, B};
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
    // BUG-43b (DHT-UDP-B2/B3): returns the leaked root pointer; the handle (tr_port_forwarding_handle) and the timer closure hold this one pointer, the Box is rebuilt only in the handle's Drop. The mediator is owned (no transmute).
    pub fn new_raw(mediator: Box<dyn tr_port_forwarding__Mediator>) -> *mut Self {
        let this = Self {
            self_: std::ptr::null_mut(),
            // [deviation: port_forwarding.004]
            mediator_: mediator,
            is_enabled_: false,
            is_shutting_down_: false,
            do_port_check_: false,
            natpmp_state_: TR_PORT_UNMAPPED,
            upnp_state_: TR_PORT_UNMAPPED,
            upnp_: None,
            natpmp_: None,
            timer_: None,
        };
        let root = Box::into_raw(Box::new(this));
        // SAFETY: root was just boxed above and is live; no other reference exists yet.
        unsafe { (*root).self_ = root };
//|     }
        root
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
        tr_upnpClose(self.upnp_.take());
//|         upnp_ = nullptr;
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
        // the closure captures the root pointer made once in new_raw, not a pointer derived from this transient &mut self
        // [deviation: timer.002] BUG-95: the timer closure must be Send; the root pointer travels as a SendPtr (a bare address)
        let this__sp = crate::shim::SendPtr::new(self.self_);
        self.timer_ = self.mediator_.timer_maker().create__2(Box::new(move || {
            // [deviation: port_forwarding.007]
            // SAFETY: this__sp holds the root pointer of the object that owns the timer calling this closure, so it outlives it; the owner handle never turns it back into a Box before Drop, and onTimer reaches the object only through it. The timer is made and fires on the session thread.
            unsafe { Self::onTimer(this__sp.get()) }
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
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        TR_ASSERT!(unsafe { (*this).timer_.is_some() });
//|
//|         // do something
//|         natPulse(do_port_check_);
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        unsafe { Self::natPulse(this, (*this).do_port_check_) };
//|         do_port_check_ = false;
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        unsafe { (*this).do_port_check_ = false; }
//|
//|         // set up the timer for the next pulse
//|         restartTimer();
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        unsafe { (*this).restartTimer(); }
//|     }
    } }
//|
//|     static constexpr char const* getNatStateStr(int state)
//|     {
impl tr_port_forwarding_impl {
    fn getNatStateStr(state: tr_port_forwarding_state) -> &'static str {
//|         switch (state)
//|         {
        match state {
//|         case TR_PORT_MAPPING:
//|             return _("Starting");
            TR_PORT_MAPPING => {
                return __!("Starting");
            }
//|
//|         case TR_PORT_MAPPED:
//|             return _("Forwarded");
            TR_PORT_MAPPED => {
                return __!("Forwarded");
            }
//|
//|         case TR_PORT_UNMAPPING:
//|             return _("Stopping");
            TR_PORT_UNMAPPING => {
                return __!("Stopping");
            }
//|
//|         case TR_PORT_UNMAPPED:
//|             return _("Not forwarded");
            TR_PORT_UNMAPPED => {
                return __!("Not forwarded");
            }
//|
//|         default:
//|             return "???";
            _ => {
                return "???";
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
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        let is_enabled = unsafe { (*this).is_enabled_ && !(*this).is_shutting_down_ };
//|
//|         if (!natpmp_)
//|         {
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        if unsafe { (*this).natpmp_.is_none() } {
//|             natpmp_ = std::make_unique<tr_natpmp>();
            // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
            unsafe { (*this).natpmp_ = Some(Box::new(tr_natpmp::new())); }
//|         }
        }
//|
//|         if (upnp_ == nullptr)
//|         {
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        if unsafe { (*this).upnp_.is_none() } {
//|             upnp_ = tr_upnpInit();
            // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
            unsafe { (*this).upnp_ = Some(tr_upnpInit()); }
//|         }
        }
//|
//|         auto const old_state = state();
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        let old_state = unsafe { (*this).state() };
//|
//|         auto const result = natpmp_->pulse(mediator_.local_peer_port(), is_enabled);
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        let result = unsafe { (*this).natpmp_.as_mut().unwrap().pulse((*this).mediator_.local_peer_port(), is_enabled) };
//|         natpmp_state_ = result.state;
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
        unsafe { (*this).natpmp_state_ = result.state; }
//|         if (!std::empty(result.local_port) && !std::empty(result.advertised_port))
//|         {
        if !result.local_port.empty() && !result.advertised_port.empty() {
//|             mediator_.on_port_forwarded(result.advertised_port);
            // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
            unsafe { (*this).mediator_.on_port_forwarded(result.advertised_port); }
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("Mapped private port {private_port} to public port {public_port}")),
//|                     fmt::arg("private_port", result.local_port.host()),
//|                     fmt::arg("public_port", result.advertised_port.host())));
            // [deviation: port_forwarding.001]
            tr_logAddInfo!(shim::fmt_runtime(__!(b"Mapped private port {private_port} to public port {public_port}"), &[("private_port", &result.local_port.host()), ("public_port", &result.advertised_port.host())]));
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
        // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn); no &mut to the whole object is live.
        unsafe { (*this).upnp_state_ = tr_upnpPulse(
            // [deviation: port_forwarding.005]
            (*this).upnp_.as_mut().unwrap(),
            (*this).mediator_.advertised_peer_port(),
            (*this).mediator_.local_peer_port(),
            is_enabled,
            do_check,
            (*this).mediator_.incoming_peer_address().display_name__2(),
        ); }
//|
//|         if (auto const new_state = state(); new_state != old_state)
//|         {
        {
            // SAFETY: `this` is the live object, per this fn's caller contract (SAFETY comment on the fn).
            let new_state = unsafe { (*this).state() };
            if new_state != old_state {
//|             tr_logAddInfo(
//|                 fmt::format(
//|                     fmt::runtime(_("State changed from '{old_state}' to '{state}'")),
//|                     fmt::arg("old_state", getNatStateStr(old_state)),
//|                     fmt::arg("state", getNatStateStr(new_state))));
                let old_state_str = Self::getNatStateStr(old_state).as_bytes();
                let new_state_str = Self::getNatStateStr(new_state).as_bytes();
                // [deviation: port_forwarding.002]
                tr_logAddInfo!(shim::fmt_runtime(__!(b"State changed from '{old_state}' to '{state}'"), &[("old_state", &B(old_state_str)), ("state", &B(new_state_str))]));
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
    // the root pointer (Box::into_raw in new_raw), used by the timer closure
    self_: *mut tr_port_forwarding_impl,
    timer_: Option<Box<dyn Timer>>,
    natpmp_: Option<Box<tr_natpmp>>,
    upnp_: Option<Box<tr_upnp>>,
    upnp_state_: tr_port_forwarding_state,
    natpmp_state_: tr_port_forwarding_state,
    do_port_check_: bool,
    is_shutting_down_: bool,
    is_enabled_: bool,
    // owned; declared last so it is dropped after the timer
    mediator_: Box<dyn tr_port_forwarding__Mediator>,
}
// BUG-43b (DHT-UDP-B2): the owner-side handle holds only the raw root pointer
pub struct tr_port_forwarding_handle {
    root: *mut tr_port_forwarding_impl,
}
impl Drop for tr_port_forwarding_handle {
    fn drop(&mut self) {
        // SAFETY: root came from Box::into_raw in tr_port_forwarding_impl::new_raw and is reclaimed exactly once, here.
        unsafe { drop(Box::from_raw(self.root)) }
    }
}
impl tr_port_forwarding_handle {
    fn root(&mut self) -> &mut tr_port_forwarding_impl {
        // SAFETY: root is live until this handle is dropped; the borrow lasts for one owner call and the timer closure reaches the object only through the raw root pointer.
        unsafe { &mut *self.root }
    }
    fn root_ref(&self) -> &tr_port_forwarding_impl {
        // SAFETY: root is live until this handle is dropped.
        unsafe { &*self.root }
    }
}
impl tr_port_forwarding for tr_port_forwarding_handle {
    fn local_port_changed(&mut self) {
        self.root().local_port_changed()
    }
    fn set_enabled(&mut self, enabled: bool) {
        self.root().set_enabled(enabled)
    }
    fn is_enabled(&self) -> bool {
        self.root_ref().is_enabled()
    }
    fn state(&self) -> tr_port_forwarding_state {
        self.root_ref().state()
    }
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
    // BUG-43b (DHT-UDP-B3): the mediator is moved into the object
    pub fn create(mediator: Box<dyn tr_port_forwarding__Mediator>) -> Option<Box<dyn tr_port_forwarding>> {
//|     return std::make_unique<tr_port_forwarding_impl>(mediator);
        return Some(Box::new(tr_port_forwarding_handle { root: tr_port_forwarding_impl::new_raw(mediator) }) as Box<dyn tr_port_forwarding>);
//| }
    } }

#[cfg(test)]
mod tests_bug43b {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    type Slot = Rc<RefCell<Option<Box<dyn FnMut() + Send>>>>;

    struct MockTimer {
        slot: Slot,
        starts: Rc<Cell<u32>>,
        interval: milliseconds,
    }
    impl Timer for MockTimer {
        fn stop(&mut self) {}
        fn set_callback(&mut self, callback: Box<dyn FnMut() + Send>) {
            *self.slot.borrow_mut() = Some(callback);
        }
        fn set_repeating(&mut self, _: bool) {}
        fn set_interval(&mut self, interval: milliseconds) {
            self.interval = interval;
        }
        fn start(&mut self) {
            self.starts.set(self.starts.get() + 1);
        }
        fn interval(&self) -> milliseconds {
            self.interval
        }
        fn is_repeating(&self) -> bool {
            false
        }
    }

    struct MockMaker {
        slot: Slot,
        starts: Rc<Cell<u32>>,
    }
    impl TimerMaker for MockMaker {
        fn create(&self) -> Option<Box<dyn Timer>> {
            Some(Box::new(MockTimer { slot: self.slot.clone(), starts: self.starts.clone(), interval: milliseconds(0) }))
        }
    }

    struct MockMediator {
        maker: MockMaker,
        local_port_calls: Rc<Cell<u32>>,
        _alive: Rc<()>,
    }
    impl tr_port_forwarding__Mediator for MockMediator {
        fn advertised_peer_port(&self) -> tr_port {
            tr_port::from_host(51413)
        }
        fn local_peer_port(&self) -> tr_port {
            self.local_port_calls.set(self.local_port_calls.get() + 1);
            tr_port::from_host(51413)
        }
        fn incoming_peer_address(&self) -> tr_address {
            tr_address::any(TR_AF_INET)
        }
        fn timer_maker(&self) -> &dyn TimerMaker {
            &self.maker
        }
        fn on_port_forwarded(&mut self, _: tr_port) {}
    }

    fn make() -> (Box<dyn tr_port_forwarding>, Slot, Rc<Cell<u32>>, Rc<Cell<u32>>, std::rc::Weak<()>) {
        let slot: Slot = Rc::new(RefCell::new(None));
        let starts = Rc::new(Cell::new(0));
        let calls = Rc::new(Cell::new(0));
        let alive = Rc::new(());
        let weak = Rc::downgrade(&alive);
        let med = MockMediator { maker: MockMaker { slot: slot.clone(), starts: starts.clone() }, local_port_calls: calls.clone(), _alive: alive };
        // BUG-43b (DHT-UDP-B3): create takes the mediator by ownership; before the fix this did not compile
        let pf = <dyn tr_port_forwarding>::create(Box::new(med)).unwrap();
        (pf, slot, starts, calls, weak)
    }

    #[test]
    fn bug43b_object_owns_its_mediator() {
        let (pf, _slot, _starts, _calls, weak) = make();
        assert!(weak.upgrade().is_some(), "the object keeps the mediator alive");
        drop(pf);
        assert!(weak.upgrade().is_none(), "dropping the object frees the mediator it owns");
    }

    #[test]
    fn bug43b_timer_fires_after_owner_mut_calls() {
        let (mut pf, slot, starts, calls, _weak) = make();
        pf.set_enabled(true);
        assert!(slot.borrow().is_some(), "enabling creates the timer with its callback");
        assert!(starts.get() >= 1, "and starts it");
        // owner &mut calls after the timer closure was built
        assert!(pf.is_enabled());
        let _ = pf.state();
        let before = calls.get();
        let mut cb = slot.borrow_mut().take().unwrap();
        cb();
        *slot.borrow_mut() = Some(cb);
        assert!(calls.get() > before, "the timer callback reached the live object (natPulse asked the mediator)");
        assert!(starts.get() >= 2, "onTimer restarted the timer");
        pf.set_enabled(false);
    }
}
