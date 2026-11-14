use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/utils-ev.h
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
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//|
//| struct event;
// [no-equivalent: forward declaration]
//| struct event_base;
// [no-equivalent: forward declaration]
//| struct evhttp;
// [no-equivalent: forward declaration]
//|
//| namespace libtransmission::evhelpers
//| {
pub mod evhelpers {
    use super::*;
    pub use super::evhelpers__2::*;
//|
//| struct EventBaseDeleter
//| {
//|     void operator()(struct event_base* evbase) const noexcept;
// [no-equivalent: declaration; definition in source section]
//| };
pub struct EventBaseDeleter;
//|
//| using evbase_unique_ptr = std::unique_ptr<struct event_base, EventBaseDeleter>;
#[repr(C)]
pub struct evbase_unique_ptr {
    ptr_: *mut event_base,
}
// [deviation: utils_ev.001]
impl evbase_unique_ptr {
    pub fn new(ptr: *mut event_base) -> Self {
        Self { ptr_: ptr }
    }
    pub fn get(&self) -> *mut event_base {
        self.ptr_
    }
    pub fn release(&mut self) -> *mut event_base {
        std::mem::replace(&mut self.ptr_, std::ptr::null_mut())
    }
    pub fn reset(&mut self, ptr: *mut event_base) {
        let old = std::mem::replace(&mut self.ptr_, ptr);
        if !old.is_null() {
            // SAFETY: old was owned by this guard and is a live event_base; the deleter is the one upstream names.
            EventBaseDeleter.operator_call(unsafe { old.as_mut() });
        }
    }
}
impl Default for evbase_unique_ptr {
    fn default() -> Self {
        Self::new(std::ptr::null_mut())
    }
}
impl Drop for evbase_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // SAFETY: ptr_ is owned by this guard and is a live event_base; unique_ptr runs the deleter only on non-null.
            EventBaseDeleter.operator_call(unsafe { self.ptr_.as_mut() });
        }
    }
}
//|
//| struct EventDeleter
//| {
//|     void operator()(struct event* event) const;
// [no-equivalent: declaration; definition in source section]
//| };
pub struct EventDeleter;
//|
//| using event_unique_ptr = std::unique_ptr<struct event, EventDeleter>;
#[repr(C)]
pub struct event_unique_ptr {
    ptr_: *mut event,
}
// [deviation: utils_ev.002]
impl event_unique_ptr {
    pub fn new(ptr: *mut event) -> Self {
        Self { ptr_: ptr }
    }
    pub fn get(&self) -> *mut event {
        self.ptr_
    }
    pub fn release(&mut self) -> *mut event {
        std::mem::replace(&mut self.ptr_, std::ptr::null_mut())
    }
    pub fn reset(&mut self, ptr: *mut event) {
        let old = std::mem::replace(&mut self.ptr_, ptr);
        if !old.is_null() {
            // SAFETY: old was owned by this guard and is a live event; the deleter is the one upstream names.
            EventDeleter.operator_call(unsafe { old.as_mut() });
        }
    }
}
impl Default for event_unique_ptr {
    fn default() -> Self {
        Self::new(std::ptr::null_mut())
    }
}
impl Drop for event_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // SAFETY: ptr_ is owned by this guard and is a live event; unique_ptr runs the deleter only on non-null.
            EventDeleter.operator_call(unsafe { self.ptr_.as_mut() });
        }
    }
}
//|
//| struct EvhttpDeleter
//| {
//|     void operator()(struct evhttp* evh) const noexcept;
// [no-equivalent: declaration; definition in source section]
//| };
pub struct EvhttpDeleter;
//|
//| using evhttp_unique_ptr = std::unique_ptr<struct evhttp, EvhttpDeleter>;
#[repr(C)]
pub struct evhttp_unique_ptr {
    ptr_: *mut evhttp,
}
// [deviation: utils_ev.003]
impl evhttp_unique_ptr {
    pub fn new(ptr: *mut evhttp) -> Self {
        Self { ptr_: ptr }
    }
    pub fn get(&self) -> *mut evhttp {
        self.ptr_
    }
    pub fn release(&mut self) -> *mut evhttp {
        std::mem::replace(&mut self.ptr_, std::ptr::null_mut())
    }
    pub fn reset(&mut self, ptr: *mut evhttp) {
        let old = std::mem::replace(&mut self.ptr_, ptr);
        if !old.is_null() {
            // SAFETY: old was owned by this guard and is a live evhttp; the deleter is the one upstream names.
            EvhttpDeleter.operator_call(unsafe { old.as_mut() });
        }
    }
}
impl Default for evhttp_unique_ptr {
    fn default() -> Self {
        Self::new(std::ptr::null_mut())
    }
}
impl Drop for evhttp_unique_ptr {
    fn drop(&mut self) {
        if !self.ptr_.is_null() {
            // SAFETY: ptr_ is owned by this guard and is a live evhttp; unique_ptr runs the deleter only on non-null.
            EvhttpDeleter.operator_call(unsafe { self.ptr_.as_mut() });
        }
    }
}
//|
//| } // namespace libtransmission::evhelpers
}

//@ upstream: libtransmission/utils-ev.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <event2/event.h>
use tr_libevent_sys::*;
//| #include <event2/http.h>
// [no-equivalent: already imported]
//|
//| #include "libtransmission/utils-ev.h"
// [no-equivalent: header of this module is in the same file]
//|
//| namespace libtransmission::evhelpers
//| {
pub mod evhelpers__2 {
    use super::*;
    use super::evhelpers::*;
//|
//| void EventBaseDeleter::operator()(struct event_base* evbase) const noexcept
//| {
    impl EventBaseDeleter {
    pub fn operator_call(&self, evbase: Option<&mut event_base>) {
//|     if (evbase != nullptr)
//|     {
    if let Some(evbase) = evbase {
//|         event_base_free(evbase);
    // SAFETY: evbase is a live event_base owned by the guard that calls this deleter; libevent contract.
    unsafe { event_base_free(evbase as *mut event_base) };
//|     }
    }
//| }
    } }
//|
//| void EventDeleter::operator()(struct event* event) const
//| {
    impl EventDeleter {
    pub fn operator_call(&self, event: Option<&mut event>) {
//|     if (event != nullptr)
//|     {
    if let Some(event) = event {
//|         event_del(event);
    // SAFETY: event is a live event owned by the guard that calls this deleter; libevent contract.
    unsafe { event_del(event as *mut event) };
//|         event_free(event);
    // SAFETY: event is a live event owned by the guard that calls this deleter; libevent contract.
    unsafe { event_free(event as *mut event) };
//|     }
    }
//| }
    } }
//|
//| void EvhttpDeleter::operator()(struct evhttp* evh) const noexcept
//| {
    impl EvhttpDeleter {
    pub fn operator_call(&self, evh: Option<&mut evhttp>) {
//|     if (evh != nullptr)
//|     {
    if let Some(evh) = evh {
//|         evhttp_free(evh);
    // SAFETY: evh is a live evhttp owned by the guard that calls this deleter; libevent contract.
    unsafe { evhttp_free(evh as *mut evhttp) };
//|     }
    }
//| }
    } }
//|
//| } // namespace libtransmission::evhelpers
}
