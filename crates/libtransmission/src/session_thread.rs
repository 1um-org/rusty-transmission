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
    /// RW-31f S4c (design r4 sec. 2.7; Rust-only, no upstream counterpart): enters this loop in the session loop registry
    /// under the session's address `addr`, with the session's mutex. The session calls it once, right after its Box
    /// exists; the entry is removed when this object is dropped (after the join of the session thread).
    #[doc(hidden)]
    fn register_session_loop(&self, addr: usize, session_mutex: std::sync::Arc<crate::shim::RecursiveMutex>);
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
// RW-31f S2: cond_wait went with the evthread callbacks; the row is withdrawn in S5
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
// [deviation: session_thread.015]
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
            #[cfg(test)]
            after_join_hook_: None,
        });
        let shared = std::sync::Arc::clone(&this.shared_);
//|         auto lock = std::unique_lock(is_looping_mutex_);
        let mut lock = shared.is_looping_mutex_.lock();
//|
        // RW-31f S2 (design r4 sec. 2.6): the work event (upstream's field initialiser `event_new(evbase_.get(), -1, 0,
        // on_work_available_static, this)`) is an ActiveEvent of the loop; its closure holds a Weak of the shared state,
        // so `Arc::get_mut` in the destructor holds once the event is freed. RW-31f S4c: in an Arc, so that the session
        // loop registry can activate it; the registry's clone is dropped before the field (destructor)
        let weak = std::sync::Arc::downgrade(&shared);
        // [deviation: session_thread.014]
        this.work_queue_event_ = ActiveEvent::new(
            &this.evbase_,
            Box::new(move || {
                if let Some(shared) = weak.upgrade() {
                    tr_session_thread_impl::on_work_available(&shared);
                }
            }),
        )
        .map(std::sync::Arc::new);
//|         thread_ = std::thread(&tr_session_thread_impl::session_thread_func, this, event_base());
        let evbase = this.event_base();
        // [deviation: session_thread.004]
        // the event base is only used by the new thread; the shared state behind the Arc is used by it only through its locks and atomics
        let args = (std::sync::Arc::clone(&shared), shim::SendPtr::new(evbase));
        // [deviation: session_thread.018] BUG-109 (OWNER, option U): this is the port's form of upstream's terminate
        // (session-thread.cc:218): an exception that leaves the session thread's function, or a libevent callback, ends
        // the process. The thread is marked first; the panic hook (installed once) aborts on a marked thread before any
        // unwind, so no destructor runs and no other thread goes on with a dying session. The catch below is the
        // backstop for a hook replaced later: it aborts with the same line.
        this.thread_ = Some(std::thread::spawn(move || {
            install_session_thread_panic_hook();
            SESSION_THREAD_MARK.with(|m| m.set(true));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
                let (p, e) = args;
                tr_session_thread_impl::session_thread_func(&p, e.get())
            }));
            if let Err(payload) = r {
                // BUG-109 test builds only: the default is today's re-raise (the thread ends with Err, the destructor's
                // join re-raises); a child-process test turns the flag on first and then reaches the line below
                #[cfg(test)]
                if !session_thread_panic_aborts() {
                    std::panic::resume_unwind(payload);
                }
                // the payload is never dropped (its Drop could panic again, outside this catch)
                std::mem::forget(payload);
                session_thread_panicked();
            }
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
        // RW-31f S4c review fix (104-RV9): the join result is kept, not unwrapped here, so that a panicked session thread
        // still has its registry entry removed (below) before its panic is propagated
        let joined = self.thread_.take().unwrap().join();
//|     }
        #[cfg(test)]
        if let Some(hook) = self.after_join_hook_.take() {
            hook();
        }
        // RW-31f S4c (design r4 sec. 2.7, PD-7 drop point 3): after the join, remove this loop's registry entry (no post
        // can be in flight once it is gone: a post pushes and activates while holding the registry lock; a later post by
        // the session's address misses and drops its closure on the posting thread). The removed entry is dropped after
        // the registry lock is released; its clones of the work event and of the shared state go with it.
        drop(SessionLoops::remove(&self.shared_));
        // the session thread panicked (104-RV9): the entry is gone, so a later session at the same address registers
        // anew and its posts are not lost; propagate the panic as the former `join().unwrap()` did. The work event, the
        // queue leftovers and the shared state are then freed with the fields (the drain below needs a clean loop end)
        if let Err(payload) = joined {
            std::panic::resume_unwind(payload);
        }
        // RW-31f S2 (design r4 sec. 2.7, PD-7 drop point 3): after the join and the registry removal, free the work event
        // (its closure holds a Weak of the shared state), then drain. Leftovers are dropped here, never run, as libevent
        // never runs an event of a loop that has ended.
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
        // Miri seam (104-M1): Miri cannot call the foreign function `signal`; under Miri the session thread keeps the
        // default SIGPIPE disposition (no Miri test writes to a broken socket). Native builds are unchanged.
        #[cfg(not(miri))]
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

// [gap: Rust-only] BUG-109 test builds only: off by default (today's re-raise, no hook). Set only by a child-process
// test, as its first statement, before it creates a session thread (process-global: set in the test process it would
// make any other test's session-thread panic abort the whole binary). Absent from a non-test build.
#[cfg(test)]
pub(crate) static SESSION_THREAD_PANIC_ABORTS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// [gap: Rust-only] BUG-109: whether a session-thread panic ends the process. Always true in a non-test build (no
// switch in production); the test flag above in a test build.
// (two definitions: a `#[cfg]` on a tail expression does not compile)
#[cfg(not(test))]
#[inline(always)]
pub(crate) fn session_thread_panic_aborts() -> bool {
    true
}
#[cfg(test)]
pub(crate) fn session_thread_panic_aborts() -> bool {
    SESSION_THREAD_PANIC_ABORTS.load(std::sync::atomic::Ordering::SeqCst)
}

// [gap: Rust-only] BUG-109: set at the top of the session thread's spawn closure; read by the panic hook and by
// resume_unwind_or_abort only. Thread-locals start false, so every other thread is unmarked.
thread_local! {
    static SESSION_THREAD_MARK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// [gap: Rust-only] BUG-109: chains a hook after the one in place (which prints the panic message first); on a thread
// with the session-thread mark it aborts before the unwind. Other threads: the previous hook only, then the unwind goes
// on as before. Installed once per process; in a test build only once the flag is on (the Once is not consumed before).
// A hook that replaces ours later without chaining (set_hook) leaves the backstop at the spawn closure to do the abort.
// Edge cases (recorded): take_hook puts the default hook in place until set_hook, so a panic on another thread in that
// window prints through the default hook; if the previous hook itself panics, std aborts ("panicked while processing
// panic") with no BUG-109 line.
fn install_session_thread_panic_hook() {
    static HOOK: std::sync::Once = std::sync::Once::new();
    if !session_thread_panic_aborts() {
        return;
    }
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            previous(info);
            // try_with: false while the thread's locals are being destroyed (a panic there aborts in std anyway)
            if SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {
                session_thread_panicked();
            }
        }));
    });
}

// [gap: Rust-only] BUG-109: the one line naming the session thread, then abort (std::terminate's default handler is
// std::abort). The only abort of BUG-109: the hook, the backstop and resume_unwind_or_abort all call it. The write
// error is ignored on purpose (eprintln! would panic on a closed stderr); the process aborts next (as D-1612).
// (std::thread::current() can itself panic during the thread's TLS teardown: the result is a nested abort, accepted.)
fn session_thread_panicked() -> ! {
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr(),
        "transmission: a panic on the session thread ({:?}); aborting the process (upstream: std::terminate)",
        std::thread::current().id()
    );
    std::process::abort()
}

// [gap: Rust-only] BUG-109 (r3): `resume_unwind` does not run the panic hook. A payload re-raised on the marked session
// thread in abort mode takes the hook's path instead (no unwind, the one abort function); any other thread, or a test
// build with the flag off: `resume_unwind` as before
pub(crate) fn resume_unwind_or_abort(payload: Box<dyn std::any::Any + Send>) -> ! {
    if session_thread_panic_aborts() && SESSION_THREAD_MARK.try_with(std::cell::Cell::get).unwrap_or(false) {
        // the payload is never dropped (its Drop could panic again), as at the backstop
        std::mem::forget(payload);
        session_thread_panicked();
    }
    std::panic::resume_unwind(payload)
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
    // RW-31f S2: the work event (None only when the loop refused it) and the owner of the native base. S4c: in an Arc
    // shared with the session loop registry entry (sec. 2.7), which is removed before this field is cleared
    work_queue_event_: Option<std::sync::Arc<ActiveEvent>>,
    evbase_: EvLoop,
    // declared last so that it is dropped after the event and the event base
    shared_: std::sync::Arc<tr_session_thread_impl__Shared>,
    // RW-31f S4c, T10: runs in the destructor between the join and the registry removal (tests only)
    #[cfg(test)]
    after_join_hook_: Option<Box<dyn FnOnce() + Send>>,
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
    fn register_session_loop(&self, addr: usize, session_mutex: std::sync::Arc<crate::shim::RecursiveMutex>) {
        SessionLoops::register(
            addr,
            SessionPoster {
                shared: std::sync::Arc::clone(&self.shared_),
                work: self.work_queue_event_.clone(),
                base: self.evbase_.base() as usize,
                session_mutex,
                closed: false,
            },
        );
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

// ---- RW-31f S4c: the session loop registry (design r4 sec. 2.7; R1, RW-19 item 3 run/queue/lock part) ----
// Rust-only (no upstream counterpart). Upstream reaches the session thread object through `session->session_thread_`
// from any thread. Here a caller off the session thread (the curl thread, since BUG-94 S10) would form a reference into
// the session (`&mut (*session).session_thread_`) while the session thread holds `&mut tr_session` (R1). The registry
// maps the session's address to what such a caller needs, so it touches no session memory: post and run to the loop,
// the session mutex, the event base key.
// Lock order: the registry lock -> a `work_queue_` mutex -> the loop's bridge `state` lock. Nothing takes the registry
// lock while holding either of the others. The session mutex may be held while taking the registry lock (a holder of
// the session lock may queue), never the reverse: the registry lock is never held while blocking or while locking the
// session mutex, and no closure runs and no removed entry is dropped under it.

/// One session loop entry of the registry.
pub(crate) struct SessionPoster {
    shared: std::sync::Arc<tr_session_thread_impl__Shared>,
    // None only when the loop refused the work event (as `queue` then: pushed, not activated)
    work: Option<std::sync::Arc<ActiveEvent>>,
    // the key of the session's event base (never dereferenced)
    base: usize,
    session_mutex: std::sync::Arc<crate::shim::RecursiveMutex>,
    // [deviation: session_thread.017] BUG-102: true once `post_final` queued the session's last closure (the close
    // guard); written only under the registry lock. A closed entry refuses post, post_final and run from another thread
    closed: bool,
}
impl SessionPoster {
    // the producer step of `queue`: a VecDeque push and the work event's activate (non-blocking)
    fn push(&self, func: tr_session_thread_impl__callback) {
        self.shared.work_queue_.lock().unwrap_or_else(|e| e.into_inner()).push_back(func);
        if let Some(ev) = &self.work {
            ev.activate();
        }
    }
}

// [deviation: session_thread.016]
static SESSION_LOOPS: std::sync::Mutex<Vec<(usize, SessionPoster)>> = std::sync::Mutex::new(Vec::new());

fn session_loops() -> std::sync::MutexGuard<'static, Vec<(usize, SessionPoster)>> {
    SESSION_LOOPS.lock().unwrap_or_else(|e| e.into_inner())
}

/// The session loop registry, keyed by session address. The key is sound because every thread that can call with a
/// session pointer off the session thread is joined before the session is freed (the curl thread by `Drop for tr_web`,
/// the session thread by `tr_session_thread_impl`'s destructor, which removes the entry after its join), so the entry is
/// gone before the address can be reused (design r4 sec. 2.7).
pub(crate) struct SessionLoops;
impl SessionLoops {
    fn register(addr: usize, poster: SessionPoster) {
        let mut loops = session_loops();
        debug_assert!(loops.iter().all(|(a, _)| *a != addr), "session loop registry: session {addr:#x} registered twice");
        loops.push((addr, poster));
    }
    // takes out every entry of the loop whose shared state is `shared`; the caller drops them after the lock is released
    fn remove(shared: &std::sync::Arc<tr_session_thread_impl__Shared>) -> Vec<(usize, SessionPoster)> {
        let mut loops = session_loops();
        let all = std::mem::take(&mut *loops);
        let (gone, kept) = all.into_iter().partition(|(_, p)| std::sync::Arc::ptr_eq(&p.shared, shared));
        *loops = kept;
        gone
    }
    fn missed(addr: usize, func: tr_session_thread_impl__callback) {
        tr_logAddDebug!(bformat!("session loop registry: no session loop or a closed one for {:#x}; the closure is dropped, not run", addr));
        drop(func);
    }
    /// `session->queue_session_thread(func)` by the session's address: push and activate while holding the registry lock,
    /// so no post is in flight once the entry is removed. A miss (no entry: the session thread object is gone, or the
    /// session is not registered yet) or a closed entry (session_thread.017) drops `func` on the calling thread after
    /// the lock is released, unrun. Returns whether it was queued.
    pub(crate) fn post(addr: usize, func: tr_session_thread_impl__callback) -> bool {
        let missed = {
            let loops = session_loops();
            match loops.iter().find(|(a, _)| *a == addr) {
                // [deviation: session_thread.017]
                Some((_, p)) if !p.closed => {
                    p.push(func);
                    None
                }
                _ => Some(func),
            }
        };
        match missed {
            None => true,
            Some(func) => {
                SessionLoops::missed(addr, func);
                false
            }
        }
    }
    /// BUG-102: `post` of the session's last closure (the close guard), and the entry closed in the same registry lock
    /// span, so nothing posted later lands behind it: every closure already queued still runs before it, in order; a
    /// later post, post_final, or run from another thread is refused like a miss. Returns whether it was queued (a miss
    /// or an already closed entry drops `func` on the calling thread after the lock is released, unrun).
    // [deviation: session_thread.017]
    pub(crate) fn post_final(addr: usize, func: tr_session_thread_impl__callback) -> bool {
        let missed = {
            let mut loops = session_loops();
            match loops.iter_mut().find(|(a, _)| *a == addr) {
                Some((_, p)) if !p.closed => {
                    p.push(func);
                    p.closed = true;
                    None
                }
                _ => Some(func),
            }
        };
        match missed {
            None => true,
            Some(func) => {
                SessionLoops::missed(addr, func);
                false
            }
        }
    }
    /// `session->run_in_session_thread(func)` by the session's address: under the registry lock it only decides; on the
    /// session thread `func` runs inline after the lock is released (the entry cannot go away meanwhile: it is removed
    /// after the join of this very thread), closed or not; off it, as `post`. Returns false on a miss or a closed entry
    /// (off the session thread).
    pub(crate) fn run(addr: usize, func: tr_session_thread_impl__callback) -> bool {
        let inline = {
            let loops = session_loops();
            match loops.iter().find(|(a, _)| *a == addr) {
                Some((_, p)) if p.shared.am_in_session_thread() => Ok(func),
                // [deviation: session_thread.017]
                Some((_, p)) if !p.closed => {
                    p.push(func);
                    return true;
                }
                _ => Err(func),
            }
        };
        match inline {
            Ok(func) => {
                func();
                true
            }
            Err(func) => {
                SessionLoops::missed(addr, func);
                false
            }
        }
    }
    /// The session's mutex (a clone of its Arc), or None on a miss.
    pub(crate) fn session_mutex(addr: usize) -> Option<std::sync::Arc<crate::shim::RecursiveMutex>> {
        session_loops().iter().find(|(a, _)| *a == addr).map(|(_, p)| std::sync::Arc::clone(&p.session_mutex))
    }
    /// The session's event base key, or null on a miss (the null-base path of the callers: no watch, no timer).
    pub(crate) fn event_base(addr: usize) -> *mut event_base {
        match session_loops().iter().find(|(a, _)| *a == addr) {
            Some((_, p)) => std::ptr::without_provenance_mut(p.base),
            None => std::ptr::null_mut(),
        }
    }
    /// Whether the calling thread is the session's loop thread, or None on a miss.
    pub(crate) fn am_in_session_thread(addr: usize) -> Option<bool> {
        session_loops().iter().find(|(a, _)| *a == addr).map(|(_, p)| p.shared.am_in_session_thread())
    }
}

// BUG-106 test hooks (test only, tests/bug106_regress.rs): the two ways a closure posted by a waiting caller ends unrun.
// `set_closed_for_test` sets or clears the entry's BUG-102 closed flag (a refused post); `queued_for_test` and
// `drop_queued_for_test` read the length of, and drop unrun on the calling thread, the closures still queued for the loop
// (the queue torn down with them, as the drain after the join does).
#[cfg(test)]
impl SessionLoops {
    pub(crate) fn set_closed_for_test(addr: usize, closed: bool) -> bool {
        let mut loops = session_loops();
        match loops.iter_mut().find(|(a, _)| *a == addr) {
            Some((_, p)) => {
                p.closed = closed;
                true
            }
            None => false,
        }
    }
    pub(crate) fn queued_for_test(addr: usize) -> usize {
        match session_loops().iter().find(|(a, _)| *a == addr) {
            Some((_, p)) => p.shared.work_queue_.lock().unwrap_or_else(|e| e.into_inner()).len(),
            None => 0,
        }
    }
    pub(crate) fn drop_queued_for_test(addr: usize) -> usize {
        let taken = match session_loops().iter().find(|(a, _)| *a == addr) {
            Some((_, p)) => std::mem::take(&mut *p.shared.work_queue_.lock().unwrap_or_else(|e| e.into_inner())),
            None => std::collections::VecDeque::new(),
        };
        let n = taken.len();
        drop(taken);
        n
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

// RW-31f S4c (design r4 sec. 2.7, 3.2 T10, 3.5): the session loop registry. Not translated from upstream (Rust-only).
#[cfg(test)]
mod rw31f_s4c_registry_tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    use std::sync::{mpsc, Arc};
    use std::thread::ThreadId;
    use std::time::Duration;

    // records whether its closure ran and on which thread it was dropped
    struct Probe {
        ran: bool,
        tx: mpsc::Sender<(bool, ThreadId)>,
    }
    impl Drop for Probe {
        fn drop(&mut self) {
            let _ = self.tx.send((self.ran, std::thread::current().id()));
        }
    }
    fn probe_closure(tx: &mpsc::Sender<(bool, ThreadId)>) -> tr_session_thread_impl__callback {
        let mut p = Probe { ran: false, tx: tx.clone() };
        Box::new(move || {
            p.ran = true;
            drop(p);
        })
    }
    const WAIT: Duration = Duration::from_secs(10);

    // Session-less (a fake session address; no tr_session): hits and misses of every registry lookup. The design asks
    // for Miri on this test (sec. 4 S4c risk line).
    #[test]
    fn rw31f_s4c_registry_hits_and_misses_without_a_session() {
        let fake = Box::new(0u64);
        let addr = &*fake as *const u64 as usize;
        let other = Box::new(0u64);
        let other_addr = &*other as *const u64 as usize;
        let mutex = Arc::new(crate::shim::RecursiveMutex::new());
        let st = tr_session_thread_impl::new();
        let base = st.evbase_.base();
        st.register_session_loop(addr, Arc::clone(&mutex));
        let main_id = std::thread::current().id();
        let (tx, rx) = mpsc::channel();

        // post: runs on the loop thread
        assert!(SessionLoops::post(addr, probe_closure(&tx)));
        let (ran, id) = rx.recv_timeout(WAIT).unwrap();
        assert!(ran);
        assert_ne!(id, main_id);
        let loop_id = id;
        // run off the loop thread: queued
        assert!(SessionLoops::run(addr, probe_closure(&tx)));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (true, loop_id));
        // run on the loop thread: inline (the inner closure is observed before the outer one finishes)
        let (otx, orx) = mpsc::channel();
        let txi = tx.clone();
        assert!(SessionLoops::post(
            addr,
            Box::new(move || {
                assert_eq!(SessionLoops::am_in_session_thread(addr), Some(true));
                assert!(SessionLoops::run(addr, probe_closure(&txi)));
                otx.send("outer done").unwrap();
            })
        ));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (true, loop_id));
        assert_eq!(orx.recv_timeout(WAIT).unwrap(), "outer done");
        // lookups
        assert!(Arc::ptr_eq(&SessionLoops::session_mutex(addr).unwrap(), &mutex));
        assert_eq!(SessionLoops::event_base(addr), base);
        assert_eq!(SessionLoops::am_in_session_thread(addr), Some(false));
        // a miss: never run, dropped on the calling thread
        assert!(!SessionLoops::post(other_addr, probe_closure(&tx)));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (false, main_id));
        assert!(!SessionLoops::run(other_addr, probe_closure(&tx)));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (false, main_id));
        assert!(SessionLoops::session_mutex(other_addr).is_none());
        assert!(SessionLoops::event_base(other_addr).is_null());
        assert_eq!(SessionLoops::am_in_session_thread(other_addr), None);
        // after the session thread object is dropped, its address misses
        drop(st);
        assert!(!SessionLoops::post(addr, probe_closure(&tx)));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (false, main_id));
        assert!(!SessionLoops::run(addr, probe_closure(&tx)));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (false, main_id));
        assert!(SessionLoops::session_mutex(addr).is_none());
        assert!(SessionLoops::event_base(addr).is_null());
        assert_eq!(SessionLoops::am_in_session_thread(addr), None);
        // the registry held a clone of the mutex; it is released with the entry
        assert_eq!(Arc::strong_count(&mutex), 1);
        drop((fake, other));
    }

    // T10 (design r4 sec. 3.2): a post that lands between the join and the registry removal is never run and is dropped
    // on the dropping thread (by the drain); a post after the removal misses, is never run and is dropped on the posting
    // thread. Deterministic through the after-join hook. Mutation N: drain before the registry removal.
    #[test]
    fn rw31f_s4c_t10_post_after_exit_is_dropped_on_the_dropping_thread() {
        let fake = Box::new(0u64);
        let addr = &*fake as *const u64 as usize;
        let (tx, rx) = mpsc::channel();
        let (htx, hrx) = mpsc::channel();
        let mut st = tr_session_thread_impl::new();
        st.register_session_loop(addr, Arc::new(crate::shim::RecursiveMutex::new()));
        let txa = tx.clone();
        st.after_join_hook_ = Some(Box::new(move || {
            // the poster is a third thread: neither the loop thread (joined) nor the dropping thread
            let poster = std::thread::spawn(move || (SessionLoops::post(addr, probe_closure(&txa)), std::thread::current().id()));
            htx.send(poster.join().unwrap()).unwrap();
        }));
        // SAFETY: the object is moved whole into the dropping thread and dropped there; nothing else refers to it
        let st = unsafe { crate::shim::AssertSend::new(st) };
        let dropper = std::thread::spawn(move || {
            drop(st.into_inner());
            std::thread::current().id()
        });
        let dropper_id = dropper.join().expect("T10: the destructor panicked");
        let (landed, poster_a) = hrx.recv_timeout(WAIT).unwrap();
        assert!(landed, "T10: the post between the join and the removal must still find the entry");
        let (ran_a, dropped_a) = rx.recv_timeout(WAIT).unwrap();
        assert!(!ran_a, "T10: a post after the loop ended must not run");
        assert_eq!(dropped_a, dropper_id, "T10: the landed post is dropped on the dropping thread");
        assert_ne!(dropped_a, poster_a);
        // after the removal: a miss, dropped on the posting thread
        let txb = tx.clone();
        let poster_b = std::thread::spawn(move || (SessionLoops::post(addr, probe_closure(&txb)), std::thread::current().id()));
        let (landed_b, poster_b_id) = poster_b.join().unwrap();
        assert!(!landed_b);
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (false, poster_b_id));
        drop(fake);
    }

    // Review fix 104-RV9: a session thread whose loop panics (a queued closure panics on it). Dropping the object
    // propagates the panic (caught here: an unwind, no crash signal) and still removes the registry entry, so the address
    // misses afterwards and a later session thread registers at the same address and its posts run. Mutation RV9:
    // `join().unwrap()` before the removal (the S4c form).
    #[test]
    fn rw31f_s4c_rv9_panicked_session_thread_is_removed_from_the_registry() {
        struct Unwound(mpsc::Sender<()>);
        impl Drop for Unwound {
            fn drop(&mut self) {
                let _ = self.0.send(());
            }
        }
        let fake = Box::new(0u64);
        let addr = &*fake as *const u64 as usize;
        let (tx, rx) = mpsc::channel();
        let st = tr_session_thread_impl::new();
        st.register_session_loop(addr, Arc::new(crate::shim::RecursiveMutex::new()));
        let (utx, urx) = mpsc::channel();
        assert!(SessionLoops::post(
            addr,
            Box::new(move || {
                let _u = Unwound(utx);
                panic!("rw31f_s4c_rv9: the session thread's loop panics");
            })
        ));
        // the closure is unwinding on the session thread
        urx.recv_timeout(WAIT).unwrap();
        let dropped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || drop(st)));
        let payload = dropped.expect_err("RV9: the session thread's panic is propagated by the destructor");
        // the entry is gone: every lookup misses
        assert_eq!(SessionLoops::am_in_session_thread(addr), None, "RV9: the panicked loop is still registered");
        assert!(SessionLoops::session_mutex(addr).is_none());
        assert!(SessionLoops::event_base(addr).is_null());
        assert!(!SessionLoops::post(addr, probe_closure(&tx)));
        assert_eq!(rx.recv_timeout(WAIT).unwrap(), (false, std::thread::current().id()));
        // the propagated panic is the session thread's own
        assert_eq!(payload.downcast_ref::<&str>().copied(), Some("rw31f_s4c_rv9: the session thread's loop panics"));
        // a later session thread at the same address: registers (no stale entry) and its posts run on its loop
        let st2 = tr_session_thread_impl::new();
        st2.register_session_loop(addr, Arc::new(crate::shim::RecursiveMutex::new()));
        assert!(SessionLoops::post(addr, probe_closure(&tx)));
        let (ran, id) = rx.recv_timeout(WAIT).unwrap();
        assert!(ran, "RV9: a post to the later session thread at the same address was lost");
        assert_ne!(id, std::thread::current().id());
        drop(st2);
        assert_eq!(SessionLoops::am_in_session_thread(addr), None);
        drop(fake);
    }

    // R1 (D-19054 (d), design r4 sec. 2.9, 3.5): a curl-like thread queues 10 000 closures by the session pointer while
    // the session thread holds `&mut tr_session` in a callback. The callback takes `session_thread_` out of the session
    // for that time (restored before it returns), so a queue that still read the field from the curl-like thread (the
    // R1 form `(*session).session_thread_.as_deref_mut().unwrap()`) panics there; through the registry it touches no
    // session memory and every closure runs on the session thread, in order. Mutation M-R1: queue_session_thread's
    // body back to the field form.
    use crate::session::*;
    use crate::shim::gtest::*;
    use crate::tests::test_fixtures::*;
    TEST_F!(SessionTest, rw31fS4cR1CurlLikeThreadQueuesWhileTheSessionThreadHoldsTheSession, |this| {
        const N: usize = 10_000;
        let sp = SessionPtr::new(this.session_);
        let addr = this.session_ as usize;
        let (taken_tx, taken_rx) = mpsc::channel::<()>();
        let (posted_tx, posted_rx) = mpsc::channel::<()>();
        let (back_tx, back_rx) = mpsc::channel::<()>();
        // SAFETY: the session is live (fixture); the closure runs on the session thread, where it is the only user of the session for its duration
        unsafe {
            tr_session::queue_session_thread(this.session_, move || {
                // SAFETY: on the session thread, inside a callback: no other reference to the session is live here
                let session: &mut tr_session = unsafe { &mut *sp.get() };
                let thread = session.session_thread_.take();
                taken_tx.send(()).unwrap();
                // the curl-like thread posts now; Err when it ended (also by a panic)
                let _ = posted_rx.recv_timeout(Duration::from_secs(60));
                session.session_thread_ = thread;
                back_tx.send(()).unwrap();
            });
        }
        taken_rx.recv_timeout(WAIT).unwrap();
        let count = Arc::new(AtomicUsize::new(0));
        let (done_tx, done_rx) = mpsc::channel::<usize>();
        let c = Arc::clone(&count);
        let curl_like = std::thread::spawn(move || {
            for i in 0..N {
                let c = Arc::clone(&c);
                let done_tx = done_tx.clone();
                // SAFETY: the pointer is only the registry key (RW-31f S4c); the session is live
                unsafe {
                    tr_session::queue_session_thread(sp.get(), move || {
                        assert_eq!(SessionLoops::am_in_session_thread(addr), Some(true));
                        let n = c.fetch_add(1, Ordering::SeqCst);
                        assert_eq!(n, i, "R1: the queued closures run in order");
                        if i == N - 1 {
                            done_tx.send(n + 1).unwrap();
                        }
                    });
                }
            }
            posted_tx.send(()).unwrap();
        });
        let curl_ok = curl_like.join().is_ok();
        back_rx.recv_timeout(Duration::from_secs(70)).unwrap();
        assert!(curl_ok, "R1: the curl-like thread failed to queue by the session pointer");
        assert_eq!(done_rx.recv_timeout(Duration::from_secs(60)).unwrap(), N);
        assert_eq!(count.load(Ordering::SeqCst), N);
        // unique_lock (RW-19 item 3, lock part): the registry's clone is the session's own mutex
        // SAFETY: the session is live (fixture)
        let field = unsafe { Arc::clone(&(*this.session_).session_mutex_) };
        assert!(Arc::ptr_eq(&SessionLoops::session_mutex(addr).unwrap(), &field));
    });
}
