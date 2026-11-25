#![deny(clippy::not_unsafe_ptr_arg_deref)] // [deviation: torrent_ctor.106] BUG-13: no public fn dereferences a raw pointer argument
use crate::*;
use std::ffi::c_char;
//@ upstream: libtransmission/torrent-ctor.h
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
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint16_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
use crate::error::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//| struct tr_session;
// [no-equivalent: forward declaration]
use crate::session::*;
//| struct tr_torrent;
// [no-equivalent: forward declaration]
//|
//| struct tr_ctor
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_ctor(tr_session* session);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto* session() const noexcept
//|     {
impl tr_ctor {
    pub fn session(&self) -> *mut tr_session {
//|         return session_;
        return self.session_;
//|     }
    }
}
//|
//|     // ---
//|
//|     bool set_metainfo_from_file(std::string_view filename, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] auto const& torrent_filename() const noexcept
//|     {
impl tr_ctor {
    pub fn torrent_filename(&self) -> &Vec<u8> {
//|         return torrent_filename_;
        return &self.torrent_filename_;
//|     }
    }
}
//|
//|     bool set_metainfo(std::string_view contents, tr_error* error = nullptr)
//|     {
impl tr_ctor {
    pub fn set_metainfo(&mut self, contents: &[u8], error: Option<&mut tr_error>) -> bool {
//|         torrent_filename_.clear();
        self.torrent_filename_.clear();
        // [deviation: torrent_ctor.100]
        self.torrent_filename_c_ = c_str(&self.torrent_filename_);
//|         contents_.assign(std::begin(contents), std::end(contents));
        self.contents_ = contents.to_vec();
//|         return metainfo_.parse_benc(contents, error);
        return self.metainfo_.parse_benc(contents, error);
//|     }
    }
}
//|
//|     bool set_metainfo_from_magnet_link(std::string_view magnet_link, tr_error* error = nullptr)
//|     {
impl tr_ctor {
    pub fn set_metainfo_from_magnet_link(&mut self, magnet_link: &[u8], error: Option<&mut tr_error>) -> bool {
//|         torrent_filename_.clear();
        self.torrent_filename_.clear();
        // [deviation: torrent_ctor.100]
        self.torrent_filename_c_ = c_str(&self.torrent_filename_);
//|         metainfo_ = {};
        self.metainfo_ = tr_torrent_metainfo::new();
//|         return metainfo_.parseMagnet(magnet_link, error);
        return self.metainfo_.base.parseMagnet(magnet_link, error);
//|     }
    }
}
//|
//|     [[nodiscard]] auto const& metainfo() const noexcept
//|     {
impl tr_ctor {
    pub fn metainfo(&self) -> &tr_torrent_metainfo {
//|         return metainfo_;
        return &self.metainfo_;
//|     }
    }
}
//|
//|     [[nodiscard]] auto steal_metainfo()
//|     {
impl tr_ctor {
    pub fn steal_metainfo(&mut self) -> tr_torrent_metainfo {
//|         auto tmp = tr_torrent_metainfo{};
        let mut tmp = tr_torrent_metainfo::new();
//|         std::swap(metainfo_, tmp);
        std::mem::swap(&mut self.metainfo_, &mut tmp);
//|         return tmp;
        return tmp;
//|     }
    }
}
//|
//|     bool save(std::string_view filename, tr_error* error = nullptr) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     void set_files_wanted(tr_file_index_t const* files, tr_file_index_t n_files, bool wanted)
//|     {
impl tr_ctor {
    // [deviation: torrent_ctor.103]
    pub fn set_files_wanted(&mut self, files: &[tr_file_index_t], wanted: bool) {
//|         auto& indices = wanted ? wanted_ : unwanted_;
        let indices = if wanted { &mut self.wanted_ } else { &mut self.unwanted_ };
//|         indices.assign(files, files + n_files);
        *indices = files.to_vec();
//|     }
    }
}
//|
//|     void init_torrent_wanted(tr_torrent& tor) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     void set_file_priorities(tr_file_index_t const* const files, tr_file_index_t const n_files, tr_priority_t const priority)
//|     {
impl tr_ctor {
    // [deviation: torrent_ctor.103]
    pub fn set_file_priorities(&mut self, files: &[tr_file_index_t], priority: tr_priority_t) {
//|         switch (priority)
//|         {
match priority {
//|         case TR_PRI_LOW:
TR_PRI_LOW => {
//|             low_.assign(files, files + n_files);
            self.low_ = files.to_vec();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case TR_PRI_HIGH:
TR_PRI_HIGH => {
//|             high_.assign(files, files + n_files);
            self.high_ = files.to_vec();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         default: // TR_PRI_NORMAL
_ => {
//|             normal_.assign(files, files + n_files);
            self.normal_ = files.to_vec();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|         }
}
//|     }
    }
}
//|
//|     void init_torrent_priorities(tr_torrent& tor) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto bandwidth_priority() const noexcept
//|     {
impl tr_ctor {
    pub fn bandwidth_priority(&self) -> tr_priority_t {
//|         return priority_;
        return self.priority_;
//|     }
    }
}
//|
//|     constexpr void set_bandwidth_priority(tr_priority_t priority)
//|     {
impl tr_ctor {
    pub fn set_bandwidth_priority(&mut self, priority: tr_priority_t) {
//|         if (priority == TR_PRI_LOW || priority == TR_PRI_NORMAL || priority == TR_PRI_HIGH)
//|         {
if priority == TR_PRI_LOW || priority == TR_PRI_NORMAL || priority == TR_PRI_HIGH {
//|             priority_ = priority;
            self.priority_ = priority;
//|         }
}
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto const& download_dir(tr_ctorMode const mode) const noexcept
//|     {
impl tr_ctor {
    pub fn download_dir(&self, mode: tr_ctorMode) -> &Vec<u8> {
//|         return optional_args_[mode].download_dir_;
        return &self.optional_args_[mode.0 as usize].download_dir_;
//|     }
    }
}
//|
//|     void set_download_dir(tr_ctorMode const mode, std::string_view const dir)
//|     {
impl tr_ctor {
    pub fn set_download_dir(&mut self, mode: tr_ctorMode, dir: &[u8]) {
//|         optional_args_[mode].download_dir_.assign(dir);
        self.optional_args_[mode.0 as usize].download_dir_ = dir.to_vec();
        // [deviation: torrent_ctor.101]
        self.optional_args_[mode.0 as usize].download_dir_c_ = c_str(dir);
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto const& incomplete_dir() const noexcept
//|     {
impl tr_ctor {
    pub fn incomplete_dir(&self) -> &Vec<u8> {
//|         return incomplete_dir_;
        return &self.incomplete_dir_;
//|     }
    }
}
//|
//|     void set_incomplete_dir(std::string_view const dir)
//|     {
impl tr_ctor {
    pub fn set_incomplete_dir(&mut self, dir: &[u8]) {
//|         incomplete_dir_.assign(dir);
        self.incomplete_dir_ = dir.to_vec();
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto const& labels() const noexcept
//|     {
impl tr_ctor {
    pub fn labels(&self) -> &tr_torrent__labels_t {
//|         return labels_;
        return &self.labels_;
//|     }
    }
}
//|
//|     void set_labels(tr_torrent::labels_t&& labels)
//|     {
impl tr_ctor {
    pub fn set_labels(&mut self, labels: tr_torrent__labels_t) {
//|         labels_ = std::move(labels);
        self.labels_ = labels;
//|     }
    }
}
//|
//|     // --
//|
//|     [[nodiscard]] constexpr auto paused(tr_ctorMode const mode) const noexcept
//|     {
impl tr_ctor {
    pub fn paused(&self, mode: tr_ctorMode) -> Option<bool> {
//|         return optional_args_[mode].paused_;
        return self.optional_args_[mode.0 as usize].paused_;
//|     }
    }
}
//|
//|     TR_CONSTEXPR20 void set_paused(tr_ctorMode const mode, bool const paused)
//|     {
impl tr_ctor {
    pub fn set_paused(&mut self, mode: tr_ctorMode, paused: bool) {
//|         optional_args_[mode].paused_ = paused;
        self.optional_args_[mode.0 as usize].paused_ = Some(paused);
//|     }
    }
}
//|
//|     // --
//|
//|     [[nodiscard]] constexpr auto peer_limit(tr_ctorMode const mode) const noexcept
//|     {
impl tr_ctor {
    pub fn peer_limit(&self, mode: tr_ctorMode) -> Option<u16> {
//|         return optional_args_[mode].peer_limit_;
        return self.optional_args_[mode.0 as usize].peer_limit_;
//|     }
    }
}
//|
//|     TR_CONSTEXPR20 void set_peer_limit(tr_ctorMode const mode, uint16_t const peer_limit)
//|     {
impl tr_ctor {
    pub fn set_peer_limit(&mut self, mode: tr_ctorMode, peer_limit: u16) {
//|         optional_args_[mode].peer_limit_ = peer_limit;
        self.optional_args_[mode.0 as usize].peer_limit_ = Some(peer_limit);
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto should_delete_source_file() const noexcept
//|     {
impl tr_ctor {
    pub fn should_delete_source_file(&self) -> bool {
//|         return should_delete_source_file_;
        return self.should_delete_source_file_;
//|     }
    }
}
//|
//|     constexpr void set_should_delete_source_file(bool should)
//|     {
impl tr_ctor {
    pub fn set_should_delete_source_file(&mut self, should: bool) {
//|         should_delete_source_file_ = should;
        self.should_delete_source_file_ = should;
//|     }
    }
}
//|
//|     // --
//|
//|     [[nodiscard]] auto steal_verify_done_callback() noexcept
//|     {
impl tr_ctor {
    pub fn steal_verify_done_callback(&mut self) -> tr_torrent__VerifyDoneCallback {
//|         auto tmp = tr_torrent::VerifyDoneCallback{};
        let mut tmp: tr_torrent__VerifyDoneCallback = Default::default();
//|         std::swap(verify_done_callback_, tmp);
        std::mem::swap(&mut self.verify_done_callback_, &mut tmp);
//|         return tmp;
        return tmp;
//|     }
    }
}
//|
//|     void set_verify_done_callback(tr_torrent::VerifyDoneCallback&& callback) noexcept
//|     {
impl tr_ctor {
    pub fn set_verify_done_callback(&mut self, callback: tr_torrent__VerifyDoneCallback) {
//|         verify_done_callback_ = std::move(callback);
        self.verify_done_callback_ = callback;
//|     }
    }
}
//|
//|     // ---
//|
//|     [[nodiscard]] constexpr auto const& sequential_download(tr_ctorMode const mode) const noexcept
//|     {
impl tr_ctor {
    pub fn sequential_download(&self, mode: tr_ctorMode) -> &Option<bool> {
//|         return optional_args_[mode].sequential_download_;
        return &self.optional_args_[mode.0 as usize].sequential_download_;
//|     }
    }
}
//|
//|     constexpr void set_sequential_download(tr_ctorMode const mode, bool const seq) noexcept
//|     {
impl tr_ctor {
    pub fn set_sequential_download(&mut self, mode: tr_ctorMode, seq: bool) {
//|         optional_args_[mode].sequential_download_ = seq;
        self.optional_args_[mode.0 as usize].sequential_download_ = Some(seq);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& sequential_download_from_piece(tr_ctorMode const mode) const noexcept
//|     {
impl tr_ctor {
    pub fn sequential_download_from_piece(&self, mode: tr_ctorMode) -> &Option<tr_piece_index_t> {
//|         return optional_args_[mode].sequential_download_from_piece_;
        return &self.optional_args_[mode.0 as usize].sequential_download_from_piece_;
//|     }
    }
}
//|
//|     constexpr void set_sequential_download_from_piece(tr_ctorMode const mode, tr_piece_index_t const piece) noexcept
//|     {
impl tr_ctor {
    pub fn set_sequential_download_from_piece(&mut self, mode: tr_ctorMode, piece: tr_piece_index_t) {
//|         optional_args_[mode].sequential_download_from_piece_ = piece;
        self.optional_args_[mode.0 as usize].sequential_download_from_piece_ = Some(piece);
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     struct OptionalArgs
//|     {
//|         std::optional<bool> paused_;
// [no-equivalent: field; see struct tr_ctor__OptionalArgs below]
//|         std::optional<bool> sequential_download_;
// [no-equivalent: field; see struct tr_ctor__OptionalArgs below]
//|         std::optional<tr_piece_index_t> sequential_download_from_piece_;
// [no-equivalent: field; see struct tr_ctor__OptionalArgs below]
//|         std::optional<uint16_t> peer_limit_;
// [no-equivalent: field; see struct tr_ctor__OptionalArgs below]
//|         std::string download_dir_;
// [no-equivalent: field; see struct tr_ctor__OptionalArgs below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
struct tr_ctor__OptionalArgs {
    paused_: Option<bool>,
    sequential_download_: Option<bool>,
    sequential_download_from_piece_: Option<tr_piece_index_t>,
    peer_limit_: Option<u16>,
    download_dir_: Vec<u8>,
    // [deviation: torrent_ctor.101]
    download_dir_c_: CStrTemp,
}
impl tr_ctor__OptionalArgs {
    pub fn new() -> Self {
        Self {
            paused_: None,
            sequential_download_: None,
            sequential_download_from_piece_: None,
            peer_limit_: None,
            download_dir_: Vec::new(),
            // [deviation: torrent_ctor.101]
            download_dir_c_: c_str(b""),
        }
    }
}
impl Default for tr_ctor__OptionalArgs {
    fn default() -> Self {
        Self::new()
    }
}
//|
//|     tr_torrent_metainfo metainfo_ = {};
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     std::array<OptionalArgs, 2> optional_args_{};
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     tr_torrent::VerifyDoneCallback verify_done_callback_;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     tr_torrent::labels_t labels_;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     std::vector<tr_file_index_t> wanted_;
// [no-equivalent: field; see struct tr_ctor below]
//|     std::vector<tr_file_index_t> unwanted_;
// [no-equivalent: field; see struct tr_ctor below]
//|     std::vector<tr_file_index_t> low_;
// [no-equivalent: field; see struct tr_ctor below]
//|     std::vector<tr_file_index_t> normal_;
// [no-equivalent: field; see struct tr_ctor below]
//|     std::vector<tr_file_index_t> high_;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     std::vector<char> contents_;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     std::string incomplete_dir_;
// [no-equivalent: field; see struct tr_ctor below]
//|     std::string torrent_filename_;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     tr_session* const session_;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     tr_priority_t priority_ = TR_PRI_NORMAL;
// [no-equivalent: field; see struct tr_ctor below]
//|
//|     bool should_delete_source_file_ = false;
// [no-equivalent: field; see struct tr_ctor below]
//| };
#[repr(C)]
pub struct tr_ctor {
    metainfo_: tr_torrent_metainfo,
    optional_args_: [tr_ctor__OptionalArgs; 2],
    verify_done_callback_: tr_torrent__VerifyDoneCallback,
    labels_: tr_torrent__labels_t,
    wanted_: Vec<tr_file_index_t>,
    unwanted_: Vec<tr_file_index_t>,
    low_: Vec<tr_file_index_t>,
    normal_: Vec<tr_file_index_t>,
    high_: Vec<tr_file_index_t>,
    contents_: Vec<u8>,
    incomplete_dir_: Vec<u8>,
    torrent_filename_: Vec<u8>,
    // [deviation: torrent_ctor.100]
    torrent_filename_c_: CStrTemp,
    // INVARIANT: caller contract (as upstream): the ctor is used and dropped while the session it was made for is open; nothing in the struct enforces it.
    session_: *mut tr_session,
    priority_: tr_priority_t,
    should_delete_source_file_: bool,
}
//@ upstream: libtransmission/torrent-ctor.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
use libc;
//|
//| #include "libtransmission/torrent-ctor.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/utils.h" // for tr_file_read()
use crate::utils::*;
// [deviation: torrent_ctor.104]
/// A C string argument of the public C API as a byte string; null reads as "".
/// Safe fn because every public function of this module takes its C arguments as raw pointers and trusts the caller, as upstream does.
fn c_arg_sv<'a>(p: *const c_char) -> &'a [u8] {
    // SAFETY: a non-null p is a NUL-terminated C string supplied by the caller that outlives the call, as in upstream.
    unsafe { cstr_to_sv(p) }
}
// [deviation: torrent_ctor.104]
/// A pointer plus count argument of the public C API as a slice; the count 0 reads as empty whatever the pointer.
fn c_arg_slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: p points at n valid entries that outlive the call, as the caller passes them (n == 0 never reads p).
    unsafe { slice_from_raw_parts(p, n) }
}
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| tr_ctor::tr_ctor(tr_session* const session)
//|     : session_{ session }
//| {
impl tr_ctor {
    pub fn new(session: &tr_session) -> Self {
        let mut this = Self {
            metainfo_: tr_torrent_metainfo::new(),
            optional_args_: Default::default(),
            verify_done_callback_: Default::default(),
            labels_: Vec::new(),
            wanted_: Vec::new(),
            unwanted_: Vec::new(),
            low_: Vec::new(),
            normal_: Vec::new(),
            high_: Vec::new(),
            contents_: Vec::new(),
            incomplete_dir_: Vec::new(),
            torrent_filename_: Vec::new(),
            // [deviation: torrent_ctor.100]
            torrent_filename_c_: c_str(b""),
            session_: session as *const tr_session as *mut tr_session,
            priority_: TR_PRI_NORMAL,
            should_delete_source_file_: false,
        };
//|     set_download_dir(TR_FALLBACK, session->downloadDir());
        // [deviation: torrent_ctor.104]
        // [deviation: torrent_ctor.106] BUG-13: `session` is a reference.
        this.set_download_dir(TR_FALLBACK, session.downloadDir());
//|     set_paused(TR_FALLBACK, session->shouldPauseAddedTorrents());
        this.set_paused(TR_FALLBACK, session.shouldPauseAddedTorrents());
//|     set_peer_limit(TR_FALLBACK, session->peerLimitPerTorrent());
        // [deviation: torrent_ctor.105] BUG-12 (A03-B8): a session value above 65535 is clamped, not wrapped (70000 became 4464)
        this.set_peer_limit(TR_FALLBACK, u16::try_from(session.peerLimitPerTorrent()).unwrap_or(u16::MAX));
//|     set_should_delete_source_file(session->shouldDeleteSource());
        this.set_should_delete_source_file(session.shouldDeleteSource());
//| }
        this
    }
}
//|
//| bool tr_ctor::set_metainfo_from_file(std::string_view filename, tr_error* error)
//| {
impl tr_ctor {
    pub fn set_metainfo_from_file(&mut self, filename: &[u8], mut error: Option<&mut tr_error>) -> bool {
//|     if (std::empty(filename))
//|     {
if filename.is_empty() {
//|         if (error != nullptr)
//|         {
if let Some(error) = error {
//|             error->set(EINVAL, "no filename specified"sv);
            error.set__2(libc::EINVAL, sv!("no filename specified"));
//|         }
}
//|
//|         return false;
return false;
//|     }
}
//|
//|     if (!tr_file_read(filename, contents_, error))
//|     {
if !tr_file_read(filename, &mut self.contents_, error.as_deref_mut()) {
//|         return false;
return false;
//|     }
}
//|
//|     torrent_filename_ = filename;
self.torrent_filename_ = filename.to_vec();
// [deviation: torrent_ctor.100]
self.torrent_filename_c_ = c_str(&self.torrent_filename_);
//|     auto const contents_sv = std::string_view{ std::data(contents_), std::size(contents_) };
let contents_sv: &[u8] = &self.contents_[..];
//|     return metainfo_.parse_benc(contents_sv, error);
return self.metainfo_.parse_benc(contents_sv, error);
//| }
    }
}
//|
//| bool tr_ctor::save(std::string_view filename, tr_error* error) const
//| {
impl tr_ctor {
    pub fn save(&self, filename: &[u8], error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(!std::empty(filename));
        TR_ASSERT!(!filename.is_empty());
//|
//|     if (std::empty(contents_))
//|     {
if self.contents_.is_empty() {
//|         if (error != nullptr)
//|         {
if let Some(error) = error {
//|             error->set(EINVAL, "torrent ctor has no contents to save"sv);
            error.set__2(libc::EINVAL, sv!("torrent ctor has no contents to save"));
//|         }
}
//|
//|         return false;
return false;
//|     }
}
//|
//|     return tr_file_save(filename, contents_, error);
return tr_file_save__2(filename, &self.contents_, error);
//| }
    }
}
//|
//| void tr_ctor::init_torrent_priorities(tr_torrent& tor) const
//| {
impl tr_ctor {
    pub fn init_torrent_priorities(&self, tor: &mut tr_torrent) {
//|     tor.set_file_priorities(std::data(low_), std::size(low_), TR_PRI_LOW);
        // SAFETY: the pointer and length are those of the `low_` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe { tor.set_file_priorities(self.low_.as_ptr(), self.low_.len(), TR_PRI_LOW) };
//|     tor.set_file_priorities(std::data(normal_), std::size(normal_), TR_PRI_NORMAL);
        // SAFETY: the pointer and length are those of the `normal_` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe { tor.set_file_priorities(self.normal_.as_ptr(), self.normal_.len(), TR_PRI_NORMAL) };
//|     tor.set_file_priorities(std::data(high_), std::size(high_), TR_PRI_HIGH);
        // SAFETY: the pointer and length are those of the `high_` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe { tor.set_file_priorities(self.high_.as_ptr(), self.high_.len(), TR_PRI_HIGH) };
//| }
    }
}
//|
//| void tr_ctor::init_torrent_wanted(tr_torrent& tor) const
//| {
impl tr_ctor {
    pub fn init_torrent_wanted(&self, tor: &mut tr_torrent) {
//|     tor.init_files_wanted(std::data(unwanted_), std::size(unwanted_), false);
        // SAFETY: the pointer and length are those of the `unwanted_` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe { tor.init_files_wanted(self.unwanted_.as_ptr(), self.unwanted_.len(), false) };
//|     tor.init_files_wanted(std::data(wanted_), std::size(wanted_), true);
        // SAFETY: the pointer and length are those of the `wanted_` vector (moved unsafe: the callee became `unsafe fn`, RS-18)
        unsafe { tor.init_files_wanted(self.wanted_.as_ptr(), self.wanted_.len(), true) };
//| }
    }
}
//|
//| // --- PUBLIC C API
//|
//| tr_ctor* tr_ctorNew(tr_session* session)
//| {
pub fn tr_ctorNew(session: &tr_session) -> Box<tr_ctor> {
//|     return new tr_ctor{ session };
    return Box::new(tr_ctor::new(session));
//| }
}
//|
//| void tr_ctorFree(tr_ctor* ctor)
//| {
pub fn tr_ctorFree(ctor: Box<tr_ctor>) {
//|     delete ctor;
    // [deviation: torrent_ctor.106] BUG-13: the ctor is owned, so the `delete` is the drop (a null ctor cannot exist).
    drop(ctor);
//| }
}
//|
//| bool tr_ctorSetMetainfoFromFile(tr_ctor* const ctor, char const* const filename, tr_error* const error)
//| {
pub fn tr_ctorSetMetainfoFromFile(ctor: &mut tr_ctor, filename: *const c_char, error: Option<&mut tr_error>) -> bool {
//|     return ctor->set_metainfo_from_file(std::string_view{ filename != nullptr ? filename : "" }, error);
    return ctor.set_metainfo_from_file(c_arg_sv(filename), error);
//| }
}
//|
//| bool tr_ctorSetMetainfo(tr_ctor* const ctor, char const* const metainfo, size_t len, tr_error* const error)
//| {
pub fn tr_ctorSetMetainfo(ctor: &mut tr_ctor, metainfo: *const c_char, len: usize, error: Option<&mut tr_error>) -> bool {
//|     auto const metainfo_sv = len == 0 || metainfo == nullptr ? ""sv : std::string_view{ metainfo, len };
    let metainfo_sv: &[u8] = if len == 0 || metainfo.is_null() { sv!("") } else { c_arg_slice(metainfo as *const u8, len) };
//|     return ctor->set_metainfo(metainfo_sv, error);
    return ctor.set_metainfo(metainfo_sv, error);
//| }
}
//|
//| bool tr_ctorSetMetainfoFromMagnetLink(tr_ctor* const ctor, char const* const magnet, tr_error* const error)
//| {
pub fn tr_ctorSetMetainfoFromMagnetLink(ctor: &mut tr_ctor, magnet: *const c_char, error: Option<&mut tr_error>) -> bool {
//|     auto const magnet_sv = std::string_view{ magnet != nullptr ? magnet : "" };
    let magnet_sv: &[u8] = c_arg_sv(magnet);
//|     return ctor->set_metainfo_from_magnet_link(magnet_sv, error);
    return ctor.set_metainfo_from_magnet_link(magnet_sv, error);
//| }
}
//|
//| char const* tr_ctorGetSourceFile(tr_ctor const* const ctor)
//| {
pub fn tr_ctorGetSourceFile(ctor: &tr_ctor) -> *const c_char {
//|     return ctor->torrent_filename().c_str();
    // [deviation: torrent_ctor.100]
    return ctor.torrent_filename_c_.as_ptr();
//| }
}
//|
//| void tr_ctorSetFilePriorities(
//|     tr_ctor* const ctor,
//|     tr_file_index_t const* const files,
//|     tr_file_index_t const n_files,
//|     tr_priority_t const priority)
//| {
pub fn tr_ctorSetFilePriorities(ctor: &mut tr_ctor, files: *const tr_file_index_t, n_files: tr_file_index_t, priority: tr_priority_t) {
//|     ctor->set_file_priorities(files, n_files, priority);
    ctor.set_file_priorities(c_arg_slice(files, n_files as usize), priority);
//| }
}
//|
//| void tr_ctorSetFilesWanted(tr_ctor* ctor, tr_file_index_t const* const files, tr_file_index_t const n_files, bool const wanted)
//| {
pub fn tr_ctorSetFilesWanted(ctor: &mut tr_ctor, files: *const tr_file_index_t, n_files: tr_file_index_t, wanted: bool) {
//|     ctor->set_files_wanted(files, n_files, wanted);
    ctor.set_files_wanted(c_arg_slice(files, n_files as usize), wanted);
//| }
}
//|
//| void tr_ctorSetDeleteSource(tr_ctor* const ctor, bool const delete_source)
//| {
pub fn tr_ctorSetDeleteSource(ctor: &mut tr_ctor, delete_source: bool) {
//|     ctor->set_should_delete_source_file(delete_source);
    ctor.set_should_delete_source_file(delete_source);
//| }
}
//|
//| bool tr_ctorGetDeleteSource(tr_ctor const* const ctor, bool* const setme)
//| {
pub fn tr_ctorGetDeleteSource(ctor: Option<&tr_ctor>, setme: Option<&mut bool>) -> bool {
//|     if (ctor != nullptr)
//|     {
if let Some(ctor) = ctor {
//|         if (setme != nullptr)
//|         {
if let Some(setme) = setme {
//|             *setme = ctor->should_delete_source_file();
            *setme = ctor.should_delete_source_file();
//|         }
}
//|
//|         return true;
return true;
//|     }
}
//|
//|     return false;
return false;
//| }
}
//|
//| void tr_ctorSetPaused(tr_ctor* const ctor, tr_ctorMode const mode, bool const paused)
//| {
pub fn tr_ctorSetPaused(ctor: &mut tr_ctor, mode: tr_ctorMode, paused: bool) {
//|     ctor->set_paused(mode, paused);
    ctor.set_paused(mode, paused);
//| }
}
//|
//| void tr_ctorSetPeerLimit(tr_ctor* const ctor, tr_ctorMode const mode, uint16_t const peer_limit)
//| {
pub fn tr_ctorSetPeerLimit(ctor: &mut tr_ctor, mode: tr_ctorMode, peer_limit: u16) {
//|     ctor->set_peer_limit(mode, peer_limit);
    ctor.set_peer_limit(mode, peer_limit);
//| }
}
//|
//| void tr_ctorSetDownloadDir(tr_ctor* const ctor, tr_ctorMode const mode, char const* const dir)
//| {
pub fn tr_ctorSetDownloadDir(ctor: &mut tr_ctor, mode: tr_ctorMode, dir: *const c_char) {
//|     ctor->set_download_dir(mode, std::string_view{ dir != nullptr ? dir : "" });
    ctor.set_download_dir(mode, c_arg_sv(dir));
//| }
}
//|
//| void tr_ctorSetIncompleteDir(tr_ctor* const ctor, char const* const dir)
//| {
pub fn tr_ctorSetIncompleteDir(ctor: &mut tr_ctor, dir: *const c_char) {
//|     ctor->set_incomplete_dir(std::string_view{ dir != nullptr ? dir : "" });
    ctor.set_incomplete_dir(c_arg_sv(dir));
//| }
}
//|
//| bool tr_ctorGetPeerLimit(tr_ctor const* const ctor, tr_ctorMode const mode, uint16_t* const setme)
//| {
pub fn tr_ctorGetPeerLimit(ctor: &tr_ctor, mode: tr_ctorMode, setme: Option<&mut u16>) -> bool {
//|     if (auto const val = ctor->peer_limit(mode); val)
//|     {
{ let val = ctor.peer_limit(mode); if val.is_some() {
//|         if (setme != nullptr)
//|         {
if let Some(setme) = setme {
//|             *setme = *val;
            *setme = val.unwrap();
//|         }
}
//|
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| bool tr_ctorGetPaused(tr_ctor const* const ctor, tr_ctorMode const mode, bool* const setme)
//| {
pub fn tr_ctorGetPaused(ctor: &tr_ctor, mode: tr_ctorMode, setme: Option<&mut bool>) -> bool {
//|     if (auto const val = ctor->paused(mode); val)
//|     {
{ let val = ctor.paused(mode); if val.is_some() {
//|         if (setme != nullptr)
//|         {
if let Some(setme) = setme {
//|             *setme = *val;
            *setme = val.unwrap();
//|         }
}
//|
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| bool tr_ctorGetDownloadDir(tr_ctor const* const ctor, tr_ctorMode const mode, char const** setme)
//| {
pub fn tr_ctorGetDownloadDir(ctor: &tr_ctor, mode: tr_ctorMode, setme: Option<&mut *const c_char>) -> bool {
//|     if (auto const& val = ctor->download_dir(mode); !std::empty(val))
//|     {
{ let val = ctor.download_dir(mode); if !val.is_empty() {
//|         if (setme != nullptr)
//|         {
if let Some(setme) = setme {
//|             *setme = val.c_str();
            // [deviation: torrent_ctor.101]
            *setme = ctor.optional_args_[mode.0 as usize].download_dir_c_.as_ptr();
//|         }
}
//|
//|         return true;
return true;
//|     }
} }
//|
//|     return false;
return false;
//| }
}
//|
//| tr_torrent_metainfo const* tr_ctorGetMetainfo(tr_ctor const* const ctor)
//| {
pub fn tr_ctorGetMetainfo(ctor: &tr_ctor) -> *const tr_torrent_metainfo {
//|     auto const& metainfo = ctor->metainfo();
    let metainfo = ctor.metainfo();
//|     return std::empty(metainfo.info_hash_string()) ? nullptr : &metainfo;
    return if metainfo.base.info_hash_string().empty() { std::ptr::null() } else { metainfo as *const tr_torrent_metainfo };
//| }
}

// Phase 6 (U14): tests for the slice-based setters, the null-tolerant C string arguments and the session fallbacks (no upstream counterpart).
#[cfg(test)]
mod p6_ctor_tests {
    use super::*;
    use crate::tests::test_fixtures::SessionTest;

    #[test]
    fn files_wanted_and_priorities_copy_the_slice() {
        crate::shim::gtest::run_test_f::<SessionTest>("SessionTest", "p6_ctor_files", |this| {
            let mut ctor = tr_ctor::new(this.session());
            let c = &mut ctor;
            let files: [tr_file_index_t; 3] = [4, 1, 9];
            tr_ctorSetFilesWanted(c, files.as_ptr(), 3, true);
            tr_ctorSetFilesWanted(c, files.as_ptr(), 2, false);
            assert_eq!(c.wanted_, vec![4, 1, 9]);
            assert_eq!(c.unwanted_, vec![4, 1]);
            tr_ctorSetFilePriorities(c, files.as_ptr(), 1, TR_PRI_LOW);
            tr_ctorSetFilePriorities(c, files.as_ptr(), 2, TR_PRI_HIGH);
            tr_ctorSetFilePriorities(c, files.as_ptr(), 3, TR_PRI_NORMAL);
            assert_eq!(c.low_, vec![4]);
            assert_eq!(c.high_, vec![4, 1]);
            assert_eq!(c.normal_, vec![4, 1, 9]);
            // a zero count never reads the pointer and clears the list
            tr_ctorSetFilesWanted(c, std::ptr::null(), 0, true);
            tr_ctorSetFilePriorities(c, std::ptr::null(), 0, TR_PRI_HIGH);
            assert!(c.wanted_.is_empty());
            assert!(c.high_.is_empty());
            // the safe slice API does the same
            c.set_files_wanted(&files[1..], false);
            assert_eq!(c.unwanted_, vec![1, 9]);
        });
    }

    #[test]
    fn null_c_strings_read_as_empty_and_fallbacks_come_from_the_session() {
        crate::shim::gtest::run_test_f::<SessionTest>("SessionTest", "p6_ctor_strings", |this| {
            let mut ctor = tr_ctor::new(this.session());
            let c = &mut ctor;
            // SAFETY: session_ is the live session created in SetUp().
            let session = unsafe { &*this.session_ };
            assert_eq!(c.download_dir(TR_FALLBACK), session.downloadDir());
            assert_eq!(c.paused(TR_FALLBACK), Some(session.shouldPauseAddedTorrents()));
            assert_eq!(c.peer_limit(TR_FALLBACK), Some(session.peerLimitPerTorrent() as u16));
            assert_eq!(c.should_delete_source_file(), session.shouldDeleteSource());

            tr_ctorSetDownloadDir(c, TR_FORCE, std::ptr::null());
            assert_eq!(c.download_dir(TR_FORCE), &Vec::<u8>::new());
            tr_ctorSetDownloadDir(c, TR_FORCE, c"/some/dir".as_ptr());
            assert_eq!(c.download_dir(TR_FORCE), b"/some/dir");
            tr_ctorSetIncompleteDir(c, c"/inc".as_ptr());
            assert_eq!(c.incomplete_dir(), b"/inc");
            tr_ctorSetIncompleteDir(c, std::ptr::null());
            assert!(c.incomplete_dir().is_empty());

            // null / empty metainfo and magnet are parse errors, not crashes
            assert!(!tr_ctorSetMetainfo(c, std::ptr::null(), 5, None));
            assert!(!tr_ctorSetMetainfo(c, c"x".as_ptr(), 0, None));
            assert!(!tr_ctorSetMetainfoFromMagnetLink(c, std::ptr::null(), None));
            assert!(!tr_ctorSetMetainfoFromFile(c, std::ptr::null(), None));
        });
    }
}
