//@ upstream: libtransmission/observable.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
//|
//| #ifndef __TRANSMISSION__
//| #error only libtransmission should #include this header.
//| #endif
//|
//| #include <cstddef> // for size_t
//| #include <functional>
//| #include <utility> // for std::move
//|
//| #include <small/map.hpp>
//|
//| #include "libtransmission/tr-assert.h"
//|
//| namespace libtransmission
//| {
//|
//| // An RAII-based subscription to an Observable.
//| // Returned by SimpleObservable::observe().
//| // Let it go out-of-scope to cancel the subscription.
//| class ObserverTag
//| {
//| public:
//|     using Callback = std::function<void()>;
//|
//|     ObserverTag() = default;
//|
//|     ObserverTag(ObserverTag&& that) noexcept
//|     {
//|         *this = std::forward<ObserverTag>(that);
//|     }
//|
//|     ObserverTag& operator=(ObserverTag&& that) noexcept
//|     {
//|         on_destroy_ = std::move(that.on_destroy_);
//|         that.on_destroy_ = nullptr;
//|         return *this;
//|     }
//|
//|     ObserverTag(ObserverTag const&) = delete;
//|     ObserverTag& operator=(ObserverTag const&) = delete;
//|
//|     explicit ObserverTag(Callback on_destroy)
//|         : on_destroy_{ std::move(on_destroy) }
//|     {
//|     }
//|
//|     ~ObserverTag()
//|     {
//|         if (on_destroy_)
//|         {
//|             on_destroy_();
//|         }
//|     }
//|
//| private:
//|     Callback on_destroy_;
//| };
//|
//| // A simple observer/observable implementation.
//| // Intentionally avoids edge cases like thread safety and
//| // remove-during-emit; this is meant to be as lightweight
//| // as possible for very basic use cases.
//| template<typename... Args>
//| class SimpleObservable // NOLINT(cppcoreguidelines-special-member-functions)
//| {
//|     using Key = size_t;
//|
//| public:
//|     using Observer = std::function<void(Args...)>;
//|
//|     ~SimpleObservable()
//|     {
//|         TR_ASSERT(std::empty(observers_));
//|     }
//|
//|     [[nodiscard]] auto observe(Observer observer)
//|     {
//|         auto const key = next_key++;
//|         observers_.emplace(key, std::move(observer));
//|         // clang-format off: TODO: remove when we bump to clang-format >= 21
//|         return ObserverTag{ [this, key]() { remove(key); } };
//|         // clang-format on
//|     }
//|
//|     void emit(Args... args) const
//|     {
//|         for (auto& [tag, observer] : observers_)
//|         {
//|             observer(args...);
//|         }
//|     }
//|
//| private:
//|     void remove(Key key)
//|     {
//|         [[maybe_unused]] auto const n_removed = observers_.erase(key);
//|         TR_ASSERT(n_removed == 1U);
//|     }
//|
//|     static auto inline next_key = Key{ 1U };
//|     small::map<Key, Observer, 4U> observers_;
//| };
//|
//| } // namespace libtransmission

// [BUG-46] Rust rewrite below: observers are shared handles, tags hold a Weak
// handle plus the key, and emit() works on a snapshot (no iterator over the live map).
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use crate::*;

pub type SimpleObservable__Key = usize;
pub type SimpleObservable__Observer<Args> = Box<dyn FnMut(Args)>;

type Shared<Args> = Rc<RefCell<Inner<Args>>>;
type Handle<Args> = Rc<RefCell<SimpleObservable__Observer<Args>>>;

struct Inner<Args> {
    observers_: BTreeMap<SimpleObservable__Key, Handle<Args>>,
    next_key_: SimpleObservable__Key,
}

// An RAII-based subscription to a SimpleObservable.
// Let it go out-of-scope to cancel the subscription.
pub struct ObserverTag {
    on_destroy_: Option<Box<dyn FnOnce()>>,
}

impl ObserverTag {
    pub fn new() -> Self {
        Self { on_destroy_: None }
    }
}

impl Default for ObserverTag {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for ObserverTag {
    fn drop(&mut self) {
        if let Some(on_destroy) = self.on_destroy_.take() {
            on_destroy();
        }
    }
}

// A simple observer/observable implementation.
// Intentionally avoids thread safety; observers may remove themselves or
// other observers from within emit().
// [deviation: observable.007]
pub struct SimpleObservable<Args> {
    inner_: Shared<Args>,
}

impl<Args> Drop for SimpleObservable<Args> {
    fn drop(&mut self) {
        TR_ASSERT!(self.inner_.borrow().observers_.is_empty());
    }
}

impl<Args> SimpleObservable<Args> {
    pub fn new() -> Self {
        Self { inner_: Rc::new(RefCell::new(Inner { observers_: BTreeMap::new(), next_key_: 1 })) }
    }
}

impl<Args> Default for SimpleObservable<Args> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Args: 'static> SimpleObservable<Args> {
    #[must_use]
    pub fn observe(&mut self, observer: SimpleObservable__Observer<Args>) -> ObserverTag {
        let key = {
            let mut inner = self.inner_.borrow_mut();
            let key = inner.next_key_;
            inner.next_key_ = key.wrapping_add(1);
            inner.observers_.insert(key, Rc::new(RefCell::new(observer)));
            key
        };
        let weak: Weak<RefCell<Inner<Args>>> = Rc::downgrade(&self.inner_);
        ObserverTag {
            on_destroy_: Some(Box::new(move || {
                if let Some(inner) = weak.upgrade() {
                    // Take the removed handle out before dropping it, so that no
                    // RefCell borrow is held while an observer's captures are freed.
                    let removed = inner.borrow_mut().observers_.remove(&key);
                    drop(removed);
                }
            })),
        }
    }
}

impl<Args: Clone> SimpleObservable<Args> {
    pub fn emit(&self, args: Args) {
        let snapshot: Vec<(SimpleObservable__Key, Handle<Args>)> =
            self.inner_.borrow().observers_.iter().map(|(key, handle)| (*key, Rc::clone(handle))).collect();
        for (key, handle) in snapshot {
            // Skip observers removed by an earlier observer during this emit.
            if !self.inner_.borrow().observers_.contains_key(&key) {
                continue;
            }
            let mut observer = handle.borrow_mut();
            (*observer)(args.clone());
        }
    }
}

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
