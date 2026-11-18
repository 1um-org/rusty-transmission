use crate::*;
use std::ffi::c_char;
//@ upstream: libtransmission/torrent-files.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <algorithm> // std::sort()
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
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
use crate::transmission::*;
//|
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
use crate::error::*;
//|
//| /**
//|  * A simple collection of files & utils for finding them, moving them, etc.
//|  */
//| struct tr_torrent_files
//| {
//| public:
// [no-equivalent: access specifier]
//|     [[nodiscard]] TR_CONSTEXPR20 bool empty() const noexcept
//|     {
impl tr_torrent_files {
    pub fn empty(&self) -> bool {
//|         return std::empty(files_);
        return self.files_.is_empty();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 size_t file_count() const noexcept
//|     {
impl tr_torrent_files {
    pub fn file_count(&self) -> usize {
//|         return std::size(files_);
        return self.files_.len();
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 uint64_t file_size(tr_file_index_t file_index) const
//|     {
impl tr_torrent_files {
    pub fn file_size(&self, file_index: tr_file_index_t) -> u64 {
//|         return files_.at(file_index).size_;
        return self.files_[file_index].size_;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto total_size() const noexcept
//|     {
impl tr_torrent_files {
    pub fn total_size(&self) -> u64 {
//|         return total_size_;
        return self.total_size_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 std::string const& path(tr_file_index_t file_index) const
//|     {
impl tr_torrent_files {
    pub fn path(&self, file_index: tr_file_index_t) -> &Vec<u8> {
//|         return files_.at(file_index).path_;
        return &self.files_[file_index].path_;
//|     }
    }
}
//|
//|     void set_path(tr_file_index_t file_index, std::string_view path)
//|     {
impl tr_torrent_files {
    pub fn set_path(&mut self, file_index: tr_file_index_t, path: &[u8]) {
//|         files_.at(file_index).set_path(path);
        self.files_[file_index].set_path(path);
//|     }
    }
}
//|
//|     void insert_subpath_prefix(std::string_view path)
//|     {
impl tr_torrent_files {
    pub fn insert_subpath_prefix(&mut self, path: &[u8]) {
//|         auto const buf = tr_pathbuf{ path, '/' };
        let buf = tr_pathbuf::new__2((&path, &b'/'));
//|
//|         for (auto& file : files_)
//|         {
        for file in self.files_.iter_mut() {
//|             file.path_.insert(0, buf.sv());
            // [gap: stl std::string::insert(pos, sv); spliced in place]
            file.path_.splice(0..0, buf.sv().iter().copied()).for_each(drop);
//|             file.path_.shrink_to_fit();
            file.path_.shrink_to_fit();
//|         }
        }
//|     }
    }
}
//|
//|     void reserve(size_t n_files)
//|     {
impl tr_torrent_files {
    pub fn reserve(&mut self, n_files: usize) {
//|         files_.reserve(n_files);
        self.files_.reserve(n_files);
//|     }
    }
}
//|
//|     void shrink_to_fit()
//|     {
impl tr_torrent_files {
    pub fn shrink_to_fit(&mut self) {
//|         files_.shrink_to_fit();
        self.files_.shrink_to_fit();
//|     }
    }
}
//|
//|     TR_CONSTEXPR20 void clear() noexcept
//|     {
impl tr_torrent_files {
    pub fn clear(&mut self) {
//|         files_.clear();
        self.files_.clear();
//|         total_size_ = uint64_t{};
        self.total_size_ = 0;
//|     }
    }
}
//|
//|     [[nodiscard]] auto sorted_by_path() const
//|     {
impl tr_torrent_files {
    pub fn sorted_by_path(&self) -> Vec<(Vec<u8>, u64)> {
//|         auto ret = std::vector<std::pair<std::string /*path*/, uint64_t /*size*/>>{};
        let mut ret: Vec<(Vec<u8>, u64)> = Vec::new();
//|         ret.reserve(std::size(files_));
        ret.reserve(self.files_.len());
//|         std::transform(
//|             std::begin(files_),
//|             std::end(files_),
//|             std::back_inserter(ret),
//|             [](auto const& in) { return std::make_pair(in.path_, in.size_); });
        ret.extend(self.files_.iter().map(|r#in| (r#in.path_.clone(), r#in.size_)));
//|
//|         std::sort(std::begin(ret), std::end(ret), [](auto const& lhs, auto const& rhs) { return lhs.first < rhs.first; });
        ret.sort_unstable_by(|lhs, rhs| {
            if lhs.0 < rhs.0 { std::cmp::Ordering::Less } else if rhs.0 < lhs.0 { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal }
        });
//|
//|         return ret;
        return ret;
//|     }
    }
}
//|
//|     tr_file_index_t add(std::string_view path, uint64_t file_size)
//|     {
impl tr_torrent_files {
    pub fn add(&mut self, path: &[u8], file_size: u64) -> tr_file_index_t {
//|         auto const ret = static_cast<tr_file_index_t>(std::size(files_));
        let ret: tr_file_index_t = self.files_.len();
//|         files_.emplace_back(path, file_size);
        self.files_.push(tr_torrent_files__file_t::new(path, file_size));
//|         total_size_ += file_size;
        // [deviation: torrent_files.008] [p6-fix: A07-B1] the parser rejects overflow before this; saturate instead of wrapping
        debug_assert!(self.total_size_.checked_add(file_size).is_some());
        self.total_size_ = self.total_size_.saturating_add(file_size);
//|         return ret;
        return ret;
//|     }
    }
}
//|
//|     bool move(
// [no-equivalent: declaration; definition in source section]
//|         std::string_view old_parent_in,
// [no-equivalent: declaration; definition in source section]
//|         std::string_view parent_in,
// [no-equivalent: declaration; definition in source section]
//|         std::string_view parent_name = "",
// [no-equivalent: declaration; definition in source section]
//|         tr_error* error = nullptr) const;
// [no-equivalent: declaration; definition in source section]
//|
//|     using FileFunc = std::function<void(char const* filename)>;
pub type tr_torrent_files__FileFunc = Box<dyn FnMut(*const c_char)>;
//|     void remove(std::string_view parent_in, std::string_view tmpdir_prefix, FileFunc const& func, tr_error* error = nullptr)
// [no-equivalent: declaration; definition in source section]
//|         const;
// [no-equivalent: declaration; definition in source section]
//|
//|     struct FoundFile : public tr_sys_path_info
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         FoundFile(tr_sys_path_info info, tr_pathbuf&& filename_in, size_t base_len_in)
//|             : tr_sys_path_info{ info }
//|             , filename_{ std::move(filename_in) }
//|             , base_len_{ base_len_in }
//|         {
impl tr_torrent_files__FoundFile {
    pub fn new(info: tr_sys_path_info, filename_in: tr_pathbuf, base_len_in: usize) -> Self {
        let mut this = Self { base: info, filename_: filename_in, base_len_: base_len_in };
//|         }
        this
    }
}
//|
//|         [[nodiscard]] constexpr auto const& filename() const noexcept
//|         {
impl tr_torrent_files__FoundFile {
    pub fn filename(&self) -> &tr_pathbuf {
//|             // /home/foo/Downloads/torrent/01-file-one.txt
//|             return filename_;
        return &self.filename_;
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto base() const noexcept
//|         {
impl tr_torrent_files__FoundFile {
    pub fn base(&self) -> &[u8] {
//|             // /home/foo/Downloads
//|             return filename_.sv().substr(0, base_len_);
        let sv = self.filename_.sv();
        return &sv[..std::cmp::min(self.base_len_, sv.len())];
//|         }
    }
}
//|
//|         [[nodiscard]] constexpr auto subpath() const noexcept
//|         {
impl tr_torrent_files__FoundFile {
    pub fn subpath(&self) -> &[u8] {
//|             // torrent/01-file-one.txt
//|             return filename_.sv().substr(base_len_ + 1);
        let sv = self.filename_.sv();
        return &sv[self.base_len_.wrapping_add(1)..];
//|         }
    }
}
//|
//|     private:
// [no-equivalent: access specifier]
//|         tr_pathbuf filename_;
// [no-equivalent: field; see struct tr_torrent_files__FoundFile below]
//|         size_t base_len_;
// [no-equivalent: field; see struct tr_torrent_files__FoundFile below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_torrent_files__FoundFile {
    pub base: tr_sys_path_info,
    filename_: tr_pathbuf,
    base_len_: usize,
}
//|
//|     [[nodiscard]] std::optional<FoundFile> find(tr_file_index_t file, std::string_view const* paths, size_t n_paths) const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] bool has_any_local_data(std::string_view const* paths, size_t n_paths) const;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] std::string_view primary_mime_type() const;
// [no-equivalent: declaration; definition in source section]
//|
//|     static void sanitize_subpath(std::string_view path, tr_pathbuf& append_me, bool os_specific = true);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] static auto sanitize_subpath(std::string_view path, bool os_specific = true)
//|     {
impl tr_torrent_files {
    pub fn sanitize_subpath__2(path: &[u8], os_specific: bool) -> Vec<u8> {
//|         auto tmp = tr_pathbuf{};
        let mut tmp = tr_pathbuf::new();
//|         sanitize_subpath(path, tmp, os_specific);
        Self::sanitize_subpath(path, &mut tmp, os_specific);
//|         return std::string{ tmp.sv() };
        return tmp.sv().to_vec();
//|     }
    }
}
//|
//|     [[nodiscard]] static bool is_subpath_sanitized(std::string_view path, bool os_specific = true)
//|     {
impl tr_torrent_files {
    pub fn is_subpath_sanitized(path: &[u8], os_specific: bool) -> bool {
//|         return sanitize_subpath(path, os_specific) == path;
        return Self::sanitize_subpath__2(path, os_specific) == path;
//|     }
    }
}
//|
//|     static constexpr std::string_view PartialFileSuffix = ".part";
impl tr_torrent_files {
    pub const PartialFileSuffix: &'static [u8] = b".part";
}
//|
//| private:
// [no-equivalent: access specifier]
//|     struct file_t
//|     {
//|     public:
// [no-equivalent: access specifier]
//|         void set_path(std::string_view subpath)
//|         {
impl tr_torrent_files__file_t {
    pub fn set_path(&mut self, subpath: &[u8]) {
//|             if (path_ != subpath)
//|             {
        if self.path_.as_slice() != subpath {
//|                 path_ = subpath;
            self.path_ = subpath.to_vec();
//|                 path_.shrink_to_fit();
            self.path_.shrink_to_fit();
//|             }
        }
//|         }
    }
}
//|
//|         file_t(std::string_view path, uint64_t size)
//|             : path_{ path }
//|             , size_{ size }
//|         {
impl tr_torrent_files__file_t {
    pub fn new(path: &[u8], size: u64) -> Self {
        let mut this = Self { path_: path.to_vec(), size_: size };
//|         }
        this
    }
}
//|
//|         std::string path_;
// [no-equivalent: field; see struct tr_torrent_files__file_t below]
//|         uint64_t size_ = 0;
// [no-equivalent: field; see struct tr_torrent_files__file_t below]
//|     };
#[repr(C)]
#[derive(Clone, Debug)]
struct tr_torrent_files__file_t {
    path_: Vec<u8>,
    size_: u64,
}
//|
//|     std::vector<file_t> files_;
// [no-equivalent: field; see struct tr_torrent_files below]
//|     uint64_t total_size_ = 0;
// [no-equivalent: field; see struct tr_torrent_files below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_torrent_files {
    files_: Vec<tr_torrent_files__file_t>,
    total_size_: u64,
}
impl tr_torrent_files {
    pub fn new() -> Self {
        Self { files_: Vec::new(), total_size_: 0 }
    }
}
impl Default for tr_torrent_files {
    fn default() -> Self { Self::new() }
}
//@ upstream: libtransmission/torrent-files.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::find()
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
//| #include <cctype>
// [no-equivalent: #include of C/C++ standard library]
use libc;
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <set>
// [no-equivalent: #include of C++ standard library]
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
//| #include <small/map.hpp>
// [no-equivalent: replaced library small]
//|
//| #include "libtransmission/transmission.h"
// [no-equivalent: already imported]
//|
//| #include "libtransmission/file.h"
// [no-equivalent: already imported]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/torrent-files.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-strbuf.h"
// [no-equivalent: already imported]
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| using file_func_t = std::function<void(char const* filename)>;
type file_func_t = Box<dyn FnMut(*const c_char)>;
/// The next entry name of an open directory (readdir), or None at the end.
// [deviation: torrent_files.007]
fn dir_read_name(odir: tr_sys_dir_t) -> Option<Vec<u8>> {
    let mut handle = odir;
    // the name borrows the local handle copy; it is copied here, before any later read on odir
    tr_sys_dir_read_name(&mut handle, None).map(|name| name.to_bytes().to_vec())
}
/// toupper(3) on one byte.
// [deviation: torrent_files.007]
fn toupper(ch: u8) -> u8 {
    ch.to_ascii_uppercase()
}
//|
//| bool is_folder(std::string_view path)
//| {
fn is_folder(path: &[u8]) -> bool {
//|     auto const info = tr_sys_path_get_info(path);
    let info = tr_sys_path_get_info(path, 0, None);
//|     return info && info->isFolder();
    return info.is_some() && info.as_ref().unwrap().isFolder();
//| }
}
//|
//| bool is_empty_folder(char const* path)
//| {
// [deviation: torrent_files.007]
fn is_empty_folder(path: &[u8]) -> bool {
//|     if (!is_folder(path))
//|     {
    if !is_folder(path) {
//|         return false;
        return false;
//|     }
    }
//|
//|     if (auto const odir = tr_sys_dir_open(path); odir != TR_BAD_SYS_DIR)
//|     {
    { let odir = tr_sys_dir_open(path, None); if odir != TR_BAD_SYS_DIR {
//|         char const* name_cstr = nullptr;
//|         while ((name_cstr = tr_sys_dir_read_name(odir)) != nullptr)
//|         {
        while let Some(name) = dir_read_name(odir) {
//|             auto const name = std::string_view{ name_cstr };
//|             if (name != "." && name != "..")
//|             {
            if name != b"." && name != b".." {
//|                 tr_sys_dir_close(odir);
                tr_sys_dir_close(odir, None);
//|                 return false;
                return false;
//|             }
            }
//|         }
        }
//|         tr_sys_dir_close(odir);
        tr_sys_dir_close(odir, None);
//|     }
    } }
//|
//|     return true;
    return true;
//| }
}
//|
//| void depth_first_walk(char const* path, file_func_t const& func, std::optional<int> max_depth = {})
//| {
// [deviation: torrent_files.007]
fn depth_first_walk(path: &[u8], func: &mut dyn FnMut(&[u8]), max_depth: Option<i32>) {
//|     if (is_folder(path) && (!max_depth || *max_depth > 0))
//|     {
    if is_folder(path) && (max_depth.is_none() || max_depth.unwrap() > 0) {
//|         if (auto const odir = tr_sys_dir_open(path); odir != TR_BAD_SYS_DIR)
//|         {
        { let odir = tr_sys_dir_open(path, None); if odir != TR_BAD_SYS_DIR {
//|             char const* name_cstr = nullptr;
//|             while ((name_cstr = tr_sys_dir_read_name(odir)) != nullptr)
//|             {
            while let Some(name) = dir_read_name(odir) {
//|                 auto const name = std::string_view{ name_cstr };
//|                 if (name == "." || name == "..")
//|                 {
                if name == b"." || name == b".." {
//|                     continue;
                    continue;
//|                 }
                }
//|
//|                 depth_first_walk(tr_pathbuf{ path, '/', name }.c_str(), func, max_depth ? *max_depth - 1 : max_depth);
                depth_first_walk(tr_pathbuf::new__2((&path, &b'/', name.as_slice())).sv(), func, if max_depth.is_some() { Some(max_depth.unwrap() - 1) } else { max_depth });
//|             }
            }
//|
//|             tr_sys_dir_close(odir);
            tr_sys_dir_close(odir, None);
//|         }
        } }
//|     }
    }
//|
//|     func(path);
    func(path);
//| }
}
//|
//| bool is_junk_file(std::string_view filename)
//| {
fn is_junk_file(filename: &[u8]) -> bool {
//|     auto const base = tr_sys_path_basename(filename);
    let base = tr_sys_path_basename(filename, None);
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//|     // check for resource forks. <http://web.archive.org/web/20101010051608/http://support.apple.com/kb/TA20578>
//|     if (tr_strv_starts_with(base, "._"sv))
//|     {
//|         return true;
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     auto constexpr Files = std::array<std::string_view, 3>{
//|         ".DS_Store"sv,
//|         "Thumbs.db"sv,
//|         "desktop.ini"sv,
//|     };
    const Files: [&[u8]; 3] = [sv!(".DS_Store"), sv!("Thumbs.db"), sv!("desktop.ini")];
//|
//|     return std::find(std::begin(Files), std::end(Files), base) != std::end(Files);
    return Files.iter().position(|e| *e == base).is_some();
//| }
}
//|
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| std::optional<tr_torrent_files::FoundFile> tr_torrent_files::find(
//|     tr_file_index_t file_index,
//|     std::string_view const* paths,
//|     size_t n_paths) const
//| {
impl tr_torrent_files {
    pub fn find(&self, file_index: tr_file_index_t, paths: &[&[u8]]) -> Option<tr_torrent_files__FoundFile> {
//|     auto filename = tr_pathbuf{};
        let n_paths: usize = paths.len();
        let mut filename = tr_pathbuf::new();
//|     auto const& subpath = path(file_index);
        let subpath = self.path(file_index);
//|
//|     for (size_t path_idx = 0; path_idx < n_paths; ++path_idx)
//|     {
        { let mut path_idx: usize = 0; while path_idx < n_paths {
//|         auto const base = paths[path_idx];
            let base: &[u8] = paths[path_idx];
//|
//|         filename.assign(base, '/', subpath);
            filename.assign((base, &b'/', subpath));
//|         if (auto const info = tr_sys_path_get_info(filename); info)
//|         {
            { let info = tr_sys_path_get_info(filename.sv(), 0, None); if info.is_some() {
//|             return FoundFile{ *info, std::move(filename), std::size(base) };
                return Some(tr_torrent_files__FoundFile::new(info.unwrap(), filename, base.len()));
//|         }
            } }
//|
//|         filename.assign(base, '/', subpath, PartialFileSuffix);
            filename.assign((base, &b'/', subpath, tr_torrent_files::PartialFileSuffix));
//|         if (auto const info = tr_sys_path_get_info(filename); info)
//|         {
            { let info = tr_sys_path_get_info(filename.sv(), 0, None); if info.is_some() {
//|             return FoundFile{ *info, std::move(filename), std::size(base) };
                return Some(tr_torrent_files__FoundFile::new(info.unwrap(), filename, base.len()));
//|         }
            } }
//|     }
            path_idx = path_idx.wrapping_add(1); } }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| bool tr_torrent_files::has_any_local_data(std::string_view const* paths, size_t n_paths) const
//| {
impl tr_torrent_files {
    pub fn has_any_local_data(&self, paths: &[&[u8]]) -> bool {
//|     for (tr_file_index_t i = 0, n = file_count(); i < n; ++i)
//|     {
        { let mut i: tr_file_index_t = 0; let n = self.file_count(); while i < n {
//|         if (find(i, paths, n_paths))
//|         {
            if self.find(i, paths).is_some() {
//|             return true;
                return true;
//|         }
            }
//|     }
            i = i.wrapping_add(1); } }
//|
//|     return false;
        return false;
//| }
    }
}
//|
//| std::string_view tr_torrent_files::primary_mime_type() const
//| {
impl tr_torrent_files {
    pub fn primary_mime_type(&self) -> &[u8] {
//|     // count up how many bytes there are for each mime-type in the torrent
//|     auto size_per_mime_type = small::unordered_map<std::string_view, size_t, 256U>{};
        // [deviation: torrent_files.002]
        let mut size_per_mime_type = shim::small::UnorderedMap::<&[u8], u64>::new();
//|     for (tr_file_index_t i = 0, n = file_count(); i < n; ++i)
//|     {
        { let mut i: tr_file_index_t = 0; let n = self.file_count(); while i < n {
//|         auto const mime_type = tr_get_mime_type_for_filename(path(i));
            let mime_type = tr_get_mime_type_for_filename(self.path(i));
//|         size_per_mime_type[mime_type] += file_size(i);
            let slot = size_per_mime_type.entry_or_default(mime_type);
            *slot = slot.wrapping_add(self.file_size(i));
//|     }
            i = i.wrapping_add(1); } }
//|
//|     if (std::empty(size_per_mime_type))
//|     {
        if size_per_mime_type.is_empty() {
//|         // https://developer.mozilla.org/en-US/docs/Web/HTTP/Basics_of_HTTP/MIME_types/Common_types
//|         // application/octet-stream is the default value for all other cases.
//|         // An unknown file type should use this type.
//|         auto constexpr Fallback = "application/octet-stream"sv;
            const Fallback: &[u8] = sv!("application/octet-stream");
//|         return Fallback;
            return Fallback;
//|     }
        }
//|
//|     auto const it = std::max_element(
//|         std::begin(size_per_mime_type),
//|         std::end(size_per_mime_type),
//|         [](auto const& a, auto const& b) { return a.second < b.second; });
        let mut it = size_per_mime_type.iter().next().unwrap();
        for cand in size_per_mime_type.iter() {
            if it.1 < cand.1 { it = cand; }
        }
//|     return it->first;
        return *it.0;
//| }
    }
}
//|
//| // ---
//|
//| bool tr_torrent_files::move(
//|     std::string_view old_parent_in,
//|     std::string_view parent_in,
//|     std::string_view parent_name,
//|     tr_error* error) const
//| {
impl tr_torrent_files {
// [deviation: torrent_files.005]
    pub fn r#move(&self, old_parent_in: &[u8], parent_in: &[u8], parent_name: &[u8], mut error: Option<&mut tr_error>) -> bool {
//|     auto const old_parent = tr_pathbuf{ old_parent_in };
        let old_parent = tr_pathbuf::new__2((&old_parent_in,));
//|     auto const parent = tr_pathbuf{ parent_in };
        let parent = tr_pathbuf::new__2((&parent_in,));
//|     tr_logAddTrace(fmt::format("Moving files from '{:s}' to '{:s}'", old_parent, parent), parent_name);
        // [deviation: torrent_files.001]
        tr_logAddTrace!(bformat!("Moving files from '{}' to '{}'", B(old_parent.sv()), B(parent.sv())), parent_name);
//|
//|     if (tr_sys_path_is_same(old_parent, parent))
//|     {
        if tr_sys_path_is_same__2(&old_parent, &parent, None) {
//|         return true;
            return true;
//|     }
        }
//|
//|     if (!tr_sys_dir_create(parent, TR_SYS_DIR_CREATE_PARENTS, 0777, error))
//|     {
        if !tr_sys_dir_create__2(&parent, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, error.as_deref_mut()) {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto const paths = std::array<std::string_view, 1>{ old_parent.sv() };
        let paths: [&[u8]; 1] = [old_parent.sv()];
//|
//|     auto err = bool{};
        let mut err = false;
//|
//|     for (tr_file_index_t i = 0, n = file_count(); i < n; ++i)
//|     {
        { let mut i: tr_file_index_t = 0; let n = self.file_count(); 'loop_i: while i < n {
            'cont: {
//|         auto const found = find(i, std::data(paths), std::size(paths));
                let found = self.find(i, &paths);
//|         if (!found)
//|         {
                if found.is_none() {
//|             continue;
                    break 'cont;
//|         }
                }
//|
//|         auto const& old_path = found->filename();
                let old_path = found.as_ref().unwrap().filename();
//|         auto const path = tr_pathbuf{ parent, '/', found->subpath() };
                let path = tr_pathbuf::new__2((&parent, &b'/', found.as_ref().unwrap().subpath()));
//|         tr_logAddTrace(fmt::format("Found file #{:d} '{:s}'", i, old_path), parent_name);
                // [deviation: torrent_files.003]
                tr_logAddTrace!(bformat!("Found file #{} '{}'", i, B(old_path.sv())), parent_name);
//|
//|         if (tr_sys_path_is_same(old_path, path))
//|         {
                if tr_sys_path_is_same__2(old_path, &path, None) {
//|             continue;
                    break 'cont;
//|         }
                }
//|
//|         tr_logAddTrace(fmt::format("Moving file #{:d} to '{:s}'", i, old_path, path), parent_name);
                // [upstream-bug: UB-torrent_files-001]
                // [deviation: torrent_files.004]
                // [deviation: torrent_files.009] the message names source and destination (upstream printed the source twice)
                tr_logAddTrace!(bformat!("Moving file #{} from '{}' to '{}'", i, B(old_path.sv()), B(path.sv())), parent_name);
//|         if (!tr_file_move(old_path, path, true, error))
//|         {
                if !tr_file_move(old_path.sv(), path.sv(), true, error.as_deref_mut()) {
//|             err = true;
                    err = true;
//|             break;
                    break 'loop_i;
//|         }
                }
//|     }
            } i = i.wrapping_add(1); } }
//|
//|     // after moving the files, remove any leftover empty directories
//|     if (!err)
//|     {
        if !err {
//|         auto const remove_empty_directories = [](char const* filename)
//|         {
            let mut remove_empty_directories = |filename: &[u8]| {
//|             if (is_empty_folder(filename))
//|             {
                if is_empty_folder(filename) {
//|                 tr_sys_path_remove(filename, nullptr);
                    tr_sys_path_remove(shim::c_str(filename).as_ptr(), None);
//|             }
                }
//|         };
            };
//|
//|         remove(old_parent, parent_name, remove_empty_directories);
            self.remove_bytes(old_parent.sv(), parent_name, &mut remove_empty_directories, None);
//|     }
        }
//|
//|     return !err;
        return !err;
//| }
    }
}
//|
//| // ---
//|
//| /**
//|  * This convoluted code does something (seemingly) simple:
//|  * remove the torrent's local files.
//|  *
//|  * Fun complications:
//|  * 1. Try to preserve the directory hierarchy in the recycle bin.
//|  * 2. If there are nontorrent files, don't delete them...
//|  * 3. ...unless the other files are "junk", such as .DS_Store
//|  */
//| void tr_torrent_files::remove(std::string_view parent_in, std::string_view tmpdir_prefix, FileFunc const& func, tr_error* error)
//|     const
//| {
impl tr_torrent_files {
// [deviation: torrent_files.006]
    /// `char const*` form kept for torrent.rs and the tests (held by other units); adapts to [`Self::remove_bytes`].
    pub fn remove(&self, parent_in: &[u8], tmpdir_prefix: &[u8], func: &mut dyn FnMut(*const c_char), error: Option<&mut tr_error>) {
        self.remove_bytes(parent_in, tmpdir_prefix, &mut |filename: &[u8]| func(shim::c_str(filename).as_ptr()), error);
    }

    /// The path handed to `func` is a byte slice (no raw `char const*`).
    pub fn remove_bytes(&self, parent_in: &[u8], tmpdir_prefix: &[u8], func: &mut dyn FnMut(&[u8]), mut error: Option<&mut tr_error>) {
//|     auto const parent = tr_pathbuf{ parent_in };
        let parent = tr_pathbuf::new__2((&parent_in,));
//|
//|     // don't try to delete local data if the directory's gone missing
//|     if (!tr_sys_path_exists(parent))
//|     {
        if !tr_sys_path_exists__2(&parent, None) {
//|         return;
            return;
//|     }
        }
//|
//|     // try to make a tmpdir
//|     auto tmpdir = tr_pathbuf{ parent, '/', tmpdir_prefix, "__XXXXXX"sv };
        let mut tmpdir = tr_pathbuf::new__2((&parent, &b'/', &tmpdir_prefix, &sv!("__XXXXXX")));
//|     if (!tr_sys_dir_create_temp(std::data(tmpdir), error))
//|     {
        let mut tmpl: Vec<u8> = tmpdir.sv().to_vec();
        let created = tr_sys_dir_create_temp(&mut tmpl, error.as_deref_mut());
        tmpdir.assign((&tmpl[..],));
        if !created {
//|         return;
            return;
//|     }
        }
//|
//|     // move the local data to the tmpdir
//|     auto const paths = std::array<std::string_view, 1>{ parent.sv() };
        let paths: [&[u8]; 1] = [parent.sv()];
//|     for (tr_file_index_t idx = 0, n_files = file_count(); idx < n_files; ++idx)
//|     {
        { let mut idx: tr_file_index_t = 0; let n_files = self.file_count(); while idx < n_files {
//|         if (auto const found = find(idx, std::data(paths), std::size(paths)); found)
//|         {
            { let found = self.find(idx, &paths); if found.is_some() {
//|             // if moving a file fails, give up and let the error propagate
//|             if (!tr_file_move(found->filename(), tr_pathbuf{ tmpdir, '/', found->subpath() }, false, error))
//|             {
                if !tr_file_move(found.as_ref().unwrap().filename().sv(), tr_pathbuf::new__2((&tmpdir, &b'/', found.as_ref().unwrap().subpath())).sv(), false, error.as_deref_mut()) {
//|                 return;
                    return;
//|             }
                }
//|         }
            } }
//|     }
            idx = idx.wrapping_add(1); } }
//|
//|     // Make a list of the top-level torrent files & folders
//|     // because we'll need it below in the 'remove junk' phase
//|     auto const path = tr_pathbuf{ parent, '/', tmpdir_prefix };
        let path = tr_pathbuf::new__2((&parent, &b'/', &tmpdir_prefix));
//|     auto top_files = std::set<std::string>{ std::string{ path } };
        let mut top_files: std::collections::BTreeSet<Vec<u8>> = std::collections::BTreeSet::from([path.sv().to_vec()]);
//|     depth_first_walk(
//|         tmpdir,
//|         [&parent, &tmpdir, &top_files](char const* filename)
//|         {
        let mut top_files_visitor = |filename: &[u8]| {
//|             if (tmpdir != filename)
//|             {
            if tmpdir.sv() != filename {
//|                 top_files.emplace(tr_pathbuf{ parent, '/', tr_sys_path_basename(filename) });
                top_files.insert(tr_pathbuf::new__2((&parent, &b'/', tr_sys_path_basename(filename, None))).sv().to_vec());
//|             }
            }
//|         },
        };
//|         1);
        depth_first_walk(tmpdir.sv(), &mut top_files_visitor, Some(1));
//|
//|     auto const func_wrapper = [&tmpdir, &func](char const* filename)
//|     {
        let mut func_wrapper = |filename: &[u8]| {
//|         if (tmpdir != filename)
//|         {
            if tmpdir.sv() != filename {
//|             func(filename);
                func(filename);
//|         }
            }
//|     };
        };
//|
//|     // Remove the tmpdir.
//|     // Since `func` might send files to a recycle bin, try to preserve
//|     // the folder hierarchy by removing top-level files & folders first.
//|     // But that can fail -- e.g. `func` might refuse to remove nonempty
//|     // directories -- so plan B is to remove everything bottom-up.
//|     depth_first_walk(tmpdir, func_wrapper, 1);
        depth_first_walk(tmpdir.sv(), &mut func_wrapper, Some(1));
//|     depth_first_walk(tmpdir, func_wrapper);
        depth_first_walk(tmpdir.sv(), &mut func_wrapper, None);
//|     tr_sys_path_remove(tmpdir);
        tr_sys_path_remove__2(&tmpdir, None);
//|
//|     // OK we've removed the local data.
//|     // What's left are empty folders, junk, and user-generated files.
//|     // Remove the first two categories and leave the third alone.
//|     auto const remove_junk = [](char const* filename)
//|     {
        let mut remove_junk = |filename: &[u8]| {
//|         if (is_empty_folder(filename) || is_junk_file(filename))
//|         {
            if is_empty_folder(filename) || is_junk_file(filename) {
//|             tr_sys_path_remove(filename);
                tr_sys_path_remove(shim::c_str(filename).as_ptr(), None);
//|         }
            }
//|     };
        };
//|     for (auto const& filename : top_files)
//|     {
        for filename in top_files.iter() {
//|         depth_first_walk(filename.c_str(), remove_junk);
            depth_first_walk(filename, &mut remove_junk, None);
//|     }
        }
//| }
    }
}
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| // `is_unix_reserved_file` and `is_win32_reserved_file` kept as `maybe_unused`
//| // for potential support of different filesystems on the same OS
//| [[nodiscard, maybe_unused]] bool is_unix_reserved_file(std::string_view in) noexcept
//| {
fn is_unix_reserved_file(r#in: &[u8]) -> bool {
//|     static auto constexpr ReservedNames = std::array<std::string_view, 2>{
//|         "."sv,
//|         ".."sv,
//|     };
    const ReservedNames: [&[u8]; 2] = [sv!("."), sv!("..")];
//|     return (std::find(std::begin(ReservedNames), std::end(ReservedNames), in) != std::end(ReservedNames));
    return ReservedNames.iter().position(|e| *e == r#in).is_some();
//| }
}
//|
//| // https://docs.microsoft.com/en-us/windows/win32/fileio/naming-a-file
//| // Do not use the following reserved names for the name of a file:
//| // CON, PRN, AUX, NUL, COM1, COM2, COM3, COM4, COM5, COM6, COM7, COM8,
//| // COM9, LPT1, LPT2, LPT3, LPT4, LPT5, LPT6, LPT7, LPT8, and LPT9.
//| // Also avoid these names followed immediately by an extension;
//| // for example, NUL.txt is not recommended.
//| [[nodiscard, maybe_unused]] bool is_win32_reserved_file(std::string_view in) noexcept
//| {
fn is_win32_reserved_file(r#in: &[u8]) -> bool {
//|     if (std::empty(in))
//|     {
    if r#in.is_empty() {
//|         return false;
        return false;
//|     }
    }
//|
//|     // Shortcut to avoid extra work below.
//|     // All the paths below involve filenames that begin with one of these chars
//|     static auto constexpr ReservedFilesBeginWithOneOf = "ACLNP"sv;
    const ReservedFilesBeginWithOneOf: &[u8] = sv!("ACLNP");
//|     if (ReservedFilesBeginWithOneOf.find(toupper(in.front())) == std::string_view::npos)
//|     {
    if sv_find(ReservedFilesBeginWithOneOf, &toupper(r#in[0])) == usize::MAX {
//|         return false;
        return false;
//|     }
    }
//|
//|     auto in_upper = tr_pathbuf{ in };
    let mut in_upper = tr_pathbuf::new__2((&r#in,));
//|     std::transform(std::begin(in_upper), std::end(in_upper), std::begin(in_upper), [](auto ch) { return toupper(ch); });
    {
        let mut upper = tr_pathbuf::new();
        for &ch in in_upper.sv() { upper.push_back(&toupper(ch)); }
        in_upper = upper;
    }
//|     auto const in_upper_sv = in_upper.sv();
    let in_upper_sv = in_upper.sv();
//|
//|     static auto constexpr ReservedNames = std::array<std::string_view, 22>{
//|         "AUX"sv,  "CON"sv,  "NUL"sv,  "PRN"sv, //
//|         "COM1"sv, "COM2"sv, "COM3"sv, "COM4"sv, "COM5"sv, "COM6"sv, "COM7"sv, "COM8"sv, "COM9"sv, //
//|         "LPT1"sv, "LPT2"sv, "LPT3"sv, "LPT4"sv, "LPT5"sv, "LPT6"sv, "LPT7"sv, "LPT8"sv, "LPT9"sv, //
//|     };
    const ReservedNames: [&[u8]; 22] = [sv!("AUX"), sv!("CON"), sv!("NUL"), sv!("PRN"), sv!("COM1"), sv!("COM2"), sv!("COM3"), sv!("COM4"), sv!("COM5"), sv!("COM6"), sv!("COM7"), sv!("COM8"), sv!("COM9"), sv!("LPT1"), sv!("LPT2"), sv!("LPT3"), sv!("LPT4"), sv!("LPT5"), sv!("LPT6"), sv!("LPT7"), sv!("LPT8"), sv!("LPT9")];
//|     if (std::find(std::begin(ReservedNames), std::end(ReservedNames), in_upper_sv) != std::end(ReservedNames))
//|     {
    if ReservedNames.iter().position(|e| *e == in_upper_sv).is_some() {
//|         return true;
        return true;
//|     }
    }
//|
//|     static auto constexpr ReservedPrefixes = std::array<std::string_view, 22>{
//|         "AUX."sv,  "CON."sv,  "NUL."sv,  "PRN."sv, //
//|         "COM1."sv, "COM2."sv, "COM3."sv, "COM4."sv, "COM5."sv, "COM6."sv, "COM7."sv, "COM8."sv, "COM9."sv, //
//|         "LPT1."sv, "LPT2."sv, "LPT3."sv, "LPT4."sv, "LPT5."sv, "LPT6."sv, "LPT7."sv, "LPT8."sv, "LPT9."sv, //
//|     };
    const ReservedPrefixes: [&[u8]; 22] = [sv!("AUX."), sv!("CON."), sv!("NUL."), sv!("PRN."), sv!("COM1."), sv!("COM2."), sv!("COM3."), sv!("COM4."), sv!("COM5."), sv!("COM6."), sv!("COM7."), sv!("COM8."), sv!("COM9."), sv!("LPT1."), sv!("LPT2."), sv!("LPT3."), sv!("LPT4."), sv!("LPT5."), sv!("LPT6."), sv!("LPT7."), sv!("LPT8."), sv!("LPT9.")];
//|     return std::any_of(
//|         std::begin(ReservedPrefixes),
//|         std::end(ReservedPrefixes),
//|         [in_upper_sv](auto const& prefix) { return tr_strv_starts_with(in_upper_sv, prefix); });
    return ReservedPrefixes.iter().any(move |prefix| tr_strv_starts_with__2(in_upper_sv, *prefix));
//| }
}
//|
//| [[nodiscard]] bool is_reserved_file(std::string_view in, bool os_specific) noexcept
//| {
fn is_reserved_file(r#in: &[u8], os_specific: bool) -> bool {
//|     if (!os_specific)
//|     {
    if !os_specific {
//|         return is_unix_reserved_file(in) || is_win32_reserved_file(in);
        return is_unix_reserved_file(r#in) || is_win32_reserved_file(r#in);
//|     }
    }
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     return is_win32_reserved_file(in);
//| #else
// [no-equivalent: preprocessor directive]
//|     return is_unix_reserved_file(in);
    return is_unix_reserved_file(r#in);
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| // `is_unix_reserved_char` and `is_win32_reserved_char` kept as `maybe_unused`
//| // for potential support of different filesystems on the same OS
//| [[nodiscard, maybe_unused]] auto constexpr is_unix_reserved_char(unsigned char ch) noexcept
//| {
fn is_unix_reserved_char(ch: u8) -> bool {
//|     return ch == '/';
    return (ch as i32) == (b'/' as i32);
//| }
}
//|
//| // https://docs.microsoft.com/en-us/windows/desktop/FileIO/naming-a-file
//| // Use any character in the current code page for a name, including Unicode
//| // characters and characters in the extended character set (128–255),
//| // except for the following:
//| [[nodiscard, maybe_unused]] auto constexpr is_win32_reserved_char(unsigned char ch) noexcept
//| {
fn is_win32_reserved_char(ch: u8) -> bool {
//|     switch (ch)
//|     {
    match ch {
//|     case '"':
//|     case '*':
//|     case '/':
//|     case ':':
//|     case '<':
//|     case '>':
//|     case '?':
//|     case '\\':
//|     case '|':
        b'"' | b'*' | b'/' | b':' | b'<' | b'>' | b'?' | b'\\' | b'|' => {
//|         return true;
            return true;
        }
//|     default:
        _ => {
//|         return ch <= 31;
            return (ch as i32) <= 31;
        }
//|     }
    }
//| }
}
//|
//| [[nodiscard]] auto constexpr is_reserved_char(unsigned char ch, bool os_specific) noexcept
//| {
fn is_reserved_char(ch: u8, os_specific: bool) -> bool {
//|     if (!os_specific)
//|     {
    if !os_specific {
//|         return is_unix_reserved_char(ch) || is_win32_reserved_char(ch);
        return is_unix_reserved_char(ch) || is_win32_reserved_char(ch);
//|     }
    }
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     return is_win32_reserved_char(ch);
//| #else
// [no-equivalent: preprocessor directive]
//|     return is_unix_reserved_char(ch);
    return is_unix_reserved_char(ch);
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| // https://en.wikipedia.org/wiki/Filename#Comparison_of_filename_limitations
//| void append_sanitized_component(std::string_view in, tr_pathbuf& out, bool os_specific)
//| {
fn append_sanitized_component(r#in: &[u8], out: &mut tr_pathbuf, os_specific: bool) {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     // remove leading and trailing spaces
//|     in = tr_strv_strip(in);
//|
//|     // remove trailing periods
//|     while (tr_strv_ends_with(in, '.'))
//|     {
//|         in.remove_suffix(1);
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     // replace reserved filenames with an underscore
//|     if (is_reserved_file(in, os_specific))
//|     {
    if is_reserved_file(r#in, os_specific) {
//|         out.append('_');
        out.append(&b'_');
//|     }
    }
//|
//|     // replace reserved characters with an underscore
//|     auto const add_char = [os_specific](auto ch)
//|     {
    let add_char = move |ch: u8| -> u8 {
//|         return is_reserved_char(ch, os_specific) ? '_' : ch;
        return if is_reserved_char(ch, os_specific) { b'_' } else { ch };
//|     };
    };
//|     std::transform(std::begin(in), std::end(in), std::back_inserter(out), add_char);
    for c in r#in { out.push_back(&add_char(*c)); }
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_torrent_files::sanitize_subpath(std::string_view path, tr_pathbuf& append_me, bool os_specific)
//| {
impl tr_torrent_files {
    pub fn sanitize_subpath(mut path: &[u8], append_me: &mut tr_pathbuf, os_specific: bool) {
//|     auto segment = std::string_view{};
        let mut segment: &[u8] = b"";
//|     while (tr_strv_sep(&path, &segment, '/'))
//|     {
        while tr_strv_sep__4(&mut path, &mut segment, b'/') {
//|         append_sanitized_component(segment, append_me, os_specific);
            append_sanitized_component(segment, append_me, os_specific);
//|         append_me.append('/');
            append_me.append(&b'/');
//|     }
        }
//|
//|     if (auto const n = std::size(append_me); n > 0)
//|     {
        { let n = append_me.size(); if n > 0 {
//|         append_me.resize(n - 1); // remove trailing slash
            // [upstream-bug: UB-torrent_files-002]
            // [deviation: torrent_files.010] strip only the '/' the loop appended, never caller data
            if append_me.sv().last() == Some(&b'/') { append_me.resize(n.wrapping_sub(1)); }
//|     }
        } }
//| }
    }
}

/// BUG-55c (A07-B9): `find` and `has_any_local_data` take a slice, so a raw pointer plus a count cannot be passed.
///
/// ```compile_fail,E0308
/// use libtransmission::torrent_files::tr_torrent_files;
/// fn f(files: &tr_torrent_files, paths: *const &[u8]) {
///     files.find(0, paths, 1);
/// }
/// ```
///
/// ```compile_fail,E0308
/// use libtransmission::torrent_files::tr_torrent_files;
/// fn f(files: &tr_torrent_files, paths: *const &[u8]) {
///     files.has_any_local_data(paths, 1);
/// }
/// ```
///
/// The slice form compiles:
///
/// ```
/// use libtransmission::torrent_files::tr_torrent_files;
/// fn f(files: &tr_torrent_files, paths: &[&[u8]]) {
///     let _ = files.find(0, paths);
///     let _ = files.has_any_local_data(paths);
/// }
/// ```
#[allow(dead_code)]
const BUG55C_TORRENT_FILES_API_DOC: () = ();

// UNS-11 golden test (Rust-only): the reserved-name check is case-insensitive (pins toupper).
#[cfg(test)]
mod uns11_toupper_tests {
    use super::*;

    #[test]
    fn toupper_and_reserved_names_are_ascii_case_insensitive() {
        for ch in 0u8..=255 {
            let expect = if ch.is_ascii_lowercase() { ch - 32 } else { ch };
            assert_eq!(toupper(ch), expect, "byte {ch:#x}");
        }
        assert_eq!(is_win32_reserved_file(b"con"), is_win32_reserved_file(b"CON"));
        assert_eq!(is_win32_reserved_file(b"Nul.txt"), is_win32_reserved_file(b"NUL.TXT"));
        assert_eq!(is_win32_reserved_file(b"notreserved"), false);
    }
}
