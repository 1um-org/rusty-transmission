use crate::*;
use std::ffi::{c_int, c_short, c_void};
use crate::ev_loop::evcompat::*;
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
use crate::ev_loop::{ActiveEvent, EvLoop};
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
// [no-equivalent: libevent threading; the Rust loop needs no lock callbacks (RW-31f S2, design r4 sec. 1.1); the lock,
// condition and id callbacks below and their table have no Rust items]
// [deviation: session_thread.003] RW-31f S2: cond_wait went with the evthread callbacks; the row is withdrawn in S5
//| void* lock_alloc(unsigned /*locktype*/)
//| {
//|     return new std::recursive_mutex{};
//| }
//|
//| void lock_free(void* vlock, unsigned /*locktype*/)
//| {
//|     delete static_cast<std::recursive_mutex*>(vlock);
//| }
//|
//| int lock_lock(unsigned mode, void* vlock)
//| {
//|     auto* lock = static_cast<std::recursive_mutex*>(vlock);
//|     if ((mode & EVTHREAD_TRY) != 0U)
//|     {
//|         auto const success = lock->try_lock();
//|         return success ? 0 : -1;
//|     }
//|     lock->lock();
//|     return 0;
//| }
//|
//| int lock_unlock(unsigned /*mode*/, void* vlock)
//| {
//|     static_cast<std::recursive_mutex*>(vlock)->unlock();
//|     return 0;
//| }
//|
//| void* cond_alloc(unsigned /*condflags*/)
//| {
//|     return new std::condition_variable_any();
//| }
//|
//| void cond_free(void* vcond)
//| {
//|     delete static_cast<std::condition_variable_any*>(vcond);
//| }
//|
//| int cond_signal(void* vcond, int broadcast)
//| {
//|     auto* cond = static_cast<std::condition_variable_any*>(vcond);
//|     if (broadcast != 0)
//|     {
//|         cond->notify_all();
//|     }
//|     else
//|     {
//|         cond->notify_one();
//|     }
//|     return 0;
//| }
//|
//| int cond_wait(void* vcond, void* vlock, struct timeval const* tv)
//| {
//|     auto* cond = static_cast<std::condition_variable_any*>(vcond);
//|     auto* lock = static_cast<std::recursive_mutex*>(vlock);
//|     if (tv == nullptr)
//|     {
//|         cond->wait(*lock);
//|         return 0;
//|     }
//|
//|     auto const duration = std::chrono::seconds(tv->tv_sec) + std::chrono::microseconds(tv->tv_usec);
//|     auto const success = cond->wait_for(*lock, duration);
//|     return success == std::cv_status::timeout ? 1 : 0;
//| }
//|
//| #if defined(_WIN32) && defined(__clang_analyzer__)
//| // See https://github.com/llvm/llvm-project/issues/98823
//| #define WORKAROUND_CLANG_TIDY_GH98823
//| #endif
//|
//| unsigned long thread_current_id()
//| {
//| #ifndef WORKAROUND_CLANG_TIDY_GH98823
//|     thread_local auto const hashed = std::hash<std::thread::id>()(std::this_thread::get_id());
//|     return hashed;
//| #else
//|     return 0;
//| #endif
//| }
//|
//| void init_evthreads_once()
//| {
//|     evthread_lock_callbacks constexpr LockCbs{
//|         EVTHREAD_LOCK_API_VERSION, EVTHREAD_LOCKTYPE_RECURSIVE, lock_alloc, lock_free, lock_lock, lock_unlock
//|     };
//|     evthread_set_lock_callbacks(&LockCbs);
//|
//|     evthread_condition_callbacks constexpr CondCbs{ EVTHREAD_CONDITION_API_VERSION,
//|                                                     cond_alloc,
//|                                                     cond_free,
//|                                                     cond_signal,
//|                                                     cond_wait };
//|     evthread_set_condition_callbacks(&CondCbs);
//|
//|     evthread_set_id_callback(thread_current_id);
//| }
//|
//| } // namespace tr_evthread_init_helpers
//|
//| auto make_event_base()
//| {
fn make_event_base() -> EvLoop {
//|     tr_session_thread::tr_evthread_init();
    <dyn tr_session_thread>::tr_evthread_init();
//|
//|     return libtransmission::evhelpers::evbase_unique_ptr{ event_base_new() };
    // RW-31f S2 (design r4 sec. 2.6; addendum K9 rule): the owner of a native base of the Rust loop. It fails only when
    // the epoll instance or the waker's eventfd cannot be created (descriptor or memory exhaustion). libevent's
    // event_base_new returns NULL then and upstream (and the port before S2) passed the null base on: event_base_once
    // returns -1 (event.c:2059-2060), so ToggleLooping never runs, and event_base_loop(NULL) dereferences the null base
    // (event.c:1925) on the session thread, a crash (undefined behaviour) while the constructor waits for is_looping_;
    // here the session constructor panics with this message instead, before any thread is spawned.
    EvLoop::new().expect("tr_session_thread: the event loop could not be created (epoll or eventfd)")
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
//|     std::call_once(evthread_flag, init_evthreads_once);
        // [no-equivalent: libevent threading; RW-31f S2 keeps tr_evthread_init as a no-op entry for its callers (the Rust
        // loop needs no lock callbacks)]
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
            work_queue_event_: None,
            evbase_: make_event_base(),
            thread_: None,
            shared_: std::sync::Arc::new(tr_session_thread_impl__Shared {
                work_queue_: std::sync::Mutex::new(tr_session_thread_impl__work_queue_t::new()),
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
        // RW-31f S2 (design r4 sec. 2.6): the work event (upstream's field initialiser `event_new(evbase_.get(), -1, 0,
        // on_work_available_static, this)`) is an ActiveEvent of the loop; its closure holds a Weak of the shared state,
        // so `Arc::get_mut` in the destructor holds once the event is freed
        let weak = std::sync::Arc::downgrade(&shared);
        this.work_queue_event_ = ActiveEvent::new(
            &this.evbase_,
            Box::new(move || {
                if let Some(shared) = weak.upgrade() {
                    tr_session_thread_impl::on_work_available(&shared);
                }
            }),
        );
//|         thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());
        let evbase = this.event_base();
        // [deviation: session_thread.004]
        // the event base is only used by the new thread; the shared state behind the Arc is used by it only through its locks and atomics
        let args = (std::sync::Arc::clone(&shared), shim::SendPtr::new(evbase));
        this.thread_ = Some(std::thread::spawn(move || {
            let (p, e) = args;
            tr_session_thread_impl::session_thread_func(&p, e.get())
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
        // [deviation: session_thread.005] RW-31f S2: loopexit is a safe method of the loop owner (an immediate Exit
        // activation, design r4 sec. 2.2); the row is reworded in S5
        self.evbase_.loopexit();
//|
//|         // Wait on the second event loop. This is the shutdown loop that exits
//|         // as soon as there are no events. This step is to give pending tasks
//|         // a chance to finish.
//|         auto lock = std::unique_lock(is_looping_mutex_);
        let shared = std::sync::Arc::clone(&self.shared_);
        let mut lock = shared.is_looping_mutex_.lock();
//|         is_looping_cv_.wait_for(lock, Deadline, [this]() { return !is_looping_; });
        shared.is_looping_cv_.wait_for(&mut lock, tr_session_thread_impl::Deadline, || !shared.is_looping_.load(Ordering::SeqCst));
        // [deviation: session_thread.013]
        // Upstream keeps the lock to the end of the destructor, so the session thread's final toggle_looping blocks on it while thread_.join() waits (BUG-84); release it before the second loopexit and the join.
        drop(lock);
//|         event_base_loopexit(event_base(), nullptr);
        self.evbase_.loopexit();
//|         thread_.join();
        self.thread_.take().unwrap().join().unwrap();
//|     }
        // RW-31f S2 (design r4 sec. 2.7, PD-7 drop point 3): after the join, free the work event (its closure holds a Weak
        // of the shared state; the registry removal of S4c goes before it), then drain. Leftovers are dropped here, never
        // run, as libevent never runs an event of a loop that has ended.
        self.work_queue_event_ = None;
        // [deviation: session_thread.012]
        // work_queue_ is a field upstream, destroyed before the event and the event base; it lives in the shared state here, so drop what is left in it now (the session thread has been joined and the work event freed, so this is the only Arc and no Weak is left).
        drop(shared);
        debug_assert!(std::sync::Arc::get_mut(&mut self.shared_).is_some());
        if let Some(shared) = std::sync::Arc::get_mut(&mut self.shared_) {
            drop(std::mem::take(shared.work_queue_.get_mut().unwrap_or_else(|e| e.into_inner())));
        }
    }
}
//|
//|     [[nodiscard]] struct event_base* event_base() noexcept override
//|     {
impl tr_session_thread_impl {
    pub fn event_base(&mut self) -> *mut event_base {
//|         return evbase_.get();
        self.evbase_.base()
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
//|         work_queue_.emplace_back(std::move(func));
//|         work_queue_mutex_.unlock();
        // [deviation: session_thread.012] the queue owns its mutex (`Mutex<VecDeque>`), so the guard is a statement-scoped temporary
        self.shared_.work_queue_.lock().unwrap_or_else(|e| e.into_inner()).push_back(func);
//|
//|         event_active(work_queue_event_.get(), 0, {});
        // RW-31f S2: the work event's activate (coalesced while active, event.c:2939-2942; a call from another thread wakes
        // the loop); None only when the loop could not take the event, as an event_new that returned NULL
        if let Some(ev) = &self.work_queue_event_ {
            ev.activate();
        }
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
pub type tr_session_thread_impl__work_queue_t = std::collections::VecDeque<tr_session_thread_impl__callback>;
//|
//|     void session_thread_func(struct event_base* evbase)
//|     {
impl tr_session_thread_impl {
    fn session_thread_func(this: &std::sync::Arc<tr_session_thread_impl__Shared>, evbase: *mut event_base) {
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
        // RW-31f S2: the C callback ToggleLooping(fd, evtype, vself) is the Rust fn toggle_looping(&Shared); the once
        // event below runs it through a closure that holds an Arc of the shared state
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
        // RW-31f S2 (design r4 sec. 2.6): the NULL-tv once is an immediate activation (event.c:2076-2081, 2096); the
        // closure's Arc clone is dropped when it runs, in the first pass of the loop below
        let me = std::sync::Arc::clone(this);
        // X1 (cross-thread-drop-S2): the base is live and owned by the constructor that waits for this toggle (no timeout), so a miss (-1) cannot happen; if it did, the closure would be dropped unrun and that wait would never end
        let once_rc = crate::ev_loop::once_now(evbase, Box::new(move || toggle_looping(&me)));
        debug_assert_eq!(once_rc, 0, "tr_session_thread: once_now(ToggleLooping) missed: the event base is gone");
//|
//|         // Start the first event loop. This is the steady-state loop that runs
//|         // continuously until `this` is destroyed. See: ~tr_session_thread_impl()
//|         TR_ASSERT(!is_shutting_down_);
        let shutting_down = this.is_shutting_down_.load(Ordering::SeqCst);
        TR_ASSERT!(!shutting_down);
//|         event_base_loop(evbase, EVLOOP_NO_EXIT_ON_EMPTY);
        // SAFETY: loop-thread contract of event_base_loop (ev_loop.rs, design r4 sec. 2.1, H1 (b)): this is the session thread, spawned by this object for this base only; no other thread runs the base (`session_thread_func` is private and called once, from the constructor's spawn). Every callback on the session base may run here: the session timers capture raw pointers (`this: *mut tr_session` and the owners' `this` pointers), which they use under tr_session's own session-thread contract; the work event holds a `Weak` of the shared state; watch closures are `Send` (`FdWatch`/`IoWatch` bound). Timer closures registered by safe code with thread-bound captures (`rc::Weak` in ip_cache.rs and rpc_server.rs, `shim::WeakPtr` in peer_io.rs and peer_msgs.rs; listed in docs/audit/batches/C100/S2-record.md) are BUG-95 (D-10604; RES-1 of design r4 sec. 2.1): this block cannot vouch for them, and RW-31f does not widen them (they ran on this same thread under libevent).
        unsafe { event_base_loop(evbase, EVLOOP_NO_EXIT_ON_EMPTY as c_int) };
//|
//|         // Start the second event loop. This is the shutdown loop that exits as
//|         // soon as there are no events. It's used to give any remaining events
//|         // a chance to finish up before we exit.
//|         TR_ASSERT(is_shutting_down_);
        let shutting_down = this.is_shutting_down_.load(Ordering::SeqCst);
        TR_ASSERT!(shutting_down);
//|         event_base_loop(evbase, 0);
        // SAFETY: loop-thread contract of event_base_loop (ev_loop.rs, design r4 sec. 2.1, H1 (b)): this is the session thread, spawned by this object for this base only; no other thread runs the base (`session_thread_func` is private and called once, from the constructor's spawn). The callbacks that may run here are the same as for the first loop above (same base, same thread).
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
// [no-equivalent: RW-31f S2: the static C trampoline has no Rust item; the work event's closure (constructor) calls
// on_work_available through a Weak of the shared state]
//|         static_cast<tr_session_thread_impl*>(vself)->on_work_available();
//|     }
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
//|         auto work_queue = work_queue_t{};
//|         std::swap(work_queue, work_queue_);
//|         work_queue_lock.unlock();
        // [deviation: session_thread.012] the queue owns its mutex; `mem::take` swaps it out under the lock, which is released at the end of the statement
        let work_queue = std::mem::take(&mut *this.work_queue_.lock().unwrap_or_else(|e| e.into_inner()));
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
    work_queue_: std::sync::Mutex<tr_session_thread_impl__work_queue_t>,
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
    // RW-31f S2: the work event (None only when the loop refused it) and the owner of the native base
    work_queue_event_: Option<ActiveEvent>,
    evbase_: EvLoop,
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
