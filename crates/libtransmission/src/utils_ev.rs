use crate::*;
use std::ptr::NonNull;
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
// [deviation: utils_ev.001]
pub type evbase_unique_ptr = EvOwned<event_base>;
//|
//| struct EventDeleter
//| {
//|     void operator()(struct event* event) const;
// [no-equivalent: declaration; definition in source section]
//| };
pub struct EventDeleter;
//|
//| using event_unique_ptr = std::unique_ptr<struct event, EventDeleter>;
// [deviation: utils_ev.002]
pub type event_unique_ptr = EvOwned<event>;
//|
//| struct EvhttpDeleter
//| {
//|     void operator()(struct evhttp* evh) const noexcept;
// [no-equivalent: declaration; definition in source section]
//| };
pub struct EvhttpDeleter;
//|
//| using evhttp_unique_ptr = std::unique_ptr<struct evhttp, EvhttpDeleter>;
// [deviation: utils_ev.003]
pub type evhttp_unique_ptr = EvOwned<evhttp>;
//|
//| } // namespace libtransmission::evhelpers

/// A libevent object freed by its upstream deleter.
pub trait EvFree: Sized {
    fn free(this: &mut Self);
}
impl EvFree for event_base {
    fn free(this: &mut Self) {
        EventBaseDeleter.operator_call(Some(this));
    }
}
impl EvFree for event {
    fn free(this: &mut Self) {
        EventDeleter.operator_call(Some(this));
    }
}
impl EvFree for evhttp {
    fn free(this: &mut Self) {
        EvhttpDeleter.operator_call(Some(this));
    }
}

/// Owning handle (the C++ `unique_ptr<T, Deleter>`): empty or one live libevent object.
///
/// `new` and `reset` take ownership of a raw pointer (BUG-43b), so they are `unsafe fn`: a caller that
/// passes a pointer it does not own, or one that is freed elsewhere, would make the handle free it twice.
///
/// ```compile_fail
/// let _ = libtransmission::utils_ev::evhelpers::evbase_unique_ptr::new(std::ptr::null_mut());
/// ```
///
/// ```
/// // SAFETY: a null pointer is the empty handle; nothing is owned or freed.
/// let h = unsafe { libtransmission::utils_ev::evhelpers::evbase_unique_ptr::new(std::ptr::null_mut()) };
/// assert!(h.get().is_null());
/// ```
pub struct EvOwned<T: EvFree>(Option<NonNull<T>>);
impl<T: EvFree> EvOwned<T> {
    /// Take ownership of `ptr` (null = empty handle).
    ///
    /// # Safety
    /// `ptr` is null or a live libevent object of type `T` that nothing else owns or frees: the handle
    /// frees it exactly once, with its deleter.
    // SAFETY: the contract is the `# Safety` section above; this is a declaration, the body only wraps the pointer.
    // [deviation: utils_ev.004]
    pub unsafe fn new(ptr: *mut T) -> Self {
        Self(NonNull::new(ptr))
    }
    pub fn get(&self) -> *mut T {
        self.0.map_or(std::ptr::null_mut(), NonNull::as_ptr)
    }
    /// Free the object held now (if any) and take ownership of `ptr` (null = leave the handle empty).
    ///
    /// # Safety
    /// As for [`EvOwned::new`]: `ptr` is null or a live libevent object that nothing else owns or frees.
    // SAFETY: the contract is the `# Safety` section above; this is a declaration, the body only swaps the pointer.
    // [deviation: utils_ev.004]
    pub unsafe fn reset(&mut self, ptr: *mut T) {
        let old = std::mem::replace(&mut self.0, NonNull::new(ptr));
        Self::free_old(old);
    }
    /// Free the object held now (if any) and leave the handle empty (`reset()` with no argument).
    // [deviation: utils_ev.004]
    pub fn clear(&mut self) {
        Self::free_old(self.0.take());
    }
    fn free_old(old: Option<NonNull<T>>) {
        if let Some(mut p) = old {
            // SAFETY: p was owned by this handle and is a live libevent object; it is freed once, here.
            T::free(unsafe { p.as_mut() });
        }
    }
}
impl<T: EvFree> Default for EvOwned<T> {
    fn default() -> Self {
        Self(None)
    }
}
impl<T: EvFree> Drop for EvOwned<T> {
    fn drop(&mut self) {
        Self::free_old(self.0.take());
    }
}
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
    // RW-31b: the timer bridge of this base frees its events and is forgotten before the base goes
    crate::timer_ev::Bridge::release_base(evbase as *mut event_base);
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
