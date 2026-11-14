//! Smart pointers (RULEBOOK R4.14, R4.19, section 11).

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Weak};

/// `std::shared_ptr<T>`: `Arc`-backed, nullable, with unsynchronised mutable access via `get()`.
pub struct SharedPtr<T: ?Sized> {
    inner: Option<Arc<UnsafeCell<T>>>,
}

// SAFETY: like std::shared_ptr, the pointee's synchronisation is the caller's business.
unsafe impl<T: ?Sized> Send for SharedPtr<T> {}
// SAFETY: as above.
unsafe impl<T: ?Sized> Sync for SharedPtr<T> {}

impl<T: ?Sized> SharedPtr<T> {
    /// The null `shared_ptr` (`shared_ptr<T>{}` / `nullptr`).
    pub const fn null() -> Self {
        SharedPtr { inner: None }
    }
    /// Wrap an existing `Arc`; use it to build a `SharedPtr<dyn Trait>` by unsizing first.
    pub fn from_arc(a: Arc<UnsafeCell<T>>) -> Self {
        SharedPtr { inner: Some(a) }
    }
    pub fn into_arc(self) -> Option<Arc<UnsafeCell<T>>> {
        self.inner
    }
    /// The raw pointer (`sp.get()`), null when empty.
    pub fn get(&self) -> *mut T
    where
        T: Sized,
    {
        match &self.inner {
            Some(a) => a.get(),
            None => std::ptr::null_mut(),
        }
    }
    /// Raw pointer for unsized pointees; panics when empty.
    pub fn get_unsized(&self) -> *mut T {
        self.inner.as_ref().expect("null SharedPtr").get()
    }
    pub fn is_null(&self) -> bool {
        self.inner.is_none()
    }
    pub fn is_some(&self) -> bool {
        self.inner.is_some()
    }
    pub fn use_count(&self) -> usize {
        self.inner.as_ref().map_or(0, Arc::strong_count)
    }
    pub fn reset(&mut self) {
        self.inner = None;
    }
    pub fn downgrade(&self) -> WeakPtr<T> {
        WeakPtr {
            inner: self.inner.as_ref().map(Arc::downgrade),
        }
    }
    /// Pointer identity (`a == b` on shared_ptrs).
    pub fn ptr_eq(&self, other: &Self) -> bool {
        match (&self.inner, &other.inner) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl<T> SharedPtr<T> {
    pub fn new(v: T) -> Self {
        make_shared(v)
    }
}

impl<T: ?Sized> Default for SharedPtr<T> {
    fn default() -> Self {
        Self::null()
    }
}

impl<T: ?Sized> Clone for SharedPtr<T> {
    fn clone(&self) -> Self {
        SharedPtr {
            inner: self.inner.clone(),
        }
    }
}

impl<T: ?Sized> PartialEq for SharedPtr<T> {
    fn eq(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

impl<T: ?Sized> std::fmt::Debug for SharedPtr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SharedPtr(use_count={})", self.use_count())
    }
}

/// `std::weak_ptr<T>`.
pub struct WeakPtr<T: ?Sized> {
    inner: Option<Weak<UnsafeCell<T>>>,
}

// SAFETY: see SharedPtr.
unsafe impl<T: ?Sized> Send for WeakPtr<T> {}
// SAFETY: see SharedPtr.
unsafe impl<T: ?Sized> Sync for WeakPtr<T> {}

impl<T: ?Sized> WeakPtr<T> {
    pub const fn new() -> Self {
        WeakPtr { inner: None }
    }
    /// `weak.lock()`: a null `SharedPtr` when expired.
    pub fn lock(&self) -> SharedPtr<T> {
        SharedPtr {
            inner: self.inner.as_ref().and_then(Weak::upgrade),
        }
    }
    pub fn expired(&self) -> bool {
        self.inner.as_ref().is_none_or(|w| w.strong_count() == 0)
    }
    pub fn use_count(&self) -> usize {
        self.inner.as_ref().map_or(0, Weak::strong_count)
    }
}

impl<T: ?Sized> Default for WeakPtr<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: ?Sized> Clone for WeakPtr<T> {
    fn clone(&self) -> Self {
        WeakPtr {
            inner: self.inner.clone(),
        }
    }
}

impl<T: ?Sized> From<&SharedPtr<T>> for WeakPtr<T> {
    fn from(s: &SharedPtr<T>) -> Self {
        s.downgrade()
    }
}

impl<T: ?Sized> std::fmt::Debug for WeakPtr<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WeakPtr(use_count={})", self.use_count())
    }
}

/// `std::make_shared<T>(...)`.
pub fn make_shared<T>(v: T) -> SharedPtr<T> {
    SharedPtr {
        inner: Some(Arc::new(UnsafeCell::new(v))),
    }
}

/// `std::enable_shared_from_this<T>`: the type stores a `weak_this` field.
pub trait EnableSharedFromThis: Sized {
    fn weak_this_mut(&mut self) -> &mut WeakPtr<Self>;
}

/// `make_shared` for a type deriving `enable_shared_from_this`: fills `weak_this`
/// (`shared_from_this()` is then `self.weak_this.lock()`).
pub fn make_shared_esft<T: EnableSharedFromThis>(v: T) -> SharedPtr<T> {
    let sp = make_shared(v);
    let weak = sp.downgrade();
    // SAFETY: the pointer is fresh and no other reference exists yet.
    unsafe {
        *(*sp.get()).weak_this_mut() = weak;
    }
    sp
}

/// Marks a value as `Send` although it holds raw pointers (R4.19).
///
/// Edition 2021 closures capture disjoint fields: inside a `move` closure write
/// `wrapper.into_inner()` (a by-value method, so the whole wrapper is captured) rather than
/// `wrapper.0`.
pub struct AssertSend<T>(pub T);

// SAFETY: the user asserts the upstream guarantee (pointee outlives the thread / is guarded).
unsafe impl<T> Send for AssertSend<T> {}

impl<T> AssertSend<T> {
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for AssertSend<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for AssertSend<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_and_weak() {
        let a = make_shared(5i32);
        assert_eq!(a.use_count(), 1);
        let b = a.clone();
        assert_eq!(a.use_count(), 2);
        // SAFETY: single thread, no other access.
        unsafe { *a.get() += 1 };
        // SAFETY: as above.
        assert_eq!(unsafe { *b.get() }, 6);
        assert!(a.ptr_eq(&b) && a == b);
        let w = WeakPtr::from(&a);
        assert!(!w.expired());
        assert_eq!(w.lock().use_count(), 3);
        drop(a);
        drop(b);
        assert!(w.expired());
        assert!(w.lock().is_null());
        assert!(w.lock().get().is_null());
        assert!(SharedPtr::<i32>::default().is_null());
        assert!(WeakPtr::<i32>::default().expired());
    }

    #[test]
    fn dyn_pointee() {
        trait T {
            fn n(&self) -> i32;
        }
        struct X;
        impl T for X {
            fn n(&self) -> i32 {
                9
            }
        }
        let a: Arc<UnsafeCell<dyn T>> = Arc::new(UnsafeCell::new(X));
        let sp = SharedPtr::from_arc(a);
        // SAFETY: single thread.
        assert_eq!(unsafe { (*sp.get_unsized()).n() }, 9);
        assert_eq!(sp.clone().use_count(), 2);
    }

    #[test]
    fn enable_shared_from_this() {
        struct P {
            weak_this: WeakPtr<P>,
            v: i32,
        }
        impl EnableSharedFromThis for P {
            fn weak_this_mut(&mut self) -> &mut WeakPtr<P> {
                &mut self.weak_this
            }
        }
        let sp = make_shared_esft(P {
            weak_this: WeakPtr::new(),
            v: 3,
        });
        // SAFETY: single thread.
        let again = unsafe { (*sp.get()).weak_this.lock() };
        assert!(again.ptr_eq(&sp));
        // SAFETY: single thread.
        assert_eq!(unsafe { (*again.get()).v }, 3);
    }

    #[test]
    fn assert_send_crosses_threads() {
        let mut x = 41i32;
        let p = AssertSend(&mut x as *mut i32);
        let h = std::thread::spawn(move || {
            let p = p.into_inner();
            // SAFETY: x outlives the join below and nobody else touches it.
            unsafe { *p += 1 };
        });
        h.join().unwrap();
        assert_eq!(x, 42);
    }
}
