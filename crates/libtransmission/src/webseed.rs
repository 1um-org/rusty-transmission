use crate::*;
use std::ffi::c_void;
//@ upstream: libtransmission/webseed.h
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
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/peer-common.h"
use crate::peer_common::*;
//|
//| using tr_peer_callback_webseed = tr_peer_callback_generic;
pub type tr_peer_callback_webseed = tr_peer_callback_generic;
//|
//| class tr_webseed : public tr_peer
//| {
//| protected:
// [no-equivalent: access specifier]
//|     explicit tr_webseed(tr_torrent& tor_in)
//|         : tr_peer{ tor_in }
//|     {
impl tr_webseed {
    pub(crate) fn new(tor_in: &mut tr_torrent) -> Self {
        let mut this = Self { base: tr_peer::new(tor_in) };
//|     }
        this
    }
}
//|
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] static std::unique_ptr<tr_webseed> create(
//|         tr_torrent& torrent,
//|         std::string_view url,
//|         tr_peer_callback_webseed callback,
//|         void* callback_data);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] virtual tr_webseed_view get_view() const = 0;
// [no-equivalent: pure virtual; implemented in tr_webseed_impl]
//| };
#[repr(C)]
pub struct tr_webseed {
    pub base: tr_peer,
}
pub trait tr_webseed__virtual: crate::peer_common::tr_peer__virtual {
    fn base(&self) -> &tr_webseed;
    fn base_mut(&mut self) -> &mut tr_webseed;
    fn get_view(&self) -> tr_webseed_view;
}

//@ upstream: libtransmission/webseed.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint64_t, uint32_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <numeric> // std::accumulate()
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
use std::collections::BTreeSet;
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/bandwidth.h"
use crate::bandwidth::*;
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/cache.h"
use crate::cache::*;
//| #include "libtransmission/peer-common.h"
// [no-equivalent: already imported]
//| #include "libtransmission/peer-mgr.h"
use crate::peer_mgr::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/timer.h"
use crate::timer::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-buffer.h"
use crate::tr_buffer::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//| #include "libtransmission/web.h"
use crate::web::*;
//| #include "libtransmission/webseed.h"
// [no-equivalent: header of this module is in the same file]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| class tr_webseed_impl;
// [no-equivalent: forward declaration]
//|
//| class tr_webseed_task
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_webseed_task(tr_torrent const& tor, tr_webseed_impl* webseed_in, tr_block_span_t blocks_in)
//|         : blocks{ blocks_in }
//|         , webseed_{ webseed_in }
//|         , session_{ tor.session }
//|         , end_byte_{ tor.block_loc(blocks.end - 1).byte + tor.block_size(blocks.end - 1) }
//|         , loc_{ tor.block_loc(blocks.begin) }
//|     {
impl tr_webseed_task {
    pub fn new(tor: &tr_torrent, webseed_in: *mut tr_webseed_impl, blocks_in: tr_block_span_t) -> Self {
        let mut this = Self {
            dead: false,
            blocks: blocks_in,
            webseed_: webseed_in,
            session_: tor.session,
            end_byte_: 0,
            loc_: tr_block_info__Location::new(),
            content_: StackBuffer::new(),
        };
        this.end_byte_ = tor
            .block_loc(this.blocks.end.wrapping_sub(1))
            .byte
            .wrapping_add(tor.block_size(this.blocks.end.wrapping_sub(1)) as u64);
        this.loc_ = tor.block_loc(this.blocks.begin);
//|     }
        this
    }
}
//|
//|     void request_next_chunk();
// [no-equivalent: declaration; definition in source section]
//|
//|     bool dead = false;
// [no-equivalent: field; see struct tr_webseed_task below]
//|     tr_block_span_t const blocks;
// [no-equivalent: field; see struct tr_webseed_task below]
//|
//| private:
// [no-equivalent: access specifier]
//|     void use_fetched_blocks();
// [no-equivalent: declaration; definition in source section]
//|
//|     static void on_partial_data_fetched(tr_web::FetchResponse const& web_response);
// [no-equivalent: declaration; definition in source section]
//|     void on_data_received(size_t n_bytes);
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_webseed_impl* const webseed_;
// [no-equivalent: field; see struct tr_webseed_task below]
//|     tr_session* const session_;
// [no-equivalent: field; see struct tr_webseed_task below]
//|     uint64_t const end_byte_;
// [no-equivalent: field; see struct tr_webseed_task below]
//|
//|     // the current position in the task; i.e., the next block to save
//|     tr_block_info::Location loc_;
// [no-equivalent: field; see struct tr_webseed_task below]
//|
//|     libtransmission::StackBuffer<tr_block_info::BlockSize, std::byte, std::ratio<5, 1>> content_;
// [no-equivalent: field; see struct tr_webseed_task below]
//| };
#[repr(C)]
struct tr_webseed_task {
    pub dead: bool,
    pub blocks: tr_block_span_t,
    webseed_: *mut tr_webseed_impl,
    session_: *mut tr_session,
    end_byte_: u64,
    loc_: tr_block_info__Location,
    // [gap: std::ratio<5,1> growth factor, see tr_buffer.001]
    content_: StackBuffer<{ tr_block_info::BlockSize as usize }, u8>,
}
//|
//| /**
//|  * Manages how many web tasks should be running at a time.
//|  *
//|  * - When all is well, allow multiple tasks running in parallel.
//|  * - If we get an error, throttle down to only one at a time
//|  *   until we get piece data.
//|  * - If we have too many errors in a row, put the peer in timeout
//|  *   and don't allow _any_ connections for awhile.
//|  */
//| class ConnectionLimiter
//| {
//| public:
// [no-equivalent: access specifier]
//|     constexpr void task_started() noexcept
//|     {
impl ConnectionLimiter {
    pub fn task_started(&mut self) {
//|         ++n_tasks_;
        self.n_tasks_ = self.n_tasks_.wrapping_add(1);
//|     }
    }
}
//|
//|     void task_finished(bool success)
//|     {
impl ConnectionLimiter {
    pub fn task_finished(&mut self, success: bool) {
//|         if (!success)
//|         {
        if !success {
//|             task_failed();
            self.task_failed();
//|         }
        }
//|
//|         TR_ASSERT(n_tasks_ > 0);
        TR_ASSERT!(self.n_tasks_ > 0);
//|         --n_tasks_;
        self.n_tasks_ = self.n_tasks_.wrapping_sub(1);
//|     }
    }
}
//|
//|     constexpr void got_data() noexcept
//|     {
impl ConnectionLimiter {
    pub fn got_data(&mut self) {
//|         TR_ASSERT(n_tasks_ > 0);
        TR_ASSERT!(self.n_tasks_ > 0);
//|         n_consecutive_failures_ = 0;
        self.n_consecutive_failures_ = 0;
//|         paused_until_ = 0;
        self.paused_until_ = 0;
//|     }
    }
}
//|
//|     [[nodiscard]] size_t slots_available() const noexcept
//|     {
impl ConnectionLimiter {
    pub fn slots_available(&self) -> usize {
//|         if (is_paused())
//|         {
        if self.is_paused() {
//|             return 0;
            return 0;
//|         }
        }
//|
//|         auto const max = max_connections();
        let max = self.max_connections();
//|         if (n_tasks_ >= max)
//|         {
        if self.n_tasks_ >= max {
//|             return 0;
            return 0;
//|         }
        }
//|
//|         return max - n_tasks_;
        return max.wrapping_sub(self.n_tasks_);
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     [[nodiscard]] bool is_paused() const noexcept
//|     {
impl ConnectionLimiter {
    fn is_paused(&self) -> bool {
//|         return paused_until_ > tr_time();
        return self.paused_until_ > tr_time();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr size_t max_connections() const noexcept
//|     {
impl ConnectionLimiter {
    fn max_connections(&self) -> usize {
//|         return n_consecutive_failures_ > 0 ? 1 : MaxConnections;
        return if self.n_consecutive_failures_ > 0 { 1 } else { ConnectionLimiter::MaxConnections };
//|     }
    }
}
//|
//|     void task_failed()
//|     {
impl ConnectionLimiter {
    fn task_failed(&mut self) {
//|         TR_ASSERT(n_tasks_ > 0);
        TR_ASSERT!(self.n_tasks_ > 0);
//|
//|         if (++n_consecutive_failures_ >= MaxConsecutiveFailures)
//|         {
        self.n_consecutive_failures_ = self.n_consecutive_failures_.wrapping_add(1);
        if self.n_consecutive_failures_ >= ConnectionLimiter::MaxConsecutiveFailures {
//|             paused_until_ = tr_time() + TimeoutIntervalSecs;
            self.paused_until_ = tr_time() + ConnectionLimiter::TimeoutIntervalSecs;
//|         }
        }
//|     }
    }
}
//|
//|     static auto constexpr TimeoutIntervalSecs = time_t{ 120 };
impl ConnectionLimiter {
    const TimeoutIntervalSecs: i64 = 120;
}
//|     static auto constexpr MaxConnections = size_t{ 4 };
impl ConnectionLimiter {
    const MaxConnections: usize = 4;
}
//|     static auto constexpr MaxConsecutiveFailures = MaxConnections;
impl ConnectionLimiter {
    const MaxConsecutiveFailures: usize = ConnectionLimiter::MaxConnections;
}
//|
//|     size_t n_tasks_ = 0;
// [no-equivalent: field; see struct ConnectionLimiter below]
//|     size_t n_consecutive_failures_ = 0;
// [no-equivalent: field; see struct ConnectionLimiter below]
//|     time_t paused_until_ = 0;
// [no-equivalent: field; see struct ConnectionLimiter below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ConnectionLimiter {
    n_tasks_: usize,
    n_consecutive_failures_: usize,
    paused_until_: i64,
}
impl ConnectionLimiter {
    pub fn new() -> Self {
        Self {
            n_tasks_: 0,
            n_consecutive_failures_: 0,
            paused_until_: 0,
        }
    }
}
impl Default for ConnectionLimiter {
    fn default() -> Self {
        Self::new()
    }
}
//|
//| class tr_webseed_impl final : public tr_webseed
//| {
//| public:
// [no-equivalent: access specifier]
//|     struct RequestLimit
//|     {
//|         // How many spans those blocks could be in.
//|         // This is for webseeds, which make parallel requests.
//|         size_t max_spans = 0;
// [no-equivalent: field; see struct tr_webseed_impl__RequestLimit below]
//|
//|         // How many blocks we could request.
//|         size_t max_blocks = 0;
// [no-equivalent: field; see struct tr_webseed_impl__RequestLimit below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_webseed_impl__RequestLimit {
    pub max_spans: usize,
    pub max_blocks: usize,
}
impl tr_webseed_impl__RequestLimit {
    pub fn new() -> Self {
        Self {
            max_spans: 0,
            max_blocks: 0,
        }
    }
}
impl Default for tr_webseed_impl__RequestLimit {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     tr_webseed_impl(tr_torrent& tor_in, std::string_view url, tr_peer_callback_webseed callback_in, void* callback_data_in)
//|         : tr_webseed{ tor_in }
//|         , tor{ tor_in }
//|         , base_url{ url }
//|         , idle_timer_{ session->timerMaker().create([this]() { on_idle(); }) }
//|         , have_{ tor_in.piece_count() }
//|         , bandwidth_{ &tor_in.bandwidth() }
//|         , callback_{ callback_in }
//|         , callback_data_{ callback_data_in }
//|     {
impl tr_webseed_impl {
    pub fn new(
        tor_in: *mut tr_torrent,
        url: &[u8],
        callback_in: tr_peer_callback_webseed,
        callback_data_in: *mut c_void,
    ) -> Box<Self> {
        // [deviation: webseed.012] raw torrent pointer; every field initialises through it (no &mut reborrow kept across the raw copy, NW-B8)
        let this_ptr: *mut Self = Box::into_raw(Box::new(Self {
            // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
            base: tr_webseed::new(unsafe { &mut *tor_in }),
            tor: tor_in,
            // [deviation: webseed.006]
            base_url_c_str: shim::c_str(url),
            base_url: url.to_vec(),
            connection_limiter: ConnectionLimiter::new(),
            tasks: BTreeSet::new(),
            idle_timer_: None,
            // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
            have_: tr_bitfield::new(unsafe { (*tor_in).piece_count() } as usize),
            // SAFETY: raw receiver from the caller; the object is live for the call (see deviation row)
            bandwidth_: tr_bandwidth::new_shared(Some(unsafe { (*tor_in).bandwidth__2() }), false),
            callback_: callback_in,
            callback_data_: callback_data_in,
            is_banned_: false,
        }));
        // SAFETY: this_ptr is the object under construction (D-046); it is turned back into a Box below
        let idle_timer = unsafe {
            (*(*this_ptr).base.base.session)
                .timerMaker()
                .create__2(Box::new(move || {
                    // SAFETY: the timer is owned by this object and dies with it, so this_ptr is valid when it fires
                    unsafe { tr_webseed_impl::on_idle(this_ptr) };
                }))
        };
        // SAFETY: this_ptr is still the object under construction, as above
        unsafe {
            (*this_ptr).idle_timer_ = idle_timer;
        }
//|         have_.set_has_all();
        // SAFETY: this_ptr is still the object under construction, as above
        unsafe { (*this_ptr).have_.set_has_all() };
//|         idle_timer_->start_repeating(IdleTimerInterval);
        // SAFETY: idle_timer_ was set just above
        unsafe {
            (*this_ptr)
                .idle_timer_
                .as_mut()
                .unwrap()
                .start_repeating(milliseconds::from(Self::IdleTimerInterval))
        };
//|     }
        // SAFETY: this_ptr came from Box::into_raw above and becomes the returned Box, exactly once
        unsafe { Box::from_raw(this_ptr) }
    }
}
//|
//|     tr_webseed_impl(tr_webseed_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_webseed_impl(tr_webseed_impl const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_webseed_impl& operator=(tr_webseed_impl&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_webseed_impl& operator=(tr_webseed_impl const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_webseed_impl() override
//|     {
impl Drop for tr_webseed_impl {
    fn drop(&mut self) {
//|         stop();
        self.stop();
//|     }
    }
}
//|
//|     [[nodiscard]] Speed get_piece_speed(uint64_t now, tr_direction dir) const override
//|     {
impl tr_webseed_impl {
    pub fn get_piece_speed(&self, now: u64, dir: tr_direction) -> tr_peer__Speed {
//|         return dir == TR_DOWN ? bandwidth_.get_piece_speed(now, dir) : Speed{};
        return if dir == TR_DOWN { self.bandwidth_.get_piece_speed(now, dir) } else { tr_peer__Speed::new() };
//|     }
    }
}
//|
//|     [[nodiscard]] tr_webseed_view get_view() const override
//|     {
impl tr_webseed_impl {
    pub fn get_view(&self) -> tr_webseed_view {
//|         auto const is_downloading = !std::empty(tasks);
        let is_downloading = !self.tasks.is_empty();
//|         auto const speed = get_piece_speed(tr_time_msec(), TR_DOWN);
        let speed = self.get_piece_speed(tr_time_msec(), TR_DOWN);
//|         return { base_url.c_str(), is_downloading, speed.base_quantity() };
        return tr_webseed_view {
            // [deviation: webseed.006]
            url: self.base_url_c_str.as_ptr(),
            is_downloading,
            download_bytes_per_second: speed.base_quantity(),
        };
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 size_t active_req_count(tr_direction dir) const noexcept override
//|     {
impl tr_webseed_impl {
    pub fn active_req_count(&self, dir: tr_direction) -> usize {
//|         if (dir == TR_CLIENT_TO_PEER) // blocks we've requested
//|         {
        if dir == TR_CLIENT_TO_PEER {
//|             return active_requests.count();
            return self.base.base.active_requests.count();
//|         }
        }
//|
//|         // webseed will never request blocks from us
//|         return {};
        return 0;
//|     }
    }
}
//|
//|     [[nodiscard]] std::string display_name() const override
//|     {
impl tr_webseed_impl {
    pub fn display_name(&self) -> Vec<u8> {
//|         if (auto const parsed = tr_urlParse(base_url))
//|         {
        {
            let parsed = tr_urlParse(&self.base_url);
            if parsed.is_some() {
//|             return fmt::format("{:s}:{:d}", parsed->host, parsed->port);
                // [deviation: webseed.001]
                // SAFETY: parsed.host points into base_url, which outlives this call, as upstream
                let host: &[u8] = unsafe { &*parsed.as_ref().unwrap().host };
                return bformat!("{}:{}", shim::B(host), parsed.as_ref().unwrap().port);
//|         }
            }
        }
//|
//|         return base_url;
        return self.base_url.clone();
//|     }
    }
}
//|
//|     [[nodiscard]] tr_bitfield const& has() const noexcept override
//|     {
impl tr_webseed_impl {
    pub fn has(&self) -> &tr_bitfield {
//|         return have_;
        return &self.have_;
//|     }
    }
}
//|
//|     void stop()
//|     {
impl tr_webseed_impl {
    pub fn stop(&mut self) {
//|         idle_timer_->stop();
        self.idle_timer_.as_mut().unwrap().stop();
//|
//|         // flag all the pending tasks as dead
//|         std::for_each(std::begin(tasks), std::end(tasks), [](auto* task) { task->dead = true; });
        self.tasks.iter().for_each(|task| {
            // SAFETY: every task in the set is alive until it is erased or deleted, as upstream
            unsafe { (**task).dead = true };
        });
//|         tasks.clear();
        self.tasks.clear();
//|     }
    }
}
//|
//|     void ban() override
//|     {
impl tr_webseed_impl {
    pub fn ban(&mut self) {
//|         is_banned_ = true;
        self.is_banned_ = true;
//|         stop();
        self.stop();
//|     }
    }
}
//|
//|     void got_piece_data(uint32_t n_bytes)
//|     {
impl tr_webseed_impl {
    // [deviation: webseed.007]
    // SAFETY: callers pass a pointer to a live object; only field place expressions are used and no `&mut` to the whole object is live across publish, whose callback can reach this object through another pointer (D-075(e))
    pub unsafe fn got_piece_data(this: *mut Self, n_bytes: u32) {
//|         auto const now = tr_time_msec();
        let now = tr_time_msec();
//|         bandwidth_.notify_bandwidth_consumed(TR_DOWN, n_bytes, false, now);
        // SAFETY: `this` points to a live object (see the function note)
        unsafe { (*this).bandwidth_.notify_bandwidth_consumed(TR_DOWN, n_bytes as usize, false, now) };
//|         bandwidth_.notify_bandwidth_consumed(TR_DOWN, n_bytes, true, now);
        // SAFETY: `this` points to a live object (see the function note)
        unsafe { (*this).bandwidth_.notify_bandwidth_consumed(TR_DOWN, n_bytes as usize, true, now) };
//|         publish(tr_peer_event::GotPieceData(n_bytes));
        // SAFETY: `this` points to a live object (see the function note)
        unsafe { tr_webseed_impl::publish(this, &tr_peer_event::GotPieceData(n_bytes)) };
//|         connection_limiter.got_data();
        // SAFETY: `this` points to a live object (see the function note)
        unsafe { (*this).connection_limiter.got_data() };
//|     }
    }
}
//|
//|     void on_rejection(tr_block_span_t block_span)
//|     {
impl tr_webseed_impl {
    // [deviation: webseed.007]
    // SAFETY: callers pass a pointer to a live object; only field place expressions are used and no `&mut` to the whole object is live across publish, whose callback can reach this object through another pointer (D-075(e))
    pub unsafe fn on_rejection(this: *mut Self, block_span: tr_block_span_t) {
        // SAFETY: `this` points to a live object (see the function note); tor outlives the webseed, as upstream
        let tor: *mut tr_torrent = unsafe { (*this).tor };
//|         for (auto block = block_span.begin; block < block_span.end; ++block)
//|         {
        {
            let mut block = block_span.begin;
            while block < block_span.end {
//|             if (active_requests.test(block))
//|             {
                // SAFETY: `this` points to a live object (see the function note)
                if unsafe { (*this).base.base.active_requests.test(block as usize) } {
//|                 publish(tr_peer_event::GotRejected(tor.block_info(), block));
                    // SAFETY: `this` and tor are alive (see the function note); the event is built before publish runs, and no reference to either is held across it
                    unsafe { tr_webseed_impl::publish(this, &tr_peer_event::GotRejected((*tor).block_info(), block)) };
//|             }
                }
//|         }
                block = block.wrapping_add(1);
            }
        }
//|         active_requests.unset_span(block_span.begin, block_span.end);
        // SAFETY: `this` points to a live object (see the function note)
        unsafe { (*this).base.base.active_requests.unset_span(block_span.begin as usize, block_span.end as usize) };
//|     }
    }
}
//|
//|     void request_blocks(tr_block_span_t const* block_spans, size_t n_spans) override
//|     {
impl tr_webseed_impl {
    // [deviation: webseed.007]
    // SAFETY: callers pass a pointer to a live object; only field place expressions are used and no `&mut` to the whole object is live across the task's request or publish, which can reach this object through another pointer (D-075(e))
    pub unsafe fn request_blocks(this: *mut Self, block_spans: &[tr_block_span_t]) {
        // SAFETY: `this` points to a live object (see the function note); tor outlives the webseed, as upstream
        let tor: *mut tr_torrent = unsafe { (*this).tor };
//|         if (is_banned_ || !tor.is_running() || tor.is_done())
//|         {
        // SAFETY: `this` and tor are alive (see the function note)
        if unsafe { (*this).is_banned_ || !(*tor).is_running() || (*tor).is_done() } {
//|             return;
            return;
//|         }
        }
//|
//|         for (auto const *span = block_spans, *end = span + n_spans; span != end; ++span)
//|         {
        {
            for span in block_spans.iter() {
                let span_val: tr_block_span_t = *span;
//|             auto* const task = new tr_webseed_task{ tor, this, *span };
                // SAFETY: tor is alive (see the function note); the task only reads it during construction
                let task: *mut tr_webseed_task = Box::into_raw(Box::new(tr_webseed_task::new(unsafe { &*tor }, this, span_val)));
//|             tasks.insert(task);
                // SAFETY: `this` points to a live object (see the function note)
                unsafe { (*this).tasks.insert(task) };
//|             task->request_next_chunk();
                // SAFETY: task was allocated above and stays alive until it is erased and deleted
                unsafe { tr_webseed_task::request_next_chunk(task) };
//|
//|             active_requests.set_span(span->begin, span->end);
                // SAFETY: `this` points to a live object (see the function note)
                unsafe { (*this).base.base.active_requests.set_span(span_val.begin as usize, span_val.end as usize, true) };
//|             publish(tr_peer_event::SentRequest(tor.block_info(), *span));
                // SAFETY: `this` and tor are alive (see the function note); the event is built before publish runs, and no reference to either is held across it
                unsafe { tr_webseed_impl::publish(this, &tr_peer_event::SentRequest((*tor).block_info(), span_val)) };
//|         }
            }
        }
//|     }
    }
}
//|
//|     void on_idle()
//|     {
impl tr_webseed_impl {
    // [deviation: webseed.007]
    // SAFETY: callers pass a pointer to a live object; only field place expressions are used and no `&mut` to the whole object is live across request_blocks, which can reach this object through another pointer (D-075(e))
    pub unsafe fn on_idle(this: *mut Self) {
//|         if (is_banned_)
//|         {
        // SAFETY: `this` points to a live object (see the function note)
        if unsafe { (*this).is_banned_ } {
//|             return;
            return;
//|         }
        }
//|
//|         auto const [max_spans, max_blocks] = max_available_reqs();
        // SAFETY: `this` points to a live object (see the function note); the shared borrow ends with the call
        let tr_webseed_impl__RequestLimit { max_spans, max_blocks } = unsafe { (*this).max_available_reqs() };
//|         if (max_spans == 0 || max_blocks == 0)
//|         {
        if max_spans == 0 || max_blocks == 0 {
//|             return;
            return;
//|         }
        }
//|
//|         // Prefer to request large, contiguous chunks from webseeds.
//|         // The actual value of '64' is arbitrary here; we could probably
//|         // be smarter about this.
//|         auto spans = tr_peerMgrGetNextRequests(&tor, this, max_blocks);
        // [deviation: webseed.011]
        // SAFETY: `this` points to a live object (see the function note); tor is the torrent this webseed belongs to, as upstream; both go to peer-mgr as raw pointers (D-089 R1)
        let mut spans = unsafe { tr_peerMgrGetNextRequests((*this).tor, this as *const dyn crate::peer_common::tr_peer__virtual, max_blocks) };
//|         if (std::size(spans) > max_spans)
//|         {
        if spans.len() > max_spans {
//|             spans.resize(max_spans);
            spans.resize(max_spans, Default::default());
//|         }
        }
//|         request_blocks(std::data(spans), std::size(spans));
        // SAFETY: `this` points to a live object (see the function note); spans outlives the call
        unsafe { tr_webseed_impl::request_blocks(this, &spans) };
//|     }
    }
}
//|
//|     [[nodiscard]] RequestLimit max_available_reqs() const noexcept
//|     {
impl tr_webseed_impl {
    pub fn max_available_reqs(&self) -> tr_webseed_impl__RequestLimit {
//|         auto const n_slots = connection_limiter.slots_available();
        let n_slots = self.connection_limiter.slots_available();
//|         if (n_slots == 0)
//|         {
        if n_slots == 0 {
//|             return {};
            return tr_webseed_impl__RequestLimit::new();
//|         }
        }
//|
        // SAFETY: tor outlives the webseed, as upstream
        let tor: &tr_torrent = unsafe { &*self.tor };
//|         if (!tor.is_running() || tor.is_done())
//|         {
        if !tor.is_running() || tor.is_done() {
//|             return {};
            return tr_webseed_impl__RequestLimit::new();
//|         }
        }
//|
//|         // Prefer to request large, contiguous chunks from webseeds.
//|         // The actual value of '64' is arbitrary here;
//|         // we could probably be smarter about this.
//|         static auto constexpr PreferredBlocksPerTask = size_t{ 64 };
        const PreferredBlocksPerTask: usize = 64;
//|         return { n_slots, n_slots * PreferredBlocksPerTask };
        return tr_webseed_impl__RequestLimit {
            max_spans: n_slots,
            max_blocks: n_slots.wrapping_mul(PreferredBlocksPerTask),
        };
//|     }
    }
}
//|
//|     void publish(tr_peer_event const& peer_event)
//|     {
impl tr_webseed_impl {
    // [deviation: webseed.007]
    // SAFETY: callers pass a pointer to a live object; only field place expressions are used and no `&mut` to the whole object is live across the callback, which can reach this object through the peer pointer it receives (D-075(e))
    pub unsafe fn publish(this: *mut Self, peer_event: &tr_peer_event) {
//|         if (callback_ != nullptr)
//|         {
        // SAFETY: `this` points to a live object (see the function note)
        if unsafe { (*this).callback_.is_some() } {
//|             (*callback_)(this, peer_event, callback_data_);
            // SAFETY: `this` points to a live object (see the function note); the peer pointer is a raw place, no reference is created
            unsafe { ((*this).callback_.unwrap())(this as *mut (dyn crate::peer_common::tr_peer__virtual + 'static), peer_event, (*this).callback_data_) };
//|         }
        }
//|     }
    }
}
//|
//|     tr_torrent& tor;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|     std::string const base_url;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|
//|     ConnectionLimiter connection_limiter;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|     std::set<tr_webseed_task*> tasks;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|
//| private:
// [no-equivalent: access specifier]
//|     static auto constexpr IdleTimerInterval = 2s;
impl tr_webseed_impl {
    const IdleTimerInterval: seconds = seconds(2);
}
//|
//|     std::unique_ptr<libtransmission::Timer> const idle_timer_;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|
//|     tr_bitfield have_;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|
//|     tr_bandwidth bandwidth_;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|
//|     tr_peer_callback_webseed const callback_;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|     void* const callback_data_;
// [no-equivalent: field; see struct tr_webseed_impl below]
//|
//|     bool is_banned_ = false;
// [no-equivalent: field; see struct tr_webseed_impl below]
//| };
// [gap: drop order]
#[repr(C)]
struct tr_webseed_impl {
    pub base: tr_webseed,
    is_banned_: bool,
    callback_data_: *mut c_void,
    callback_: tr_peer_callback_webseed,
    bandwidth_: Box<tr_bandwidth>,
    have_: tr_bitfield,
    idle_timer_: Option<Box<dyn Timer>>,
    pub tasks: BTreeSet<*mut tr_webseed_task>,
    pub connection_limiter: ConnectionLimiter,
    // [deviation: webseed.006]
    base_url_c_str: shim::CStrTemp,
    pub base_url: Vec<u8>,
    pub tor: *mut tr_torrent,
}
impl tr_webseed__virtual for tr_webseed_impl {
    fn base(&self) -> &tr_webseed {
        &self.base
    }
    fn base_mut(&mut self) -> &mut tr_webseed {
        &mut self.base
    }
    fn get_view(&self) -> tr_webseed_view {
        tr_webseed_impl::get_view(self)
    }
}
impl tr_peer__virtual for tr_webseed_impl {
    fn base(&self) -> &tr_peer {
        &self.base.base
    }
    fn base_mut(&mut self) -> &mut tr_peer {
        &mut self.base.base
    }
    fn get_piece_speed(&self, now: u64, direction: tr_direction) -> tr_peer__Speed {
        tr_webseed_impl::get_piece_speed(self, now, direction)
    }
    fn display_name(&self) -> Vec<u8> {
        tr_webseed_impl::display_name(self)
    }
    fn has(&self) -> &tr_bitfield {
        tr_webseed_impl::has(self)
    }
    fn active_req_count(&self, dir: tr_direction) -> usize {
        tr_webseed_impl::active_req_count(self, dir)
    }
    fn request_blocks(&mut self, block_spans: &[tr_block_span_t]) {
        // SAFETY: self is a live object; see the note on request_blocks
        unsafe { tr_webseed_impl::request_blocks(self as *mut Self, block_spans) }
    }
    fn ban(&mut self) {
        tr_webseed_impl::ban(self)
    }
}

//|
//| // ---
//|
//| void tr_webseed_task::use_fetched_blocks()
//| {
impl tr_webseed_task {
    // [deviation: webseed.008]
    // SAFETY: callers pass a pointer to a live task; only field place expressions are used and no `&mut` to the task is live across the session-thread closure, which runs synchronously on the session thread and can reach the webseed and its tasks through other pointers (D-075(e))
    unsafe fn use_fetched_blocks(this: *mut Self) {
//|     auto const lock = session_->unique_lock();
        // [deviation: webseed.009]
        // SAFETY: `this` points to a live task (see the function note); `session_` is the live session raw pointer and outlives the task and every guard, as upstream; the mutex pointer is derived from that raw pointer (not from a reference), so the `&mut tr_session` calls below, made from the same raw pointer while the guard lives, do not invalidate it (D-080, D-081)
        let lock = unsafe { tr_session::unique_lock((*this).session_) };
//|
//|     auto const& tor = webseed_->tor;
        // SAFETY: `this` points to a live task (see the function note); webseed_ is alive while its tasks are, as upstream
        let tor: *mut tr_torrent = unsafe { (*(*this).webseed_).tor };
//|
//|     for (;;)
//|     {
        loop {
//|         auto const block_size = tor.block_size(loc_.block);
            // SAFETY: `this` and tor are alive (see the function note)
            let block_size = unsafe { (*tor).block_size((*this).loc_.block) };
//|         if (std::size(content_) < block_size)
//|         {
            // SAFETY: `this` points to a live task (see the function note)
            if unsafe { (*this).content_.size() } < block_size as usize {
//|             break;
                break;
//|         }
            }
//|
//|         if (tor.has_block(loc_.block))
//|         {
            // SAFETY: `this` and tor are alive (see the function note)
            if unsafe { (*tor).has_block((*this).loc_.block) } {
//|             content_.drain(block_size);
                // SAFETY: `this` points to a live task (see the function note)
                unsafe { (*this).content_.drain(block_size as usize) };
//|         }
            }
//|         else
//|         {
            else {
//|             auto block_buf = new Cache::BlockData(block_size);
                // small::max_size_vector throws std::length_error above its maximum (R5.2)
                assert!(block_size as usize <= tr_block_info::BlockSize as usize, "make_size: max_size exceeded in small_vector");
                // [deviation: webseed.002]
                let block_buf: *mut Cache__BlockData = Box::into_raw(Box::new(vec![0u8; block_size as usize]));
//|             content_.to_buf(std::data(*block_buf), std::size(*block_buf));
                // SAFETY: `this` points to a live task (see the function note); block_buf was allocated just above and is released only by the session-thread closure below
                unsafe {
                    (*this).content_.to_slice((*block_buf).as_mut_slice())
                };
//|             session_->run_in_session_thread(
//|                 [session = session_, tor_id = tor.id(), block = loc_.block, block_buf, webseed = webseed_]()
//|                 {
                // SAFETY: `this` and tor are alive (see the function note)
                let session = unsafe { (*this).session_ };
                // SAFETY: tor is alive (see the function note)
                let tor_id = unsafe { (*tor).id() };
                // SAFETY: `this` points to a live task (see the function note)
                let block = unsafe { (*this).loc_.block };
                // SAFETY: `this` points to a live task (see the function note)
                let webseed = unsafe { (*this).webseed_ };
                // session outlives the tasks its thread runs; block_buf is an owned leaked box handed over to that thread; webseed is reached there only after tor_id is found live, as upstream
                let captured = (SessionPtr::new(session), tor_id, block, shim::SendPtr::new(block_buf), shim::SendPtr::new(webseed));
                // SAFETY: session_ outlives the tasks that run on its thread, as upstream; the session is reached through its raw pointer and the guard `lock` holds no borrow of it (D-080), so no reference to the session outlives the call
                unsafe {
                    tr_session::run_in_session_thread(session, move || {
                        let (session, tor_id, block, block_buf, webseed) = captured;
                        let (session, block_buf, webseed) = (session.get(), block_buf.get(), webseed.get());
//|                     auto data = std::unique_ptr<Cache::BlockData>{ block_buf };
                        // SAFETY: block_buf came from Box::into_raw and is released exactly once, here
                        let data = Some(unsafe { Box::from_raw(block_buf) });
//|                     if (auto const* const torrent = tr_torrentFindFromId(session, tor_id); torrent != nullptr)
//|                     {
                        // SAFETY: the session, the torrent it returns and the webseed are alive on the session thread, as upstream
                        // BUG-13: the lookup returns `Option<&mut tr_torrent>`; the pointer is kept because the torrent is reached again below through the session (cache, publish).
                        let torrent: *mut tr_torrent = unsafe { tr_torrentFindFromId(&*session, tor_id) }.map_or(std::ptr::null_mut(), |t| t as *mut tr_torrent);

                        if !torrent.is_null() {
//|                         webseed->active_requests.unset(block);
                            // SAFETY: the session, the webseed and the torrent are alive on the session thread, as upstream
                            unsafe {
                                (*webseed).base.base.active_requests.unset(block as usize);
//|                         session->cache->write_block(tor_id, block, std::move(data));
                                (*session).cache.as_mut().unwrap().write_block_in(&(*session).torrents_, tor_id, block, data);
//|                         webseed->publish(tr_peer_event::GotBlock(torrent->block_info(), block));
                                tr_webseed_impl::publish(webseed, &tr_peer_event::GotBlock((*torrent).block_info(), block));
                            }
//|                     }
                        }
//|                 });
                    }, ())
                };
//|         }
            }
//|
//|         loc_ = tor.byte_loc(loc_.byte + block_size);
            // SAFETY: `this` and tor are alive (see the function note)
            unsafe { (*this).loc_ = (*tor).byte_loc((*this).loc_.byte.wrapping_add(block_size as u64)) };
//|
//|         TR_ASSERT(loc_.byte <= end_byte_);
            // SAFETY: `this` points to a live task (see the function note)
            let loc_byte_le_end = unsafe { (*this).loc_.byte <= (*this).end_byte_ };
            TR_ASSERT!(loc_byte_le_end);
//|         TR_ASSERT(loc_.byte == end_byte_ || loc_.block_offset == 0);
            // SAFETY: `this` points to a live task (see the function note)
            let loc_at_end_or_block_start = unsafe { (*this).loc_.byte == (*this).end_byte_ || (*this).loc_.block_offset == 0 };
            TR_ASSERT!(loc_at_end_or_block_start);
//|     }
        }
//| }
    }
}
//|
//| // ---
//|
//| void tr_webseed_task::on_data_received(size_t const n_bytes)
//| {
impl tr_webseed_task {
    // [deviation: webseed.008]
    // SAFETY: callers pass a pointer to a live task; only field place expressions are used and no `&mut` to the task is live across got_piece_data, whose callback can reach the webseed and its tasks through other pointers (D-075(e))
    unsafe fn on_data_received(this: *mut Self, n_bytes: usize) {
//|     if (n_bytes == 0 || dead)
//|     {
        // SAFETY: `this` points to a live task (see the function note)
        if n_bytes == 0 || unsafe { (*this).dead } {
//|         return;
            return;
//|     }
        }
//|
//|     auto const lock = session_->unique_lock();
        // [deviation: webseed.010]
        // SAFETY: `this` points to a live task (see the function note); `session_` is the live session raw pointer and outlives the task and every guard, as upstream; the mutex pointer is derived from that raw pointer (not from a reference), so the `&mut tr_session` calls below, made from the same raw pointer while the guard lives, do not invalidate it (D-080, D-081)
        let lock = unsafe { tr_session::unique_lock((*this).session_) };
//|     webseed_->got_piece_data(n_bytes);
        // SAFETY: `this` points to a live task (see the function note); webseed_ is alive while its tasks are, as upstream
        unsafe { tr_webseed_impl::got_piece_data((*this).webseed_, n_bytes as u32) };
//| }
    }
}
//|
//| void tr_webseed_task::on_partial_data_fetched(tr_web::FetchResponse const& web_response)
//| {
impl tr_webseed_task {
    // The task and the webseed are reached through raw pointers with field place expressions only, so no `&mut` to either is live across use_fetched_blocks, on_rejection, request_next_chunk or on_idle, which re-enter them (D-070..D-072).
    fn on_partial_data_fetched(task: *mut tr_webseed_task, web_response: &tr_web__FetchResponse) {
//|     auto const& [status, body, primary_ip, did_connect, did_timeout, vtask] = web_response;
        let tr_web__FetchResponse { status, body, .. } = web_response;
//|     auto const success = status == 206;
        let success = *status == 206;
//|
//|     auto* const task = static_cast<tr_webseed_task*>(vtask);
        // the task pointer is captured by the fetch closure
//|
//|     if (task->dead)
//|     {
        // SAFETY: task is the live task passed as user data; it is deleted only in this callback, and no reference to it is held
        if unsafe { (*task).dead } {
//|         delete task;
            // SAFETY: task came from Box::into_raw in request_blocks and is released exactly once, here
            drop(unsafe { Box::from_raw(task) });
//|         return;
            return;
//|     }
        }
//|
//|     auto* const webseed = task->webseed_;
        // SAFETY: task is live (see above)
        let webseed: *mut tr_webseed_impl = unsafe { (*task).webseed_ };
//|     webseed->connection_limiter.task_finished(success);
        // SAFETY: webseed_ is alive while its tasks are, as upstream; the borrow of the limiter ends with the call
        unsafe { (*webseed).connection_limiter.task_finished(success) };
//|
//|     if (!success)
//|     {
        if !success {
//|         webseed->on_rejection({ task->loc_.block, task->blocks.end });
            // SAFETY: webseed and task are live (see above)
            unsafe { tr_webseed_impl::on_rejection(webseed, tr_block_span_t { begin: (*task).loc_.block, end: (*task).blocks.end }) };
//|         webseed->tasks.erase(task);
            // SAFETY: webseed is live (see above)
            unsafe { (*webseed).tasks.remove(&task) };
//|         delete task;
            // SAFETY: task came from Box::into_raw and is released exactly once, here
            drop(unsafe { Box::from_raw(task) });
//|         return;
            return;
//|     }
        }
//|
//|     task->content_.add(std::data(body), std::size(body));
        // SAFETY: task is live (see above)
        unsafe { (*task).content_.add_slice(body) };
//|     task->use_fetched_blocks();
        // SAFETY: task is live (see above)
        unsafe { tr_webseed_task::use_fetched_blocks(task) };
//|
//|     if (task->loc_.byte < task->end_byte_)
//|     {
        // SAFETY: task is live (see above)
        if unsafe { (*task).loc_.byte < (*task).end_byte_ } {
//|         // Request finished successfully but there's still data missing.
//|         // That means we've reached the end of a file and need to request
//|         // the next one
//|         task->request_next_chunk();
            // SAFETY: task is live (see above)
            unsafe { tr_webseed_task::request_next_chunk(task) };
//|         return;
            return;
//|     }
        }
//|
//|     TR_ASSERT(std::empty(task->content_));
        // SAFETY: task is live (see above)
        let content_empty = unsafe { (*task).content_.empty() };
        TR_ASSERT!(content_empty);
//|     TR_ASSERT(task->loc_.byte == task->end_byte_);
        // SAFETY: task is live (see above)
        let loc_at_end = unsafe { (*task).loc_.byte == (*task).end_byte_ };
        TR_ASSERT!(loc_at_end);
//|     webseed->tasks.erase(task);
        // SAFETY: webseed is live (see above)
        unsafe { (*webseed).tasks.remove(&task) };
//|     delete task;
        // SAFETY: task came from Box::into_raw and is released exactly once, here
        drop(unsafe { Box::from_raw(task) });
//|
//|     webseed->on_idle();
        // SAFETY: webseed is live (see above); the task is gone but was not needed again
        unsafe { tr_webseed_impl::on_idle(webseed) };
//| }
    }
}
//|
//| template<typename OutputIt>
//| void makeUrl(tr_webseed_impl const* const webseed, std::string_view name, OutputIt out)
//| {
fn makeUrl<OutputIt: shim::OutputIt<u8>>(webseed: &tr_webseed_impl, name: &[u8], mut out: OutputIt) {
//|     auto const& url = webseed->base_url;
    let url = &webseed.base_url;
//|
//|     out = std::copy(std::begin(url), std::end(url), out);
    // [deviation: webseed.004]
    // SAFETY: out is a back-insert iterator over a live buffer, as upstream
    out = unsafe { shim::copy(url.as_slice(), out) };
//|
//|     if (tr_strv_ends_with(url, "/"sv) && !std::empty(name))
//|     {
    if tr_strv_ends_with(url, sv!("/")) && !name.is_empty() {
//|         tr_urlPercentEncode(out, name, false);
        // SAFETY: out is a back-insert iterator over a live buffer, as upstream
        unsafe { tr_urlPercentEncode(out, name, false) };
//|     }
    }
//| }
}
//|
//| void tr_webseed_task::request_next_chunk()
//| {
impl tr_webseed_task {
    // [deviation: webseed.008]
    // SAFETY: callers pass a pointer to a live task; only field place expressions are used and the pointer, not a `&mut`, is what the fetch stores as user data and the data-received closure captures (D-070)
    pub unsafe fn request_next_chunk(this: *mut Self) {
//|     auto const& tor = webseed_->tor;
        // SAFETY: `this` points to a live task (see the function note); webseed_ is alive while its tasks are, as upstream
        let tor: *mut tr_torrent = unsafe { (*(*this).webseed_).tor };
//|
//|     auto const downloaded_loc = tor.byte_loc(loc_.byte + std::size(content_));
        // SAFETY: `this` and tor are alive (see the function note)
        let downloaded_loc = unsafe { (*tor).byte_loc((*this).loc_.byte.wrapping_add((*this).content_.size() as u64)) };
//|
//|     auto const [file_index, file_offset] = tor.file_offset(downloaded_loc);
        // SAFETY: tor is alive (see the function note)
        let crate::file_piece_map::tr_file_piece_map__file_offset_t { index: file_index, offset: file_offset } = unsafe { (*tor).file_offset(downloaded_loc) };
//|     auto const left_in_file = tor.file_size(file_index) - file_offset;
        // SAFETY: tor is alive (see the function note)
        let left_in_file = unsafe { (*tor).file_size(file_index) }.wrapping_sub(file_offset);
//|     auto const left_in_task = end_byte_ - downloaded_loc.byte;
        // SAFETY: `this` points to a live task (see the function note)
        let left_in_task = unsafe { (*this).end_byte_ }.wrapping_sub(downloaded_loc.byte);
//|     auto const this_chunk = std::min(left_in_file, left_in_task);
        let this_chunk = std::cmp::min(left_in_file, left_in_task);
//|     TR_ASSERT(this_chunk > 0U);
        TR_ASSERT!(this_chunk > 0);
//|
//|     webseed_->connection_limiter.task_started();
        // SAFETY: `this` points to a live task (see the function note); webseed_ is alive while its tasks are, as upstream
        unsafe { (*(*this).webseed_).connection_limiter.task_started() };
//|
//|     auto url = tr_urlbuf{};
        let mut url = tr_urlbuf::new();
//|     makeUrl(webseed_, tor.file_subpath(file_index), std::back_inserter(url));
        // SAFETY: `this` and tor are alive (see the function note); webseed_ is alive while its tasks are, as upstream
        makeUrl(unsafe { &*(*this).webseed_ }, unsafe { (*tor).file_subpath(file_index) }, shim::back_inserter(&mut url));
//|     auto options = tr_web::FetchOptions{ url.sv(), on_partial_data_fetched, this };
        let mut options = tr_web__FetchOptions::with_closure(
            url.sv(),
            { let this = shim::SendPtr::new(this); move |r: &tr_web__FetchResponse| tr_webseed_task::on_partial_data_fetched(this.get(), r) },
            tr_web__FetchOptions::DefaultTimeoutSecs,
        );
//|     options.range.emplace(file_offset, file_offset + this_chunk - 1);
        options.range = Some((file_offset, file_offset.wrapping_add(this_chunk).wrapping_sub(1)));
//|     options.speed_limit_tag = tor.id();
        // SAFETY: tor is alive (see the function note)
        options.speed_limit_tag = Some(unsafe { (*tor).id() });
//|     options.on_data_received = [this](size_t const n_bytes)
//|     {
        options.on_data_received = Some(Box::new(move |n_bytes: usize| {
//|         on_data_received(n_bytes);
            // SAFETY: the task stays alive while its fetch is pending, as upstream
            unsafe { tr_webseed_task::on_data_received(this, n_bytes) };
//|     };
        }));
//|     tor.session->fetch(std::move(options));
        // SAFETY: tor is alive (see the function note); the session outlives the torrent, as upstream; raw receiver, no `&mut tr_session` held (D-115(a1))
        unsafe { tr_session::fetch((*tor).session, options) };
//| }
    }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| std::unique_ptr<tr_webseed> tr_webseed::create(
//|     tr_torrent& torrent,
//|     std::string_view url,
//|     tr_peer_callback_webseed callback,
//|     void* callback_data)
//| {
impl tr_webseed {
    pub fn create(
        torrent: *mut tr_torrent,
        url: &[u8],
        callback: tr_peer_callback_webseed,
        callback_data: *mut c_void,
    ) -> Option<Box<dyn tr_webseed__virtual>> {
//|     return std::make_unique<tr_webseed_impl>(torrent, url, callback, callback_data);
        return Some(tr_webseed_impl::new(torrent, url, callback, callback_data) as Box<dyn tr_webseed__virtual>);
//| }
    }
}
