//! Concurrency (RULEBOOK R4.19, section 11). Poisoning is ignored throughout.

use super::time::ChronoDuration;
use std::ops::Deref;
use std::sync::{self, PoisonError};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

fn unpoison<T>(r: Result<T, PoisonError<T>>) -> T {
    r.unwrap_or_else(PoisonError::into_inner)
}

/// The acquire/release pair behind a guard; implemented by the two mutexes with a guard type.
mod raw {
    /// Sealed: only this module's users can name it, so `release` stays out of safe reach.
    pub trait RawLock {
        fn acquire(&self);
        fn release(&self);
    }
}
use raw::RawLock;

/// The guard of `Mutex` (`std::unique_lock<std::mutex>` / `lock_guard`), of `RecursiveMutex`
/// (`std::unique_lock<std::recursive_mutex>`) and of an `Arc<RecursiveMutex>`; may be unlocked and
/// relocked. `R` is whatever reaches the mutex: a borrow, or an `Arc` that keeps it alive.
pub struct Guard<R: Deref>
where
    R::Target: RawLock,
{
    m: R,
    held: bool,
}

impl<R: Deref> Guard<R>
where
    R::Target: RawLock,
{
    /// A guard over `m`, which the caller has just locked.
    fn locked(m: R) -> Self {
        Guard { m, held: true }
    }
    pub fn owns_lock(&self) -> bool {
        self.held
    }
    pub fn unlock(&mut self) {
        if self.held {
            self.m.release();
            self.held = false;
        }
    }
    pub fn relock(&mut self) {
        if !self.held {
            self.m.acquire();
            self.held = true;
        }
    }
}

impl<R: Deref> Drop for Guard<R>
where
    R::Target: RawLock,
{
    fn drop(&mut self) {
        self.unlock();
    }
}

/// `std::mutex`. The state is a flag under a std mutex, so the lock can also be taken and
/// released without a guard (`lock_raw`/`unlock_raw`, for C callbacks). BUG-108 part 3 [deviation: shim.conc.004]:
/// both fields are in one `UnsafeCell` (as `Condvar`, part 2), so the `&Mutex` of a releasing thread has no frozen
/// bytes and no protector over them, and `release` finishes under the internal guard, so a thread that takes the
/// lock after it may free the Mutex (C++ allows destruction right after `unlock`).
#[derive(Debug, Default)]
pub struct Mutex(std::cell::UnsafeCell<MutexState>);

#[derive(Debug, Default)]
struct MutexState {
    locked: sync::Mutex<bool>,
    cv: sync::Condvar,
}

// SAFETY: the state is reached only through `inner()` as a shared reference, and no `&mut` to it is ever made; its
// fields are a std Mutex and a std Condvar, both Sync
unsafe impl Sync for Mutex {}
// keeps the auto trait the Mutex had before BUG-108 (the UnsafeCell would remove it); poisoning is ignored throughout
impl std::panic::RefUnwindSafe for Mutex {}

/// The guard (`std::unique_lock<std::mutex>` / `lock_guard`).
pub type MutexGuard<'a> = Guard<&'a Mutex>;

impl Mutex {
    pub const fn new() -> Self {
        Mutex(std::cell::UnsafeCell::new(MutexState {
            locked: sync::Mutex::new(false),
            cv: sync::Condvar::new(),
        }))
    }
    fn inner(&self) -> &MutexState {
        // SAFETY: the cell is never accessed mutably (no `get_mut`, no `&mut` from `get()`), so a shared reference
        // for the life of `&self` aliases nothing mutable
        unsafe { &*self.0.get() }
    }
    fn state(&self) -> sync::MutexGuard<'_, bool> {
        unpoison(self.inner().locked.lock())
    }
    fn try_acquire(&self) -> bool {
        let mut l = self.state();
        if *l {
            false
        } else {
            *l = true;
            true
        }
    }
    pub fn lock(&self) -> MutexGuard<'_> {
        self.acquire();
        Guard::locked(self)
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_>> {
        self.try_acquire().then(|| Guard::locked(self))
    }
    /// `m.lock()` without a guard, for a lock taken in one C callback and released in another.
    ///
    /// # Safety
    /// Every call must be paired with exactly one later `unlock_raw` on the same mutex, and the
    /// mutex must not be moved or dropped while locked. Do not mix with a guard on the same lock
    /// in the same scope.
    pub unsafe fn lock_raw(&self) {
        self.acquire();
    }
    /// Releases a lock taken by `lock_raw` or `try_lock_raw`.
    ///
    /// # Safety
    /// The mutex must be held by a `lock_raw`/`try_lock_raw` call that has not been released.
    pub unsafe fn unlock_raw(&self) {
        self.release();
    }
    /// `m.try_lock()` without a guard; true when the lock was taken (then `unlock_raw` is owed).
    ///
    /// # Safety
    /// Same contract as `lock_raw` when this returns true; nothing is owed when it returns false.
    pub unsafe fn try_lock_raw(&self) -> bool {
        self.try_acquire()
    }
}

impl RawLock for Mutex {
    fn acquire(&self) {
        let mut l = self.state();
        while *l {
            l = unpoison(self.inner().cv.wait(l));
        }
        *l = true;
    }
    fn release(&self) {
        let st = self.inner();
        let mut l = unpoison(st.locked.lock());
        *l = false;
        st.cv.notify_one();
        // `l` drops here: its unlock is the last access to this Mutex; a thread that takes the lock sees it only
        // after that, and may then free the Mutex (BUG-108 part 3)
    }
}

/// `std::condition_variable`. Waiters park on a generation counter: a notify bumps it, and a
/// waiter reads it while still holding the mutex, so no wakeup is lost. BUG-108 part 2 [deviation: shim.conc.003]:
/// both fields are in one `UnsafeCell` (so the `&Condvar` of a notifier has no frozen bytes and no protector over
/// them), and a notify finishes under the internal mutex, so a waiter that sees the new generation may free the
/// Condvar once that unlock has run, as `~condition_variable` allows once the waiters are notified.
#[derive(Debug, Default)]
pub struct Condvar(std::cell::UnsafeCell<CondvarState>);

#[derive(Debug, Default)]
struct CondvarState {
    generation: sync::Mutex<u64>,
    cv: sync::Condvar,
}

// SAFETY: the state is reached only through `inner()` as a shared reference, and no `&mut` to it is ever made; its
// fields are a std Mutex and a std Condvar, both Sync
unsafe impl Sync for Condvar {}
// keeps the auto trait the Condvar had before BUG-108 (the UnsafeCell would remove it); poisoning is ignored throughout
impl std::panic::RefUnwindSafe for Condvar {}

/// `std::condition_variable_any`: the same type serves the shim mutex (its only lock type).
pub type CondvarAny = Condvar;

impl Condvar {
    pub const fn new() -> Self {
        Condvar(std::cell::UnsafeCell::new(CondvarState {
            generation: sync::Mutex::new(0),
            cv: sync::Condvar::new(),
        }))
    }
    fn inner(&self) -> &CondvarState {
        // SAFETY: the cell is never accessed mutably (no `get_mut`, no `&mut` from `get()`), so a shared reference
        // for the life of `&self` aliases nothing mutable
        unsafe { &*self.0.get() }
    }
    /// Reads the generation, runs `release` (which drops the caller's lock), then blocks until a notify
    /// moves the generation past what was read, or until `timeout` passes. True when notified.
    fn park(&self, timeout: Option<Duration>, release: impl FnOnce()) -> bool {
        let st = self.inner();
        let seen = *unpoison(st.generation.lock());
        release();
        let g = unpoison(st.generation.lock());
        match timeout {
            None => drop(unpoison(st.cv.wait_while(g, |v| *v == seen))),
            Some(t) => drop(unpoison(st.cv.wait_timeout_while(g, t, |v| *v == seen))),
        }
        *unpoison(st.generation.lock()) != seen
    }
    /// Waits until `pred()` is true.
    pub fn wait(&self, lock: &mut MutexGuard<'_>, mut pred: impl FnMut() -> bool) {
        while !pred() {
            self.park(None, || lock.unlock());
            lock.relock();
        }
    }
    /// Waits until `pred()` is true or the duration passes; returns `pred()`'s final value.
    pub fn wait_for(
        &self,
        lock: &mut MutexGuard<'_>,
        d: impl ChronoDuration,
        mut pred: impl FnMut() -> bool,
    ) -> bool {
        let deadline = Instant::now().checked_add(d.to_std());
        loop {
            if pred() {
                return true;
            }
            let timeout = match deadline {
                None => None,
                Some(dl) => {
                    let left = dl.saturating_duration_since(Instant::now());
                    if left.is_zero() {
                        return false;
                    }
                    Some(left)
                }
            };
            self.park(timeout, || lock.unlock());
            lock.relock();
        }
    }
    // [deviation: shim.conc.001]
    /// `std::condition_variable_any::wait` on a recursive mutex: releases it, waits for a notify, takes it back.
    pub fn wait_any(&self, lock: &RecursiveMutex) {
        self.park(None, || lock.release());
        lock.acquire();
    }
    /// As `wait_any` with a timeout; returns `true` when notified, `false` when the duration passed.
    pub fn wait_any_for(&self, lock: &RecursiveMutex, d: impl ChronoDuration) -> bool {
        let notified = self.park(Some(d.to_std()), || lock.release());
        lock.acquire();
        notified
    }
    pub fn notify_one(&self) {
        self.notify_all();
    }
    pub fn notify_all(&self) {
        let st = self.inner();
        let mut g = unpoison(st.generation.lock());
        *g += 1;
        st.cv.notify_all();
        // `g` drops here: its unlock is the last access to this Condvar; a waiter sees the new generation only after
        // it, and may then free the Condvar (BUG-108 part 2)
    }
}

/// Owner of a `RecursiveMutex`: the locking thread (if any) and its recursion depth.
#[derive(Debug, Default)]
struct Owner {
    thread: Option<ThreadId>,
    depth: usize,
}

/// `std::recursive_mutex`. BUG-113 [deviation: shim.conc.005]: both fields are in one `UnsafeCell` (as `Mutex`, BUG-108
/// part 3), so the `&RecursiveMutex` of a releasing thread has no frozen bytes and no protector over them, and a thread
/// that takes the lock after `release` may free the object (C++ allows destruction right after `unlock`).
#[derive(Debug, Default)]
pub struct RecursiveMutex(std::cell::UnsafeCell<RecursiveState>);

#[derive(Debug, Default)]
struct RecursiveState {
    st: sync::Mutex<Owner>,
    cv: sync::Condvar,
}

// SAFETY: the state is reached only through `inner()` as a shared reference, and no `&mut` to it is ever made; its
// fields are a std Mutex and a std Condvar, both Sync
unsafe impl Sync for RecursiveMutex {}
// keeps the auto trait the RecursiveMutex had before BUG-113 (the UnsafeCell would remove it); poisoning is ignored
impl std::panic::RefUnwindSafe for RecursiveMutex {}

/// `std::unique_lock<std::recursive_mutex>`.
pub type RecursiveGuard<'a> = Guard<&'a RecursiveMutex>;

/// `std::unique_lock<std::recursive_mutex>` that owns a clone of the mutex's `Arc` instead of a borrow (UNS-02, D-080):
/// a session-wide guard must not keep a shared borrow of the object that owns the mutex alive, because that object is
/// also reached through `&mut` receivers while the guard lives; the `Arc` keeps the mutex alive for the guard's life.
pub type RecursiveRawGuard = Guard<sync::Arc<RecursiveMutex>>;

impl RecursiveMutex {
    pub const fn new() -> Self {
        RecursiveMutex(std::cell::UnsafeCell::new(RecursiveState {
            st: sync::Mutex::new(Owner {
                thread: None,
                depth: 0,
            }),
            cv: sync::Condvar::new(),
        }))
    }
    fn inner(&self) -> &RecursiveState {
        // SAFETY: the cell is never accessed mutably (no `get_mut`, no `&mut` from `get()`), so a shared reference
        // for the life of `&self` aliases nothing mutable
        unsafe { &*self.0.get() }
    }
    fn try_acquire(&self) -> bool {
        let me = thread::current().id();
        let mut st = unpoison(self.inner().st.lock());
        match st.thread {
            None => {
                *st = Owner {
                    thread: Some(me),
                    depth: 1,
                };
                true
            }
            Some(o) if o == me => {
                st.depth += 1;
                true
            }
            _ => false,
        }
    }
    pub fn lock(&self) -> RecursiveGuard<'_> {
        self.acquire();
        Guard::locked(self)
    }
    pub fn try_lock(&self) -> Option<RecursiveGuard<'_>> {
        self.try_acquire().then(|| Guard::locked(self))
    }
}

impl RecursiveMutex {
    /// RW-19d H1; BUG-106: whether the calling thread owns this mutex (tr_torrentNew's inline test, DEV torrent.596).
    /// Race-free for that question: only the calling thread sets the owner to itself or clears it.
    pub(crate) fn held_by_current_thread(&self) -> bool {
        unpoison(self.inner().st.lock()).thread == Some(thread::current().id())
    }
}

impl RawLock for RecursiveMutex {
    fn acquire(&self) {
        let me = thread::current().id();
        let inner = self.inner();
        let mut st = unpoison(inner.st.lock());
        loop {
            match st.thread {
                None => {
                    *st = Owner {
                        thread: Some(me),
                        depth: 1,
                    };
                    return;
                }
                Some(o) if o == me => {
                    st.depth += 1;
                    return;
                }
                _ => st = unpoison(inner.cv.wait(st)),
            }
        }
    }
    fn release(&self) {
        let inner = self.inner();
        let mut st = unpoison(inner.st.lock());
        st.depth -= 1;
        if st.depth == 0 {
            st.thread = None;
            inner.cv.notify_one();
        }
        // `st` drops here: its unlock is the last access to this RecursiveMutex; a thread that takes the lock sees it
        // only after that, and may then free it (BUG-113)
    }
}

impl Guard<sync::Arc<RecursiveMutex>> {
    /// Locks `m` and returns the guard.
    pub fn new(m: sync::Arc<RecursiveMutex>) -> Self {
        m.acquire();
        Guard::locked(m)
    }
}

/// `std::shared_mutex`.
#[derive(Debug, Default)]
pub struct SharedMutex(sync::RwLock<()>);

pub struct SharedGuard<'a>(#[allow(dead_code)] sync::RwLockReadGuard<'a, ()>);
pub struct ExclusiveGuard<'a>(#[allow(dead_code)] sync::RwLockWriteGuard<'a, ()>);

impl SharedMutex {
    pub const fn new() -> Self {
        SharedMutex(sync::RwLock::new(()))
    }
    /// `std::shared_lock{ m }`.
    pub fn lock_shared(&self) -> SharedGuard<'_> {
        SharedGuard(unpoison(self.0.read()))
    }
    /// Exclusive lock (`std::scoped_lock{ m }` / `unique_lock`).
    pub fn lock(&self) -> ExclusiveGuard<'_> {
        ExclusiveGuard(unpoison(self.0.write()))
    }
    pub fn try_lock(&self) -> Option<ExclusiveGuard<'_>> {
        match self.0.try_write() {
            Ok(g) => Some(ExclusiveGuard(g)),
            Err(sync::TryLockError::Poisoned(p)) => Some(ExclusiveGuard(p.into_inner())),
            Err(sync::TryLockError::WouldBlock) => None,
        }
    }
}

/// Anything `lock_all` can lock exclusively.
pub trait Lockable {
    type Guard<'a>
    where
        Self: 'a;
    fn lock_guard(&self) -> Self::Guard<'_>;
    fn try_lock_guard(&self) -> Option<Self::Guard<'_>>;
}

impl Lockable for Mutex {
    type Guard<'a> = MutexGuard<'a>;
    fn lock_guard(&self) -> MutexGuard<'_> {
        self.lock()
    }
    fn try_lock_guard(&self) -> Option<MutexGuard<'_>> {
        self.try_lock()
    }
}
impl Lockable for RecursiveMutex {
    type Guard<'a> = RecursiveGuard<'a>;
    fn lock_guard(&self) -> RecursiveGuard<'_> {
        self.lock()
    }
    fn try_lock_guard(&self) -> Option<RecursiveGuard<'_>> {
        self.try_lock()
    }
}
impl Lockable for SharedMutex {
    type Guard<'a> = ExclusiveGuard<'a>;
    fn lock_guard(&self) -> ExclusiveGuard<'_> {
        self.lock()
    }
    fn try_lock_guard(&self) -> Option<ExclusiveGuard<'_>> {
        self.try_lock()
    }
}

/// `std::scoped_lock{ m1, m2 }`: locks both without deadlock (try-and-back-off, as `std::lock`).
pub fn lock_all<'a, A: Lockable, B: Lockable>(a: &'a A, b: &'a B) -> (A::Guard<'a>, B::Guard<'a>) {
    loop {
        let ga = a.lock_guard();
        if let Some(gb) = b.try_lock_guard() {
            return (ga, gb);
        }
        drop(ga);
        let gb = b.lock_guard();
        if let Some(ga) = a.try_lock_guard() {
            return (ga, gb);
        }
        drop(gb);
    }
}

/// The state of a promise/future pair: `Taken` is a value that `Future::get` has moved out.
enum PState<T> {
    Pending,
    Ready(T),
    Taken,
    Broken,
}

impl<T> PState<T> {
    fn is_done(&self) -> bool {
        !matches!(self, PState::Pending)
    }
}
type Shared<T> = sync::Arc<(sync::Mutex<PState<T>>, sync::Condvar)>;

/// `std::promise<T>`. BUG-108 [deviation: shim.conc.002]: every byte of the promise is in one `UnsafeCell`, so the
/// `&Promise` that `set_value` receives carries no protector (rust-lang/rust#55005): a waiter may free its promise as
/// soon as the value is published, while `set_value` has not yet returned (C++ allows the same for a member function
/// that touches nothing after that point).
pub struct Promise<T> {
    cell: std::cell::UnsafeCell<PromiseCell<T>>,
}

struct PromiseCell<T> {
    sh: Shared<T>,
    future_taken: bool,
}

// SAFETY: the cell is written only through `&mut Promise` (get_future, drop) and read through `&Promise` only by
// set_value's clone of the Arc, so shared `&Promise`s on several threads never race a write; the shared state is
// Send + Sync for T: Send, the bound the auto impl had before BUG-108
unsafe impl<T: Send> Sync for Promise<T> {}
// keeps the auto trait the promise had before BUG-108 (the UnsafeCell would remove it); poisoning is ignored throughout
impl<T> std::panic::RefUnwindSafe for Promise<T> {}

/// `std::future<T>`.
pub struct Future<T> {
    sh: Shared<T>,
}

impl<T> Default for Promise<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Promise<T> {
    pub fn new() -> Self {
        Promise {
            cell: std::cell::UnsafeCell::new(PromiseCell {
                sh: sync::Arc::new((sync::Mutex::new(PState::Pending), sync::Condvar::new())),
                future_taken: false,
            }),
        }
    }
    pub fn get_future(&mut self) -> Future<T> {
        let c = self.cell.get_mut();
        assert!(!c.future_taken, "future already retrieved");
        c.future_taken = true;
        Future { sh: c.sh.clone() }
    }
    /// Sets the value and wakes the waiters. The promise is read only before the value is published (the clone below):
    /// from the unlock on, a waiter may already have freed it (BUG-108), so the rest runs on this call's own count of
    /// the shared state, which keeps the mutex and condvar alive through the unlock and its wake.
    pub fn set_value(&self, v: T) {
        // SAFETY: a shared read of the cell; the cell is written only through `&mut Promise`, and none exists during this
        // read, because the waiter touches the promise only after the publish, which comes after this read
        let sh = unsafe { &*self.cell.get() }.sh.clone();
        let mut st = unpoison(sh.0.lock());
        assert!(!st.is_done(), "promise already satisfied");
        *st = PState::Ready(v);
        sh.1.notify_all();
        drop(st);
    }
}

impl<T> Drop for Promise<T> {
    fn drop(&mut self) {
        let sh = &self.cell.get_mut().sh;
        let mut st = unpoison(sh.0.lock());
        if !st.is_done() {
            *st = PState::Broken;
            sh.1.notify_all();
        }
    }
}

impl<T> Future<T> {
    /// Blocks until the value is set; panics on a broken promise.
    pub fn get(self) -> T {
        self.wait();
        let mut st = unpoison(self.sh.0.lock());
        assert!(!matches!(*st, PState::Broken), "broken promise");
        match std::mem::replace(&mut *st, PState::Taken) {
            PState::Ready(v) => v,
            _ => panic!("value already taken"),
        }
    }
    pub fn wait(&self) {
        let st = unpoison(self.sh.0.lock());
        drop(unpoison(self.sh.1.wait_while(st, |s| !s.is_done())));
    }
    /// True when ready within `d`.
    pub fn wait_for(&self, d: impl ChronoDuration) -> bool {
        let st = unpoison(self.sh.0.lock());
        let (st, _) = unpoison(
            self.sh
                .1
                .wait_timeout_while(st, d.to_std(), |s| !s.is_done()),
        );
        st.is_done()
    }
}

/// `std::packaged_task<T()>` run on a new thread: returns the future of its result. A panic in
/// `f` breaks the promise, so `get()` panics as with a broken C++ promise.
pub fn packaged_task<T, F>(f: F) -> Future<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let mut p = Promise::new();
    let fut = p.get_future();
    thread::spawn(move || p.set_value(f()));
    fut
}

/// `std::this_thread::sleep_for(d)` (negative durations return at once).
pub fn sleep_for(d: impl ChronoDuration) {
    let d: Duration = d.to_std();
    if !d.is_zero() {
        thread::sleep(d);
    }
}

/// `std::future<T>` returned by `std::async(std::launch::async, f)` (RULEBOOK 1.3 item 16, D-058).
/// `get()` joins the task and returns its value. Dropping it without `get()` joins too, as the C++
/// future's destructor blocks, so the task never outlives what it borrows.
pub struct AsyncFuture<T> {
    handle: Option<thread::JoinHandle<T>>,
}

/// `std::async(std::launch::async, f)`: runs `f` on a new thread.
pub fn async_launch<T, F>(f: F) -> AsyncFuture<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    AsyncFuture {
        handle: Some(thread::spawn(f)),
    }
}

impl<T> AsyncFuture<T> {
    /// True when the task has ended (`std::future::wait_for(0ms) == ready`).
    pub fn is_ready(&self) -> bool {
        self.handle.as_ref().is_some_and(|h| h.is_finished())
    }

    /// Blocks until the task ends and returns its value; panics if the task panicked.
    pub fn get(mut self) -> T {
        self.handle
            .take()
            .expect("handle is taken only by get or drop")
            .join()
            // SHIM-B6: rethrow the task's own panic payload (as C++ future::get rethrows the exception); on the session
            // thread the rethrow ends the process at once, as upstream's rethrow reaches std::terminate (BUG-109, DEV
            // session_thread.018)
            .unwrap_or_else(|payload| crate::session_thread::resume_unwind_or_abort(payload))
    }
}

impl<T> Drop for AsyncFuture<T> {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            // a task panic is not rethrown here, as C++ future destructors do not rethrow
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::time::{milliseconds, seconds};
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn mutex_excludes_and_unlocks() {
        let m = Mutex::new();
        let mut g = m.lock();
        assert!(m.try_lock().is_none());
        g.unlock();
        assert!(!g.owns_lock());
        assert!(m.try_lock().is_some());
        g.relock();
        assert!(m.try_lock().is_none());
        drop(g);
        assert!(m.try_lock().is_some());
    }

    #[test]
    fn future_get_rethrows_task_panic_payload() {
        // SHIM-B6: the original panic payload reaches the caller of get().
        let err = std::panic::catch_unwind(|| async_launch(|| -> i32 { panic!("boom") }).get())
            .expect_err("get() must rethrow");
        assert_eq!(err.downcast_ref::<&str>().copied(), Some("boom"));
    }

    #[test]
    fn poison_is_ignored() {
        let m = Arc::new(Mutex::new());
        let m2 = m.clone();
        let _ = thread::spawn(move || {
            let _g = m2.lock();
            panic!("poison");
        })
        .join();
        let _g = m.lock();
    }

    #[test]
    fn condvar_wait_and_wait_for() {
        let m = Arc::new(Mutex::new());
        let cv = Arc::new(Condvar::new());
        let flag = Arc::new(AtomicBool::new(false));
        let (m2, cv2, f2) = (m.clone(), cv.clone(), flag.clone());
        let h = thread::spawn(move || {
            sleep_for(milliseconds(20));
            let _l = m2.lock();
            f2.store(true, Ordering::SeqCst);
            cv2.notify_all();
        });
        let mut lock = m.lock();
        cv.wait(&mut lock, || flag.load(Ordering::SeqCst));
        assert!(flag.load(Ordering::SeqCst));
        assert!(cv.wait_for(&mut lock, milliseconds(1), || true));
        assert!(!cv.wait_for(&mut lock, milliseconds(10), || false));
        drop(lock);
        h.join().unwrap();
    }

    #[test]
    fn recursive_mutex() {
        let m = Arc::new(RecursiveMutex::new());
        let g1 = m.lock();
        let g2 = m.lock();
        let m2 = m.clone();
        let other = thread::spawn(move || m2.try_lock().is_some());
        assert!(!other.join().unwrap());
        drop(g1);
        let m3 = m.clone();
        assert!(!thread::spawn(move || m3.try_lock().is_some())
            .join()
            .unwrap());
        drop(g2);
        let m4 = m.clone();
        assert!(thread::spawn(move || m4.try_lock().is_some())
            .join()
            .unwrap());
    }

    #[test]
    fn shared_mutex() {
        let m = SharedMutex::new();
        let r1 = m.lock_shared();
        let r2 = m.lock_shared();
        assert!(m.try_lock().is_none());
        drop((r1, r2));
        let w = m.lock();
        assert!(m.try_lock().is_none());
        drop(w);
    }

    #[test]
    fn lock_all_no_deadlock() {
        let a = Arc::new(Mutex::new());
        let b = Arc::new(Mutex::new());
        let n = Arc::new(AtomicUsize::new(0));
        let hs: Vec<_> = (0..4)
            .map(|i| {
                let (a, b, n) = (a.clone(), b.clone(), n.clone());
                thread::spawn(move || {
                    for _ in 0..200 {
                        let _l = if i % 2 == 0 {
                            lock_all(&*a, &*b)
                        } else {
                            let (y, x) = lock_all(&*b, &*a);
                            (x, y)
                        };
                        n.fetch_add(1, Ordering::SeqCst);
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        assert_eq!(n.load(Ordering::SeqCst), 800);
    }

    #[test]
    fn promise_future() {
        let mut p = Promise::<()>::new();
        let f = p.get_future();
        assert!(!f.wait_for(milliseconds(5)));
        let h = thread::spawn(move || {
            sleep_for(milliseconds(10));
            p.set_value(());
        });
        f.get();
        h.join().unwrap();
        let mut p = Promise::<i32>::new();
        let f = p.get_future();
        p.set_value(7);
        assert!(f.wait_for(seconds(1)));
        assert_eq!(f.get(), 7);
    }

    #[test]
    #[should_panic(expected = "broken promise")]
    fn broken_promise() {
        let mut p = Promise::<i32>::new();
        let f = p.get_future();
        drop(p);
        f.get();
    }

    #[test]
    fn raw_lock_unlock_across_calls() {
        let m = Mutex::new();
        // SAFETY: paired with the unlock_raw below; m is not moved while locked.
        unsafe { m.lock_raw() };
        assert!(m.try_lock().is_none());
        // SAFETY: m was locked by lock_raw above.
        unsafe { m.unlock_raw() };
        assert!(m.try_lock().is_some());
        // SAFETY: m is unlocked, so try_lock_raw takes it and unlock_raw releases it.
        assert!(unsafe { m.try_lock_raw() });
        assert!(m.try_lock().is_none());
        // SAFETY: m was taken by try_lock_raw above.
        unsafe { m.unlock_raw() };
    }

    #[test]
    fn condvar_any_with_shim_mutex() {
        let m = Arc::new(Mutex::new());
        let cv = Arc::new(CondvarAny::new());
        let ready = Arc::new(AtomicUsize::new(0));
        let (m2, cv2, r2) = (m.clone(), cv.clone(), ready.clone());
        let h = thread::spawn(move || {
            sleep_for(milliseconds(10));
            let _g = m2.lock();
            r2.store(1, Ordering::SeqCst);
            cv2.notify_one();
        });
        let mut lock = m.lock();
        let r3 = ready.clone();
        cv.wait(&mut lock, || r3.load(Ordering::SeqCst) == 1);
        assert!(cv.wait_for(&mut lock, milliseconds(1), || true));
        drop(lock);
        h.join().unwrap();
    }

    #[test]
    fn packaged_task_delivers_value() {
        assert_eq!(packaged_task(|| 21 * 2).get(), 42);
    }

    #[test]
    #[should_panic(expected = "broken promise")]
    fn packaged_task_panic_breaks_promise() {
        packaged_task(|| -> i32 { panic!("task") }).get();
    }

    #[test]
    fn sleep_for_sleeps() {
        let t = std::time::Instant::now();
        sleep_for(milliseconds(15));
        assert!(t.elapsed() >= Duration::from_millis(15));
        sleep_for(milliseconds(-5));
    }

    #[test]
    fn async_get_returns_value() {
        assert_eq!(async_launch(|| 40 + 2).get(), 42);
    }

    #[test]
    fn async_get_waits_for_task() {
        let done = Arc::new(AtomicBool::new(false));
        let d = done.clone();
        let f = async_launch(move || {
            sleep_for(milliseconds(20));
            d.store(true, Ordering::SeqCst);
        });
        f.get();
        assert!(done.load(Ordering::SeqCst));
    }

    #[test]
    fn async_drop_joins_unjoined_task() {
        let done = Arc::new(AtomicBool::new(false));
        let d = done.clone();
        drop(async_launch(move || {
            sleep_for(milliseconds(20));
            d.store(true, Ordering::SeqCst);
        }));
        assert!(done.load(Ordering::SeqCst));
    }

    #[test]
    #[should_panic]
    fn async_get_rethrows_task_panic() {
        async_launch(|| -> i32 { panic!("task") }).get();
    }

    #[test]
    fn async_drop_ignores_task_panic() {
        drop(async_launch(|| -> i32 { panic!("task") }));
    }
}
