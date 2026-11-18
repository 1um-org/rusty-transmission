use crate::*;
use std::ffi::{c_int, c_short, c_void};
use tr_libevent_sys::*;
use crate::shim::sys::evutil_socket_t;
//@ upstream: libtransmission/session-thread.h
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
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| struct event_base;
// [no-equivalent: forward declaration]
//|
//| class tr_session_thread
//| {
//| public:
// [no-equivalent: access specifier]
//|     static void tr_evthread_init();
// [no-equivalent: declaration; definition in source section]
//|
//|     static std::unique_ptr<tr_session_thread> create();
// [no-equivalent: declaration; definition in source section]
//|     virtual ~tr_session_thread() = default;
// [no-equivalent: destructor is implicit]
//|
//|     [[nodiscard]] virtual struct event_base* event_base() noexcept = 0;
// [no-equivalent: pure virtual; implemented in tr_session_thread_impl]
//|
//|     [[nodiscard]] virtual bool am_in_session_thread() const noexcept = 0;
// [no-equivalent: pure virtual; implemented in tr_session_thread_impl]
//|
//|     virtual void queue(std::function<void(void)>&& func) = 0;
// [no-equivalent: pure virtual; implemented in tr_session_thread_impl]
//|
//|     virtual void run(std::function<void(void)>&& func) = 0;
// [no-equivalent: pure virtual; implemented in tr_session_thread_impl]
//|
//|     template<typename Func, typename... Args>
//|     void queue(Func&& func, Args&&... args)
//|     {
//|         // TODO(tearfur): Use C++20 P0780R2, GCC 9, clang 9
//|         queue(
//|             std::function<void(void)>{
//|                 [func = std::forward<Func>(func), args = std::make_tuple(std::forward<Args>(args)...)]()
//|                 { std::apply(std::move(func), std::move(args)); },
//|             });
// [no-equivalent: trait member; body in trait tr_session_thread at class end]
//|     }
//|
//|     template<typename Func, typename... Args>
//|     void run(Func&& func, Args&&... args)
//|     {
//|         // TODO(tearfur): Use C++20 P0780R2, GCC 9, clang 9
//|         run(std::function<void(void)>{
//|             [func = std::forward<Func>(func), args = std::make_tuple(std::forward<Args>(args)...)]()
//|             { std::apply(std::move(func), std::move(args)); },
//|         });
// [no-equivalent: trait member; body in trait tr_session_thread at class end]
//|     }
//| };
pub trait tr_session_thread {
    fn event_base(&mut self) -> *mut event_base;
    fn am_in_session_thread(&self) -> bool;
    /// Queues `func` for the session thread. The closure must be `Send`: a closure that is not (it holds an `Rc`, say)
    /// does not compile (BUG-15a, SESSION-B3). Closures that carry a pointer to a session-owned object use
    /// `crate::session::SessionPtr`.
    ///
    /// ```compile_fail
    /// use libtransmission::session_thread::tr_session_thread;
    /// fn f(t: &mut dyn tr_session_thread) {
    ///     let rc = std::rc::Rc::new(1);
    ///     t.queue(Box::new(move || drop(rc)));
    /// }
    /// ```
    ///
    /// The same call with a `Send` value compiles:
    ///
    /// ```
    /// use libtransmission::session_thread::tr_session_thread;
    /// fn f(t: &mut dyn tr_session_thread) {
    ///     let arc = std::sync::Arc::new(1);
    ///     t.queue(Box::new(move || drop(arc)));
    /// }
    /// ```
    // [deviation: session_thread.011]
    fn queue(&mut self, func: Box<dyn FnOnce() + Send>);
    // [deviation: session_thread.011]
    fn run(&mut self, func: Box<dyn FnOnce() + Send>);
    // [deviation: session_thread.001]
    fn queue__2<Func: Send + 'static, Args: tr_session_thread__Args<Func> + Send + 'static>(&mut self, func: Func, args: Args) where Self: Sized {
        self.queue(Box::new(move || Args::apply(func, args)));
    }
    // [deviation: session_thread.001]
    fn run__2<Func: Send + 'static, Args: tr_session_thread__Args<Func> + Send + 'static>(&mut self, func: Func, args: Args) where Self: Sized {
        self.run(Box::new(move || Args::apply(func, args)));
    }
}
// [no-equivalent: trait member; body in trait tr_session_thread at class end]
// [deviation: session_thread.007]
pub trait tr_session_thread__Args<F> {
    fn apply(f: F, args: Self);
}
impl<F: FnOnce()> tr_session_thread__Args<F> for () {
    fn apply(f: F, _args: ()) {
        f()
    }
}
impl<F: FnOnce(A), A> tr_session_thread__Args<F> for (A,) {
    fn apply(f: F, args: (A,)) {
        f(args.0)
    }
}
impl<F: FnOnce(A, B), A, B> tr_session_thread__Args<F> for (A, B) {
    fn apply(f: F, args: (A, B)) {
        f(args.0, args.1)
    }
}
impl<F: FnOnce(A, B, C), A, B, C> tr_session_thread__Args<F> for (A, B, C) {
    fn apply(f: F, args: (A, B, C)) {
        f(args.0, args.1, args.2)
    }
}
impl<F: FnOnce(A, B, C, D), A, B, C, D> tr_session_thread__Args<F> for (A, B, C, D) {
    fn apply(f: F, args: (A, B, C, D)) {
        f(args.0, args.1, args.2, args.3)
    }
}
//@ upstream: libtransmission/session-thread.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
use std::sync::atomic::{AtomicBool, Ordering};
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
use crate::shim::time::*;
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <list>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::move(), std::swap()
// [no-equivalent: #include of C++ standard library]
//|
//| #include <csignal>
use libc;
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <winsock2.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <event2/event.h>
use tr_libevent_sys::*;
//| #include <event2/thread.h>
// [no-equivalent: already imported]
//|
//| #include "libtransmission/session-thread.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils-ev.h"
use crate::utils_ev::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| // ---
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace tr_evthread_init_helpers
//| {
mod tr_evthread_init_helpers {
    use super::*;
//| void* lock_alloc(unsigned /*locktype*/)
//| {
pub extern "C" fn lock_alloc(_locktype: u32) -> *mut c_void {
//|     return new std::recursive_mutex{};
    Box::into_raw(Box::new(shim::RecursiveMutex::new())) as *mut c_void
//| }
}
//|
//| void lock_free(void* vlock, unsigned /*locktype*/)
//| {
// SAFETY: vlock is the RecursiveMutex that lock_alloc returned, freed once by libevent.
pub unsafe extern "C" fn lock_free(vlock: *mut c_void, _locktype: u32) {
//|     delete static_cast<std::recursive_mutex*>(vlock);
    drop(Box::from_raw(vlock as *mut shim::RecursiveMutex));
//| }
}
//|
//| int lock_lock(unsigned mode, void* vlock)
//| {
// SAFETY: vlock is a live RecursiveMutex from lock_alloc, as libevent passes it.
pub unsafe extern "C" fn lock_lock(mode: u32, vlock: *mut c_void) -> c_int {
//|     auto* lock = static_cast<std::recursive_mutex*>(vlock);
    let lock = vlock as *mut shim::RecursiveMutex;
//|     if ((mode & EVTHREAD_TRY) != 0U)
//|     {
    if (mode & EVTHREAD_TRY as u32) != 0 {
//|         auto const success = lock->try_lock();
        let success = (*lock).try_lock_raw();
//|         return success ? 0 : -1;
        return if success { 0 } else { -1 };
//|     }
    }
//|     lock->lock();
    (*lock).lock_raw();
//|     return 0;
    return 0;
//| }
}
//|
//| int lock_unlock(unsigned /*mode*/, void* vlock)
//| {
// SAFETY: vlock is a live RecursiveMutex that the calling thread holds, as libevent guarantees.
pub unsafe extern "C" fn lock_unlock(_mode: u32, vlock: *mut c_void) -> c_int {
//|     static_cast<std::recursive_mutex*>(vlock)->unlock();
    (*(vlock as *mut shim::RecursiveMutex)).unlock_raw();
//|     return 0;
    return 0;
//| }
}
//|
//| void* cond_alloc(unsigned /*condflags*/)
//| {
pub extern "C" fn cond_alloc(_condflags: u32) -> *mut c_void {
//|     return new std::condition_variable_any();
    Box::into_raw(Box::new(shim::CondvarAny::new())) as *mut c_void
//| }
}
//|
//| void cond_free(void* vcond)
//| {
// SAFETY: vcond is the condition variable that cond_alloc returned, freed once by libevent.
pub unsafe extern "C" fn cond_free(vcond: *mut c_void) {
//|     delete static_cast<std::condition_variable_any*>(vcond);
    drop(Box::from_raw(vcond as *mut shim::CondvarAny));
//| }
}
//|
//| int cond_signal(void* vcond, int broadcast)
//| {
// SAFETY: vcond is a live condition variable from cond_alloc, as libevent passes it.
pub unsafe extern "C" fn cond_signal(vcond: *mut c_void, broadcast: c_int) -> c_int {
//|     auto* cond = static_cast<std::condition_variable_any*>(vcond);
    let cond = &*(vcond as *const shim::CondvarAny);
//|     if (broadcast != 0)
//|     {
    if broadcast != 0 {
//|         cond->notify_all();
        cond.notify_all();
//|     }
    }
//|     else
//|     {
    else {
//|         cond->notify_one();
        cond.notify_one();
//|     }
    }
//|     return 0;
    return 0;
//| }
}
//|
//| int cond_wait(void* vcond, void* vlock, struct timeval const* tv)
//| {
// SAFETY: vcond and vlock are live objects from cond_alloc and lock_alloc, as libevent passes them.
pub unsafe extern "C" fn cond_wait(vcond: *mut c_void, vlock: *mut c_void, tv: *const tr_libevent_sys::timeval) -> c_int {
//|     auto* cond = static_cast<std::condition_variable_any*>(vcond);
    let cond = &*(vcond as *const shim::CondvarAny);
//|     auto* lock = static_cast<std::recursive_mutex*>(vlock);
    let lock = &*(vlock as *const shim::RecursiveMutex);
//|     if (tv == nullptr)
//|     {
    if tv.is_null() {
//|         cond->wait(*lock);
        cond.wait_any(lock);
//|         return 0;
        return 0;
//|     }
    }
//|
//|     auto const duration = std::chrono::seconds(tv->tv_sec) + std::chrono::microseconds(tv->tv_usec);
    let duration = microseconds::from(seconds((*tv).tv_sec)) + microseconds((*tv).tv_usec);
//|     auto const success = cond->wait_for(*lock, duration);
    // [deviation: session_thread.003]
    let success = cond.wait_any_for(lock, duration);
//|     return success == std::cv_status::timeout ? 1 : 0;
    return if success { 0 } else { 1 };
//| }
}
//|
//| #if defined(_WIN32) && defined(__clang_analyzer__)
// [no-equivalent-block: out-of-scope platform]
//| // See https://github.com/llvm/llvm-project/issues/98823
//| #define WORKAROUND_CLANG_TIDY_GH98823
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| unsigned long thread_current_id()
//| {
pub extern "C" fn thread_current_id() -> u64 {
//| #ifndef WORKAROUND_CLANG_TIDY_GH98823
// [no-equivalent: preprocessor directive]
//|     thread_local auto const hashed = std::hash<std::thread::id>()(std::this_thread::get_id());
    // [gap: std::hash<std::thread::id>; DefaultHasher stands in]
    thread_local! {
        static hashed: u64 = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            std::thread::current().id().hash(&mut h);
            h.finish()
        };
    }
//|     return hashed;
    return hashed.with(|h| *h);
//| #else
// [no-equivalent-block: inactive configuration (WORKAROUND_CLANG_TIDY_GH98823)]
//|     return 0;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| void init_evthreads_once()
//| {
pub fn init_evthreads_once() {
//|     evthread_lock_callbacks constexpr LockCbs{
//|         EVTHREAD_LOCK_API_VERSION, EVTHREAD_LOCKTYPE_RECURSIVE, lock_alloc, lock_free, lock_lock, lock_unlock
//|     };
    let LockCbs = evthread_lock_callbacks {
        lock_api_version: EVTHREAD_LOCK_API_VERSION as c_int,
        supported_locktypes: EVTHREAD_LOCKTYPE_RECURSIVE as u32,
        alloc: Some(lock_alloc),
        free: Some(lock_free),
        lock: Some(lock_lock),
        unlock: Some(lock_unlock),
    };
//|     evthread_set_lock_callbacks(&LockCbs);
    // SAFETY: LockCbs is a live callback table; libevent copies it during this call.
    unsafe { evthread_set_lock_callbacks(&LockCbs) };
//|
//|     evthread_condition_callbacks constexpr CondCbs{ EVTHREAD_CONDITION_API_VERSION,
//|                                                     cond_alloc,
//|                                                     cond_free,
//|                                                     cond_signal,
//|                                                     cond_wait };
    let CondCbs = evthread_condition_callbacks {
        condition_api_version: EVTHREAD_CONDITION_API_VERSION as c_int,
        alloc_condition: Some(cond_alloc),
        free_condition: Some(cond_free),
        signal_condition: Some(cond_signal),
        wait_condition: Some(cond_wait),
    };
//|     evthread_set_condition_callbacks(&CondCbs);
    // SAFETY: CondCbs is a live callback table; libevent copies it during this call.
    unsafe { evthread_set_condition_callbacks(&CondCbs) };
//|
//|     evthread_set_id_callback(thread_current_id);
    // SAFETY: thread_current_id is a valid extern "C" callback with no preconditions.
    unsafe { evthread_set_id_callback(Some(thread_current_id)) };
//| }
}
//|
//| } // namespace tr_evthread_init_helpers
}
//|
//| auto make_event_base()
//| {
fn make_event_base() -> evhelpers::evbase_unique_ptr {
//|     tr_session_thread::tr_evthread_init();
    <dyn tr_session_thread>::tr_evthread_init();
//|
//|     return libtransmission::evhelpers::evbase_unique_ptr{ event_base_new() };
    // SAFETY: event_base_new takes no pointers and is called once per session thread; the new base is owned by nothing else, so the handle may take it over (EvOwned contract).
    unsafe { evhelpers::evbase_unique_ptr::new(event_base_new()) }
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| void tr_session_thread::tr_evthread_init()
//| {
impl dyn tr_session_thread {
    pub fn tr_evthread_init() {
//|     using namespace tr_evthread_init_helpers;
// [no-equivalent: using-directive]
//|
//|     static auto evthread_flag = std::once_flag{};
        static evthread_flag: std::sync::Once = std::sync::Once::new();
//|     std::call_once(evthread_flag, init_evthreads_once);
        evthread_flag.call_once(tr_evthread_init_helpers::init_evthreads_once);
//| }
    }
}
//|
//| class tr_session_thread_impl final : public tr_session_thread
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_session_thread_impl()
//|     {
impl tr_session_thread_impl {
    pub fn new() -> Box<Self> {
        // [deviation: session_thread.012]
        let mut this = Box::new(Self {
            work_queue_event_: evhelpers::event_unique_ptr::default(),
            evbase_: make_event_base(),
            thread_: None,
            shared_: std::sync::Arc::new(tr_session_thread_impl__Shared {
                work_queue_: std::cell::UnsafeCell::new(tr_session_thread_impl__work_queue_t::new()),
                work_queue_mutex_: shim::Mutex::new(),
                thread_id_: std::sync::OnceLock::new(),
                is_looping_mutex_: shim::Mutex::new(),
                is_looping_cv_: shim::Condvar::new(),
                is_looping_: AtomicBool::new(false),
                is_shutting_down_: AtomicBool::new(false),
            }),
        });
        let shared = std::sync::Arc::clone(&this.shared_);
//|         auto lock = std::unique_lock(is_looping_mutex_);
        let mut lock = shared.is_looping_mutex_.lock();
//|
        // SAFETY: evbase_ is the live event base; the callback argument is the Shared state, which the Arc kept in this object (dropped after the event) keeps alive for as long as the event can fire.
        this.work_queue_event_ = unsafe { evhelpers::event_unique_ptr::new(
            event_new(
                this.evbase_.get(),
                -1,
                0,
                Some(tr_session_thread_impl::on_work_available_static),
                std::sync::Arc::as_ptr(&shared) as *mut c_void,
            )) };
//|         thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());
        let evbase = this.event_base();
        // [deviation: session_thread.004]
        // SAFETY: evbase is the event base this thread will own and run; the shared state behind the Arc is used by the new thread only through its locks and atomics
        let args = unsafe { shim::AssertSend::new((std::sync::Arc::clone(&shared), evbase)) };
        this.thread_ = Some(std::thread::spawn(move || {
            let a = args;
            let (p, e) = a.into_inner();
            tr_session_thread_impl::session_thread_func(&p, e)
        }));
//|         thread_id_ = thread_.get_id();
        let _ = shared.thread_id_.set(this.thread_.as_ref().unwrap().thread().id());
//|
//|         // wait for the session thread's main loop to start
//|         is_looping_cv_.wait(lock, [this]() { return is_looping_.load(); });
        shared.is_looping_cv_.wait(&mut lock, || shared.is_looping_.load(Ordering::SeqCst));
//|     }
        drop(lock);
        this
    }
}
//|
//|     tr_session_thread_impl(tr_session_thread_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_session_thread_impl(tr_session_thread_impl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_session_thread_impl& operator=(tr_session_thread_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_session_thread_impl& operator=(tr_session_thread_impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_session_thread_impl() override
//|     {
impl Drop for tr_session_thread_impl {
    fn drop(&mut self) {
//|         TR_ASSERT(!am_in_session_thread());
        TR_ASSERT!(!self.am_in_session_thread());
//|         TR_ASSERT(is_looping_);
        TR_ASSERT!(self.shared_.is_looping_.load(Ordering::SeqCst));
//|
//|         // Stop the first event loop. This is the steady-state loop that runs
//|         // continuously, even when there are no events. See: session_thread_func()
//|         is_shutting_down_ = true;
        self.shared_.is_shutting_down_.store(true, Ordering::SeqCst);
//|         event_base_loopexit(event_base(), nullptr);
        // [deviation: session_thread.005]
        // SAFETY: the event base is live until this destructor ends.
        unsafe { event_base_loopexit(self.event_base(), std::ptr::null()) };
//|
//|         // Wait on the second event loop. This is the shutdown loop that exits
//|         // as soon as there are no events. This step is to give pending tasks
//|         // a chance to finish.
//|         auto lock = std::unique_lock(is_looping_mutex_);
        let evb = self.event_base();
        let shared = std::sync::Arc::clone(&self.shared_);
        let mut lock = shared.is_looping_mutex_.lock();
//|         is_looping_cv_.wait_for(lock, Deadline, [this]() { return !is_looping_; });
        shared.is_looping_cv_.wait_for(&mut lock, tr_session_thread_impl::Deadline, || !shared.is_looping_.load(Ordering::SeqCst));
//|         event_base_loopexit(event_base(), nullptr);
        // SAFETY: the event base is live until this destructor ends.
        unsafe { event_base_loopexit(evb, std::ptr::null()) };
//|         thread_.join();
        self.thread_.take().unwrap().join().unwrap();
//|     }
        // [deviation: session_thread.012]
        // work_queue_ is a field upstream, destroyed before the event and the event base; it lives in the shared state here, so drop what is left in it now (the session thread has been joined, so this is the only Arc).
        drop(lock);
        drop(shared);
        debug_assert!(std::sync::Arc::get_mut(&mut self.shared_).is_some());
        if let Some(shared) = std::sync::Arc::get_mut(&mut self.shared_) {
            drop(std::mem::take(shared.work_queue_.get_mut()));
        }
    }
}
//|
//|     [[nodiscard]] struct event_base* event_base() noexcept override
//|     {
impl tr_session_thread_impl {
    pub fn event_base(&mut self) -> *mut event_base {
//|         return evbase_.get();
        self.evbase_.get()
//|     }
    }
}
//|
//|     [[nodiscard]] bool am_in_session_thread() const noexcept override
//|     {
impl tr_session_thread_impl {
    pub fn am_in_session_thread(&self) -> bool {
//|         return thread_id_ == std::this_thread::get_id();
        self.shared_.am_in_session_thread()
//|     }
    }
}
//|
//|     void queue(std::function<void(void)>&& func) override
//|     {
impl tr_session_thread_impl {
    // [deviation: session_thread.011]
    pub fn queue(&mut self, func: Box<dyn FnOnce() + Send>) {
//|         work_queue_mutex_.lock();
        let mut work_queue_mutex_guard = self.shared_.work_queue_mutex_.lock();
//|         work_queue_.emplace_back(std::move(func));
        // SAFETY: work_queue_mutex_ is held by the guard above, so no other thread touches work_queue_.
        unsafe { (*self.shared_.work_queue_.get()).push_back(func) };
//|         work_queue_mutex_.unlock();
        work_queue_mutex_guard.unlock();
//|
//|         event_active(work_queue_event_.get(), 0, {});
        // SAFETY: work_queue_event_ is a live event owned by this object.
        unsafe { event_active(self.work_queue_event_.get(), 0, 0) };
//|     }
    }
}
//|
//|     void run(std::function<void(void)>&& func) override
//|     {
impl tr_session_thread_impl {
    // [deviation: session_thread.011]
    pub fn run(&mut self, func: Box<dyn FnOnce() + Send>) {
//|         if (am_in_session_thread())
//|         {
        if self.am_in_session_thread() {
//|             func();
            func();
//|         }
        } else {
//|         else
//|         {
//|             queue(std::move(func));
            self.queue(func);
//|         }
        }
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     using callback = std::function<void(void)>;
// [deviation: session_thread.011]
pub type tr_session_thread_impl__callback = Box<dyn FnOnce() + Send>;
//|     using work_queue_t = std::list<callback>;
pub type tr_session_thread_impl__work_queue_t = std::collections::LinkedList<tr_session_thread_impl__callback>;
//|
//|     void session_thread_func(struct event_base* evbase)
//|     {
impl tr_session_thread_impl {
    fn session_thread_func(this: &tr_session_thread_impl__Shared, evbase: *mut event_base) {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|         /* Don't exit when writing on a broken socket */
//|         (void)signal(SIGPIPE, SIG_IGN);
        // SAFETY: signal is called with the POSIX constants; the handler is SIG_IGN, which has no preconditions.
        let _ = unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };
//| #endif
// [no-equivalent: preprocessor directive]
//|         tr_evthread_init();
        <dyn tr_session_thread>::tr_evthread_init();
//|
//|         constexpr auto ToggleLooping = [](evutil_socket_t, short /*evtype*/, void* vself)
//|         {
        // [deviation: session_thread.012]
        // SAFETY: vself is the Shared state that session_thread_func passes to event_base_once; the caller's Arc keeps it alive for the whole thread function, which runs the loops that fire this event.
        unsafe extern "C" fn ToggleLooping(_: evutil_socket_t, _: c_short, vself: *mut c_void) {
            toggle_looping(&*(vself as *const tr_session_thread_impl__Shared));
        }
        fn toggle_looping(self__: &tr_session_thread_impl__Shared) {
//|             auto* const self = static_cast<tr_session_thread_impl*>(vself);
//|             self->is_looping_mutex_.lock();
            let mut guard = self__.is_looping_mutex_.lock();
//|             self->is_looping_ = !self->is_looping_;
            self__.is_looping_.store(!self__.is_looping_.load(Ordering::SeqCst), Ordering::SeqCst);
//|             self->is_looping_mutex_.unlock();
            guard.unlock();
//|
//|             self->is_looping_cv_.notify_one();
            self__.is_looping_cv_.notify_one();
//|         };
        }
//|
//|         event_base_once(evbase, -1, EV_TIMEOUT, ToggleLooping, this, nullptr);
        // SAFETY: evbase is the live event base of this thread; this outlives the callback as in upstream.
        unsafe { event_base_once(evbase, -1, EV_TIMEOUT as c_short, Some(ToggleLooping), this as *const tr_session_thread_impl__Shared as *mut c_void, std::ptr::null()) };
//|
//|         // Start the first event loop. This is the steady-state loop that runs
//|         // continuously until `this` is destroyed. See: ~tr_session_thread_impl()
//|         TR_ASSERT(!is_shutting_down_);
        let shutting_down = this.is_shutting_down_.load(Ordering::SeqCst);
        TR_ASSERT!(!shutting_down);
//|         event_base_loop(evbase, EVLOOP_NO_EXIT_ON_EMPTY);
        // SAFETY: evbase is the live event base of this thread.
        unsafe { event_base_loop(evbase, EVLOOP_NO_EXIT_ON_EMPTY as c_int) };
//|
//|         // Start the second event loop. This is the shutdown loop that exits as
//|         // soon as there are no events. It's used to give any remaining events
//|         // a chance to finish up before we exit.
//|         TR_ASSERT(is_shutting_down_);
        let shutting_down = this.is_shutting_down_.load(Ordering::SeqCst);
        TR_ASSERT!(shutting_down);
//|         event_base_loop(evbase, 0);
        // SAFETY: evbase is the live event base of this thread.
        unsafe { event_base_loop(evbase, 0) };
//|
//|         ToggleLooping({}, {}, this);
        toggle_looping(this);
//|     }
    }
}
//|
//|     static void on_work_available_static(evutil_socket_t /*fd*/, short /*flags*/, void* vself)
//|     {
impl tr_session_thread_impl {
    // SAFETY: vself is the Shared state that was passed to event_new in the constructor; the Arc held by the tr_session_thread_impl keeps it alive while the event exists.
    unsafe extern "C" fn on_work_available_static(_fd: evutil_socket_t, _flags: c_short, vself: *mut c_void) {
//|         static_cast<tr_session_thread_impl*>(vself)->on_work_available();
        tr_session_thread_impl::on_work_available(&*(vself as *const tr_session_thread_impl__Shared));
//|     }
    }
}
//|     void on_work_available()
//|     {
impl tr_session_thread_impl {
    fn on_work_available(this: &tr_session_thread_impl__Shared) {
//|         TR_ASSERT(am_in_session_thread());
        let in_session = this.am_in_session_thread();
        TR_ASSERT!(in_session);
//|
//|         // steal the work queue
//|         auto work_queue_lock = std::unique_lock(work_queue_mutex_);
        let mut work_queue_lock = this.work_queue_mutex_.lock();
//|         auto work_queue = work_queue_t{};
        let mut work_queue = tr_session_thread_impl__work_queue_t::new();
//|         std::swap(work_queue, work_queue_);
        // SAFETY: the guard above holds work_queue_mutex_, so no other thread touches work_queue_.
        unsafe { std::mem::swap(&mut work_queue, &mut *this.work_queue_.get()) };
//|         work_queue_lock.unlock();
        work_queue_lock.unlock();
//|
//|         // process the work queue
//|         for (auto const& func : work_queue)
//|         {
        for func in work_queue {
//|             func();
            func();
//|         }
        }
//|     }
    }
}
//|
//|     libtransmission::evhelpers::evbase_unique_ptr const evbase_{ make_event_base() };
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     libtransmission::evhelpers::event_unique_ptr const work_queue_event_{
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|         event_new(evbase_.get(), -1, 0, on_work_available_static, this)
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     };
//|
//|     work_queue_t work_queue_;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     std::mutex work_queue_mutex_;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|
//|     std::thread thread_;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     std::thread::id thread_id_;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|
//|     std::mutex is_looping_mutex_;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     std::condition_variable is_looping_cv_;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     std::atomic<bool> is_looping_ = false;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|
//|     std::atomic<bool> is_shutting_down_ = false;
// [no-equivalent: field; see struct tr_session_thread_impl below]
//|     static constexpr std::chrono::seconds Deadline = 5s;
impl tr_session_thread_impl {
    pub const Deadline: seconds = seconds(5);
}
//| };
// [gap: drop order]
// [deviation: session_thread.012]
/// The members of tr_session_thread_impl that the session thread and its libevent callbacks use, shared with it through an Arc instead of a raw pointer to the whole object.
pub(crate) struct tr_session_thread_impl__Shared {
    is_shutting_down_: AtomicBool,
    is_looping_: AtomicBool,
    is_looping_cv_: shim::Condvar,
    is_looping_mutex_: shim::Mutex,
    // [deviation: session_thread.008]
    thread_id_: std::sync::OnceLock<std::thread::ThreadId>,
    work_queue_mutex_: shim::Mutex,
    // guarded by work_queue_mutex_
    work_queue_: std::cell::UnsafeCell<tr_session_thread_impl__work_queue_t>,
}
impl tr_session_thread_impl__Shared {
    fn am_in_session_thread(&self) -> bool {
        self.thread_id_.get() == Some(&std::thread::current().id())
    }
}
#[repr(C)]
pub struct tr_session_thread_impl {
    // [deviation: session_thread.009]
    thread_: Option<std::thread::JoinHandle<()>>,
    work_queue_event_: evhelpers::event_unique_ptr,
    evbase_: evhelpers::evbase_unique_ptr,
    // declared last so that it is dropped after the event and the event base
    shared_: std::sync::Arc<tr_session_thread_impl__Shared>,
}
impl tr_session_thread for tr_session_thread_impl {
    fn event_base(&mut self) -> *mut event_base {
        tr_session_thread_impl::event_base(self)
    }
    fn am_in_session_thread(&self) -> bool {
        tr_session_thread_impl::am_in_session_thread(self)
    }
    // [deviation: session_thread.011]
    fn queue(&mut self, func: Box<dyn FnOnce() + Send>) {
        tr_session_thread_impl::queue(self, func)
    }
    // [deviation: session_thread.011]
    fn run(&mut self, func: Box<dyn FnOnce() + Send>) {
        tr_session_thread_impl::run(self, func)
    }
}
//|
//| std::unique_ptr<tr_session_thread> tr_session_thread::create()
//| {
impl dyn tr_session_thread {
    pub fn create() -> Option<Box<dyn tr_session_thread>> {
//|     return std::make_unique<tr_session_thread_impl>();
        Some(tr_session_thread_impl::new() as Box<dyn tr_session_thread>)
//| }
    }
}

// Phase 6 (U14): functional tests of the session thread object (no upstream counterpart).
#[cfg(test)]
mod p6_session_thread_tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn queued_work_runs_in_order_on_the_session_thread() {
        let mut st = <dyn tr_session_thread>::create().unwrap();
        assert!(!st.am_in_session_thread());
        let main_id = std::thread::current().id();
        let (tx, rx) = mpsc::channel();
        for i in 0..50 {
            let tx = tx.clone();
            st.queue(Box::new(move || tx.send((i, std::thread::current().id())).unwrap()));
        }
        for i in 0..50 {
            let (n, id) = rx.recv_timeout(Duration::from_secs(10)).unwrap();
            assert_eq!(n, i);
            assert_ne!(id, main_id);
        }
        drop(st);
    }

    #[test]
    fn run_from_another_thread_queues_and_run_from_session_thread_is_inline() {
        let mut st = <dyn tr_session_thread>::create().unwrap();
        let (tx, rx) = mpsc::channel();
        let tx2 = tx.clone();
        st.run(Box::new(move || tx2.send("queued").unwrap()));
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), "queued");
        // run() on the session thread runs the closure in place: the inner closure is observed before the outer one finishes.
        // The object is shared through a Mutex that the main thread holds only while queueing; the closure drops its Arc before it reports "done", so the main thread's Arc is the last and the object is dropped on the main thread.
        let st = std::sync::Arc::new(std::sync::Mutex::new(st));
        // SAFETY: the object is only reached through the Mutex; the closure drops its Arc before it reports, as the note above says
        let st2 = unsafe { shim::AssertSend::new(std::sync::Arc::clone(&st)) };
        let tx3 = tx.clone();
        st.lock().unwrap().queue(Box::new(move || {
            let st2 = st2.into_inner();
            let mut g = st2.lock().unwrap();
            assert!(g.am_in_session_thread());
            let tx4 = tx3.clone();
            g.run(Box::new(move || tx4.send("inline").unwrap()));
            drop(g);
            drop(st2);
            tx3.send("done").unwrap();
        }));
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), "inline");
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap(), "done");
        drop(st);
    }

    #[test]
    fn dropping_with_work_pending_runs_or_discards_it_without_hanging() {
        let (tx, rx) = mpsc::channel::<u32>();
        {
            let mut st = <dyn tr_session_thread>::create().unwrap();
            for i in 0..20 {
                let tx = tx.clone();
                st.queue(Box::new(move || tx.send(i).unwrap()));
            }
        }
        drop(tx);
        // every closure either ran (sent) or was dropped (its sender clone released): the channel closes
        let got: Vec<u32> = rx.iter().collect();
        assert!(got.windows(2).all(|w| w[0] < w[1]));
    }
}
