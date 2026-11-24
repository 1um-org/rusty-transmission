use crate::*;
//@ upstream: libtransmission/torrent-magnet.h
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
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <deque>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <small/vector.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| // defined by BEP #9
//| inline constexpr auto MetadataPieceSize = 1024 * 16;
pub const MetadataPieceSize: i32 = 1024 * 16;
// [deviation: torrent_magnet.109] named upper bound on the metadata_size an untrusted peer may announce (BUG-27)
pub const MaxMetadataSize: i64 = 64 * 1024 * 1024;
//|
//| using tr_metadata_piece = small::max_size_vector<std::byte, MetadataPieceSize>;
// [deviation: torrent_magnet.001]
pub type tr_metadata_piece = Vec<u8>;
//|
//| class tr_metadata_download
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_metadata_download(std::string_view log_name, int64_t size);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static constexpr auto is_valid_metadata_size(int64_t const size) noexcept
//|     {
impl tr_metadata_download {
    pub fn is_valid_metadata_size(size: i64) -> bool {
//|         return size > 0;
        return size > 0 && size <= MaxMetadataSize; // [deviation: torrent_magnet.109]
//|     }
    }
}
//|
//|     bool set_metadata_piece(int64_t piece, void const* data, size_t len);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::optional<int64_t> get_next_metadata_request(time_t now) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] double get_metadata_percent() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr auto const& get_metadata() const noexcept
//|     {
impl tr_metadata_download {
    pub fn get_metadata(&self) -> &Vec<u8> {
//|         return metadata_;
        return &self.metadata_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 std::string_view log_name() const noexcept
//|     {
impl tr_metadata_download {
    pub fn log_name(&self) -> &[u8] {
//|         return log_name_;
        return &self.log_name_;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     struct metadata_node
//|     {
//|         time_t requested_at = {};
// [no-equivalent: field; see struct tr_metadata_download__metadata_node below]
//|         int64_t piece = {};
// [no-equivalent: field; see struct tr_metadata_download__metadata_node below]
//|     };
#[derive(Clone, Copy, Debug)]
pub struct tr_metadata_download__metadata_node {
    pub requested_at: i64,
    pub piece: i64,
}
impl Default for tr_metadata_download__metadata_node {
    fn default() -> Self {
        Self::new()
    }
}
impl tr_metadata_download__metadata_node {
    pub fn new() -> Self {
        Self { requested_at: 0, piece: 0 }
    }
}
//|
//|     [[nodiscard]] constexpr size_t get_piece_length(int64_t const piece) const noexcept
//|     {
impl tr_metadata_download {
    fn get_piece_length(&self, piece: i64) -> usize {
//|         return piece + 1 == piece_count_ ? // last piece
//|             std::size(metadata_) - (piece * MetadataPieceSize) :
//|             MetadataPieceSize;
        return if piece + 1 == self.piece_count_ {
            (self.metadata_.len() as u64).wrapping_sub((piece * (MetadataPieceSize as i64)) as u64) as usize
        } else {
            MetadataPieceSize as usize
        };
//|     }
    }
}
//|
//|     void create_all_needed(int64_t n_pieces) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     std::vector<char> metadata_;
// [no-equivalent: field; see struct tr_metadata_download below]
//|     std::deque<metadata_node> pieces_needed_;
// [no-equivalent: field; see struct tr_metadata_download below]
//|     int64_t piece_count_ = {};
// [no-equivalent: field; see struct tr_metadata_download below]
//|
//|     std::string log_name_;
// [no-equivalent: field; see struct tr_metadata_download below]
//| };
#[derive(Clone, Debug)]
pub struct tr_metadata_download {
    metadata_: Vec<u8>,
    pieces_needed_: std::collections::VecDeque<tr_metadata_download__metadata_node>,
    piece_count_: i64,
    log_name_: Vec<u8>,
}

//@ upstream: libtransmission/torrent-magnet.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C/C++ standard library]
//| #include <cstdlib>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime>
// [no-equivalent: #include of C/C++ standard library]
//| #include <fstream>
// [no-equivalent: #include of C++ standard library]
use std::os::unix::ffi::OsStrExt;
//| #include <ios>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::move
// [no-equivalent: #include of C++ standard library]
use std::ffi::{c_char, c_void};
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/crypto-utils.h" // for tr_sha1()
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/quark.h"
use crate::quark::*;
//| #include "libtransmission/torrent-magnet.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/torrent-metainfo.h"
use crate::torrent_metainfo::*;
//| #include "libtransmission/torrent.h"
use crate::torrent::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/utils.h"
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
use crate::session::*;
//|
//| #define tr_logAddDebugMagnet(magnet, msg) tr_logAddDebug(msg, (magnet)->log_name())
macro_rules! tr_logAddDebugMagnet {
    ($magnet:expr, $msg:expr) => {
        tr_logAddDebug!($msg, ($magnet).log_name())
    };
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| // don't ask for the same metadata piece more than this often
//| auto constexpr MinRepeatIntervalSecs = time_t{ 3 };
const MinRepeatIntervalSecs: i64 = 3;
//|
//| [[nodiscard]] int64_t div_ceil(int64_t numerator, int64_t denominator)
//| {
fn div_ceil(numerator: i64, denominator: i64) -> i64 {
//|     auto const [quot, rem] = std::lldiv(numerator, denominator);
    // [deviation: torrent_magnet.102]
    let (quot, rem) = (numerator / denominator, numerator % denominator);
//|     return quot + (rem == 0 ? 0 : 1);
    return quot + (if rem == 0 { 0 } else { 1 });
//| }
}
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| void tr_metadata_download::create_all_needed(int64_t n_pieces) noexcept
//| {
impl tr_metadata_download {
    fn create_all_needed(&mut self, n_pieces: i64) {
//|     pieces_needed_.clear();
        self.pieces_needed_.clear();
//|     pieces_needed_.resize(n_pieces);
        self.pieces_needed_.resize_with(n_pieces as usize, Default::default);
//|
//|     for (int64_t i = 0; i < n_pieces; ++i)
//|     {
        { let mut i: i64 = 0; while i < n_pieces {
//|         pieces_needed_[i].piece = i;
            self.pieces_needed_[i as usize].piece = i;
//|     }
            i += 1; } }
//| }
    }
}
//|
//| tr_metadata_download::tr_metadata_download(std::string_view log_name, int64_t const size)
//|     : log_name_{ std::string{ log_name } }
//| {
impl tr_metadata_download {
    pub fn new(log_name: &[u8], size: i64) -> Self {
        let mut this = Self {
            metadata_: Vec::new(),
            pieces_needed_: std::collections::VecDeque::new(),
            piece_count_: 0,
            log_name_: log_name.to_vec(),
        };
//|     TR_ASSERT(is_valid_metadata_size(size));
        TR_ASSERT!(Self::is_valid_metadata_size(size));
//|
//|     auto const n = div_ceil(size, MetadataPieceSize);
        let n = div_ceil(size, MetadataPieceSize as i64);
//|     tr_logAddDebugMagnet(this, fmt::format("metadata is {} bytes in {} pieces", size, n));
// [deviation: torrent_magnet.002]
        tr_logAddDebugMagnet!(this, bformat!("metadata is {} bytes in {} pieces", size, n));
//|
//|     piece_count_ = n;
        this.piece_count_ = n;
//|     metadata_.resize(size);
        this.metadata_.resize(size as usize, 0);
//|     create_all_needed(n);
        this.create_all_needed(n);
        this
//| }
    }
}
//|
//| void tr_torrent::maybe_start_metadata_transfer(int64_t const size) noexcept
//| {
impl tr_torrent {
    pub fn maybe_start_metadata_transfer(&mut self, size: i64) {
//|     if (has_metainfo() || metadata_download_)
//|     {
        if self.has_metainfo() || self.metadata_download_.is_some() {
//|         return;
            return;
//|     }
        }
//|
//|     if (!tr_metadata_download::is_valid_metadata_size(size))
//|     {
        if !tr_metadata_download::is_valid_metadata_size(size) {
//|         TR_ASSERT(false);
            TR_ASSERT!(false);
//|         return;
            return;
//|     }
        }
//|
//|     metadata_download_ = std::make_unique<tr_metadata_download>(name(), size);
        self.metadata_download_ = Some(Box::new(tr_metadata_download::new(self.name(), size)));
//| }
    }
}
//|
//| [[nodiscard]] std::optional<tr_metadata_piece> tr_torrent::get_metadata_piece(int64_t const piece) const
//| {
impl tr_torrent {
    pub fn get_metadata_piece(&self, piece: i64) -> Option<tr_metadata_piece> {
//|     TR_ASSERT(piece >= 0);
        TR_ASSERT!(piece >= 0);
//|
//|     if (!has_metainfo())
//|     {
        if !self.has_metainfo() {
//|         return {};
            return None;
//|     }
        }
//|
//|     auto const info_dict_size = this->info_dict_size();
        let info_dict_size = self.info_dict_size();
//|     TR_ASSERT(info_dict_size > 0);
        TR_ASSERT!(info_dict_size > 0);
//|     if (auto const n_pieces = std::max(int64_t{ 1 }, div_ceil(info_dict_size, MetadataPieceSize));
//|         piece < 0 || piece >= n_pieces)
//|     {
        { let n_pieces = std::cmp::max(1_i64, div_ceil(info_dict_size as i64, MetadataPieceSize as i64));
        if piece < 0 || piece >= n_pieces {
//|         return {};
            return None;
//|     }
        } }
//|
//|     auto in = std::ifstream{ torrent_file(), std::ios_base::in | std::ios_base::binary };
// [deviation: torrent_magnet.003]
        let Ok(mut r#in) = std::fs::File::open(std::ffi::OsStr::from_bytes(&self.torrent_file())) else { return None; };
//|     if (!in.is_open())
//|     {
// [no-equivalent: stream open failure is the let-else above]
//|         return {};
// [no-equivalent: stream open failure is the let-else above]
//|     }
// [no-equivalent: stream open failure is the let-else above]
//|     auto const offset_in_info_dict = piece * MetadataPieceSize;
        let offset_in_info_dict = piece * (MetadataPieceSize as i64);
//|     if (auto const offset_in_file = info_dict_offset() + offset_in_info_dict; !in.seekg(offset_in_file))
//|     {
        { let offset_in_file = self.info_dict_offset().wrapping_add(offset_in_info_dict as u64);
        if std::io::Seek::seek(&mut r#in, std::io::SeekFrom::Start(offset_in_file)).is_err() {
//|         return {};
            return None;
//|     }
        } }
//|
//|     auto const piece_len = static_cast<size_t>(offset_in_info_dict + MetadataPieceSize) <= info_dict_size ?
//|         MetadataPieceSize :
//|         info_dict_size - offset_in_info_dict;
        let piece_len: u64 = if ((offset_in_info_dict + (MetadataPieceSize as i64)) as u64) <= info_dict_size {
            MetadataPieceSize as u64
        } else {
            info_dict_size.wrapping_sub(offset_in_info_dict as u64)
        };
//|     if (auto ret = tr_metadata_piece(piece_len); in.read(reinterpret_cast<char*>(std::data(ret)), std::size(ret)))
//|     {
// [deviation: torrent_magnet.004]
        { let mut ret: tr_metadata_piece = vec![0u8; piece_len as usize]; if std::io::Read::read_exact(&mut r#in, &mut ret).is_ok() {
//|         return ret;
            return Some(ret);
//|     }
        } }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| bool tr_torrent::use_metainfo_from_file(tr_torrent_metainfo const* metainfo, char const* filename_in, tr_error* error)
//| {
impl tr_torrent {
    // [deviation: torrent.590] BUG-86, RW-19b item 15b: the head only (copy the .torrent file, remove the .magnet file). Its
    // `set_metainfo(*metainfo)` and `metadata_download_.reset()` steps run in the caller tr_torrentSetMetainfoFromFile on
    // the raw pointer (`set_metainfo`, raw receiver): a completeness callback there may remove (free) the torrent, and no `&mut` of
    // it may be live (protected) across that free. `metainfo` stays with the caller, so it is not a parameter here.
    pub fn use_metainfo_from_file(&mut self, filename_in: *const c_char, error: Option<&mut tr_error>) -> bool {
//|     // add .torrent file
//|     if (!tr_sys_path_copy(filename_in, torrent_file().c_str(), error))
//|     {
        if !tr_sys_path_copy(filename_in, shim::c_str(&self.torrent_file()).as_ptr(), error) {
//|         return false;
            return false;
//|     }
        }
//|
//|     // remove .magnet file
//|     tr_sys_path_remove(magnet_file());
        tr_sys_path_remove__2(&self.magnet_file(), None);
//|
//|     // tor should keep this metainfo
//|     set_metainfo(*metainfo);
        // [deviation: torrent.590] RW-19b item 15b: runs in tr_torrentSetMetainfoFromFile (`set_metainfo`, raw pointer)
//|
//|     metadata_download_.reset();
        // [deviation: torrent.590] RW-19b item 15b: runs in tr_torrentSetMetainfoFromFile after `set_metainfo`, unless the torrent is gone
//|
//|     return true;
        return true;
//| }
    }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace set_metadata_piece_helpers
//| {
pub(crate) mod set_metadata_piece_helpers {
    use super::*;
//| tr_variant build_metainfo_except_info_dict(tr_torrent_metainfo const& tm)
//| {
pub fn build_metainfo_except_info_dict(tm: &tr_torrent_metainfo) -> tr_variant {
//|     auto top = tr_variant::Map{ 8U };
    let mut top = tr_variant__Map::new__2(8);
//|
//|     if (auto const& val = tm.comment(); !std::empty(val))
//|     {
    // the three optional text fields share one `if !empty { try_emplace }`
    let mut put_nonempty = |key, val: &[u8]| {
        if !val.is_empty() {
            top.try_emplace(key, val);
        }
    };
    put_nonempty(TR_KEY_comment, tm.comment().as_slice());
//|         top.try_emplace(TR_KEY_comment, val);
        // [deviation: torrent_magnet.103]
//|     }
//|
//|     if (auto const& val = tm.source(); !std::empty(val))
//|     {
    put_nonempty(TR_KEY_source, tm.source().as_slice());
//|         top.try_emplace(TR_KEY_source, val);
        // [deviation: torrent_magnet.103]
//|     }
//|
//|     if (auto const& val = tm.creator(); !std::empty(val))
//|     {
    put_nonempty(TR_KEY_created_by, tm.creator().as_slice());
//|         top.try_emplace(TR_KEY_created_by, val);
        // [deviation: torrent_magnet.103]
//|     }
//|
//|     if (auto const val = tm.date_created(); val != 0)
//|     {
    { let val = *tm.date_created(); if val != 0 {
//|         top.try_emplace(TR_KEY_creation_date, val);
        top.try_emplace(TR_KEY_creation_date, val);
//|     }
    } }
//|
//|     if (auto const& announce_list = tm.announce_list(); !std::empty(announce_list))
//|     {
    { let announce_list = tm.base.announce_list__2(); if !announce_list.empty() {
//|         announce_list.add_to_map(top);
        announce_list.add_to_map(&mut top);
//|     }
    } }
//|
//|     if (auto const n_webseeds = tm.webseed_count(); n_webseeds > 0U)
//|     {
    { let n_webseeds = tm.base.webseed_count(); if n_webseeds > 0 {
//|         auto webseed_vec = tr_variant::Vector{};
// [upstream-bug: UB-torrent_magnet-001]
        let mut webseed_vec: tr_variant__Vector = Vec::new();
//|         webseed_vec.reserve(n_webseeds);
        webseed_vec.reserve(n_webseeds);
//|         for (size_t i = 0U; i < n_webseeds; ++i)
//|         {
        { let mut i: usize = 0; while i < n_webseeds {
//|             webseed_vec.emplace_back(tm.webseed(i));
            webseed_vec.push(tr_variant::new__2(tm.base.webseed(i).clone()));
//|         }
            i += 1; } }
        // [deviation: torrent_magnet.108] [p6-fix: UB-torrent_magnet-001] keep the webseeds in the saved metainfo as url-list (upstream builds the list and drops it)
        top.try_emplace(TR_KEY_url_list, tr_variant::new__2(webseed_vec));
//|     }
    } }
//|
//|     return tr_variant{ std::move(top) };
    return tr_variant::new__2(top);
//| }
}
//| } // namespace set_metadata_piece_helpers
}
//| } // namespace
// [no-equivalent: namespace flattened]
//|
//| [[nodiscard]] bool tr_torrent::use_new_metainfo(tr_error* error)
//| {
impl tr_torrent {
    // [deviation: torrent_magnet.106]
    // [deviation: torrent.590] BUG-86, RW-19b item 15: the head only (checksum, parse, save the .torrent file, remove the
    // .magnet file); it returns the metainfo (None = upstream's `false`). Its `set_metainfo(metainfo)` step runs in the
    // caller on_have_all_metainfo on the raw pointer (`set_metainfo`, raw receiver), for the reason given at use_metainfo_from_file.
    pub fn use_new_metainfo(&mut self, mut error: Option<&mut tr_error>) -> Option<tr_torrent_metainfo> {
//|     using namespace set_metadata_piece_helpers;
// [no-equivalent: using-directive]
//|
//|     auto const& m = metadata_download_;
    let m = &self.metadata_download_;
//|     TR_ASSERT(m);
    TR_ASSERT!(m.is_some());
//|
//|     // test the info_dict checksum
//|     if (tr_sha1::digest(m->get_metadata()) != info_hash())
//|     {
    if tr_sha1::digest((m.as_ref().unwrap().get_metadata().as_slice(),)) != *self.info_hash() {
//|         return false;
        return None;
//|     }
    }
//|
//|     // checksum passed; now try to parse it as benc
//|     auto serde = tr_variant_serde::benc().inplace();
    let mut serde = tr_variant_serde::benc();
    serde.inplace();
//|     auto info_dict_v = serde.parse(m->get_metadata());
    let mut info_dict_v = serde.parse(m.as_ref().unwrap().get_metadata());
//|     if (!info_dict_v)
//|     {
    if info_dict_v.is_none() {
//|         if (error != nullptr)
//|         {
        if error.is_some() {
//|             *error = std::move(serde.error_);
            *error.as_deref_mut().unwrap() = std::mem::take(&mut serde.error_);
//|             serde.error_ = {};
            serde.error_ = tr_error::new();
//|         }
        }
//|
//|         return false;
        return None;
//|     }
    }
//|
//|     // yay we have an info dict. Let's make a torrent file
//|     auto top_var = build_metainfo_except_info_dict(metainfo());
    let mut top_var = set_metadata_piece_helpers::build_metainfo_except_info_dict(self.metainfo());
//|     tr_variantMergeDicts(tr_variantDictAddDict(&top_var, TR_KEY_info, 0), &*info_dict_v);
    // SAFETY: tr_variantDictAddDict returns the dict entry it just added to top_var, which is alive for this call
    tr_variantMergeDicts(unsafe { &mut *tr_variantDictAddDict(Some(&mut top_var), TR_KEY_info, 0) }, info_dict_v.as_ref().unwrap());
//|     auto const benc = serde.to_string(top_var);
    let benc = serde.to_string(&top_var);
//|
//|     // does this synthetic torrent file parse?
//|     auto metainfo = tr_torrent_metainfo{};
    let mut metainfo = tr_torrent_metainfo::new();
//|     if (!metainfo.parse_benc(benc))
//|     {
    if !metainfo.parse_benc(&benc, None) {
//|         return false;
        return None;
//|     }
    }
//|
//|     // save it
//|     if (!tr_file_save(torrent_file(), benc, error))
//|     {
    if !tr_file_save(&self.torrent_file(), &benc, error) {
//|         return false;
        return None;
//|     }
    }
//|
//|     // remove .magnet file
//|     tr_sys_path_remove(magnet_file());
    tr_sys_path_remove__2(&self.magnet_file(), None);
//|
//|     // tor should keep this metainfo
//|     set_metainfo(metainfo);
    // [deviation: torrent.590] RW-19b item 15: runs in on_have_all_metainfo (`set_metainfo`, raw pointer)
//|
//|     return true;
    return Some(metainfo);
//| }
    }
}
//|
//| void tr_torrent::on_have_all_metainfo()
//| {
impl tr_torrent {
    // [deviation: torrent.590] RW-19b item 15: raw receiver: the completion may remove (free) the torrent (a completeness
    // callback inside `set_metainfo`), so no `&mut tr_torrent` is held (protected) across it; the caller is the queued
    // closure of set_metadata_piece_slice
    /// # Safety
    /// `this` must be a live torrent registered in its session, with no reference to it live; the caller is on the
    /// session thread, as upstream.
    // SAFETY: the caller upholds the `# Safety` contract above
    pub unsafe fn on_have_all_metainfo(this: *mut tr_torrent) {
    // SAFETY: this is live and unreferenced (contract); every `(*this)` step is a reborrow that ends with its statement,
    // `set_metainfo` gets the raw pointer with no reference live, and nothing reads the torrent after it reports it gone
    unsafe {
//|     auto& m = metadata_download_;
// [no-equivalent: local reference alias; (*this).metadata_download_ is used at each use]
//|     if (!m)
//|     {
    if (*this).metadata_download_.is_none() {
//|         return;
        return;
//|     }
    }
//|
//|     if (auto error = tr_error{}; !use_new_metainfo(&error)) /* drat. */
//|     {
    { let mut error = tr_error::new(); let ok = match (*this).use_new_metainfo(Some(&mut error)) {
        // [deviation: torrent.590] RW-19b item 15: the `set_metainfo(metainfo)` step of use_new_metainfo, on the raw pointer;
        // BUG-86: true = a completeness callback removed (freed) the torrent: touch nothing
        Some(metainfo) => { if tr_torrent::set_metainfo(this, metainfo) { return; } true }
        None => false,
    };
    if !ok {
//|         auto msg = std::string_view{ error && !std::empty(error.message()) ? error.message() : "unknown error" };
        let mut msg: &[u8] = if error.operator_bool() && !error.message().is_empty() { error.message() } else { b"unknown error" };
//|         tr_logAddWarnTor(
//|             this,
//|             fmt::format("Couldn't parse magnet metainfo: '{error}'. Redownloading metadata", fmt::arg("error", msg)));
// [deviation: torrent_magnet.005]
        tr_logAddWarnTor!((*this), shim::fmt_runtime(b"Couldn't parse magnet metainfo: '{error}'. Redownloading metadata", &[("error", &shim::B(msg))]));
//|     }
    } }
//|
//|     m.reset();
    (*this).metadata_download_ = None;
    }
//| }
    }
}
//|
//| bool tr_metadata_download::set_metadata_piece(int64_t const piece, void const* const data, size_t const len)
//| {
impl tr_metadata_download {
    // [deviation: torrent_magnet.110] BUG-55c: `data: &[u8]` replaces `void const* data, size_t len` (len = data.len())
    pub fn set_metadata_piece(&mut self, piece: i64, data: &[u8]) -> bool {
        let len = data.len();
//|     TR_ASSERT(data != nullptr);
// [no-equivalent: a slice is never null]
//|
//|     // sanity test: is `piece` in range?
//|     if (piece < 0 || piece >= piece_count_)
//|     {
        if piece < 0 || piece >= self.piece_count_ {
//|         return false;
            return false;
//|     }
        }
//|
//|     // sanity test: is `len` the right size?
//|     if (get_piece_length(piece) != len)
//|     {
        if self.get_piece_length(piece) != len {
//|         return false;
            return false;
//|     }
        }
//|
//|     // do we need this piece?
//|     auto& needed = pieces_needed_;
// [no-equivalent: local reference alias; self.pieces_needed_ is used at each use]
//|     auto const iter = std::find_if(
//|         std::begin(needed),
//|         std::end(needed),
//|         [piece](auto const& item) { return item.piece == piece; });
    let iter = self.pieces_needed_.iter().position(|item| item.piece == piece);
//|     if (iter == std::end(needed))
//|     {
    if iter.is_none() {
//|         return false;
        return false;
//|     }
    }
//|
//|     auto const offset = piece * MetadataPieceSize;
    let offset = piece * (MetadataPieceSize as i64);
//|     std::copy_n(reinterpret_cast<char const*>(data), len, std::begin(metadata_) + offset);
    self.metadata_[offset as usize..offset as usize + len].copy_from_slice(data);
//|
//|     needed.erase(iter);
    self.pieces_needed_.remove(iter.unwrap());
//|     tr_logAddDebugMagnet(this, fmt::format("saving metainfo piece {}... {} remain", piece, std::size(needed)));
// [deviation: torrent_magnet.006]
    tr_logAddDebugMagnet!(self, bformat!("saving metainfo piece {}... {} remain", piece, self.pieces_needed_.len()));
//|
//|     return std::empty(needed);
    return self.pieces_needed_.is_empty();
//| }
    }
}
//|
//| void tr_torrent::set_metadata_piece(int64_t const piece, void const* const data, size_t const len)
//| {
impl tr_torrent {
    // [deviation: torrent_magnet.110] BUG-55c: slice form; the ptr+len form below is a thin wrapper kept only for
    // peer_msgs.rs (held by another track), to be removed with its caller
    pub fn set_metadata_piece_slice(&mut self, piece: i64, data: &[u8]) {
        let len = data.len();
//|     TR_ASSERT(data != nullptr);
// [no-equivalent: a slice is never null]
//|
//|     tr_logAddDebugTor(this, fmt::format("got metadata piece {} of {} bytes", piece, len));
// [deviation: torrent_magnet.007]
        tr_logAddDebugTor!(self, bformat!("got metadata piece {} of {} bytes", piece, len));
//|
//|     if (auto& m = metadata_download_; m && m->set_metadata_piece(piece, data, len))
//|     {
    { let m = &mut self.metadata_download_; if m.is_some() && m.as_mut().unwrap().set_metadata_piece(piece, data) {
//|         tr_logAddDebugTor(this, fmt::format("we now have all the metainfo!"));
// [deviation: torrent_magnet.008]
        tr_logAddDebugTor!(self, bformat!("we now have all the metainfo!"));
//|
//|         // Why queue this invocation in session thread:
//|         // https://github.com/transmission/transmission/pull/6383#discussion_r1429202253
//|         session->queue_session_thread(
//|             [s = session, id = id()]
//|             {
        // the session outlives the closures its thread runs (upstream contract); s is only dereferenced there
        let s = SessionPtr::new(self.session);
        let id = self.id();
        // [deviation: torrent_magnet.107]
        // SAFETY: self.session is the live session this torrent is registered with, as upstream requires for session->queue_session_thread
        unsafe { tr_session::queue_session_thread(self.session, move || {
//|                 if (auto* tor = s->torrents().get(id); tor != nullptr)
//|                 {
            // SAFETY: the session thread runs this closure while the session that s points to is alive; place access to the
            // table (C6: a shared retag of `torrents_` only, not a write retag of the whole session)
            let tor = unsafe { (*s.get()).torrents_.get(id) };
            if !tor.is_null() {
//|                     tor->on_have_all_metainfo();
                // SAFETY: tor is the live torrent registered under id, checked non-null above; no reference to it is live
                unsafe { tr_torrent::on_have_all_metainfo(tor) };
//|                 }
            }
//|             });
        }) };
//|     }
    } }
//| }
    }

    /// Thin ptr+len wrapper over [`Self::set_metadata_piece_slice`] for peer_msgs.rs; `len` bytes at `data` must be readable.
    pub fn set_metadata_piece(&mut self, piece: i64, data: *const c_void, len: usize) {
        TR_ASSERT!(!data.is_null());
        // SAFETY: the caller passes data pointing to len readable bytes (peer_msgs.rs: a sub-range of its message buffer)
        let src = unsafe { shim::slice_from_raw_parts(data as *const u8, len) };
        self.set_metadata_piece_slice(piece, src);
    }
}
//|
//| // ---
//|
//| [[nodiscard]] std::optional<int64_t> tr_metadata_download::get_next_metadata_request(time_t const now) noexcept
//| {
impl tr_metadata_download {
    pub fn get_next_metadata_request(&mut self, now: i64) -> Option<i64> {
//|     auto& needed = pieces_needed_;
// [no-equivalent: local reference alias; self.pieces_needed_ is used at each use]
//|     if (std::empty(needed) || needed.front().requested_at + MinRepeatIntervalSecs >= now)
//|     {
    if self.pieces_needed_.is_empty() || self.pieces_needed_.front().unwrap().requested_at + MinRepeatIntervalSecs >= now {
//|         return {};
        return None;
//|     }
    }
//|
//|     auto req = needed.front();
    let mut req = *self.pieces_needed_.front().unwrap();
//|     needed.pop_front();
    self.pieces_needed_.pop_front();
//|     req.requested_at = now;
    req.requested_at = now;
//|     needed.push_back(req);
    self.pieces_needed_.push_back(req);
//|     tr_logAddDebugMagnet(this, fmt::format("next piece to request: {}", req.piece));
// [deviation: torrent_magnet.009]
    tr_logAddDebugMagnet!(self, bformat!("next piece to request: {}", req.piece));
//|     return req.piece;
    return Some(req.piece);
//| }
    }
}
//|
//| [[nodiscard]] std::optional<int64_t> tr_torrent::get_next_metadata_request(time_t const now) noexcept
//| {
impl tr_torrent {
    pub fn get_next_metadata_request(&mut self, now: i64) -> Option<i64> {
//|     if (auto& m = metadata_download_; m)
//|     {
    { let m = &mut self.metadata_download_; if m.is_some() {
//|         return m->get_next_metadata_request(now);
        return m.as_mut().unwrap().get_next_metadata_request(now);
//|     }
    } }
//|
//|     return {};
    return None;
//| }
    }
}
//|
//| [[nodiscard]] double tr_metadata_download::get_metadata_percent() const noexcept
//| {
impl tr_metadata_download {
    pub fn get_metadata_percent(&self) -> f64 {
//|     if (auto const n = piece_count_; n != 0)
//|     {
    { let n = self.piece_count_; if n != 0 {
//|         return (n - std::size(pieces_needed_)) / static_cast<double>(n);
        return ((n as u64).wrapping_sub(self.pieces_needed_.len() as u64)) as f64 / (n as f64);
//|     }
    } }
//|
//|     return 0.0;
    return 0.0;
//| }
    }
}
//|
//| [[nodiscard]] double tr_torrent::get_metadata_percent() const noexcept
//| {
impl tr_torrent {
    pub fn get_metadata_percent(&self) -> f64 {
//|     if (has_metainfo())
//|     {
    if self.has_metainfo() {
//|         return 1.0;
        return 1.0;
//|     }
    }
//|
//|     if (auto const& m = metadata_download_; m)
//|     {
    { let m = &self.metadata_download_; if m.is_some() {
//|         return m->get_metadata_percent();
        return m.as_ref().unwrap().get_metadata_percent();
//|     }
    } }
//|
//|     return 0.0;
    return 0.0;
//| }
    }
}
//|
//| // ---
//|
//| std::string tr_torrentGetMagnetLink(tr_torrent const* tor)
//| {
pub fn tr_torrentGetMagnetLink(tor: &tr_torrent) -> Vec<u8> {
//|     return tor->magnet();
    return tor.magnet();
//| }
}
//|
//| size_t tr_torrentGetMagnetLinkToBuf(tr_torrent const* tor, char* buf, size_t buflen)
//| {
/// # Safety
/// `buf` must be null or valid for writes of `buflen` bytes.
// SAFETY: the contract is the `# Safety` section above
pub unsafe fn tr_torrentGetMagnetLinkToBuf(tor: &tr_torrent, buf: *mut c_char, buflen: usize) -> usize {
//|     return tr_strv_to_buf(tr_torrentGetMagnetLink(tor), buf, buflen);
    // SAFETY: `buf` is valid for `buflen` writes by this function's own contract (moved unsafe: the callee became `unsafe fn`, RS-18)
    return unsafe { tr_strv_to_buf(&tr_torrentGetMagnetLink(tor), buf.cast::<u8>(), buflen) };
//| }
}
