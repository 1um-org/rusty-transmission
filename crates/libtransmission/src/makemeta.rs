use crate::*;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
//@ upstream: libtransmission/makemeta.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <future>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::pair
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/announce-list.h"
use crate::announce_list::*;
//| #include "libtransmission/block-info.h"
use crate::block_info::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/torrent-files.h"
use crate::torrent_files::*;
//| #include "libtransmission/tr-macros.h" // TR_CONSTEXPR20
use crate::tr_macros::*;
//|
//| class tr_metainfo_builder
//| {
//| public:
// [no-equivalent: access specifier]
//|     explicit tr_metainfo_builder(std::string_view single_file_or_parent_directory);
// [no-equivalent: declaration; definition in source section]
//|
//|     ~tr_metainfo_builder() = default;
// [no-equivalent: destructor is implicit]
//|
//|     tr_metainfo_builder(tr_metainfo_builder&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_metainfo_builder(tr_metainfo_builder const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_metainfo_builder& operator=(tr_metainfo_builder&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_metainfo_builder& operator=(tr_metainfo_builder const&) = delete;
// [no-equivalent: deleted special member]
//|
//|     // Generate piece checksums asynchronously.
//|     // - This must be done before calling `benc()` or `save()`.
//|     // - Runs in a worker thread because it can be time-consuming.
//|     // - Can be cancelled with `cancelChecksums()` and polled with `checksumStatus()`
//|     // - Resolves with a `tr_error` which is set on failure or empty on success.
//|     std::future<tr_error> make_checksums()
//|     {
impl tr_metainfo_builder {
    // [deviation: makemeta.005] the worker gets an owned ChecksumJob (inputs copied, Progress and the hash slot shared via Arc); no pointer to the builder crosses threads
    pub fn make_checksums(&mut self) -> shim::AsyncFuture<tr_error> {
        self.checksum_progress_ = Arc::new(Progress::default());
        let job = ChecksumJob {
            progress: Arc::clone(&self.checksum_progress_),
            hashes: Arc::clone(&self.piece_hashes_),
            top_: self.top_.clone(),
            files_: (0..self.file_count()).map(|i| (self.path(i).clone(), self.file_size(i))).collect(),
            total_: self.total_size(),
            block_info_: self.block_info_,
        };
        return shim::async_launch(move || match job.run() {
            Ok(()) => tr_error::new(),
            Err(error) => error,
        });
//|         return std::async(
//|             std::launch::async,
//|             [this]()
//|             {
//|                 auto error = tr_error{};
//|                 blocking_make_checksums(&error);
//|                 return error;
//|             });

//|     }
    }
}
//|
//|     // Returns the status of a `makeChecksums()` call:
//|     // The current piece being tested and the total number of pieces in the torrent.
//|     [[nodiscard]] constexpr std::pair<tr_piece_index_t, tr_piece_index_t> checksum_status() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn checksum_status(&self) -> (tr_piece_index_t, tr_piece_index_t) {
//|         return std::make_pair(checksum_piece_, block_info_.piece_count());
        return (self.checksum_progress_.piece.load(Ordering::Relaxed), self.block_info_.piece_count());
//|     }
    }
}
//|
//|     // Tell the `makeChecksums()` worker thread to cleanly exit ASAP.
//|     constexpr void cancel_checksums() noexcept
//|     {
impl tr_metainfo_builder {
    pub fn cancel_checksums(&mut self) {
//|         cancel_ = true;
        self.checksum_progress_.cancel.store(true, Ordering::Relaxed);
//|     }
    }
}
//|
//|     // generate the metainfo
//|     [[nodiscard]] std::string benc(tr_error* error = nullptr) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     // generate the metainfo and save it to a torrent file
//|     bool save(std::string_view filename, tr_error* error = nullptr) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     /// setters
//|
//|     void set_announce_list(tr_announce_list announce)
//|     {
impl tr_metainfo_builder {
    pub fn set_announce_list(&mut self, announce: tr_announce_list) {
//|         announce_ = std::move(announce);
        self.announce_ = announce;
//|     }
    }
}
//|
//|     // whether or not to include User-Agent and creation time
//|     constexpr void set_anonymize(bool anonymize) noexcept
//|     {
impl tr_metainfo_builder {
    pub fn set_anonymize(&mut self, anonymize: bool) {
//|         anonymize_ = anonymize;
        self.anonymize_ = anonymize;
//|     }
    }
}
//|
//|     void set_comment(std::string_view comment)
//|     {
impl tr_metainfo_builder {
    pub fn set_comment(&mut self, comment: &[u8]) {
//|         comment_ = comment;
        self.comment_ = comment.to_vec();
//|     }
    }
}
//|
//|     bool set_piece_size(uint32_t piece_size) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     constexpr void set_private(bool is_private) noexcept
//|     {
impl tr_metainfo_builder {
    pub fn set_private(&mut self, is_private: bool) {
//|         is_private_ = is_private;
        self.is_private_ = is_private;
//|     }
    }
}
//|
//|     void set_source(std::string_view source)
//|     {
impl tr_metainfo_builder {
    pub fn set_source(&mut self, source: &[u8]) {
//|         source_ = source;
        self.source_ = source.to_vec();
//|     }
    }
}
//|
//|     void set_webseeds(std::vector<std::string> webseeds)
//|     {
impl tr_metainfo_builder {
    pub fn set_webseeds(&mut self, webseeds: Vec<Vec<u8>>) {
//|         webseeds_ = std::move(webseeds);
        self.webseeds_ = webseeds;
//|     }
    }
}
//|
//|     /// getters
//|
//|     [[nodiscard]] constexpr auto const& announce_list() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn announce_list(&self) -> &tr_announce_list {
//|         return announce_;
        return &self.announce_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& anonymize() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn anonymize(&self) -> &bool {
//|         return anonymize_;
        return &self.anonymize_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& comment() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn comment(&self) -> &Vec<u8> {
//|         return comment_;
        return &self.comment_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto file_count() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn file_count(&self) -> tr_file_index_t {
//|         return files_.file_count();
        return self.files_.file_count();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto file_size(tr_file_index_t i) const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn file_size(&self, i: tr_file_index_t) -> u64 {
//|         return files_.file_size(i);
        return self.files_.file_size(i);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto is_private() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn is_private(&self) -> bool {
//|         return is_private_;
        return self.is_private_;
//|     }
    }
}
//|
//|     [[nodiscard]] auto name() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn name(&self) -> &[u8] {
//|         return tr_sys_path_basename(top_);
        return tr_sys_path_basename(&self.top_, None);
//|     }
    }
}
//|
//|     [[nodiscard]] auto const& path(tr_file_index_t i) const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn path(&self, i: tr_file_index_t) -> &Vec<u8> {
//|         return files_.path(i);
        return self.files_.path(i);
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto piece_size() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn piece_size(&self) -> u32 {
//|         return block_info_.piece_size();
        return self.block_info_.piece_size();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto piece_count() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn piece_count(&self) -> u32 {
//|         return block_info_.piece_count();
        return self.block_info_.piece_count();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& source() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn source(&self) -> &Vec<u8> {
//|         return source_;
        return &self.source_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& top() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn top(&self) -> &Vec<u8> {
//|         return top_;
        return &self.top_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto total_size() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn total_size(&self) -> u64 {
//|         return files_.total_size();
        return self.files_.total_size();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto const& webseeds() const noexcept
//|     {
impl tr_metainfo_builder {
    pub fn webseeds(&self) -> &Vec<Vec<u8>> {
//|         return webseeds_;
        return &self.webseeds_;
//|     }
    }
}
//|
//|     ///
//|
//|     [[nodiscard]] static uint32_t default_piece_size(uint64_t total_size) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] constexpr static bool is_legal_piece_size(uint32_t x)
//|     {
impl tr_metainfo_builder {
    pub fn is_legal_piece_size(x: u32) -> bool {
//|         // It must be a power of two and at least 16KiB
//|         auto constexpr MinSize = uint32_t{ 1024U * 16U };
        const MinSize: u32 = 1024u32.wrapping_mul(16);
//|         auto const is_power_of_two = (x & (x - 1)) == 0;
        let is_power_of_two = (x & (x.wrapping_sub(1))) == 0;
//|         return x >= MinSize && is_power_of_two;
        return x >= MinSize && is_power_of_two;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     bool blocking_make_checksums(tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//|     std::string top_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     tr_torrent_files files_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     tr_announce_list announce_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     tr_block_info block_info_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     std::vector<std::byte> piece_hashes_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     std::vector<std::string> webseeds_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|
//|     std::string comment_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     std::string source_;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|
//|     tr_piece_index_t checksum_piece_ = 0;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|
//|     bool is_private_ = false;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     bool anonymize_ = false;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//|     bool cancel_ = false;
// [no-equivalent: field; see struct tr_metainfo_builder below]
//| };
#[repr(C)]
#[derive(Debug)]
pub struct tr_metainfo_builder {
    top_: Vec<u8>,
    files_: tr_torrent_files,
    announce_: tr_announce_list,
    block_info_: tr_block_info,
    piece_hashes_: Arc<Mutex<Vec<u8>>>,
    webseeds_: Vec<Vec<u8>>,
    comment_: Vec<u8>,
    source_: Vec<u8>,
    checksum_progress_: Arc<Progress>,
    is_private_: bool,
    anonymize_: bool,
}

//@ upstream: libtransmission/makemeta.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno> // for ENOENT
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <cmath>
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // time()
// [no-equivalent: #include of C/C++ standard library]
//| #include <iterator>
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
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/block-info.h" // tr_block_info
use crate::block_info::*;
//| #include "libtransmission/crypto-utils.h"
use crate::crypto_utils::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/makemeta.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/quark.h" // TR_KEY_length, TR_KEY_a...
use crate::quark::*;
//| #include "libtransmission/session.h" // TR_NAME
use crate::session::*;
//| #include "libtransmission/torrent-files.h"
use crate::torrent_files::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h" // tr_pathbuf
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h" // for _()
use crate::utils::*;
//| #include "libtransmission/variant.h"
use crate::variant::*;
//| #include "libtransmission/version.h"
use crate::version::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| namespace find_files_helpers
//| {
mod find_files_helpers {
    use super::*;
//|
//| struct TorrentFile
//| {
//|     TorrentFile(std::string_view subpath, size_t size)
//|         : subpath_{ subpath }
//|         , lowercase_{ tr_strlower(subpath) }
//|         , size_{ size }
//|     {
impl TorrentFile {
    pub fn new(subpath: &[u8], size: usize) -> Self {
        let mut this = Self { subpath_: subpath.to_vec(), lowercase_: tr_strlower(subpath), size_: size as u64 };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] auto operator<(TorrentFile const& that) const noexcept
//|     {
impl TorrentFile {
    pub fn operator_lt(&self, that: &TorrentFile) -> bool {
//|         return lowercase_ < that.lowercase_;
        return self.lowercase_ < that.lowercase_;
//|     }
    }
}
//|
//|     std::string subpath_;
// [no-equivalent: field; see struct TorrentFile below]
//|     std::string lowercase_;
// [no-equivalent: field; see struct TorrentFile below]
//|     uint64_t size_ = 0;
// [no-equivalent: field; see struct TorrentFile below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct TorrentFile {
    pub subpath_: Vec<u8>,
    pub lowercase_: Vec<u8>,
    pub size_: u64,
}
// glue for the ordered set (R4.21): ordering is operator_lt (lowercase_) with the exact subpath_ as the tie-break (p6-fix: UB-makemeta-002), and equality is cmp() == Equal
impl PartialEq for TorrentFile {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}
impl Eq for TorrentFile {}
impl PartialOrd for TorrentFile {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for TorrentFile {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.operator_lt(other) {
            std::cmp::Ordering::Less
        } else if other.operator_lt(self) {
            std::cmp::Ordering::Greater
        } else {
            // [deviation: makemeta.301]
            // [p6-fix: UB-makemeta-002] names that differ only by case must not collide; the exact name breaks the tie
            self.subpath_.cmp(&other.subpath_)
        }
    }
}
//|
//| void walkTree(std::string_view const top, std::string_view const subpath, std::set<TorrentFile>& files)
//| {
// [deviation: makemeta.302]
// [p6-fix: BUG-36] `failed` is set when a directory cannot be listed (findFiles then returns no files)
pub fn walkTree(top: &[u8], subpath: &[u8], files: &mut BTreeSet<TorrentFile>, failed: &mut bool) {
//|     TR_ASSERT(!std::empty(top));
    TR_ASSERT!(!top.is_empty());
//|     TR_ASSERT(!std::empty(subpath));
    TR_ASSERT!(!subpath.is_empty());
//|
//|     if (std::empty(top) || std::empty(subpath))
//|     {
    if top.is_empty() || subpath.is_empty() {
//|         return;
        return;
//|     }
    }
//|
//|     auto path = tr_pathbuf{ top, '/', subpath };
    let mut path = tr_pathbuf::new__2((&top, &b'/', &subpath));
//|     tr_sys_path_native_separators(std::data(path));
    tr_sys_path_native_separators(path.data() as *mut c_char);
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto const info = tr_sys_path_get_info(path, 0, &error);
    let info = tr_sys_path_get_info(path.as_ref(), 0, Some(&mut error));
//|     if (error)
//|     {
    if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Skipping '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", path),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
        // [deviation: makemeta.001]
        tr_logAddWarn!(shim::fmt_runtime(
            __!(b"Skipping '{path}': {error} ({error_code})"),
            &[
                ("path", &shim::B(path.as_ref()) as &dyn std::fmt::Display),
                ("error", &shim::B(error.message()) as &dyn std::fmt::Display),
                ("error_code", &error.code() as &dyn std::fmt::Display),
            ]
        ));
//|     }
    }
//|     if (!info)
//|     {
    if !info.is_some() {
//|         return;
        return;
//|     }
    }
//|
//|     switch (info->type)
//|     {
    match info.as_ref().unwrap().r#type {
//|     case TR_SYS_PATH_IS_DIRECTORY:
        TR_SYS_PATH_IS_DIRECTORY => {
//|         for (auto const& name : tr_sys_dir_get_files(path))
//|         {
            // [deviation: makemeta.302]
            let names = match tr_sys_dir_get_files_checked(path.as_ref(), &mut tr_basename_is_not_dotfile) {
                Ok(names) => names,
                Err(error) => {
                    tr_logAddWarn!(shim::fmt_runtime(
                        __!(b"Skipping '{path}': {error} ({error_code})"),
                        &[
                            ("path", &shim::B(path.as_ref()) as &dyn std::fmt::Display),
                            ("error", &shim::B(error.message()) as &dyn std::fmt::Display),
                            ("error_code", &error.code() as &dyn std::fmt::Display),
                        ]
                    ));
                    *failed = true;
                    return;
                }
            };
            for name in names.iter() {
//|             if (!std::empty(subpath))
//|             {
                if !subpath.is_empty() {
//|                 walkTree(top, tr_pathbuf{ subpath, '/', name }, files);
                    let tmp = tr_pathbuf::new__2((&subpath, &b'/', name));
                    walkTree(top, tmp.as_ref(), files, failed);
//|             }
//|             else
//|             {
                } else {
//|                 walkTree(top, name, files);
                    // [upstream-bug: UB-makemeta-004]
                    walkTree(top, name, files, failed);
//|             }
                }
//|         }
            }
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|
//|     case TR_SYS_PATH_IS_FILE:
        TR_SYS_PATH_IS_FILE => {
//|         files.emplace(subpath, info->size);
            // [upstream-bug: UB-makemeta-002]
            files.insert(TorrentFile::new(subpath, info.as_ref().unwrap().size as usize));
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|
//|     default:
        _ => {
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|     }
    }
//| }
}
//|
//| } // namespace find_files_helpers
}
//|
//| tr_torrent_files findFiles(std::string_view const top, std::string_view const subpath)
//| {
fn findFiles(top: &[u8], subpath: &[u8]) -> tr_torrent_files {
//|     using namespace find_files_helpers;
// [no-equivalent: using-directive]
//|
//|     auto tmp = std::set<TorrentFile>{};
    let mut tmp: BTreeSet<find_files_helpers::TorrentFile> = BTreeSet::new();
//|     walkTree(top, subpath, tmp);
    // [deviation: makemeta.302]
    let mut failed = false;
    find_files_helpers::walkTree(top, subpath, &mut tmp, &mut failed);
    if failed {
        return tr_torrent_files::new();
    }
//|     auto files = tr_torrent_files{};
    let mut files = tr_torrent_files::new();
//|     for (auto const& file : tmp)
//|     {
    for file in tmp.iter() {
//|         files.add(file.subpath_, file.size_);
        files.add(&file.subpath_, file.size_);
//|     }
    }
//|     return files;
    return files;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_metainfo_builder::tr_metainfo_builder(std::string_view single_file_or_parent_directory)
//|     : top_{ single_file_or_parent_directory }
//| {
impl tr_metainfo_builder {
    pub fn new(single_file_or_parent_directory: &[u8]) -> Self {
        let mut this = Self {
            top_: single_file_or_parent_directory.to_vec(),
            files_: Default::default(),
            announce_: Default::default(),
            block_info_: Default::default(),
            piece_hashes_: Arc::new(Mutex::new(Vec::new())),
            webseeds_: Vec::new(),
            comment_: Vec::new(),
            source_: Vec::new(),
            checksum_progress_: Arc::new(Progress::default()),
            is_private_: false,
            anonymize_: false,
        };
//|     files_ = findFiles(tr_sys_path_dirname(top_), tr_sys_path_basename(top_));
        this.files_ = findFiles(tr_sys_path_dirname(&this.top_), tr_sys_path_basename(&this.top_, None));
//|     block_info_ = tr_block_info{ files_.total_size(), default_piece_size(files_.total_size()) };
        this.block_info_ = tr_block_info::new__2(this.files_.total_size(), tr_metainfo_builder::default_piece_size(this.files_.total_size()));
//| }
        this
    }
}
//|
//| bool tr_metainfo_builder::set_piece_size(uint32_t piece_size) noexcept
//| {
impl tr_metainfo_builder {
    pub fn set_piece_size(&mut self, piece_size: u32) -> bool {
//|     if (!is_legal_piece_size(piece_size))
//|     {
        if !tr_metainfo_builder::is_legal_piece_size(piece_size) {
//|         return false;
            return false;
//|     }
        }
//|
//|     block_info_ = tr_block_info{ files_.total_size(), piece_size };
        self.block_info_ = tr_block_info::new__2(self.files_.total_size(), piece_size);
//|     return true;
        return true;
//| }
    }
}
//|
//| bool tr_metainfo_builder::blocking_make_checksums(tr_error* error)
//| {
// [deviation: makemeta.005] shared progress of a ChecksumJob: current piece index and cancel request
#[derive(Debug, Default)]
pub struct Progress {
    piece: AtomicU32,
    cancel: AtomicBool,
}
// [deviation: makemeta.005] owned hashing job: copies of the inputs plus the shared Progress
#[derive(Debug)]
pub struct ChecksumJob {
    progress: Arc<Progress>,
    hashes: Arc<Mutex<Vec<u8>>>,
    top_: Vec<u8>,
    files_: Vec<(Vec<u8>, u64)>,
    total_: u64,
    block_info_: tr_block_info,
}
impl ChecksumJob {
    fn run(self) -> Result<(), tr_error> {
        let mut error = tr_error::new();
        let mut hashes: Vec<u8> = Vec::new();
        if !self.hash(Some(&mut error), &mut hashes) {
            return Err(error);
        }
        *self.hashes.lock().unwrap_or_else(|e| e.into_inner()) = hashes;
        Ok(())
    }
    fn total_size(&self) -> u64 {
        self.total_
    }
    fn piece_size(&self) -> u32 {
        self.block_info_.piece_size()
    }
    fn piece_count(&self) -> u32 {
        self.block_info_.piece_count()
    }
    fn file_count(&self) -> tr_file_index_t {
        self.files_.len() as tr_file_index_t
    }
    fn file_size(&self, i: tr_file_index_t) -> u64 {
        self.files_[i as usize].1
    }
    fn path(&self, i: tr_file_index_t) -> &Vec<u8> {
        &self.files_[i as usize].0
    }
    // [deviation: makemeta.002]
    fn hash(&self, mut error: Option<&mut tr_error>, out: &mut Vec<u8>) -> bool {
//|     checksum_piece_ = 0;
//|     cancel_ = false;
//|
//|     if (total_size() == 0U)
//|     {
        if self.total_size() == 0 {
//|         if (error != nullptr)
//|         {
            if let Some(error) = error.as_deref_mut() {
//|             error->set(ENOENT, "zero-length torrents are not allowed"sv);
                error.set__2(libc::ENOENT, sv!("zero-length torrents are not allowed"));
//|         }
            }
//|
//|         return false;
            return false;
//|     }
        }
//|
//|     auto hashes = std::vector<std::byte>(std::size(tr_sha1_digest_t{}) * piece_count());
        let mut hashes: Vec<u8> = vec![0; tr_sha1_digest_t::default().len().wrapping_mul(self.piece_count() as usize)];
//|     auto* walk = std::data(hashes);
        let mut slots = hashes.chunks_exact_mut(20);
//|     auto sha = tr_sha1{};
        let mut sha = tr_sha1::new();
//|
//|     auto file_index = tr_file_index_t{ 0U };
        let mut file_index: tr_file_index_t = 0;
//|     auto piece_index = tr_piece_index_t{ 0U };
        let mut piece_index: tr_piece_index_t = 0;
//|     auto total_remain = total_size();
        let mut total_remain: u64 = self.total_size();
//|     auto off = uint64_t{ 0U };
        let mut off: u64 = 0;
//|
//|     auto buf = std::vector<char>(piece_size());
        let mut buf: Vec<u8> = vec![0; self.piece_size() as usize];
//|
//|     auto const parent = tr_sys_path_dirname(top_);
        let parent = tr_sys_path_dirname(&self.top_);
//|     auto fd = tr_sys_file_open(
//|         tr_pathbuf{ parent, '/', path(file_index) },
//|         TR_SYS_FILE_READ | TR_SYS_FILE_SEQUENTIAL,
//|         0,
//|         error);
        let path_buf = tr_pathbuf::new__2((&parent, &b'/', &self.path(file_index)));
        let mut fd = tr_sys_file_open(
            shim::HasCStr::c_str(&path_buf).as_ptr(),
            (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_SEQUENTIAL.0 as i32),
            0,
            error.as_deref_mut(),
        );
//|     if (fd == TR_BAD_SYS_FILE)
//|     {
        if fd == TR_BAD_SYS_FILE {
//|         return false;
            return false;
//|     }
        }
//|
//|     while (!cancel_ && (total_remain > 0U))
//|     {
        while !self.progress.cancel.load(Ordering::Relaxed) && total_remain > 0 {
//|         checksum_piece_ = piece_index;
            // [upstream-bug: UB-makemeta-003]
            self.progress.piece.store(piece_index, Ordering::Relaxed);
//|
//|         TR_ASSERT(piece_index < piece_count());
            TR_ASSERT!(piece_index < self.piece_count());
//|
//|         auto const piece_size = block_info_.piece_size(piece_index);
            let piece_size = self.block_info_.piece_size__2(piece_index);
//|         buf.resize(piece_size);
            buf.resize(piece_size as usize, 0);
//|         auto* bufptr = std::data(buf);
            let mut bufptr: *mut u8 = buf.as_mut_ptr();
//|
//|         auto left_in_piece = piece_size;
            let mut left_in_piece: u32 = piece_size;
//|         while (left_in_piece > 0U)
//|         {
            while left_in_piece > 0 {
//|             auto const n_this_pass = std::min(file_size(file_index) - off, uint64_t{ left_in_piece });
                let n_this_pass = std::cmp::min(self.file_size(file_index).wrapping_sub(off), left_in_piece as u64);
//|             auto n_read = uint64_t{};
                let mut n_read: u64 = 0;
//|
//|             (void)tr_sys_file_read(fd, bufptr, n_this_pass, &n_read, error);
                // [upstream-bug: UB-makemeta-001]
                let _ = tr_sys_file_read(fd, bufptr as *mut c_void, n_this_pass, Some(&mut n_read), error.as_deref_mut());
                // [deviation: makemeta.300]
                // [p6-fix: UB-makemeta-001] no progress on a non-empty read (EOF on a file shorter than scanned, or a read error): report instead of spinning
                if n_this_pass > 0 && n_read == 0 {
                    // a read interrupted by a signal is retried (the unfixed loop retried everything)
                    if let Some(error) = error.as_deref_mut() {
                        if error.operator_bool() && error.code() == libc::EINTR {
                            *error = tr_error::new();
                            continue;
                        }
                    }
                    if let Some(error) = error.as_deref_mut() {
                        if !error.operator_bool() {
                            error.set__2(libc::EIO, sv!("unexpected end of file or read error while hashing"));
                        }
                    }
                    tr_sys_file_close(fd, None);
                    return false;
                }
//|             bufptr += n_read;
                // SAFETY: n_read bytes were just written into the unfilled tail of buf, so bufptr stays inside buf
                bufptr = unsafe { bufptr.add(n_read as usize) };
//|             off += n_read;
                off = off.wrapping_add(n_read);
//|             left_in_piece -= n_read;
                left_in_piece = (left_in_piece as u64).wrapping_sub(n_read) as u32;
//|
//|             if (off == file_size(file_index))
//|             {
                if off == self.file_size(file_index) {
//|                 off = 0;
                    off = 0;
//|                 tr_sys_file_close(fd);
                    tr_sys_file_close(fd, None);
//|                 fd = TR_BAD_SYS_FILE;
                    fd = TR_BAD_SYS_FILE;
//|
//|                 if (++file_index < file_count())
//|                 {
                    file_index = file_index.wrapping_add(1);
                    if file_index < self.file_count() {
//|                     fd = tr_sys_file_open(
//|                         tr_pathbuf{ parent, '/', path(file_index) },
//|                         TR_SYS_FILE_READ | TR_SYS_FILE_SEQUENTIAL,
//|                         0,
//|                         error);
                        let path_buf = tr_pathbuf::new__2((&parent, &b'/', &self.path(file_index)));
                        fd = tr_sys_file_open(
                            shim::HasCStr::c_str(&path_buf).as_ptr(),
                            (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_SEQUENTIAL.0 as i32),
                            0,
                            error.as_deref_mut(),
                        );
//|                     if (fd == TR_BAD_SYS_FILE)
//|                     {
                        if fd == TR_BAD_SYS_FILE {
//|                         return false;
                            return false;
//|                     }
                        }
//|                 }
                    }
//|             }
                }
//|         }
            }
//|
//|         TR_ASSERT(bufptr - std::data(buf) == (int)piece_size);
            // SAFETY: bufptr was advanced inside buf, so it points into the same allocation as buf.as_ptr()
            TR_ASSERT!(unsafe { bufptr.offset_from(buf.as_ptr()) } == (piece_size as i32) as isize);
//|         TR_ASSERT(left_in_piece == 0);
            TR_ASSERT!(left_in_piece == 0);
//|         sha.add(std::data(buf), std::size(buf));
            sha.add(buf.as_ptr() as *const c_void, buf.len());
//|         auto const digest = sha.finish();
            let digest = sha.finish();
//|         walk = std::copy(std::begin(digest), std::end(digest), walk);
            // one 20-byte slot per piece, consumed in piece order
            if let Some(slot) = slots.next() {
                slot.copy_from_slice(&digest[..]);
            }
//|         sha.clear();
            sha.clear();
//|
//|         total_remain -= piece_size;
            total_remain = total_remain.wrapping_sub(piece_size as u64);
//|         ++piece_index;
            piece_index = piece_index.wrapping_add(1);
//|     }
        }
//|
//|     TR_ASSERT(cancel_ || size_t(walk - std::data(hashes)) == std::size(hashes));
//|     TR_ASSERT(cancel_ || total_remain == 0U);
        TR_ASSERT!(self.progress.cancel.load(Ordering::Relaxed) || total_remain == 0);
//|
//|     if (fd != TR_BAD_SYS_FILE)
//|     {
        if fd != TR_BAD_SYS_FILE {
//|         tr_sys_file_close(fd);
            tr_sys_file_close(fd, None);
//|     }
        }
//|
//|     if (cancel_)
//|     {
        if self.progress.cancel.load(Ordering::Relaxed) {
//|         if (error != nullptr)
//|         {
            if let Some(error) = error.as_deref_mut() {
//|             error->set_from_errno(ECANCELED);
                error.set_from_errno(libc::ECANCELED);
//|         }
            }
//|
//|         return false;
            return false;
//|     }
        }
//|
//|     piece_hashes_ = std::move(hashes);
        *out = hashes;
//|     return true;
        return true;
//| }
    }
}
//|
//| std::string tr_metainfo_builder::benc(tr_error* error) const
//| {
impl tr_metainfo_builder {
    // [deviation: makemeta.004]
    pub fn benc(&self, mut error: Option<&mut tr_error>) -> Vec<u8> {
//|     TR_ASSERT_MSG(!std::empty(piece_hashes_), "did you forget to call makeChecksums() first?");
        let piece_hashes = self.piece_hashes();
        TR_ASSERT_MSG!(!piece_hashes.is_empty(), b"did you forget to call makeChecksums() first?");
//|
//|     auto const anonymize = this->anonymize();
        let anonymize = *self.anonymize();
//|     auto const& comment = this->comment();
        let comment = self.comment();
//|     auto const& source = this->source();
        let source = self.source();
//|     auto const& webseeds = this->webseeds();
        let webseeds = self.webseeds();
//|
//|     if (total_size() == 0)
//|     {
        if self.total_size() == 0 {
//|         if (error != nullptr)
//|         {
            if let Some(error) = error.as_deref_mut() {
//|             error->set_from_errno(ENOENT);
                error.set_from_errno(libc::ENOENT);
//|         }
            }
//|
//|         return {};
            return Vec::new();
//|     }
        }
//|
//|     auto top = tr_variant::Map{ 8U };
        let mut top = tr_variant__Map::new__2(8);
//|
//|     // add the announce URLs
//|     announce_list().add_to_map(top);
        self.announce_list().add_to_map(&mut top);
//|
//|     // add the webseeds
//|     if (auto const n_webseeds = std::size(webseeds); n_webseeds > 0U)
//|     {
        {
            let n_webseeds = webseeds.len();
            if n_webseeds > 0 {
//|         auto webseeds_vec = tr_variant::Vector{};
                let mut webseeds_vec: tr_variant__Vector = Vec::new();
//|         webseeds_vec.reserve(n_webseeds);
                webseeds_vec.reserve(n_webseeds);
//|         std::copy_n(std::cbegin(webseeds), n_webseeds, std::back_inserter(webseeds_vec));
                let mut i: usize = 0;
                while i < n_webseeds {
                    webseeds_vec.push(tr_variant::new__2(webseeds[i].clone()));
                    i += 1;
                }
//|         top.try_emplace(TR_KEY_url_list, std::move(webseeds_vec));
                top.try_emplace(TR_KEY_url_list, webseeds_vec);
//|     }
            }
        }
//|
//|     // add the comment
//|     if (!std::empty(comment))
//|     {
        if !comment.is_empty() {
//|         top.try_emplace(TR_KEY_comment, comment);
            top.try_emplace(TR_KEY_comment, comment.clone());
//|     }
        }
//|
//|     // maybe add some optional metainfo
//|     if (!anonymize)
//|     {
        if !anonymize {
//|         top.try_emplace(TR_KEY_created_by, TR_NAME "/" LONG_VERSION_STRING);
            top.try_emplace(TR_KEY_created_by, [TR_NAME, &b"/"[..], LONG_VERSION_STRING].concat());
//|         top.try_emplace(TR_KEY_creation_date, time(nullptr));
            top.try_emplace(TR_KEY_creation_date, shim::time_now());
//|     }
        }
//|
//|     top.try_emplace(TR_KEY_encoding, "UTF-8"sv);
        top.try_emplace(TR_KEY_encoding, sv!("UTF-8"));
//|
//|     auto info_dict = tr_variant::Map{ 8U };
        let mut info_dict = tr_variant__Map::new__2(8);
//|     auto const base = tr_sys_path_basename(top_);
        let base = tr_sys_path_basename(&self.top_, None);
//|
//|     // "There is also a key `length` or a key `files`, but not both or neither.
//|     // If length is present then the download represents a single file,
//|     // otherwise it represents a set of files which go in a directory structure."
//|     if (file_count() == 1U && !tr_strv_contains(path(0), '/'))
//|     {
        if self.file_count() == 1 && !tr_strv_contains(self.path(0), b'/') {
//|         info_dict.try_emplace(TR_KEY_length, file_size(0));
            info_dict.try_emplace(TR_KEY_length, self.file_size(0));
//|     }
//|     else
//|     {
        } else {
//|         auto const n_files = file_count();
            let n_files = self.file_count();
//|         auto file_vec = tr_variant::Vector{};
            let mut file_vec: tr_variant__Vector = Vec::new();
//|         file_vec.reserve(n_files);
            file_vec.reserve(n_files);
//|
//|         for (tr_file_index_t i = 0U; i < n_files; ++i)
//|         {
            {
                let mut i: tr_file_index_t = 0;
                while i < n_files {
//|             auto file_map = tr_variant::Map{ 2U };
                    let mut file_map = tr_variant__Map::new__2(2);
//|             file_map.try_emplace(TR_KEY_length, file_size(i));
                    file_map.try_emplace(TR_KEY_length, self.file_size(i));
//|
//|             auto subpath = std::string_view{ path(i) };
                    let mut subpath: &[u8] = self.path(i);
//|             if (!std::empty(base))
//|             {
                    if !base.is_empty() {
//|                 subpath.remove_prefix(std::size(base) + std::size("/"sv));
                        subpath = &subpath[base.len().wrapping_add(sv!("/").len())..];
//|             }
                    }
//|
//|             auto path_vec = tr_variant::Vector{};
                    let mut path_vec: tr_variant__Vector = Vec::new();
//|             auto token = std::string_view{};
                    let mut token: &[u8] = &[];
//|             while (tr_strv_sep(&subpath, &token, '/'))
//|             {
                    while tr_strv_sep__4(&mut subpath, &mut token, b'/') {
//|                 path_vec.emplace_back(token);
                        path_vec.push(tr_variant::new__2(token));
//|             }
                    }
//|             file_map.try_emplace(TR_KEY_path, std::move(path_vec));
                    file_map.try_emplace(TR_KEY_path, path_vec);
//|
//|             file_vec.emplace_back(std::move(file_map));
                    file_vec.push(tr_variant::new__2(file_map));
//|         }
                    i = i.wrapping_add(1);
                }
            }
//|
//|         info_dict.try_emplace(TR_KEY_files, std::move(file_vec));
            info_dict.try_emplace(TR_KEY_files, file_vec);
//|     }
        }
//|
//|     if (!std::empty(base))
//|     {
        if !base.is_empty() {
//|         info_dict.try_emplace(TR_KEY_name, base);
            info_dict.try_emplace(TR_KEY_name, base);
//|     }
        }
//|
//|     info_dict.try_emplace(TR_KEY_piece_length, piece_size());
        info_dict.try_emplace(TR_KEY_piece_length, self.piece_size());
//|     info_dict.try_emplace(TR_KEY_pieces, tr_variant::make_raw(std::data(piece_hashes_), std::size(piece_hashes_)));
        info_dict.try_emplace(TR_KEY_pieces, tr_variant::make_raw(piece_hashes.as_ptr() as *const c_void, piece_hashes.len()));
//|
//|     if (is_private_)
//|     {
        if self.is_private_ {
//|         info_dict.try_emplace(TR_KEY_private, 1);
            info_dict.try_emplace(TR_KEY_private, 1);
//|     }
        }
//|
//|     if (!std::empty(source))
//|     {
        if !source.is_empty() {
//|         info_dict.try_emplace(TR_KEY_source, source_);
            info_dict.try_emplace(TR_KEY_source, self.source_.clone());
//|     }
        }
//|
//|     top.try_emplace(TR_KEY_info, std::move(info_dict));
        top.try_emplace(TR_KEY_info, info_dict);
//|     return tr_variant_serde::benc().to_string(tr_variant{ std::move(top) });
        return tr_variant_serde::benc().to_string(&tr_variant::new__2(top));
//| }
    }
}
//|
//| bool tr_metainfo_builder::save(std::string_view filename, tr_error* error) const
//| {
impl tr_metainfo_builder {
    // [deviation: makemeta.003]
    fn piece_hashes(&self) -> MutexGuard<'_, Vec<u8>> {
        self.piece_hashes_.lock().unwrap_or_else(|e| e.into_inner())
    }
    // [deviation: makemeta.006] refuse an empty benc (no checksums yet) instead of writing an empty file
    pub fn save(&self, filename: &[u8], mut error: Option<&mut tr_error>) -> bool {
        if self.piece_hashes().is_empty() {
            if let Some(error) = error.as_deref_mut() {
                if !error.operator_bool() {
                    error.set__2(libc::EINVAL, sv!("refusing to save an empty metainfo: call make_checksums() first"));
                }
            }
            return false;
        }
//|     return tr_file_save(filename, benc(error), error);
        let data = self.benc(error.as_deref_mut());
        if data.is_empty() {
            return false;
        }
        return tr_file_save__2(filename, &data, error);
//| }
    }
}
//|
//| uint32_t tr_metainfo_builder::default_piece_size(uint64_t total_size) noexcept
//| {
impl tr_metainfo_builder {
    pub fn default_piece_size(total_size: u64) -> u32 {
//|     // Ideally, we want approximately 2^10 = 1024 pieces, give or take a few hundred pieces.
//|     // So we subtract 10 from the log2 of total size.
//|     // The ideal number of pieces is up for debate.
//|     auto exp = (total_size > 0U ? std::log2(total_size) : 0) - 10;
        let mut exp: f64 = (if total_size > 0 { (total_size as f64).log2() } else { 0.0 }) - 10.0;
//|
//|     // We want a piece size between 16KiB (2^14 bytes) and 16MiB (2^24 bytes) for maximum compatibility
//|     exp = std::clamp(exp, 14., 24.);
        exp = if exp < 14.0 { 14.0 } else if 24.0 < exp { 24.0 } else { exp };
//|
//|     return uint32_t{ 1U } << std::lround(exp);
        return 1 << (exp.round() as i64);
//| }
    }
}
