//! Concurrency (RULEBOOK R4.19, section 11). Poisoning is ignored throughout.

use super::time::ChronoDuration;
use std::sync::{self, PoisonError};
use std::thread::{self, ThreadId};
use std::time::Duration;

fn unpoison<T>(r: Result<T, PoisonError<T>>) -> T {
    r.unwrap_or_else(PoisonError::into_inner)
}

/// `std::mutex`.
#[derive(Debug, Default)]
pub struct Mutex(sync::Mutex<()>);

/// The guard (`std::unique_lock<std::mutex>` / `lock_guard`); may be unlocked and relocked.
pub struct MutexGuard<'a> {
    g: Option<sync::MutexGuard<'a, ()>>,
    m: &'a Mutex,
}

impl Mutex {
    pub const fn new() -> Self {
        Mutex(sync::Mutex::new(()))
    }
    pub fn lock(&self) -> MutexGuard<'_> {
        MutexGuard {
            g: Some(unpoison(self.0.lock())),
            m: self,
        }
    }
    pub fn try_lock(&self) -> Option<MutexGuard<'_>> {
        match self.0.try_lock() {
            Ok(g) => Some(MutexGuard {
                g: Some(g),
                m: self,
            }),
            Err(sync::TryLockError::Poisoned(p)) => Some(MutexGuard {
                g: Some(p.into_inner()),
                m: self,
            }),
            Err(sync::TryLockError::WouldBlock) => None,
        }
    }
}

impl MutexGuard<'_> {
    pub fn owns_lock(&self) -> bool {
        self.g.is_some()
    }
    pub fn unlock(&mut self) {
        self.g = None;
    }
    pub fn relock(&mut self) {
        if self.g.is_none() {
            self.g = Some(unpoison(self.m.0.lock()));
        }
    }
}

/// `std::condition_variable`.
#[derive(Debug, Default)]
pub struct Condvar(sync::Condvar);

impl Condvar {
    pub const fn new() -> Self {
        Condvar(sync::Condvar::new())
    }
    /// Waits until `pred()` is true.
    pub fn wait(&self, lock: &mut MutexGuard<'_>, mut pred: impl FnMut() -> bool) {
        let g = lock.g.take().expect("wait on an unlocked guard");
        lock.g = Some(unpoison(self.0.wait_while(g, |_| !pred())));
    }
    /// Waits until `pred()` is true or the duration passes; returns `pred()`'s final value.
    pub fn wait_for(
        &self,
        lock: &mut MutexGuard<'_>,
        d: impl ChronoDuration,
        mut pred: impl FnMut() -> bool,
    ) -> bool {
        let g = lock.g.take().expect("wait on an unlocked guard");
        let (g, res) = unpoison(self.0.wait_timeout_while(g, d.to_std(), |_| !pred()));
        lock.g = Some(g);
        !res.timed_out()
    }
    pub fn notify_one(&self) {
        self.0.notify_one();
    }
    pub fn notify_all(&self) {
        self.0.notify_all();
    }
}

/// `std::recursive_mutex`.
#[derive(Debug, Default)]
pub struct RecursiveMutex {
    st: sync::Mutex<(Option<ThreadId>, usize)>,
    cv: sync::Condvar,
}

/// `std::unique_lock<std::recursive_mutex>`.
pub struct RecursiveGuard<'a> {
    m: &'a RecursiveMutex,
    held: bool,
}

impl RecursiveMutex {
    pub const fn new() -> Self {
        RecursiveMutex {
            st: sync::Mutex::new((None, 0)),
            cv: sync::Condvar::new(),
        }
    }
    fn acquire(&self) {
        let me = thread::current().id();
        let mut st = unpoison(self.st.lock());
        loop {
            match st.0 {
                None => {
                    *st = (Some(me), 1);
                    return;
                }
                Some(o) if o == me => {
                    st.1 += 1;
                    return;
                }
                _ => st = unpoison(self.cv.wait(st)),
            }
        }
    }
    fn try_acquire(&self) -> bool {
        let me = thread::current().id();
        let mut st = unpoison(self.st.lock());
        match st.0 {
            None => {
                *st = (Some(me), 1);
                true
            }
            Some(o) if o == me => {
                st.1 += 1;
                true
            }
            _ => false,
        }
    }
    fn release(&self) {
        let mut st = unpoison(self.st.lock());
        st.1 -= 1;
        if st.1 == 0 {
            st.0 = None;
            self.cv.notify_one();
        }
    }
    pub fn lock(&self) -> RecursiveGuard<'_> {
        self.acquire();
        RecursiveGuard {
            m: self,
            held: true,
        }
    }
    pub fn try_lock(&self) -> Option<RecursiveGuard<'_>> {
        self.try_acquire().then(|| RecursiveGuard {
            m: self,
            held: true,
        })
    }
}

impl RecursiveGuard<'_> {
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

impl Drop for RecursiveGuard<'_> {
    fn drop(&mut self) {
        self.unlock();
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

struct PState<T> {
    value: Option<T>,
    done: bool,
    broken: bool,
}
type Shared<T> = sync::Arc<(sync::Mutex<PState<T>>, sync::Condvar)>;

/// `std::promise<T>`.
pub struct Promise<T> {
    sh: Shared<T>,
    future_taken: bool,
}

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
            sh: sync::Arc::new((
                sync::Mutex::new(PState {
                    value: None,
                    done: false,
                    broken: false,
                }),
                sync::Condvar::new(),
            )),
            future_taken: false,
        }
    }
    pub fn get_future(&mut self) -> Future<T> {
        assert!(!self.future_taken, "future already retrieved");
        self.future_taken = true;
        Future {
            sh: self.sh.clone(),
        }
    }
    pub fn set_value(&mut self, v: T) {
        let mut st = unpoison(self.sh.0.lock());
        assert!(!st.done, "promise already satisfied");
        st.value = Some(v);
        st.done = true;
        self.sh.1.notify_all();
    }
}

impl<T> Drop for Promise<T> {
    fn drop(&mut self) {
        let mut st = unpoison(self.sh.0.lock());
        if !st.done {
            st.done = true;
            st.broken = true;
            self.sh.1.notify_all();
        }
    }
}

impl<T> Future<T> {
    /// Blocks until the value is set; panics on a broken promise.
    pub fn get(self) -> T {
        self.wait();
        let mut st = unpoison(self.sh.0.lock());
        assert!(!st.broken, "broken promise");
        st.value.take().expect("value already taken")
    }
    pub fn wait(&self) {
        let st = unpoison(self.sh.0.lock());
        drop(unpoison(self.sh.1.wait_while(st, |s| !s.done)));
    }
    /// True when ready within `d`.
    pub fn wait_for(&self, d: impl ChronoDuration) -> bool {
        let st = unpoison(self.sh.0.lock());
        let (st, _) = unpoison(self.sh.1.wait_timeout_while(st, d.to_std(), |s| !s.done));
        st.done
    }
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
    /// Blocks until the task ends and returns its value; panics if the task panicked.
    pub fn get(mut self) -> T {
        self.handle
            .take()
            .expect("handle is taken only by get or drop")
            .join()
            .unwrap()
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
