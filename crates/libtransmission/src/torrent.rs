#![deny(clippy::not_unsafe_ptr_arg_deref)] // [deviation: torrent.591] BUG-13: no public fn dereferences a raw pointer argument
use crate::*;
//@ upstream: libtransmission/torrent.h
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
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdint> // uint64_t, uint16_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::torrent_queue::*;
use crate::transmission::*;
use std::collections::BTreeMap;
use std::ffi::{c_char, c_void};
//|
//| #include "libtransmission/announce-list.h"
use crate::announce_list::*;
//| #include "libtransmission/bandwidth.h"
use crate::bandwidth::*;
//| #include "libtransmission/bitfield.h"
use crate::bitfield::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/completion.h"
use crate::completion::*;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/file-piece-map.h"
use crate::file_piece_map::*;
//| #include "libtransmission/interned-string.h"
use crate::interned_string::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/observable.h"
use crate::observable::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/torrent-files.h"
use crate::torrent_files::*;
//| #include "libtransmission/torrent-magnet.h"
use crate::torrent_magnet::*;
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/verify.h"
use crate::verify::*;
//|
//| struct tr_ctor;
// [no-equivalent: forward declaration]
//| class tr_swarm;
// [no-equivalent: forward declaration]
//| struct tr_error;
// [no-equivalent: forward declaration]
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//| struct tr_torrent_announcer;
// [no-equivalent: forward declaration]
//|
//| // --- Package-visible
//|
//| void tr_torrentFreeInSessionThread(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| void tr_torrentChangeMyPort(tr_torrent* tor);
// [no-equivalent: declaration; definition in source section]
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class RenameTest_multifileTorrent_Test;
// [no-equivalent: forward declaration]
//| class RenameTest_singleFilenameTorrent_Test;
// [no-equivalent: forward declaration]
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]
//|
//| /** @brief Torrent object */
//| struct tr_torrent
//| {
//|     using Speed = libtransmission::Values::Speed;
// [no-equivalent: alias unused; Speed is used directly]
//|
//|     class ResumeHelper
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         void load_checked_pieces(tr_bitfield const& checked, time_t const* mtimes /*file_count()*/);
// [no-equivalent: declaration; definition in source section]
//|         void load_blocks(tr_bitfield blocks);
// [no-equivalent: declaration; definition in source section]
//|         void load_date_added(time_t when) noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void load_date_done(time_t when) noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void load_download_dir(std::string_view dir) noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void load_incomplete_dir(std::string_view dir) noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void load_seconds_downloading_before_current_start(time_t when) noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void load_seconds_seeding_before_current_start(time_t when) noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void load_start_when_stable(bool val) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|         [[nodiscard]] tr_bitfield const& blocks() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] tr_bitfield const& checked_pieces() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] std::vector<time_t> const& file_mtimes() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] time_t date_active() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] time_t date_added() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] time_t date_done() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] time_t seconds_downloading(time_t now) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] time_t seconds_seeding(time_t now) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] bool start_when_stable() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         friend class libtransmission::test::RenameTest_multifileTorrent_Test;
// [no-equivalent: friend]
//|         friend class libtransmission::test::RenameTest_singleFilenameTorrent_Test;
// [no-equivalent: friend]
//|         friend struct tr_torrent;
// [no-equivalent: friend]
//|
//|         explicit ResumeHelper(tr_torrent& tor)
//|             : tor_{ tor }
//|         {
impl<'a> tr_torrent__ResumeHelper<'a> {
    pub(crate) fn new(tor: &'a mut tr_torrent) -> Self {
        let mut this = Self { tor_: tor };
        //|         }
        this
    }
}
//|
//|         tr_torrent& tor_;
// [no-equivalent: field; see struct tr_torrent__ResumeHelper below]
//|     };
pub struct tr_torrent__ResumeHelper<'a> {
    tor_: &'a mut tr_torrent,
}
//|
//|     class CumulativeCount
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         [[nodiscard]] constexpr auto start_new_session() noexcept
//|         {
impl tr_torrent__CumulativeCount {
    pub fn start_new_session(&mut self) {
        //|             prev_ += cur_;
        self.prev_ = self.prev_.wrapping_add(self.cur_);
        //|             cur_ = {};
        self.cur_ = 0;
        //|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto during_this_session() const noexcept
//|         {
impl tr_torrent__CumulativeCount {
    pub fn during_this_session(&self) -> u64 {
        //|             return cur_;
        return self.cur_;
        //|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto ever() const noexcept
//|         {
impl tr_torrent__CumulativeCount {
    pub fn ever(&self) -> u64 {
        //|             return cur_ + prev_;
        return self.cur_.wrapping_add(self.prev_);
        //|         }
    }
}
//|
//|         constexpr auto& operator+=(uint64_t count) noexcept
//|         {
impl tr_torrent__CumulativeCount {
    pub fn operator_add_assign(&mut self, count: u64) -> &mut Self {
        //|             cur_ += count;
        self.cur_ = self.cur_.wrapping_add(count);
        //|             return *this;
        return self;
        //|         }
    }
}
//|
//|         constexpr void reduce(uint64_t count) // subtract w/underflow guard
//|         {
impl tr_torrent__CumulativeCount {
    pub fn reduce(&mut self, count: u64) {
        //|             cur_ = cur_ >= count ? cur_ - count : 0U;
        self.cur_ = self.cur_.saturating_sub(count);
        //|         }
    }
}
//|
//|         constexpr void set_prev(uint64_t count) noexcept
//|         {
impl tr_torrent__CumulativeCount {
    pub fn set_prev(&mut self, count: u64) {
        //|             prev_ = count;
        self.prev_ = count;
        //|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         uint64_t prev_ = {};
// [no-equivalent: field; see struct tr_torrent__CumulativeCount below]
//|         uint64_t cur_ = {};
// [no-equivalent: field; see struct tr_torrent__CumulativeCount below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct tr_torrent__CumulativeCount {
    prev_: u64,
    cur_: u64,
}
impl tr_torrent__CumulativeCount {
    pub fn new() -> Self {
        Self { prev_: 0, cur_: 0 }
    }
}
//|
//|     using labels_t = std::vector<tr_interned_string>;
pub type tr_torrent__labels_t = Vec<tr_interned_string>;
//|
//|     using VerifyDoneCallback = std::function<void(tr_torrent*)>;
pub type tr_torrent__VerifyDoneCallback = Option<Box<dyn FnMut(*mut tr_torrent)>>;
//|
//|     class VerifyMediator : public tr_verify_worker::Mediator
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         explicit VerifyMediator(tr_torrent* const tor)
//|             : tor_{ tor }
//|         {
impl tr_torrent__VerifyMediator {
    // the torrent that owns this mediator, shared; the one place tor_ is dereferenced for reads
    fn tor(&self) -> &tr_torrent {
        // SAFETY: tor_ is live for the mediator's lifetime (upstream contract).
        unsafe { &*self.tor_ }
    }
    // the torrent that owns this mediator, exclusive (session-thread callers only)
    fn tor_mut(&mut self) -> &mut tr_torrent {
        // SAFETY: tor_ is live for the mediator's lifetime (upstream contract); the caller is on the session thread.
        unsafe { &mut *self.tor_ }
    }
}
impl tr_torrent__VerifyMediator {
    pub fn new(tor: *mut tr_torrent) -> Self {
        let mut this = Self {
            tor_: tor,
            time_started_: None,
        };
        //|         }
        this
    }
}
//|
//|         ~VerifyMediator() override = default;
// [no-equivalent: destructor is implicit]
//|
//|         [[nodiscard]] tr_torrent_metainfo const& metainfo() const override;
// [no-equivalent: declaration; definition in source section]
//|         [[nodiscard]] std::optional<std::string> find_file(tr_file_index_t file_index) const override;
// [no-equivalent: declaration; definition in source section]
//|
//|         void on_verify_queued() override;
// [no-equivalent: declaration; definition in source section]
//|         void on_verify_started() override;
// [no-equivalent: declaration; definition in source section]
//|         void on_piece_checked(tr_piece_index_t piece, bool has_piece) override;
// [no-equivalent: declaration; definition in source section]
//|         void on_verify_done(bool aborted) override;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_torrent* const tor_;
// [no-equivalent: field; see struct tr_torrent__VerifyMediator below]
//|         std::optional<time_t> time_started_;
// [no-equivalent: field; see struct tr_torrent__VerifyMediator below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_torrent__VerifyMediator {
    tor_: *mut tr_torrent,
    time_started_: Option<i64>,
}
impl tr_verify_worker__Mediator for tr_torrent__VerifyMediator {
    fn metainfo(&self) -> &tr_torrent_metainfo {
        tr_torrent__VerifyMediator::metainfo(self)
    }
    fn find_file(&self, file_index: tr_file_index_t) -> Option<Vec<u8>> {
        tr_torrent__VerifyMediator::find_file(self, file_index)
    }
    fn on_verify_queued(&mut self) {
        tr_torrent__VerifyMediator::on_verify_queued(self)
    }
    fn on_verify_started(&mut self) {
        tr_torrent__VerifyMediator::on_verify_started(self)
    }
    fn on_piece_checked(&mut self, piece: tr_piece_index_t, has_piece: bool) {
        tr_torrent__VerifyMediator::on_piece_checked(self, piece, has_piece)
    }
    fn on_verify_done(&mut self, aborted: bool) {
        tr_torrent__VerifyMediator::on_verify_done(self, aborted)
    }
}
//|
//|     // ---
//|
//|     explicit tr_torrent(tr_torrent_metainfo&& tm)
//|         : metainfo_{ std::move(tm) }
//|         , completion_{ this, &metainfo_.block_info() }
//|     {
impl tr_torrent {
    pub fn new(tm: tr_torrent_metainfo) -> Box<Self> {
        // the members derived from the metainfo are built before it moves into the struct (no self-pointers, no placeholders: BUG-11b)
        let fpm = tr_file_piece_map::new(&tm);
        let files_wanted = tr_files_wanted::new(&fpm);
        let file_priorities = tr_file_priorities::new(&fpm);
        let completion = tr_completion::new__2(tm.block_info());
        return Box::new(Self {
            done_: SimpleObservable::new(),
            got_bad_piece_: SimpleObservable::new(),
            piece_completed_: SimpleObservable::new(),
            doomed_: SimpleObservable::new(),
            got_metainfo_: SimpleObservable::new(),
            started_: SimpleObservable::new(),
            stopped_: SimpleObservable::new(),
            swarm_is_all_upload_only_: SimpleObservable::new(),
            pending_signals_: std::collections::VecDeque::new(),
            files_wanted_changed_: SimpleObservable::new(),
            priority_changed_: SimpleObservable::new(),
            sequential_download_changed_: SimpleObservable::new(),
            sequential_download_from_piece_changed_: SimpleObservable::new(),
            bytes_corrupt_: tr_torrent__CumulativeCount::new(),
            bytes_downloaded_: tr_torrent__CumulativeCount::new(),
            bytes_uploaded_: tr_torrent__CumulativeCount::new(),
            session: std::ptr::null_mut(),
            lpdAnnounceAt: 0,
            stats_: Default::default(), // [gap: value-init of tr_stat: no Default impl yet]
            error_: Default::default(), // [gap: value-init of Error: no Default impl yet]
            verify_done_callback_: None,
            checked_pieces_: tr_bitfield::new(0),
            labels_: Vec::new(),
            // [deviation: torrent.550]
            name_c_: c_str(tm.base.name()),
            error_c_: std::sync::Mutex::new(c_str(&[])),
            comment_c_: c_str(tm.comment()),
            creator_c_: c_str(tm.creator()),
            source_c_: c_str(tm.source()),
            file_subpath_c_: (0..tm.file_count())
                .map(|i| c_str(tm.file_subpath(i as tr_file_index_t)))
                .collect(),
            peer_id_: tr_peerIdInit(),
            announce_key_: tr_rand_obj::<tr_announce_key_t>(),
            metainfo_: tm,
            metadata_download_: None,
            // [deviation: torrent.012]
            bandwidth_: *tr_bandwidth::new_shared(None, false),
            completion_: completion,
            fpm_: fpm,
            file_mtimes_: Vec::new(),
            bandwidth_group_: tr_interned_string::new(),
            download_dir_: tr_interned_string::new(),
            incomplete_dir_: tr_interned_string::new(),
            current_dir_: tr_interned_string::new(),
            obfuscated_hash_: [0; 20],
            eta_speed_: Default::default(), // [gap: value-init of mutable SimpleSmoothedSpeed: Cell/RefCell form]
            files_wanted_: files_wanted,
            file_priorities_: file_priorities,
            date_active_: 0,
            date_added_: 0,
            date_changed_: 0,
            date_done_: 0,
            date_edited_: 0,
            date_started_: 0,
            seconds_downloading_before_current_start_: 0,
            seconds_seeding_before_current_start_: 0,
            verify_progress_: -1.0,
            seed_ratio_: 0.0,
            unique_id_: 0,
            seed_ratio_mode_: TR_RATIOLIMIT_GLOBAL,
            idle_limit_mode_: TR_IDLELIMIT_GLOBAL,
            verify_state_: tr_torrent__VerifyState::None,
            completeness_: TR_LEECH,
            idle_limit_minutes_: 0,
            max_connected_peers_: TrDefaultPeerLimitTorrent as u16,
            is_deleting_: false,
            is_dirty_: false,
            is_queued_: false,
            is_running_: false,
            is_stopping_: false,
            finished_seeding_by_idle_: false,
            needs_completeness_check_: true,
            sequential_download_: false,
            sequential_download_from_piece_: 0,
            start_when_stable_: false,
        });
        //|     }
    }
}
//|
//|     void set_location(std::string_view location, bool move_from_old_path, int volatile* setme_state);
// [no-equivalent: declaration; definition in source section]
//|
//|     void rename_path(
//|         std::string_view oldpath,
//|         std::string_view newname,
//|         tr_torrent_rename_done_func&& callback,
//|         void* callback_user_data);
// [no-equivalent: declaration; definition in source section]
//|
//|     // these functions should become private when possible,
//|     // but more refactoring is needed before that can happen
//|     // because much of tr_torrent's impl is in the non-member C bindings
//|
//|     // Used to add metainfo to a magnet torrent.
//|     void set_metainfo(tr_torrent_metainfo tm);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] auto unique_lock() const
//|     {
impl tr_torrent {
    // [deviation: torrent.553] D-081: the receiver is the raw `*const tr_torrent` (upstream `const` member), so the caller holds no `&tr_torrent` across the session lock.
    // SAFETY: this is a raw pointer to the live torrent (not a reference); the guard must not outlive the torrent, as upstream
    pub unsafe fn unique_lock(this: *const tr_torrent) -> shim::RecursiveRawGuard {
        //|         return session->unique_lock();
        // SAFETY: this points to the live torrent, so its session is live, as upstream
        return unsafe { tr_session::unique_lock((*this).session) };
        //|     }
    }
}
impl tr_torrent {
    // UNS-02: the safe form of `unique_lock` for a torrent reached through a reference; the guard owns an `Arc` of the session mutex, so it holds no borrow of the torrent
    pub fn session_lock(&self) -> shim::RecursiveRawGuard {
        // SAFETY: a torrent's session pointer is live for the torrent's life (as upstream); only the mutex's `Arc` is cloned
        unsafe { tr_session::unique_lock(self.session) }
    }
}
impl tr_torrent {
    // UNS-07: the one place a torrent reads its session through a shared reference (upstream `session->...`); the session owns the torrent table and outlives every torrent in it
    pub fn session_ref(&self) -> &tr_session {
        TR_ASSERT!(!self.session.is_null());
        // SAFETY: the session pointer is null on a torrent made by `tr_torrent::new()` until init sets it; callers only call this on initialised torrents, where it is live for the torrent's life, as upstream
        unsafe { &*self.session }
    }
}
impl tr_torrent {
    // UNS-07: `tr_peerMgrAddPex` for a torrent reached through `&mut`
    pub fn add_pex(&mut self, from: tr_peer_from, pex: &[tr_pex]) -> usize {
        TR_ASSERT!(!self.swarm_ptr().is_null());
        // RW-15f item 4: tr_peerMgrAddPex takes the torrent by `&tr_torrent` (safe fn); self has a non-null swarm (asserted above)
        tr_peerMgrAddPex(self, from, pex)
    }
}
//|
//|     void save_resume_file();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto started_recently(time_t const now, time_t recent_secs = 120) const noexcept
//|     {
impl tr_torrent {
    pub fn started_recently(&self, now: i64, recent_secs: i64) -> bool {
        //|         return now - date_started_ <= recent_secs;
        return now - self.date_started_ <= recent_secs;
        //|     }
    }
}
//|
//|     /// SPEED LIMIT
//|
//|     [[nodiscard]] constexpr auto& bandwidth() noexcept
//|     {
impl tr_torrent {
    pub fn bandwidth(&mut self) -> &mut tr_bandwidth {
        //|         return bandwidth_;
        return &mut self.bandwidth_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& bandwidth() const noexcept
//|     {
impl tr_torrent {
    pub fn bandwidth__2(&self) -> &tr_bandwidth {
        //|         return bandwidth_;
        return &self.bandwidth_;
        //|     }
    }
}
//|
//|     constexpr void set_speed_limit(tr_direction dir, Speed limit)
//|     {
impl tr_torrent {
    pub fn set_speed_limit(&mut self, dir: tr_direction, limit: Speed) {
        //|         if (bandwidth().set_desired_speed(dir, limit))
        //|         {
        if self.bandwidth().set_desired_speed(dir, limit) {
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     constexpr void use_speed_limit(tr_direction dir, bool do_use)
//|     {
impl tr_torrent {
    pub fn use_speed_limit(&mut self, dir: tr_direction, do_use: bool) {
        //|         if (bandwidth().set_limited(dir, do_use))
        //|         {
        if self.bandwidth().set_limited(dir, do_use) {
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto speed_limit(tr_direction dir) const
//|     {
impl tr_torrent {
    pub fn speed_limit(&self, dir: tr_direction) -> Speed {
        //|         return bandwidth().get_desired_speed(dir);
        return self.bandwidth__2().get_desired_speed(dir);
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto uses_session_limits() const noexcept
//|     {
impl tr_torrent {
    pub fn uses_session_limits(&self) -> bool {
        //|         return bandwidth().are_parent_limits_honored(TR_UP);
        return self.bandwidth__2().are_parent_limits_honored(TR_UP);
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto uses_speed_limit(tr_direction dir) const noexcept
//|     {
impl tr_torrent {
    pub fn uses_speed_limit(&self, dir: tr_direction) -> bool {
        //|         return bandwidth().is_limited(dir);
        return self.bandwidth__2().is_limited(dir);
        //|     }
    }
}
//|
//|     /// BLOCK INFO
//|
//|     [[nodiscard]] constexpr auto const& block_info() const noexcept
//|     {
impl tr_torrent {
    pub fn block_info(&self) -> &tr_block_info {
        //|         return metainfo_.block_info();
        return self.metainfo_.block_info();
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto block_count() const noexcept
//|     {
impl tr_torrent {
    pub fn block_count(&self) -> u32 {
        //|         return metainfo_.block_count();
        return self.metainfo_.block_count();
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto byte_loc(uint64_t byte) const noexcept
//|     {
impl tr_torrent {
    pub fn byte_loc(&self, byte: u64) -> tr_block_info__Location {
        //|         return metainfo_.byte_loc(byte);
        return self.metainfo_.byte_loc(byte);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto block_loc(tr_block_index_t block) const noexcept
//|     {
impl tr_torrent {
    pub fn block_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
        //|         return metainfo_.block_loc(block);
        return self.metainfo_.block_loc(block);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto block_last_loc(tr_block_index_t block) const noexcept
//|     {
impl tr_torrent {
    pub fn block_last_loc(&self, block: tr_block_index_t) -> tr_block_info__Location {
        //|         return metainfo_.block_last_loc(block);
        return self.metainfo_.block_last_loc(block);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_loc(tr_piece_index_t piece, uint32_t offset = 0, uint32_t length = 0) const noexcept
//|     {
impl tr_torrent {
    pub fn piece_loc(
        &self,
        piece: tr_piece_index_t,
        offset: u32,
        length: u32,
    ) -> tr_block_info__Location {
        //|         return metainfo_.piece_loc(piece, offset, length);
        return self.metainfo_.piece_loc(piece, offset, length);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto block_size(tr_block_index_t block) const noexcept
//|     {
impl tr_torrent {
    pub fn block_size(&self, block: tr_block_index_t) -> u32 {
        //|         return metainfo_.block_size(block);
        return self.metainfo_.block_size(block);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto block_span_for_piece(tr_piece_index_t piece) const noexcept
//|     {
impl tr_torrent {
    pub fn block_span_for_piece(&self, piece: tr_piece_index_t) -> tr_block_span_t {
        //|         return metainfo_.block_span_for_piece(piece);
        return self.metainfo_.block_span_for_piece(piece);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_count() const noexcept
//|     {
impl tr_torrent {
    pub fn piece_count(&self) -> u32 {
        //|         return metainfo_.piece_count();
        return self.metainfo_.piece_count();
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_size() const noexcept
//|     {
impl tr_torrent {
    pub fn piece_size(&self) -> u32 {
        //|         return metainfo_.piece_size();
        return self.metainfo_.piece_size();
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto piece_size(tr_piece_index_t piece) const noexcept
//|     {
impl tr_torrent {
    pub fn piece_size__2(&self, piece: tr_piece_index_t) -> u32 {
        //|         return metainfo_.piece_size(piece);
        return self.metainfo_.piece_size__2(piece);
        //|     }
    }
}
//|     [[nodiscard]] constexpr auto total_size() const noexcept
//|     {
impl tr_torrent {
    pub fn total_size(&self) -> u64 {
        //|         return metainfo_.total_size();
        return self.metainfo_.total_size();
        //|     }
    }
}
//|
//|     [[nodiscard]] tr_block_span_t block_span_for_file(tr_file_index_t file) const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     /// COMPLETION
//|
//|     [[nodiscard]] auto left_until_done() const
//|     {
impl tr_torrent {
    pub fn left_until_done(&self) -> u64 {
        //|         return completion_.left_until_done();
        return self
            .completion_
            .left_until_done(&|piece| self.piece_is_wanted(piece));
        //|     }
    }
}
//|
//|     [[nodiscard]] auto size_when_done() const
//|     {
impl tr_torrent {
    pub fn size_when_done(&self) -> u64 {
        //|         return completion_.size_when_done();
        return self
            .completion_
            .size_when_done(&|piece| self.piece_is_wanted(piece));
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_metainfo() const noexcept
//|     {
impl tr_torrent {
    pub fn has_metainfo(&self) -> bool {
        //|         return completion_.has_metainfo();
        return self.completion_.has_metainfo();
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_all() const noexcept
//|     {
impl tr_torrent {
    pub fn has_all(&self) -> bool {
        //|         return completion_.has_all();
        return self.completion_.has_all();
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_none() const noexcept
//|     {
impl tr_torrent {
    pub fn has_none(&self) -> bool {
        //|         return completion_.has_none();
        return self.completion_.has_none();
        //|     }
    }
}
//|
//|     [[nodiscard]] auto has_file(tr_file_index_t file) const
//|     {
impl tr_torrent {
    pub fn has_file(&self, file: tr_file_index_t) -> bool {
        //|         auto const span = byte_span_for_file(file);
        let span = self.byte_span_for_file(file);
        //|         return completion_.count_has_bytes_in_span(span) == span.end - span.begin;
        return self.completion_.count_has_bytes_in_span(span) == span.end.wrapping_sub(span.begin);
        //|     }
    }
}
//|
//|     [[nodiscard]] auto has_piece(tr_piece_index_t piece) const
//|     {
impl tr_torrent {
    pub fn has_piece(&self, piece: tr_piece_index_t) -> bool {
        //|         return completion_.has_piece(piece);
        return self.completion_.has_piece(piece);
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool is_piece_checked(tr_piece_index_t const piece) const
//|     {
impl tr_torrent {
    pub fn is_piece_checked(&self, piece: tr_piece_index_t) -> bool {
        //|         return checked_pieces_.test(piece);
        return self.checked_pieces_.test(piece as usize);
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto has_block(tr_block_index_t block) const
//|     {
impl tr_torrent {
    pub fn has_block(&self, block: tr_block_index_t) -> bool {
        //|         return completion_.has_block(block);
        return self.completion_.has_block(block);
        //|     }
    }
}
//|
//|     [[nodiscard]] auto has_blocks(tr_block_span_t span) const
//|     {
impl tr_torrent {
    pub fn has_blocks(&self, span: tr_block_span_t) -> bool {
        //|         return completion_.has_blocks(span);
        return self.completion_.has_blocks(span);
        //|     }
    }
}
//|
//|     [[nodiscard]] auto count_missing_blocks_in_piece(tr_piece_index_t piece) const
//|     {
impl tr_torrent {
    pub fn count_missing_blocks_in_piece(&self, piece: tr_piece_index_t) -> usize {
        //|         return completion_.count_missing_blocks_in_piece(piece);
        return self.completion_.count_missing_blocks_in_piece(piece);
        //|     }
    }
}
//|
//|     [[nodiscard]] auto count_missing_bytes_in_piece(tr_piece_index_t piece) const
//|     {
impl tr_torrent {
    pub fn count_missing_bytes_in_piece(&self, piece: tr_piece_index_t) -> usize {
        //|         return completion_.count_missing_bytes_in_piece(piece);
        return self.completion_.count_missing_bytes_in_piece(piece);
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_total() const
//|     {
impl tr_torrent {
    pub fn has_total(&self) -> u64 {
        //|         return completion_.has_total();
        self.completion_.has_total()
        //|     }
    }
}
//|
//|     [[nodiscard]] auto create_piece_bitfield() const
//|     {
impl tr_torrent {
    pub fn create_piece_bitfield(&self) -> Vec<u8> {
        //|         return completion_.create_piece_bitfield();
        self.completion_.create_piece_bitfield()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool is_done() const noexcept
//|     {
impl tr_torrent {
    pub fn is_done(&self) -> bool {
        //|         return completeness_ != TR_LEECH;
        self.completeness_ != TR_LEECH
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool is_seed() const noexcept
//|     {
impl tr_torrent {
    pub fn is_seed(&self) -> bool {
        //|         return completeness_ == TR_SEED;
        self.completeness_ == TR_SEED
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool is_partial_seed() const noexcept
//|     {
impl tr_torrent {
    pub fn is_partial_seed(&self) -> bool {
        //|         return completeness_ == TR_PARTIAL_SEED;
        self.completeness_ == TR_PARTIAL_SEED
        //|     }
    }
}
//|
//|     void amount_done_bins(float* tab, int n_tabs) const
//|     {
impl tr_torrent {
    pub fn amount_done_bins(&self, tab: &mut [f32]) {
        //|         completion_.amount_done(tab, n_tabs);
        // [deviation: torrent.586] BUG-12 (A03-B9): an empty `tab` does nothing; BUG-13: the bins are a slice, so a negative or dangling count cannot be passed
        if tab.is_empty() {
            return;
        }
        self.completion_.amount_done(tab);
        //|     }
    }
}
//|
//|     /// FILE <-> PIECE
//|
//|     [[nodiscard]] auto piece_span_for_file(tr_file_index_t file) const
//|     {
impl tr_torrent {
    pub fn piece_span_for_file(&self, file: tr_file_index_t) -> tr_file_piece_map__piece_span_t {
        //|         return fpm_.piece_span_for_file(file);
        self.fpm_.piece_span_for_file(file)
        //|     }
    }
}
//|
//|     [[nodiscard]] auto file_offset(tr_block_info::Location loc) const
//|     {
impl tr_torrent {
    pub fn file_offset(&self, loc: tr_block_info__Location) -> tr_file_piece_map__file_offset_t {
        //|         return fpm_.file_offset(loc.byte);
        self.fpm_.file_offset(loc.byte)
        //|     }
    }
}
//|
//|     /// WANTED
//|
//|     [[nodiscard]] bool piece_is_wanted(tr_piece_index_t piece) const
//|     {
impl tr_torrent {
    pub fn piece_is_wanted(&self, piece: tr_piece_index_t) -> bool {
        //|         return files_wanted_.piece_wanted(piece);
        self.files_wanted_.piece_wanted(&self.fpm_, piece)
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 bool file_is_wanted(tr_file_index_t file) const
//|     {
impl tr_torrent {
    pub fn file_is_wanted(&self, file: tr_file_index_t) -> bool {
        //|         return files_wanted_.file_wanted(file);
        self.files_wanted_.file_wanted(file)
        //|     }
    }
}
//|
//|     void init_files_wanted(tr_file_index_t const* files, size_t n_files, bool wanted)
//|     {
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S7e: calls the raw queued fn on the caller's own pointer and drains; bootstrapping runs
    // no recheck, so no callback can free the torrent here (the BUG-86 gone check of the old wrapper cannot fire)
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub fn init_files_wanted(
        &mut self,
        files: *const tr_file_index_t,
        n_files: usize,
        wanted: bool,
    ) {
        let this = self as *mut tr_torrent;
        //|         set_files_wanted(files, n_files, wanted, /*is_bootstrapping*/ true);
        // SAFETY: this comes from the caller's `&mut self` (its provenance); files..files+n_files is the caller's range,
        // as upstream; nothing in the bootstrapping call frees the torrent. It is the only access while the caller's
        // `&mut self` is live (RW-19b S8c): the drain pops and emits through `this` and never reads the session table
        // (emit_pending_signals_own), and the signal's only production observer, the swarm, reads no torrent byte while
        // it has no wishlist (bootstrapping: the torrent is not started). Callers torrent_ctor.rs:699/701, resume.rs:236/237
        unsafe {
            tr_torrent::set_files_wanted__2_queued(this, files, n_files, wanted, true);
        }
        tr_torrent::emit_pending_signals_own(this);
        //|     }
    }
}
//|
//|     void set_files_wanted(tr_file_index_t const* files, size_t n_files, bool wanted)
//|     {
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S7e (form E1, D-19050): raw receiver; upstream's private overload
    // set_files_wanted(.., is_bootstrapping) is folded into this public twin with `false` (same calls, same order), its
    // drain kept here. The recheck may remove (free) the torrent through a completeness callback (BUG-86), so no `&mut` may
    // be protected across it. No production caller (DC-02 candidate, OWNER D-19050 S7e ruling).
    /// # Safety
    /// `this` must be a live torrent with no reference to it live, and `files..files+n_files` valid indices; the torrent
    /// may be freed before this returns.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub(crate) unsafe fn set_files_wanted(
        this: *mut tr_torrent,
        files: *const tr_file_index_t,
        n_files: usize,
        wanted: bool,
    ) {
        //|         set_files_wanted(files, n_files, wanted, /*is_bootstrapping*/ false);
        // SAFETY: this is live (contract); the registration read ends with its statement, nothing of the torrent is
        // referenced across the queued call, and after it the torrent is read only when the table still holds it
        unsafe {
            // [deviation: torrent.590] BUG-86: a completeness callback inside the call may remove the torrent; nothing is drained then
            let reg = (*this).registration();
            tr_torrent::set_files_wanted__2_queued(this, files, n_files, wanted, false);
            if !tr_torrent::registered_torrent_gone(reg) {
                tr_torrent::emit_pending_signals(this);
            }
        }
        //|     }
    }
}
//|
//|     /// PRIORITIES
//|
//|     [[nodiscard]] tr_priority_t piece_priority(tr_piece_index_t piece) const
//|     {
impl tr_torrent {
    pub fn piece_priority(&self, piece: tr_piece_index_t) -> tr_priority_t {
        //|         return file_priorities_.piece_priority(piece);
        self.file_priorities_.piece_priority(&self.fpm_, piece)
        //|     }
    }
}
//|
//|     void set_file_priorities(tr_file_index_t const* files, tr_file_index_t file_count, tr_priority_t priority);
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_file_priority(tr_file_index_t file, tr_priority_t priority)
//|     {
impl tr_torrent {
    /// Bootstrapping only (RW-19b S8c, review F1): see `set_file_priorities`.
    pub(crate) fn set_file_priority(&mut self, file: tr_file_index_t, priority: tr_priority_t) {
        //|         set_file_priorities(&file, 1U, priority);
        self.set_file_priorities(&file as *const tr_file_index_t, 1, priority);
        //|     }
    }
}
//|
//|     /// LOCATION
//|
//|     [[nodiscard]] constexpr tr_interned_string current_dir() const noexcept
//|     {
impl tr_torrent {
    pub fn current_dir(&self) -> tr_interned_string {
        //|         return current_dir_;
        self.current_dir_
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_interned_string download_dir() const noexcept
//|     {
impl tr_torrent {
    pub fn download_dir(&self) -> tr_interned_string {
        //|         return download_dir_;
        self.download_dir_
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_interned_string incomplete_dir() const noexcept
//|     {
impl tr_torrent {
    pub fn incomplete_dir(&self) -> tr_interned_string {
        //|         return incomplete_dir_;
        self.incomplete_dir_
        //|     }
    }
}
//|
//|     /// METAINFO
//|
//|     [[nodiscard]] constexpr auto const& metainfo() const noexcept
//|     {
impl tr_torrent {
    pub fn metainfo(&self) -> &tr_torrent_metainfo {
        //|         return metainfo_;
        &self.metainfo_
        //|     }
    }
}
//|
//|     /// METAINFO - FILES
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto const& files() const noexcept
//|     {
impl tr_torrent {
    pub fn files(&self) -> &tr_torrent_files {
        //|         return metainfo_.files();
        self.metainfo_.files()
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto file_count() const noexcept
//|     {
impl tr_torrent {
    pub fn file_count(&self) -> usize {
        //|         return metainfo_.file_count();
        self.metainfo_.file_count()
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto const& file_subpath(tr_file_index_t i) const
//|     {
impl tr_torrent {
    pub fn file_subpath(&self, i: tr_file_index_t) -> &[u8] {
        //|         return metainfo_.file_subpath(i);
        self.metainfo_.file_subpath(i)
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto file_size(tr_file_index_t i) const
//|     {
impl tr_torrent {
    pub fn file_size(&self, i: tr_file_index_t) -> u64 {
        //|         return metainfo_.file_size(i);
        self.metainfo_.file_size(i)
        //|     }
    }
}
//|
//|     void set_file_subpath(tr_file_index_t i, std::string_view subpath)
//|     {
impl tr_torrent {
    pub fn set_file_subpath(&mut self, i: tr_file_index_t, subpath: &[u8]) {
        //|         metainfo_.set_file_subpath(i, subpath);
        self.metainfo_.set_file_subpath(i, subpath);
        // [deviation: torrent.352] the NUL-terminated copy handed out by tr_torrentFile follows the subpath (D-106(b)); the refresh restores upstream behaviour (D-093(a)), its locator is in the torrent.352 row.
        if let Some(slot) = self.file_subpath_c_.get_mut(i as usize) {
            *slot = c_str(self.metainfo_.file_subpath(i));
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] std::optional<tr_torrent_files::FoundFile> find_file(tr_file_index_t file_index) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool has_any_local_data() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     /// METAINFO - TRACKERS
//|
//|     [[nodiscard]] constexpr auto const& announce_list() const noexcept
//|     {
impl tr_torrent {
    pub fn announce_list(&self) -> &tr_announce_list {
        //|         return metainfo_.announce_list();
        self.metainfo_.base.announce_list__2()
        //|     }
    }
}
//|
//|     bool set_announce_list(tr_announce_list announce_list);
// [no-equivalent: declaration; definition in source section]
//|
//|     bool set_announce_list(std::string_view announce_list_str);
// [no-equivalent: declaration; definition in source section]
//|
//|     /// METAINFO - WEBSEEDS
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto webseed_count() const noexcept
//|     {
impl tr_torrent {
    pub fn webseed_count(&self) -> usize {
        //|         return metainfo_.webseed_count();
        self.metainfo_.base.webseed_count()
        //|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto const& webseed(size_t i) const
//|     {
impl tr_torrent {
    pub fn webseed(&self, i: usize) -> &[u8] {
        //|         return metainfo_.webseed(i);
        self.metainfo_.base.webseed(i)
        //|     }
    }
}
//|
//|     /// METAINFO - OTHER
//|
//|     [[nodiscard]] auto piece_hash(tr_piece_index_t i) const
//|     {
impl tr_torrent {
    pub fn piece_hash(&self, i: tr_piece_index_t) -> &tr_sha1_digest_t {
        //|         return metainfo_.piece_hash(i);
        self.metainfo_.piece_hash(i)
        //|     }
    }
}
//|
//|     void set_name(std::string_view name)
//|     {
impl tr_torrent {
    pub fn set_name(&mut self, name: &[u8]) {
        //|         metainfo_.set_name(name);
        self.metainfo_.base.set_name(name);
        // [deviation: torrent.550]
        self.name_c_ = c_str(self.metainfo_.base.name());
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& name() const noexcept
//|     {
impl tr_torrent {
    pub fn name(&self) -> &[u8] {
        //|         return metainfo_.name();
        self.metainfo_.base.name()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& info_hash() const noexcept
//|     {
impl tr_torrent {
    pub fn info_hash(&self) -> &tr_sha1_digest_t {
        //|         return metainfo_.info_hash();
        self.metainfo_.base.info_hash()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_private() const noexcept
//|     {
impl tr_torrent {
    pub fn is_private(&self) -> bool {
        //|         return metainfo_.is_private();
        self.metainfo_.is_private()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_public() const noexcept
//|     {
impl tr_torrent {
    pub fn is_public(&self) -> bool {
        //|         return !this->is_private();
        !self.is_private()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& info_hash_string() const noexcept
//|     {
impl tr_torrent {
    pub fn info_hash_string(&self) -> &tr_sha1_string {
        //|         return metainfo_.info_hash_string();
        self.metainfo_.base.info_hash_string()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto date_created() const noexcept
//|     {
impl tr_torrent {
    pub fn date_created(&self) -> i64 {
        //|         return metainfo_.date_created();
        *self.metainfo_.date_created()
        //|     }
    }
}
//|
//|     [[nodiscard]] auto torrent_filename() const
//|     {
impl tr_torrent {
    pub fn torrent_filename(&self) -> Vec<u8> {
        //|         return metainfo_.torrent_file();
        self.metainfo_.torrent_file(&[])
        //|     }
    }
}
//|
//|     [[nodiscard]] auto magnet_filename() const
//|     {
impl tr_torrent {
    pub fn magnet_filename(&self) -> Vec<u8> {
        //|         return metainfo_.magnet_file();
        self.metainfo_.magnet_file(&[])
        //|     }
    }
}
//|
//|     [[nodiscard]] auto store_filename() const
//|     {
impl tr_torrent {
    pub fn store_filename(&self) -> Vec<u8> {
        //|         return has_metainfo() ? torrent_filename() : magnet_filename();
        if self.has_metainfo() {
            self.torrent_filename()
        } else {
            self.magnet_filename()
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] auto torrent_file() const
//|     {
impl tr_torrent {
    pub fn torrent_file(&self) -> Vec<u8> {
        //|         return metainfo_.torrent_file(session->torrentDir());
        self.metainfo_.torrent_file(self.session_ref().torrentDir())
        //|     }
    }
}
//|
//|     [[nodiscard]] auto magnet_file() const
//|     {
impl tr_torrent {
    pub fn magnet_file(&self) -> Vec<u8> {
        //|         return metainfo_.magnet_file(session->torrentDir());
        self.metainfo_.magnet_file(self.session_ref().torrentDir())
        //|     }
    }
}
//|
//|     [[nodiscard]] auto store_file() const
//|     {
impl tr_torrent {
    pub fn store_file(&self) -> Vec<u8> {
        //|         return has_metainfo() ? torrent_file() : magnet_file();
        if self.has_metainfo() {
            self.torrent_file()
        } else {
            self.magnet_file()
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] auto resume_file() const
//|     {
impl tr_torrent {
    pub fn resume_file(&self) -> Vec<u8> {
        //|         return metainfo_.resume_file(session->resumeDir());
        self.metainfo_.resume_file(self.session_ref().resumeDir())
        //|     }
    }
}
//|
//|     [[nodiscard]] auto magnet() const
//|     {
impl tr_torrent {
    pub fn magnet(&self) -> Vec<u8> {
        //|         return metainfo_.magnet();
        self.metainfo_.base.magnet()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& comment() const noexcept
//|     {
impl tr_torrent {
    pub fn comment(&self) -> &[u8] {
        //|         return metainfo_.comment();
        self.metainfo_.comment()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& creator() const noexcept
//|     {
impl tr_torrent {
    pub fn creator(&self) -> &[u8] {
        //|         return metainfo_.creator();
        self.metainfo_.creator()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& source() const noexcept
//|     {
impl tr_torrent {
    pub fn source(&self) -> &[u8] {
        //|         return metainfo_.source();
        self.metainfo_.source()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto info_dict_size() const noexcept
//|     {
impl tr_torrent {
    pub fn info_dict_size(&self) -> u64 {
        //|         return metainfo_.info_dict_size();
        self.metainfo_.info_dict_size()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto info_dict_offset() const noexcept
//|     {
impl tr_torrent {
    pub fn info_dict_offset(&self) -> u64 {
        //|         return metainfo_.info_dict_offset();
        self.metainfo_.info_dict_offset()
        //|     }
    }
}
//|
//|     /// METAINFO - PIECE CHECKSUMS
//|
//|     [[nodiscard]] bool ensure_piece_is_checked(tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|
//|     /// METAINFO - MAGNET
//|
//|     void maybe_start_metadata_transfer(int64_t size) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::optional<tr_metadata_piece> get_metadata_piece(int64_t piece) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_metadata_piece(int64_t piece, void const* data, size_t len);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::optional<int64_t> get_next_metadata_request(time_t now) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] double get_metadata_percent() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     ///
//|
//|     [[nodiscard]] tr_stat stats() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto queue_direction() const noexcept
//|     {
impl tr_torrent {
    pub fn queue_direction(&self) -> tr_direction {
        //|         return is_done() ? TR_UP : TR_DOWN;
        if self.is_done() {
            TR_UP
        } else {
            TR_DOWN
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_queued(tr_direction const dir) const noexcept
//|     {
impl tr_torrent {
    pub fn is_queued(&self, dir: tr_direction) -> bool {
        //|         return is_queued_ && dir == queue_direction();
        self.is_queued_ && dir == self.queue_direction()
        //|     }
    }
}
//|
//|     void set_is_queued(bool queued = true) noexcept
//|     {
impl tr_torrent {
    pub fn set_is_queued(&mut self, queued: bool) {
        //|         if (is_queued_ != queued)
        //|         {
        if self.is_queued_ != queued {
            //|             is_queued_ = queued;
            self.is_queued_ = queued;
            //|             mark_changed();
            self.mark_changed();
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto allows_pex() const noexcept
//|     {
impl tr_torrent {
    pub fn allows_pex(&self) -> bool {
        //|         return this->is_public() && this->session->allows_pex();
        self.is_public() && self.session_ref().allows_pex()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto allows_dht() const noexcept
//|     {
impl tr_torrent {
    pub fn allows_dht(&self) -> bool {
        //|         return this->is_public() && this->session->allowsDHT();
        self.is_public() && self.session_ref().allowsDHT()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto allows_lpd() const noexcept // local peer discovery
//|     {
impl tr_torrent {
    pub fn allows_lpd(&self) -> bool {
        //|         return this->is_public() && this->session->allowsLPD();
        self.is_public() && self.session_ref().allowsLPD()
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool client_can_download() const
//|     {
impl tr_torrent {
    pub fn client_can_download(&self) -> bool {
        //|         return this->is_piece_transfer_allowed(TR_PEER_TO_CLIENT);
        self.is_piece_transfer_allowed(TR_PEER_TO_CLIENT)
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool client_can_upload() const
//|     {
impl tr_torrent {
    pub fn client_can_upload(&self) -> bool {
        //|         return this->is_piece_transfer_allowed(TR_CLIENT_TO_PEER);
        self.is_piece_transfer_allowed(TR_CLIENT_TO_PEER)
        //|     }
    }
}
//|
//|     void set_download_dir(std::string_view path, bool is_new_torrent = false);
// [no-equivalent: declaration; definition in source section]
//|
//|     void refresh_current_dir();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto id() const noexcept
//|     {
impl tr_torrent {
    pub fn id(&self) -> tr_torrent_id_t {
        //|         return unique_id_;
        self.unique_id_
        //|     }
    }
}
//|
//|     void init_id(tr_torrent_id_t id)
//|     {
impl tr_torrent {
    pub fn init_id(&mut self, id: tr_torrent_id_t) {
        //|         TR_ASSERT(unique_id_ == tr_torrent_id_t{});
        TR_ASSERT!(self.unique_id_ == tr_torrent_id_t::default());
        //|         TR_ASSERT(id != tr_torrent_id_t{});
        TR_ASSERT!(id != tr_torrent_id_t::default());
        //|         unique_id_ = id;
        self.unique_id_ = id;
        //|     }
    }
}
//|
//|     constexpr void set_date_active(time_t when) noexcept
//|     {
impl tr_torrent {
    pub fn set_date_active(&mut self, when: i64) {
        //|         this->date_active_ = when;
        self.date_active_ = when;
        //|
        //|         bump_date_changed(when);
        self.bump_date_changed(when);
        //|         set_dirty();
        self.set_dirty(true);
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto activity() const noexcept
//|     {
impl tr_torrent {
    pub fn activity(&self) -> tr_torrent_activity {
        //|         if (verify_state_ == VerifyState::Active)
        //|         {
        if self.verify_state_ == tr_torrent__VerifyState::Active {
            //|             return TR_STATUS_CHECK;
            return TR_STATUS_CHECK;
            //|         }
        }
        //|
        //|         if (verify_state_ == VerifyState::Queued)
        //|         {
        if self.verify_state_ == tr_torrent__VerifyState::Queued {
            //|             return TR_STATUS_CHECK_WAIT;
            return TR_STATUS_CHECK_WAIT;
            //|         }
        }
        //|
        //|         if (is_running())
        //|         {
        if self.is_running() {
            //|             return is_done() ? TR_STATUS_SEED : TR_STATUS_DOWNLOAD;
            return if self.is_done() {
                TR_STATUS_SEED
            } else {
                TR_STATUS_DOWNLOAD
            };
            //|         }
        }
        //|
        //|         if (is_queued(TR_UP) && session->queueEnabled(TR_UP))
        //|         {
        if self.is_queued(TR_UP) && self.session_ref().queueEnabled(TR_UP) {
            //|             return TR_STATUS_SEED_WAIT;
            return TR_STATUS_SEED_WAIT;
            //|         }
        }
        //|
        //|         if (is_queued(TR_DOWN) && session->queueEnabled(TR_DOWN))
        //|         {
        if self.is_queued(TR_DOWN) && self.session_ref().queueEnabled(TR_DOWN) {
            //|             return TR_STATUS_DOWNLOAD_WAIT;
            return TR_STATUS_DOWNLOAD_WAIT;
            //|         }
        }
        //|
        //|         return TR_STATUS_STOPPED;
        TR_STATUS_STOPPED
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& labels() const noexcept
//|     {
impl tr_torrent {
    pub fn labels(&self) -> &tr_torrent__labels_t {
        //|         return labels_;
        &self.labels_
        //|     }
    }
}
//|
//|     void set_labels(labels_t const& new_labels);
// [no-equivalent: declaration; definition in source section]
//|
//|     /** Return the mime-type (e.g. "audio/x-flac") that matches more of the
//|         torrent's content than any other mime-type. */
//|     [[nodiscard]] std::string_view primary_mime_type() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_sequential_download(bool is_sequential) noexcept
//|     {
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S8c: raw receiver: the flush may fail and stop this torrent inline (tr_ioWrite's
    // error step writes it through the table), so no reference to it may be protected across the call.
    /// # Safety
    /// `this` must be a live torrent with no reference to it live across the call (the flush may stop it). `this` is the
    /// session-table (root) pointer, or a pointer derived from the caller's own `&mut` when no stop can run (bootstrapping).
    // SAFETY: the caller upholds the `# Safety` contract above
    pub(crate) unsafe fn set_sequential_download_queued(
        this: *mut tr_torrent,
        is_sequential: bool,
    ) {
        // SAFETY: this is live (contract); every borrow of it ends with its statement, so none is live at the flush
        unsafe {
            //|         if (is_sequential != sequential_download_)
            //|         {
            if is_sequential != (*this).sequential_download_ {
                //|             if (is_sequential)
                //|             {
                if is_sequential {
                    //|                 session->flush_torrent_files(id());
                    tr_session::flush_torrent_files((*this).session, (*this).id());
                    //|             }
                }
                //|             sequential_download_ = is_sequential;
                (*this).sequential_download_ = is_sequential;
                //|             sequential_download_changed_.emit(this, is_sequential);
                // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
                (*this).pending_signals_.push_back(
                    tr_torrent__PendingSignal::SequentialDownloadChanged(is_sequential),
                );
                //|             set_dirty();
                (*this).set_dirty(true);
                //|         }
            }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_sequential_download() const noexcept
//|     {
impl tr_torrent {
    pub fn is_sequential_download(&self) -> bool {
        //|         return sequential_download_;
        self.sequential_download_
        //|     }
    }
}
//|
//|     bool set_sequential_download_from_piece(tr_piece_index_t piece) noexcept
//|     {
impl tr_torrent {
    pub fn set_sequential_download_from_piece_queued(&mut self, piece: tr_piece_index_t) -> bool {
        //|         auto const is_valid = piece < piece_count();
        let is_valid = piece < self.piece_count();
        //|         if (is_valid && piece != sequential_download_from_piece_)
        //|         {
        if is_valid && piece != self.sequential_download_from_piece_ {
            //|             sequential_download_from_piece_ = piece;
            self.sequential_download_from_piece_ = piece;
            //|             sequential_download_from_piece_changed_.emit(this, piece);
            // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
            self.pending_signals_
                .push_back(tr_torrent__PendingSignal::SequentialDownloadFromPieceChanged(piece));
            //|             return true;
            return true;
            //|         }
        }
        //|         return false;
        false
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto sequential_download_from_piece() const noexcept
//|     {
impl tr_torrent {
    pub fn sequential_download_from_piece(&self) -> tr_piece_index_t {
        //|         return sequential_download_from_piece_;
        self.sequential_download_from_piece_
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool is_running() const noexcept
//|     {
impl tr_torrent {
    pub fn is_running(&self) -> bool {
        //|         return is_running_;
        return self.is_running_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_stopping() const noexcept
//|     {
impl tr_torrent {
    pub fn is_stopping(&self) -> bool {
        //|         return is_stopping_;
        return self.is_stopping_;
        //|     }
    }
}
//|
//|     constexpr void stop_soon() noexcept
//|     {
impl tr_torrent {
    pub fn stop_soon(&mut self) {
        //|         is_stopping_ = true;
        self.is_stopping_ = true;
        //|     }
    }
}
//|
//|     void start(bool bypass_queue, std::optional<bool> has_any_local_data);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto has_changed_since(time_t when) const noexcept
//|     {
impl tr_torrent {
    pub fn has_changed_since(&self, when: i64) -> bool {
        //|         return date_changed_ > when;
        return self.date_changed_ > when;
        //|     }
    }
}
//|
//|     void set_bandwidth_group(std::string_view group_name) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto get_priority() const noexcept
//|     {
impl tr_torrent {
    pub fn get_priority(&self) -> tr_priority_t {
        //|         return bandwidth().get_priority();
        return self.bandwidth__2().get_priority();
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& bandwidth_group() const noexcept
//|     {
impl tr_torrent {
    pub fn bandwidth_group(&self) -> &tr_interned_string {
        //|         return bandwidth_group_;
        return &self.bandwidth_group_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto peer_limit() const noexcept
//|     {
impl tr_torrent {
    pub fn peer_limit(&self) -> u16 {
        //|         return max_connected_peers_;
        return self.max_connected_peers_;
        //|     }
    }
}
//|
//|     constexpr void set_peer_limit(uint16_t val) noexcept
//|     {
impl tr_torrent {
    pub fn set_peer_limit(&mut self, val: u16) {
        //|         if (max_connected_peers_ != val)
        //|         {
        if self.max_connected_peers_ != val {
            //|             max_connected_peers_ = val;
            self.max_connected_peers_ = val;
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     // --- idleness
//|
//|     void set_idle_limit_mode(tr_idlelimit mode) noexcept
//|     {
impl tr_torrent {
    pub fn set_idle_limit_mode(&mut self, mode: tr_idlelimit) {
        //|         auto const is_valid = mode == TR_IDLELIMIT_GLOBAL || mode == TR_IDLELIMIT_SINGLE || mode == TR_IDLELIMIT_UNLIMITED;
        let is_valid = mode == TR_IDLELIMIT_GLOBAL
            || mode == TR_IDLELIMIT_SINGLE
            || mode == TR_IDLELIMIT_UNLIMITED;
        //|         TR_ASSERT(is_valid);
        // [deviation: torrent.588] BUG-12 (X-DEBUG-ASSERTS): no TR_ASSERT here; an invalid mode is rejected by the check below in every build (a debug build aborted)
        //|         if (idle_limit_mode_ != mode && is_valid)
        //|         {
        if self.idle_limit_mode_ != mode && is_valid {
            //|             idle_limit_mode_ = mode;
            self.idle_limit_mode_ = mode;
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto idle_limit_mode() const noexcept
//|     {
impl tr_torrent {
    pub fn idle_limit_mode(&self) -> tr_idlelimit {
        //|         return idle_limit_mode_;
        return self.idle_limit_mode_;
        //|     }
    }
}
//|
//|     constexpr void set_idle_limit_minutes(uint16_t idle_minutes) noexcept
//|     {
impl tr_torrent {
    pub fn set_idle_limit_minutes(&mut self, idle_minutes: u16) {
        //|         if ((idle_limit_minutes_ != idle_minutes) && (idle_minutes > 0))
        //|         {
        if (self.idle_limit_minutes_ != idle_minutes) && (idle_minutes > 0) {
            //|             idle_limit_minutes_ = idle_minutes;
            self.idle_limit_minutes_ = idle_minutes;
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto idle_limit_minutes() const noexcept
//|     {
impl tr_torrent {
    pub fn idle_limit_minutes(&self) -> u16 {
        //|         return idle_limit_minutes_;
        return self.idle_limit_minutes_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr std::optional<size_t> idle_seconds(time_t now) const noexcept
//|     {
impl tr_torrent {
    pub fn idle_seconds(&self, now: i64) -> Option<usize> {
        //|         auto const activity = this->activity();
        let activity = self.activity();
        //|
        //|         if (activity == TR_STATUS_DOWNLOAD || activity == TR_STATUS_SEED)
        //|         {
        if activity == TR_STATUS_DOWNLOAD || activity == TR_STATUS_SEED {
            //|             if (auto const latest = std::max(date_started_, date_active_); latest != 0)
            //|             {
            {
                let latest = std::cmp::max(self.date_started_, self.date_active_);
                if latest != 0 {
                    //|                 return static_cast<size_t>(std::max(now - latest, time_t{ 0 }));
                    return Some(std::cmp::max(now - latest, 0) as usize);
                    //|             }
                }
            }
        }
        //|         }
        //|
        //|         return {};
        return None;
        //|     }
    }
}
//|
//|     // --- seed ratio
//|
//|     constexpr void set_seed_ratio_mode(tr_ratiolimit mode) noexcept
//|     {
impl tr_torrent {
    pub fn set_seed_ratio_mode(&mut self, mode: tr_ratiolimit) {
        //|         auto const is_valid = mode == TR_RATIOLIMIT_GLOBAL || mode == TR_RATIOLIMIT_SINGLE || mode == TR_RATIOLIMIT_UNLIMITED;
        let is_valid = mode == TR_RATIOLIMIT_GLOBAL
            || mode == TR_RATIOLIMIT_SINGLE
            || mode == TR_RATIOLIMIT_UNLIMITED;
        //|         TR_ASSERT(is_valid);
        // [deviation: torrent.588] BUG-12 (X-DEBUG-ASSERTS): no TR_ASSERT here; an invalid mode is rejected by the check below in every build (a debug build aborted)
        //|         if (seed_ratio_mode_ != mode && is_valid)
        //|         {
        if self.seed_ratio_mode_ != mode && is_valid {
            //|             seed_ratio_mode_ = mode;
            self.seed_ratio_mode_ = mode;
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto seed_ratio_mode() const noexcept
//|     {
impl tr_torrent {
    pub fn seed_ratio_mode(&self) -> tr_ratiolimit {
        //|         return seed_ratio_mode_;
        return self.seed_ratio_mode_;
        //|     }
    }
}
//|
//|     constexpr void set_seed_ratio(double desired_ratio)
//|     {
impl tr_torrent {
    pub fn set_seed_ratio(&mut self, desired_ratio: f64) {
        //|         if (static_cast<int>(seed_ratio_ * 100.0) != static_cast<int>(desired_ratio * 100.0))
        //|         {
        if (self.seed_ratio_ as f64 * 100.0) as i32 != (desired_ratio * 100.0) as i32 {
            //|             seed_ratio_ = desired_ratio;
            self.seed_ratio_ = desired_ratio as f32;
            //|             set_dirty();
            self.set_dirty(true);
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] auto seed_ratio() const noexcept
//|     {
impl tr_torrent {
    pub fn seed_ratio(&self) -> f32 {
        //|         return seed_ratio_;
        return self.seed_ratio_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr std::optional<double> effective_seed_ratio() const noexcept
//|     {
impl tr_torrent {
    pub fn effective_seed_ratio(&self) -> Option<f64> {
        //|         auto const mode = seed_ratio_mode();
        let mode = self.seed_ratio_mode();
        //|
        //|         if (mode == TR_RATIOLIMIT_SINGLE)
        //|         {
        if mode == TR_RATIOLIMIT_SINGLE {
            //|             return seed_ratio_;
            return Some(self.seed_ratio_ as f64);
            //|         }
        }
        //|
        //|         if (mode == TR_RATIOLIMIT_GLOBAL && session->isRatioLimited())
        //|         {
        if mode == TR_RATIOLIMIT_GLOBAL && self.session_ref().isRatioLimited() {
            //|             return session->desiredRatio();
            return Some(self.session_ref().desiredRatio());
            //|         }
        }
        //|
        //|         return {};
        return None;
        //|     }
    }
}
//|
//|     // ---
//|
//|     void do_idle_work()
//|     {
impl tr_torrent {
    // [deviation: torrent.557] RW-27: the receiver is the raw `this: *mut tr_torrent` (peer_mgr.rs bandwidth_pulse calls it with the torrent pointer): the completeness recheck (client callback) and the stop (`stop_now` re-enters the swarm and the wishlist) run with no `&mut tr_torrent` live. The torrent's own fields are read through call-scoped reborrows.
    // SAFETY: the caller passes a live torrent; no reference to it is live across the call
    pub unsafe fn do_idle_work_queued(this: *mut tr_torrent) {
        //|         if (needs_completeness_check_)
        //|         {
        // SAFETY: this is the live torrent the caller passed; the reborrow ends with the statement.
        if unsafe { (*this).needs_completeness_check_ } {
            //|             needs_completeness_check_ = false;
            // SAFETY: as above
            unsafe { (*this).needs_completeness_check_ = false };
            //|             recheck_completeness();
            // [deviation: torrent.590] BUG-86: the completeness callback may remove the torrent; see `registration`
            // SAFETY: as above
            let reg = unsafe { (*this).registration() };
            // SAFETY: as above; the callee takes the raw pointer and re-derives its own call-scoped references
            unsafe { tr_torrent::recheck_completeness_queued(this) };
            if tr_torrent::registered_torrent_gone(reg) {
                return;
            }
            //|         }
        }
        //|
        //|         if (is_stopping_)
        //|         {
        // SAFETY: this is live (not removed, checked above); the reborrow ends with the statement.
        if unsafe { (*this).is_stopping_ } {
            //|             tr_torrentStop(this);
            // SAFETY: as above; tr_torrentStop takes the raw pointer
            unsafe { tr_torrentStop(this) };
            //|         }
        }
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto announce_key() const noexcept
//|     {
impl tr_torrent {
    pub fn announce_key(&self) -> tr_announce_key_t {
        //|         return announce_key_;
        return self.announce_key_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr tr_peer_id_t const& peer_id() const noexcept
//|     {
impl tr_torrent {
    pub fn peer_id(&self) -> &tr_peer_id_t {
        //|         return peer_id_;
        return &self.peer_id_;
        //|     }
    }
}
//|
//|     void on_block_received(tr_block_index_t block);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto& error() noexcept
//|     {
impl tr_torrent {
    pub fn error(&mut self) -> &mut tr_torrent__Error {
        //|         return error_;
        return &mut self.error_;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& error() const noexcept
//|     {
impl tr_torrent {
    pub fn error__2(&self) -> &tr_torrent__Error {
        //|         return error_;
        return &self.error_;
        //|     }
    }
}
//|
//|     void stop_if_seed_limit_reached();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto obfuscated_hash_equals(tr_sha1_digest_t const& test) const noexcept
//|     {
impl tr_torrent {
    pub fn obfuscated_hash_equals(&self, test: &tr_sha1_digest_t) -> bool {
        //|         return obfuscated_hash_ == test;
        return self.obfuscated_hash_ == *test;
        //|     }
    }
}
//|
//|     // --- queue position
//|
//|     [[nodiscard]] auto queue_position() const noexcept
//|     {
impl tr_torrent {
    pub fn queue_position(&self) -> usize {
        //|         return session->torrent_queue().get_pos(id());
        // SAFETY: self.session is the live session that owns this torrent, as upstream; RW-19b Q: a shared place access to the queue field (`get_pos(&self)`), no whole-session retag
        return unsafe { (*self.session).torrent_queue_.get_pos(self.id()) };
        //|     }
    }
}
//|
//|     void set_queue_position(size_t const new_pos) // NOLINT(readability-make-member-function-const)
//|     {
impl tr_torrent {
    // [deviation: torrent.557] RW-27: the receiver is `&mut self`; the loop below reaches the other torrents of the queue through the session, and this torrent through `self` (the session lookup of its own id is only compared, never dereferenced).
    pub fn set_queue_position(&mut self, new_pos: usize) {
        //|         for (auto const& changed_id : session->torrent_queue().set_pos(id(), new_pos))
        //|         {
        // SAFETY: self.session is the live session that owns this torrent, as upstream; the queue is not a field of the torrent; RW-19b Qs: a place access to the queue field, the `&mut` of it ends with this statement
        let changed_ids = unsafe { (*self.session).torrent_queue_.set_pos(self.id(), new_pos) };
        for changed_id in changed_ids.iter().copied() {
            //|             if (auto* const tor = session->torrents().get(changed_id))
            //|             {
            {
                let tor = self.session_ref().torrents__2().get(changed_id);
                if !tor.is_null() {
                    //|                 tor->mark_changed();
                    if std::ptr::eq(tor as *const tr_torrent, self as *const tr_torrent) {
                        self.mark_changed();
                    } else {
                        // SAFETY: tor is a live torrent of the session other than self, as upstream.
                        unsafe { (*tor).mark_changed() };
                    }
                    //|             }
                }
            }
            //|         }
        }
        //|     }
    }
}
//|
//|     static constexpr struct
//|     {
//|         bool operator()(tr_torrent const* a, tr_torrent const* b) const noexcept
//|         {
impl tr_torrent__CompareQueuePosition {
    // BUG-13 (DEFERRED): the queue sorts raw torrent pointers (set_queue_position re-enters the session), so the comparator keeps the pointers; crate-private.
    pub(crate) fn operator_call(&self, a: *const tr_torrent, b: *const tr_torrent) -> bool {
        //|             return a->queue_position() < b->queue_position();
        // SAFETY: a and b point at live torrents, as upstream.
        return unsafe { (*a).queue_position() < (*b).queue_position() };
        //|         }
    }
}
//|     } CompareQueuePosition{};
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_torrent__CompareQueuePosition;
impl tr_torrent {
    pub const CompareQueuePosition: tr_torrent__CompareQueuePosition =
        tr_torrent__CompareQueuePosition;
}
//|
//|     // ---
//|
//|     libtransmission::SimpleObservable<tr_torrent*, bool /*because_downloaded_last_piece*/> done_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> got_bad_piece_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> piece_completed_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*> doomed_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*> got_metainfo_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*> started_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*> stopped_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*> swarm_is_all_upload_only_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, bool> files_wanted_changed_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_file_index_t const*, tr_file_index_t, tr_priority_t> priority_changed_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*, bool> sequential_download_changed_;
// [no-equivalent: field; see struct tr_torrent below]
//|     libtransmission::SimpleObservable<tr_torrent*, tr_piece_index_t> sequential_download_from_piece_changed_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     CumulativeCount bytes_corrupt_;
// [no-equivalent: field; see struct tr_torrent below]
//|     CumulativeCount bytes_downloaded_;
// [no-equivalent: field; see struct tr_torrent below]
//|     CumulativeCount bytes_uploaded_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_session* session = nullptr;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_torrent_announcer* torrent_announcer = nullptr;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_swarm* swarm = nullptr;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     time_t lpdAnnounceAt = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|
//| private:
// [no-equivalent: access specifier]
//|     friend bool tr_torrentSetMetainfoFromFile(tr_torrent* tor, tr_torrent_metainfo const* metainfo, char const* filename);
// [no-equivalent: friend]
//|     friend tr_file_view tr_torrentFile(tr_torrent const* tor, tr_file_index_t file);
// [no-equivalent: friend]
//|     friend tr_stat const* tr_torrentStat(tr_torrent* tor);
// [no-equivalent: friend]
//|     friend tr_torrent* tr_torrentNew(tr_ctor* ctor, tr_torrent** setme_duplicate_of);
// [no-equivalent: friend]
//|     friend uint64_t tr_torrentGetBytesLeftToAllocate(tr_torrent const* tor);
// [no-equivalent: friend]
//|     friend void tr_torrentFreeInSessionThread(tr_torrent* tor);
// [no-equivalent: friend]
//|     friend void tr_torrentRemoveInSessionThread(
// [no-equivalent: friend]
//|         tr_torrent* tor,
// [no-equivalent: friend]
//|         bool delete_flag,
// [no-equivalent: friend]
//|         tr_fileFunc delete_func,
// [no-equivalent: friend]
//|         void* delete_user_data);
// [no-equivalent: friend]
//|     friend void tr_torrentRemove(tr_torrent* tor, bool delete_flag, tr_fileFunc delete_func, void* delete_user_data);
// [no-equivalent: friend]
//|     friend void tr_torrentSetDownloadDir(tr_torrent* tor, char const* path);
// [no-equivalent: friend]
//|     friend void tr_torrentSetPriority(tr_torrent* tor, tr_priority_t priority);
// [no-equivalent: friend]
//|     friend void tr_torrentStart(tr_torrent* tor);
// [no-equivalent: friend]
//|     friend void tr_torrentStartNow(tr_torrent* tor);
// [no-equivalent: friend]
//|     friend void tr_torrentStop(tr_torrent* tor);
// [no-equivalent: friend]
//|     friend void tr_torrentUseSessionLimits(tr_torrent* tor, bool enabled);
// [no-equivalent: friend]
//|     friend void tr_torrentVerify(tr_torrent* tor);
// [no-equivalent: friend]
//|
//|     enum class VerifyState : uint8_t
// [no-equivalent: enumerator or enum header; see tr_torrent__VerifyState below]
//|     {
// [no-equivalent: enumerator or enum header; see tr_torrent__VerifyState below]
//|         None,
// [no-equivalent: enumerator or enum header; see tr_torrent__VerifyState below]
//|         Queued,
// [no-equivalent: enumerator or enum header; see tr_torrent__VerifyState below]
//|         Active
// [no-equivalent: enumerator or enum header; see tr_torrent__VerifyState below]
//|     };
// [no-equivalent: enumerator or enum header; see tr_torrent__VerifyState below]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_torrent__VerifyState(pub u8);
impl tr_torrent__VerifyState {
    pub const None: tr_torrent__VerifyState = tr_torrent__VerifyState(0);
    pub const Queued: tr_torrent__VerifyState =
        tr_torrent__VerifyState(tr_torrent__VerifyState::None.0 + 1);
    pub const Active: tr_torrent__VerifyState =
        tr_torrent__VerifyState(tr_torrent__VerifyState::Queued.0 + 1);
}
//|
//|     // Tracks a torrent's error state, either local (e.g. file IO errors)
//|     // or tracker errors (e.g. warnings returned by a tracker).
//|     class Error
//|     {
// [no-equivalent: nested class; see struct tr_torrent__Error below]
//|     public:
// [no-equivalent: access specifier]
//|         [[nodiscard]] constexpr auto empty() const noexcept
//|         {
impl tr_torrent__Error {
    pub fn empty(&self) -> bool {
        //|             return error_type_ == TR_STAT_OK;
        return self.error_type_ == TR_STAT_OK;
        //|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto error_type() const noexcept
//|         {
impl tr_torrent__Error {
    pub fn error_type(&self) -> tr_stat_errtype {
        //|             return error_type_;
        return self.error_type_;
        //|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto const& announce_url() const noexcept
//|         {
impl tr_torrent__Error {
    pub fn announce_url(&self) -> &tr_interned_string {
        //|             return announce_url_;
        return &self.announce_url_;
        //|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto const& errmsg() const noexcept
//|         {
impl tr_torrent__Error {
    pub fn errmsg(&self) -> &[u8] {
        //|             return errmsg_;
        return &self.errmsg_;
        //|         }
    }
}
//|
//|         void set_tracker_warning(tr_interned_string announce_url, std::string_view errmsg);
// [no-equivalent: declaration; definition in source section]
//|         void set_tracker_error(tr_interned_string announce_url, std::string_view errmsg);
// [no-equivalent: declaration; definition in source section]
//|         void set_local_error(std::string_view errmsg);
// [no-equivalent: declaration; definition in source section]
//|
//|         void clear() noexcept;
// [no-equivalent: declaration; definition in source section]
//|         void clear_if_tracker() noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_interned_string announce_url_; // the source for tracker errors/warnings
// [no-equivalent: field; see struct tr_torrent__Error below]
//|         std::string errmsg_;
// [no-equivalent: field; see struct tr_torrent__Error below]
//|         tr_stat_errtype error_type_ = TR_STAT_OK;
// [no-equivalent: field; see struct tr_torrent__Error below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_torrent__Error {
    announce_url_: tr_interned_string,
    errmsg_: Vec<u8>,
    error_type_: tr_stat_errtype,
}
impl tr_torrent__Error {
    pub fn new() -> Self {
        Self {
            announce_url_: Default::default(),
            errmsg_: Vec::new(),
            error_type_: TR_STAT_OK,
        }
    }
}
impl Default for tr_torrent__Error {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     // Helper class to smooth out speed estimates.
//|     // Used to prevent temporary speed changes from skewing the ETA too much.
//|     class SimpleSmoothedSpeed
//|     {
// [no-equivalent: nested class; see struct tr_torrent__SimpleSmoothedSpeed below]
//|     public:
// [no-equivalent: access specifier]
//|         constexpr auto update(uint64_t time_msec, Speed speed)
//|         {
impl tr_torrent__SimpleSmoothedSpeed {
    pub fn update(&mut self, time_msec: u64, speed: Speed) -> Speed {
        //|             // If the old speed is too old, just replace it
        //|             if (timestamp_msec_ + MaxAgeMSec <= time_msec)
        //|             {
        if self.timestamp_msec_.wrapping_add(Self::MaxAgeMSec as u64) <= time_msec {
            //|                 timestamp_msec_ = time_msec;
            self.timestamp_msec_ = time_msec;
            //|                 speed_ = speed;
            self.speed_ = speed;
        //|             }
        } else if self
            .timestamp_msec_
            .wrapping_add(Self::MinUpdateMSec as u64)
            <= time_msec
        {
            //|
            //|             // To prevent the smoothing from being overwhelmed by frequent calls
            //|             // to update(), do nothing if not enough time elapsed since last update.
            //|             else if (timestamp_msec_ + MinUpdateMSec <= time_msec)
            //|             {
            //|                 timestamp_msec_ = time_msec;
            self.timestamp_msec_ = time_msec;
            //|                 speed_ = (speed_ * 4U + speed) / 5U;
            self.speed_ = self
                .speed_
                .operator_mul(4)
                .operator_add(&speed)
                .operator_div(5);
            //|             }
        }
        //|
        //|             return speed_;
        return self.speed_;
        //|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         static auto constexpr MaxAgeMSec = 4000U;
impl tr_torrent__SimpleSmoothedSpeed {
    pub const MaxAgeMSec: u32 = 4000;
}
//|         static auto constexpr MinUpdateMSec = 800U;
impl tr_torrent__SimpleSmoothedSpeed {
    pub const MinUpdateMSec: u32 = 800;
}
//|
//|         uint64_t timestamp_msec_ = {};
// [no-equivalent: field; see struct tr_torrent__SimpleSmoothedSpeed below]
//|         Speed speed_;
// [no-equivalent: field; see struct tr_torrent__SimpleSmoothedSpeed below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_torrent__SimpleSmoothedSpeed {
    timestamp_msec_: u64,
    speed_: Speed,
}
impl tr_torrent__SimpleSmoothedSpeed {
    pub fn new() -> Self {
        Self {
            timestamp_msec_: 0,
            speed_: Speed::new(),
        }
    }
}
impl Default for tr_torrent__SimpleSmoothedSpeed {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     [[nodiscard]] constexpr auto seconds_downloading(time_t now) const noexcept
//|     {
impl tr_torrent {
    pub fn seconds_downloading(&self, now: i64) -> i64 {
        //|         auto n_secs = seconds_downloading_before_current_start_;
        let mut n_secs = self.seconds_downloading_before_current_start_;
        //|
        //|         if (is_running())
        //|         {
        if self.is_running() {
            //|             if (date_done_ > date_started_)
            //|             {
            if self.date_done_ > self.date_started_ {
                //|                 n_secs += date_done_ - date_started_;
                n_secs += self.date_done_ - self.date_started_;
            //|             }
            } else if self.date_done_ == 0 {
                //|             else if (date_done_ == time_t{})
                //|             {
                //|                 n_secs += now - date_started_;
                n_secs += now - self.date_started_;
                //|             }
            }
            //|         }
        }
        //|
        //|         return n_secs;
        return n_secs;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto seconds_seeding(time_t now) const noexcept
//|     {
impl tr_torrent {
    pub fn seconds_seeding(&self, now: i64) -> i64 {
        //|         auto n_secs = seconds_seeding_before_current_start_;
        let mut n_secs = self.seconds_seeding_before_current_start_;
        //|
        //|         if (is_running())
        //|         {
        if self.is_running() {
            //|             if (date_done_ > date_started_)
            //|             {
            if self.date_done_ > self.date_started_ {
                //|                 n_secs += now - date_done_;
                n_secs += now - self.date_done_;
            //|             }
            } else if self.date_done_ != 0 {
                //|             else if (date_done_ != time_t{})
                //|             {
                //|                 n_secs += now - date_started_;
                n_secs += now - self.date_started_;
                //|             }
            }
            //|         }
        }
        //|
        //|         return n_secs;
        return n_secs;
        //|     }
    }
}
//|
//|     [[nodiscard]] bool check_piece(tr_piece_index_t piece) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr std::optional<uint16_t> effective_idle_limit_minutes() const noexcept
//|     {
impl tr_torrent {
    pub fn effective_idle_limit_minutes(&self) -> Option<u16> {
        //|         auto const mode = idle_limit_mode();
        let mode = self.idle_limit_mode();
        //|
        //|         if (mode == TR_IDLELIMIT_SINGLE)
        //|         {
        if mode == TR_IDLELIMIT_SINGLE {
            //|             return idle_limit_minutes();
            return Some(self.idle_limit_minutes());
            //|         }
        }
        //|
        //|         if (mode == TR_IDLELIMIT_GLOBAL && session->isIdleLimited())
        //|         {
        if mode == TR_IDLELIMIT_GLOBAL && self.session_ref().isIdleLimited() {
            //|             return session->idleLimitMinutes();
            return Some(self.session_ref().idleLimitMinutes() as u16);
            //|         }
        }
        //|
        //|         return {};
        return None;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr std::optional<size_t> idle_seconds_left(time_t now) const noexcept
//|     {
impl tr_torrent {
    pub fn idle_seconds_left(&self, now: i64) -> Option<usize> {
        //|         auto const idle_limit_minutes = effective_idle_limit_minutes();
        let idle_limit_minutes = self.effective_idle_limit_minutes();
        //|         if (!idle_limit_minutes)
        //|         {
        let Some(idle_limit_minutes) = idle_limit_minutes else {
            //|             return {};
            return None;
            //|         }
        };
        //|
        //|         auto const idle_seconds = this->idle_seconds(now);
        let idle_seconds = self.idle_seconds(now);
        //|         if (!idle_seconds)
        //|         {
        let Some(idle_seconds) = idle_seconds else {
            //|             return {};
            return None;
            //|         }
        };
        //|
        //|         auto const idle_limit_seconds = size_t{ *idle_limit_minutes } * 60U;
        let idle_limit_seconds = (idle_limit_minutes as usize).wrapping_mul(60);
        //|         return idle_limit_seconds > *idle_seconds ? idle_limit_seconds - *idle_seconds : 0U;
        return Some(idle_limit_seconds.saturating_sub(idle_seconds));
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr bool is_piece_transfer_allowed(tr_direction direction) const noexcept
//|     {
impl tr_torrent {
    pub fn is_piece_transfer_allowed(&self, direction: tr_direction) -> bool {
        //|         if (uses_speed_limit(direction) && speed_limit(direction).is_zero())
        //|         {
        if self.uses_speed_limit(direction) && self.speed_limit(direction).is_zero() {
            //|             return false;
            return false;
            //|         }
        }
        //|
        //|         if (uses_session_limits())
        //|         {
        if self.uses_session_limits() {
            //|             if (auto const limit = session->active_speed_limit(direction); limit && limit->is_zero())
            //|             {
            {
                let limit = self.session_ref().active_speed_limit(direction);
                if limit.as_ref().is_some_and(|l| l.is_zero()) {
                    //|                 return false;
                    return false;
                    //|             }
                }
            }
            //|         }
        }
        //|
        //|         return true;
        return true;
        //|     }
    }
}
//|
//|     constexpr void set_needs_completeness_check() noexcept
//|     {
impl tr_torrent {
    pub fn set_needs_completeness_check(&mut self) {
        //|         needs_completeness_check_ = true;
        self.needs_completeness_check_ = true;
        //|     }
    }
}
//|
//|     void set_files_wanted(tr_file_index_t const* files, size_t n_files, bool wanted, bool is_bootstrapping)
//|     {
impl tr_torrent {
    // BUG-55c: the raw `files` range is read here (it moved from the file_piece_map setter)
    // [deviation: torrent.557] RW-19b S7e (form E1, D-19050): raw receiver `this: *mut tr_torrent` (BUG-55a / RW-19 home):
    // the recheck may free the torrent through a completeness callback (BUG-86), and the bootstrapping callers
    // (init_files_wanted) pass their own `&mut self` pointer, so a by-id body would write under their protector (N2).
    /// # Safety
    /// `this` must be a live torrent and `files..files+n_files` valid indices; unless `is_bootstrapping`, no reference to
    /// the torrent may be live across the call and the torrent may be freed before this returns.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub(crate) unsafe fn set_files_wanted__2_queued(
        this: *mut tr_torrent,
        files: *const tr_file_index_t,
        n_files: usize,
        wanted: bool,
        is_bootstrapping: bool,
    ) {
        // SAFETY: this is live (contract) and files..files+n_files is the caller's range, as upstream; every `(*this)` reborrow
        // ends with its statement and none is live at recheck_completeness_queued, which may free the torrent (nothing reads it
        // after; the guard holds only the session mutex)
        unsafe {
            //|         auto const lock = unique_lock();
            let lock = tr_torrent::unique_lock(this);
            //|
            //|         files_wanted_.set(files, n_files, wanted);
            (*this)
                .files_wanted_
                .set__2(shim::slice_from_raw_parts(files, n_files), wanted);
            //|         completion_.invalidate_size_when_done();
            (*this).completion_.invalidate_size_when_done();
            //|         files_wanted_changed_.emit(this, files, n_files, wanted);
            // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
            (*this)
                .pending_signals_
                .push_back(tr_torrent__PendingSignal::FilesWantedChanged(
                    (*this).signal_files(files, n_files),
                    wanted,
                ));
            //|
            //|         if (!is_bootstrapping)
            //|         {
            if !is_bootstrapping {
                //|             set_dirty();
                (*this).set_dirty(true);
                //|             recheck_completeness();
                tr_torrent::recheck_completeness_queued(this);
                //|         }
            }
        }
        //|     }
    }
}
//|
//|     void set_verify_state(VerifyState state);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr std::optional<float> verify_progress() const noexcept
//|     {
impl tr_torrent {
    pub fn verify_progress(&self) -> Option<f32> {
        //|         if (verify_state_ == VerifyState::Active)
        //|         {
        if matches!(self.verify_state_, tr_torrent__VerifyState::Active) {
            //|             return verify_progress_;
            return Some(self.verify_progress_);
            //|         }
        }
        //|
        //|         return {};
        return None;
        //|     }
    }
}
//|
//|     // must be called after the torrent's announce list changes.
//|     void on_announce_list_changed();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] TR_CONSTEXPR20 tr_byte_span_t byte_span_for_file(tr_file_index_t file) const
//|     {
impl tr_torrent {
    pub fn byte_span_for_file(&self, file: tr_file_index_t) -> tr_byte_span_t {
        //|         return fpm_.byte_span_for_file(file);
        return self.fpm_.byte_span_for_file(file);
        //|     }
    }
}
//|
//|     bool use_metainfo_from_file(tr_torrent_metainfo const* metainfo, char const* filename, tr_error* error);
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     void set_has_piece(tr_piece_index_t piece, bool has)
//|     {
impl tr_torrent {
    pub fn set_has_piece(&mut self, piece: tr_piece_index_t, has: bool) {
        //|         completion_.set_has_piece(piece, has);
        self.completion_.set_has_piece(piece, has);
        //|     }
    }
}
//|
//|     constexpr void bump_date_changed(time_t when)
//|     {
impl tr_torrent {
    pub fn bump_date_changed(&mut self, when: i64) {
        //|         date_changed_ = std::max(date_changed_, when);
        self.date_changed_ = std::cmp::max(self.date_changed_, when);
        //|     }
    }
}
//|
//|     void mark_changed();
// [no-equivalent: declaration; definition in source section]
//|
//|     constexpr void bump_date_edited(time_t when)
//|     {
impl tr_torrent {
    pub fn bump_date_edited(&mut self, when: i64) {
        //|         date_edited_ = std::max(date_edited_, when);
        self.date_edited_ = std::cmp::max(self.date_edited_, when);
        //|     }
    }
}
//|
//|     void mark_edited();
// [no-equivalent: declaration; definition in source section]
//|
//|     constexpr void set_dirty(bool dirty = true) noexcept
//|     {
impl tr_torrent {
    pub fn set_dirty(&mut self, dirty: bool) {
        //|         is_dirty_ = dirty;
        self.is_dirty_ = dirty;
        //|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_dirty() const noexcept
//|     {
impl tr_torrent {
    pub fn is_dirty(&self) -> bool {
        //|         return is_dirty_;
        return self.is_dirty_;
        //|     }
    }
}
//|
//|     void init(tr_ctor const& ctor);
// [no-equivalent: declaration; definition in source section]
//|
//|     void on_metainfo_updated();
// [no-equivalent: declaration; definition in source section]
//|     void on_metainfo_completed();
// [no-equivalent: declaration; definition in source section]
//|     void on_have_all_metainfo();
// [no-equivalent: declaration; definition in source section]
//|     void on_piece_completed(tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|     void on_piece_failed(tr_piece_index_t piece);
// [no-equivalent: declaration; definition in source section]
//|     void on_file_completed(tr_file_index_t file);
// [no-equivalent: declaration; definition in source section]
//|     void on_tracker_response(tr_tracker_event const* event);
// [no-equivalent: declaration; definition in source section]
//|
//|     void create_empty_files() const;
// [no-equivalent: declaration; definition in source section]
//|     void recheck_completeness();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool use_new_metainfo(tr_error* error);
// [no-equivalent: declaration; definition in source section]
//|
//|     void update_file_path(tr_file_index_t file, std::optional<bool> has_file) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     void set_location_in_session_thread(std::string_view path, bool move_from_old_path, int volatile* setme_state);
// [no-equivalent: declaration; definition in source section]
//|
//|     void rename_path_in_session_thread(
//|         std::string_view oldpath,
//|         std::string_view newname,
//|         tr_torrent_rename_done_func const& callback,
//|         void* callback_user_data);
// [no-equivalent: declaration; definition in source section]
//|
//|     void start_in_session_thread();
// [no-equivalent: declaration; definition in source section]
//|
//|     void stop_now();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool is_new_torrent_a_seed();
// [no-equivalent: declaration; definition in source section]
//|
//|     tr_stat stats_ = {};
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     Error error_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     VerifyDoneCallback verify_done_callback_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     // true iff the piece was verified more recently than any of the piece's
//|     // files' mtimes (file_mtimes_). If checked_pieces_.test(piece) is false,
//|     // it means that piece needs to be checked before its data is used.
//|     tr_bitfield checked_pieces_ = tr_bitfield{ 0 };
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     labels_t labels_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_torrent_metainfo metainfo_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     /* Used when the torrent has been created with a magnet link
//|      * and we're in the process of downloading the metainfo from
//|      * other peers */
//|     std::unique_ptr<tr_metadata_download> metadata_download_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_bandwidth bandwidth_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_completion completion_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_file_piece_map fpm_ = tr_file_piece_map{ metainfo_ };
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     // when Transmission thinks the torrent's files were last changed
//|     std::vector<time_t> file_mtimes_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_interned_string bandwidth_group_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     // Where the files are when the torrent is complete.
//|     tr_interned_string download_dir_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     // Where the files are when the torrent is incomplete.
//|     // a value of TR_KEY_NONE indicates the 'incomplete_dir' feature is unused
//|     tr_interned_string incomplete_dir_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     // Where the files are now.
//|     // Will equal either download_dir or incomplete_dir
//|     tr_interned_string current_dir_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_sha1_digest_t obfuscated_hash_ = {};
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     mutable SimpleSmoothedSpeed eta_speed_;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_files_wanted files_wanted_{ &fpm_ };
// [no-equivalent: field; see struct tr_torrent below]
//|     tr_file_priorities file_priorities_{ &fpm_ };
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     /* If the initiator of the connection receives a handshake in which the
//|      * peer_id does not match the expected peerid, then the initiator is
//|      * expected to drop the connection. Note that the initiator presumably
//|      * received the peer information from the tracker, which includes the
//|      * peer_id that was registered by the peer. The peer_id from the tracker
//|      * and in the handshake are expected to match.
//|      */
//|     tr_peer_id_t peer_id_ = tr_peerIdInit();
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     time_t date_active_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|     time_t date_added_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|     time_t date_changed_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|     time_t date_done_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|     time_t date_edited_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|     time_t date_started_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     time_t seconds_downloading_before_current_start_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|     time_t seconds_seeding_before_current_start_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     float verify_progress_ = -1.0F;
// [no-equivalent: field; see struct tr_torrent below]
//|     float seed_ratio_ = 0.0F;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_announce_key_t announce_key_ = tr_rand_obj<tr_announce_key_t>();
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_torrent_id_t unique_id_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_ratiolimit seed_ratio_mode_ = TR_RATIOLIMIT_GLOBAL;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_idlelimit idle_limit_mode_ = TR_IDLELIMIT_GLOBAL;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     VerifyState verify_state_ = VerifyState::None;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_completeness completeness_ = TR_LEECH;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     uint16_t idle_limit_minutes_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     uint16_t max_connected_peers_ = TrDefaultPeerLimitTorrent;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     bool is_deleting_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|     bool is_dirty_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|     bool is_queued_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|     bool is_running_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|     bool is_stopping_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     bool finished_seeding_by_idle_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     bool needs_completeness_check_ = true;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     bool sequential_download_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     tr_piece_index_t sequential_download_from_piece_ = 0;
// [no-equivalent: field; see struct tr_torrent below]
//|
//|     // start the torrent after all the startup scaffolding is done,
//|     // e.g. fetching metadata from peers and/or verifying the torrent
//|     bool start_when_stable_ = false;
// [no-equivalent: field; see struct tr_torrent below]
//| };
// [deviation: torrent.590] BUG-11c: one entry per signal raised while a mutating method holds `&mut tr_torrent`; the file lists are owned copies (the call's pointer is gone when the queue is drained).
#[derive(Debug)]
pub enum tr_torrent__PendingSignal {
    Done(bool),
    GotBadPiece(tr_piece_index_t),
    PieceCompleted(tr_piece_index_t),
    GotMetainfo,
    SwarmIsAllUploadOnly,
    FilesWantedChanged(Vec<tr_file_index_t>, bool),
    PriorityChanged(Vec<tr_file_index_t>, tr_priority_t),
    SequentialDownloadChanged(bool),
    SequentialDownloadFromPieceChanged(tr_piece_index_t),
}

impl tr_torrent {
    // [deviation: torrent.558] RW-27: the verify-done callback is owned by the caller of its call while it runs, so no `&mut` to the field is live while the callback holds the torrent; it is put back afterwards unless the callback installed a new one.
    fn take_verify_done_callback_(&mut self) -> tr_torrent__VerifyDoneCallback {
        self.verify_done_callback_.take()
    }
    fn restore_verify_done_callback_(&mut self, cb: tr_torrent__VerifyDoneCallback) {
        if self.verify_done_callback_.is_none() {
            self.verify_done_callback_ = cb;
        }
    }
}
impl tr_torrent {
    // [deviation: torrent.590] BUG-11c: owned copy of a `(ptr, n)` file list for the pending queue
    fn signal_files(&self, files: *const tr_file_index_t, n: usize) -> Vec<tr_file_index_t> {
        if files.is_null() || n == 0 {
            return Vec::new();
        }
        // SAFETY: the caller passes `n` valid indices (upstream contract of the set_* calls), copied before the call returns
        unsafe { std::slice::from_raw_parts(files, n) }.to_vec()
    }

    // [deviation: torrent.590] BUG-11c: emits the queued signals in order. Call it with no `&mut tr_torrent` live (a raw
    // pointer or the session thread's own reach). An observer may remove the torrent: once the torrent is registered in the
    // session it is looked up again by id after every emit and the drain stops when it is gone.
    // BUG-13 (DEFERRED raw entry): the drain must run with no `&mut tr_torrent` live, so it cannot take a reference; callers cast their reference to a pointer after its last use.
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub fn emit_pending_signals(tor: *mut tr_torrent) {
        tr_torrent::drain_pending_signals_(tor, true);
    }

    // [deviation: torrent.590] RW-19b S8c (D2): the drain for a caller that holds the torrent's `&mut` (bootstrapping:
    // init_files_wanted and the init-time wrappers): pops and emits through the caller's pointer `this` only and never
    // reads the session table. No observer of the bootstrapping signals can remove the torrent.
    // The drain empties the whole queue, not only the caller's signal: the queue holds only the caller's bootstrapping
    // signals (every other push site drains at once); their only observers are the swarm's wishlist closures, which read
    // no torrent byte without a wishlist.
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub(crate) fn emit_pending_signals_own(this: *mut tr_torrent) {
        tr_torrent::drain_pending_signals_(this, false);
    }

    /// The queue drain; `reresolve`: look the registered torrent up again by id after every emit (emit_pending_signals).
    fn drain_pending_signals_(tor: *mut tr_torrent, reresolve: bool) {
        // SAFETY: tor is the live torrent the caller passes
        let (session, id) = unsafe { ((*tor).session, (*tor).id()) };
        // [deviation: torrent.590] BUG-91: both table reads below hold the session lock (this drain runs off the session thread through
        // tr_torrentSetDownloadDir and the metainfo completion); the guard ends with its statement, never across an emit.
        // SAFETY: session is the live session of the torrent (null only for a torrent not yet in a session); only the table is read, under the session lock
        let registered = reresolve
            && !session.is_null()
            && unsafe {
                let _lock = tr_session::unique_lock(session);
                (*session).torrents_.get(id)
            } == tor;
        let mut tor = tor;
        loop {
            // SAFETY: tor is live (checked below after every emit); the field access ends before the emit
            let Some(sig) = (unsafe { (*tor).pending_signals_.pop_front() }) else {
                return;
            };
            // SAFETY: tor is live; the emits take the signal field by shared reference and no reference into the torrent is held, so an observer may reach the torrent by id
            unsafe {
                match sig {
                    tr_torrent__PendingSignal::Done(recent) => (*tor).done_.emit((id, recent)),
                    tr_torrent__PendingSignal::GotBadPiece(p) => {
                        (*tor).got_bad_piece_.emit((tor, p))
                    }
                    tr_torrent__PendingSignal::PieceCompleted(p) => {
                        (*tor).piece_completed_.emit((tor, p))
                    }
                    tr_torrent__PendingSignal::GotMetainfo => (*tor).got_metainfo_.emit((id,)),
                    tr_torrent__PendingSignal::SwarmIsAllUploadOnly => {
                        (*tor).swarm_is_all_upload_only_.emit((id,))
                    }
                    tr_torrent__PendingSignal::FilesWantedChanged(f, wanted) => (*tor)
                        .files_wanted_changed_
                        .emit((tor, f.as_ptr(), f.len(), wanted)),
                    tr_torrent__PendingSignal::PriorityChanged(f, pri) => (*tor)
                        .priority_changed_
                        .emit((tor, f.as_ptr(), f.len(), pri)),
                    tr_torrent__PendingSignal::SequentialDownloadChanged(on) => {
                        (*tor).sequential_download_changed_.emit((tor, on))
                    }
                    tr_torrent__PendingSignal::SequentialDownloadFromPieceChanged(p) => (*tor)
                        .sequential_download_from_piece_changed_
                        .emit((tor, p)),
                }
            }
            if registered {
                // SAFETY: session is live (see above); only the table is read, under the session lock (BUG-91)
                tor = unsafe {
                    let _lock = tr_session::unique_lock(session);
                    (*session).torrents_.get(id)
                };
                if tor.is_null() {
                    return;
                }
            }
        }
    }
}

// [deviation: torrent.590] BUG-86: a client callback run synchronously on the session thread (ratio/idle limit, completeness) may call
// tr_torrentRemove, which frees the torrent at once (upstream torrent.cc:488, :1857ff then read the freed torrent). The callers snapshot
// `registration()` before the callback and ask `registered_torrent_gone` after it; they return without touching the torrent when it is gone.
impl tr_torrent {
    /// (session, id, registered): `registered` is true when the session's table holds this very torrent.
    pub(crate) fn registration(&self) -> (*mut tr_session, tr_torrent_id_t, bool) {
        let session = self.session;
        let id = self.id();
        // [deviation: torrent.594] BUG-91: the table read holds the session lock (this is reached off the session thread through
        // tr_torrentSetDownloadDir and the metainfo completion); the table's writers (add, remove) hold it too. The guard owns an
        // `Arc` of the mutex, so it borrows nothing of the session or the torrent, and ends with the statement.
        let registered = !session.is_null() && {
            let _lock = self.session_ref().session_lock();
            self.session_ref().torrents__2().get(id) == self as *const tr_torrent as *mut tr_torrent
        };
        (session, id, registered)
    }
    /// True when a torrent that was registered before a client callback is no longer in the session's table.
    // [deviation: torrent.594] BUG-86: upstream has no such check; it reads the freed torrent after the callback (torrent.cc:488, :1857)
    pub(crate) fn registered_torrent_gone(reg: (*mut tr_session, tr_torrent_id_t, bool)) -> bool {
        let (session, id, registered) = reg;
        // [deviation: torrent.594] BUG-91: the table read holds the session lock (off-thread callers, see `registration`)
        // SAFETY: session is the live session (it outlives its torrents); only the table is read, under the session lock
        registered
            && unsafe {
                let _lock = tr_session::unique_lock(session);
                (*session).torrents_.get(id)
            }
            .is_null()
    }
}

// [deviation: torrent.590] BUG-11c: the old entry points of the methods above. They run the queuing variant and then drain the
// queue at once, as before; they are for callers that cannot drain themselves (constructor paths, peer_msgs.rs, resume.rs, tests).
// A caller that holds a raw torrent pointer calls the `_queued` variant and then `emit_pending_signals`.
// RW-19b S8c (review F1): `set_sequential_download`, `set_sequential_download_from_piece`, `set_file_priorities` and
// `set_file_priority` are for bootstrapping only (constructor and resume paths): no wishlist (not started) and no cached
// block (no flush IO, so no stop). They drain through the caller's own pointer (emit_pending_signals_own). Runtime callers
// use the raw `_queued` fn and `emit_pending_signals`.
impl tr_torrent {
    /// Bootstrapping only: no wishlist and no cached block (see above).
    pub(crate) fn set_sequential_download(&mut self, is_sequential: bool) {
        let this = self as *mut tr_torrent;
        // SAFETY: this comes from the caller's `&mut self` and is the only access during the call; bootstrapping: no cached block, so the flush writes nothing and cannot stop the torrent
        unsafe { tr_torrent::set_sequential_download_queued(this, is_sequential) };
        tr_torrent::emit_pending_signals_own(this);
    }
    /// Bootstrapping only: no wishlist (see above).
    pub(crate) fn set_sequential_download_from_piece(&mut self, piece: tr_piece_index_t) -> bool {
        let r = self.set_sequential_download_from_piece_queued(piece);
        tr_torrent::emit_pending_signals_own(self as *mut tr_torrent);
        r
    }
    // [deviation: torrent.557] RW-19b S8c: raw receiver (test-only, c37): a completeness callback may free the torrent.
    /// # Safety
    /// `this` must be a live torrent with no reference to it live across the call; it may be freed before this returns.
    /// `this` is the session-table (root) pointer, or a pointer derived from the caller's own `&mut` when no stop can run
    /// (bootstrapping).
    // SAFETY: the caller upholds the `# Safety` contract above
    pub unsafe fn do_idle_work(this: *mut tr_torrent) {
        // [deviation: torrent.590] BUG-86: a completeness callback inside the call may remove the torrent; nothing is drained then
        // SAFETY: this is live (contract); the registration read ends with its statement; the pulse's raw form follows
        let reg = unsafe {
            let reg = (*this).registration();
            tr_torrent::do_idle_work_queued(this);
            reg
        };
        if !tr_torrent::registered_torrent_gone(reg) {
            tr_torrent::emit_pending_signals(this);
        }
    }
    // RW-19b S7e: `set_files_wanted__2(&mut self)` (registration, the queued call, the BUG-86 gone check, the drain) is
    // folded into the raw `set_files_wanted` and `init_files_wanted`; `set_files_wanted_queued(&mut self)` is gone, its
    // callers (tr_torrentSetFileDLs, rpcimpl set_file_dls) call the raw queued fn with `false`.
    // RW-19b S7b: `recheck_completeness(&mut self)` (registration, the raw recheck, the BUG-86 gone check, the drain) is
    // inlined at its two callers, the raw set_download_dir and on_metainfo_completed.
    /// Bootstrapping only: no wishlist (see above).
    pub(crate) fn set_file_priorities(
        &mut self,
        files: *const tr_file_index_t,
        file_count: tr_file_index_t,
        priority: tr_priority_t,
    ) {
        self.set_file_priorities_queued(files, file_count, priority);
        tr_torrent::emit_pending_signals_own(self as *mut tr_torrent);
    }
    pub fn on_tracker_response(&mut self, event: &tr_tracker_event) {
        self.on_tracker_response_queued(event);
        tr_torrent::emit_pending_signals(self as *mut tr_torrent);
    }
    /// RW-19b S8b: by id (tests: move_test, c37); the queued call, then the drain of the torrent if it is still in the table.
    #[cfg_attr(not(test), allow(dead_code))]
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub(crate) fn on_block_received(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        block: tr_block_index_t,
    ) {
        tr_torrent::on_block_received_queued(session, id, block);
        // SAFETY: `session` is the live session the caller passes; only its table is read
        let tor = unsafe { (*session).torrents_.get(id) };
        if !tor.is_null() {
            tr_torrent::emit_pending_signals(tor);
        }
    }
}

// [deviation: torrent.592] BUG-13: the `int volatile* setme_state` of set_location: an atomic the caller keeps alive (leaked or shared) until the move ends.
pub type tr_torrent__LocationState = Option<&'static std::sync::atomic::AtomicI32>;

#[repr(C)]
pub struct tr_torrent {
    // [deviation: torrent.590] BUG-11c: the signals of the torrent itself (done_, doomed_, got_metainfo_, started_, stopped_, swarm_is_all_upload_only_) carry the torrent id, not a pointer; the observers re-resolve the torrent through the session. The signals the wishlist mediator forwards keep their pointer argument (BUG-55b).
    pub done_: SimpleObservable<(tr_torrent_id_t, bool)>,
    pub got_bad_piece_: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub piece_completed_: SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub doomed_: SimpleObservable<(tr_torrent_id_t,)>,
    pub got_metainfo_: SimpleObservable<(tr_torrent_id_t,)>,
    pub started_: SimpleObservable<(tr_torrent_id_t,)>,
    pub stopped_: SimpleObservable<(tr_torrent_id_t,)>,
    pub swarm_is_all_upload_only_: SimpleObservable<(tr_torrent_id_t,)>,
    // [deviation: torrent.590] BUG-11c: signals raised by a mutating method wait here until the caller drains them with `emit_pending_signals`, when no `&mut tr_torrent` is live.
    pub pending_signals_: std::collections::VecDeque<tr_torrent__PendingSignal>,
    pub files_wanted_changed_: SimpleObservable<(
        *mut tr_torrent,
        *const tr_file_index_t,
        tr_file_index_t,
        bool,
    )>,
    pub priority_changed_: SimpleObservable<(
        *mut tr_torrent,
        *const tr_file_index_t,
        tr_file_index_t,
        tr_priority_t,
    )>,
    pub sequential_download_changed_: SimpleObservable<(*mut tr_torrent, bool)>,
    pub sequential_download_from_piece_changed_:
        SimpleObservable<(*mut tr_torrent, tr_piece_index_t)>,
    pub bytes_corrupt_: tr_torrent__CumulativeCount,
    pub bytes_downloaded_: tr_torrent__CumulativeCount,
    pub bytes_uploaded_: tr_torrent__CumulativeCount,
    pub session: *mut tr_session,
    // RW-15a: the swarm is owned by the peer manager and found by torrent id (`swarm_ptr`)
    pub lpdAnnounceAt: i64,
    pub stats_: tr_stat,
    pub error_: tr_torrent__Error,
    pub verify_done_callback_: tr_torrent__VerifyDoneCallback,
    pub checked_pieces_: tr_bitfield,
    pub labels_: tr_torrent__labels_t,
    pub metainfo_: tr_torrent_metainfo,
    pub metadata_download_: Option<Box<tr_metadata_download>>,
    pub bandwidth_: tr_bandwidth,
    pub completion_: tr_completion,
    pub fpm_: tr_file_piece_map,
    pub file_mtimes_: Vec<i64>,
    pub bandwidth_group_: tr_interned_string,
    pub download_dir_: tr_interned_string,
    pub incomplete_dir_: tr_interned_string,
    pub current_dir_: tr_interned_string,
    pub obfuscated_hash_: tr_sha1_digest_t,
    pub eta_speed_: std::cell::RefCell<tr_torrent__SimpleSmoothedSpeed>, // [deviation: torrent.150]
    pub files_wanted_: tr_files_wanted,
    pub file_priorities_: tr_file_priorities,
    pub peer_id_: tr_peer_id_t,
    // [deviation: torrent.550]
    pub name_c_: CStrTemp,
    // [deviation: torrent.352] NUL-terminated copies of owned strings that C reads (D-106(b)), refreshed where the string changes.
    // refreshed by `stats(&self)` (BUG-11a), hence the lock; the pointer handed out stays valid until the next stats call, as before.
    pub error_c_: std::sync::Mutex<CStrTemp>,
    pub comment_c_: CStrTemp,
    pub creator_c_: CStrTemp,
    pub source_c_: CStrTemp,
    pub file_subpath_c_: Vec<CStrTemp>,
    pub date_active_: i64,
    pub date_added_: i64,
    pub date_changed_: i64,
    pub date_done_: i64,
    pub date_edited_: i64,
    pub date_started_: i64,
    pub seconds_downloading_before_current_start_: i64,
    pub seconds_seeding_before_current_start_: i64,
    pub verify_progress_: f32,
    pub seed_ratio_: f32,
    pub announce_key_: tr_announce_key_t,
    pub unique_id_: tr_torrent_id_t,
    pub seed_ratio_mode_: tr_ratiolimit,
    pub idle_limit_mode_: tr_idlelimit,
    pub verify_state_: tr_torrent__VerifyState,
    pub completeness_: tr_completeness,
    pub idle_limit_minutes_: u16,
    pub max_connected_peers_: u16,
    pub is_deleting_: bool,
    pub is_dirty_: bool,
    pub is_queued_: bool,
    pub is_running_: bool,
    pub is_stopping_: bool,
    pub finished_seeding_by_idle_: bool,
    pub needs_completeness_check_: bool,
    pub sequential_download_: bool,
    pub sequential_download_from_piece_: tr_piece_index_t,
    pub start_when_stable_: bool,
}
//|
//| // ---
//|
//| constexpr bool tr_isTorrent(tr_torrent const* tor)
pub fn tr_isTorrent(tor: &tr_torrent) -> bool {
    //| {
    //|     return tor != nullptr && tor->session != nullptr;
    // [deviation: torrent.591] BUG-13: `tor` is a reference, so the `tor != nullptr` half of the upstream test is the type; a torrent without a session still fails the test.
    return !tor.session.is_null();
    //| }
}
// BUG-13 (DEFERRED to BUG-55b for the wishlist mediator in peer_mgr.rs): the raw-pointer form of `tr_isTorrent` for the callers that still hold a torrent pointer (peer_mgr.rs, announcer.rs, session-thread callbacks); the null test is the `tor != nullptr` half of the upstream check.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn tr_isTorrent_ptr(tor: *const tr_torrent) -> bool {
    // SAFETY: a non-null torrent pointer is live for the call (upstream's contract).
    return !tor.is_null() && !unsafe { &*tor }.session.is_null();
}
// BUG-13 (DEFERRED to BUG-55b for the wishlist mediator): the two raw-pointer bridges for callers that hold a torrent pointer from a session lookup, a signal observer or a session-thread callback. The reference lives for one call; no other reference to the torrent is live meanwhile, and none is held across `emit_pending_signals`.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn torrent_from_ptr<'a>(tor: *const tr_torrent) -> &'a tr_torrent {
    // SAFETY: tor is a live torrent of its session (the caller got it from the session or a callback of it).
    unsafe { &*tor }
}
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn torrent_from_ptr_mut<'a>(tor: *mut tr_torrent) -> &'a mut tr_torrent {
    // SAFETY: as torrent_from_ptr; the caller holds no other reference to the torrent for the call.
    unsafe { &mut *tor }
}
//|
//| #define tr_logAddCriticalTor(tor, msg) tr_logAddCritical(msg, (tor)->name())
// [deviation: torrent.151] `tor` is the torrent place (`$tor`), so `->` becomes `.`.
#[macro_export]
macro_rules! tr_logAddCriticalTor {
    ($tor:expr, $msg:expr) => {
        tr_logAddCritical!($msg, ($tor).name())
    };
}
//| #define tr_logAddErrorTor(tor, msg) tr_logAddError(msg, (tor)->name())
// [deviation: torrent.151] `tor` is the torrent place (`$tor`), so `->` becomes `.`.
#[macro_export]
macro_rules! tr_logAddErrorTor {
    ($tor:expr, $msg:expr) => {
        tr_logAddError!($msg, ($tor).name())
    };
}
//| #define tr_logAddWarnTor(tor, msg) tr_logAddWarn(msg, (tor)->name())
// [deviation: torrent.151] `tor` is the torrent place (`$tor`), so `->` becomes `.`.
#[macro_export]
macro_rules! tr_logAddWarnTor {
    ($tor:expr, $msg:expr) => {
        tr_logAddWarn!($msg, ($tor).name())
    };
}
//| #define tr_logAddInfoTor(tor, msg) tr_logAddInfo(msg, (tor)->name())
// [deviation: torrent.151] `tor` is the torrent place (`$tor`), so `->` becomes `.`.
#[macro_export]
macro_rules! tr_logAddInfoTor {
    ($tor:expr, $msg:expr) => {
        tr_logAddInfo!($msg, ($tor).name())
    };
}
//| #define tr_logAddDebugTor(tor, msg) tr_logAddDebug(msg, (tor)->name())
// [deviation: torrent.151] `tor` is the torrent place (`$tor`), so `->` becomes `.`.
#[macro_export]
macro_rules! tr_logAddDebugTor {
    ($tor:expr, $msg:expr) => {
        tr_logAddDebug!($msg, ($tor).name())
    };
}
//| #define tr_logAddTraceTor(tor, msg) tr_logAddTrace(msg, (tor)->name())
// [deviation: torrent.151] `tor` is the torrent place (`$tor`), so `->` becomes `.`.
#[macro_export]
macro_rules! tr_logAddTraceTor {
    ($tor:expr, $msg:expr) => {
        tr_logAddTrace!($msg, ($tor).name())
    };
}
use crate::*;
//@ upstream: libtransmission/torrent.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> // EINVAL
// [no-equivalent: #include of C/C++ standard library]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <map>
// [no-equivalent: #include of C++ standard library]
//| #include <sstream>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/chrono.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| #include "libtransmission/announcer.h"
use crate::announcer::*;
//| #include "libtransmission/bandwidth.h"
use crate::bandwidth::*;
//| #include "libtransmission/completion.h"
use crate::completion::*;
//| #include "libtransmission/crypto-utils.h" // for tr_sha1()
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/inout.h" // tr_ioTestPiece()
use crate::inout::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/magnet-metainfo.h"
use crate::magnet_metainfo::*;
//| #include "libtransmission/peer-common.h"
use crate::peer_common::*;
//| #include "libtransmission/peer-mgr.h"
use crate::peer_mgr::*;
//| #include "libtransmission/resume.h"
use crate::resume::*;
//| #include "libtransmission/session.h"
use crate::session::*;
//| #include "libtransmission/subprocess.h"
use crate::subprocess::*;
//| #include "libtransmission/torrent-ctor.h"
use crate::torrent_ctor::*;
//| #include "libtransmission/torrent-magnet.h"
use crate::torrent_magnet::*;
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/torrent.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/version.h"
use crate::version::*;
//| #include "libtransmission/web-utils.h"
use crate::web_utils::*;
//|
//| struct tr_ctor;
// [no-equivalent: forward declaration]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
use crate::values::*;
//|
//| #define tr_return_if_fail(expr) \
//|     do \
//|     { \
//|         if (expr) \
//|         { \
//|         } \
//|         else \
//|         { \
//|             tr_logAddWarn(#expr); \
//|             return; \
//|         } \
//|     } while (0)
macro_rules! tr_return_if_fail {
    ($expr:expr) => {
        if $expr {
        } else {
            tr_logAddWarn!(stringify!($expr).as_bytes().to_vec());
            return;
        }
    };
}
//| #define tr_return_val_if_fail(expr, val) \
//|     do \
//|     { \
//|         if (expr) \
//|         { \
//|         } \
//|         else \
//|         { \
//|             tr_logAddWarn(#expr); \
//|             return val; \
//|         } \
//|     } while (0)
macro_rules! tr_return_val_if_fail {
    ($expr:expr, $val:expr) => {
        if $expr {
        } else {
            tr_logAddWarn!(stringify!($expr).as_bytes().to_vec());
            return $val;
        }
    };
}
//|
//| // ---
//|
//| void tr_torrent::Error::set_tracker_warning(tr_interned_string announce_url, std::string_view errmsg)
//| {
impl tr_torrent__Error {
    pub fn set_tracker_warning(&mut self, announce_url: tr_interned_string, errmsg: &[u8]) {
        //|     announce_url_ = announce_url;
        self.announce_url_ = announce_url;
        //|     errmsg_.assign(errmsg);
        self.errmsg_ = errmsg.to_vec();
        //|     error_type_ = TR_STAT_TRACKER_WARNING;
        self.error_type_ = TR_STAT_TRACKER_WARNING;
        //| }
    }
}
//|
//| void tr_torrent::Error::set_tracker_error(tr_interned_string announce_url, std::string_view errmsg)
//| {
impl tr_torrent__Error {
    pub fn set_tracker_error(&mut self, announce_url: tr_interned_string, errmsg: &[u8]) {
        //|     announce_url_ = announce_url;
        self.announce_url_ = announce_url;
        //|     errmsg_.assign(errmsg);
        self.errmsg_ = errmsg.to_vec();
        //|     error_type_ = TR_STAT_TRACKER_ERROR;
        self.error_type_ = TR_STAT_TRACKER_ERROR;
        //| }
    }
}
//|
//| void tr_torrent::Error::set_local_error(std::string_view errmsg)
//| {
impl tr_torrent__Error {
    pub fn set_local_error(&mut self, errmsg: &[u8]) {
        //|     announce_url_.clear();
        self.announce_url_.clear();
        //|     errmsg_.assign(errmsg);
        self.errmsg_ = errmsg.to_vec();
        //|     error_type_ = TR_STAT_LOCAL_ERROR;
        self.error_type_ = TR_STAT_LOCAL_ERROR;
        //| }
    }
}
//|
//| void tr_torrent::Error::clear() noexcept
//| {
impl tr_torrent__Error {
    pub fn clear(&mut self) {
        //|     announce_url_.clear();
        self.announce_url_.clear();
        //|     errmsg_.clear();
        self.errmsg_.clear();
        //|     error_type_ = TR_STAT_OK;
        self.error_type_ = TR_STAT_OK;
        //| }
    }
}
//|
//| void tr_torrent::Error::clear_if_tracker() noexcept
//| {
impl tr_torrent__Error {
    pub fn clear_if_tracker(&mut self) {
        //|     if (error_type_ == TR_STAT_TRACKER_WARNING || error_type_ == TR_STAT_TRACKER_ERROR)
        //|     {
        if self.error_type_ == TR_STAT_TRACKER_WARNING || self.error_type_ == TR_STAT_TRACKER_ERROR
        {
            //|         clear();
            self.clear();
            //|     }
        }
        //| }
    }
}
//|
//| // ---
//|
//| char const* tr_torrentName(tr_torrent const* tor)
//| {
pub fn tr_torrentName(tor: &tr_torrent) -> *const std::ffi::c_char {
    //|     return tor != nullptr ? tor->name().c_str() : "";
    // [deviation: torrent.591] BUG-13: `tor` is a reference, so the `tor != nullptr` branch is the type.
    // [deviation: torrent.201] upstream returns `name().c_str()`; the Rust torrent keeps one NUL-terminated copy of its name in `name_c_` (D-106(b)), a field of struct tr_torrent (torrent.550).
    return tor.name_c_.as_ptr();
    //| }
}
//|
//| tr_torrent_id_t tr_torrentId(tr_torrent const* tor)
//| {
pub fn tr_torrentId(tor: &tr_torrent) -> tr_torrent_id_t {
    //|     return tor != nullptr ? tor->id() : -1;
    // [deviation: torrent.591] BUG-13: `tor` is a reference, so the `tor != nullptr` branch is the type.
    return tor.id();
    //| }
}
//|
//| tr_torrent* tr_torrentFindFromId(tr_session* session, tr_torrent_id_t id)
//| {
pub fn tr_torrentFindFromId(session: &tr_session, id: tr_torrent_id_t) -> Option<&mut tr_torrent> {
    //|     return session->torrents().get(id);
    // SAFETY: the set holds live torrents of the session; the reference is tied to the borrow of the session (BUG-13: `Option<&mut>` replaces the null return).
    return unsafe { session.torrents__2().get(id).as_mut() };
    //| }
}
//|
//| tr_torrent* tr_torrentFindFromMetainfo(tr_session* session, tr_torrent_metainfo const* metainfo)
//| {
pub fn tr_torrentFindFromMetainfo<'a>(
    session: &'a tr_session,
    metainfo: &tr_torrent_metainfo,
) -> Option<&'a mut tr_torrent> {
    //|     if (session == nullptr || metainfo == nullptr)
    //|     {
    //|         return nullptr;
    //|     }
    //|
    //|     return session->torrents().get(metainfo->info_hash());
    // SAFETY: as tr_torrentFindFromId.
    return unsafe {
        session
            .torrents__2()
            .get__2(metainfo.base.info_hash())
            .as_mut()
    };
    //| }
}
//|
//| tr_torrent* tr_torrentFindFromMagnetLink(tr_session* session, char const* magnet_link)
//| {
pub fn tr_torrentFindFromMagnetLink<'a>(
    session: &'a tr_session,
    magnet_link: Option<&[u8]>,
) -> Option<&'a mut tr_torrent> {
    //|     return magnet_link == nullptr ? nullptr : session->torrents().get(magnet_link);
    let Some(magnet_link) = magnet_link else {
        return None;
    };
    // SAFETY: as tr_torrentFindFromId.
    return unsafe { session.torrents__2().get__4(magnet_link).as_mut() };
    //| }
}
//|
//| bool tr_torrentSetMetainfoFromFile(tr_torrent* tor, tr_torrent_metainfo const* metainfo, char const* filename)
//| {
// [deviation: torrent.590] RW-19b item 15b: `tor` is the raw pointer (the tr_torrentStop form): the metainfo step may remove (free) the torrent (a completeness callback), so no `&mut tr_torrent` parameter may be protected across it
/// # Safety
/// `tor` must be a live torrent registered in its session, with no reference to it live; the caller is on the session
/// thread, as upstream.
// SAFETY: the caller upholds the `# Safety` contract above
pub unsafe fn tr_torrentSetMetainfoFromFile(
    tor: *mut tr_torrent,
    metainfo: &tr_torrent_metainfo,
    filename: &std::ffi::CStr,
) -> bool {
    // SAFETY: tor is live and unreferenced (contract); each `(*tor)` / `&*tor` reborrow ends with its statement,
    // `set_metainfo` gets the raw pointer with no reference live, and nothing reads the torrent after it reports it gone
    unsafe {
        //|     if (tr_torrentHasMetadata(tor))
        //|     {
        if tr_torrentHasMetadata(&*tor) {
            //|         return false;
            return false;
            //|     }
        }
        //|
        //|     auto error = tr_error{};
        let mut error = tr_error::new();
        //|     tor->use_metainfo_from_file(metainfo, filename, &error);
        // [deviation: torrent.590] RW-19b item 15b: use_metainfo_from_file's `set_metainfo(*metainfo)` and
        // `metadata_download_.reset()` steps run here, on the raw pointer, after its head succeeded
        if (*tor).use_metainfo_from_file(filename.as_ptr(), Some(&mut error)) {
            // BUG-86: a completeness callback removed (freed) the torrent: `tor` is not touched
            if tr_torrent::set_metainfo(tor, metainfo.clone()) {
                return true;
            }
            (*tor).metadata_download_ = None;
        }
        //|     if (error)
        //|     {
        if error.operator_bool() {
            //|         tor->error().set_local_error(
            //|             fmt::format(
            //|                 fmt::runtime(_("Couldn't use metainfo from '{path}' for '{magnet}': {error} ({error_code})")),
            //|                 fmt::arg("path", filename),
            //|                 fmt::arg("magnet", tor->magnet()),
            //|                 fmt::arg("error", error.message()),
            //|                 fmt::arg("error_code", error.code())));
            // [deviation: torrent.200] `fmt::format(fmt::runtime(...), fmt::arg(...))` becomes `shim::fmt_runtime` with the same named fields (runtime format string, R4.25).
            {
                let msg = crate::shim::fmt_runtime(__!(b"Couldn't use metainfo from '{path}' for '{magnet}': {error} ({error_code})"), &[("path", &crate::shim::B(filename.to_bytes())), ("magnet", &crate::shim::B(&(*tor).magnet()[..])), ("error", &crate::shim::B(error.message())), ("error_code", &error.code())]);
                (*tor).error().set_local_error(&msg);
            }
            //|         return false;
            return false;
            //|     }
        }
        //|
        //|     return true;
        return true;
    }
    //| }
}
//|
//| // ---
//|
//| namespace
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| bool did_files_disappear(tr_torrent* tor, std::optional<bool> has_any_local_data = {})
//| {
fn did_files_disappear(tor: &mut tr_torrent, has_any_local_data: Option<bool>) -> bool {
    //|     auto const has = has_any_local_data ? *has_any_local_data : tor->has_any_local_data();
    let has = has_any_local_data.unwrap_or_else(|| tor.has_any_local_data());
    //|     return tor->has_total() > 0 && !has;
    return tor.has_total() > 0 && !has;
    //| }
}
//|
//| bool set_local_error_if_files_disappeared(tr_torrent* tor, std::optional<bool> has_any_local_data = {})
//| {
fn set_local_error_if_files_disappeared(
    tor: &mut tr_torrent,
    has_any_local_data: Option<bool>,
) -> bool {
    //|     auto const files_disappeared = did_files_disappear(tor, has_any_local_data);
    let files_disappeared = did_files_disappear(tor, has_any_local_data);
    //|
    //|     if (files_disappeared)
    //|     {
    if files_disappeared {
        //|         tr_logAddTraceTor(tor, "[LAZY] uh oh, the files disappeared");
        // SAFETY: tor is a live torrent (upstream contract).
        let tor_ref = unsafe { &*tor };
        tr_logAddTraceTor!(tor_ref, b"[LAZY] uh oh, the files disappeared".to_vec());
        //|         tor->error().set_local_error(
        //|             _("No data found! Ensure your drives are connected or use \"Set Location\". "
        //|               "To re-download, use \"Verify Local Data\" and start the torrent afterwards."));
        tor.error().set_local_error(__!(b"No data found! Ensure your drives are connected or use \"Set Location\". To re-download, use \"Verify Local Data\" and start the torrent afterwards."));
        //|     }
    }
    //|
    //|     return files_disappeared;
    return files_disappeared;
    //| }
}
//|
//| /* returns true if the seed ratio applies --
//|  * it applies if the torrent's a seed AND it has a seed ratio set */
//| bool tr_torrentGetSeedRatioBytes(tr_torrent const* tor, uint64_t* setme_left, uint64_t* setme_goal)
//| {
fn tr_torrentGetSeedRatioBytes(
    tor: &tr_torrent,
    setme_left: *mut u64,
    setme_goal: *mut u64,
) -> bool {
    //|     bool seed_ratio_applies = false;
    let mut seed_ratio_applies = false;
    //|
    //|     TR_ASSERT(tr_isTorrent(tor));
    TR_ASSERT!(tr_isTorrent(tor));
    //|
    //|     if (auto const seed_ratio = tor->effective_seed_ratio(); seed_ratio)
    //|     {
    if let Some(seed_ratio) = tor.effective_seed_ratio() {
        //|         auto const uploaded = tor->bytes_uploaded_.ever();
        let uploaded = tor.bytes_uploaded_.ever();
        //|         auto const baseline = tor->size_when_done();
        let baseline = tor.size_when_done();
        //|         auto const goal = baseline * *seed_ratio;
        let goal: f64 = (baseline as f64) * seed_ratio;
        //|
        //|         if (setme_left != nullptr)
        //|         {
        if !setme_left.is_null() {
            //|             *setme_left = goal > uploaded ? goal - uploaded : 0;
            // SAFETY: setme_left is non-null (checked above) and points to a writable u64 (upstream contract).
            unsafe {
                *setme_left = if goal > uploaded as f64 {
                    (goal - uploaded as f64) as u64
                } else {
                    0
                };
            }
            //|         }
        }
        //|
        //|         if (setme_goal != nullptr)
        //|         {
        if !setme_goal.is_null() {
            //|             *setme_goal = goal;
            // SAFETY: setme_goal is non-null (checked above) and points to a writable u64 (upstream contract).
            unsafe {
                *setme_goal = goal as u64;
            }
            //|         }
        }
        //|
        //|         seed_ratio_applies = tor->is_done();
        seed_ratio_applies = tor.is_done();
        //|     }
    }
    //|
    //|     return seed_ratio_applies;
    return seed_ratio_applies;
    //| }
}
//|
//| bool tr_torrentIsSeedRatioDone(tr_torrent const* tor)
//| {
fn tr_torrentIsSeedRatioDone(tor: &tr_torrent) -> bool {
    //|     auto bytes_left = uint64_t{};
    let mut bytes_left: u64 = 0;
    //|     return tr_torrentGetSeedRatioBytes(tor, &bytes_left, nullptr) && bytes_left == 0;
    return tr_torrentGetSeedRatioBytes(tor, &mut bytes_left, std::ptr::null_mut())
        && bytes_left == 0;
    //| }
}
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| // --- PER-TORRENT UL / DL SPEEDS
//|
//| void tr_torrentSetSpeedLimit_KBps(tr_torrent* const tor, tr_direction const dir, size_t const limit_kbyps)
//| {
pub fn tr_torrentSetSpeedLimit_KBps(tor: &mut tr_torrent, dir: tr_direction, limit_kbyps: usize) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_speed_limit(dir, Speed{ limit_kbyps, Speed::Units::KByps });
    tor.set_speed_limit(dir, Speed::new__2(limit_kbyps as u64, SpeedUnits::KByps));
    //| }
}
//|
//| size_t tr_torrentGetSpeedLimit_KBps(tr_torrent const* const tor, tr_direction const dir)
//| {
pub fn tr_torrentGetSpeedLimit_KBps(tor: &tr_torrent, dir: tr_direction) -> usize {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|     tr_return_val_if_fail(tr_isDirection(dir), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isDirection(dir), 0);
    //|
    //|     return tor->speed_limit(dir).count(Speed::Units::KByps);
    return tor.speed_limit(dir).count(SpeedUnits::KByps) as usize;
    //| }
}
//|
//| void tr_torrentUseSpeedLimit(tr_torrent* const tor, tr_direction const dir, bool const enabled)
//| {
pub fn tr_torrentUseSpeedLimit(tor: &mut tr_torrent, dir: tr_direction, enabled: bool) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|     tr_return_if_fail(tr_isDirection(dir));
    tr_return_if_fail!(tr_isDirection(dir));
    //|
    //|     tor->use_speed_limit(dir, enabled);
    tor.use_speed_limit(dir, enabled);
    //| }
}
//|
//| bool tr_torrentUsesSpeedLimit(tr_torrent const* const tor, tr_direction const dir)
//| {
pub fn tr_torrentUsesSpeedLimit(tor: &tr_torrent, dir: tr_direction) -> bool {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), false);
    //|
    //|     return tor->uses_speed_limit(dir);
    return tor.uses_speed_limit(dir);
    //| }
}
//|
//| void tr_torrentUseSessionLimits(tr_torrent* const tor, bool const enabled)
//| {
pub fn tr_torrentUseSessionLimits(tor: &mut tr_torrent, enabled: bool) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     auto const changed_up = tor->bandwidth().honor_parent_limits(TR_UP, enabled);
    let changed_up = tor.bandwidth().honor_parent_limits(TR_UP, enabled);
    //|     auto const changed_down = tor->bandwidth().honor_parent_limits(TR_DOWN, enabled);
    let changed_down = tor.bandwidth().honor_parent_limits(TR_DOWN, enabled);
    //|     if (changed_up || changed_down)
    //|     {
    if changed_up || changed_down {
        //|         tor->set_dirty();
        tor.set_dirty(true);
        //|     }
    }
    //| }
}
//|
//| bool tr_torrentUsesSessionLimits(tr_torrent const* tor)
//| {
pub fn tr_torrentUsesSessionLimits(tor: &tr_torrent) -> bool {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), false);
    //|
    //|     return tor->uses_session_limits();
    return tor.uses_session_limits();
    //| }
}
//|
//| // --- Download Ratio
//|
//| void tr_torrentSetRatioMode(tr_torrent* const tor, tr_ratiolimit mode)
//| {
pub fn tr_torrentSetRatioMode(tor: &mut tr_torrent, mode: tr_ratiolimit) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_seed_ratio_mode(mode);
    tor.set_seed_ratio_mode(mode);
    //| }
}
//|
//| tr_ratiolimit tr_torrentGetRatioMode(tr_torrent const* const tor)
//| {
pub fn tr_torrentGetRatioMode(tor: &tr_torrent) -> tr_ratiolimit {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), tr_ratiolimit(0));
    //|
    //|     return tor->seed_ratio_mode();
    return tor.seed_ratio_mode();
    //| }
}
//|
//| void tr_torrentSetRatioLimit(tr_torrent* const tor, double desired_ratio)
//| {
pub fn tr_torrentSetRatioLimit(tor: &mut tr_torrent, desired_ratio: f64) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_seed_ratio(desired_ratio);
    tor.set_seed_ratio(desired_ratio);
    //| }
}
//|
//| double tr_torrentGetRatioLimit(tr_torrent const* const tor)
//| {
pub fn tr_torrentGetRatioLimit(tor: &tr_torrent) -> f64 {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0.0);
    //|
    //|     return tor->seed_ratio();
    return tor.seed_ratio() as f64;
    //| }
}
//|
//| bool tr_torrentGetSeedRatio(tr_torrent const* const tor, double* ratio)
//| {
pub fn tr_torrentGetSeedRatio(tor: &tr_torrent) -> Option<f64> {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), None);
    //|
    //|     auto const val = tor->effective_seed_ratio();
    let val = tor.effective_seed_ratio();
    //|
    //|     if (ratio != nullptr && val)
    //|     {
    // BUG-13: the out-param `ratio` is the return value (`bool` + `*ratio` = `Option<f64>`).
    //|         *ratio = *val;
    //|     }
    //|
    //|     return val.has_value();
    return val;
    //| }
}
//|
//| // ---
//|
//| void tr_torrentSetIdleMode(tr_torrent* const tor, tr_idlelimit mode)
//| {
pub fn tr_torrentSetIdleMode(tor: &mut tr_torrent, mode: tr_idlelimit) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_idle_limit_mode(mode);
    tor.set_idle_limit_mode(mode);
    //| }
}
//|
//| tr_idlelimit tr_torrentGetIdleMode(tr_torrent const* const tor)
//| {
pub fn tr_torrentGetIdleMode(tor: &tr_torrent) -> tr_idlelimit {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), tr_idlelimit(0));
    //|
    //|     return tor->idle_limit_mode();
    return tor.idle_limit_mode();
    //| }
}
//|
//| void tr_torrentSetIdleLimit(tr_torrent* const tor, uint16_t idle_minutes)
//| {
pub fn tr_torrentSetIdleLimit(tor: &mut tr_torrent, idle_minutes: u16) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_idle_limit_minutes(idle_minutes);
    tor.set_idle_limit_minutes(idle_minutes);
    //| }
}
//|
//| uint16_t tr_torrentGetIdleLimit(tr_torrent const* const tor)
//| {
pub fn tr_torrentGetIdleLimit(tor: &tr_torrent) -> u16 {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tor->idle_limit_minutes();
    return tor.idle_limit_minutes();
    //| }
}
//|
//| namespace
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace script_helpers
// [no-equivalent: namespace flattened]
//| {
pub(crate) mod script_helpers {
    use super::*;
    //| [[nodiscard]] std::string build_labels_string(tr_torrent::labels_t const& labels)
    //| {
    fn build_labels_string(labels: &tr_torrent__labels_t) -> Vec<u8> {
        //|     auto buf = std::stringstream{};
        let mut buf: Vec<u8> = Vec::new();
        //|
        //|     for (auto it = std::begin(labels), end = std::end(labels); it != end;)
        //|     {
        let end = labels.len();
        let mut it: usize = 0;
        while it != end {
            //|         buf << it->sv();
            buf.extend_from_slice(labels[it].sv());
            it += 1;
            //|
            //|         if (++it != end)
            //|         {
            if it != end {
                //|             buf << ',';
                buf.push(b',');
                //|         }
            }
            //|     }
        }
        //|
        //|     return buf.str();
        return buf;
        //| }
    }
    //|
    //| [[nodiscard]] std::string buildTrackersString(tr_torrent const* tor)
    //| {
    pub(crate) fn buildTrackersString(tor: &tr_torrent) -> Vec<u8> {
        //|     auto buf = std::stringstream{};
        let mut buf: Vec<u8> = Vec::new();
        //|
        //|     for (size_t i = 0, n = tr_torrentTrackerCount(tor); i < n; ++i)
        //|     {
        let n: usize = tr_torrentTrackerCount(tor);
        let mut i: usize = 0;
        while i < n {
            //|         buf << tr_torrentTracker(tor, i).host_and_port;
            // SAFETY: the tracker view's host_and_port is a NUL-terminated string (upstream contract).
            buf.extend_from_slice(unsafe {
                crate::shim::cstr_to_sv(tr_torrentTracker(tor, i).host_and_port.as_ptr().cast())
            });
            //|
            //|         if (i < n)
            //|         {
            // [deviation: torrent.584] BUG-12 (A03-B7): upstream tests `i < n`, always true, so the list ended with a stray ','
            if i + 1 < n {
                //|             buf << ',';
                buf.push(b',');
                //|         }
            }
            //|     }
            i += 1;
        }
        //|
        //|     return buf.str();
        return buf;
        //| }
    }
    //|
    //| void torrentCallScript(tr_torrent const* tor, std::string const& script)
    //| {
    pub fn torrentCallScript(tor: &tr_torrent, script: &[u8]) {
        //|     if (std::empty(script))
        //|     {
        if script.is_empty() {
            //|         return;
            return;
            //|     }
        }
        // SAFETY: tor points at a live torrent for the whole call, as upstream
        let tor_ref: &tr_torrent = unsafe { &*tor };
        //|
        //|     auto const now = tr_time();
        let now = tr_time();
        //|
        //|     auto torrent_dir = tr_pathbuf{ tor->current_dir() };
        let mut torrent_dir = tr_pathbuf::from_parts(&[tor_ref.current_dir().sv()]);
        //|     tr_sys_path_native_separators(std::data(torrent_dir));
        tr_sys_path_native_separators(torrent_dir.data() as *mut c_char);
        //|
        //|     auto const cmd = std::array<char const*, 2>{ script.c_str(), nullptr };
        // [deviation: torrent.253]
        let cmd: [&[u8]; 1] = [script];
        //|
        //|     auto const id_str = std::to_string(tr_torrentId(tor));
        // [deviation: torrent.252]
        let id_str = bformat!("{}", tr_torrentId(tor));
        //|     auto const labels_str = build_labels_string(tor->labels());
        let labels_str = build_labels_string(tor_ref.labels());
        //|     auto const trackers_str = buildTrackersString(tor);
        let trackers_str = buildTrackersString(tor);
        //|     auto const bytes_downloaded_str = std::to_string(tor->bytes_downloaded_.ever());
        // [deviation: torrent.252]
        let bytes_downloaded_str = bformat!("{}", tor_ref.bytes_downloaded_.ever());
        //|     auto const localtime_str = fmt::format("{:%a %b %d %T %Y%n}", *std::localtime(&now));
        // [deviation: torrent.250]
        let localtime_str = shim::fmt_strftime("%a %b %d %T %Y%n", now);
        //|     auto const priority_str = std::to_string(tor->get_priority());
        // [deviation: torrent.252]
        let priority_str = bformat!("{}", tor_ref.get_priority().0);
        //|
        //|     auto const env = std::map<std::string_view, std::string_view>{
        //|         { "TR_APP_VERSION"sv, SHORT_VERSION_STRING },
        //|         { "TR_TIME_LOCALTIME"sv, localtime_str },
        //|         { "TR_TORRENT_BYTES_DOWNLOADED"sv, bytes_downloaded_str },
        //|         { "TR_TORRENT_DIR"sv, torrent_dir.c_str() },
        //|         { "TR_TORRENT_HASH"sv, tor->info_hash_string() },
        //|         { "TR_TORRENT_ID"sv, id_str },
        //|         { "TR_TORRENT_LABELS"sv, labels_str },
        //|         { "TR_TORRENT_NAME"sv, tor->name() },
        //|         { "TR_TORRENT_PRIORITY"sv, priority_str },
        //|         { "TR_TORRENT_TRACKERS"sv, trackers_str },
        //|     };
        let env: BTreeMap<&[u8], &[u8]> = BTreeMap::from([
            (sv!("TR_APP_VERSION"), SHORT_VERSION_STRING),
            (sv!("TR_TIME_LOCALTIME"), &localtime_str[..]),
            (
                sv!("TR_TORRENT_BYTES_DOWNLOADED"),
                &bytes_downloaded_str[..],
            ),
            // c_str() of torrent_dir holds the same bytes as sv(): no interior NUL
            (sv!("TR_TORRENT_DIR"), torrent_dir.sv()),
            (sv!("TR_TORRENT_HASH"), tor_ref.info_hash_string().sv()),
            (sv!("TR_TORRENT_ID"), &id_str[..]),
            (sv!("TR_TORRENT_LABELS"), &labels_str[..]),
            (sv!("TR_TORRENT_NAME"), tor_ref.name()),
            (sv!("TR_TORRENT_PRIORITY"), &priority_str[..]),
            (sv!("TR_TORRENT_TRACKERS"), &trackers_str[..]),
        ]);
        //|
        //|     tr_logAddInfoTor(tor, fmt::format(fmt::runtime(_("Calling script '{path}'")), fmt::arg("path", script)));
        // [deviation: torrent.251]
        tr_logAddInfoTor!(
            tor_ref,
            shim::fmt_runtime(b"Calling script '{path}'", &[("path", &shim::B(script))])
        );
        //|
        //|     auto error = tr_error{};
        let mut error = tr_error::new();
        //|     if (!tr_spawn_async(std::data(cmd), env, TR_IF_WIN32("\\", "/"), &error))
        //|     {
        if let Err(e) = tr_spawn_async(&cmd, &env, TR_IF_WIN32!(b"\\", b"/")) {
            error = e;
            //|         tr_logAddWarnTor(
            //|             tor,
            //|             fmt::format(
            //|                 fmt::runtime(_("Couldn't call script '{path}': {error} ({error_code})")),
            //|                 fmt::arg("path", script),
            //|                 fmt::arg("error", error.message()),
            //|                 fmt::arg("error_code", error.code())));
            // [deviation: torrent.251]
            tr_logAddWarnTor!(
                tor_ref,
                shim::fmt_runtime(
                    b"Couldn't call script '{path}': {error} ({error_code})",
                    &[
                        ("path", &shim::B(script)),
                        ("error", &shim::B(error.message())),
                        ("error_code", &error.code())
                    ]
                )
            );
            //|     }
        }
        //| }
    }
    //| } // namespace script_helpers
}
//|
//| void callScriptIfEnabled(tr_torrent const* tor, TrScript type)
//| {
fn callScriptIfEnabled(tor: &tr_torrent, r#type: TrScript) {
    //|     using namespace script_helpers;
    // [no-equivalent: using-directive]
    //|
    //|     auto const* session = tor->session;
    //|
    //|     if (tr_sessionIsScriptEnabled(session, type))
    //|     {
    if tr_sessionIsScriptEnabled(tor.session_ref(), r#type) {
        //|         torrentCallScript(tor, session->script(type));
        script_helpers::torrentCallScript(tor, tor.session_ref().script(r#type));
        //|     }
    }
    //| }
}
//|
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| // ---
//|
//| void tr_torrent::stop_if_seed_limit_reached()
//| {
impl tr_torrent {
    // [deviation: torrent.557] RW-27: the receiver stays the raw `this: *mut tr_torrent` (peer_mgr.rs calls it with a torrent pointer; the session callbacks `onRatioLimitHit` and `onIdleLimitHit` take `this` and can re-enter the torrent). The torrent's own state is read and written through call-scoped `&mut`/`&` reborrows that end before each session callback.
    // SAFETY: the caller passes a live torrent; no reference to it is live across the session callbacks
    pub unsafe fn stop_if_seed_limit_reached(this: *mut tr_torrent) {
        // SAFETY: this is the live torrent the caller passed; the reborrow ends before the first session callback.
        let tor = unsafe { &mut *this };
        //|     if (!is_running() || is_stopping_ || !is_done())
        //|     {
        if !tor.is_running() || tor.is_stopping_ || !tor.is_done() {
            //|         return;
            return;
            //|     }
        }
        // [deviation: torrent.590] BUG-86: the ratio/idle callbacks below may remove the torrent (tr_torrentRemove frees it at once); see `registration`
        let reg = tor.registration();
        //|
        //|     /* if we're seeding and reach our seed ratio limit, stop the torrent */
        //|     if (tr_torrentIsSeedRatioDone(this))
        //|     {
        if tr_torrentIsSeedRatioDone(tor) {
            //|         tr_logAddInfoTor(this, _("Seed ratio reached; pausing torrent"));
            tr_logAddInfoTor!(tor, __!(b"Seed ratio reached; pausing torrent").to_vec());
            //|         stop_soon();
            tor.stop_soon();
            //|         session->onRatioLimitHit(this);
            // SAFETY: session is live, as upstream; no reference to the torrent is live here (tor is not used until it is re-derived below)
            unsafe { tr_session::onRatioLimitHit((*this).session, this) };
        //|     }
        //|     /* if we're seeding and reach our inactivity limit, stop the torrent */
        //|     else if (auto const secs_left = idle_seconds_left(tr_time()); secs_left && *secs_left <= 0U)
        //|     {
        } else {
            let secs_left = tor.idle_seconds_left(tr_time());
            if secs_left.is_some_and(|s| s <= 0) {
                //|         tr_logAddInfoTor(this, _("Seeding idle limit reached; pausing torrent"));
                tr_logAddInfoTor!(
                    tor,
                    __!(b"Seeding idle limit reached; pausing torrent").to_vec()
                );
                //|
                //|         stop_soon();
                tor.stop_soon();
                //|         finished_seeding_by_idle_ = true;
                tor.finished_seeding_by_idle_ = true;
                //|         session->onIdleLimitHit(this);
                // SAFETY: session is live, as upstream; tor is not used again on this path
                unsafe { tr_session::onIdleLimitHit((*this).session, this) };
                //|     }
            }
        }
        // [deviation: torrent.590] BUG-86: a callback above removed the torrent: nothing of it may be read any more
        // [deviation: torrent.594] BUG-86: upstream goes on reading the freed torrent here (torrent.cc:488)
        if tr_torrent::registered_torrent_gone(reg) {
            return;
        }
        //|
        //|     if (is_stopping_)
        //|     {
        // SAFETY: this is the live torrent the caller passed and the session table still holds it (checked above); the session callbacks above have returned and no reference to it is live.
        let tor = unsafe { &mut *this };
        if tor.is_stopping_ {
            //|         callScriptIfEnabled(this, TR_SCRIPT_ON_TORRENT_DONE_SEEDING);
            callScriptIfEnabled(tor, TR_SCRIPT_ON_TORRENT_DONE_SEEDING);
            //|     }
        }
        //| }
    }
}
//|
//| // --- Queue
//|
//| size_t tr_torrentGetQueuePosition(tr_torrent const* tor)
//| {
pub fn tr_torrentGetQueuePosition(tor: &tr_torrent) -> usize {
    //|     return tor->queue_position();
    return tor.queue_position();
    //| }
}
//|
//| void tr_torrentSetQueuePosition(tr_torrent* tor, size_t queue_position)
//| {
pub fn tr_torrentSetQueuePosition(tor: &mut tr_torrent, queue_position: usize) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_queue_position(queue_position);
    tor.set_queue_position(queue_position);
    //| }
}
//|
//| void tr_torrentsQueueMoveTop(tr_torrent* const* torrents_in, size_t torrent_count)
//| {
pub fn tr_torrentsQueueMoveTop(torrents_in: &[*mut tr_torrent]) {
    //|     auto torrents = std::vector<tr_torrent*>(torrents_in, torrents_in + torrent_count);
    let mut torrents: Vec<*mut tr_torrent> = torrents_in.to_vec();
    //|     std::sort(std::rbegin(torrents), std::rend(torrents), tr_torrent::CompareQueuePosition);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*b, *a) {
            std::cmp::Ordering::Less
        } else if tr_torrent::CompareQueuePosition.operator_call(*a, *b) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    //|     for (auto* const tor : torrents)
    //|     {
    for tor in torrents.iter().copied() {
        //|         tor->set_queue_position(tr_torrent_queue::MinQueuePosition);
        // SAFETY: each entry is a live torrent, as upstream
        unsafe { (*tor).set_queue_position(tr_torrent_queue::MinQueuePosition) };
        //|     }
    }
    //| }
}
//|
//| void tr_torrentsQueueMoveUp(tr_torrent* const* torrents_in, size_t torrent_count)
//| {
pub fn tr_torrentsQueueMoveUp(torrents_in: &[*mut tr_torrent]) {
    //|     auto torrents = std::vector<tr_torrent*>(torrents_in, torrents_in + torrent_count);
    let mut torrents: Vec<*mut tr_torrent> = torrents_in.to_vec();
    //|     std::sort(std::begin(torrents), std::end(torrents), tr_torrent::CompareQueuePosition);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*a, *b) {
            std::cmp::Ordering::Less
        } else if tr_torrent::CompareQueuePosition.operator_call(*b, *a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    //|     auto last_consecutive_pos = tr_torrent_queue::MinQueuePosition;
    let mut last_consecutive_pos = tr_torrent_queue::MinQueuePosition;
    //|     for (auto* const tor : torrents)
    //|     {
    for tor in torrents.iter().copied() {
        //|         if (auto const pos = tor->queue_position(); pos != last_consecutive_pos)
        //|         {
        {
            // SAFETY: tor is a live torrent, as upstream
            let pos = unsafe { (*tor).queue_position() };
            if pos != last_consecutive_pos {
                //|             tor->set_queue_position(pos - 1U);
                // SAFETY: tor is a live torrent, as upstream
                unsafe { (*tor).set_queue_position(pos.wrapping_sub(1)) };
            //|         }
            //|         else
            //|         {
            } else {
                //|             ++last_consecutive_pos;
                last_consecutive_pos = last_consecutive_pos.wrapping_add(1);
                //|         }
            }
        }
        //|     }
    }
    //| }
}
//|
//| void tr_torrentsQueueMoveDown(tr_torrent* const* torrents_in, size_t torrent_count)
//| {
pub fn tr_torrentsQueueMoveDown(torrents_in: &[*mut tr_torrent]) {
    //|     tr_return_if_fail(torrent_count > 0U);
    tr_return_if_fail!(!torrents_in.is_empty());
    //|
    //|     auto torrents = std::vector<tr_torrent*>(torrents_in, torrents_in + torrent_count);
    let mut torrents: Vec<*mut tr_torrent> = torrents_in.to_vec();
    //|     std::sort(std::rbegin(torrents), std::rend(torrents), tr_torrent::CompareQueuePosition);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*b, *a) {
            std::cmp::Ordering::Less
        } else if tr_torrent::CompareQueuePosition.operator_call(*a, *b) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    //|     auto last_consecutive_pos = torrents.front()->session->torrent_queue().size() - 1U + tr_torrent_queue::MinQueuePosition;
    // SAFETY: torrents is non-empty (checked above) and its entries are live torrents, as upstream
    let mut last_consecutive_pos = unsafe { (*(*torrents[0]).session).torrent_queue_.size() }
        .wrapping_sub(1)
        .wrapping_add(tr_torrent_queue::MinQueuePosition);
    //|     for (auto* const tor : torrents)
    //|     {
    for tor in torrents.iter().copied() {
        //|         if (auto const pos = tor->queue_position(); pos != last_consecutive_pos)
        //|         {
        {
            // SAFETY: tor is a live torrent, as upstream
            let pos = unsafe { (*tor).queue_position() };
            if pos != last_consecutive_pos {
                //|             tor->set_queue_position(pos + 1U);
                // SAFETY: tor is a live torrent, as upstream
                unsafe { (*tor).set_queue_position(pos.wrapping_add(1)) };
            //|         }
            //|         else
            //|         {
            } else {
                //|             --last_consecutive_pos;
                last_consecutive_pos = last_consecutive_pos.wrapping_sub(1);
                //|         }
            }
        }
        //|     }
    }
    //| }
}
//|
//| void tr_torrentsQueueMoveBottom(tr_torrent* const* torrents_in, size_t torrent_count)
//| {
pub fn tr_torrentsQueueMoveBottom(torrents_in: &[*mut tr_torrent]) {
    //|     auto torrents = std::vector<tr_torrent*>(torrents_in, torrents_in + torrent_count);
    let mut torrents: Vec<*mut tr_torrent> = torrents_in.to_vec();
    //|     std::sort(std::begin(torrents), std::end(torrents), tr_torrent::CompareQueuePosition);
    torrents.sort_unstable_by(|a, b| {
        if tr_torrent::CompareQueuePosition.operator_call(*a, *b) {
            std::cmp::Ordering::Less
        } else if tr_torrent::CompareQueuePosition.operator_call(*b, *a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    //|     for (auto* const tor : torrents)
    //|     {
    for tor in torrents.iter().copied() {
        //|         tor->set_queue_position(tr_torrent_queue::MaxQueuePosition);
        // SAFETY: tor is a live torrent, as upstream
        unsafe { (*tor).set_queue_position(tr_torrent_queue::MaxQueuePosition) };
        //|     }
    }
    //| }
}
//|
//| // --- Start, Stop
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace start_stop_helpers
//| {
pub(crate) mod start_stop_helpers {
    use super::*;
    //| bool torrentShouldQueue(tr_torrent const* const tor)
    //| {
    pub fn torrentShouldQueue(tor: &tr_torrent) -> bool {
        //|     tr_direction const dir = tor->queue_direction();
        let dir = tor.queue_direction();
        //|
        //|     return tor->session->count_queue_free_slots(dir) == 0;
        return tor.session_ref().count_queue_free_slots(dir) == 0;
        //| }
    }
    //|
    //| bool removeTorrentFile(char const* filename, void* /*user_data*/, tr_error* error)
    //| {
    pub fn removeTorrentFile(
        filename: *const c_char,
        user_data: *mut c_void,
        error: Option<&mut tr_error>,
    ) -> bool {
        //|     return tr_sys_path_remove(filename, error);
        return tr_sys_path_remove(filename, error);
        //| }
    }
    //|
    //| void freeTorrent(tr_torrent* tor)
    //| {
    // [deviation: torrent.591] BUG-13, RW-19b S7a (F18): the torrent is the raw `tor` (the session table's Box root since S5), rebuilt as a Box only for the final drop. The doomed_ observers re-enter it by id through the session, so no `Box`/`&mut` is live during the emit.
    /// # Safety
    /// `tor` must be a live torrent allocated by `Box` (the pointer the session table holds) with no reference to it live; it
    /// is freed before this returns, exactly once, so the caller does not use it afterwards. Session thread, as upstream.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub unsafe fn freeTorrent(tor: *mut tr_torrent) {
        //|     auto const lock = tor->unique_lock();
        // SAFETY: tor is a live torrent (contract); the id read ends with the statement
        let (tor_id, lock) = unsafe { ((*tor).id(), tr_torrent::unique_lock(tor)) };
        //|
        //|     TR_ASSERT(!tor->is_running());
        // SAFETY: tor is a live torrent, as upstream
        let running = unsafe { (*tor).is_running() };
        TR_ASSERT!(!running);
        //|
        //|     tr_session* session = tor->session;
        // SAFETY: tor is a live torrent, as upstream
        let session = unsafe { (*tor).session };
        //|
        // [deviation: torrent.559] the swarm is taken before the emit and freed only after it returns (BUG-01)
        //|     tor->doomed_.emit(tor);
        // [deviation: torrent.552] D-111(a): the signal receiver is reached through the raw `tor` pointer (no `&mut tr_torrent` is used for the call), as at the other emit sites.
        // SAFETY: tor is a live torrent, as upstream; the `&mut` to `doomed_` stays live while the observers run, and an observer that re-enters the torrent through `tor` and touches `doomed_` aliases it (Phase 4 Miri list, D-106(a), D-111(a)).
        unsafe { (*tor).doomed_.emit(((*tor).id(),)) };
        // [deviation: torrent.559] the swarm's observer only stops and unlinks it; free it now, outside the emit
        // RW-15a: the swarm is owned by the peer manager, which unlinked it from its lookup in on_torrent_doomed; remove_swarm frees it (a no-op when the session has no manager any more)
        {
            // SAFETY: session is live, as upstream; its peer manager pointer is null or the live manager
            let mgr = unsafe { (*session).peer_mgr_.ptr_ };
            if !mgr.is_null() {
                // SAFETY: mgr is non-null, hence the live peer manager of the session
                unsafe { (*mgr).remove_swarm(tor_id) };
            }
        }
        //|
        //|     session->announcer_->removeTorrent(tor);
        // SAFETY: session is live, as upstream
        unsafe {
            (*session)
                .announcer_
                .as_deref_mut()
                .unwrap()
                .removeTorrent(&*tor)
        };
        //|
        //|     session->torrents().remove(tor, tr_time());
        // SAFETY: session is live, as upstream; the write runs under `lock` taken above (as upstream), the lock the off-thread table reads in `registration` take (BUG-91)
        unsafe { (*session).torrents_.remove(&*tor, tr_time()) };
        //|
        //|     if (!session->isClosing())
        // SAFETY: the torrent's session is live, as upstream
        if !unsafe { (*session).isClosing() } {
            //|     {
            //|         session->torrent_queue().remove(tor->id());
            // SAFETY: session is live and tor is a live torrent, as upstream
            unsafe { (*session).torrent_queue_.remove((*tor).id()) };
            //|     }
        }
        //|
        //|     delete tor;
        // SAFETY: tor was allocated by Box and is freed exactly once, here, as upstream
        drop(unsafe { Box::from_raw(tor) });
        //| }
    }
    //| } // namespace start_stop_helpers
}
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| // has_any_local_data is true or false if we know whether or not local data exists,
//| // or unset if we don't know and need to check for ourselves
//| void tr_torrent::start(bool bypass_queue, std::optional<bool> has_any_local_data)
//| {
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S7a (form B): `start` goes by torrent id (session pointer and id). The torrent is looked up under the session lock `start` takes (a registered torrent is in the table from addTorrent to freeTorrent, so the lookup does not fail on any traced path), and no reference to it is live across `run_for_torrent`, which runs start_in_session_thread inline on the session thread, where a completeness callback may remove (free) it (BUG-86).
    pub(crate) fn start_by_id(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        bypass_queue: bool,
        has_any_local_data: Option<bool>,
    ) {
        // SAFETY: session is the live session (as upstream's `session`); the table pointer is the live torrent's Box root (S5);
        // every `(*tor)` / `&*tor` / `&mut *tor` reborrow ends with its statement, and none is live at `run_for_torrent`
        unsafe {
            //|     using namespace start_stop_helpers;
            // [no-equivalent: using-directive]
            //|
            //|     auto const lock = unique_lock();
            let lock = tr_session::unique_lock(session);
            let tor = (*session).torrents_.get(id);
            if tor.is_null() {
                return;
            }
            //|
            //|     switch (activity())
            //|     {
            match (*tor).activity() {
                //|     case TR_STATUS_SEED:
                //|     case TR_STATUS_DOWNLOAD:
                TR_STATUS_SEED | TR_STATUS_DOWNLOAD => {
                    //|         return; /* already started */
                    return;
                }
                //|
                //|     case TR_STATUS_SEED_WAIT:
                //|     case TR_STATUS_DOWNLOAD_WAIT:
                TR_STATUS_SEED_WAIT | TR_STATUS_DOWNLOAD_WAIT => {
                    //|         if (!bypass_queue)
                    //|         {
                    if !bypass_queue {
                        //|             return; /* already queued */
                        return;
                        //|         }
                    }
                    //|
                    //|         break;
                    // [no-equivalent: trailing break; the match arm ends the case]
                }
                //|
                //|     case TR_STATUS_CHECK:
                //|     case TR_STATUS_CHECK_WAIT:
                TR_STATUS_CHECK | TR_STATUS_CHECK_WAIT => {
                    //|         /* verifying right now... wait until that's done so
                    //|          * we'll know what completeness to use/announce */
                    //|         return;
                    return;
                }
                //|
                //|     case TR_STATUS_STOPPED:
                TR_STATUS_STOPPED => {
                    //|         if (!bypass_queue && torrentShouldQueue(this))
                    //|         {
                    if !bypass_queue && start_stop_helpers::torrentShouldQueue(&*tor) {
                        //|             set_is_queued();
                        (*tor).set_is_queued(true);
                        //|             return;
                        return;
                        //|         }
                    }
                    //|
                    //|         break;
                    // [no-equivalent: trailing break; the match arm ends the case]
                }
                // the C enum is a u8 newtype (not exhaustive in Rust); values outside the listed ones do nothing, as upstream's switch has no default
                _ => {} //|     }
            }
            //|
            //|     /* don't allow the torrent to be started if the files disappeared */
            //|     if (set_local_error_if_files_disappeared(this, has_any_local_data))
            //|     {
            if set_local_error_if_files_disappeared(&mut *tor, has_any_local_data) {
                //|         return;
                return;
                //|     }
            }
            //|
            //|     /* allow finished torrents to be resumed */
            //|     if (tr_torrentIsSeedRatioDone(this))
            //|     {
            if tr_torrentIsSeedRatioDone(&*tor) {
                //|         tr_logAddInfoTor(this, _("Restarted manually -- disabling its seed ratio"));
                tr_logAddInfoTor!(
                    (*tor),
                    __!(b"Restarted manually -- disabling its seed ratio").to_vec()
                );
                //|         set_seed_ratio_mode(TR_RATIOLIMIT_UNLIMITED);
                (*tor).set_seed_ratio_mode(TR_RATIOLIMIT_UNLIMITED);
                //|     }
            }
            //|
            //|     is_running_ = true;
            (*tor).is_running_ = true;
            //|     set_dirty();
            (*tor).set_dirty(true);
            //|     session->run_in_session_thread([this]() { start_in_session_thread(); });
            // [deviation: torrent.582] re-resolved by id on the session thread
            // SAFETY: run_for_torrent passes the live torrent found by id, on the session thread
            run_for_torrent(session, id, |this| unsafe {
                tr_torrent::start_in_session_thread(this)
            });
            drop(lock);
            //| }
        }
    }
}
//|
//| void tr_torrent::start_in_session_thread()
//| {
// [deviation: torrent.582] BUG-12 (A03-B5): the closures that start, stop, remove, move and rename a torrent no longer capture the raw `tr_torrent*`. They capture the torrent id and re-resolve it on the session thread, as `on_verify_done` does, and are dropped when the torrent is gone (or, except for remove, being deleted). `f` gets the raw pointer, not a `&mut`, so D-111(a) (no `&mut tr_torrent` live across re-entrant calls) holds; `gone` runs when the torrent was not found.
fn run_for_torrent_with(
    session: *mut tr_session,
    id: tr_torrent_id_t,
    skip_deleting: bool,
    f: impl FnOnce(*mut tr_torrent) + Send + 'static,
    gone: impl FnOnce() + Send + 'static,
) {
    let session_p = SessionPtr::new(session);
    // SAFETY: session is live and outlives the tasks its thread runs (upstream contract); the closure holds only the id and the SessionPtr.
    unsafe {
        tr_session::run_in_session_thread(
            session,
            move || {
                // SAFETY: this closure runs on the session thread, where the torrent map may be read.
                let tor = unsafe { (*session_p.get()).torrents_.get(id) };
                // SAFETY: tor is checked non-null before the dereference (short-circuit).
                if tor.is_null() || (skip_deleting && unsafe { (*tor).is_deleting_ }) {
                    gone();
                    return;
                }
                f(tor);
            },
            (),
        );
    }
}
/// Runs `f` on the session thread with the live torrent `id`; does nothing when it is gone or being deleted.
pub(crate) fn run_for_torrent(
    session: *mut tr_session,
    id: tr_torrent_id_t,
    f: impl FnOnce(*mut tr_torrent) + Send + 'static,
) {
    run_for_torrent_with(session, id, true, f, || {});
}
impl tr_torrent {
    // [deviation: torrent.557] RW-27: the receiver stays the raw `this: *mut tr_torrent`: `announcer_->startTorrent(this)` stores the pointer and the signal observers get it, so the drain of the queued `done_` signal and those calls need no `&mut tr_torrent` live. The torrent's own state is set through call-scoped `&mut` reborrows that end before each of them.
    // SAFETY: the caller passes a live torrent; no reference to it is live across the drain, the announcer call and the emit
    pub unsafe fn start_in_session_thread(this: *mut tr_torrent) {
        //|     using namespace start_stop_helpers;
        // [no-equivalent: using-directive]
        //|
        //|     TR_ASSERT(session->am_in_session_thread());
        // SAFETY: this is the live torrent and its session is live, as upstream
        let in_session_thread = unsafe { (*(*this).session).am_in_session_thread() };
        TR_ASSERT!(in_session_thread);
        //|     auto const lock = unique_lock();
        // SAFETY: this is the live torrent, as upstream
        let lock = unsafe { tr_torrent::unique_lock(this as *const tr_torrent) };
        //|
        //|     // We are after `torrentStart` and before announcing to trackers/peers,
        //|     // so now is the best time to create wanted empty files.
        //|     create_empty_files();
        // SAFETY: this is the live torrent the caller passed; the reborrow ends at the drain below.
        let tor = unsafe { &mut *this };
        tor.create_empty_files();
        //|
        //|     recheck_completeness();
        // [deviation: torrent.590] BUG-86: the completeness callback may remove the torrent; see `registration`
        let reg = tor.registration();
        // SAFETY: this is the live torrent the caller passed; `tor` is not used until it is re-derived below
        unsafe { tr_torrent::recheck_completeness_queued(this) };
        if tr_torrent::registered_torrent_gone(reg) {
            return;
        }
        // [deviation: torrent.590] BUG-11c: no `&mut tr_torrent` is live here: drain the done_ signal
        tr_torrent::emit_pending_signals(this);
        //|     set_is_queued(false);
        // SAFETY: this is the live torrent the caller passed; the reborrow ends before the announcer call below.
        let tor = unsafe { &mut *this };
        tor.set_is_queued(false);
        //|
        //|     time_t const now = tr_time();
        let now = tr_time();
        //|
        //|     is_running_ = true;
        tor.is_running_ = true;
        //|     date_started_ = now;
        tor.date_started_ = now;
        //|     mark_changed();
        tor.mark_changed();
        //|     error().clear();
        tor.error().clear();
        //|     finished_seeding_by_idle_ = false;
        tor.finished_seeding_by_idle_ = false;
        //|
        //|     bytes_uploaded_.start_new_session();
        tor.bytes_uploaded_.start_new_session();
        //|     bytes_downloaded_.start_new_session();
        tor.bytes_downloaded_.start_new_session();
        //|     bytes_corrupt_.start_new_session();
        tor.bytes_corrupt_.start_new_session();
        //|     set_dirty();
        tor.set_dirty(true);
        //|
        //|     session->announcer_->startTorrent(this);
        // SAFETY: session is live, as upstream; tor is not used again before it is re-derived below
        unsafe {
            (*(*this).session)
                .announcer_
                .as_deref_mut()
                .unwrap()
                .startTorrent(&*this)
        };
        //|     lpdAnnounceAt = now;
        // SAFETY: this is the live torrent the caller passed; no reference to it is held across this call.
        unsafe { (*this).lpdAnnounceAt = now };
        //|     started_.emit(this);
        // [deviation: torrent.552] D-111(a): the signal receiver is derived from the raw `this` (no `&mut tr_torrent` is live); observers get `this`.
        // SAFETY: this is the live torrent; the `&mut` to the signal field stays live while the observers run, and an observer that re-enters the torrent through `this` and touches that same signal aliases it (Phase 4 Miri list, D-106(a), D-111(a))
        unsafe { (*this).started_.emit(((*this).id(),)) };
        //| }
    }
}
//|
//| void tr_torrent::stop_now()
//| {
impl tr_torrent {
    // [deviation: torrent.557] RW-27: the receiver stays the raw `this: *mut tr_torrent`: `verify_remove`, the `stopped_` observers, `announcer_->stopTorrent(this)` and `close_torrent_files` take or reach the torrent through the session and can re-enter it. The torrent's own state is read and written through call-scoped `&mut` reborrows that end before each of them.
    // SAFETY: the caller passes a live torrent; no reference to it is live across the session and announcer calls
    pub unsafe fn stop_now(this: *mut tr_torrent) {
        //|     TR_ASSERT(session->am_in_session_thread());
        // SAFETY: this is the live torrent and its session is live, as upstream
        let in_session_thread = unsafe { (*(*this).session).am_in_session_thread() };
        TR_ASSERT!(in_session_thread);
        //|     auto const lock = unique_lock();
        // SAFETY: this is the live torrent, as upstream
        let lock = unsafe { tr_torrent::unique_lock(this as *const tr_torrent) };
        //|
        //|     auto const now = tr_time();
        let now = tr_time();
        // SAFETY: this is the live torrent the caller passed; the reborrow ends before `verify_remove` below.
        let tor = unsafe { &mut *this };
        //|     seconds_downloading_before_current_start_ = seconds_downloading(now);
        tor.seconds_downloading_before_current_start_ = tor.seconds_downloading(now);
        //|     seconds_seeding_before_current_start_ = seconds_seeding(now);
        tor.seconds_seeding_before_current_start_ = tor.seconds_seeding(now);
        //|
        //|     is_running_ = false;
        tor.is_running_ = false;
        //|     is_stopping_ = false;
        tor.is_stopping_ = false;
        //|     mark_changed();
        tor.mark_changed();
        //|
        //|     if (!session->isClosing())
        //|     {
        if !tor.session_ref().isClosing() {
            //|         tr_logAddInfoTor(this, _("Pausing torrent"));
            tr_logAddInfoTor!(tor, __!(b"Pausing torrent").to_vec());
            //|     }
        }
        //|
        //|     session->verify_remove(this);
        // SAFETY: session is live, as upstream; tor is not used again before it is re-derived below
        unsafe { (*(*this).session).verify_remove(this) };
        //|
        //|     stopped_.emit(this);
        // [deviation: torrent.552] D-111(a): the signal receiver is derived from the raw `this` (no `&mut tr_torrent` is live); observers get `this`.
        // SAFETY: this is the live torrent; the `&mut` to the signal field stays live while the observers run, and an observer that re-enters the torrent through `this` and touches that same signal aliases it (Phase 4 Miri list, D-106(a), D-111(a))
        unsafe { (*this).stopped_.emit(((*this).id(),)) };
        //|     session->announcer_->stopTorrent(this);
        // SAFETY: session is live, as upstream
        unsafe {
            (*(*this).session)
                .announcer_
                .as_deref_mut()
                .unwrap()
                .stopTorrent(&*this)
        };
        //|
        //|     session->close_torrent_files(id());
        // SAFETY: this and its session are live, as upstream
        unsafe { tr_session::close_torrent_files((*this).session, (*this).id()) };
        //|
        //|     if (!is_deleting_)
        //|     {
        // SAFETY: this is the live torrent the caller passed; the session calls above have returned and no reference to it is live.
        let tor = unsafe { &mut *this };
        if !tor.is_deleting_ {
            //|         save_resume_file();
            tor.save_resume_file();
            //|     }
        }
        //|
        //|     set_is_queued(false);
        tor.set_is_queued(false);
        //| }
    }
}
//|
//| void tr_torrentRemoveInSessionThread(tr_torrent* tor, bool delete_flag, tr_fileFunc delete_func, void* delete_user_data)
//| {
// BUG-13 (DEFERRED raw trampoline): runs on the session thread from `run_for_torrent_with` and frees the torrent at its end, so it cannot hold a `&mut` parameter across the free.
pub(crate) fn tr_torrentRemoveInSessionThread(
    tor: *mut tr_torrent,
    delete_flag: bool,
    mut delete_func: tr_fileFunc,
    delete_user_data: *mut c_void,
) {
    //|     auto const lock = tor->unique_lock();
    // SAFETY: tor is a live torrent, as upstream
    let lock = unsafe { tr_torrent::unique_lock(tor) };
    //|
    //|     if (delete_flag && tor->has_metainfo())
    //|     {
    // SAFETY: tor is a live torrent, as upstream
    if delete_flag && unsafe { (*tor).has_metainfo() } {
        //|         // ensure the files are all closed and idle before moving
        //|         tor->session->close_torrent_files(tor->id());
        // SAFETY: tor and its session are live, as upstream
        unsafe { tr_session::close_torrent_files((*tor).session, (*tor).id()) };
        //|         tor->session->verify_remove(tor);
        // SAFETY: tor and its session are live, as upstream
        unsafe { (*(*tor).session).verify_remove(tor) };
        //|
        //|         if (delete_func == nullptr)
        //|         {
        if delete_func.is_none() {
            //|             delete_func = start_stop_helpers::removeTorrentFile;
            delete_func = Some(start_stop_helpers::removeTorrentFile);
            //|         }
        }
        //|
        //|         auto const delete_func_wrapper = [&delete_func, delete_user_data](char const* filename)
        //|         {
        let mut delete_func_wrapper = |filename: *const c_char| {
            //|             delete_func(filename, delete_user_data, nullptr);
            (delete_func.unwrap())(filename, delete_user_data, None);
            //|         };
        };
        //|
        //|         auto error = tr_error{};
        let mut error = tr_error::new();
        //|         tor->files().remove(tor->current_dir(), tor->name(), delete_func_wrapper, &error);
        // SAFETY: tor is a live torrent, as upstream
        let tor_ref = unsafe { &*tor };
        tor_ref.files().remove(
            tor_ref.current_dir().sv(),
            tor_ref.name(),
            &mut delete_func_wrapper,
            Some(&mut error),
        );
        //|         if (error)
        //|         {
        if error.operator_bool() {
            //|             tr_logAddWarnTor(
            //|                 tor,
            //|                 fmt::format(
            //|                     fmt::runtime(_("Couldn't remove all torrent files: {error} ({error_code})")),
            //|                     fmt::arg("error", error.message()),
            //|                     fmt::arg("error_code", error.code())));
            // [deviation: torrent.251]
            tr_logAddWarnTor!(
                tor_ref,
                shim::fmt_runtime(
                    b"Couldn't remove all torrent files: {error} ({error_code})",
                    &[
                        ("error", &shim::B(error.message())),
                        ("error_code", &error.code())
                    ]
                )
            );
            //|         }
        }
        //|     }
    }
    //|
    //|     tr_torrentFreeInSessionThread(tor);
    tr_torrentFreeInSessionThread(tor);
    //| }
}
//|
//| void tr_torrentStop(tr_torrent* tor)
//| {
// [deviation: torrent.557] RW-19 S4 (item 21): the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`), so no `&mut tr_torrent` parameter is live across the synchronous `stop_now` when the caller is on the session thread (run_for_torrent runs inline there). The former raw twin `stop_ptr` is gone (its caller do_idle_work_queued calls this fn); the session-thread step is `stop_by_id`.
// SAFETY: the caller passes null or a live torrent; no reference to it is live across the call
pub unsafe fn tr_torrentStop(tor: *mut tr_torrent) {
    //|     if (!tr_isTorrent(tor))
    //|     {
    if !tr_isTorrent_ptr(tor) {
        //|         return;
        return;
        //|     }
    }
    //|
    //|     auto const lock = tor->unique_lock();
    // SAFETY: tor is a live torrent, as upstream
    let _lock = unsafe { tr_torrent::unique_lock(tor as *const tr_torrent) };
    // SAFETY: tor is live; the reborrow ends with the block.
    let (session, id) = unsafe {
        let tor = &mut *tor;
        //|
        //|     tor->start_when_stable_ = false;
        tor.start_when_stable_ = false;
        //|     tor->set_dirty();
        tor.set_dirty(true);
        (tor.session, tor.id())
    };
    //|     tor->session->run_in_session_thread([tor]() { tor->stop_now(); });
    // [deviation: torrent.582] re-resolved by id on the session thread
    tr_torrent::stop_by_id(session, id);
    //| }
}
// [deviation: torrent.557] RW-19 S4: `stop_by_id` is the session-thread step of tr_torrentStop (re-resolved by id, inline on the session thread). The `&mut self` form `stop_mut` is gone (RW-19b S8a, item 28): tr_ioWrite and the Cache's executor call tr_torrentStop on the raw pointer.
impl tr_torrent {
    pub(crate) fn stop_by_id(session: *mut tr_session, id: tr_torrent_id_t) {
        // SAFETY: run_for_torrent passes the live torrent found by id, on the session thread
        run_for_torrent(session, id, |tor| unsafe { tr_torrent::stop_now(tor) });
    }
}
//|
//| void tr_torrentRemove(tr_torrent* tor, bool delete_flag, tr_fileFunc delete_func, void* delete_user_data)
//| {
// [deviation: torrent.557] RW-19b S7c (item 36): the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`, the tr_torrentStop form): on the session thread the removal runs inline and frees the torrent before this returns, so no `&mut tr_torrent` parameter may be protected across it. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text.
/// # Safety
/// `tor` must be null or a live torrent with no reference to it live; the torrent may be freed before this returns.
// SAFETY: the caller upholds the `# Safety` contract above
pub unsafe fn tr_torrentRemove(
    tor: *mut tr_torrent,
    delete_flag: bool,
    delete_func: tr_fileFunc,
    delete_user_data: *mut c_void,
) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     using namespace start_stop_helpers;
    // [no-equivalent: using-directive]
    //|
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->is_deleting_ = true;
    // SAFETY: tor is live (tr_isTorrent above) and unreferenced (contract); the reborrows end with the block, before the
    // removal below (inline on the session thread) frees the torrent
    let (session, id) = unsafe {
        (*tor).is_deleting_ = true;
        ((*tor).session, (*tor).id())
    };
    //|
    //|     tor->session->run_in_session_thread(tr_torrentRemoveInSessionThread, tor, delete_flag, delete_func, delete_user_data);
    // [deviation: torrent.582] re-resolved by id on the session thread (a torrent being deleted is still removed; a second remove finds nothing and is a no-op)
    // delete_user_data is only handed back to delete_func on the session thread, as upstream
    let delete_user_data = shim::SendPtr::new(delete_user_data);
    run_for_torrent_with(
        session,
        id,
        false,
        move |tor| {
            tr_torrentRemoveInSessionThread(tor, delete_flag, delete_func, delete_user_data.get());
        },
        || {},
    );
    //| }
}
//|
//| void tr_torrentFreeInSessionThread(tr_torrent* tor)
//| {
// BUG-13 (DEFERRED raw trampoline): frees the torrent (`Box::from_raw`), so it takes the pointer the session owns.
pub(crate) fn tr_torrentFreeInSessionThread(tor: *mut tr_torrent) {
    //|     using namespace start_stop_helpers;
    // [no-equivalent: using-directive]
    //|
    //|     TR_ASSERT(tr_isTorrent(tor));
    TR_ASSERT!(tr_isTorrent_ptr(tor));

    //|     TR_ASSERT(tor->session->am_in_session_thread());
    // SAFETY: tor and its session are live, as upstream
    let in_session_thread = unsafe { (*(*tor).session).am_in_session_thread() };
    TR_ASSERT!(in_session_thread);
    //|
    //|     if (!tor->session->isClosing())
    //|     {
    // SAFETY: the torrent's session is live, as upstream
    if !unsafe { (*(*tor).session).isClosing() } {
        //|         tr_logAddInfoTor(tor, _("Removing torrent"));
        // SAFETY: tor is a live torrent, as upstream
        let tor_ref = unsafe { &*tor };
        tr_logAddInfoTor!(tor_ref, __!(b"Removing torrent").to_vec());
        //|     }
    }
    //|
    //|     tor->set_dirty(!tor->is_deleting_);
    // SAFETY: tor is a live torrent, as upstream
    unsafe { (*tor).set_dirty(!(*tor).is_deleting_) };
    //|     tor->stop_now();
    // SAFETY: tor is a live torrent, as upstream
    unsafe { tr_torrent::stop_now(tor) };
    //|
    //|     if (tor->is_deleting_)
    //|     {
    // SAFETY: tor is a live torrent, as upstream
    if unsafe { (*tor).is_deleting_ } {
        // SAFETY: tor is a live torrent, as upstream
        let tor_ref = unsafe { &*tor };
        // SAFETY: tor and its session are live, as upstream
        let torrent_dir = unsafe { (*(*tor).session).torrentDir() };
        // SAFETY: tor and its session are live, as upstream
        let resume_dir = unsafe { (*(*tor).session).resumeDir() };
        //|         tr_torrent_metainfo::remove_file(tor->session->torrentDir(), tor->name(), tor->info_hash_string(), ".torrent"sv);
        tr_torrent_metainfo::remove_file(
            torrent_dir,
            tor_ref.name(),
            tor_ref.info_hash_string().sv(),
            sv!(".torrent"),
        );
        //|         tr_torrent_metainfo::remove_file(tor->session->torrentDir(), tor->name(), tor->info_hash_string(), ".magnet"sv);
        tr_torrent_metainfo::remove_file(
            torrent_dir,
            tor_ref.name(),
            tor_ref.info_hash_string().sv(),
            sv!(".magnet"),
        );
        //|         tr_torrent_metainfo::remove_file(tor->session->resumeDir(), tor->name(), tor->info_hash_string(), ".resume"sv);
        tr_torrent_metainfo::remove_file(
            resume_dir,
            tor_ref.name(),
            tor_ref.info_hash_string().sv(),
            sv!(".resume"),
        );
        //|     }
    }
    //|
    //|     freeTorrent(tor);
    // SAFETY: tor is the Box root the session table held (released by Box::into_raw when the session took the torrent), live, with no reference to it live; it is freed exactly once, here.
    unsafe { start_stop_helpers::freeTorrent(tor) };

    //| }
}
//|
//| // ---
//|
//| // Sniff out newly-added seeds so that they can skip the verify step
//| bool tr_torrent::is_new_torrent_a_seed()
//| {
impl tr_torrent {
    pub fn is_new_torrent_a_seed(&mut self) -> bool {
        //|     if (!has_metainfo())
        //|     {
        if !self.has_metainfo() {
            //|         return false;
            return false;
            //|     }
        }
        //|
        //|     for (tr_file_index_t i = 0, n = file_count(); i < n; ++i)
        //|     {
        {
            let mut i: tr_file_index_t = 0;
            let n = self.file_count() as tr_file_index_t;
            while i < n {
                //|         // it's not a new seed if a file is missing
                //|         auto const found = find_file(i);
                let found = self.find_file(i);
                //|         if (!found)
                //|         {
                let Some(found) = found else {
                    //|             return false;
                    return false;
                    //|         }
                };
                //|
                //|         // it's not a new seed if a file is partial
                //|         if (tr_strv_ends_with(found->filename(), tr_torrent_files::PartialFileSuffix))
                //|         {
                if tr_strv_ends_with(found.filename().sv(), tr_torrent_files::PartialFileSuffix) {
                    //|             return false;
                    return false;
                    //|         }
                }
                //|
                //|         // it's not a new seed if a file size is wrong
                //|         if (found->size != file_size(i))
                //|         {
                if found.base.size != self.file_size(i) {
                    //|             return false;
                    return false;
                    //|         }
                }
                //|
                //|         // it's not a new seed if it was modified after it was added
                //|         if (found->last_modified_at >= date_added_)
                //|         {
                if found.base.last_modified_at >= self.date_added_ {
                    //|             return false;
                    return false;
                    //|         }
                }
                //|     }
                i = i.wrapping_add(1);
            }
        }
        //|
        //|     // check the first piece
        //|     return ensure_piece_is_checked(0);
        return self.ensure_piece_is_checked(0);
        //| }
    }
}
//|
//| void tr_torrent::on_metainfo_updated()
//| {
impl tr_torrent {
    pub fn on_metainfo_updated(&mut self) {
        //|     completion_ = tr_completion{ this, &block_info() };
        self.completion_ = tr_completion::new__2(self.block_info());
        //|     obfuscated_hash_ = tr_sha1::digest("req2"sv, info_hash());
        // the digest reads only this torrent's info hash, which lives in the struct (a safe call)
        self.obfuscated_hash_ = tr_sha1::digest((sv!("req2"), self.info_hash()));
        //|     fpm_ = tr_file_piece_map{ metainfo_ };
        self.fpm_ = tr_file_piece_map::new(&self.metainfo_);
        //|     file_mtimes_.resize(file_count());
        self.file_mtimes_.resize(self.file_count(), 0);
        //|     file_priorities_ = tr_file_priorities{ &fpm_ };
        self.file_priorities_ = tr_file_priorities::new(&self.fpm_);
        //|     files_wanted_ = tr_files_wanted{ &fpm_ };
        self.files_wanted_ = tr_files_wanted::new(&self.fpm_);
        //|     checked_pieces_ = tr_bitfield{ size_t(piece_count()) };
        self.checked_pieces_ = tr_bitfield::new(self.piece_count() as usize);
        //| }
    }
}
//|
//| void tr_torrent::on_metainfo_completed()
//| {
impl tr_torrent {
    // [deviation: torrent.590] BUG-86: returns true when a completeness callback removed the torrent (it is freed: the caller must not touch it)
    // [deviation: torrent.557] RW-19b S7b (form B): the receiver is the raw `this: *mut tr_torrent`: the recheck may free
    // the torrent (a completeness callback) and tr_torrentVerify / start_by_id re-enter it through the session table, so no
    // `&mut tr_torrent` is protected across them. Not by id (design (c)): its public entries (tr_torrentSetMetainfoFromFile,
    // the magnet completion) carry no session lock, so a lookup would add an unlocked read of the table.
    /// # Safety
    /// `this` must be a live torrent with no reference to it live; the caller does not touch it after a `true` return.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub(crate) unsafe fn on_metainfo_completed(this: *mut tr_torrent) -> bool {
        // SAFETY: this is live and unreferenced (contract); every `(*this)` / `&*this` / `&mut *this` reborrow ends with its
        // statement, none is live at tr_torrentVerify, recheck_completeness_queued, emit_pending_signals or start_by_id, and
        // after the BUG-86 gone check reports the torrent freed nothing of it is touched. A `false` return leaves it live (the
        // callers touch it after `false`; S7a review N3 trace): start_by_id is reached only in the seed branch right after the
        // inlined recheck set `completeness_` from `completion_.status()`; start_in_session_thread runs only create_empty_files
        // before its own recheck, which so sees no change and runs no completeness callback (no free); the verify branch
        // (tr_torrentVerify -> verify_by_id: stop and verify queue; a removed queued verify does not recheck, K4) frees nothing.
        unsafe {
            //|     // we can look for files now that we know what files are in the torrent
            //|     refresh_current_dir();
            (*this).refresh_current_dir();
            //|
            //|     callScriptIfEnabled(this, TR_SCRIPT_ON_TORRENT_ADDED);
            callScriptIfEnabled(&*this, TR_SCRIPT_ON_TORRENT_ADDED);
            //|
            //|     if (session->shouldFullyVerifyAddedTorrents() || !is_new_torrent_a_seed())
            //|     {
            if (*this).session_ref().shouldFullyVerifyAddedTorrents()
                || !(*this).is_new_torrent_a_seed()
            {
                //|         // Potentially, we are in `tr_torrent::init`,
                //|         // and we don't want any file created before `tr_torrent::start`
                //|         // so we Verify but we don't Create files.
                tr_torrentVerify(this);
            //|         tr_torrentVerify(this);
            //|     }
            //|     else
            //|     {
            } else {
                (*this).completion_.set_has_all();
                //|         completion_.set_has_all();
                // [deviation: torrent.590] RW-19b S7b: recheck_completeness inlined (registration, the raw recheck, BUG-86 gone check, drain)
                let reg = (*this).registration();
                tr_torrent::recheck_completeness_queued(this);
                if tr_torrent::registered_torrent_gone(reg) {
                    // [deviation: torrent.590] BUG-86: the completeness callback removed the torrent: nothing of it may be read or written
                    return true;
                }
                tr_torrent::emit_pending_signals(this);
                //|         recheck_completeness();
                (*this).date_done_ = (*this).date_added_; // Must be after recheck_completeness()
                                                          //|         date_done_ = date_added_; // Must be after recheck_completeness()
                                                          //|
                                                          //|         if (start_when_stable_)
                                                          //|         {
                if (*this).start_when_stable_ {
                    //|             start(false, {});
                    // [deviation: torrent.557] RW-19b S7a: `start` by id
                    tr_torrent::start_by_id((*this).session, (*this).id(), false, None);
                //|         }
                } else if (*this).is_running() {
                    //|         else if (is_running())
                    //|         {
                    (*this).stop_soon();
                    //|             stop_soon();
                }
                //|         }
            }
            //|     }
            false
        }
    }
}
//| }
//|
//| void tr_torrent::init(tr_ctor const& ctor)
//| {
impl tr_torrent {
    // [deviation: torrent.590] RW-27: `init` is four steps run in the upstream order by `init` below: dirs (session, lock, directories, bandwidth, labels, `addTorrent`), load-resume, announcer-register (the .torrent/.magnet copy and `announcer_->addTorrent`), start-decision. RW-19b item 30: dirs is split at `session->addTorrent(this)`, which `init` runs on its raw root between `init_dirs_` and `init_dirs_tail_`, so the session table stores the root pointer.
    fn init_dirs_(&mut self, ctor: &tr_ctor) -> (shim::RecursiveRawGuard, i64) {
        //|     session = ctor.session();
        self.session = ctor.session();
        let session = self.session;
        //|     TR_ASSERT(session != nullptr);
        TR_ASSERT!(!session.is_null());
        //|     auto const lock = unique_lock();
        let lock = self.session_lock();
        //|
        //|     auto const now_sec = tr_time();
        let now_sec = tr_time();
        //|
        //|     on_metainfo_updated();
        self.on_metainfo_updated();
        //|
        //|     if (auto dir = ctor.download_dir(TR_FORCE); !std::empty(dir))
        //|     {
        {
            let mut dir = ctor.download_dir(TR_FORCE);
            if !dir.is_empty() {
                //|         download_dir_ = dir;
                self.download_dir_.operator_assign__2(dir);
            //|     }
            } else {
                dir = ctor.download_dir(TR_FALLBACK);
                if !dir.is_empty() {
                    //|     else if (dir = ctor.download_dir(TR_FALLBACK); !std::empty(dir))
                    //|     {
                    //|         download_dir_ = dir;
                    self.download_dir_.operator_assign__2(dir);
                    //|     }
                }
            }
        }
        //|
        //|     if (tr_sessionIsIncompleteDirEnabled(session))
        //|     {
        if tr_sessionIsIncompleteDirEnabled(self.session_ref()) {
            //|         auto const& dir = ctor.incomplete_dir();
            let dir = ctor.incomplete_dir();
            //|         incomplete_dir_ = !std::empty(dir) ? dir : session->incompleteDir();
            // SAFETY: session is the live session that owns this torrent, as upstream
            let session_dir = unsafe { (*session).incompleteDir() };
            self.incomplete_dir_.operator_assign__2(if !dir.is_empty() {
                dir
            } else {
                session_dir
            });
            //|     }
        }
        //|
        //|     bandwidth().set_parent(&session->top_bandwidth_);
        self.bandwidth__2()
            .set_parent_shared(Some(&self.session_ref().top_bandwidth_));
        //|     bandwidth().set_priority(ctor.bandwidth_priority());
        self.bandwidth().set_priority(ctor.bandwidth_priority());
        //|     error().clear();
        self.error().clear();
        //|     finished_seeding_by_idle_ = false;
        self.finished_seeding_by_idle_ = false;
        //|
        //|     set_labels(ctor.labels());
        self.set_labels(ctor.labels());
        (lock, now_sec)
    }
    //|
    //|     session->addTorrent(this);
    // [deviation: torrent.590] RW-19b item 30: the call runs in `init` on the raw root (`tr_session::addTorrent(session, this)`), between `init_dirs_` and this tail
    fn init_dirs_tail_(&mut self, now_sec: i64) {
        //|
        //|     TR_ASSERT(bytes_downloaded_.during_this_session() == 0U);
        TR_ASSERT!(self.bytes_downloaded_.during_this_session() == 0);
        //|     TR_ASSERT(bytes_uploaded_.during_this_session() == 0);
        TR_ASSERT!(self.bytes_uploaded_.during_this_session() == 0);
        //|
        //|     mark_changed();
        self.mark_changed();
        //|
        //|     // these are defaults that will be overwritten by the resume file
        //|     date_added_ = now_sec;
        self.date_added_ = now_sec;
        //|     set_sequential_download(session->sequential_download());
        self.set_sequential_download(self.session_ref().sequential_download());
    }
    fn init_load_resume_(&mut self, ctor: &tr_ctor) -> Option<bool> {
        //|
        //|     tr_resume::fields_t loaded = {};
        let mut loaded: resume::fields_t = 0;
        //|
        //|     {
        //|         // tr_resume::load() calls a lot of tr_torrentSetFoo() methods
        //|         // that set things as dirty, but... these settings being loaded are
        //|         // the same ones that would be saved back again, so don't let them
        //|         // affect the 'is dirty' flag.
        //|         auto const was_dirty = is_dirty();
        let was_dirty = self.is_dirty();
        //|         auto resume_helper = ResumeHelper{ *this };
        let mut resume_helper = tr_torrent__ResumeHelper::new(self);
        //|         loaded = tr_resume::load(this, resume_helper, tr_resume::All, ctor);
        loaded = resume::load(&mut resume_helper, resume::All, ctor);
        //|         set_dirty(was_dirty);
        self.set_dirty(was_dirty);
        //|         tr_torrent_metainfo::migrate_file(session->torrentDir(), name(), info_hash_string(), ".torrent"sv);
        tr_torrent_metainfo::migrate_file(
            self.session_ref().torrentDir(),
            self.name(),
            self.info_hash_string().sv(),
            b".torrent",
        );
        //|     }
        //|
        //|     completeness_ = completion_.status();
        self.completeness_ = self
            .completion_
            .status(&|piece| self.piece_is_wanted(piece));
        //|
        //|     ctor.init_torrent_priorities(*this);
        ctor.init_torrent_priorities(self);
        //|     ctor.init_torrent_wanted(*this);
        ctor.init_torrent_wanted(self);
        //|
        //|     refresh_current_dir();
        self.refresh_current_dir();
        //|
        //|     if ((loaded & tr_resume::Speedlimit) == 0)
        //|     {
        if (loaded & resume::Speedlimit) == 0 {
            //|         use_speed_limit(TR_UP, false);
            self.use_speed_limit(TR_UP, false);
            //|         set_speed_limit(TR_UP, session->speed_limit(TR_UP));
            self.set_speed_limit(TR_UP, self.session_ref().speed_limit(TR_UP));
            //|         use_speed_limit(TR_DOWN, false);
            self.use_speed_limit(TR_DOWN, false);
            //|         set_speed_limit(TR_DOWN, session->speed_limit(TR_DOWN));
            self.set_speed_limit(TR_DOWN, self.session_ref().speed_limit(TR_DOWN));
            //|         tr_torrentUseSessionLimits(this, true);
            tr_torrentUseSessionLimits(self, true);
            //|     }
        }
        //|
        //|     if ((loaded & tr_resume::Ratiolimit) == 0)
        //|     {
        if (loaded & resume::Ratiolimit) == 0 {
            //|         set_seed_ratio_mode(TR_RATIOLIMIT_GLOBAL);
            self.set_seed_ratio_mode(TR_RATIOLIMIT_GLOBAL);
            //|         set_seed_ratio(session->desiredRatio());
            self.set_seed_ratio(self.session_ref().desiredRatio());
            //|     }
        }
        //|
        //|     if ((loaded & tr_resume::Idlelimit) == 0)
        //|     {
        if (loaded & resume::Idlelimit) == 0 {
            //|         set_idle_limit_mode(TR_IDLELIMIT_GLOBAL);
            self.set_idle_limit_mode(TR_IDLELIMIT_GLOBAL);
            //|         set_idle_limit_minutes(session->idleLimitMinutes());
            // [deviation: torrent.585] BUG-12 (A03-B8): a session value above 65535 is clamped, not wrapped (70000 became 4464)
            self.set_idle_limit_minutes(
                u16::try_from(self.session_ref().idleLimitMinutes()).unwrap_or(u16::MAX),
            );
            //|     }
        }
        //|
        //|     auto has_any_local_data = std::optional<bool>{};
        let mut has_any_local_data: Option<bool> = None;
        //|     if ((loaded & tr_resume::Progress) != 0)
        //|     {
        if (loaded & resume::Progress) != 0 {
            //|         // if tr_resume::load() loaded progress info, then initCheckedPieces()
            //|         // has already looked for local data on the filesystem
            //|         has_any_local_data = std::any_of(
            //|             std::begin(file_mtimes_),
            //|             std::end(file_mtimes_),
            has_any_local_data = Some(self.file_mtimes_.iter().any(|&mtime| mtime > 0));
            //|             [](auto mtime) { return mtime > 0; });
        }
        //|     }
        has_any_local_data
    }
    fn init_announcer_register_(&mut self, ctor: &tr_ctor) -> bool {
        let session = self.session;
        //|
        let file_path = self.store_file();
        //|     auto const file_path = store_file();
        //|
        //|     // if we don't have a local .torrent or .magnet file already,
        //|     // assume the torrent is new
        let is_new_torrent = !tr_sys_path_exists__2(&file_path, None);
        //|     bool const is_new_torrent = !tr_sys_path_exists(file_path);
        //|
        //|     // The copy lands in the config dir, so leave it to the session that holds the dir.
        //|     // is_new_torrent still stands. It describes the torrent, not what this session may write.
        if is_new_torrent && self.session_ref().mayWriteConfigDir() {
            //|     if (is_new_torrent && session->mayWriteConfigDir())
            //|     {
            let mut error = tr_error::new();
            //|         auto error = tr_error{};
            //|
            //|         if (has_metainfo()) // torrent file
            //|         {
            if self.has_metainfo() {
                //|             ctor.save(file_path, &error);
                ctor.save(&file_path, Some(&mut error));
            //|         }
            } else {
                //|         else // magnet link
                //|         {
                let magnet_link = self.magnet();
                //|             auto const magnet_link = magnet();
                tr_file_save__2(&file_path, &magnet_link, Some(&mut error));
                //|             tr_file_save(file_path, magnet_link, &error);
            }
            //|         }
            //|
            //|         if (error)
            //|         {
            if error.operator_bool() {
                //|             this->error().set_local_error(
                //|                 fmt::format(
                //|                     fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
                //|                     fmt::arg("path", file_path),
                //|                     fmt::arg("error", error.message()),
                //|                     fmt::arg("error_code", error.code())));
                // [deviation: torrent.300]
                let errmsg = shim::fmt_runtime(
                    __!(b"Couldn't save '{path}': {error} ({error_code})"),
                    &[
                        ("path", &B(&file_path)),
                        ("error", &B(error.message())),
                        ("error_code", &error.code()),
                    ],
                );
                self.error().set_local_error(&errmsg);
                //|         }
            }
            //|     }
        }
        //|
        //|     torrent_announcer = session->announcer_->addTorrent(this, &tr_torrent::on_tracker_response);
        // [deviation: torrent.556] the upstream member pointer `&tr_torrent::on_tracker_response` is a boxed closure over the member call (no callbacks-statics form for it).
        // SAFETY: session is the live session that owns this torrent, as upstream
        unsafe {
            (*session).announcer_.as_mut().unwrap().addTorrent(
                &*self,
                Some(Box::new(
                    |tor: &mut tr_torrent, event: &tr_tracker_event| {
                        // D-111(a): the announcer's `&mut tr_torrent` is turned into a raw pointer once and not used again; the body reaches the torrent only through it.
                        let tor = tor as *mut tr_torrent;
                        // SAFETY: tor is the live torrent the announcer passed; the call-scoped `&mut` of the member call is the only reference and nothing else is held across it
                        unsafe { (*tor).on_tracker_response_queued(event) };
                        // [deviation: torrent.590] BUG-11c: the `&mut` of the call is gone; drain the signals it queued
                        tr_torrent::emit_pending_signals(tor);
                    },
                )),
            )
        };
        is_new_torrent
    }
    // [deviation: torrent.590] BUG-86: returns true when a completeness callback removed (freed) the torrent; `init` and `tr_torrentNew` then touch nothing more. RW-19b item 30: a raw receiver, so no reference to the torrent is protected across the callback that may free it
    // SAFETY: the caller (`init`) passes the live torrent and holds no reference to it
    #[must_use]
    unsafe fn init_start_decision_(
        this: *mut tr_torrent,
        is_new_torrent: bool,
        has_any_local_data: Option<bool>,
        now_sec: i64,
    ) -> bool {
        // SAFETY: this is live and unreferenced (caller); each `(*this)` reborrow ends with its statement, and after a
        // removing completeness callback (BUG-86) the torrent is not touched again
        unsafe {
            //|
            //|     if (auto const has_metainfo = this->has_metainfo(); is_new_torrent && has_metainfo)
            //|     {
            {
                let has_metainfo = (*this).has_metainfo();
                if is_new_torrent && has_metainfo {
                    //|         on_metainfo_completed();
                    // [deviation: torrent.590] BUG-86: a removing completeness callback freed the torrent: return before reading it; `tr_torrentNew` holds a raw pointer (not a Box) and returns null
                    if tr_torrent::on_metainfo_completed(this) {
                        return true;
                    }
                //|     }
                } else if (*this).start_when_stable_ {
                    //|     else if (start_when_stable_)
                    //|     {
                    //|         auto const bypass_queue = !has_metainfo; // to fetch metainfo from peers
                    let bypass_queue = !has_metainfo;
                    //|         start(bypass_queue, has_any_local_data);
                    // [deviation: torrent.557] RW-19b S7a: `start` by id
                    tr_torrent::start_by_id(
                        (*this).session,
                        (*this).id(),
                        bypass_queue,
                        has_any_local_data,
                    );
                //|     }
                } else {
                    //|     else
                    //|     {
                    //|         set_local_error_if_files_disappeared(this, has_any_local_data);
                    set_local_error_if_files_disappeared(&mut *this, has_any_local_data);
                    //|     }
                }
            }
            //|
            //|     // Recover from the bug reported at https://github.com/transmission/transmission/issues/6899
            //|     if (is_done() && date_done_ == time_t{})
            //|     {
            if (*this).is_done() && (*this).date_done_ == 0 {
                //|         date_done_ = now_sec;
                (*this).date_done_ = now_sec;
                //|     }
            }
        }
        //| }
        false
    }
    // [deviation: torrent.590] RW-19b item 30: `init` takes the raw root (no `&mut self` protected across its steps): `addTorrent` stores this pointer in the session table, and a completeness callback in the start decision may remove (free) the torrent (BUG-86)
    /// # Safety
    /// `this` must be the live torrent just leaked from its Box (non-null, aligned), not yet in the session, with no
    /// other reference to it live; the caller is on the session thread or holds the session lock, as upstream.
    // SAFETY: the caller upholds the `# Safety` contract above
    #[must_use]
    pub unsafe fn init(this: *mut tr_torrent, ctor: &tr_ctor) -> bool {
        // SAFETY: this is live and unreferenced (contract); each `(*this)` step is a reborrow that ends with its
        // statement, so the root that addTorrent stores and the raw start decision see no live reference; the session
        // read from the torrent is the live session of the ctor (`init_dirs_` set it), as upstream
        unsafe {
            let (_lock, now_sec) = (*this).init_dirs_(ctor);
            tr_session::addTorrent((*this).session, this);
            (*this).init_dirs_tail_(now_sec);
            let has_any_local_data = (*this).init_load_resume_(ctor);
            let is_new_torrent = (*this).init_announcer_register_(ctor);
            tr_torrent::init_start_decision_(this, is_new_torrent, has_any_local_data, now_sec)
        }
    }
}
//|
//| void tr_torrent::set_metainfo(tr_torrent_metainfo tm)
//| {
impl tr_torrent {
    // [deviation: torrent.590] RW-27: set_metainfo is three steps (install and queue `got_metainfo_`; `session->onMetadataCompleted`; the dirty/edited/announce-list tail) so that the queued signal is drained with no `&mut tr_torrent` live between the first and the second; `set_metainfo` and `set_metainfo_raw` below run them in this order; RW-19b items 15/15b: `set_metainfo` takes the raw pointer, its two callers pass it.
    fn set_metainfo_install_(&mut self, tm: tr_torrent_metainfo) {
        //|     TR_ASSERT(!has_metainfo());
        TR_ASSERT!(!self.has_metainfo());
        //|     metainfo_ = std::move(tm);
        self.metainfo_ = tm;
        // [deviation: torrent.550]
        self.name_c_ = c_str(self.metainfo_.base.name());
        // [deviation: torrent.352] comment/creator/source/file subpath copies follow the new metainfo (D-106(b)); the refresh restores upstream behaviour (D-093(a)), its locator is in the torrent.352 row.
        self.comment_c_ = c_str(self.metainfo_.comment());
        self.creator_c_ = c_str(self.metainfo_.creator());
        self.source_c_ = c_str(self.metainfo_.source());
        self.file_subpath_c_ = (0..self.metainfo_.file_count())
            .map(|i| c_str(self.metainfo_.file_subpath(i as tr_file_index_t)))
            .collect();
        //|     on_metainfo_updated();
        self.on_metainfo_updated();
        //|
        //|     got_metainfo_.emit(this);
        // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
        self.pending_signals_
            .push_back(tr_torrent__PendingSignal::GotMetainfo);
        // the drain follows in `set_metainfo` / `set_metainfo_raw`, before `session->onMetadataCompleted`
    }
    //|     session->onMetadataCompleted(this);
    // SAFETY: this is the live torrent and its session is live, as upstream; no reference to the torrent is live
    unsafe fn set_metainfo_session_(this: *mut tr_torrent) {
        // SAFETY: as above (the session is the live session that owns this torrent, as upstream)
        unsafe { tr_session::onMetadataCompleted((*this).session, this) };
    }
    // [deviation: torrent.590] RW-19b items 15/15b: upstream's set_metainfo; raw receiver, since the completion it runs
    // may remove (free) the torrent (a completeness callback), so no `&mut tr_torrent` is protected across it
    /// # Safety
    /// `this` must be a live torrent registered in its session, with no reference to it live; the caller is on the
    /// session thread, as upstream.
    // SAFETY: the caller upholds the `# Safety` contract above
    #[must_use]
    pub unsafe fn set_metainfo(this: *mut tr_torrent, tm: tr_torrent_metainfo) -> bool {
        // SAFETY: as the contract; set_metainfo_raw derives only call-scoped references from the pointer
        unsafe { tr_torrent::set_metainfo_raw(this, tm) }
    }
    // [deviation: torrent.590] RW-27: the raw entry: no `&mut tr_torrent` is live while `got_metainfo_` is emitted or `session->onMetadataCompleted` runs.
    // SAFETY: the caller passes a live torrent in a session and holds no reference to it
    #[must_use]
    pub unsafe fn set_metainfo_raw(this: *mut tr_torrent, tm: tr_torrent_metainfo) -> bool {
        // SAFETY: this is live; each reborrow ends before the next raw step
        unsafe { (*this).set_metainfo_install_(tm) };
        tr_torrent::emit_pending_signals(this);
        // SAFETY: this is live and no reference to it is held
        unsafe { tr_torrent::set_metainfo_session_(this) };
        // [deviation: torrent.590] RW-19b S7b: the tail (RW-27's `set_metainfo_finish_(&mut self)`) is inlined here on the raw
        // pointer; BUG-86: returns early (skips on_announce_list_changed) when a completeness callback removed the torrent
        // SAFETY: this is live; each reborrow ends with its statement, none is live at on_metainfo_completed (which may free
        // the torrent), and after it reports the torrent gone nothing of it is touched
        unsafe {
            //|     set_dirty();
            (*this).set_dirty(true);
            //|     mark_edited();
            (*this).mark_edited();
            //|
            //|     on_metainfo_completed();
            if tr_torrent::on_metainfo_completed(this) {
                return true;
            }
            //|     this->on_announce_list_changed();
            (*this).on_announce_list_changed();
            false
            //| }
        }
    }
}
// [deviation: torrent.596] BUG-106 (form B): a call off the session thread runs the add on the session thread and waits
// for its result, so in steady state no thread but the session thread writes `torrents_`, the queue, the swarms or the
// groups (BUG-103 Part B, BUG-106). Inline: on the session thread (RPC add, tr_sessionLoadTorrents), on a registry miss
// (no loop registered: construction or teardown), and when the caller holds the session lock (waiting there could
// deadlock with a queued session-thread closure that takes the lock; no production caller is off the session thread
// with the lock held). A refused post (closed entry, BUG-102) returns null at once; a queued closure dropped unrun ends
// the wait through the channel's disconnect, also null (the existing "could not add" result). Precondition: off the
// session thread, the caller holds no lock, other than the session lock, that session-thread work may take (it waits
// for the session thread, with no timeout). The registry is looked up three times below; an entry removed in between
// only turns an inline miss into null, and removal follows the join in tr_sessionClose, after
// `is_closing_` is set. The callbacks fired inside init (completeness, queue start, verify done) then run on the session thread.
pub fn tr_torrentNew(
    ctor: Option<&mut tr_ctor>,
    setme_duplicate_of: Option<&mut *mut tr_torrent>,
) -> *mut tr_torrent {
    let Some(ctor) = ctor else {
        return tr_torrentNew_here_(None, setme_duplicate_of);
    };
    let session = ctor.session() as usize;
    let off_session_thread =
        crate::session_thread::SessionLoops::am_in_session_thread(session) == Some(false);
    if !off_session_thread
        || crate::session_thread::SessionLoops::session_mutex(session)
            .is_some_and(|m| m.held_by_current_thread())
    {
        return tr_torrentNew_here_(Some(ctor), setme_duplicate_of);
    }
    let ctor_p = shim::SendPtr::new(ctor as *mut tr_ctor);
    let dup_p = shim::SendPtr::new(
        setme_duplicate_of.map_or(std::ptr::null_mut(), |r| r as *mut *mut tr_torrent),
    );
    let (tx, rx) = std::sync::mpsc::sync_channel::<shim::SendPtr<tr_torrent>>(1);
    let queued = crate::session_thread::SessionLoops::run(
        session,
        Box::new(move || {
            // SAFETY: the caller of tr_torrentNew holds `&mut tr_ctor` and the duplicate slot (null or a live `&mut`) and
            // blocks on `rx` until this closure has run or been dropped, so both are live and unused by it meanwhile.
            // The ctor's non-Send contents (verify_done_callback_) move to this thread only while that caller is
            // blocked; the callback is stolen into the torrent here and invoked on the session thread anyway.
            let (ctor, dup) = unsafe { (&mut *ctor_p.get(), dup_p.get().as_mut()) };
            let _ = tx.send(shim::SendPtr::new(tr_torrentNew_here_(Some(ctor), dup)));
        }),
    );
    if !queued {
        return std::ptr::null_mut();
    }
    rx.recv().map_or(std::ptr::null_mut(), |p| p.get())
}
//|
//| tr_torrent* tr_torrentNew(tr_ctor* ctor, tr_torrent** setme_duplicate_of)
//| {
// [deviation: torrent.596] the upstream body, called by the wrapper above on the session thread (or inline)
fn tr_torrentNew_here_(
    ctor: Option<&mut tr_ctor>,
    setme_duplicate_of: Option<&mut *mut tr_torrent>,
) -> *mut tr_torrent {
    //|     TR_ASSERT(ctor != nullptr);
    TR_ASSERT!(ctor.is_some());
    let ctor = ctor.unwrap();
    //|     auto* const session = ctor->session();
    let session = ctor.session();
    //|     TR_ASSERT(session != nullptr);
    TR_ASSERT!(!session.is_null());
    // [deviation: session.622] F-102a: no torrent is created once the session's close has begun. A late done
    // function (torrent-add by URL, rpcimpl.rs onMetadataFetched; a client callback) can reach here on the session
    // thread after closeImplPart1: before closeImplPart2's tail the torrent was added after Part1's free loop and
    // never freed, after it `announcer_` is None (upstream: null dereference, torrent.cc:1029). Callers see the
    // null-and-no-duplicate result (torrent-add answers Error::CORRUPT_TORRENT).
    // SAFETY: session is the live session of the ctor; only the is_closing_ field is read, by place. Its writer is the
    // session thread (closeImplPart1); a caller on another thread may not run concurrently with tr_sessionClose
    // (its contract), so the read does not race
    if unsafe { (*session).is_closing_ } {
        return std::ptr::null_mut();
    }
    //|
    //|     // is the metainfo valid?
    //|     auto metainfo = ctor->steal_metainfo();
    let mut metainfo = ctor.steal_metainfo();
    //|     if (std::empty(metainfo.info_hash_string()))
    //|     {
    if metainfo.base.info_hash_string().empty() {
        //|         return nullptr;
        return std::ptr::null_mut();
        //|     }
    }
    //|
    //|     // is it a duplicate?
    //|     if (auto* const duplicate_of = session->torrents().get(metainfo.info_hash()); duplicate_of != nullptr)
    //|     {
    #[cfg(test)]
    crate::session::bug106_hook("dup_check", session as usize);
    // SAFETY: session is the live session that owns the torrents, as upstream
    let duplicate_of = unsafe { (*session).torrents_.get__2(metainfo.base.info_hash()) };
    if !duplicate_of.is_null() {
        //|         if (setme_duplicate_of != nullptr)
        //|         {
        if let Some(setme) = setme_duplicate_of {
            //|             *setme_duplicate_of = duplicate_of;
            *setme = duplicate_of;
            //|         }
        }
        //|
        //|         return nullptr;
        return std::ptr::null_mut();
        //|     }
    }
    //|
    //|     auto* const tor = new tr_torrent{ std::move(metainfo) };
    let mut tor = tr_torrent::new(metainfo);
    //|     tor->verify_done_callback_ = ctor->steal_verify_done_callback();
    tor.verify_done_callback_ = ctor.steal_verify_done_callback();
    //|     tor->init(*ctor);
    // [deviation: torrent.590] BUG-86: `init` registers the torrent in the session before its completeness callback can run, and the callback may remove (free) it; so `init` gets a raw pointer, and a freed torrent is not returned (null instead)
    // [deviation: torrent.594] BUG-86: user-visible outcomes when a completeness callback removes the torrent during creation (upstream returns a dangling pointer): rpcimpl.rs ~1368 torrent-add answers Error::CORRUPT_TORRENT (no TORRENT_ADDED notify); daemon.rs ~300 logs "Couldn't add torrent file" and leaves the watch file as is; session.rs ~6944/6954 the torrent is not counted in n_torrents
    let tor = Box::into_raw(tor);
    // SAFETY: tor is the live torrent just leaked from its Box (the root, RW-19b item 30); no reference to it is live
    if unsafe { tr_torrent::init(tor, ctor) } {
        return std::ptr::null_mut();
    }
    //|     return tor;
    return tor;
    //| }
}
//|
//| // --- Location
//|
//| void tr_torrent::set_location_in_session_thread(std::string_view const path, bool move_from_old_path, int volatile* setme_state)
//| {
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S7a (form B): by torrent id (session pointer and id), `pub(crate)`: the only caller is the closure of set_location_by_id, which resolved the same id on the same thread with no code between, so the lookup does not fail there (a gone torrent returns before any store). No reference to the torrent is live across tr_torrentStop and tr_torrentVerify, which re-enter it through the table (inline on the session thread).
    pub(crate) fn set_location_in_session_thread(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        path: &[u8],
        move_from_old_path: bool,
        setme_state: tr_torrent__LocationState,
    ) {
        // SAFETY: session is the live session and this runs on its thread (as upstream); the table pointer is the live
        // torrent's Box root (S5); every `(*tor)` / `&*tor` reborrow ends with its statement, none is live at tr_torrentStop,
        // set_download_dir's return or tr_torrentVerify
        unsafe {
            //|     TR_ASSERT(session->am_in_session_thread());
            let in_session_thread = (*session).am_in_session_thread();
            TR_ASSERT!(in_session_thread);
            let tor = (*session).torrents_.get(id);
            if tor.is_null() {
                return;
            }
            //|
            //|     auto ok = true;
            let mut ok = true;
            // [deviation: torrent.581] BUG-64: the verify_remove below aborts a queued or running verify, and an aborted verify never restarts the torrent (tr_torrent__VerifyMediator::on_verify_done restarts only a finished one). A torrent that completed (recheck_completeness moves it out of the incomplete dir) while a verify, which had stopped it, was pending stayed stopped. Remember whether a verify was pending so it is queued again after the move.
            let mut verify_was_pending = false;
            //|     if (move_from_old_path)
            //|     {
            if move_from_old_path {
                //|         if (setme_state != nullptr)
                //|         {
                if let Some(state) = setme_state {
                    //|             *setme_state = TR_LOC_MOVING;
                    // [deviation: torrent.592] upstream int volatile* store: an AtomicI32 store (BUG-13), no longer write_volatile.
                    // [deviation: torrent.592] BUG-13: the `int volatile*` is an `AtomicI32` the caller keeps (a leaked or shared one); a sequentially consistent store replaces the volatile write.
                    state.store(TR_LOC_MOVING as i32, std::sync::atomic::Ordering::SeqCst);
                    //|         }
                }
                //|
                //|         // ensure the files are all closed and idle before moving
                tr_session::close_torrent_files(session, (*tor).id());
                //|         session->close_torrent_files(id());
                // [deviation: torrent.581] see verify_was_pending above
                verify_was_pending = !matches!((*tor).verify_state_, tr_torrent__VerifyState::None);
                (*session).verify_remove(tor as *const tr_torrent);
                //|         session->verify_remove(this);
                //|
                let mut error = tr_error::new();
                //|         auto error = tr_error{};
                ok = (*tor).files().r#move(
                    (*tor).current_dir().sv(),
                    path,
                    (*tor).name(),
                    Some(&mut error),
                );
                //|         ok = files().move(current_dir(), path, name(), &error);
                //|         if (error)
                if error.operator_bool() {
                    //|         {
                    //|             this->error().set_local_error(
                    //|                 fmt::format(
                    //|                     fmt::runtime(_("Couldn't move '{old_path}' to '{path}': {error} ({error_code})")),
                    //|                     fmt::arg("old_path", current_dir()),
                    //|                     fmt::arg("path", path),
                    //|                     fmt::arg("error", error.message()),
                    //|                     fmt::arg("error_code", error.code())));
                    // [deviation: torrent.301]
                    let errmsg = shim::fmt_runtime(
                        __!(b"Couldn't move '{old_path}' to '{path}': {error} ({error_code})"),
                        &[
                            ("old_path", &B((*tor).current_dir().sv())),
                            ("path", &B(path)),
                            ("error", &B(error.message())),
                            ("error_code", &error.code()),
                        ],
                    );
                    (*tor).error().set_local_error(&errmsg);
                    //|             tr_torrentStop(this);
                    tr_torrentStop(tor);
                    //|         }
                }
                //|     }
            }
            //|
            //|     // tell the torrent where the files are
            //|     if (ok)
            //|     {
            if ok {
                //|         set_download_dir(path);
                // RW-19b S7b: the raw set_download_dir (it does not free here: is_new_torrent is false)
                tr_torrent::set_download_dir(tor, path, false);
                //|
                //|         if (move_from_old_path)
                //|         {
                if move_from_old_path {
                    //|             incomplete_dir_.clear();
                    (*tor).incomplete_dir_.clear();
                    //|             current_dir_ = download_dir();
                    (*tor).current_dir_ = (*tor).download_dir();
                    //|         }
                }
                //|     }
            }
            // [deviation: torrent.581] a verify aborted by the move above is queued again, on the new location; tr_torrentVerify stops the torrent if running and the verify-done step restarts it (start_when_stable_).
            if ok && verify_was_pending && !(*tor).is_deleting_ {
                tr_torrentVerify(tor);
            }
            //|
            //|     if (setme_state != nullptr)
            //|     {
            if let Some(state) = setme_state {
                //|         *setme_state = ok ? TR_LOC_DONE : TR_LOC_ERROR;
                // [deviation: torrent.592] upstream int volatile* store: an AtomicI32 store (BUG-13), no longer write_volatile.
                // [deviation: torrent.592] BUG-13: atomic store, see above.
                state.store(
                    if ok {
                        TR_LOC_DONE as i32
                    } else {
                        TR_LOC_ERROR as i32
                    },
                    std::sync::atomic::Ordering::SeqCst,
                );
                //|     }
            }
            //| }
        }
    }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace location_helpers
//| {
mod location_helpers {
    use super::*;
    //| size_t buildSearchPathArray(tr_torrent const* tor, std::string_view* paths)
    //| {
    pub fn buildSearchPathArray(tor: &tr_torrent, paths: &mut [&'static [u8]; 4]) -> usize {
        //|     auto* walk = paths;
        let mut walk: usize = 0;
        //|
        //|     if (auto const& path = tor->download_dir(); !std::empty(path))
        //|     {
        {
            let path = tor.download_dir();
            if !path.empty() {
                //|         *walk++ = path.sv();
                paths[walk] = path.sv_static();
                walk += 1;
                //|     }
            }
        }
        //|
        //|     if (auto const& path = tor->incomplete_dir(); !std::empty(path))
        //|     {
        {
            let path = tor.incomplete_dir();
            if !path.empty() {
                //|         *walk++ = path.sv();
                paths[walk] = path.sv_static();
                walk += 1;
                //|     }
            }
        }
        //|
        //|     return walk - paths;
        return walk;
        //| }
    }
    //| } // namespace location_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_torrent::set_location(std::string_view location, bool move_from_old_path, int volatile* setme_state)
//| {
impl tr_torrent {
    // [deviation: torrent.557] RW-19 S4/S6 (item 22): the body is `set_location_by_id` (torrent id plus session pointer, the MOVING store on the caller's thread, then the move re-resolved by id); the `&mut self` form is gone (S6), its callers call it by id.
    pub(crate) fn set_location_by_id(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        location: &[u8],
        move_from_old_path: bool,
        setme_state: tr_torrent__LocationState,
    ) {
        //|     if (setme_state != nullptr)
        //|     {
        if let Some(state) = setme_state {
            //|         *setme_state = TR_LOC_MOVING;
            // [deviation: torrent.592] upstream int volatile* store: an AtomicI32 store (BUG-13), no longer write_volatile.
            // [deviation: torrent.592] BUG-13: atomic store, see above.
            state.store(TR_LOC_MOVING as i32, std::sync::atomic::Ordering::SeqCst);
            //|     }
        }
        //|
        //|     session->run_in_session_thread([this, loc = std::string(location), move_from_old_path, setme_state]()
        //|                                    { set_location_in_session_thread(loc, move_from_old_path, setme_state); });
        // [deviation: torrent.582] re-resolved by id on the session thread; when the torrent is gone the move reports TR_LOC_ERROR
        // setme_state is written on the session thread only, as upstream
        let state_p = setme_state;
        let loc = location.to_vec();
        // RW-19b S7a: the closure passes the session and the id; set_location_in_session_thread looks the torrent up
        let session_p = SessionPtr::new(session);
        run_for_torrent_with(
            session,
            id,
            true,
            move |_| {
                tr_torrent::set_location_in_session_thread(
                    session_p.get(),
                    id,
                    &loc,
                    move_from_old_path,
                    state_p,
                );
            },
            move || {
                if let Some(state) = state_p {
                    // [deviation: torrent.592] BUG-13: atomic store, see above.
                    state.store(TR_LOC_ERROR as i32, std::sync::atomic::Ordering::SeqCst);
                }
            },
        );
        //| }
    }
}
//|
//| void tr_torrentSetLocation(tr_torrent* tor, char const* location, bool move_from_old_path, int volatile* setme_state)
//| {
// [deviation: torrent.557] RW-19 S4 (item 22): the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`), so no `&mut tr_torrent` parameter is live across the inline move on the session thread. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text; the session and id are read, then `set_location_by_id`.
// SAFETY: the caller passes null or a live torrent (its session may be null); no reference to it is live across the call
pub unsafe fn tr_torrentSetLocation(
    tor: *mut tr_torrent,
    location: Option<&std::ffi::CStr>,
    move_from_old_path: bool,
    setme_state: tr_torrent__LocationState,
) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|     tr_return_if_fail(location != nullptr);
    tr_return_if_fail!(location.is_some());
    //|     tr_return_if_fail(*location != '\0');
    let location = location.map_or(&b""[..], |l| l.to_bytes());
    tr_return_if_fail!(!location.is_empty());
    //|
    //|     tor->set_location(location, move_from_old_path, setme_state);
    // SAFETY: tor is live (tr_isTorrent above); the reads end with the block
    let (session, id) = unsafe { ((*tor).session, (*tor).id()) };
    tr_torrent::set_location_by_id(session, id, location, move_from_old_path, setme_state);
    //| }
}
//|
//| std::optional<tr_torrent_files::FoundFile> tr_torrent::find_file(tr_file_index_t file_index) const
//| {
impl tr_torrent {
    pub fn find_file(&self, file_index: tr_file_index_t) -> Option<tr_torrent_files__FoundFile> {
        //|     using namespace location_helpers;
        // [no-equivalent: using-directive]
        //|
        //|     auto paths = std::array<std::string_view, 4>{};
        let mut paths: [&'static [u8]; 4] = [&[]; 4];
        //|     auto const n_paths = buildSearchPathArray(this, std::data(paths));
        let n_paths = location_helpers::buildSearchPathArray(self, &mut paths);
        //|     return files().find(file_index, std::data(paths), n_paths);
        return self.files().find(file_index, &paths[..n_paths]);
        //| }
    }
}
//|
//| bool tr_torrent::has_any_local_data() const
//| {
impl tr_torrent {
    pub fn has_any_local_data(&self) -> bool {
        //|     using namespace location_helpers;
        // [no-equivalent: using-directive]
        //|
        //|     auto paths = std::array<std::string_view, 4>{};
        let mut paths: [&'static [u8]; 4] = [&[]; 4];
        //|     auto const n_paths = buildSearchPathArray(this, std::data(paths));
        let n_paths = location_helpers::buildSearchPathArray(self, &mut paths);
        //|     return files().has_any_local_data(std::data(paths), n_paths);
        return self.files().has_any_local_data(&paths[..n_paths]);
        //| }
    }
}
//|
//| void tr_torrentSetDownloadDir(tr_torrent* tor, char const* path)
//| {
// [deviation: torrent.557] RW-19b S7b: the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`, the tr_torrentStop form): set_download_dir of a new torrent may remove (free) it through a completeness callback (BUG-86) and re-enters it through tr_torrentVerify, so no `&mut tr_torrent` parameter may be protected across it. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text.
/// # Safety
/// `tor` must be null or a live torrent with no reference to it live; the torrent may be freed before this returns.
// SAFETY: the caller upholds the `# Safety` contract above
pub unsafe fn tr_torrentSetDownloadDir(tor: *mut tr_torrent, path: Option<&std::ffi::CStr>) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     if (tor->download_dir_ != path)
    //|     {
    let path = path.map_or(&b""[..], |p| p.to_bytes());
    // SAFETY: tor is live (tr_isTorrent above) and unreferenced (contract); the comparison's reborrow ends with its
    // statement, so none is live at set_download_dir
    unsafe {
        if (*tor).download_dir_.operator_ne__2(path) {
            //|         tor->set_download_dir(path, true);
            tr_torrent::set_download_dir(tor, path, true);

            //|     }
        }
    }
    //| }
}
//|
//| char const* tr_torrentGetDownloadDir(tr_torrent const* tor)
//| {
pub fn tr_torrentGetDownloadDir(tor: &tr_torrent) -> *const c_char {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), "");
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), c"".as_ptr());
    //|
    //|     return tor->download_dir().c_str();
    return tor.download_dir().c_str();
    //| }
}
//|
//| char const* tr_torrentGetCurrentDir(tr_torrent const* tor)
//| {
pub fn tr_torrentGetCurrentDir(tor: &tr_torrent) -> *const c_char {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), "");
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), c"".as_ptr());
    //|
    //|     return tor->current_dir().c_str();
    return tor.current_dir().c_str();
    //| }
}
//|
//| void tr_torrentChangeMyPort(tr_torrent* tor)
//| {
pub fn tr_torrentChangeMyPort(tor: &mut tr_torrent) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     if (tor->is_running())
    //|     {
    if tor.is_running() {
        //|         tr_announcerChangeMyPort(tor);
        tr_announcerChangeMyPort(tor);
        //|     }
    }
    //| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace manual_update_helpers
//| {
mod manual_update_helpers {
    use super::*;
    //| void torrentManualUpdateImpl(tr_torrent* const tor)
    //| {
    pub fn torrentManualUpdateImpl(tor: &mut tr_torrent) {
        //|     TR_ASSERT(tr_isTorrent(tor));
        TR_ASSERT!(tr_isTorrent(tor));
        //|
        //|     if (tor->is_running())
        //|     {
        if tor.is_running() {
            //|         tr_announcerManualAnnounce(tor);
            tr_announcerManualAnnounce(tor);
            //|     }
        }
        //| }
    }
    //| } // namespace manual_update_helpers
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_torrentManualUpdate(tr_torrent* tor)
//| {
pub fn tr_torrentManualUpdate(tor: &mut tr_torrent) {
    //|     using namespace manual_update_helpers;
    use manual_update_helpers::torrentManualUpdateImpl;
    //|
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->session->run_in_session_thread(torrentManualUpdateImpl, tor);
    // SAFETY: tor is live (checked above); the session outlives its torrents.
    {
        let tor_p = crate::session::SessionPtr::new(tor);
        unsafe {
            tr_session::run_in_session_thread(
                (*tor).session,
                move || torrentManualUpdateImpl(unsafe { &mut *tor_p.get() }),
                (),
            )
        }
    };
    //| }
}
//|
//| bool tr_torrentCanManualUpdate(tr_torrent const* tor)
//| {
pub fn tr_torrentCanManualUpdate(tor: &tr_torrent) -> bool {
    //|     return tr_isTorrent(tor) && tor->is_running() && tr_announcerCanManualAnnounce(tor);
    return tr_isTorrent(tor) && tor.is_running() && tr_announcerCanManualAnnounce(tor);
    //| }
}
//|
//| // ---
//|
//| tr_stat tr_torrent::stats() const
//| {
impl tr_torrent {
    pub fn stats(&self) -> tr_stat {
        //|     static auto constexpr IsStalled = [](tr_torrent const* const tor, std::optional<size_t> idle_secs)
        //|     {
        // [deviation: torrent.351] the captureless `IsStalled` lambda becomes a nested fn with the same body (R4.16 form).
        fn IsStalled(tor: &tr_torrent, idle_secs: Option<usize>) -> bool {
            //|         return tor->session->queueStalledEnabled() && idle_secs > tor->session->queueStalledMinutes() * 60U;
            return tor.session_ref().queueStalledEnabled()
                && idle_secs > Some(tor.session_ref().queueStalledMinutes() as usize * 60);
            //|     };
        }
        //|
        //|     auto const lock = unique_lock();
        let lock = self.session_lock();
        //|
        //|     auto const now_msec = tr_time_msec();
        let now_msec = tr_time_msec();
        //|     auto const now_sec = tr_time();
        let now_sec = tr_time();
        //|
        //|     auto const swarm_stats = this->swarm != nullptr ? tr_swarmGetStats(this->swarm) : tr_swarm_stats{};
        // SAFETY: the swarm of a live torrent, checked non-null here (BUG-55b).
        let swarm_stats = if !self.swarm_ptr().is_null() {
            unsafe { tr_swarmGetStats(&*self.swarm_ptr()) }
        } else {
            tr_swarm_stats::default()
        };
        //|     auto const activity = this->activity();
        let activity = self.activity();
        //|     auto const idle_seconds = this->idle_seconds(now_sec);
        let idle_seconds = self.idle_seconds(now_sec);
        //|
        //|     auto stats = tr_stat{};
        let mut stats = tr_stat::default();
        //|
        //|     stats.id = this->id();
        stats.id = self.id();
        //|     stats.activity = activity;
        stats.activity = activity;
        //|     stats.error = this->error().error_type();
        stats.error = self.error__2().error_type();
        //|     stats.queuePosition = queue_position();
        stats.queuePosition = self.queue_position();
        //|     stats.idleSecs = idle_seconds ? static_cast<time_t>(*idle_seconds) : -1;
        stats.idleSecs = match idle_seconds {
            Some(secs) => secs as i64,
            None => -1,
        };
        //|     stats.isStalled = IsStalled(this, idle_seconds);
        stats.isStalled = IsStalled(self, idle_seconds);
        //|     stats.errorString = this->error().errmsg().c_str();
        // [deviation: torrent.352] NUL-terminated copy error_c_ (D-106(b)), refreshed on every stats call.
        {
            let mut error_c = self.error_c_.lock().unwrap_or_else(|e| e.into_inner());
            *error_c = c_str(self.error__2().errmsg());
            stats.errorString = error_c.as_ptr();
        }
        //|
        //|     stats.peersConnected = swarm_stats.peer_count;
        stats.peersConnected = swarm_stats.peer_count;
        //|     stats.peersSendingToUs = swarm_stats.active_peer_count[TR_DOWN];
        stats.peersSendingToUs = swarm_stats.active_peer_count[TR_DOWN as usize];
        //|     stats.peersGettingFromUs = swarm_stats.active_peer_count[TR_UP];
        stats.peersGettingFromUs = swarm_stats.active_peer_count[TR_UP as usize];
        //|     stats.webseedsSendingToUs = swarm_stats.active_webseed_count;
        stats.webseedsSendingToUs = swarm_stats.active_webseed_count;
        //|
        //|     for (int i = 0; i < TR_PEER_FROM_N_TYPES; i++)
        //|     {
        for i in 0..TR_PEER_FROM_N_TYPES.0 as usize {
            //|         stats.peersFrom[i] = swarm_stats.peer_from_count[i];
            stats.peersFrom[i] = swarm_stats.peer_from_count[i];
            //|         stats.knownPeersFrom[i] = swarm_stats.known_peer_from_count[i];
            stats.knownPeersFrom[i] = swarm_stats.known_peer_from_count[i];
            //|     }
        }
        //|
        //|     auto const piece_upload_speed = bandwidth().get_piece_speed(now_msec, TR_UP);
        let piece_upload_speed = self.bandwidth__2().get_piece_speed(now_msec, TR_UP);
        //|     stats.pieceUploadSpeed_KBps = piece_upload_speed.count(Speed::Units::KByps);
        stats.pieceUploadSpeed_KBps = piece_upload_speed.count(SpeedUnits::KByps) as f32;
        //|     auto const piece_download_speed = bandwidth().get_piece_speed(now_msec, TR_DOWN);
        let piece_download_speed = self.bandwidth__2().get_piece_speed(now_msec, TR_DOWN);
        //|     stats.pieceDownloadSpeed_KBps = piece_download_speed.count(Speed::Units::KByps);
        stats.pieceDownloadSpeed_KBps = piece_download_speed.count(SpeedUnits::KByps) as f32;
        //|
        //|     stats.percentComplete = this->completion_.percent_complete();
        stats.percentComplete = self.completion_.percent_complete() as f32;
        //|     stats.metadataPercentComplete = get_metadata_percent();
        stats.metadataPercentComplete = self.get_metadata_percent() as f32;
        //|
        //|     stats.percentDone = this->completion_.percent_done();
        stats.percentDone = self
            .completion_
            .percent_done(&|piece| self.piece_is_wanted(piece)) as f32;
        //|     stats.leftUntilDone = this->completion_.left_until_done();
        stats.leftUntilDone = self
            .completion_
            .left_until_done(&|piece| self.piece_is_wanted(piece));
        //|     stats.sizeWhenDone = this->completion_.size_when_done();
        stats.sizeWhenDone = self
            .completion_
            .size_when_done(&|piece| self.piece_is_wanted(piece));
        //|
        //|     auto const verify_progress = this->verify_progress();
        let verify_progress = self.verify_progress();
        //|     stats.recheckProgress = verify_progress.value_or(0.0);
        stats.recheckProgress = verify_progress.unwrap_or(0.0);
        //|     stats.activityDate = this->date_active_;
        stats.activityDate = self.date_active_;
        //|     stats.addedDate = this->date_added_;
        stats.addedDate = self.date_added_;
        //|     stats.doneDate = this->date_done_;
        stats.doneDate = self.date_done_;
        //|     stats.editDate = this->date_edited_;
        stats.editDate = self.date_edited_;
        //|     stats.startDate = this->date_started_;
        stats.startDate = self.date_started_;
        //|     stats.secondsSeeding = this->seconds_seeding(now_sec);
        stats.secondsSeeding = self.seconds_seeding(now_sec);
        //|     stats.secondsDownloading = this->seconds_downloading(now_sec);
        stats.secondsDownloading = self.seconds_downloading(now_sec);
        //|
        //|     stats.corruptEver = this->bytes_corrupt_.ever();
        stats.corruptEver = self.bytes_corrupt_.ever();
        //|     stats.downloadedEver = this->bytes_downloaded_.ever();
        stats.downloadedEver = self.bytes_downloaded_.ever();
        //|     stats.uploadedEver = this->bytes_uploaded_.ever();
        stats.uploadedEver = self.bytes_uploaded_.ever();
        //|     stats.haveValid = this->completion_.has_valid();
        stats.haveValid = self.completion_.has_valid();
        //|     stats.haveUnchecked = this->has_total() - stats.haveValid;
        stats.haveUnchecked = self.has_total() - stats.haveValid;
        //|     stats.desiredAvailable = tr_peerMgrGetDesiredAvailable(this);
        stats.desiredAvailable = tr_peerMgrGetDesiredAvailable(self);
        //|
        //|     stats.ratio = tr_getRatio(stats.uploadedEver, this->size_when_done());
        stats.ratio = tr_getRatio(stats.uploadedEver, self.size_when_done()) as f32;
        //|
        //|     auto seed_ratio_bytes_left = uint64_t{};
        let mut seed_ratio_bytes_left = 0_u64;
        //|     auto seed_ratio_bytes_goal = uint64_t{};
        let mut seed_ratio_bytes_goal = 0_u64;
        //|     bool const seed_ratio_applies = tr_torrentGetSeedRatioBytes(this, &seed_ratio_bytes_left, &seed_ratio_bytes_goal);
        let seed_ratio_applies = tr_torrentGetSeedRatioBytes(
            self,
            &mut seed_ratio_bytes_left as *mut u64,
            &mut seed_ratio_bytes_goal as *mut u64,
        );
        //|
        //|     // eta, etaIdle
        //|     stats.eta = TR_ETA_NOT_AVAIL;
        stats.eta = TR_ETA_NOT_AVAIL.0;
        //|     stats.etaIdle = TR_ETA_NOT_AVAIL;
        stats.etaIdle = TR_ETA_NOT_AVAIL.0;
        //|     if (activity == TR_STATUS_DOWNLOAD)
        //|     {
        if activity == TR_STATUS_DOWNLOAD {
            //|         if (auto const eta_speed_byps = eta_speed_.update(now_msec, piece_download_speed).base_quantity(); eta_speed_byps == 0U)
            // The `if (auto x = ...; cond)` initialiser is hoisted to a `let` before the chain (same scope for the `else if`).
            let eta_speed_byps = self
                .eta_speed_
                .borrow_mut()
                .update(now_msec, piece_download_speed)
                .base_quantity();
            if eta_speed_byps == 0 {
                //|         {
                //|             stats.eta = TR_ETA_UNKNOWN;
                stats.eta = TR_ETA_UNKNOWN.0;
            //|         }
            } else if stats.leftUntilDone <= stats.desiredAvailable || self.webseed_count() >= 1 {
                //|         else if (stats.leftUntilDone <= stats.desiredAvailable || webseed_count() >= 1U)
                //|         {
                //|             stats.eta = stats.leftUntilDone / eta_speed_byps;
                stats.eta = (stats.leftUntilDone / eta_speed_byps) as i64;
                //|         }
            }
        //|     }
        }
        //|     else if (activity == TR_STATUS_SEED)
        //|     {
        else if activity == TR_STATUS_SEED {
            //|         auto const eta_speed_byps = eta_speed_.update(now_msec, piece_upload_speed).base_quantity();
            let eta_speed_byps = self
                .eta_speed_
                .borrow_mut()
                .update(now_msec, piece_upload_speed)
                .base_quantity();
            //|
            //|         if (seed_ratio_applies)
            //|         {
            if seed_ratio_applies {
                //|             stats.eta = eta_speed_byps == 0U ? static_cast<time_t>(TR_ETA_UNKNOWN) : seed_ratio_bytes_left / eta_speed_byps;
                stats.eta = if eta_speed_byps == 0 {
                    TR_ETA_UNKNOWN.0
                } else {
                    (seed_ratio_bytes_left / eta_speed_byps) as i64
                };
                //|         }
            }
            //|
            //|         if (eta_speed_byps < 1U)
            //|         {
            if eta_speed_byps < 1 {
                //|             if (auto const secs_left = idle_seconds_left(now_sec); secs_left)
                //|             {
                if let Some(secs_left) = self.idle_seconds_left(now_sec) {
                    //|                 stats.etaIdle = *secs_left;
                    stats.etaIdle = secs_left as i64;
                    //|             }
                }
                //|         }
            }
            //|     }
        }
        //|
        //|     /* stats.haveValid is here to make sure a torrent isn't marked 'finished'
        //|      * when the user hits "uncheck all" prior to starting the torrent... */
        //|     stats.finished = this->finished_seeding_by_idle_ ||
        //|         (seed_ratio_applies && seed_ratio_bytes_left == 0 && stats.haveValid != 0);
        stats.finished = self.finished_seeding_by_idle_
            || (seed_ratio_applies && seed_ratio_bytes_left == 0 && stats.haveValid != 0);
        //|
        //|     if (!seed_ratio_applies || stats.finished)
        //|     {
        if !seed_ratio_applies || stats.finished {
            //|         stats.seedRatioPercentDone = 1.0F;
            stats.seedRatioPercentDone = 1.0_f32;
        //|     }
        }
        //|     else if (seed_ratio_bytes_goal == 0) /* impossible? safeguard for div by zero */
        //|     {
        else if seed_ratio_bytes_goal == 0 {
            //|         stats.seedRatioPercentDone = 0.0F;
            stats.seedRatioPercentDone = 0.0_f32;
        //|     }
        }
        //|     else
        //|     {
        else {
            //|         stats.seedRatioPercentDone = float(seed_ratio_bytes_goal - seed_ratio_bytes_left) / seed_ratio_bytes_goal;
            stats.seedRatioPercentDone = (seed_ratio_bytes_goal - seed_ratio_bytes_left) as f32
                / seed_ratio_bytes_goal as f32;
            //|     }
        }
        //|
        //|     /* test some of the constraints */
        //|     TR_ASSERT(stats.sizeWhenDone <= this->total_size());
        TR_ASSERT!(stats.sizeWhenDone <= self.total_size());
        //|     TR_ASSERT(stats.leftUntilDone <= stats.sizeWhenDone);
        TR_ASSERT!(stats.leftUntilDone <= stats.sizeWhenDone);
        //|     TR_ASSERT(stats.desiredAvailable <= stats.leftUntilDone);
        TR_ASSERT!(stats.desiredAvailable <= stats.leftUntilDone);
        //|     return stats;
        return stats;
        //| }
    }
}
//|
//| tr_stat const* tr_torrentStat(tr_torrent* const tor)
//| {
pub fn tr_torrentStat(tor: &mut tr_torrent) -> *const tr_stat {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of the null return becomes the explicit null pointer.
    tr_return_val_if_fail!(tr_isTorrent(tor), std::ptr::null());
    //|
    //|     tor->stats_ = tor->stats();
    tor.stats_ = tor.stats();
    //|     return &tor->stats_;
    // SAFETY: the pointer points into the live torrent and stays valid until the next stat call.
    return unsafe { std::ptr::addr_of!((*tor).stats_) };
    //| }
}
//|
//| // ---
//|
//| tr_file_view tr_torrentFile(tr_torrent const* tor, tr_file_index_t file)
//| {
pub fn tr_torrentFile(tor: &tr_torrent, file: tr_file_index_t) -> tr_file_view {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` becomes the all-zero `tr_file_view` (value-initialised, as upstream; tr_file_view has no Default impl).
    tr_return_val_if_fail!(
        tr_isTorrent(tor),
        tr_file_view {
            name: std::ptr::null(),
            have: 0,
            length: 0,
            progress: 0.0,
            beginPiece: 0,
            endPiece: 0,
            priority: tr_priority_t(0),
            wanted: false
        }
    );
    //|
    //|     auto const& subpath = tor->file_subpath(file);
    // the name is read from file_subpath_c_ (torrent.352)
    //|     auto const priority = tor->file_priorities_.file_priority(file);
    let priority = tor.file_priorities_.file_priority(file);
    //|     auto const wanted = tor->files_wanted_.file_wanted(file);
    let wanted = tor.files_wanted_.file_wanted(file);
    //|     auto const length = tor->file_size(file);
    let length = tor.file_size(file);
    //|     auto const [begin, end] = tor->piece_span_for_file(file);
    let piece_span = tor.piece_span_for_file(file);
    let (begin, end) = (piece_span.begin, piece_span.end);
    //|
    //|     if (tor->is_seed() || length == 0)
    //|     {
    if tor.is_seed() || length == 0 {
        //|         return { subpath.c_str(), length, length, 1.0, begin, end, priority, wanted };
        // [deviation: torrent.352] NUL-terminated copy file_subpath_c_ (D-106(b)).
        return tr_file_view {
            name: tor.file_subpath_c_[file as usize].as_ptr(),
            have: length,
            length,
            progress: 1.0,
            beginPiece: begin,
            endPiece: end,
            priority,
            wanted,
        };
        //|     }
    }
    //|
    //|     auto const have = tor->completion_.count_has_bytes_in_span(tor->byte_span_for_file(file));
    let have = tor
        .completion_
        .count_has_bytes_in_span(tor.byte_span_for_file(file));
    //|     return { subpath.c_str(), have, length, have >= length ? 1.0 : have / double(length), begin, end, priority, wanted };
    // [deviation: torrent.352] NUL-terminated copy file_subpath_c_ (D-106(b)).
    return tr_file_view {
        name: tor.file_subpath_c_[file as usize].as_ptr(),
        have,
        length,
        progress: if have >= length {
            1.0
        } else {
            have as f64 / length as f64
        },
        beginPiece: begin,
        endPiece: end,
        priority,
        wanted,
    };
    //| }
}
//|
//| size_t tr_torrentFileCount(tr_torrent const* tor)
//| {
pub fn tr_torrentFileCount(tor: &tr_torrent) -> usize {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tor->file_count();
    return tor.file_count();
    //| }
}
//|
//| tr_webseed_view tr_torrentWebseed(tr_torrent const* tor, size_t nth)
//| {
pub fn tr_torrentWebseed(tor: &tr_torrent, nth: usize) -> tr_webseed_view {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` becomes `tr_webseed_view::default()`.
    tr_return_val_if_fail!(tr_isTorrent(tor), tr_webseed_view::default());
    //|
    //|     return tr_peerMgrWebseed(tor, nth);
    return tr_peerMgrWebseed(tor, nth);
    //| }
}
//|
//| size_t tr_torrentWebseedCount(tr_torrent const* tor)
//| {
pub fn tr_torrentWebseedCount(tor: &tr_torrent) -> usize {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tor->webseed_count();
    return tor.webseed_count();
    //| }
}
//|
//| tr_tracker_view tr_torrentTracker(tr_torrent const* tor, size_t i)
//| {
pub fn tr_torrentTracker(tor: &tr_torrent, i: usize) -> tr_tracker_view {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` becomes `tr_tracker_view::new()`.
    tr_return_val_if_fail!(tr_isTorrent(tor), tr_tracker_view::new());
    //|
    //|     return tr_announcerTracker(tor, i);
    return tr_announcerTracker(tor, i);
    //| }
}
//|
//| size_t tr_torrentTrackerCount(tr_torrent const* tor)
//| {
pub fn tr_torrentTrackerCount(tor: &tr_torrent) -> usize {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tr_announcerTrackerCount(tor);
    return tr_announcerTrackerCount(tor);
    //| }
}
//|
//| tr_torrent_view tr_torrentView(tr_torrent const* tor)
//| {
pub fn tr_torrentView(tor: &tr_torrent) -> tr_torrent_view {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` becomes `tr_torrent_view::new()`.
    tr_return_val_if_fail!(tr_isTorrent(tor), tr_torrent_view::new());
    //|
    //|     auto ret = tr_torrent_view{};
    let mut ret = tr_torrent_view::new();
    //|     ret.name = tor->name().c_str();
    // [deviation: torrent.352] NUL-terminated copy name_c_ (D-106(b), torrent.550).
    ret.name = tor.name_c_.as_ptr() as *const c_char;
    //|     ret.hash_string = tor->info_hash_string().c_str();
    // tr_sha1_string is a tr_strbuf that keeps its NUL (tr_strbuf.rs:627): no copy is needed (torrent.352 CORRECTION).
    ret.hash_string = tor.info_hash_string().c_str().as_ptr();
    //|     ret.comment = tor->comment().c_str();
    // [deviation: torrent.352] NUL-terminated copy comment_c_ (D-106(b)).
    ret.comment = tor.comment_c_.as_ptr();
    //|     ret.creator = tor->creator().c_str();
    // [deviation: torrent.352] NUL-terminated copy creator_c_ (D-106(b)).
    ret.creator = tor.creator_c_.as_ptr();
    //|     ret.source = tor->source().c_str();
    // [deviation: torrent.352] NUL-terminated copy source_c_ (D-106(b)).
    ret.source = tor.source_c_.as_ptr();
    //|     ret.total_size = tor->total_size();
    ret.total_size = tor.total_size();
    //|     ret.date_created = tor->date_created();
    ret.date_created = tor.date_created();
    //|     ret.piece_size = tor->piece_size();
    ret.piece_size = tor.piece_size();
    //|     ret.n_pieces = tor->piece_count();
    ret.n_pieces = tor.piece_count();
    //|     ret.is_private = tor->is_private();
    ret.is_private = tor.is_private();
    //|     ret.is_folder = tor->file_count() > 1 || (tor->file_count() == 1 && tr_strv_contains(tor->file_subpath(0), '/'));
    ret.is_folder = tor.file_count() > 1
        || (tor.file_count() == 1 && tr_strv_contains(&tor.file_subpath(0)[..], b'/'));
    //|
    //|     return ret;
    return ret;
    //| }
}
//|
//| std::string tr_torrentFilename(tr_torrent const* tor)
//| {
pub fn tr_torrentFilename(tor: &tr_torrent) -> Vec<u8> {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), Vec::new());
    //|
    //|     return std::string{ tor->torrent_file() };
    return tor.torrent_file();
    //| }
}
//|
//| size_t tr_torrentFilenameToBuf(tr_torrent const* tor, char* buf, size_t buflen)
//| {
pub fn tr_torrentFilenameToBuf(tor: &tr_torrent, buf: &mut [u8]) -> usize {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tr_strv_to_buf(tr_torrentFilename(tor), buf, buflen);
    return tr_strv_to_buf_slice(&tr_torrentFilename(tor), buf);
    //| }
}
//|
//| // ---
//|
//| tr_peer_stat* tr_torrentPeers(tr_torrent const* tor, size_t* peer_count)
//| {
pub fn tr_torrentPeers(tor: &tr_torrent) -> Box<[tr_peer_stat]> {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), Box::default());
    //|
    //|     return tr_peerMgrPeerStats(tor, peer_count);
    // [deviation: torrent.593] BUG-13: the out-param `peer_count` is the length of the returned slice, which owns the stats (it replaces the leaked thin pointer and `tr_torrentPeersFree`).
    // BUG-55b: tr_peerMgrPeerStats returns the owned slice itself.
    return tr_peerMgrPeerStats(tor);
    //| }
}
//|
//| void tr_torrentPeersFree(tr_peer_stat* peer_stats, size_t /*peer_count*/)
//| {
pub fn tr_torrentPeersFree(peer_stats: Box<[tr_peer_stat]>) {
    //|     delete[] peer_stats;
    // [deviation: torrent.593] BUG-13: the slice owns its stats; dropping it is `delete[]` (a null `peer_stats` cannot exist).
    drop(peer_stats);
    //| }
}
//|
//| void tr_torrentAvailability(tr_torrent const* tor, int8_t* tab, int size)
//| {
pub fn tr_torrentAvailability(tor: &tr_torrent, tab: &mut [i8]) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     if (tab != nullptr && size > 0)
    //|     {
    if !tab.is_empty() {
        //|         tr_peerMgrTorrentAvailability(tor, tab, size);
        // [deviation: torrent.354] the bin count is `tab.len()` (BUG-13: a slice), passed as the `u32` count of the Rust peer_mgr signature.
        tr_peerMgrTorrentAvailability(tor, tab);
        //|     }
    }
    //| }
}
//|
//| void tr_torrentAmountFinished(tr_torrent const* tor, float* tabs, int n_tabs)
//| {
pub fn tr_torrentAmountFinished(tor: &tr_torrent, tabs: &mut [f32]) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->amount_done_bins(tabs, n_tabs);
    tor.amount_done_bins(tabs);

    //| }
}
//|
//| // --- Start/Stop Callback
//|
//| void tr_torrentStart(tr_torrent* tor)
//| {
// [deviation: torrent.557] RW-19b S7d: the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`, the tr_torrentStop form): on the session thread start_in_session_thread runs inline and its recheck may remove (free) the torrent through a completeness callback (BUG-86), and `start_by_id` writes the torrent through the session table, so no `&mut tr_torrent` parameter may be protected across it. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text.
/// # Safety
/// `tor` must be null or a live torrent with no reference to it live; the torrent may be freed before this returns.
// SAFETY: the caller upholds the `# Safety` contract above
pub unsafe fn tr_torrentStart(tor: *mut tr_torrent) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->start_when_stable_ = true;
    // SAFETY: tor is live (tr_isTorrent above) and unreferenced (contract); the reborrows end with the block, before
    // start_by_id writes the torrent through the session table (and may free it)
    let (session, id) = unsafe {
        (*tor).start_when_stable_ = true;
        ((*tor).session, (*tor).id())
    };
    //|     tor->start(false /*bypass_queue*/, {});
    // [deviation: torrent.557] RW-19b S7a: `start` by id
    tr_torrent::start_by_id(session, id, false, None);
    //| }
}
//|
//| void tr_torrentStartNow(tr_torrent* tor)
//| {
// [deviation: torrent.557] RW-19b S7d: the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`, the tr_torrentStop form): on the session thread start_in_session_thread runs inline and its recheck may remove (free) the torrent through a completeness callback (BUG-86), and `start_by_id` writes the torrent through the session table, so no `&mut tr_torrent` parameter may be protected across it. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text.
/// # Safety
/// `tor` must be null or a live torrent with no reference to it live; the torrent may be freed before this returns.
// SAFETY: the caller upholds the `# Safety` contract above
pub unsafe fn tr_torrentStartNow(tor: *mut tr_torrent) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->start_when_stable_ = true;
    // SAFETY: tor is live (tr_isTorrent above) and unreferenced (contract); the reborrows end with the block, before
    // start_by_id writes the torrent through the session table (and may free it)
    let (session, id) = unsafe {
        (*tor).start_when_stable_ = true;
        ((*tor).session, (*tor).id())
    };
    //|     tor->start(true /*bypass_queue*/, {});
    // [deviation: torrent.557] RW-19b S7a: `start` by id
    tr_torrent::start_by_id(session, id, true, None);
    //| }
}
//|
//| // ---
//|
//| void tr_torrentVerify(tr_torrent* tor)
//| {
// [deviation: torrent.557] RW-19 S6 (item 23): the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`), so no `&mut tr_torrent` parameter is live across the inline verify on the session thread. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text; the session and id are read, then `verify_by_id`.
// SAFETY: the caller passes null or a live torrent (its session may be null); no reference to it is live across the call
pub unsafe fn tr_torrentVerify(tor: *mut tr_torrent) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    // SAFETY: tor is live (tr_isTorrent above); the reads end with the block
    let (session, id) = unsafe { ((*tor).session, (*tor).id()) };
    tr_torrent::verify_by_id(session, id);
}
impl tr_torrent {
    // RW-19b S7b: RW-19 S6's `verify_mut(&mut self)` is gone: its last callers (on_metainfo_completed, set_download_dir) take
    // the raw pointer and call tr_torrentVerify, as upstream.
    // [deviation: torrent.557] RW-19 S6: tr_torrentVerify's session-thread step by torrent id: the torrent is looked up under the
    // session lock (gone or deleting -> return, as upstream's `tor != torrents().get(tor_id)` test), so no pointer is taken from a `&mut`.
    pub(crate) fn verify_by_id(session: *mut tr_session, tor_id: tr_torrent_id_t) {
        //|
        //|     tor->session->run_in_session_thread(
        //|         [tor, session = tor->session, tor_id = tor->id()]()
        //|         {
        // The lambda's by-value captures are `move` captures of the same raw pointer and the id; the body runs under `unsafe` on the session thread.
        let session_p = crate::session::SessionPtr::new(session);
        // SAFETY: session is live; the closure runs on the session thread, as upstream
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || unsafe {
                    let session = session_p.get();
                    //|             TR_ASSERT(session->am_in_session_thread());
                    TR_ASSERT!((*session).am_in_session_thread());
                    //|             auto const lock = session->unique_lock();
                    let lock = tr_session::unique_lock(session as *const tr_session);
                    //|
                    //|             if (tor != session->torrents().get(tor_id) || tor->is_deleting_)
                    //|             {
                    let tor = (*session).torrents_.get(tor_id);
                    if tor.is_null() || (*tor).is_deleting_ {
                        //|                 return;
                        return;
                        //|             }
                    }
                    //|
                    //|             session->verify_remove(tor);
                    (*session).verify_remove(tor);
                    //|
                    //|             if (!tor->has_metainfo())
                    //|             {
                    if !(*tor).has_metainfo() {
                        //|                 return;
                        return;
                        //|             }
                    }
                    //|
                    //|             if (tor->is_running())
                    //|             {
                    if (*tor).is_running() {
                        //|                 tor->stop_now();
                        tr_torrent::stop_now(tor);
                        //|             }
                    }
                    //|
                    //|             if (did_files_disappear(tor))
                    //|             {
                    if did_files_disappear(&mut *tor, None) {
                        //|                 tor->error().set_local_error(
                        //|                     _("Paused torrent as no data was found! Ensure your drives are connected or use \"Set Location\", "
                        //|                       "then use \"Verify Local Data\" again. To re-download, start the torrent."));
                        (*tor).error().set_local_error(__!(b"Paused torrent as no data was found! Ensure your drives are connected or use \"Set Location\", then use \"Verify Local Data\" again. To re-download, start the torrent."));
                        //|                 tor->start_when_stable_ = false;
                        (*tor).start_when_stable_ = false;
                        //|             }
                    }
                    //|
                    //|             session->verify_add(tor);
                    (*session).verify_add(tor);
                    //|         });
                },
                (),
            )
        };
        //| }
    }
}
//|
//| void tr_torrent::set_verify_state(VerifyState const state)
//| {
impl tr_torrent {
    pub fn set_verify_state(&mut self, state: tr_torrent__VerifyState) {
        //|     TR_ASSERT(state == VerifyState::None || state == VerifyState::Queued || state == VerifyState::Active);
        TR_ASSERT!(matches!(
            state,
            tr_torrent__VerifyState::None
                | tr_torrent__VerifyState::Queued
                | tr_torrent__VerifyState::Active
        ));
        //|
        //|     verify_state_ = state;
        self.verify_state_ = state;
        //|     verify_progress_ = {};
        self.verify_progress_ = 0.0;
        //|     mark_changed();
        self.mark_changed();
        //| }
    }
}
//|
//| tr_torrent_metainfo const& tr_torrent::VerifyMediator::metainfo() const
//| {
impl tr_torrent__VerifyMediator {
    pub fn metainfo(&self) -> &tr_torrent_metainfo {
        //|     return tor_->metainfo_;
        return &self.tor().metainfo_;
        //| }
    }
}
//|
//| std::optional<std::string> tr_torrent::VerifyMediator::find_file(tr_file_index_t const file_index) const
//| {
impl tr_torrent__VerifyMediator {
    pub fn find_file(&self, file_index: tr_file_index_t) -> Option<Vec<u8>> {
        //|     if (auto const found = tor_->find_file(file_index); found)
        //|     {
        if let Some(found) = self.tor().find_file(file_index) {
            //|         return std::string{ found->filename().sv() };
            return Some(found.filename().sv().to_vec());
            //|     }
        }
        //|
        //|     return {};
        return None;
        //| }
    }
}
//|
//| void tr_torrent::update_file_path(tr_file_index_t file, std::optional<bool> has_file) const
//| {
impl tr_torrent {
    pub fn update_file_path(&self, file: tr_file_index_t, has_file: Option<bool>) {
        //|     auto const found = find_file(file);
        let found = self.find_file(file);
        //|     if (!found)
        //|     {
        let Some(found) = found else {
            //|         return;
            return;
            //|     }
        };
        //|
        //|     auto const has = has_file ? *has_file : this->has_file(file);
        let has = has_file.unwrap_or_else(|| self.has_file(file));
        //|     auto const needs_suffix = session->isIncompleteFileNamingEnabled() && !has;
        let needs_suffix = self.session_ref().isIncompleteFileNamingEnabled() && !has;
        //|     auto const oldpath = found->filename();
        let oldpath = found.filename();
        //|     auto const newpath = needs_suffix ?
        //|         tr_pathbuf{ found->base(), '/', file_subpath(file), tr_torrent_files::PartialFileSuffix } :
        //|         tr_pathbuf{ found->base(), '/', file_subpath(file) };
        let mut newpath = tr_pathbuf::from_parts(&[found.base(), b"/", self.file_subpath(file)]);
        if needs_suffix {
            newpath.append(tr_torrent_files::PartialFileSuffix);
        }
        //|
        //|     if (tr_sys_path_is_same(oldpath, newpath))
        //|     {
        if tr_sys_path_is_same__2(oldpath, &newpath, None) {
            //|         return;
            return;
            //|     }
        }
        //|
        //|     if (auto error = tr_error{}; !tr_sys_path_rename(oldpath, newpath, &error))
        //|     {
        let mut error = tr_error::new();
        if !tr_sys_path_rename__2(oldpath, &newpath, Some(&mut error)) {
            //|         tr_logAddErrorTor(
            //|             this,
            //|             fmt::format(
            //|                 fmt::runtime(_("Couldn't move '{old_path}' to '{path}': {error} ({error_code})")),
            //|                 fmt::arg("old_path", oldpath),
            //|                 fmt::arg("path", newpath),
            //|                 fmt::arg("error", error.message()),
            //|                 fmt::arg("error_code", error.code())));
            // [deviation: torrent.355] fmt::format(fmt::runtime(...)) becomes `shim::fmt_runtime` with the same named fields in the same order (fmt table, R5.1).
            tr_logAddErrorTor!(
                self,
                shim::fmt_runtime(
                    __!(b"Couldn't move '{old_path}' to '{path}': {error} ({error_code})"),
                    &[
                        ("old_path", &shim::B(oldpath.sv())),
                        ("path", &shim::B(newpath.sv())),
                        ("error", &shim::B(error.message())),
                        ("error_code", &error.code())
                    ]
                )
            );
            //|     }
        }
        //| }
    }
}
//|
//| void tr_torrent::VerifyMediator::on_verify_queued()
//| {
impl tr_torrent__VerifyMediator {
    pub fn on_verify_queued(&mut self) {
        //|     tr_logAddTraceTor(tor_, "Queued for verification");
        let tor_ref = self.tor();
        tr_logAddTraceTor!(tor_ref, b"Queued for verification".to_vec());
        //|     tor_->set_verify_state(VerifyState::Queued);
        self.tor_mut()
            .set_verify_state(tr_torrent__VerifyState::Queued);
        //| }
    }
}
//|
//| void tr_torrent::VerifyMediator::on_verify_started()
//| {
impl tr_torrent__VerifyMediator {
    // [deviation: torrent.589] BUG-10 (TORRENT-XTHREAD): on_verify_started and on_verify_done run on the verify worker thread; upstream calls set_verify_state there, which writes verify_state_, verify_progress_ and the changed date racing the session thread (tr_torrentStat, save_resume_file). Here the worker posts the write to the session thread, keyed by torrent id like on_piece_checked (torrent.580); the queue is FIFO, so started, every piece and done apply in the worker's order. The write is skipped when the torrent is gone or deleting. Called on the session thread (abort of a queued verify) the closure runs inline, as before.
    fn post_verify_state(&self, state: tr_torrent__VerifyState) {
        let (tor_id, session) = {
            let t = self.tor();
            (t.id(), t.session)
        };
        // SAFETY: run_for_torrent passes the live torrent found by id, on the session thread.
        run_for_torrent(session, tor_id, move |tor| unsafe {
            (*tor).set_verify_state(state)
        });
    }
    pub fn on_verify_started(&mut self) {
        //|     tr_logAddDebugTor(tor_, "Verifying torrent");
        let tor_ref = self.tor();
        tr_logAddDebugTor!(tor_ref, b"Verifying torrent".to_vec());
        //|     time_started_ = tr_time();
        self.time_started_ = Some(tr_time());
        //|     tor_->set_verify_state(VerifyState::Active);
        self.post_verify_state(tr_torrent__VerifyState::Active);
        //| }
    }
}
//|
//| void tr_torrent::VerifyMediator::on_piece_checked(tr_piece_index_t const piece, bool const has_piece)
//| {
impl tr_torrent__VerifyMediator {
    pub fn on_piece_checked(&mut self, piece: tr_piece_index_t, has_piece: bool) {
        // [deviation: torrent.580] BUG-10: this runs on the verify worker thread; upstream mutates the torrent right here, which races the session thread (tr_torrentStat, completion, save_resume_file). The bookkeeping is posted to the session thread instead, keyed by torrent id like on_verify_done's closure; the session queue is FIFO and on_verify_done posts after the last piece, so every piece is applied before the verify-done step.
        let (tor_id, session) = {
            let t = self.tor();
            (t.id(), t.session)
        };
        let captured = (tor_id, SessionPtr::new(session));
        // SAFETY: session is live; the session thread outlives the torrents it runs (upstream contract).
        unsafe {
            tr_session::run_in_session_thread(
                session,
                move || {
                    let (tor_id, session) = captured;
                    let session = session.get();
                    // SAFETY: session is live on the session thread (upstream contract); tor is the live torrent found by id on that thread and is checked non-null before any dereference; the accesses are raw place expressions and no `&mut tr_torrent` is held (D-111(a)).
                    unsafe {
                        let tor: *mut tr_torrent = (*session).torrents_.get(tor_id);
                        if tor.is_null() || (*tor).is_deleting_ {
                            return;
                        }
                        //|     if (auto const had_piece = tor_->has_piece(piece); !has_piece || !had_piece)
                        //|     {
                        let had_piece = (*tor).has_piece(piece);
                        if !has_piece || !had_piece {
                            //|         tor_->set_has_piece(piece, has_piece);
                            (*tor).set_has_piece(piece, has_piece);
                            //|         tor_->set_dirty();
                            (*tor).set_dirty(true);
                            //|     }
                        }
                        //|
                        //|     tor_->checked_pieces_.set(piece, true);
                        (*tor).checked_pieces_.set(piece as usize, true);
                        //|     tor_->mark_changed();
                        (*tor).mark_changed();
                        //|     tor_->verify_progress_ = std::clamp(static_cast<float>(piece + 1U) / tor_->metainfo_.piece_count(), 0.0F, 1.0F);
                        (*tor).verify_progress_ = (((piece + 1) as f32)
                            / ((*tor).metainfo_.piece_count() as f32))
                            .clamp(0.0_f32, 1.0_f32);
                    }
                },
                (),
            )
        };
        //| }
    }
}
//|
//| // (usually called from tr_verify_worker's thread)
//| void tr_torrent::VerifyMediator::on_verify_done(bool const aborted)
//| {
pub(crate) fn verify_bytes_per_second(total_size: u64, duration_secs: i64) -> u64 {
    // [deviation: torrent.583] BUG-12 (A03-B6): the wall clock can step back; a negative duration counts as 0 s (upstream divides by zero, or wraps to a huge divisor, when it steps back by 1 s or more)
    total_size / (1 + duration_secs.max(0) as u64)
}
impl tr_torrent__VerifyMediator {
    pub fn on_verify_done(&mut self, aborted: bool) {
        //|     if (time_started_.has_value())
        //|     {
        if let Some(time_started) = self.time_started_ {
            //|         auto const total_size = tor_->total_size();
            let total_size = self.tor().total_size();
            //|         auto const duration_secs = tr_time() - *time_started_;
            let duration_secs = tr_time() - time_started;
            //|         tr_logAddDebugTor(
            //|             tor_,
            //|             fmt::format(
            //|                 "Verification is done. It took {} seconds to verify {} bytes ({} bytes per second)",
            //|                 duration_secs,
            //|                 total_size,
            //|                 total_size / (1 + duration_secs)));
            // [deviation: torrent.400] `fmt::format` becomes `bformat!` (byte-exact `Vec<u8>` for the log call).
            tr_logAddDebugTor!(
                self.tor(),
                bformat!(
                    "Verification is done. It took {} seconds to verify {} bytes ({} bytes per second)",
                    duration_secs,
                    total_size,
                    verify_bytes_per_second(total_size, duration_secs)
                )
            );
            //|     }
        }
        //|
        //|     tor_->set_verify_state(VerifyState::None);
        self.post_verify_state(tr_torrent__VerifyState::None);
        //|
        //|     if (!aborted && !tor_->is_deleting_)
        //|     {
        if !aborted && !self.tor().is_deleting_ {
            let tor_id = self.tor().id();
            let session = self.tor().session;
            // [deviation: torrent.404] the session-thread closure captures `(tor_id, session)` through `SessionPtr`, as webseed.rs does; the torrent pointer itself is not captured.
            let captured = (tor_id, SessionPtr::new(session));
            //|         tor_->session->run_in_session_thread(
            //|             // Do not capture the torrent pointer directly, or else we will crash if program
            //|             // execution reaches this point while the session thread is about to free this torrent.
            //|             [tor_id = tor_->id(), session = tor_->session]()
            //|             {
            // SAFETY: session is live; the session thread outlives the torrents it runs (upstream contract).
            unsafe {
                tr_session::run_in_session_thread(
                    session,
                    move || {
                        let (tor_id, session) = captured;
                        let session = session.get();
                        //|                 auto* const tor = session->torrents().get(tor_id);
                        // SAFETY: session is live on the session thread (upstream contract).
                        let tor = unsafe { (*session).torrents_.get(tor_id) };
                        //|                 if (tor == nullptr || tor->is_deleting_)
                        //|                 {
                        // SAFETY: tor is checked non-null before the dereference (short-circuit).
                        if tor.is_null() || unsafe { (*tor).is_deleting_ } {
                            //|                     return;
                            return;
                            //|                 }
                        }
                        //|
                        //|                 for (tr_file_index_t file = 0, n_files = tor->file_count(); file < n_files; ++file)
                        //|                 {
                        // SAFETY: tor is live on the session thread (checked above).
                        let n_files = unsafe { (*tor).file_count() };
                        for file in 0..n_files {
                            //|                     tor->update_file_path(file, {});
                            // SAFETY: tor is live on the session thread (checked above).
                            unsafe { (*tor).update_file_path(file, None) };
                            //|                 }
                        }
                        //|
                        //|                 tor->recheck_completeness();
                        // [deviation: torrent.590] BUG-86: the completeness callback may remove the torrent; see `registration`
                        // SAFETY: tor is live on the session thread (checked above).
                        let reg = unsafe { (*tor).registration() };
                        // SAFETY: tor is live on the session thread (checked above).
                        unsafe { tr_torrent::recheck_completeness_queued(tor) };
                        if tr_torrent::registered_torrent_gone(reg) {
                            return;
                        }
                        // [deviation: torrent.590] BUG-11c: the `&mut` of the call is gone; drain the done_ signal
                        tr_torrent::emit_pending_signals(tor);
                        //|
                        //|                 if (tor->verify_done_callback_)
                        //|                 {
                        //|                     tor->verify_done_callback_(tor);
                        //|                 }
                        // [deviation: torrent.558] D-111(a): the callback is taken out of the field before the call (upstream invokes the `std::function` in place) so that no `&mut` to `verify_done_callback_` is live while the callback holds `tor`; it is put back afterwards unless the callback installed a new one.
                        // SAFETY: tor is live on the session thread (checked above); if the callback frees the torrent, the is_none() check below touches freed memory (residual, Phase 4 Miri list, torrent.558).
                        // RW-27: the field is touched only through the two call-scoped helpers of `tr_torrent`; the call itself is a plain call of the owned callback.
                        unsafe {
                            let mut cb = (*tor).take_verify_done_callback_();
                            if let Some(f) = cb.as_mut() {
                                f(tor);
                            }
                            (*tor).restore_verify_done_callback_(cb);
                        }
                        //|
                        //|                 if (tor->start_when_stable_)
                        //|                 {
                        //|                     tor->start(false, !tor->checked_pieces_.has_none());
                        //|                 }
                        // SAFETY: tor is live on the session thread (checked above).
                        unsafe {
                            if (*tor).start_when_stable_ {
                                let has_none = (*tor).checked_pieces_.has_none();
                                // [deviation: torrent.557] RW-19b S7a: `start` by id
                                tr_torrent::start_by_id(
                                    (*tor).session,
                                    (*tor).id(),
                                    false,
                                    Some(!has_none),
                                );
                            }
                        }
                        //|             });
                    },
                    (),
                );
            }
            //|     }
        }
        //| }
    }
}
//|
//| // ---
//|
//| void tr_torrent::save_resume_file()
//| {
impl tr_torrent {
    pub fn save_resume_file(&mut self) {
        //|     // Resume files belong to the session that holds the config dir.
        //|     if (!is_dirty() || !session->mayWriteConfigDir())
        //|     {
        if !self.is_dirty() || !self.session_ref().mayWriteConfigDir() {
            //|         return;
            return;
            //|     }
        }
        //|
        //|     set_dirty(false);
        self.set_dirty(false);
        //|     auto helper = ResumeHelper{ *this };
        let mut helper = tr_torrent__ResumeHelper::new(self);
        //|     tr_resume::save(this, helper);
        crate::resume::save(&mut helper);
        //| }
    }
}
//|
//| // --- Completeness
//|
//| namespace
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| namespace completeness_helpers
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//| [[nodiscard]] constexpr char const* get_completion_string(int type)
//| {
// [deviation: torrent.407] `int type` becomes `tr_completeness`; both callers pass a `tr_completeness`.
fn get_completion_string(r#type: tr_completeness) -> &'static [u8] {
    //|     switch (type)
    //|     {
    match r#type {
        //|     case TR_PARTIAL_SEED:
        //|         /* Translators: this is a minor point that's safe to skip over, but FYI:
        //|            "Complete" and "Done" are specific, different terms in Transmission:
        //|            "Complete" means we've downloaded every file in the torrent.
        //|            "Done" means we're done downloading the files we wanted, but NOT all
        //|            that exist */
        //|         return "Done";
        t if t == TR_PARTIAL_SEED => b"Done",
        //|
        //|     case TR_SEED:
        //|         return "Complete";
        t if t == TR_SEED => b"Complete",
        //|
        //|     default:
        //|         return "Incomplete";
        _ => b"Incomplete",
        //|     }
    }
    //| }
}
//| } // namespace completeness_helpers
// [no-equivalent: namespace flattened]
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| void tr_torrent::create_empty_files() const
//| {
impl tr_torrent {
    pub fn create_empty_files(&self) {
        //|     auto const base = current_dir();
        let base = self.current_dir();
        //|     TR_ASSERT(!std::empty(base));
        TR_ASSERT!(!base.empty());
        //|     if (!has_metainfo() || std::empty(base))
        //|     {
        if !self.has_metainfo() || base.empty() {
            //|         return;
            return;
            //|     }
        }
        //|
        //|     auto const file_count = this->file_count();
        let file_count = self.file_count();
        //|     for (tr_file_index_t file_index = 0U; file_index < file_count; ++file_index)
        //|     {
        for file_index in 0..file_count {
            //|         if (file_size(file_index) != 0U || !file_is_wanted(file_index) || find_file(file_index))
            //|         {
            if self.file_size(file_index) != 0
                || !self.file_is_wanted(file_index)
                || self.find_file(file_index).is_some()
            {
                //|             continue;
                continue;
                //|         }
            }
            //|
            //|         // torrent contains a wanted zero-bytes file and that file isn't on disk yet.
            //|         // We attempt to create that file.
            //|         auto filename = tr_pathbuf{};
            let mut filename = tr_pathbuf::new();
            //|         auto const& subpath = file_subpath(file_index);
            let subpath = self.file_subpath(file_index);
            //|         filename.assign(base, '/', subpath);
            filename.assign(&[&base.sv().to_vec(), b"/", subpath]);
            //|
            //|         // create subfolders, if any
            //|         auto dir = tr_pathbuf{ filename.sv() };
            let mut dir = tr_pathbuf::from_parts(&[&filename.sv().to_vec()]);
            //|         dir.popdir();
            dir.popdir();
            //|         tr_sys_dir_create(dir, TR_SYS_DIR_CREATE_PARENTS, 0777);
            // [deviation: torrent.405] `tr_sys_dir_create` / `tr_sys_file_open` / `tr_sys_file_close` are called through `file_posix` with the `tr_pathbuf` C string, flags as `i32` (`.0` of the flag wrapper); return values are discarded as upstream.
            // [deviation: torrent.587] BUG-12 (A03-B12): failures are kept and logged (upstream discards them, so a missing zero-byte file went unreported)
            let mut error = tr_error::new();
            let dir_ok = tr_sys_dir_create__2(
                &dir,
                TR_SYS_DIR_CREATE_PARENTS.0 as i32,
                0o777,
                Some(&mut error),
            );
            //|
            //|         // create the file
            //|         if (auto const fd = tr_sys_file_open(filename, TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE | TR_SYS_FILE_SEQUENTIAL, 0666);
            //|             fd != TR_BAD_SYS_FILE)
            //|         {
            // create the file
            // [deviation: torrent.405]
            let fd = crate::file_posix::tr_sys_file_open(
                filename.c_str().as_ptr(),
                (TR_SYS_FILE_WRITE.0 as i32)
                    | (TR_SYS_FILE_CREATE.0 as i32)
                    | (TR_SYS_FILE_SEQUENTIAL.0 as i32),
                0o666,
                if dir_ok { Some(&mut error) } else { None },
            );
            if fd == TR_BAD_SYS_FILE {
                tr_logAddWarnTor!(
                    self,
                    shim::fmt_runtime(
                        b"Couldn't create empty file '{path}': {error} ({error_code})",
                        &[
                            ("path", &shim::B(filename.sv())),
                            ("error", &shim::B(error.message())),
                            ("error_code", &error.code())
                        ]
                    )
                );
            }
            if fd != TR_BAD_SYS_FILE {
                //|             tr_sys_file_close(fd);
                // [deviation: torrent.405]
                let mut close_error = tr_error::new();
                if !crate::file_posix::tr_sys_file_close(fd, Some(&mut close_error)) {
                    tr_logAddWarnTor!(
                        self,
                        shim::fmt_runtime(
                            b"Couldn't close empty file '{path}': {error} ({error_code})",
                            &[
                                ("path", &shim::B(filename.sv())),
                                ("error", &shim::B(close_error.message())),
                                ("error_code", &close_error.code())
                            ]
                        )
                    );
                }
                //|         }
            }
            //|     }
        }
        //| }
    }
}
//|
//| void tr_torrent::recheck_completeness()
//| {
impl tr_torrent {
    // [deviation: torrent.557] RW-27: the receiver is the raw `this: *mut tr_torrent`: `onTorrentCompletenessChanged` takes `this` and the client may re-enter the torrent or remove it. The torrent's own state is touched through call-scoped reborrows that end before the callback.
    // RW-19b S7a: the head (up to the session callback; RW-27's `recheck_completeness_head_(&mut self)`) is inlined here as the labelled block `'head` on the raw pointer, so no `&mut tr_torrent` is live while tr_torrentVerify and set_location_by_id re-enter the torrent through the table; `None` when nothing changed or the verify took over, else `was_running` and the lock the whole function holds.
    // SAFETY: the caller passes a live torrent; no reference to it is live across the call
    pub unsafe fn recheck_completeness_queued(this: *mut tr_torrent) {
        // SAFETY: this is the live torrent the caller passed; every `(*this)` / `&*this` reborrow ends with its statement
        // (the status closure's shared reads end with the `status` call), none is live at tr_torrentVerify or set_location_by_id
        let Some((was_running, _lock)) = (unsafe {
            'head: {
                //|     using namespace completeness_helpers;
                // [no-equivalent: using-directive]
                //|
                //|     auto const lock = unique_lock();
                let lock = tr_torrent::unique_lock(this);
                //|
                //|     needs_completeness_check_ = false;
                (*this).needs_completeness_check_ = false;
                //|
                //|     if (auto const new_completeness = completion_.status(); completeness_ != new_completeness)
                //|     {
                let new_completeness = {
                    let tor = &*this;
                    tor.completion_.status(&|piece| tor.piece_is_wanted(piece))
                };
                if (*this).completeness_ != new_completeness {
                    //|         bool const recent_change = bytes_downloaded_.during_this_session() != 0U;
                    let recent_change = (*this).bytes_downloaded_.during_this_session() != 0;
                    //|         bool const was_running = is_running();
                    let was_running = (*this).is_running();
                    //|
                    //|         if (new_completeness != TR_LEECH && was_running && session->shouldFullyVerifyCompleteTorrents())
                    //|         {
                    if new_completeness != TR_LEECH
                        && was_running
                        && (*(*this).session).shouldFullyVerifyCompleteTorrents()
                    {
                        //|             tr_torrentVerify(this);
                        tr_torrentVerify(this);
                        //|             return;
                        break 'head None;
                        //|         }
                    }
                    //|
                    //|         tr_logAddTraceTor(
                    //|             this,
                    //|             fmt::format(
                    //|                 "State changed from {} to {}",
                    //|                 get_completion_string(completeness_),
                    //|                 get_completion_string(new_completeness)));
                    // [deviation: torrent.401] `fmt::format` becomes `bformat!`; the `char const*` results are wrapped in `B` for `Display`.
                    tr_logAddTraceTor!(
                        (*this),
                        bformat!(
                            "State changed from {} to {}",
                            B(get_completion_string((*this).completeness_)),
                            B(get_completion_string(new_completeness))
                        )
                    );
                    //|
                    //|         completeness_ = new_completeness;
                    (*this).completeness_ = new_completeness;
                    //|
                    //|         if (is_done())
                    //|         {
                    if (*this).is_done() {
                        //|             session->close_torrent_files(id());
                        tr_session::close_torrent_files((*this).session, (*this).id());
                        //|
                        //|             if (recent_change)
                        //|             {
                        if recent_change {
                            //|                 // https://www.bittorrent.org/beps/bep_0003.html
                            //|                 // ...and one using completed is sent when the download is complete.
                            //|                 // No completed is sent if the file was complete when started.
                            //|                 tr_announcerTorrentCompleted(this);
                            tr_announcerTorrentCompleted(&*this);
                            //|             }
                        }
                        //|             date_done_ = tr_time();
                        (*this).date_done_ = tr_time();
                        //|
                        //|             if (current_dir() == incomplete_dir())
                        //|             {
                        if (*this).current_dir() == (*this).incomplete_dir() {
                            //|                 set_location(download_dir(), true, nullptr);
                            tr_torrent::set_location_by_id(
                                (*this).session,
                                (*this).id(),
                                (*this).download_dir().sv(),
                                true,
                                None,
                            );
                            //|             }
                        }
                        //|
                        //|             done_.emit(this, recent_change);
                        // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
                        (*this)
                            .pending_signals_
                            .push_back(tr_torrent__PendingSignal::Done(recent_change));
                        //|         }
                    }
                    //|
                    // [deviation: torrent.557] RW-27: the head ends here; the callback below runs with no `&mut tr_torrent` live
                    break 'head Some((was_running, lock));
                }
                None
            }
        }) else {
            return;
        };
        //|         session->onTorrentCompletenessChanged(this, completeness_, was_running);
        // [deviation: torrent.590] BUG-86: the callback may remove the torrent (tr_torrentRemove frees it at once); see `registration`
        // SAFETY: this is live; the field reads end here.
        let (session, completeness, reg) = unsafe {
            (
                (*this).session,
                (*this).completeness_,
                (*this).registration(),
            )
        };
        // SAFETY: session is live for the torrent's lifetime (upstream contract).
        unsafe {
            tr_session::onTorrentCompletenessChanged(session, this, completeness, was_running)
        };
        // [deviation: torrent.590] BUG-86: the torrent is gone: nothing of it may be read any more
        // [deviation: torrent.594] BUG-86: upstream goes on reading the freed torrent here (torrent.cc:1857)
        if tr_torrent::registered_torrent_gone(reg) {
            return;
        }
        // SAFETY: this is live (the session table still holds it); the callback has returned and no reference to it is live.
        let tor = unsafe { &mut *this };
        //|
        //|         set_dirty();
        tor.set_dirty(true);
        //|         mark_changed();
        tor.mark_changed();
        //|
        //|         if (is_done())
        //|         {
        if tor.is_done() {
            //|             save_resume_file();
            tor.save_resume_file();
            //|             callScriptIfEnabled(this, TR_SCRIPT_ON_TORRENT_DONE);
            callScriptIfEnabled(tor, TR_SCRIPT_ON_TORRENT_DONE);
            //|         }
        }
        //|     }
        //| }
    }
}
//|
//| // --- File DND
//|
//| void tr_torrentSetFileDLs(tr_torrent* tor, tr_file_index_t const* files, tr_file_index_t n_files, bool wanted)
//| {
// [deviation: torrent.557] RW-19b S7e (form E1, D-19050): the public C-API takes the raw `tor: *mut tr_torrent` (`pub unsafe fn`, the tr_torrentStart form): its recheck may remove (free) the torrent through a completeness callback (BUG-86), so no `&mut tr_torrent` parameter may be protected across it. A block-local `tr_isTorrent` over `tr_isTorrent_ptr` keeps the logged `tr_isTorrent(tor)` text.
/// # Safety
/// `tor` must be null or a live torrent with no reference to it live; the torrent may be freed before this returns.
// SAFETY: the caller upholds the `# Safety` contract above
pub unsafe fn tr_torrentSetFileDLs(tor: *mut tr_torrent, files: &[tr_file_index_t], wanted: bool) {
    fn tr_isTorrent(tor: *const tr_torrent) -> bool {
        tr_isTorrent_ptr(tor)
    }
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_files_wanted(files, n_files, wanted);
    // BUG-13: the signals are only queued here (BUG-11c order); the caller drains them with `tr_torrent::emit_pending_signals` when the torrent is still live.
    // SAFETY: tor is live (tr_isTorrent above) and unreferenced (contract); the queued call may free it, nothing reads it after
    unsafe {
        tr_torrent::set_files_wanted__2_queued(tor, files.as_ptr(), files.len(), wanted, false)
    };

    //| }
}
//|
//| // ---
//|
//| void tr_torrent::set_labels(labels_t const& new_labels)
//| {
impl tr_torrent {
    pub fn set_labels(&mut self, new_labels: &tr_torrent__labels_t) {
        //|     auto const lock = unique_lock();
        let lock = self.session_lock();
        //|     labels_.clear();
        self.labels_.clear();
        //|
        //|     for (auto label : new_labels)
        //|     {
        for label in new_labels.iter() {
            //|         if (std::find(std::begin(labels_), std::end(labels_), label) == std::end(labels_))
            //|         {
            if !self.labels_.contains(label) {
                //|             labels_.push_back(label);
                self.labels_.push(label.clone());
                //|         }
            }
            //|     }
        }
        //|     labels_.shrink_to_fit();
        self.labels_.shrink_to_fit();
        //|     set_dirty();
        self.set_dirty(true);
        //|     mark_edited();
        self.mark_edited();
        //| }
    }
}
//|
//| // ---
//|
//| void tr_torrent::set_bandwidth_group(std::string_view group_name) noexcept
//| {
impl tr_torrent {
    pub fn set_bandwidth_group(&mut self, group_name: &[u8]) {
        //|     group_name = tr_strv_strip(group_name);
        let group_name = tr_strv_strip(group_name);
        //|
        //|     auto const lock = this->unique_lock();
        let lock = self.session_lock();
        //|
        //|     if (std::empty(group_name))
        //|     {
        let session = self.session;
        if group_name.is_empty() {
            //|         this->bandwidth_group_ = tr_interned_string{};
            self.bandwidth_group_ = tr_interned_string::new();
            //|         this->bandwidth().set_parent(&this->session->top_bandwidth_);
            self.bandwidth__2()
                .set_parent_shared(Some(&self.session_ref().top_bandwidth_));
        //|     }
        } else {
            //|     else
            //|     {
            //|         this->bandwidth_group_ = group_name;
            self.bandwidth_group_ = tr_interned_string::new__3(group_name);
            //|         this->bandwidth().set_parent(&this->session->getBandwidthGroup(group_name));
            // SAFETY: session is live for the torrent's lifetime (upstream contract) and `lock` above is held; getBandwidthGroup borrows
            // only its two fields (RW-19d)
            let group = unsafe { tr_session::getBandwidthGroup(session, group_name) };
            self.bandwidth__2().set_parent_shared(Some(&*group));
            //|     }
        }
        //|
        //|     this->set_dirty();
        self.set_dirty(true);
        //| }
    }
}
//|
//| // ---
//|
//| tr_priority_t tr_torrentGetPriority(tr_torrent const* tor)
//| {
pub fn tr_torrentGetPriority(tor: &tr_torrent) -> tr_priority_t {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), Default::default());
    //|
    //|     return tor->get_priority();
    return tor.get_priority();
    //| }
}
//|
//| void tr_torrentSetPriority(tr_torrent* const tor, tr_priority_t const priority)
//| {
pub fn tr_torrentSetPriority(tor: &mut tr_torrent, priority: tr_priority_t) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|     tr_return_if_fail(tr_isPriority(priority));
    tr_return_if_fail!(tr_isPriority(priority));
    //|
    //|     if (tor->bandwidth().get_priority() != priority)
    //|     {
    if tor.bandwidth().get_priority() != priority {
        //|         tor->bandwidth().set_priority(priority);
        tor.bandwidth().set_priority(priority);
        //|
        //|         tor->set_dirty();
        tor.set_dirty(true);
        //|     }
    }
    //| }
}
//|
//| // ---
//|
//| void tr_torrentSetPeerLimit(tr_torrent* tor, uint16_t max_connected_peers)
//| {
pub fn tr_torrentSetPeerLimit(tor: &mut tr_torrent, max_connected_peers: u16) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_peer_limit(max_connected_peers);
    tor.set_peer_limit(max_connected_peers);
    //| }
}
//|
//| uint16_t tr_torrentGetPeerLimit(tr_torrent const* tor)
//| {
pub fn tr_torrentGetPeerLimit(tor: &tr_torrent) -> u16 {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tor->peer_limit();
    return tor.peer_limit();
    //| }
}
//|
//| // ---
//|
//| tr_block_span_t tr_torrent::block_span_for_file(tr_file_index_t const file) const noexcept
//| {
impl tr_torrent {
    pub fn block_span_for_file(&self, file: tr_file_index_t) -> tr_block_span_t {
        //|     auto const [begin_byte, end_byte] = byte_span_for_file(file);
        let span = self.byte_span_for_file(file);
        let begin_byte = span.begin;
        let end_byte = span.end;
        //|
        //|     // N.B. If the last file in the torrent is 0 bytes, and the torrent size is a multiple of block size,
        //|     // then the computed block index will be past-the-end. We handle this with std::min.
        //|     auto const begin_block = std::min(byte_loc(begin_byte).block, block_count() - 1U);
        let begin_block = std::cmp::min(self.byte_loc(begin_byte).block, self.block_count() - 1);
        //|
        //|     if (begin_byte >= end_byte) // 0-byte file
        //|     {
        if begin_byte >= end_byte {
            //|         return { begin_block, begin_block + 1 };
            return tr_block_span_t {
                begin: begin_block,
                end: begin_block + 1,
            };
            //|     }
        }
        //|
        //|     auto const final_block = byte_loc(end_byte - 1).block;
        let final_block = self.byte_loc(end_byte - 1).block;
        //|     auto const end_block = final_block + 1;
        let end_block = final_block + 1;
        //|     return { begin_block, end_block };
        return tr_block_span_t {
            begin: begin_block,
            end: end_block,
        };
        //| }
    }
}
//|
//| // ---
//|
//| void tr_torrent::set_file_priorities(tr_file_index_t const* files, tr_file_index_t file_count, tr_priority_t priority)
//| {
impl tr_torrent {
    // BUG-55c: the raw `files` range is read here (it moved from the file_piece_map setter); BUG-55a owns the signature of this function
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub fn set_file_priorities_queued(
        &mut self,
        files: *const tr_file_index_t,
        file_count: tr_file_index_t,
        priority: tr_priority_t,
    ) {
        //|     auto const lock = unique_lock();
        let lock = self.session_lock();
        //|
        //|     if (file_priorities_.set(files, file_count, priority))
        //|     {
        // SAFETY: files..files+file_count is the caller's range, as upstream.
        if self.file_priorities_.set__2(
            &self.fpm_,
            unsafe { shim::slice_from_raw_parts(files, file_count as usize) },
            priority,
        ) {
            //|         priority_changed_.emit(this, files, file_count, priority);
            // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
            self.pending_signals_
                .push_back(tr_torrent__PendingSignal::PriorityChanged(
                    self.signal_files(files, file_count),
                    priority,
                ));
            //|         set_dirty();
            self.set_dirty(true);
            //|         mark_changed();
            self.mark_changed();
            //|     }
        }
        //| }
    }
}
//|
//| // ---
//|
//| bool tr_torrent::check_piece(tr_piece_index_t const piece) const
//| {
impl tr_torrent {
    pub fn check_piece(&self, piece: tr_piece_index_t) -> bool {
        //|     auto const pass = tr_ioTestPiece(*this, piece);
        let pass = tr_ioTestPiece(self, piece);
        //|     tr_logAddTraceTor(this, fmt::format("[LAZY] tr_torrent.checkPiece tested piece {}, pass=={}", piece, pass));
        // [deviation: torrent.403] `fmt::format` becomes `bformat!`.
        tr_logAddTraceTor!(
            self,
            bformat!(
                "[LAZY] tr_torrent.checkPiece tested piece {}, pass=={}",
                piece,
                pass
            )
        );
        //|     return pass;
        return pass;
        //| }
    }
}
//|
//| // ---
//|
//| bool tr_torrent::set_announce_list(std::string_view announce_list_str)
//| {
impl tr_torrent {
    pub fn set_announce_list__2(&mut self, announce_list_str: &[u8]) -> bool {
        //|     auto ann = tr_announce_list{};
        let mut ann = tr_announce_list::new();
        //|     return ann.parse(announce_list_str) && set_announce_list(std::move(ann));
        return ann.parse(announce_list_str) && self.set_announce_list(ann);
        //| }
    }
}
//|
//| bool tr_torrent::set_announce_list(tr_announce_list announce_list)
//| {
impl tr_torrent {
    pub fn set_announce_list(&mut self, announce_list: tr_announce_list) -> bool {
        //|     auto const lock = unique_lock();
        let lock = self.session_lock();
        //|
        //|     auto& tgt = metainfo_.announce_list();
        //|
        //|     tgt = std::move(announce_list);
        *self.metainfo_.base.announce_list() = announce_list;
        //|
        //|     // save the changes
        //|     auto save_error = tr_error{};
        let mut save_error = tr_error::new();
        //|     auto filename = std::string{};
        let mut filename: Vec<u8> = Vec::new();
        //|     if (has_metainfo())
        //|     {
        if self.has_metainfo() {
            //|         filename = torrent_file();
            filename = self.torrent_file();
            //|         tgt.save(filename, &save_error);
            let _ = self
                .metainfo_
                .base
                .announce_list()
                .save(&filename, Some(&mut save_error));
        //|     }
        } else {
            //|     else
            //|     {
            //|         filename = magnet_file();
            filename = self.magnet_file();
            //|         tr_file_save(filename, magnet(), &save_error);
            let _ = tr_file_save(&filename, &self.magnet(), Some(&mut save_error));
            //|     }
        }
        //|
        //|     on_announce_list_changed();
        self.on_announce_list_changed();
        //|
        //|     if (save_error.has_value())
        //|     {
        if save_error.has_value() {
            //|         error().set_local_error(
            //|             fmt::format(
            //|                 fmt::runtime(_("Couldn't save '{path}': {error} ({error_code})")),
            //|                 fmt::arg("path", filename),
            //|                 fmt::arg("error", save_error.message()),
            //|                 fmt::arg("error_code", save_error.code())));
            // [deviation: torrent.402] `fmt::format(fmt::runtime(...), fmt::arg(...))` becomes `shim::fmt_runtime` with the same named fields (runtime format string, R4.25).
            let msg = shim::fmt_runtime(
                __!(b"Couldn't save '{path}': {error} ({error_code})"),
                &[
                    ("path", &B(filename.as_slice())),
                    ("error", &B(save_error.message())),
                    ("error_code", &save_error.code()),
                ],
            );
            self.error().set_local_error(&msg);
            //|         return false;
            return false;
            //|     }
        }
        //|
        //|     return true;
        return true;
        //| }
    }
}
//|
//| void tr_torrent::on_announce_list_changed()
//| {
impl tr_torrent {
    pub fn on_announce_list_changed(&mut self) {
        //|     // if we had a tracker-related error on this torrent,
        //|     // and that tracker's been removed,
        //|     // then clear the error
        //|     if (auto const& error_url = error_.announce_url(); !std::empty(error_url))
        //|     {
        let error_url = self.error_.announce_url().clone();
        if !error_url.empty() {
            //|         auto const& ann = metainfo().announce_list();
            let ann = self.metainfo().base.announce_list__2();
            //|         if (std::none_of(
            //|                 std::begin(ann),
            //|                 std::end(ann),
            //|                 [error_url](auto const& tracker) { return tracker.announce == error_url; }))
            //|         {
            if !ann.iter().any(|tracker| tracker.announce == error_url) {
                //|             error_.clear();
                self.error_.clear();
                //|         }
            }
            //|     }
        }
        //|
        //|     mark_edited();
        self.mark_edited();
        //|
        //|     session->announcer_->resetTorrent(this);
        // SAFETY: session is live for the torrent's lifetime; the announcer is set before any torrent is added (upstream contract).
        unsafe {
            (*self.session)
                .announcer_
                .as_mut()
                .unwrap()
                .resetTorrent(&*self)
        };
        //| }
    }
}
//|
//| void tr_torrent::on_tracker_response(tr_tracker_event const* event)
//| {
impl tr_torrent {
    pub fn on_tracker_response_queued(&mut self, event: &tr_tracker_event) {
        //|     switch (event->type)
        //|     {
        match event.r#type {
            //|     case tr_tracker_event::Type::Peers:
            tr_tracker_event__Type::Peers => {
                //|         tr_logAddTraceTor(this, fmt::format("Got {} peers from tracker", std::size(event->pex)));
                // [deviation: torrent.450]
                tr_logAddTraceTor!(
                    &*self,
                    bformat!("Got {} peers from tracker", event.pex.len())
                );
                //|         tr_peerMgrAddPex(this, TR_PEER_FROM_TRACKER, std::data(event->pex), std::size(event->pex));
                // the call re-enters self only through the swarm raw pointers, as with the old pointer signature (BUG-55b)
                self.add_pex(TR_PEER_FROM_TRACKER, &event.pex);
                //|         break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            //|
            //|     case tr_tracker_event::Type::Counts:
            tr_tracker_event__Type::Counts => {
                //|         if (is_private() && (event->leechers == 0 || event->downloaders == 0))
                if self.is_private() && (event.leechers == Some(0) || event.downloaders == Some(0))
                {
                    //|         {
                    //|             swarm_is_all_upload_only_.emit(this);
                    // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
                    self.pending_signals_
                        .push_back(tr_torrent__PendingSignal::SwarmIsAllUploadOnly);
                    //|         }
                }
                //|
                //|         break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            //|
            //|     case tr_tracker_event::Type::Warning:
            tr_tracker_event__Type::Warning => {
                //|         tr_logAddWarnTor(
                //|             this,
                //|             fmt::format(
                //|                 fmt::runtime(_("Tracker warning: '{warning}' ({url})")),
                //|                 fmt::arg("warning", event->text),
                //|                 fmt::arg("url", tr_urlTrackerLogName(event->announce_url))));
                // SAFETY: event.text points at the text owned by the announcer for the duration of the call
                let event_text: &[u8] = unsafe { &*event.text };
                // [deviation: torrent.451]
                tr_logAddWarnTor!(
                    &*self,
                    shim::fmt_runtime(
                        __!(b"Tracker warning: '{warning}' ({url})"),
                        &[
                            ("warning", &shim::B(event_text)),
                            (
                                "url",
                                &shim::B(&tr_urlTrackerLogName(event.announce_url.sv()))
                            )
                        ]
                    )
                );
                //|         error_.set_tracker_warning(event->announce_url, event->text);
                self.error_
                    .set_tracker_warning(event.announce_url, event_text);
                //|         break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            //|
            //|     case tr_tracker_event::Type::Error:
            tr_tracker_event__Type::Error => {
                //|         error_.set_tracker_error(event->announce_url, event->text);
                // SAFETY: event.text points at the text owned by the announcer for the duration of the call
                self.error_
                    .set_tracker_error(event.announce_url, unsafe { &*event.text });
                //|         break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            //|
            //|     case tr_tracker_event::Type::ErrorClear:
            tr_tracker_event__Type::ErrorClear => {
                //|         error_.clear_if_tracker();
                self.error_.clear_if_tracker();
                //|         break;
                // [no-equivalent: trailing break; the match arm ends the case]
            }
            //|     }
            // the C enum is a u8 newtype (not exhaustive in Rust); values outside the listed ones do nothing, as upstream's switch has no default
            _ => {}
        }
        //| }
    }
}
//|
//| bool tr_torrentSetTrackerList(tr_torrent* tor, char const* text)
pub fn tr_torrentSetTrackerList(tor: &mut tr_torrent, text: Option<&std::ffi::CStr>) -> bool {
    //| {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), false);
    //|
    //|     return text != nullptr && tor->set_announce_list(text);
    return text.is_some_and(|text| tor.set_announce_list__2(text.to_bytes()));

    //| }
}
//|
//| std::string tr_torrentGetTrackerList(tr_torrent const* tor)
pub fn tr_torrentGetTrackerList(tor: &tr_torrent) -> Vec<u8> {
    //| {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), Vec::new());
    //|
    //|     return tor->announce_list().to_string();
    return tor.announce_list().to_string();
    //| }
}
//|
//| size_t tr_torrentGetTrackerListToBuf(tr_torrent const* tor, char* buf, size_t buflen)
pub fn tr_torrentGetTrackerListToBuf(tor: &tr_torrent, buf: &mut [u8]) -> usize {
    //| {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     return tr_strv_to_buf(tr_torrentGetTrackerList(tor), buf, buflen);
    return tr_strv_to_buf_slice(&tr_torrentGetTrackerList(tor), buf);
    //| }
}
//|
//| // ---
//|
//| uint64_t tr_torrentGetBytesLeftToAllocate(tr_torrent const* tor)
pub fn tr_torrentGetBytesLeftToAllocate(tor: &tr_torrent) -> u64 {
    //| {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), 0);
    //|
    //|     uint64_t bytes_left = 0;
    // SAFETY: tor is a live torrent (tr_isTorrent above)
    let tor: &tr_torrent = unsafe { &*tor };
    let mut bytes_left: u64 = 0;
    //|
    //|     for (tr_file_index_t i = 0, n = tor->file_count(); i < n; ++i)
    for i in 0..(tor.file_count() as tr_file_index_t) {
        //|     {
        //|         if (auto const wanted = tor->files_wanted_.file_wanted(i); !wanted)
        {
            let wanted = tor.files_wanted_.file_wanted(i);
            if !wanted {
                //|         {
                //|             continue;
                continue;
                //|         }
            }
        }
        //|
        //|         auto const length = tor->file_size(i);
        let length = tor.file_size(i);
        //|         bytes_left += length;
        bytes_left += length;
        //|
        //|         auto const found = tor->find_file(i);
        let found = tor.find_file(i);
        //|         if (found)
        if let Some(found) = found {
            //|         {
            //|             bytes_left -= found->size;
            bytes_left = bytes_left.wrapping_sub(found.base.size);
            //|         }
        }
        //|     }
    }
    //|
    //|     return bytes_left;
    return bytes_left;
    //| }
}
//|
//| // ---
//|
//| std::string_view tr_torrent::primary_mime_type() const
impl tr_torrent {
    pub fn primary_mime_type(&self) -> &[u8] {
        //| {
        //|     return files().primary_mime_type();
        return self.files().primary_mime_type();
        //| }
    }
}
//|
//| // ---
//|
//| void tr_torrent::on_file_completed(tr_file_index_t const file)
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S8b: by id (session, id) instead of `&mut self`: the close-flush may fail and stop this
    // torrent inline (tr_ioWrite's error step writes it through the table), so no reference to it may be live across the
    // call; each access below is a statement-scoped place access through the table pointer. A torrent not in the table
    // (not possible from the callers, which resolved this id on the session thread just before) returns at once.
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub(crate) fn on_file_completed(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        file: tr_file_index_t,
    ) {
        //| {
        // SAFETY: `session` is the live session (it outlives the crate code that holds its pointer) and this runs on its thread; a non-null table entry is a live torrent, which a stop does not free; every borrow of it ends with its statement, so none is live at the inline stop inside close_torrent_file.
        unsafe {
            let tor = (*session).torrents_.get(id);
            if tor.is_null() {
                return;
            }
            //|     /* close the file so that we can reopen in read-only mode as needed */
            //|     session->close_torrent_file(*this, file);
            tr_session::close_torrent_file(session, id, file);
            //|
            //|     /* now that the file is complete and closed, we can start watching its
            //|      * mtime timestamp for changes to know if we need to reverify pieces */
            //|     file_mtimes_[file] = tr_time();
            (&mut (*tor).file_mtimes_)[file as usize] = tr_time();
            //|
            //|     /* if the torrent's current filename isn't the same as the one in the
            //|      * metadata -- for example, if it had the ".part" suffix appended to
            //|      * it until now -- then rename it to match the one in the metadata */
            //|     update_file_path(file, true);
            (*tor).update_file_path(file, Some(true));
        }
        //| }
    }
}
//|
//| void tr_torrent::on_piece_completed(tr_piece_index_t const piece)
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S8b: by id, as on_file_completed (a file completion may stop this torrent inline).
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub(crate) fn on_piece_completed(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        piece: tr_piece_index_t,
    ) {
        //| {
        // SAFETY: `session` is the live session and this runs on its thread; a non-null table entry is a live torrent, which a stop does not free; every borrow of it ends with its statement, so none is live at a flush (whose failure may stop the torrent inline).
        unsafe {
            let tor = (*session).torrents_.get(id);
            if tor.is_null() {
                return;
            }
            //|     piece_completed_.emit(this, piece);
            // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
            (*tor)
                .pending_signals_
                .push_back(tr_torrent__PendingSignal::PieceCompleted(piece));
            //|
            //|     // bookkeeping
            //|     set_needs_completeness_check();
            (*tor).set_needs_completeness_check();
            //|
            //|     // in sequential mode, flush files as soon a piece
            //|     // is completed to let other programs read the written data
            //|     if (is_sequential_download())
            if (*tor).is_sequential_download() {
                //|     {
                //|         session->flush_torrent_files(id());
                tr_session::flush_torrent_files(session, id);
                //|     }
            }
            //|
            //|     // if this piece completes any file, invoke the fileCompleted func for it
            //|     for (auto [file, file_end] = fpm_.file_span_for_piece(piece); file < file_end; ++file)
            //|     {
            {
                let span = (*tor).fpm_.file_span_for_piece(piece);
                let (mut file, file_end) = (span.begin, span.end);
                while file < file_end {
                    //|         if (has_file(file))
                    if (*tor).has_file(file) {
                        //|         {
                        //|             on_file_completed(file);
                        tr_torrent::on_file_completed(session, id, file);
                        //|         }
                    }
                    //|     }
                    file += 1;
                }
            }
        }
        //| }
    }
}
//|
//| void tr_torrent::on_piece_failed(tr_piece_index_t const piece)
impl tr_torrent {
    pub fn on_piece_failed(&mut self, piece: tr_piece_index_t) {
        //| {
        //|     tr_logAddDebugTor(this, fmt::format("Piece {}, which was just downloaded, failed its checksum test", piece));
        // [deviation: torrent.450]
        tr_logAddDebugTor!(
            &*self,
            bformat!(
                "Piece {}, which was just downloaded, failed its checksum test",
                piece
            )
        );
        //|
        //|     auto const n = piece_size(piece);
        let n = self.piece_size__2(piece);
        //|     bytes_corrupt_ += n;
        self.bytes_corrupt_.operator_add_assign(n as u64);
        //|     bytes_downloaded_.reduce(n);
        self.bytes_downloaded_.reduce(n as u64);
        //|     set_has_piece(piece, false);
        self.set_has_piece(piece, false);
        //|     got_bad_piece_.emit(this, piece);
        // [deviation: torrent.590] BUG-11c: queued; the caller drains the queue (emit_pending_signals) once no `&mut tr_torrent` is live
        self.pending_signals_
            .push_back(tr_torrent__PendingSignal::GotBadPiece(piece));
        //| }
    }
}
//|
//| void tr_torrent::on_block_received(tr_block_index_t const block)
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S8b: by id, as on_file_completed (a piece completion may stop this torrent inline);
    // the caller then drains the queued signals (emit_pending_signals).
    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub(crate) fn on_block_received_queued(
        session: *mut tr_session,
        id: tr_torrent_id_t,
        block: tr_block_index_t,
    ) {
        //| {
        // SAFETY: `session` is the live session; a non-null table entry is a live torrent, which a stop does not free; every borrow of it ends with its statement, so none is live at a piece completion (which may stop the torrent inline).
        // The two longer borrows: `check_piece`'s `&self` spans a cache read, whose flush failure is queued (R2), never run inline; `on_piece_failed`'s `&mut` reaches no IO.
        unsafe {
            //|     TR_ASSERT(session->am_in_session_thread());
            TR_ASSERT!((*session).am_in_session_thread());
            let tor = (*session).torrents_.get(id);
            if tor.is_null() {
                return;
            }
            //|
            //|     if (has_block(block))
            if (*tor).has_block(block) {
                //|     {
                //|         tr_logAddDebugTor(this, "we have this block already...");
                tr_logAddDebugTor!(&*tor, b"we have this block already...".to_vec());
                //|         bytes_downloaded_.reduce(block_size(block));
                let n = (*tor).block_size(block) as u64;
                (*tor).bytes_downloaded_.reduce(n);
                //|         return;
                return;
                //|     }
            }
            //|
            //|     set_dirty();
            (*tor).set_dirty(true);
            //|
            //|     completion_.add_block(block);
            (*tor).completion_.add_block(block);
            //|
            //|     auto const block_loc = this->block_loc(block);
            let block_loc = (*tor).block_loc(block);
            //|     auto const first_piece = block_loc.piece;
            let first_piece = block_loc.piece;
            //|     auto const last_piece = byte_loc(block_loc.byte + block_size(block) - 1).piece;
            let last_piece = (*tor)
                .byte_loc(
                    block_loc
                        .byte
                        .wrapping_add((*tor).block_size(block) as u64)
                        .wrapping_sub(1),
                )
                .piece;
            //|     for (auto piece = first_piece; piece <= last_piece; ++piece)
            for piece in first_piece..=last_piece {
                //|     {
                //|         if (!has_piece(piece))
                if !(*tor).has_piece(piece) {
                    //|         {
                    //|             continue;
                    continue;
                    //|         }
                }
                //|
                //|         if (check_piece(piece))
                if (*tor).check_piece(piece) {
                    //|         {
                    //|             on_piece_completed(piece);
                    tr_torrent::on_piece_completed(session, id, piece);
                //|         }
                }
                //|         else
                else {
                    //|         {
                    //|             on_piece_failed(piece);
                    (*tor).on_piece_failed(piece);
                    //|         }
                }
                //|     }
            }
        }
        //| }
    }
}
//|
//| // ---
//|
//| std::string tr_torrentFindFile(tr_torrent const* tor, tr_file_index_t file_num)
pub fn tr_torrentFindFile(tor: &tr_torrent, file_num: tr_file_index_t) -> Vec<u8> {
    //| {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.357] `{}` of tr_return_val_if_fail becomes the explicit return value of the Rust type.
    tr_return_val_if_fail!(tr_isTorrent(tor), Vec::new());
    //|
    //|     auto const found = tor->find_file(file_num);
    let found = tor.find_file(file_num);
    //|     return std::string{ found ? found->filename().sv() : ""sv };
    return match found {
        Some(found) => found.filename().sv().to_vec(),
        None => Vec::new(),
    };
    //| }
}
//|
//| size_t tr_torrentFindFileToBuf(tr_torrent const* tor, tr_file_index_t file_num, char* buf, size_t buflen)
pub fn tr_torrentFindFileToBuf(
    tor: &tr_torrent,
    file_num: tr_file_index_t,
    buf: &mut [u8],
) -> usize {
    //| {
    //|     return tr_strv_to_buf(tr_torrentFindFile(tor, file_num), buf, buflen);
    return tr_strv_to_buf_slice(&tr_torrentFindFile(tor, file_num), buf);
    //| }
}
//|
//| void tr_torrent::set_download_dir(std::string_view path, bool is_new_torrent)
impl tr_torrent {
    // [deviation: torrent.557] RW-19b S7b (form B): the receiver is the raw `this: *mut tr_torrent`: for a new torrent the recheck may free it (a completeness callback, BUG-86) and tr_torrentVerify re-enters it through the session table, so no `&mut tr_torrent` is protected across them. Not by id: tr_torrentSetDownloadDir runs on any thread without the session lock, so a lookup would add an unlocked off-thread read of the table.
    /// # Safety
    /// `this` must be a live torrent with no reference to it live; with `is_new_torrent` the torrent may be freed before this
    /// returns.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub(crate) unsafe fn set_download_dir(
        this: *mut tr_torrent,
        path: &[u8],
        is_new_torrent: bool,
    ) {
        // SAFETY: this is live and unreferenced (contract); every `(*this)` / `&mut *this` reborrow ends with its statement, none is
        // live at tr_torrentVerify, recheck_completeness_queued or emit_pending_signals, and after the BUG-86 gone check reports the
        // torrent freed nothing of it is touched
        unsafe {
            //| {
            //|     download_dir_ = path;
            (*this).download_dir_.operator_assign__2(path);
            //|     mark_edited();
            (*this).mark_edited();
            //|     set_dirty();
            (*this).set_dirty(true);
            //|     refresh_current_dir();
            (*this).refresh_current_dir();
            //|
            //|     if (is_new_torrent)
            if is_new_torrent {
                //|     {
                //|         if (session->shouldFullyVerifyAddedTorrents() || !is_new_torrent_a_seed())
                if (*this).session_ref().shouldFullyVerifyAddedTorrents()
                    || !(*this).is_new_torrent_a_seed()
                {
                    //|         {
                    //|             tr_torrentVerify(this);
                    tr_torrentVerify(this);
                //|         }
                }
                //|         else
                else {
                    //|         {
                    //|             completion_.set_has_all();
                    (*this).completion_.set_has_all();
                    //|             recheck_completeness();
                    // [deviation: torrent.590] RW-19b S7b: recheck_completeness inlined (registration, the raw recheck, BUG-86 gone check, drain)
                    let reg = (*this).registration();
                    tr_torrent::recheck_completeness_queued(this);
                    if tr_torrent::registered_torrent_gone(reg) {
                        // [deviation: torrent.590] BUG-86: the completeness callback removed the torrent: nothing of it may be read or written
                        return;
                    }
                    tr_torrent::emit_pending_signals(this);
                    //|             date_done_ = date_added_; // Must be after recheck_completeness()
                    (*this).date_done_ = (*this).date_added_; // Must be after recheck_completeness()
                                                              //|         }
                }
            //|     }
            }
            //|     else if (error_.error_type() == TR_STAT_LOCAL_ERROR && !set_local_error_if_files_disappeared(this))
            else if (*this).error_.error_type() == TR_STAT_LOCAL_ERROR
                && !set_local_error_if_files_disappeared(&mut *this, None)
            {
                //|     {
                //|         error_.clear();
                (*this).error_.clear();
                //|     }
            }
            //| }
        }
    }
}
//|
//| // decide whether we should be looking for files in downloadDir or incompleteDir
//| void tr_torrent::refresh_current_dir()
impl tr_torrent {
    pub fn refresh_current_dir(&mut self) {
        //| {
        //|     auto dir = tr_interned_string{};
        let mut dir = tr_interned_string::new();
        //|
        //|     if (std::empty(incomplete_dir()))
        if self.incomplete_dir().empty() {
            //|     {
            //|         dir = download_dir();
            dir = self.download_dir();
        //|     }
        }
        //|     else if (!has_metainfo()) // no files to find
        else if !self.has_metainfo() {
            // no files to find
            //|     {
            //|         dir = incomplete_dir();
            dir = self.incomplete_dir();
        //|     }
        }
        //|     else
        else {
            //|     {
            //|         auto const found = find_file(0);
            let found = self.find_file(0);
            //|         dir = found ? tr_interned_string{ found->base() } : incomplete_dir();
            dir = match found {
                Some(found) => tr_interned_string::new__3(found.base()),
                None => self.incomplete_dir(),
            };
            //|     }
        }
        //|
        //|     TR_ASSERT(!std::empty(dir));
        TR_ASSERT!(!dir.empty());
        //|     TR_ASSERT(dir == download_dir() || dir == incomplete_dir());
        TR_ASSERT!(
            dir.operator_eq(&self.download_dir()) || dir.operator_eq(&self.incomplete_dir())
        );
        //|
        //|     current_dir_ = dir;
        self.current_dir_ = dir;
        //| }
    }
}
//|
//| // --- RENAME
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace rename_helpers
//| {
mod rename_helpers {
    use super::*;
    //| bool renameArgsAreValid(tr_torrent const* tor, std::string_view oldpath, std::string_view newname)
    //| {
    pub fn renameArgsAreValid(tor: &tr_torrent, oldpath: &[u8], newname: &[u8]) -> bool {
        //|     if (std::empty(oldpath) || std::empty(newname) || newname == "."sv || newname == ".."sv || tr_strv_contains(newname, '/'))
        //|     {
        if oldpath.is_empty()
            || newname.is_empty()
            || newname == sv!(".")
            || newname == sv!("..")
            || tr_strv_contains(newname, b'/')
        {
            //|         return false;
            return false;
            //|     }
        }
        //|
        //|     auto const newpath = tr_strv_contains(oldpath, '/') ? tr_pathbuf{ tr_sys_path_dirname(oldpath), '/', newname } :
        //|                                                           tr_pathbuf{ newname };
        let newpath = if tr_strv_contains(oldpath, b'/') {
            tr_pathbuf::from_parts(&[tr_sys_path_dirname(oldpath), b"/", newname])
        } else {
            tr_pathbuf::from_parts(&[newname])
        };
        //|
        //|     if (newpath == oldpath)
        if newpath.sv() == oldpath {
            //|     {
            //|         return true;
            return true;
            //|     }
        }
        //|
        //|     auto const newpath_as_dir = tr_pathbuf{ newpath, '/' };
        let newpath_as_dir = tr_pathbuf::from_parts(&[newpath.sv(), b"/"]);
        //|     auto const n_files = tor->file_count();
        // SAFETY: tor is a live torrent for the whole call
        let tor: &tr_torrent = unsafe { &*tor };
        let n_files = tor.file_count();
        //|
        //|     for (tr_file_index_t i = 0; i < n_files; ++i)
        for i in 0..(n_files as tr_file_index_t) {
            //|     {
            //|         auto const& name = tor->file_subpath(i);
            let name = tor.file_subpath(i);
            //|         if (newpath == name || tr_strv_starts_with(name, newpath_as_dir))
            if newpath.sv() == &name[..] || tr_strv_starts_with__2(name, newpath_as_dir.sv()) {
                //|         {
                //|             return false;
                return false;
                //|         }
            }
            //|     }
        }
        //|
        //|     return true;
        return true;
        //| }
    }
    //|
    //| auto renameFindAffectedFiles(tr_torrent const* tor, std::string_view oldpath)
    pub fn renameFindAffectedFiles(tor: &tr_torrent, oldpath: &[u8]) -> Vec<tr_file_index_t> {
        //| {
        //|     auto indices = std::vector<tr_file_index_t>{};
        let mut indices: Vec<tr_file_index_t> = Vec::new();
        //|     auto const oldpath_as_dir = tr_pathbuf{ oldpath, '/' };
        let oldpath_as_dir = tr_pathbuf::from_parts(&[oldpath, b"/"]);
        //|     auto const n_files = tor->file_count();
        // SAFETY: tor is a live torrent for the whole call
        let tor: &tr_torrent = unsafe { &*tor };
        let n_files = tor.file_count();
        //|
        //|     for (tr_file_index_t i = 0; i < n_files; ++i)
        for i in 0..(n_files as tr_file_index_t) {
            //|     {
            //|         auto const& name = tor->file_subpath(i);
            let name = tor.file_subpath(i);
            //|         if (name == oldpath || tr_strv_starts_with(name, oldpath_as_dir))
            if name == oldpath || tr_strv_starts_with__2(name, oldpath_as_dir.sv()) {
                //|         {
                //|             indices.push_back(i);
                indices.push(i);
                //|         }
            }
            //|     }
        }
        //|
        //|     return indices;
        return indices;
        //| }
    }
    //|
    //| int renamePath(tr_torrent const* tor, std::string_view oldpath, std::string_view newname)
    pub fn renamePath(tor: &tr_torrent, oldpath: &[u8], newname: &[u8]) -> i32 {
        //| {
        //|     int err = 0;
        let mut err: i32 = 0;
        //|
        //|     auto const base = tor->is_done() || std::empty(tor->incomplete_dir()) ? tor->download_dir() : tor->incomplete_dir();
        // SAFETY: tor is a live torrent for the whole call
        let tor: &tr_torrent = unsafe { &*tor };
        let base = if tor.is_done() || tor.incomplete_dir().empty() {
            tor.download_dir()
        } else {
            tor.incomplete_dir()
        };
        //|
        //|     auto src = tr_pathbuf{ base, '/', oldpath };
        let mut src = tr_pathbuf::from_parts(&[base.sv(), b"/", oldpath]);
        //|
        //|     if (!tr_sys_path_exists(src)) /* check for it as a partial */
        if !tr_sys_path_exists__2(&src, None) {
            /* check for it as a partial */
            //|     {
            //|         src += tr_torrent_files::PartialFileSuffix;
            src.append(tr_torrent_files::PartialFileSuffix);
            //|     }
        }
        //|
        //|     if (tr_sys_path_exists(src))
        if tr_sys_path_exists__2(&src, None) {
            //|     {
            //|         auto const parent = tr_sys_path_dirname(src);
            let parent = tr_sys_path_dirname(src.sv());
            //|         auto const tgt = tr_strv_ends_with(src, tr_torrent_files::PartialFileSuffix) ?
            //|             tr_pathbuf{ parent, '/', newname, tr_torrent_files::PartialFileSuffix } :
            //|             tr_pathbuf{ parent, '/', newname };
            let mut tgt = tr_pathbuf::from_parts(&[parent, b"/", newname]);
            if tr_strv_ends_with(src.sv(), tr_torrent_files::PartialFileSuffix) {
                tgt.append(tr_torrent_files::PartialFileSuffix);
            }
            //|
            //|         auto tmp = errno;
            let mut tmp = errno();
            //|         bool const tgt_exists = tr_sys_path_exists(tgt);
            let tgt_exists: bool = tr_sys_path_exists__2(&tgt, None);
            //|         errno = tmp;
            set_errno(tmp);
            //|
            //|         if (!tgt_exists)
            if !tgt_exists {
                //|         {
                //|             tmp = errno;
                tmp = errno();
                //|
                //|             if (auto error = tr_error{}; !tr_sys_path_rename(src, tgt, &error))
                {
                    let mut error = tr_error::new();
                    if !tr_sys_path_rename__2(&src, &tgt, Some(&mut error)) {
                        //|             {
                        //|                 err = error.code();
                        err = error.code();
                        //|             }
                    }
                }
                //|
                //|             errno = tmp;
                set_errno(tmp);
                //|         }
            }
            //|     }
        }
        //|
        //|     return err;
        return err;
        //| }
    }
    //|
    //| void renameTorrentFileString(tr_torrent* tor, std::string_view oldpath, std::string_view newname, tr_file_index_t file_index)
    pub fn renameTorrentFileString(
        tor: &mut tr_torrent,
        oldpath: &[u8],
        newname: &[u8],
        file_index: tr_file_index_t,
    ) {
        //| {
        //|     auto name = std::string{};
        let mut name: Vec<u8> = Vec::new();
        //|     auto const subpath = std::string_view{ tor->file_subpath(file_index) };
        // [deviation: torrent.555] the view is copied into an owned Vec: the borrow of *tor from file_subpath cannot live across the set_file_subpath(&mut self) call later in this function (the copy is read before that call).
        let subpath: Vec<u8> = tor.file_subpath(file_index).to_vec();
        let subpath: &[u8] = &subpath;
        //|     auto const oldpath_len = std::size(oldpath);
        let oldpath_len = oldpath.len();
        //|
        //|     if (!tr_strv_contains(oldpath, '/'))
        if !tr_strv_contains(oldpath, b'/') {
            //|     {
            //|         if (oldpath_len >= std::size(subpath))
            if oldpath_len >= subpath.len() {
                //|         {
                //|             name = newname;
                name = newname.to_vec();
            //|         }
            }
            //|         else
            else {
                //|         {
                //|             name = fmt::format("{:s}/{:s}"sv, newname, subpath.substr(oldpath_len + 1));
                // [deviation: torrent.450]
                name = bformat!(
                    "{}/{}",
                    shim::B(newname),
                    shim::B(&subpath[oldpath_len + 1..])
                );
                //|         }
            }
        //|     }
        }
        //|     else
        else {
            //|     {
            //|         auto const tmp = tr_sys_path_dirname(oldpath);
            let tmp = tr_sys_path_dirname(oldpath);
            //|
            //|         if (std::empty(tmp))
            if tmp.is_empty() {
                //|         {
                //|             return;
                return;
                //|         }
            }
            //|
            //|         if (oldpath_len >= std::size(subpath))
            if oldpath_len >= subpath.len() {
                //|         {
                //|             name = fmt::format("{:s}/{:s}"sv, tmp, newname);
                // [deviation: torrent.450]
                name = bformat!("{}/{}", shim::B(tmp), shim::B(newname));
            //|         }
            }
            //|         else
            else {
                //|         {
                //|             name = fmt::format("{:s}/{:s}/{:s}"sv, tmp, newname, subpath.substr(oldpath_len + 1));
                // [deviation: torrent.450]
                name = bformat!(
                    "{}/{}/{}",
                    shim::B(tmp),
                    shim::B(newname),
                    shim::B(&subpath[oldpath_len + 1..])
                );
                //|         }
            }
            //|     }
        }
        //|
        //|     if (subpath != name)
        if subpath != name.as_slice() {
            //|     {
            //|         tor->set_file_subpath(file_index, name);
            // SAFETY: tor is a live torrent for the whole call
            unsafe { (*tor).set_file_subpath(file_index, &name) };
            //|     }
        }
        //| }
    }
    //|
    //| } // namespace rename_helpers
}
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| void tr_torrent::rename_path_in_session_thread(
//|     std::string_view const oldpath,
//|     std::string_view const newname,
//|     tr_torrent_rename_done_func const& callback,
//|     void* const callback_user_data)
//| {
impl tr_torrent {
    // [deviation: torrent.500] `callback` is `&mut` (upstream `const&`): the Rust alias `tr_torrent_rename_done_func` is `Option<Box<dyn FnMut>>`, which can only be called through `&mut`.
    // [deviation: torrent.557] RW-27: the receiver stays the raw `this: *mut tr_torrent` (derived once by the caller): the `this` handed to the callback must not be invalidated by the member writes before it, and the callback can re-enter the torrent. The torrent's own state is read and written through one call-scoped `&mut` that ends before the callback.
    // SAFETY: the caller passes a live torrent; no reference to it is live across the callback
    pub unsafe fn rename_path_in_session_thread(
        this: *mut tr_torrent,
        oldpath: &[u8],
        newname: &[u8],
        callback: &mut tr_torrent_rename_done_func,
    ) {
        //|     using namespace rename_helpers;
        use rename_helpers::*;
        // SAFETY: this is the live torrent the caller passed; the reborrow ends before the callback below.
        let tor = unsafe { &mut *this };
        //|
        //|     auto error = 0;
        let mut error: i32 = 0;
        //|
        //|     if (!renameArgsAreValid(this, oldpath, newname))
        //|     {
        if !renameArgsAreValid(tor, oldpath, newname) {
            //|         error = EINVAL;
            error = libc::EINVAL;
        //|     }
        } else {
            //|     else if (auto const file_indices = renameFindAffectedFiles(this, oldpath); std::empty(file_indices))
            //|     {
            let file_indices = renameFindAffectedFiles(tor, oldpath);
            if file_indices.is_empty() {
                //|         error = EINVAL;
                error = libc::EINVAL;
            //|     }
            } else {
                //|     else
                //|     {
                //|         error = renamePath(this, oldpath, newname);
                error = renamePath(tor, oldpath, newname);
                //|
                //|         if (error == 0)
                //|         {
                if error == 0 {
                    //|             /* update tr_info.files */
                    //|             for (auto const& file_index : file_indices)
                    //|             {
                    for &file_index in &file_indices {
                        //|                 renameTorrentFileString(this, oldpath, newname, file_index);
                        renameTorrentFileString(tor, oldpath, newname, file_index);
                        //|             }
                    }
                    //|
                    //|             /* update tr_info.name if user changed the toplevel */
                    //|             if (std::size(file_indices) == file_count() && !tr_strv_contains(oldpath, '/'))
                    //|             {
                    if file_indices.len() == tor.file_count() && !tr_strv_contains(oldpath, b'/') {
                        //|                 set_name(newname);
                        tor.set_name(newname);
                        //|             }
                    }
                    //|
                    //|             mark_edited();
                    tor.mark_edited();
                    //|             set_dirty();
                    tor.set_dirty(true);
                    //|         }
                }
                //|     }
            }
        }
        //|
        //|     mark_changed();
        tor.mark_changed();
        //|
        //|     if (callback != nullptr)
        //|     {
        if let Some(cb) = callback.as_mut() {
            //|         auto const szold = tr_pathbuf{ oldpath };
            let szold = tr_pathbuf::from_parts(&[oldpath]);
            //|         auto const sznew = tr_pathbuf{ newname };
            let sznew = tr_pathbuf::from_parts(&[newname]);
            //|         callback(this, szold.c_str(), sznew.c_str(), error, callback_user_data);
            // szold and sznew are tr_pathbuf (tr_strbuf, which keeps its NUL: tr_strbuf.rs:627), so their c_str is NUL-terminated (torrent.501 withdrawn).
            cb(this, szold.c_str().as_ptr(), sznew.c_str().as_ptr(), error);
            //|     }
        }
        //| }
    }
}
//|
//| void tr_torrent::rename_path(
//|     std::string_view oldpath,
//|     std::string_view newname,
//|     tr_torrent_rename_done_func&& callback,
//|     void* callback_user_data)
//| {
impl tr_torrent {
    pub fn rename_path(
        &mut self,
        oldpath: &[u8],
        newname: &[u8],
        callback: tr_torrent_rename_done_func,
    ) {
        //|     this->session->run_in_session_thread(
        //|         [this, oldpath = std::string(oldpath), newname = std::string(newname), cb = std::move(callback), callback_user_data]()
        //|         { rename_path_in_session_thread(oldpath, newname, std::move(cb), callback_user_data); });
        // [deviation: torrent.582] re-resolved by id on the session thread; the callback is not called when the torrent is gone
        let oldpath = oldpath.to_vec();
        let newname = newname.to_vec();
        // [deviation: torrent.595] the callback is `+ Send` and moves to the session thread as it is: no AssertSend
        let mut cb = callback;
        run_for_torrent(self.session, self.id(), move |this| {
            // SAFETY: run_for_torrent passes the live torrent found by id, on the session thread
            unsafe { tr_torrent::rename_path_in_session_thread(this, &oldpath, &newname, &mut cb) };
        });
        //| }
    }
}
//|
//| void tr_torrentRenamePath(
//|     tr_torrent* tor,
//|     char const* oldpath,
//|     char const* newname,
//|     tr_torrent_rename_done_func callback,
//|     void* callback_user_data)
//| {
pub fn tr_torrentRenamePath(
    tor: &mut tr_torrent,
    oldpath: &[u8],
    newname: &[u8],
    callback: tr_torrent_rename_done_func,
) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     oldpath = oldpath != nullptr ? oldpath : "";
    // [deviation: torrent.591] BUG-13: `oldpath` and `newname` are slices (an absent path is the empty slice, as `!= nullptr ? .. : ""`).
    //|     newname = newname != nullptr ? newname : "";
    //|
    //|     tor->rename_path(oldpath, newname, std::move(callback), callback_user_data);
    tor.rename_path(oldpath, newname, callback);
    //| }
}
//|
//| // ---
//|
//| void tr_torrentSetFilePriorities(
//|     tr_torrent* tor,
//|     tr_file_index_t const* files,
//|     tr_file_index_t file_count,
//|     tr_priority_t priority)
//| {
pub fn tr_torrentSetFilePriorities(
    tor: &mut tr_torrent,
    files: &[tr_file_index_t],
    priority: tr_priority_t,
) {
    //|     tr_return_if_fail(tr_isTorrent(tor));
    tr_return_if_fail!(tr_isTorrent(tor));
    //|
    //|     tor->set_file_priorities(files, file_count, priority);
    // [deviation: torrent.591] BUG-13: the `&mut` is live for the whole call, so the signals are only queued here (BUG-11c order: never emit under a live `&mut`); the caller drains them with `tr_torrent::emit_pending_signals` after the borrow ends.
    tor.set_file_priorities_queued(files.as_ptr(), files.len() as tr_file_index_t, priority);

    //| }
}
//|
//| bool tr_torrentHasMetadata(tr_torrent const* tor)
//| {
pub fn tr_torrentHasMetadata(tor: &tr_torrent) -> bool {
    //|     tr_return_val_if_fail(tr_isTorrent(tor), {});
    // [deviation: torrent.502] the `{}` value of the bool return is written as `false`.
    tr_return_val_if_fail!(tr_isTorrent(tor), false);
    //|
    //|     return tor->has_metainfo();
    return tor.has_metainfo();
    //| }
}
//|
//| void tr_torrent::mark_edited()
//| {
impl tr_torrent {
    pub fn mark_edited(&mut self) {
        //|     auto const now = tr_time();
        let now = tr_time();
        //|     bump_date_edited(now);
        self.bump_date_edited(now);
        //|     bump_date_changed(now);
        self.bump_date_changed(now);
        //| }
    }
}
//|
//| void tr_torrent::mark_changed()
//| {
impl tr_torrent {
    pub fn mark_changed(&mut self) {
        //|     this->bump_date_changed(tr_time());
        self.bump_date_changed(tr_time());
        //| }
    }
}
//|
//| [[nodiscard]] bool tr_torrent::ensure_piece_is_checked(tr_piece_index_t piece)
//| {
impl tr_torrent {
    pub fn ensure_piece_is_checked(&mut self, piece: tr_piece_index_t) -> bool {
        //|     TR_ASSERT(piece < this->piece_count());
        TR_ASSERT!(piece < self.piece_count());
        //|
        //|     if (is_piece_checked(piece))
        //|     {
        if self.is_piece_checked(piece) {
            //|         return true;
            return true;
            //|     }
        }
        //|
        //|     bool const checked = check_piece(piece);
        let checked = self.check_piece(piece);
        //|     mark_changed();
        self.mark_changed();
        //|     set_dirty();
        self.set_dirty(true);
        //|
        //|     checked_pieces_.set(piece, checked);
        self.checked_pieces_.set(piece as usize, checked);
        //|     return checked;
        return checked;
        //| }
    }
}
//|
//| // --- RESUME HELPER
//|
//| tr_bitfield const& tr_torrent::ResumeHelper::checked_pieces() const noexcept
//| {
impl<'a> tr_torrent__ResumeHelper<'a> {
    // the torrent this helper was made from, shared
    pub(crate) fn tor(&self) -> &tr_torrent {
        self.tor_
    }
    // the torrent this helper was made from, exclusive: resume code reaches it only through the helper
    pub(crate) fn tor_mut(&mut self) -> &mut tr_torrent {
        self.tor_
    }
    pub fn checked_pieces(&self) -> &tr_bitfield {
        //|     return tor_.checked_pieces_;
        return &self.tor_.checked_pieces_;
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_checked_pieces(tr_bitfield const& checked, time_t const* mtimes /*file_count()*/)
    //| {
    // [deviation: torrent.503] the `const&` bitfield argument is cloned into the torrent field (Rust has no implicit copy of a borrowed value).
    pub fn load_checked_pieces(&mut self, checked: &tr_bitfield, mtimes: &[i64]) {
        //|     TR_ASSERT(std::size(checked) == tor_.piece_count());
        let tor = &mut *self.tor_;
        TR_ASSERT!(checked.size() == tor.piece_count() as usize);
        //|     tor_.checked_pieces_ = checked;
        tor.checked_pieces_ = checked.clone();
        //|
        //|     auto const n_files = tor_.file_count();
        let n_files = tor.file_count();
        //|     tor_.file_mtimes_.resize(n_files);
        tor.file_mtimes_.resize(n_files, 0);
        //|
        //|     for (size_t file = 0; file < n_files; ++file)
        //|     {
        for file in 0..n_files {
            //|         auto const found = tor_.find_file(file);
            let found = tor.find_file(file as tr_file_index_t);
            //|         auto const mtime = found ? found->last_modified_at : 0;
            let mtime = found.map(|found| found.base.last_modified_at).unwrap_or(0);
            //|
            //|         tor_.file_mtimes_[file] = mtime;
            tor.file_mtimes_[file] = mtime;
            //|
            //|         // if a file has changed, mark its pieces as unchecked
            //|         if (mtime == 0 || mtime != mtimes[file])
            //|         {
            if mtime == 0 || mtime != mtimes[file] {
                //|             auto const [piece_begin, piece_end] = tor_.piece_span_for_file(file);
                let span = tor.piece_span_for_file(file as tr_file_index_t);
                //|             tor_.checked_pieces_.unset_span(piece_begin, piece_end);
                tor.checked_pieces_
                    .unset_span(span.begin as usize, span.end as usize);
                //|         }
            }
            //|     }
        }
        //| }
    }
    //|
    //| // ---
    //|
    //| tr_bitfield const& tr_torrent::ResumeHelper::blocks() const noexcept
    //| {
    pub fn blocks(&self) -> tr_bitfield {
        // [p6-fix: completion-state] a snapshot, see completion.rs
        //|     return tor_.completion_.blocks();
        return self.tor_.completion_.blocks();
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_blocks(tr_bitfield blocks)
    //| {
    pub fn load_blocks(&mut self, blocks: tr_bitfield) {
        //|     tor_.completion_.set_blocks(std::move(blocks));
        self.tor_.completion_.set_blocks(blocks);
        //| }
    }
    //|
    //| // ---
    //|
    //| time_t tr_torrent::ResumeHelper::date_active() const noexcept
    //| {
    pub fn date_active(&self) -> i64 {
        //|     return tor_.date_active_;
        return self.tor_.date_active_;
        //| }
    }
    //|
    //| // ---
    //|
    //| time_t tr_torrent::ResumeHelper::date_added() const noexcept
    //| {
    pub fn date_added(&self) -> i64 {
        //|     return tor_.date_added_;
        return self.tor_.date_added_;
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_date_added(time_t when) noexcept
    //| {
    pub fn load_date_added(&mut self, when: i64) {
        //|     tor_.date_added_ = when;
        self.tor_.date_added_ = when;
        //| }
    }
    //|
    //| // ---
    //|
    //| time_t tr_torrent::ResumeHelper::date_done() const noexcept
    //| {
    pub fn date_done(&self) -> i64 {
        //|     return tor_.date_done_;
        return self.tor_.date_done_;
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_date_done(time_t when) noexcept
    //| {
    pub fn load_date_done(&mut self, when: i64) {
        //|     tor_.date_done_ = when;
        self.tor_.date_done_ = when;
        //| }
    }
    //|
    //| // ---
    //|
    //| time_t tr_torrent::ResumeHelper::seconds_downloading(time_t now) const noexcept
    //| {
    pub fn seconds_downloading(&self, now: i64) -> i64 {
        //|     return tor_.seconds_downloading(now);
        return self.tor_.seconds_downloading(now);
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_seconds_downloading_before_current_start(time_t when) noexcept
    //| {
    pub fn load_seconds_downloading_before_current_start(&mut self, when: i64) {
        //|     tor_.seconds_downloading_before_current_start_ = when;
        self.tor_.seconds_downloading_before_current_start_ = when;
        //| }
    }
    //|
    //| // ---
    //|
    //| time_t tr_torrent::ResumeHelper::seconds_seeding(time_t now) const noexcept
    //| {
    pub fn seconds_seeding(&self, now: i64) -> i64 {
        //|     return tor_.seconds_seeding(now);
        return self.tor_.seconds_seeding(now);
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_seconds_seeding_before_current_start(time_t when) noexcept
    //| {
    pub fn load_seconds_seeding_before_current_start(&mut self, when: i64) {
        //|     tor_.seconds_seeding_before_current_start_ = when;
        self.tor_.seconds_seeding_before_current_start_ = when;
        //| }
    }
    //|
    //| // ---
    //|
    //| void tr_torrent::ResumeHelper::load_download_dir(std::string_view const dir) noexcept
    //| {
    pub fn load_download_dir(&mut self, dir: &[u8]) {
        //|     bool const is_current_dir = tor_.current_dir_ == tor_.download_dir_;
        let tor = &mut *self.tor_;
        let is_current_dir = tor.current_dir_ == tor.download_dir_;
        //|     tor_.download_dir_ = dir;
        tor.download_dir_.operator_assign__2(dir);
        //|     if (is_current_dir)
        //|     {
        if is_current_dir {
            //|         tor_.current_dir_ = tor_.download_dir_;
            tor.current_dir_ = tor.download_dir_;
            //|     }
        }
        //| }
    }
    //|
    //| void tr_torrent::ResumeHelper::load_incomplete_dir(std::string_view const dir) noexcept
    //| {
    pub fn load_incomplete_dir(&mut self, dir: &[u8]) {
        //|     bool const is_current_dir = tor_.current_dir_ == tor_.incomplete_dir_;
        let tor = &mut *self.tor_;
        let is_current_dir = tor.current_dir_ == tor.incomplete_dir_;
        //|     tor_.incomplete_dir_ = dir;
        tor.incomplete_dir_.operator_assign__2(dir);
        //|     if (is_current_dir)
        //|     {
        if is_current_dir {
            //|         tor_.current_dir_ = tor_.incomplete_dir_;
            tor.current_dir_ = tor.incomplete_dir_;
            //|     }
        }
        //| }
    }
    //|
    //| // ---
    //|
    //| void tr_torrent::ResumeHelper::load_start_when_stable(bool const val) noexcept
    //| {
    pub fn load_start_when_stable(&mut self, val: bool) {
        //|     tor_.start_when_stable_ = val;
        self.tor_.start_when_stable_ = val;
        //| }
    }
    //|
    //| bool tr_torrent::ResumeHelper::start_when_stable() const noexcept
    //| {
    pub fn start_when_stable(&self) -> bool {
        //|     return tor_.start_when_stable_;
        return self.tor_.start_when_stable_;
        //| }
    }
    //|
    //| // ---
    //|
    //| std::vector<time_t> const& tr_torrent::ResumeHelper::file_mtimes() const noexcept
    //| {
    pub fn file_mtimes(&self) -> &Vec<i64> {
        //|     return tor_.file_mtimes_;
        return &self.tor_.file_mtimes_;
        //| }
    }
}

// [deviation: torrent.560] regression test for BUG-01: the swarm must outlive the doomed_ emit
#[cfg(test)]
mod bug01_doomed_swarm_tests {
    use super::*;
    use crate::shim::gtest::*;
    use crate::tests::test_fixtures::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    // Counts, per thread, the deallocations whose layout equals tr_swarm's: observing the free itself,
    // so the test needs neither ASan nor a read of freed memory.
    thread_local! { static SWARM_FREES: Cell<usize> = const { Cell::new(0) }; }
    struct CountingAlloc;
    // SAFETY: forwards every call unchanged to the system allocator
    unsafe impl std::alloc::GlobalAlloc for CountingAlloc {
        // SAFETY: forwards to the system allocator under the caller's GlobalAlloc contract
        unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
            unsafe { std::alloc::System.alloc(l) }
        }
        // SAFETY: forwards to the system allocator; p and l come from a prior alloc by this allocator
        unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
            if l == std::alloc::Layout::new::<tr_swarm>() {
                let _ = SWARM_FREES.try_with(|c| c.set(c.get() + 1));
            }
            // SAFETY: p and l come from a prior alloc by this allocator (caller contract)
            unsafe { std::alloc::System.dealloc(p, l) }
        }
        // SAFETY: forwards to the system allocator under the caller's GlobalAlloc contract
        unsafe fn alloc_zeroed(&self, l: std::alloc::Layout) -> *mut u8 {
            unsafe { std::alloc::System.alloc_zeroed(l) }
        }
        // SAFETY: forwards to the system allocator; p and l come from a prior alloc by this allocator
        unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, n: usize) -> *mut u8 {
            unsafe { std::alloc::System.realloc(p, l, n) }
        }
    }
    #[global_allocator]
    static ALLOC: CountingAlloc = CountingAlloc;

    TEST_F!(SessionTest, bug01_swarm_alive_during_doomed_emit, |this| {
        let tor = this.zeroTorrentInit(SessionTest__ZeroTorrentState::Complete);
        // SAFETY: tor is a live torrent from zeroTorrentInit
        ASSERT_TRUE!(!unsafe { (*tor).swarm_ptr() }.is_null());

        // Probe observer, registered after the swarm's own doomed_ observer: it runs after
        // on_torrent_doomed. The swarm must not have been freed yet (BUG-01).
        let frees_in_emit = Rc::new(Cell::new(usize::MAX));
        let frees_in_probe = Rc::clone(&frees_in_emit);
        let before = SWARM_FREES.with(|c| c.get());
        let probe_tag: Rc<RefCell<Option<ObserverTag>>> = Rc::new(RefCell::new(None));
        let probe_tag_in = Rc::clone(&probe_tag);
        // SAFETY: tor is live and no reference into it is held; observe takes the signal through the raw pointer
        let tag = unsafe {
            (*tor)
                .doomed_
                .observe(Box::new(move |_: (tr_torrent_id_t,)| {
                    frees_in_probe.set(SWARM_FREES.with(|c| c.get()) - before);
                    // unsubscribe the probe (allowed from within emit) so the observable can drop empty
                    probe_tag_in.borrow_mut().take();
                }))
        };
        *probe_tag.borrow_mut() = Some(tag);

        // BUG-79: the fixture's verify-done callback signals the test thread from inside the session
        // thread's on_verify_done, which still runs after the signal (restore_verify_done_callback_).
        // Wait for the session thread to drain (an empty closure queued behind it) before freeing.
        let (barrier_tx, barrier_rx) = std::sync::mpsc::channel::<()>();
        // SAFETY: session_ is the live session of the fixture; the recv below waits for the closure
        unsafe {
            tr_session::run_in_session_thread(
                this.session_,
                move || {
                    let _ = barrier_tx.send(());
                },
                (),
            )
        };
        barrier_rx
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("session thread did not drain");

        // SAFETY: tor is the Box::into_raw'ed torrent of this test, unreferenced, and is freed exactly once, here.
        unsafe { start_stop_helpers::freeTorrent(tor) };
        EXPECT_EQ!(frees_in_emit.get(), 0usize);

        EXPECT_EQ!(SWARM_FREES.with(|c| c.get()) - before, 1usize);
    });
}
