use crate::*;
//@ upstream: libtransmission/observable.h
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
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::move
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/map.hpp>
// [no-equivalent: replaced library small]
use std::collections::BTreeMap;
//|
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//|
//| namespace libtransmission
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| // An RAII-based subscription to an Observable.
//| // Returned by SimpleObservable::observe().
//| // Let it go out-of-scope to cancel the subscription.
//| class ObserverTag
//| {
//| public:
// [no-equivalent: access specifier]
//|     using Callback = std::function<void()>;
pub type ObserverTag__Callback = Option<Box<dyn FnMut()>>;
//|
//|     ObserverTag() = default;
impl ObserverTag {
    pub fn new() -> Self {
        Self { on_destroy_: None }
    }
}
impl Default for ObserverTag {
    fn default() -> Self { Self::new() }
}
//|
//|     ObserverTag(ObserverTag&& that) noexcept
//|     {
impl ObserverTag {
    pub fn new_move(that: &mut Self) -> Self {
        let mut this = Self { on_destroy_: None };
//|         *this = std::forward<ObserverTag>(that);
        this.operator_move_assign(that);
//|     }
        this
    }
}
//|
//|     ObserverTag& operator=(ObserverTag&& that) noexcept
//|     {
impl ObserverTag {
    pub fn operator_move_assign(&mut self, that: &mut Self) -> &mut Self {
//|         on_destroy_ = std::move(that.on_destroy_);
        // [upstream-bug: UB-observable-001]
        self.on_destroy_ = std::mem::take(&mut that.on_destroy_);
//|         that.on_destroy_ = nullptr;
        that.on_destroy_ = None;
//|         return *this;
        return self;
//|     }
    }
}
//|
//|     ObserverTag(ObserverTag const&) = delete;
// [no-equivalent: deleted special member]
//|     ObserverTag& operator=(ObserverTag const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     explicit ObserverTag(Callback on_destroy)
//|         : on_destroy_{ std::move(on_destroy) }
//|     {
impl ObserverTag {
    pub fn new__2(on_destroy: ObserverTag__Callback) -> Self {
        let mut this = Self { on_destroy_: on_destroy };
//|     }
        this
    }
}
//|
//|     ~ObserverTag()
//|     {
impl Drop for ObserverTag {
    fn drop(&mut self) {
//|         if (on_destroy_)
//|         {
        if self.on_destroy_.is_some() {
//|             on_destroy_();
            (self.on_destroy_.as_mut().unwrap())();
//|         }
        }
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     Callback on_destroy_;
// [no-equivalent: field; see struct ObserverTag below]
//| };
#[repr(C)]
pub struct ObserverTag {
    on_destroy_: ObserverTag__Callback,
}
//|
//| // A simple observer/observable implementation.
//| // Intentionally avoids edge cases like thread safety and
//| // remove-during-emit; this is meant to be as lightweight
//| // as possible for very basic use cases.
//| template<typename... Args>
//| class SimpleObservable // NOLINT(cppcoreguidelines-special-member-functions)
//| {
//|     using Key = size_t;
pub type SimpleObservable__Key = usize;
//|
//| public:
// [no-equivalent: access specifier]
//|     using Observer = std::function<void(Args...)>;
pub type SimpleObservable__Observer<Args> = Box<dyn FnMut(Args)>;
//|
//|     ~SimpleObservable()
//|     {
impl<Args> Drop for SimpleObservable<Args> {
    fn drop(&mut self) {
//|         TR_ASSERT(std::empty(observers_));
        // [deviation: observable.002]
        TR_ASSERT!(self.observers_.is_empty());
//|     }
    }
}
//|
//|     [[nodiscard]] auto observe(Observer observer)
//|     {
impl<Args: 'static> SimpleObservable<Args> {
    pub fn observe(&mut self, observer: SimpleObservable__Observer<Args>) -> ObserverTag {
//|         auto const key = next_key++;
        // SAFETY: next_key is this instantiation's static member, touched only by the owning thread as upstream.
        let key: SimpleObservable__Key = { let nk = unsafe { SimpleObservable__next_key.get_or_insert_with::<Self>(|| 1) }; let old = *nk; *nk = old.wrapping_add(1); old };
//|         observers_.emplace(key, std::move(observer));
        // [deviation: observable.003]
        self.observers_.insert(key, observer);
//|         // clang-format off: TODO: remove when we bump to clang-format >= 21
//|         return ObserverTag{ [this, key]() { remove(key); } };
        let this: *mut Self = self;
        // SAFETY: the subscription does not outlive this object (as upstream); this is captured by pointer like upstream.
        return ObserverTag::new__2(Some(Box::new(move || unsafe { (*this).remove(key) }) as Box<dyn FnMut()>));
//|         // clang-format on
//|     }
    }
}
//|
//|     void emit(Args... args) const
//|     {
impl<Args: Clone> SimpleObservable<Args> {
    // [deviation: observable.006]
    pub fn emit(&mut self, args: Args) {
//|         for (auto& [tag, observer] : observers_)
//|         {
        // [deviation: observable.005]
        for (tag, observer) in self.observers_.iter_mut() {
//|             observer(args...);
            // [deviation: observable.005]
            observer(args.clone());
//|         }
        }
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     void remove(Key key)
//|     {
impl<Args> SimpleObservable<Args> {
    fn remove(&mut self, key: SimpleObservable__Key) {
//|         [[maybe_unused]] auto const n_removed = observers_.erase(key);
        // [deviation: observable.004]
        let n_removed: usize = self.observers_.remove(&key).is_some() as usize;
//|         TR_ASSERT(n_removed == 1U);
        TR_ASSERT!(n_removed == 1);
//|     }
    }
}
//|
//|     static auto inline next_key = Key{ 1U };
// static data member of a class template: one value per instantiation, held in shim::TypeMap (R4.17)
static SimpleObservable__next_key: shim::TypeMap<usize> = shim::TypeMap::new();
//|     small::map<Key, Observer, 4U> observers_;
// [no-equivalent: field; see struct SimpleObservable below]
//| };
#[repr(C)]
pub struct SimpleObservable<Args> {
    // [deviation: observable.001]
    observers_: BTreeMap<SimpleObservable__Key, SimpleObservable__Observer<Args>>,
}

impl<Args> SimpleObservable<Args> {
    pub fn new() -> Self {
        Self { observers_: BTreeMap::new() }
    }
}

impl<Args> Default for SimpleObservable<Args> {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| } // namespace libtransmission
// [no-equivalent: namespace flattened]

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    // GR: an observer drops its own tag while emit() is running.
    #[test]
    fn observable_self_drop_during_emit() {
        let mut obs = SimpleObservable::<(u32,)>::new();
        let slot: Rc<RefCell<Option<ObserverTag>>> = Rc::new(RefCell::new(None));
        let calls = Rc::new(Cell::new(0));
        let (slot2, calls2) = (Rc::clone(&slot), Rc::clone(&calls));
        let tag = obs.observe(Box::new(move |_: (u32,)| {
            calls2.set(calls2.get() + 1);
            drop(slot2.borrow_mut().take());
        }));
        *slot.borrow_mut() = Some(tag);
        obs.emit((1,));
        obs.emit((2,));
        assert_eq!(calls.get(), 1);
    }

    // GR: observe, move the observable, then drop the tag.
    #[test]
    fn observable_move_then_drop_tag() {
        let mut obs = SimpleObservable::<(u32,)>::new();
        let calls = Rc::new(Cell::new(0));
        let c = Rc::clone(&calls);
        let tag = obs.observe(Box::new(move |_: (u32,)| c.set(c.get() + 1)));
        let mut moved = obs;
        drop(tag);
        moved.emit((1,));
        assert_eq!(calls.get(), 0);
    }

    // GR: the first observer removes the second while emit() is running.
    #[test]
    fn observable_first_removes_second_during_emit() {
        let mut obs = SimpleObservable::<(u32,)>::new();
        let slot: Rc<RefCell<Option<ObserverTag>>> = Rc::new(RefCell::new(None));
        let s = Rc::clone(&slot);
        let first = obs.observe(Box::new(move |_: (u32,)| drop(s.borrow_mut().take())));
        let second_calls = Rc::new(Cell::new(0));
        let sc = Rc::clone(&second_calls);
        let second = obs.observe(Box::new(move |_: (u32,)| sc.set(sc.get() + 1)));
        *slot.borrow_mut() = Some(second);
        obs.emit((1,));
        assert_eq!(second_calls.get(), 0);
        drop(first);
    }
}
