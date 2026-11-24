use crate::*;
//@ upstream: libtransmission/verify.h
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
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
//| #include <condition_variable>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::move
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| class tr_verify_worker
//| {
//| public:
// [no-equivalent: access specifier]
//|     class Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         virtual ~Mediator() = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] virtual tr_torrent_metainfo const& metainfo() const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_verify_worker__Mediator below]
//|         [[nodiscard]] virtual std::optional<std::string> find_file(tr_file_index_t file_index) const = 0;
// [no-equivalent: pure virtual declaration; see trait tr_verify_worker__Mediator below]
//|
//|         virtual void on_verify_queued() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_verify_worker__Mediator below]
//|         virtual void on_verify_started() = 0;
// [no-equivalent: pure virtual declaration; see trait tr_verify_worker__Mediator below]
//|         virtual void on_piece_checked(tr_piece_index_t piece, bool has_piece) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_verify_worker__Mediator below]
//|         virtual void on_verify_done(bool aborted) = 0;
// [no-equivalent: pure virtual declaration; see trait tr_verify_worker__Mediator below]
//|     };
pub trait tr_verify_worker__Mediator {
    fn metainfo(&self) -> &tr_torrent_metainfo;
    fn find_file(&self, file_index: tr_file_index_t) -> Option<Vec<u8>>;
    fn on_verify_queued(&mut self);
    fn on_verify_started(&mut self);
    fn on_piece_checked(&mut self, piece: tr_piece_index_t, has_piece: bool);
    fn on_verify_done(&mut self, aborted: bool);
}
//|
//|     tr_verify_worker() = default;
impl tr_verify_worker {
    // [deviation: verify.005]
    pub fn new() -> Box<tr_verify_worker> {
        Box::new(Self {
            verify_mutex_: Locked::new(VerifyState {
                todo_: std::collections::BTreeSet::new(),
                current_node_: None,
                verify_thread_id_: None,
            }),
            stop_current_: std::sync::atomic::AtomicBool::new(false),
            stop_current_cv_: shim::Condvar::new(),
            sleep_per_seconds_during_verify_: std::sync::atomic::AtomicI64::new(0),
        })
    }
}
//|     ~tr_verify_worker();
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_verify_worker(tr_verify_worker const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_verify_worker(tr_verify_worker&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_verify_worker& operator=(tr_verify_worker const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_verify_worker& operator=(tr_verify_worker&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     void add(std::unique_ptr<Mediator> mediator, tr_priority_t priority);
// [no-equivalent: declaration; definition in source section]
//|
//|     void remove(tr_sha1_digest_t const& info_hash);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_sleep_per_seconds_during_verify(std::chrono::milliseconds sleep_per_seconds_during_verify);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto sleep_per_seconds_during_verify() const noexcept
//|     {
impl tr_verify_worker {
    pub fn sleep_per_seconds_during_verify(&self) -> shim::milliseconds {
//|         return sleep_per_seconds_during_verify_;
        return shim::milliseconds(self.sleep_per_seconds_during_verify_.load(std::sync::atomic::Ordering::Relaxed));
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     struct Node
//|     {
//|         Node(std::unique_ptr<Mediator> mediator, tr_priority_t priority) noexcept
//|             : mediator_{ std::move(mediator) }
//|             , priority_{ priority }
//|         {
impl tr_verify_worker__Node {
    pub fn new(mediator: Option<Box<dyn tr_verify_worker__Mediator>>, priority: tr_priority_t) -> Self {
        let mut this = Self { mediator_: mediator, priority_: priority };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] int compare(Node const& that) const noexcept; // <=>
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] auto operator<(Node const& that) const noexcept
//|         {
impl tr_verify_worker__Node {
    pub fn operator_lt(&self, that: &tr_verify_worker__Node) -> bool {
//|             return compare(that) < 0;
        return self.compare(that) < 0;
//|         }
    }
}
//|
//|         [[nodiscard]] bool matches(tr_sha1_digest_t const& info_hash) const noexcept
//|         {
impl tr_verify_worker__Node {
    pub fn matches(&self, info_hash: &tr_sha1_digest_t) -> bool {
//|             return mediator_->metainfo().info_hash() == info_hash;
        // [deviation: verify.001]
        return self.mediator_.as_ref().unwrap().metainfo().base.info_hash() == info_hash;
//|         }
    }
}
//|
//|         std::unique_ptr<Mediator> mediator_;
// [no-equivalent: field; see struct tr_verify_worker__Node below]
//|         tr_priority_t priority_;
// [no-equivalent: field; see struct tr_verify_worker__Node below]
//|     };
pub struct tr_verify_worker__Node {
    pub mediator_: Option<Box<dyn tr_verify_worker__Mediator>>,
    pub priority_: tr_priority_t,
}
impl PartialEq for tr_verify_worker__Node {
    fn eq(&self, that: &Self) -> bool {
        self.compare(that) == 0
    }
}
impl Eq for tr_verify_worker__Node {}
impl PartialOrd for tr_verify_worker__Node {
    fn partial_cmp(&self, that: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(that))
    }
}
impl Ord for tr_verify_worker__Node {
    fn cmp(&self, that: &Self) -> std::cmp::Ordering {
        self.compare(that).cmp(&0)
    }
}
//|
//|     static void verify_torrent(
//|         Mediator& verify_mediator,
//|         std::atomic<bool> const& abort_flag,
//|         std::chrono::milliseconds sleep_per_seconds_during_verify);
// [no-equivalent: declaration; definition in source section]
//|
//|     void verify_thread_func();
// [no-equivalent: declaration; definition in source section]
//|
//|     std::mutex verify_mutex_;
// [no-equivalent: field; see struct tr_verify_worker below]
//|
//|     std::set<Node> todo_;
// [no-equivalent: field; see struct tr_verify_worker below]
//|     std::optional<Node> current_node_;
// [no-equivalent: field; see struct tr_verify_worker below]
//|
//|     std::optional<std::thread::id> verify_thread_id_;
// [no-equivalent: field; see struct tr_verify_worker below]
//|
//|     std::atomic<bool> stop_current_ = false;
// [no-equivalent: field; see struct tr_verify_worker below]
//|     std::condition_variable stop_current_cv_;
// [no-equivalent: field; see struct tr_verify_worker below]
//|
//|     std::chrono::milliseconds sleep_per_seconds_during_verify_ = {};
// [no-equivalent: field; see struct tr_verify_worker below]
//| };
pub struct tr_verify_worker {
    // [deviation: verify.007]
    // verify_mutex_ owns todo_, current_node_ and verify_thread_id_ (see VerifyState / Locked below)
    verify_mutex_: Locked<VerifyState>,
    stop_current_: std::sync::atomic::AtomicBool,
    stop_current_cv_: shim::Condvar,
    // [deviation: verify.007]
    // milliseconds, stored as an atomic count because the worker thread reads it while the session sets it
    sleep_per_seconds_during_verify_: std::sync::atomic::AtomicI64,
}

// [deviation: verify.007]
/// The fields upstream guards with verify_mutex_ (todo_, current_node_, verify_thread_id_).
struct VerifyState {
    todo_: std::collections::BTreeSet<tr_verify_worker__Node>,
    current_node_: Option<tr_verify_worker__Node>,
    verify_thread_id_: Option<std::thread::ThreadId>,
}

// [deviation: verify.007]
/// A std::mutex that owns the data it guards: the data is reachable only through the guard.
struct Locked<T> {
    m: shim::Mutex,
    v: std::cell::UnsafeCell<T>,
}

// [deviation: verify.007]
/// The std::unique_lock of a Locked<T>; derefs to the guarded data while the lock is held.
struct LockedGuard<'a, T> {
    g: shim::MutexGuard<'a>,
    v: &'a std::cell::UnsafeCell<T>,
}

// SAFETY: v is reachable only through LockedGuard, which holds m for as long as it exists, so sharing a Locked between threads is as sound as sharing a std::sync::Mutex<T>; T need not be Send here because the guarded values (the mediators) are, as upstream, only ever used by the thread that holds the lock or by the verify thread they were handed to.
unsafe impl<T> Sync for Locked<T> {}

// tr_verify_worker is shared with its detached thread; this fails to compile if a field that is not Sync is added.
const _: fn() = || {
    fn assert_sync<T: Sync>() {}
    assert_sync::<tr_verify_worker>();
};

impl<T> Locked<T> {
    fn new(v: T) -> Self {
        Self { m: shim::Mutex::new(), v: std::cell::UnsafeCell::new(v) }
    }
    fn lock(&self) -> LockedGuard<'_, T> {
        LockedGuard { g: self.m.lock(), v: &self.v }
    }
}

impl<T> LockedGuard<'_, T> {
    /// condition_variable::wait(lock, pred); the lock is held again when this returns.
    fn wait(&mut self, cv: &shim::Condvar, pred: impl FnMut() -> bool) {
        cv.wait(&mut self.g, pred);
    }
}

impl<T> std::ops::Deref for LockedGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: g holds the mutex that guards v for as long as the guard exists (it is unlocked only inside wait, which borrows the guard mutably), so no other thread reaches v, and the returned reference borrows the guard.
        unsafe { &*self.v.get() }
    }
}

impl<T> std::ops::DerefMut for LockedGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as in deref; the exclusive borrow of the guard makes this the only reference to v.
        unsafe { &mut *self.v.get() }
    }
}

//@ upstream: libtransmission/verify.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <atomic>
// [no-equivalent: #include of C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint64_t, uint32_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <thread>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // for std::move()
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
use std::ffi::c_void;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/tr-macros.h"
// [no-equivalent: already imported]
//| #include "libtransmission/verify.h"
// [no-equivalent: header of this module is in the same file]
//|
//| using namespace std::chrono_literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: namespace flattened]
//| [[nodiscard]] auto current_time_secs()
//| {
// [gap: std::chrono::time_point_cast; shim has no time_point_cast, the cast is duration_cast wrapped in shim::time_point (verify.001)]
fn current_time_secs() -> shim::time_point<shim::steady_clock> {
//|     return std::chrono::time_point_cast<std::chrono::seconds>(std::chrono::steady_clock::now());
    // [deviation: verify.001]
    return shim::time_point::<shim::steady_clock>::new(shim::duration_cast::<shim::seconds>(shim::steady_clock::now().time_since_epoch()));
//| }
}
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| void tr_verify_worker::verify_torrent(
//|     Mediator& verify_mediator,
//|     std::atomic<bool> const& abort_flag,
//|     std::chrono::milliseconds const sleep_per_seconds_during_verify)
//| {
impl tr_verify_worker {
    fn verify_torrent(
        verify_mediator: &mut dyn tr_verify_worker__Mediator,
        abort_flag: &std::sync::atomic::AtomicBool,
        sleep_per_seconds_during_verify: shim::milliseconds,
    ) {
//|     verify_mediator.on_verify_started();
        verify_mediator.on_verify_started();
//|
//|     tr_sys_file_t fd = TR_BAD_SYS_FILE;
        let mut fd: tr_sys_file_t = TR_BAD_SYS_FILE;
//|     uint64_t file_pos = 0U;
        let mut file_pos: u64 = 0;
//|     uint32_t piece_pos = 0U;
        let mut piece_pos: u32 = 0;
//|     tr_file_index_t file_index = 0U;
        let mut file_index: tr_file_index_t = 0;
//|     tr_file_index_t prev_file_index = ~file_index;
        let mut prev_file_index: tr_file_index_t = !file_index;
//|     tr_piece_index_t piece = 0U;
        let mut piece: tr_piece_index_t = 0;
//|     auto buffer = std::vector<std::byte>(1024U * 256U);
        let mut buffer: Vec<u8> = vec![0u8; 1024 * 256];
//|     auto sha = tr_sha1{};
        let mut sha = tr_sha1::new();
//|     auto last_slept_at = current_time_secs();
        let mut last_slept_at = current_time_secs();
//|
//|     auto const& metainfo = verify_mediator.metainfo();
//|     while (!abort_flag && piece < metainfo.piece_count())
//|     {
        // [deviation: verify.002]
        while !abort_flag.load(std::sync::atomic::Ordering::SeqCst) && piece < verify_mediator.metainfo().piece_count() {
//|         auto const file_length = metainfo.file_size(file_index);
            // [deviation: verify.002]
            let file_length = verify_mediator.metainfo().file_size(file_index);
//|
//|         /* if we're starting a new file... */
//|         if (file_pos == 0U && fd == TR_BAD_SYS_FILE && file_index != prev_file_index)
//|         {
            if file_pos == 0 && fd == TR_BAD_SYS_FILE && file_index != prev_file_index {
//|             auto const found = verify_mediator.find_file(file_index);
                let found = verify_mediator.find_file(file_index);
//|             fd = !found ? TR_BAD_SYS_FILE : tr_sys_file_open(found->c_str(), TR_SYS_FILE_READ | TR_SYS_FILE_SEQUENTIAL, 0);
                fd = if found.is_none() {
                    TR_BAD_SYS_FILE
                } else {
                    tr_sys_file_open(
                        shim::c_str(found.as_ref().unwrap()).as_ptr(),
                        // [deviation: verify.001]
                        (TR_SYS_FILE_READ.0 | TR_SYS_FILE_SEQUENTIAL.0) as i32,
                        0,
                        None,
                    )
                };
//|             prev_file_index = file_index;
                prev_file_index = file_index;
//|         }
            }
//|
//|         /* figure out how much we can read this pass */
//|         uint64_t left_in_piece = metainfo.piece_size(piece) - piece_pos;
            // [deviation: verify.002]
            let mut left_in_piece: u64 = verify_mediator.metainfo().piece_size__2(piece).wrapping_sub(piece_pos) as u64;
//|         uint64_t left_in_file = file_length - file_pos;
            let mut left_in_file: u64 = file_length.wrapping_sub(file_pos);
//|         uint64_t bytes_this_pass = std::min(left_in_file, left_in_piece);
            let mut bytes_this_pass: u64 = std::cmp::min(left_in_file, left_in_piece);
//|         bytes_this_pass = std::min(bytes_this_pass, uint64_t(std::size(buffer)));
            bytes_this_pass = std::cmp::min(bytes_this_pass, buffer.len() as u64);
//|
//|         /* read a bit */
//|         if (fd != TR_BAD_SYS_FILE)
//|         {
            if fd != TR_BAD_SYS_FILE {
//|             auto num_read = uint64_t{};
                let mut num_read: u64 = 0;
//|             if (tr_sys_file_read_at(fd, std::data(buffer), bytes_this_pass, file_pos, &num_read) && num_read > 0U)
//|             {
                // [deviation: file_posix.109]
                if tr_sys_file_read_at_slice(
                    fd,
                    &mut buffer[..bytes_this_pass as usize],
                    file_pos,
                    Some(&mut num_read),
                    None,
                ) && num_read > 0
                {
//|                 bytes_this_pass = num_read;
                    bytes_this_pass = num_read;
//|                 sha.add(std::data(buffer), bytes_this_pass);
                    // [deviation: verify.001]
                    sha.add_slice(&buffer[..bytes_this_pass as usize]);
//|             }
                }
//|         }
            }
//|
//|         /* move our offsets */
//|         left_in_piece -= bytes_this_pass;
            left_in_piece = left_in_piece.wrapping_sub(bytes_this_pass);
//|         left_in_file -= bytes_this_pass;
            left_in_file = left_in_file.wrapping_sub(bytes_this_pass);
//|         piece_pos += bytes_this_pass;
            // [deviation: verify.002]
            piece_pos = (piece_pos as u64).wrapping_add(bytes_this_pass) as u32;
//|         file_pos += bytes_this_pass;
            file_pos = file_pos.wrapping_add(bytes_this_pass);
//|
//|         /* if we're finishing a piece... */
//|         if (left_in_piece == 0U)
//|         {
            if left_in_piece == 0 {
//|             auto const has_piece = sha.finish() == metainfo.piece_hash(piece);
                // [deviation: verify.002]
                let has_piece = sha.finish() == *verify_mediator.metainfo().piece_hash(piece);
//|             verify_mediator.on_piece_checked(piece, has_piece);
                verify_mediator.on_piece_checked(piece, has_piece);
//|
//|             if (sleep_per_seconds_during_verify > std::chrono::milliseconds::zero())
//|             {
                if sleep_per_seconds_during_verify > shim::milliseconds::zero() {
//|                 /* sleeping even just a few msec per second goes a long
//|                  * way towards reducing IO load... */
//|                 if (auto const now = current_time_secs(); last_slept_at != now)
//|                 {
                    {
                        let now = current_time_secs();
                        if last_slept_at != now {
//|                     last_slept_at = now;
                            last_slept_at = now;
//|                     std::this_thread::sleep_for(sleep_per_seconds_during_verify);
                            shim::sleep_for(sleep_per_seconds_during_verify);
//|                 }
                        }
                    }
//|             }
                }
//|
//|             sha.clear();
                sha.clear();
//|             ++piece;
                piece = piece.wrapping_add(1);
//|             piece_pos = 0U;
                piece_pos = 0;
//|         }
            }
//|
//|         /* if we're finishing a file... */
//|         if (left_in_file == 0U)
//|         {
            if left_in_file == 0 {
//|             if (fd != TR_BAD_SYS_FILE)
//|             {
                if fd != TR_BAD_SYS_FILE {
//|                 tr_sys_file_close(fd);
                    tr_sys_file_close(fd, None);
//|                 fd = TR_BAD_SYS_FILE;
                    fd = TR_BAD_SYS_FILE;
//|             }
                }
//|
//|             ++file_index;
                file_index = file_index.wrapping_add(1);
//|             file_pos = 0U;
                file_pos = 0;
//|         }
            }
//|     }
        }
//|
//|     /* cleanup */
//|     if (fd != TR_BAD_SYS_FILE)
//|     {
        if fd != TR_BAD_SYS_FILE {
//|         tr_sys_file_close(fd);
            tr_sys_file_close(fd, None);
//|     }
        }
//|
//|     verify_mediator.on_verify_done(abort_flag);
        verify_mediator.on_verify_done(abort_flag.load(std::sync::atomic::Ordering::SeqCst));
//| }
    }
}
//|
//| void tr_verify_worker::verify_thread_func()
//| {
impl tr_verify_worker {
    // [deviation: verify.003]
    // [deviation: verify.007]
    fn verify_thread_func(&self) {
//|     for (;;)
//|     {
        loop {
            // [deviation: verify.006]
            let mediator: *mut dyn tr_verify_worker__Mediator;
//|         {
            {
//|             auto const lock = std::scoped_lock{ verify_mutex_ };
                // [deviation: verify.003]
                let mut lock = self.verify_mutex_.lock();
//|
//|             if (stop_current_)
//|             {
                if self.stop_current_.load(std::sync::atomic::Ordering::SeqCst) {
//|                 stop_current_ = false;
                    self.stop_current_.store(false, std::sync::atomic::Ordering::SeqCst);
//|                 stop_current_cv_.notify_one();
                    self.stop_current_cv_.notify_one();
//|             }
                }
//|
//|             if (std::empty(todo_))
//|             {
                let state = &mut *lock;
                if state.todo_.is_empty() {
//|                 current_node_.reset();
                    state.current_node_ = None;
//|                 verify_thread_id_.reset();
                    state.verify_thread_id_ = None;
//|                 return;
                    return;
//|             }
                }
//|
//|             current_node_ = std::move(todo_.extract(std::begin(todo_)).value());
                state.current_node_ = Some(state.todo_.pop_first().unwrap());
                // [deviation: verify.006]
                // only the mediator is turned into a raw pointer, at once, under the lock; no whole-node &mut outlives the lock
                mediator = &mut **state.current_node_.as_mut().unwrap().mediator_.as_mut().unwrap() as *mut dyn tr_verify_worker__Mediator;
//|         }
            }
//|
//|         verify_torrent(*current_node_->mediator_, stop_current_, sleep_per_seconds_during_verify_);
            // [deviation: verify.003]
            // [deviation: verify.006]
            // SAFETY: the mediator belongs to current_node_, which only this thread replaces (remove() waits for stop_current_ and reads the node through shared references under the lock), so it is live for this call; as upstream, it is used outside verify_mutex_.
            tr_verify_worker::verify_torrent(unsafe { &mut *mediator }, &self.stop_current_, self.sleep_per_seconds_during_verify());
//|     }
        }
//| }
    }
}
//|
//| void tr_verify_worker::add(std::unique_ptr<Mediator> mediator, tr_priority_t priority)
//| {
impl tr_verify_worker {
    // [deviation: verify.004]
    pub fn add(&self, mut mediator: Option<Box<dyn tr_verify_worker__Mediator>>, priority: tr_priority_t) {
//|     auto const lock = std::scoped_lock{ verify_mutex_ };
        let mut lock = self.verify_mutex_.lock();
//|
//|     mediator->on_verify_queued();
        mediator.as_mut().unwrap().on_verify_queued();
//|     todo_.emplace(std::move(mediator), priority);
        lock.todo_.insert(tr_verify_worker__Node::new(mediator, priority));
//|
//|     if (!verify_thread_id_)
//|     {
        if lock.verify_thread_id_.is_none() {
//|         auto thread = std::thread(&tr_verify_worker::verify_thread_func, this);
            // [deviation: verify.001]
            // the worker is heap-pinned (Box) and outlives its detached thread; the thread only reads locks, atomics and condvars through it
            let this_send = shim::SendPtr::new(self as *const tr_verify_worker as *mut tr_verify_worker);
            // [deviation: verify.003]
            // SAFETY: the worker is heap-pinned (Box) and outlives its detached thread, as in upstream; the thread only uses the shared reference, and every field it reaches is a lock, an atomic or a condvar.
            // INVARIANT: the worker is heap-pinned in verifier_ and its Drop waits for this thread to clear verify_thread_id_ before the Box is freed.
            // [deviation: verify.008] BUG-110: upstream's detached std::thread ends the process (std::terminate) on an exception that
            // leaves its function; the Rust thread would end silently and leave `verify_thread_id_` set, so the destructor polls forever.
            // The catch at the closure boundary writes one line naming the thread, then aborts (the form of BUG-109, session_thread.018).
            let thread = std::thread::spawn(move || {
                // SAFETY: the worker is heap-pinned and outlives this thread (see the SAFETY note above the spawn); only the shared reference is used.
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || { let this_send = this_send; unsafe { &*this_send.get() }.verify_thread_func() }));
                if let Err(payload) = r {
                    // the payload is never dropped (its Drop could panic again, outside this catch)
                    std::mem::forget(payload);
                    use std::io::Write;
                    let _ = writeln!(std::io::stderr(), "transmission: a panic on the verify thread ({:?}); aborting the process (upstream: std::terminate)", std::thread::current().id());
                    std::process::abort()
                }
            });
//|         verify_thread_id_ = thread.get_id();
            lock.verify_thread_id_ = Some(thread.thread().id());
//|         thread.detach();
            drop(thread);
//|     }
        }
//| }
    }
}
//|
//| void tr_verify_worker::remove(tr_sha1_digest_t const& info_hash)
//| {
impl tr_verify_worker {
    // [deviation: verify.004]
    pub fn remove(&self, info_hash: &tr_sha1_digest_t) {
//|     auto lock = std::unique_lock(verify_mutex_);
        let mut lock = self.verify_mutex_.lock();
//|
//|     if (current_node_ && current_node_->matches(info_hash))
//|     {
        if lock.current_node_.as_ref().is_some_and(|node| node.matches(info_hash)) {
//|         stop_current_ = true;
            self.stop_current_.store(true, std::sync::atomic::Ordering::SeqCst);
//|         stop_current_cv_.wait(lock, [this]() { return !stop_current_; });
            lock.wait(&self.stop_current_cv_, || {
                !self.stop_current_.load(std::sync::atomic::Ordering::SeqCst)
            });
//|     }
        } else {
//|     else if (auto const iter = std::find_if(
//|                  std::begin(todo_),
//|                  std::end(todo_),
//|                  [&info_hash](auto const& node) { return node.matches(info_hash); });
//|              iter != std::end(todo_))
//|     {
            // [gap: std::set erase by find iterator; the set is rebuilt without the match; kept because BTreeSet has no erase-by-iterator and the rebuild keeps first-match semantics and Ord order]
            let mut kept = std::collections::BTreeSet::new();
            let mut found = false;
            for mut node in std::mem::take(&mut lock.todo_) {
                if !found && node.matches(info_hash) {
                    found = true;
//|         iter->mediator_->on_verify_done(true /*aborted*/);
                    node.mediator_.as_mut().unwrap().on_verify_done(true);
//|         todo_.erase(iter);
// [gap: std::set erase by find iterator; the matching node is dropped, not re-inserted]
                } else {
                    kept.insert(node);
                }
            }
            lock.todo_ = kept;
//|     }
        }
//| }
    }
}
//|
//| tr_verify_worker::~tr_verify_worker()
//| {
impl tr_verify_worker {
    // [deviation: verify.005]
    pub fn destructor(&self) {
//|     {
        {
//|         auto const lock = std::scoped_lock{ verify_mutex_ };
            let mut lock = self.verify_mutex_.lock();
//|         stop_current_ = true;
            self.stop_current_.store(true, std::sync::atomic::Ordering::SeqCst);
//|         todo_.clear();
            lock.todo_.clear();
//|     }
        }
//|
//|     while (verify_thread_id_.has_value())
//|     {
        // [upstream-bug: UB-verify-001]
        // [deviation: verify.007]
        // verify_thread_id_ is now read under verify_mutex_ (it lives inside the lock), which closes the race; the 20 ms poll is unchanged.
        while self.verify_mutex_.lock().verify_thread_id_.is_some() {
//|         std::this_thread::sleep_for(20ms);
            shim::sleep_for(shim::milliseconds(20));
//|     }
        }
//| }
        // the thread has finished with the worker; the owner drops it after this returns
    }
}

// [p6-fix: U19] [deviation: verify.101]
// C++ runs ~tr_verify_worker when the unique_ptr (tr_session::verifier_) is reset or destroyed; Rust has no implicit destructor, and the port never called destructor(), so closeImplPart1's `verifier_ = None` freed the worker, the queued mediators and (through the session teardown) the torrents while the detached verify thread was still running verify_torrent (use-after-free, flaky SIGSEGV in torrent_magnet tests). Drop now runs the same wait; it is idempotent after an explicit destructor() call.
impl Drop for tr_verify_worker {
    fn drop(&mut self) {
        self.destructor();
    }
}
//|
//| void tr_verify_worker::set_sleep_per_seconds_during_verify(std::chrono::milliseconds const sleep_per_seconds_during_verify)
//| {
impl tr_verify_worker {
    pub fn set_sleep_per_seconds_during_verify(&self, sleep_per_seconds_during_verify: shim::milliseconds) {
//|     sleep_per_seconds_during_verify_ = sleep_per_seconds_during_verify;
        // [deviation: verify.007]
        self.sleep_per_seconds_during_verify_.store(sleep_per_seconds_during_verify.count(), std::sync::atomic::Ordering::Relaxed);
//| }
    }
}
//|
//| int tr_verify_worker::Node::compare(Node const& that) const noexcept
//| {
impl tr_verify_worker__Node {
    pub fn compare(&self, that: &tr_verify_worker__Node) -> i32 {
//|     // prefer higher-priority torrents
//|     if (priority_ != that.priority_)
//|     {
        if self.priority_ != that.priority_ {
//|         return priority_ > that.priority_ ? -1 : 1;
            return if self.priority_ > that.priority_ { -1 } else { 1 };
//|     }
        }
//|
//|     // prefer smaller torrents, since they will verify faster
//|     auto const& metainfo = mediator_->metainfo();
        let metainfo = self.mediator_.as_ref().unwrap().metainfo();
//|     auto const& that_metainfo = that.mediator_->metainfo();
        let that_metainfo = that.mediator_.as_ref().unwrap().metainfo();
//|     if (metainfo.total_size() != that_metainfo.total_size())
//|     {
        if metainfo.total_size() != that_metainfo.total_size() {
//|         return metainfo.total_size() < that_metainfo.total_size() ? -1 : 1;
            return if metainfo.total_size() < that_metainfo.total_size() { -1 } else { 1 };
//|     }
        }
//|
//|     // uniqueness check
//|     auto const& this_hash = metainfo.info_hash();
        // [deviation: verify.001]
        let this_hash = metainfo.base.info_hash();
//|     auto const& that_hash = that_metainfo.info_hash();
        // [deviation: verify.001]
        let that_hash = that_metainfo.base.info_hash();
//|     if (this_hash != that_hash)
//|     {
        if this_hash != that_hash {
//|         return this_hash < that_hash ? -1 : 1;
            return if this_hash < that_hash { -1 } else { 1 };
//|     }
        }
//|
//|     return 0;
        return 0;
//| }
    }
}

// Phase 6 (verify.007): worker-level tests with a mock mediator (no upstream counterpart).
#[cfg(test)]
mod p6_worker_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct MockMediator {
        tm: tr_torrent_metainfo,
        events: Arc<Mutex<Vec<String>>>,
    }

    impl tr_verify_worker__Mediator for MockMediator {
        fn metainfo(&self) -> &tr_torrent_metainfo {
            &self.tm
        }
        fn find_file(&self, _file_index: tr_file_index_t) -> Option<Vec<u8>> {
            None
        }
        fn on_verify_queued(&mut self) {
            self.events.lock().unwrap().push("queued".to_string());
        }
        fn on_verify_started(&mut self) {
            self.events.lock().unwrap().push("started".to_string());
        }
        fn on_piece_checked(&mut self, _piece: tr_piece_index_t, _has_piece: bool) {}
        fn on_verify_done(&mut self, aborted: bool) {
            self.events.lock().unwrap().push(format!("done:{aborted}"));
        }
    }

    fn mock(events: &Arc<Mutex<Vec<String>>>) -> Option<Box<dyn tr_verify_worker__Mediator>> {
        Some(Box::new(MockMediator { tm: tr_torrent_metainfo::new(), events: Arc::clone(events) }))
    }

    fn wait_for_events(events: &Arc<Mutex<Vec<String>>>, n: usize) {
        for _ in 0..500 {
            if events.lock().unwrap().len() >= n {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("timed out waiting for {n} events, got {:?}", events.lock().unwrap());
    }

    #[test]
    fn worker_runs_a_queued_torrent_then_the_destructor_returns() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let worker = tr_verify_worker::new();
        worker.add(mock(&events), TR_PRI_NORMAL);
        wait_for_events(&events, 3);
        assert_eq!(*events.lock().unwrap(), vec!["queued", "started", "done:false"]);
        // the destructor waits for the detached thread to finish
        worker.destructor();
        drop(worker);
    }

    // p6-u19 regression: dropping the worker (what `tr_session::verifier_ = None` does) must wait for the verify thread, as ~tr_verify_worker does.
    struct GatedMediator {
        tm: tr_torrent_metainfo,
        started: Arc<std::sync::atomic::AtomicBool>,
        gate: Arc<std::sync::atomic::AtomicBool>,
        events: Arc<Mutex<Vec<String>>>,
    }

    impl tr_verify_worker__Mediator for GatedMediator {
        fn metainfo(&self) -> &tr_torrent_metainfo {
            &self.tm
        }
        fn find_file(&self, _file_index: tr_file_index_t) -> Option<Vec<u8>> {
            None
        }
        fn on_verify_queued(&mut self) {}
        fn on_verify_started(&mut self) {
            self.started.store(true, std::sync::atomic::Ordering::SeqCst);
            while !self.gate.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            // the thread still uses the mediator (and, in the daemon, the torrent) after the owner started to drop the worker
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        fn on_piece_checked(&mut self, _piece: tr_piece_index_t, _has_piece: bool) {}
        fn on_verify_done(&mut self, aborted: bool) {
            self.events.lock().unwrap().push(format!("done:{aborted}"));
        }
    }

    #[test]
    fn dropping_the_worker_waits_for_the_running_verify() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let events = Arc::new(Mutex::new(Vec::new()));
        let started = Arc::new(AtomicBool::new(false));
        let gate = Arc::new(AtomicBool::new(false));
        let worker = tr_verify_worker::new();
        let m = GatedMediator { tm: tr_torrent_metainfo::new(), started: Arc::clone(&started), gate: Arc::clone(&gate), events: Arc::clone(&events) };
        worker.add(Some(Box::new(m)), TR_PRI_NORMAL);
        while !started.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let g = Arc::clone(&gate);
        let releaser = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            g.store(true, Ordering::SeqCst);
        });
        // no explicit destructor(): the implicit drop must do what ~tr_verify_worker does
        drop(worker);
        assert_eq!(*events.lock().unwrap(), vec!["done:true"], "drop returned while the verify thread was still running");
        releaser.join().unwrap();
    }

    #[test]
    fn worker_runs_two_torrents_in_turn() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let worker = tr_verify_worker::new();
        worker.add(mock(&events), TR_PRI_NORMAL);
        worker.add(mock(&events), TR_PRI_HIGH);
        wait_for_events(&events, 6);
        let got = events.lock().unwrap().clone();
        assert_eq!(got.iter().filter(|e| *e == "queued").count(), 2);
        assert_eq!(got.iter().filter(|e| *e == "started").count(), 2);
        assert_eq!(got.iter().filter(|e| *e == "done:false").count(), 2);
        worker.destructor();
        drop(worker);
    }

    #[test]
    fn remove_of_an_unknown_hash_is_a_no_op_and_sleep_setting_round_trips() {
        let worker = tr_verify_worker::new();
        worker.remove(&tr_sha1_digest_t::default());
        assert_eq!(worker.sleep_per_seconds_during_verify(), shim::milliseconds::zero());
        worker.set_sleep_per_seconds_during_verify(shim::milliseconds(7));
        assert_eq!(worker.sleep_per_seconds_during_verify(), shim::milliseconds(7));
        worker.destructor();
        drop(worker);
    }
}
