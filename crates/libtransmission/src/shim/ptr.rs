//! Smart pointers (RULEBOOK R4.14, R4.19, section 11).

use std::any::Any;
use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Weak};

/// The owning storage of a `SharedPtr`. `Boxed` keeps a `Box<T>` allocation as it was
/// (`from_box`), so the pointee's address does not change.
enum Slot<T: ?Sized> {
    Direct(Arc<UnsafeCell<T>>),
    Boxed(Arc<UnsafeCell<Box<T>>>),
}

enum WeakSlot<T: ?Sized> {
    Direct(Weak<UnsafeCell<T>>),
    Boxed(Weak<UnsafeCell<Box<T>>>),
}

/// Applies `$e` to the `Arc` or `Weak` inside either variant of `$slot` (the arms differ only in the type of `$a`).
macro_rules! on_slot {
    ($slot:expr, $ty:ident, $a:ident => $e:expr) => {
        match $slot {
            $ty::Direct($a) => $e,
            $ty::Boxed($a) => $e,
        }
    };
}

impl<T: ?Sized> Slot<T> {
    fn ptr(&self) -> *mut T {
        match self {
            Slot::Direct(a) => a.get(),
            // SAFETY: reads the box pointer only; the pointee is reached through it, never moved.
            Slot::Boxed(a) => unsafe { &raw mut **a.get() },
        }
    }
    fn strong(&self) -> usize {
        on_slot!(self, Slot, a => Arc::strong_count(a))
    }
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Slot::Direct(a), Slot::Direct(b)) => Arc::ptr_eq(a, b),
            (Slot::Boxed(a), Slot::Boxed(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
    fn downgrade(&self) -> WeakSlot<T> {
        match self {
            Slot::Direct(a) => WeakSlot::Direct(Arc::downgrade(a)),
            Slot::Boxed(a) => WeakSlot::Boxed(Arc::downgrade(a)),
        }
    }
}

impl<T: ?Sized> Clone for Slot<T> {
    fn clone(&self) -> Self {
        match self {
            Slot::Direct(a) => Slot::Direct(a.clone()),
            Slot::Boxed(a) => Slot::Boxed(a.clone()),
        }
    }
}

impl<T: ?Sized> WeakSlot<T> {
    fn upgrade(&self) -> Option<Slot<T>> {
        match self {
            WeakSlot::Direct(w) => w.upgrade().map(Slot::Direct),
            WeakSlot::Boxed(w) => w.upgrade().map(Slot::Boxed),
        }
    }
    fn strong(&self) -> usize {
        on_slot!(self, WeakSlot, w => w.strong_count())
    }
}

impl<T: ?Sized> Clone for WeakSlot<T> {
    fn clone(&self) -> Self {
        match self {
            WeakSlot::Direct(w) => WeakSlot::Direct(w.clone()),
            WeakSlot::Boxed(w) => WeakSlot::Boxed(w.clone()),
        }
    }
}

/// The use count of a pointer: that of its deleter guard when it has one, else of its slot.
fn count_of(guard: Option<usize>, slot: impl FnOnce() -> usize) -> usize {
    guard.unwrap_or_else(slot)
}

/// `std::shared_ptr<T>`: `Arc`-backed, nullable, with unsynchronised mutable access via `get()`.
///
/// Like `Arc`, it is `Send`/`Sync` only for a `Send + Sync` pointee (BUG-15b, SHIM-B1):
///
/// ```compile_fail
/// fn is_send<T: Send>() {}
/// is_send::<libtransmission::shim::SharedPtr<std::rc::Rc<i32>>>();
/// ```
///
/// ```compile_fail
/// let sp = libtransmission::shim::SharedPtr::with_deleter(std::rc::Rc::new(1), |_| {});
/// std::thread::spawn(move || drop(sp));
/// ```
pub struct SharedPtr<T: ?Sized> {
    inner: Option<Slot<T>>,
    // Present only for a pointer made by `with_deleter`: one clone per strong owner; its drop runs
    // the deleter (see `DeleteGuard`).
    guard: Option<Arc<dyn Any + Send + Sync>>,
}

// SAFETY: as for `Arc<T>`: the pointee may be dropped or reached from any owner's thread, so it must be
// `Send + Sync`; access through `get()` is unsynchronised and the caller's business, as for std::shared_ptr.
unsafe impl<T: ?Sized + Send + Sync> Send for SharedPtr<T> {}
// SAFETY: as above.
unsafe impl<T: ?Sized + Send + Sync> Sync for SharedPtr<T> {}

impl<T: ?Sized> SharedPtr<T> {
    /// The null `shared_ptr` (`shared_ptr<T>{}` / `nullptr`).
    pub const fn null() -> Self {
        SharedPtr {
            inner: None,
            guard: None,
        }
    }
    /// Wrap an existing `Arc`; use it to build a `SharedPtr<dyn Trait>` by unsizing first.
    pub fn from_arc(a: Arc<UnsafeCell<T>>) -> Self {
        SharedPtr {
            inner: Some(Slot::Direct(a)),
            guard: None,
        }
    }
    /// `shared_ptr<T>` owning an existing box: the pointee stays at its address (`get()` returns
    /// the box's pointer). Works for unsized `T` too, through `Box<T>`.
    pub fn from_box(b: Box<T>) -> Self {
        SharedPtr {
            inner: Some(Slot::Boxed(Arc::new(UnsafeCell::new(b)))),
            guard: None,
        }
    }
    /// `from_box` for a box built by `f` from the weak handle of the pointer under construction
    /// (`enable_shared_from_this`, UNS-04): the pointee stays at the box's address.
    pub fn from_box_cyclic(f: impl FnOnce(&WeakPtr<T>) -> Box<T>) -> Self {
        let a = Arc::new_cyclic(|w: &Weak<UnsafeCell<Box<T>>>| {
            let weak = WeakPtr {
                inner: Some(WeakSlot::Boxed(w.clone())),
                guard: None,
            };
            UnsafeCell::new(f(&weak))
        });
        SharedPtr {
            inner: Some(Slot::Boxed(a)),
            guard: None,
        }
    }
    /// The inner `Arc`; panics on a pointer made by `with_deleter` (its deleter would be lost)
    /// or by `from_box` (its storage is a box).
    pub fn into_arc(self) -> Option<Arc<UnsafeCell<T>>> {
        assert!(
            self.guard.is_none(),
            "into_arc on a SharedPtr with a deleter"
        );
        match self.inner {
            None => None,
            Some(Slot::Direct(a)) => Some(a),
            Some(Slot::Boxed(_)) => panic!("into_arc on a SharedPtr made from a box"),
        }
    }
    /// The raw pointer (`sp.get()`), null when empty.
    pub fn get(&self) -> *mut T
    where
        T: Sized,
    {
        match &self.inner {
            Some(s) => s.ptr(),
            None => std::ptr::null_mut(),
        }
    }
    /// Raw pointer for unsized pointees; panics when empty.
    pub fn get_unsized(&self) -> *mut T {
        self.inner.as_ref().expect("null SharedPtr").ptr()
    }
    pub fn is_null(&self) -> bool {
        self.inner.is_none()
    }
    pub fn is_some(&self) -> bool {
        self.inner.is_some()
    }
    pub fn use_count(&self) -> usize {
        count_of(self.guard.as_ref().map(Arc::strong_count), || {
            self.inner.as_ref().map_or(0, Slot::strong)
        })
    }
    pub fn reset(&mut self) {
        self.inner = None;
        self.guard = None;
    }
    pub fn downgrade(&self) -> WeakPtr<T> {
        WeakPtr {
            inner: self.inner.as_ref().map(Slot::downgrade),
            guard: self.guard.as_ref().map(Arc::downgrade),
        }
    }
    /// Pointer identity (`a == b` on shared_ptrs).
    pub fn ptr_eq(&self, other: &Self) -> bool {
        match (&self.inner, &other.inner) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl<T> SharedPtr<T> {
    pub fn new(v: T) -> Self {
        make_shared(v)
    }
    /// `shared_ptr<T>(p, deleter)`: owns `v`; when the last owner goes, `deleter` runs on the
    /// pointee first (then the pointee is dropped). The deleter sees `&mut T`.
    pub fn with_deleter<D>(v: T, deleter: D) -> Self
    where
        T: Send + Sync + 'static,
        D: FnOnce(&mut T) + Send + 'static,
    {
        let inner = Arc::new(UnsafeCell::new(v));
        let guard: Arc<dyn Any + Send + Sync> = Arc::new(DeleteGuard {
            inner: Some(inner.clone()),
            deleter: Some(deleter),
        });
        SharedPtr {
            inner: Some(Slot::Direct(inner)),
            guard: Some(guard),
        }
    }
}

/// Holds the pointee for a `with_deleter` pointer; dropped with the last owner, it runs the
/// deleter on the pointee and then releases it.
struct DeleteGuard<T, D: FnOnce(&mut T)> {
    inner: Option<Arc<UnsafeCell<T>>>,
    deleter: Option<D>,
}

// SAFETY: the pointee is reached only through the owners' `get()` (the same contract as
// SharedPtr) and by the deleter, which runs on the thread that drops the last owner.
// The pointee is `Send + Sync`, as for SharedPtr.
unsafe impl<T: Send + Sync, D: FnOnce(&mut T) + Send> Send for DeleteGuard<T, D> {}
// SAFETY: as above; the deleter is only ever taken and called in `drop`, which has `&mut self`.
unsafe impl<T: Send + Sync, D: FnOnce(&mut T) + Send> Sync for DeleteGuard<T, D> {}

impl<T, D: FnOnce(&mut T)> Drop for DeleteGuard<T, D> {
    fn drop(&mut self) {
        if let (Some(d), Some(i)) = (self.deleter.take(), self.inner.as_ref()) {
            // SAFETY: the last owner is dropping, so nothing else refers to the pointee.
            d(unsafe { &mut *i.get() });
        }
        self.inner = None;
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
            guard: self.guard.clone(),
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
///
/// `Send`/`Sync` only for a `Send + Sync` pointee (BUG-15b, SHIM-B1):
///
/// ```compile_fail
/// fn is_sync<T: Sync>() {}
/// is_sync::<libtransmission::shim::WeakPtr<std::cell::Cell<i32>>>();
/// ```
pub struct WeakPtr<T: ?Sized> {
    inner: Option<WeakSlot<T>>,
    guard: Option<Weak<dyn Any + Send + Sync>>,
}

// SAFETY: see SharedPtr (same `T: Send + Sync` bound).
unsafe impl<T: ?Sized + Send + Sync> Send for WeakPtr<T> {}
// SAFETY: see SharedPtr.
unsafe impl<T: ?Sized + Send + Sync> Sync for WeakPtr<T> {}

impl<T: ?Sized> WeakPtr<T> {
    pub const fn new() -> Self {
        WeakPtr {
            inner: None,
            guard: None,
        }
    }
    /// `weak.lock()`: a null `SharedPtr` when expired.
    pub fn lock(&self) -> SharedPtr<T> {
        let inner = self.inner.as_ref().and_then(WeakSlot::upgrade);
        let guard = match &self.guard {
            Some(g) => {
                let Some(g) = g.upgrade() else {
                    return SharedPtr::null();
                };
                Some(g)
            }
            None => None,
        };
        if inner.is_none() {
            return SharedPtr::null();
        }
        SharedPtr { inner, guard }
    }
    pub fn expired(&self) -> bool {
        self.inner.as_ref().is_none_or(|w| w.strong() == 0)
    }
    pub fn use_count(&self) -> usize {
        count_of(self.guard.as_ref().map(Weak::strong_count), || {
            self.inner.as_ref().map_or(0, WeakSlot::strong)
        })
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
            guard: self.guard.clone(),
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
        inner: Some(Slot::Direct(Arc::new(UnsafeCell::new(v)))),
        guard: None,
    }
}

/// `std::make_shared<T>` for a type deriving `enable_shared_from_this` (UNS-04): `f` receives the
/// weak handle of the pointer being built (it expires until `f` returns) and stores it in the
/// value, so no unsafe write into a half-built pointer is needed (`Arc::new_cyclic`).
pub fn make_shared_cyclic<T>(f: impl FnOnce(&WeakPtr<T>) -> T) -> SharedPtr<T> {
    let a = Arc::new_cyclic(|w: &Weak<UnsafeCell<T>>| {
        let weak = WeakPtr {
            inner: Some(WeakSlot::Direct(w.clone())),
            guard: None,
        };
        UnsafeCell::new(f(&weak))
    });
    SharedPtr::from_arc(a)
}

/// Marks a value as `Send` although it holds raw pointers (R4.19).
///
/// Edition 2021 closures capture disjoint fields: inside a `move` closure write
/// `wrapper.into_inner()` (a by-value method, so the whole wrapper is captured) rather than
/// `wrapper.0`.
///
/// The assertion is written at each site: the only constructor is the `unsafe fn new`
/// (BUG-15b, SHIM-B2), so safe code cannot wrap a value:
///
/// ```compile_fail
/// let w = libtransmission::shim::AssertSend(std::rc::Rc::new(1));
/// std::thread::spawn(move || drop(w.into_inner()));
/// ```
pub struct AssertSend<T>(T);

// SAFETY: the user asserts the upstream guarantee (pointee outlives the thread / is guarded).
unsafe impl<T> Send for AssertSend<T> {}

impl<T> AssertSend<T> {
    /// Wraps `v` so it may be moved to another thread.
    ///
    /// # Safety
    ///
    /// The caller guarantees that sending `v` to another thread is sound: every pointee
    /// outlives that thread's use of it, and every access to it from there is free of
    /// data races (guarded, or nothing else touches it meanwhile), as upstream relies on.
    // SAFETY: the obligation is on the caller, stated in `# Safety` above.
    pub unsafe fn new(v: T) -> Self {
        AssertSend(v)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

/// A raw pointer that may be moved to another thread. The pointer is inert: it is `Send` because moving an address
/// is harmless; every dereference is `unsafe` at the use site, which states why the pointee is live and unshared
/// there (UNS-05). The one `unsafe impl Send` for these pointers lives here.
pub struct SendPtr<T>(*mut T);

// SAFETY: the wrapper only carries the address; it is never dereferenced through the wrapper, and each dereference
// elsewhere is `unsafe` with its own argument that the pointee is live and not raced on the receiving thread.
unsafe impl<T> Send for SendPtr<T> {}

impl<T> Clone for SendPtr<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for SendPtr<T> {}

impl<T> SendPtr<T> {
    pub fn new(p: *mut T) -> Self {
        SendPtr(p)
    }
    /// A method (not a field read) so that a closure captures the whole `SendPtr`, which is `Send`, not the raw field.
    pub fn get(self) -> *mut T {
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
    fn from_box_keeps_address() {
        let b = Box::new(77i64);
        let addr = &*b as *const i64;
        let sp = SharedPtr::from_box(b);
        assert_eq!(sp.get() as *const i64, addr);
        let w = WeakPtr::from(&sp);
        assert_eq!(w.lock().get() as *const i64, addr);
        assert_eq!(sp.use_count(), 1);
        // SAFETY: single thread.
        assert_eq!(unsafe { *sp.get() }, 77);
        drop(sp);
        assert!(w.expired());
    }

    #[test]
    fn from_box_dyn_pointee() {
        trait T {
            fn n(&self) -> i32;
        }
        impl T for i32 {
            fn n(&self) -> i32 {
                *self
            }
        }
        let b: Box<dyn T> = Box::new(4i32);
        let addr = &*b as *const dyn T as *const u8;
        let sp: SharedPtr<dyn T> = SharedPtr::from_box(b);
        assert_eq!(sp.get_unsized() as *const u8, addr);
        // SAFETY: single thread.
        assert_eq!(unsafe { (*sp.get_unsized()).n() }, 4);
    }

    #[test]
    #[should_panic(expected = "made from a box")]
    fn into_arc_rejects_box() {
        let _ = SharedPtr::from_box(Box::new(1i32)).into_arc();
    }

    #[test]
    fn from_box_owns_value() {
        let sp = SharedPtr::from_box(Box::new(String::from("box")));
        let w = WeakPtr::from(&sp);
        assert_eq!(sp.use_count(), 1);
        // SAFETY: single thread.
        assert_eq!(unsafe { (*sp.get()).as_str() }, "box");
        assert_eq!(w.lock().use_count(), 2);
        drop(sp);
        assert!(w.expired());
    }

    #[test]
    fn deleter_runs_once_after_last_owner() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let runs = Arc::new(AtomicUsize::new(0));
        let r = runs.clone();
        let a = SharedPtr::with_deleter(7i32, move |v: &mut i32| {
            assert_eq!(*v, 7);
            r.fetch_add(1, Ordering::SeqCst);
        });
        let b = a.clone();
        let w = WeakPtr::from(&a);
        assert_eq!(a.use_count(), 2);
        assert_eq!(w.use_count(), 2);
        drop(a);
        assert_eq!(runs.load(Ordering::SeqCst), 0);
        assert_eq!(w.lock().use_count(), 2);
        drop(b);
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert!(w.expired());
        assert!(w.lock().is_null());
    }

    #[test]
    #[should_panic(expected = "into_arc")]
    fn into_arc_rejects_deleter() {
        let sp = SharedPtr::with_deleter(1i32, |_: &mut i32| {});
        let _ = sp.into_arc();
    }

    #[test]
    fn enable_shared_from_this() {
        struct P {
            weak_this: WeakPtr<P>,
            v: i32,
        }
        let sp = make_shared_cyclic(|w| P {
            weak_this: w.clone(),
            v: 3,
        });
        // SAFETY: single thread.
        let again = unsafe { (*sp.get()).weak_this.lock() };
        assert!(again.ptr_eq(&sp));
        // SAFETY: single thread.
        assert_eq!(unsafe { (*again.get()).v }, 3);
    }

    #[test]
    fn box_cyclic_keeps_address_and_weak_expired_inside() {
        struct P {
            weak_this: WeakPtr<P>,
            expired_inside: bool,
        }
        let sp = SharedPtr::from_box_cyclic(|w| {
            Box::new(P {
                weak_this: w.clone(),
                expired_inside: w.lock().is_null(),
            })
        });
        // SAFETY: single thread.
        let p = unsafe { &*sp.get() };
        assert!(p.expired_inside);
        assert!(p.weak_this.lock().ptr_eq(&sp));
    }

    #[test]
    fn assert_send_crosses_threads() {
        let mut x = 41i32;
        // SAFETY: x outlives the join below and only the spawned thread touches it until then.
        let p = unsafe { AssertSend::new(&mut x as *mut i32) };
        let h = std::thread::spawn(move || {
            let p = p.into_inner();
            // SAFETY: x outlives the join below and nobody else touches it.
            unsafe { *p += 1 };
        });
        h.join().unwrap();
        assert_eq!(x, 42);
    }
}
