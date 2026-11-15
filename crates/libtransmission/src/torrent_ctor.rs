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
    pub fn set_files_wanted(&mut self, files: *const tr_file_index_t, n_files: tr_file_index_t, wanted: bool) {
//|         auto& indices = wanted ? wanted_ : unwanted_;
        let indices = if wanted { &mut self.wanted_ } else { &mut self.unwanted_ };
//|         indices.assign(files, files + n_files);
        // SAFETY: files points at n_files entries, as the caller passes them.
        *indices = unsafe { slice_from_raw_parts(files, n_files) }.to_vec();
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
    pub fn set_file_priorities(&mut self, files: *const tr_file_index_t, n_files: tr_file_index_t, priority: tr_priority_t) {
//|         switch (priority)
//|         {
match priority {
//|         case TR_PRI_LOW:
TR_PRI_LOW => {
//|             low_.assign(files, files + n_files);
            // SAFETY: files points at n_files entries, as the caller passes them.
            self.low_ = unsafe { slice_from_raw_parts(files, n_files) }.to_vec();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         case TR_PRI_HIGH:
TR_PRI_HIGH => {
//|             high_.assign(files, files + n_files);
            // SAFETY: files points at n_files entries, as the caller passes them.
            self.high_ = unsafe { slice_from_raw_parts(files, n_files) }.to_vec();
//|             break;
// [no-equivalent: trailing break; the match arm ends the case]
}
//|
//|         default: // TR_PRI_NORMAL
_ => {
//|             normal_.assign(files, files + n_files);
            // SAFETY: files points at n_files entries, as the caller passes them.
            self.normal_ = unsafe { slice_from_raw_parts(files, n_files) }.to_vec();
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
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| tr_ctor::tr_ctor(tr_session* const session)
//|     : session_{ session }
//| {
impl tr_ctor {
    pub fn new(session: *mut tr_session) -> Self {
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
            session_: session,
            priority_: TR_PRI_NORMAL,
            should_delete_source_file_: false,
        };
//|     set_download_dir(TR_FALLBACK, session->downloadDir());
        // SAFETY: session is the live session that owns this ctor, as upstream requires.
        this.set_download_dir(TR_FALLBACK, unsafe { (*session).downloadDir() });
//|     set_paused(TR_FALLBACK, session->shouldPauseAddedTorrents());
        // SAFETY: session is the live session that owns this ctor, as upstream requires.
        this.set_paused(TR_FALLBACK, unsafe { (*session).shouldPauseAddedTorrents() });
//|     set_peer_limit(TR_FALLBACK, session->peerLimitPerTorrent());
        // SAFETY: session is the live session that owns this ctor, as upstream requires.
        this.set_peer_limit(TR_FALLBACK, unsafe { (*session).peerLimitPerTorrent() } as u16);
//|     set_should_delete_source_file(session->shouldDeleteSource());
        // SAFETY: session is the live session that owns this ctor, as upstream requires.
        this.set_should_delete_source_file(unsafe { (*session).shouldDeleteSource() });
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
        tor.set_file_priorities(self.low_.as_ptr(), self.low_.len(), TR_PRI_LOW);
//|     tor.set_file_priorities(std::data(normal_), std::size(normal_), TR_PRI_NORMAL);
        tor.set_file_priorities(self.normal_.as_ptr(), self.normal_.len(), TR_PRI_NORMAL);
//|     tor.set_file_priorities(std::data(high_), std::size(high_), TR_PRI_HIGH);
        tor.set_file_priorities(self.high_.as_ptr(), self.high_.len(), TR_PRI_HIGH);
//| }
    }
}
//|
//| void tr_ctor::init_torrent_wanted(tr_torrent& tor) const
//| {
impl tr_ctor {
    pub fn init_torrent_wanted(&self, tor: &mut tr_torrent) {
//|     tor.init_files_wanted(std::data(unwanted_), std::size(unwanted_), false);
        tor.init_files_wanted(self.unwanted_.as_ptr(), self.unwanted_.len(), false);
//|     tor.init_files_wanted(std::data(wanted_), std::size(wanted_), true);
        tor.init_files_wanted(self.wanted_.as_ptr(), self.wanted_.len(), true);
//| }
    }
}
//|
//| // --- PUBLIC C API
//|
//| tr_ctor* tr_ctorNew(tr_session* session)
//| {
pub fn tr_ctorNew(session: *mut tr_session) -> *mut tr_ctor {
//|     return new tr_ctor{ session };
    return Box::into_raw(Box::new(tr_ctor::new(session)));
//| }
}
//|
//| void tr_ctorFree(tr_ctor* ctor)
//| {
pub fn tr_ctorFree(ctor: *mut tr_ctor) {
//|     delete ctor;
    // [deviation: torrent_ctor.102]
    if !ctor.is_null() {
        // SAFETY: ctor came from tr_ctorNew and is freed once, as upstream requires.
        drop(unsafe { Box::from_raw(ctor) });
    }
//| }
}
//|
//| bool tr_ctorSetMetainfoFromFile(tr_ctor* const ctor, char const* const filename, tr_error* const error)
//| {
pub fn tr_ctorSetMetainfoFromFile(ctor: &mut tr_ctor, filename: *const c_char, error: Option<&mut tr_error>) -> bool {
//|     return ctor->set_metainfo_from_file(std::string_view{ filename != nullptr ? filename : "" }, error);
        // SAFETY: a non-null filename is a NUL-terminated C string supplied by the caller, as in upstream.
    return ctor.set_metainfo_from_file(unsafe { cstr_to_sv(if !filename.is_null() { filename } else { c"".as_ptr() }) }, error);
//| }
}
//|
//| bool tr_ctorSetMetainfo(tr_ctor* const ctor, char const* const metainfo, size_t len, tr_error* const error)
//| {
pub fn tr_ctorSetMetainfo(ctor: &mut tr_ctor, metainfo: *const c_char, len: usize, error: Option<&mut tr_error>) -> bool {
//|     auto const metainfo_sv = len == 0 || metainfo == nullptr ? ""sv : std::string_view{ metainfo, len };
        // SAFETY: metainfo points at len bytes, as the caller passes them.
    let metainfo_sv: &[u8] = if len == 0 || metainfo.is_null() { sv!("") } else { unsafe { slice_from_raw_parts(metainfo as *const u8, len) } };
//|     return ctor->set_metainfo(metainfo_sv, error);
    return ctor.set_metainfo(metainfo_sv, error);
//| }
}
//|
//| bool tr_ctorSetMetainfoFromMagnetLink(tr_ctor* const ctor, char const* const magnet, tr_error* const error)
//| {
pub fn tr_ctorSetMetainfoFromMagnetLink(ctor: &mut tr_ctor, magnet: *const c_char, error: Option<&mut tr_error>) -> bool {
//|     auto const magnet_sv = std::string_view{ magnet != nullptr ? magnet : "" };
        // SAFETY: a non-null magnet is a NUL-terminated C string supplied by the caller, as in upstream.
    let magnet_sv: &[u8] = unsafe { cstr_to_sv(if !magnet.is_null() { magnet } else { c"".as_ptr() }) };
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
    ctor.set_file_priorities(files, n_files, priority);
//| }
}
//|
//| void tr_ctorSetFilesWanted(tr_ctor* ctor, tr_file_index_t const* const files, tr_file_index_t const n_files, bool const wanted)
//| {
pub fn tr_ctorSetFilesWanted(ctor: &mut tr_ctor, files: *const tr_file_index_t, n_files: tr_file_index_t, wanted: bool) {
//|     ctor->set_files_wanted(files, n_files, wanted);
    ctor.set_files_wanted(files, n_files, wanted);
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
        // SAFETY: a non-null dir is a NUL-terminated C string supplied by the caller, as in upstream.
    ctor.set_download_dir(mode, unsafe { cstr_to_sv(if !dir.is_null() { dir } else { c"".as_ptr() }) });
//| }
}
//|
//| void tr_ctorSetIncompleteDir(tr_ctor* const ctor, char const* const dir)
//| {
pub fn tr_ctorSetIncompleteDir(ctor: &mut tr_ctor, dir: *const c_char) {
//|     ctor->set_incomplete_dir(std::string_view{ dir != nullptr ? dir : "" });
        // SAFETY: a non-null dir is a NUL-terminated C string supplied by the caller, as in upstream.
    ctor.set_incomplete_dir(unsafe { cstr_to_sv(if !dir.is_null() { dir } else { c"".as_ptr() }) });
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
