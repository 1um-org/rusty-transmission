use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/open-files.h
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
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // for uintX_t
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <utility>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/file.h" // tr_sys_file_t
use crate::file::*;
//| #include "libtransmission/lru-cache.h"
use crate::lru_cache::*;
//|
//| // A pool of open files that are cached while reading / writing torrents' data
//| class tr_open_files
//| {
//| public:
// [no-equivalent: access specifier]
//|     enum class Preallocation : uint8_t
//|     {
//|         None,
impl tr_open_files__Preallocation {
    pub const None: tr_open_files__Preallocation = tr_open_files__Preallocation(0);
}
//|         Sparse,
impl tr_open_files__Preallocation {
    pub const Sparse: tr_open_files__Preallocation = tr_open_files__Preallocation(tr_open_files__Preallocation::None.0 + 1);
}
//|         Full
impl tr_open_files__Preallocation {
    pub const Full: tr_open_files__Preallocation = tr_open_files__Preallocation(tr_open_files__Preallocation::Sparse.0 + 1);
}
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_open_files__Preallocation(pub u8);
//|
//|     [[nodiscard]] std::optional<tr_sys_file_t> get(tr_torrent_id_t tor_id, tr_file_index_t file_num, bool writable);
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] std::optional<tr_sys_file_t> get(
//|         tr_torrent_id_t tor_id,
//|         tr_file_index_t file_num,
//|         bool writable,
//|         std::string_view filename,
//|         Preallocation allocation,
//|         uint64_t file_size);
// [no-equivalent: declaration; definition in source section]
//|
//|     void close_all();
// [no-equivalent: declaration; definition in source section]
//|     void close_torrent(tr_torrent_id_t tor_id);
// [no-equivalent: declaration; definition in source section]
//|     void close_file(tr_torrent_id_t tor_id, tr_file_index_t file_num);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     using Key = std::pair<tr_torrent_id_t, tr_file_index_t>;
pub type tr_open_files__Key = (tr_torrent_id_t, tr_file_index_t);
//|
//|     [[nodiscard]] static Key make_key(tr_torrent_id_t tor_id, tr_file_index_t file_num) noexcept
//|     {
impl tr_open_files {
    fn make_key(tor_id: tr_torrent_id_t, file_num: tr_file_index_t) -> tr_open_files__Key {
//|         return std::make_pair(tor_id, file_num);
        return (tor_id, file_num);
//|     }
    }
}
//|
//|     struct Val
//|     {
//|         Val() noexcept = default;
impl tr_open_files__Val {
    pub fn new() -> Self {
        Self { fd_: TR_BAD_SYS_FILE, writable_: false }
    }
}
//|         Val(Val const&) = delete;
// [no-equivalent: deleted special member]
//|         Val& operator=(Val const&) = delete;
// [no-equivalent: deleted special member]
//|         Val(Val&& that) noexcept
//|         {
impl tr_open_files__Val {
    pub fn new_move(that: &mut Self) -> Self {
        let mut this = Self { fd_: TR_BAD_SYS_FILE, writable_: false };
//|             *this = std::move(that);
        this.operator_move_assign(that);
//|         }
        this
    }
}
//|         Val& operator=(Val&& that) noexcept
//|         {
impl tr_open_files__Val {
    pub fn operator_move_assign(&mut self, that: &mut Self) -> &mut Self {
//|             std::swap(this->fd_, that.fd_);
        std::mem::swap(&mut self.fd_, &mut that.fd_);
//|             std::swap(this->writable_, that.writable_);
        std::mem::swap(&mut self.writable_, &mut that.writable_);
//|             return *this;
        return self;
//|         }
    }
}
//|         ~Val();
// [no-equivalent: declaration; definition in source section]
//|
//|         tr_sys_file_t fd_ = TR_BAD_SYS_FILE;
// [no-equivalent: field; see struct tr_open_files__Val below]
//|         bool writable_ = false;
// [no-equivalent: field; see struct tr_open_files__Val below]
//|     };
#[repr(C)]
#[derive(Debug)]
pub struct tr_open_files__Val {
    pub fd_: tr_sys_file_t,
    pub writable_: bool,
}
impl Default for tr_open_files__Val {
    fn default() -> Self { Self::new() }
}
//|
//|     static constexpr size_t MaxOpenFiles = 32U;
impl tr_open_files {
    const MaxOpenFiles: usize = 32;
}
//|     tr_lru_cache<Key, Val, MaxOpenFiles> pool_;
// [no-equivalent: field; see struct tr_open_files below]
//| };
#[repr(C)]
pub struct tr_open_files {
    pool_: tr_lru_cache<tr_open_files__Key, tr_open_files__Val, { tr_open_files::MaxOpenFiles }>,
}
impl tr_open_files {
    pub fn new() -> Self {
        Self { pool_: tr_lru_cache::new() }
    }
}
impl Default for tr_open_files {
    fn default() -> Self { Self::new() }
}

//@ upstream: libtransmission/open-files.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // std::min
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t, uint64_t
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
//| #include "libtransmission/error-types.h"
use crate::error_types::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
// [no-equivalent: already imported]
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/open-files.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h" // _()
use crate::utils::*;
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| [[nodiscard]] auto is_open(tr_sys_file_t fd) noexcept
//| {
fn is_open(fd: tr_sys_file_t) -> bool {
//|     return fd != TR_BAD_SYS_FILE;
    return fd != TR_BAD_SYS_FILE;
//| }
}
//|
//| bool preallocate_file_sparse(tr_sys_file_t fd, uint64_t length, tr_error* error)
//| {
fn preallocate_file_sparse(fd: tr_sys_file_t, length: u64, mut error: Option<&mut tr_error>) -> bool {
//|     if (length == 0U)
//|     {
    if length == 0 {
//|         return true;
        return true;
//|     }
    }
//|
//|     auto local_error = tr_error{};
    let mut local_error = tr_error::new();
//|
//|     if (tr_sys_file_preallocate(fd, length, TR_SYS_FILE_PREALLOC_SPARSE, &local_error))
//|     {
    if tr_sys_file_preallocate(fd, length, TR_SYS_FILE_PREALLOC_SPARSE.0 as i32, Some(&mut local_error)) {
//|         return true;
        return true;
//|     }
    }
//|
//|     tr_logAddDebug(fmt::format("Fast preallocation failed: {} ({})", local_error.message(), local_error.code()));
// [deviation: open_files.001]
    tr_logAddDebug!(bformat!("Fast preallocation failed: {} ({})", B(local_error.message()), local_error.code()));
//|
//|     if (!tr_error_is_enospc(local_error.code()))
//|     {
    if !tr_error_is_enospc(local_error.code()) {
//|         static char constexpr Zero = '\0';
        const Zero: u8 = 0;
//|
//|         local_error = {};
        local_error = tr_error::new();
//|
//|         /* fallback: the old-style seek-and-write */
//|         if (tr_sys_file_write_at(fd, &Zero, 1, length - 1, nullptr, &local_error) &&
//|             tr_sys_file_truncate(fd, length, &local_error))
//|         {
        if tr_sys_file_write_at(fd, &Zero as *const u8 as *const c_void, 1, length.wrapping_sub(1), None, Some(&mut local_error))
            && tr_sys_file_truncate(fd, length, Some(&mut local_error))
        {
//|             return true;
            return true;
//|         }
        }
//|
//|         tr_logAddDebug(fmt::format("Fast prellocation fallback failed: {} ({})", local_error.message(), local_error.code()));
// [deviation: open_files.002]
        tr_logAddDebug!(bformat!("Fast prellocation fallback failed: {} ({})", B(local_error.message()), local_error.code()));
//|     }
    }
//|
//|     if (error != nullptr)
//|     {
    if error.is_some() {
//|         *error = std::move(local_error);
        *error.as_deref_mut().unwrap() = local_error;
//|     }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool preallocate_file_full(tr_sys_file_t fd, uint64_t length, tr_error* error)
//| {
fn preallocate_file_full(fd: tr_sys_file_t, mut length: u64, mut error: Option<&mut tr_error>) -> bool {
//|     if (length == 0U)
//|     {
    if length == 0 {
//|         return true;
        return true;
//|     }
    }
//|
//|     auto local_error = tr_error{};
    let mut local_error = tr_error::new();
//|
//|     if (tr_sys_file_preallocate(fd, length, 0, &local_error))
//|     {
    if tr_sys_file_preallocate(fd, length, 0, Some(&mut local_error)) {
//|         return true;
        return true;
//|     }
    }
//|
//|     tr_logAddDebug(fmt::format("Full preallocation failed: {} ({})", local_error.message(), local_error.code()));
// [deviation: open_files.003]
    tr_logAddDebug!(bformat!("Full preallocation failed: {} ({})", B(local_error.message()), local_error.code()));
//|
//|     if (!tr_error_is_enospc(local_error.code()))
//|     {
    if !tr_error_is_enospc(local_error.code()) {
//|         auto buf = std::array<uint8_t, 4096>{};
        let mut buf: [u8; 4096] = [0; 4096];
//|         bool success = true;
        let mut success: bool = true;
//|
//|         local_error = {};
        local_error = tr_error::new();
//|
//|         /* fallback: the old-fashioned way */
//|         while (success && length > 0)
//|         {
        while success && length > 0 {
//|             uint64_t const this_pass = std::min(length, uint64_t{ std::size(buf) });
            let this_pass: u64 = std::cmp::min(length, buf.len() as u64);
//|             uint64_t bytes_written = 0;
            let mut bytes_written: u64 = 0;
//|             success = tr_sys_file_write(fd, std::data(buf), this_pass, &bytes_written, &local_error);
            success = tr_sys_file_write(fd, buf.as_ptr() as *const c_void, this_pass, Some(&mut bytes_written), Some(&mut local_error));
            // [deviation: open_files.011]
            // [p6-fix: BUG-36] a 0-byte write makes no progress: fail instead of looping forever
            if success && bytes_written == 0 {
                local_error.set_from_errno(libc::EIO);
                success = false;
            }
//|             length -= bytes_written;
            length = length.wrapping_sub(bytes_written);
//|         }
        }
//|
//|         if (success)
//|         {
        if success {
//|             return true;
            return true;
//|         }
        }
//|
//|         tr_logAddDebug(fmt::format("Full preallocation fallback failed: {} ({})", local_error.message(), local_error.code()));
// [deviation: open_files.004]
        tr_logAddDebug!(bformat!("Full preallocation fallback failed: {} ({})", B(local_error.message()), local_error.code()));
//|     }
    }
//|
//|     if (error != nullptr)
//|     {
    if error.is_some() {
//|         *error = std::move(local_error);
        *error.as_deref_mut().unwrap() = local_error;
//|     }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| // ---
//|
//| std::optional<tr_sys_file_t> tr_open_files::get(tr_torrent_id_t tor_id, tr_file_index_t file_num, bool writable)
//| {
impl tr_open_files {
    pub fn get(&mut self, tor_id: tr_torrent_id_t, file_num: tr_file_index_t, writable: bool) -> Option<tr_sys_file_t> {
//|     if (auto* const found = pool_.get(make_key(tor_id, file_num)); found != nullptr)
//|     {
        {
            let found: *mut tr_open_files__Val = self.pool_.get(&Self::make_key(tor_id, file_num));
            if !found.is_null() {
//|         if (writable && !found->writable_)
//|         {
                // SAFETY: found is non-null and points into self.pool_, as returned by get().
                if writable && !unsafe { (*found).writable_ } {
//|             return {};
                    return None;
//|         }
                }
//|
//|         return found->fd_;
                // SAFETY: found is non-null and points into self.pool_, as returned by get().
                return Some(unsafe { (*found).fd_ });
//|     }
            }
        }
//|
//|     return {};
        return None;
//| }
    }
}
//|
//| std::optional<tr_sys_file_t> tr_open_files::get(
//|     tr_torrent_id_t tor_id,
//|     tr_file_index_t file_num,
//|     bool writable,
//|     std::string_view filename_in,
//|     Preallocation allocation,
//|     uint64_t file_size)
//| {
impl tr_open_files {
    pub fn get__2(&mut self, tor_id: tr_torrent_id_t, file_num: tr_file_index_t, mut writable: bool, filename_in: &[u8], allocation: tr_open_files__Preallocation, file_size: u64) -> Option<tr_sys_file_t> {
//|     // is there already an entry
//|     auto key = make_key(tor_id, file_num);
        let key = Self::make_key(tor_id, file_num);
//|     if (auto* const found = pool_.get(key); found != nullptr)
//|     {
        {
            let found: *mut tr_open_files__Val = self.pool_.get(&key);
            if !found.is_null() {
//|         if (!writable || found->writable_)
//|         {
                // SAFETY: found is non-null and points into self.pool_, as returned by get().
                if !writable || unsafe { (*found).writable_ } {
//|             return found->fd_;
                    // SAFETY: found is non-null and points into self.pool_, as returned by get().
                    return Some(unsafe { (*found).fd_ });
//|         }
                }
//|
//|         pool_.erase(key); // close so we can re-open as writable
                self.pool_.erase(&key);
//|     }
            }
        }
//|
//|     // create subfolders, if any
//|     auto const filename = tr_pathbuf{ filename_in };
        let filename = tr_pathbuf::new__2((&filename_in,));
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     if (writable)
//|     {
        if writable {
//|         auto dir = tr_pathbuf{ filename.sv() };
            let mut dir = tr_pathbuf::new__2((&filename.sv(),));
//|         dir.popdir();
            dir.popdir();
//|         if (!tr_sys_dir_create(dir, TR_SYS_DIR_CREATE_PARENTS, 0777, &error))
//|         {
            if !tr_sys_dir_create__2(&dir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, Some(&mut error)) {
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't create '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", dir),
//|                     fmt::arg("error", error.message()),
//|                     fmt::arg("error_code", error.code())));
// [deviation: open_files.005]
                tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't create '{path}': {error} ({error_code})"), &[("path", &B(dir.sv()) as &dyn std::fmt::Display), ("error", &B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|             return {};
                return None;
//|         }
            }
//|     }
        }
//|
//|     auto const info = tr_sys_path_get_info(filename);
        let info = tr_sys_path_get_info(filename.sv(), 0, None);
//|     bool const already_existed = info && info->isFile();
        let already_existed: bool = info.is_some() && info.as_ref().unwrap().isFile();
//|
//|     // we need write permissions to resize the file
//|     bool const resize_needed = already_existed && (file_size < info->size);
        let resize_needed: bool = already_existed && (file_size < info.as_ref().unwrap().size);
//|     writable |= resize_needed;
        writable |= resize_needed;
//|
//|     // open the file
//|     int flags = writable ? (TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE) : 0;
        let mut flags: i32 = if writable { (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) } else { 0 };
//|     flags |= TR_SYS_FILE_READ;
        flags |= TR_SYS_FILE_READ.0 as i32;
//|     auto const fd = tr_sys_file_open(filename, flags, 0666, &error);
        // [deviation: open_files.010]
        // [p6-fix: BUG-36] O_CREAT|O_EXCL decides already_existed: the stat above can race with another creator
        let mut already_existed = already_existed;
        let mut fd: tr_sys_file_t = TR_BAD_SYS_FILE;
        if writable && !already_existed {
            let mut excl_error = tr_error::new();
            fd = tr_sys_file_open(filename.operator_auto() as *const c_char, flags | (TR_SYS_FILE_EXCL.0 as i32), 0o666, Some(&mut excl_error));
            if fd == TR_BAD_SYS_FILE && excl_error.code() == libc::EEXIST {
                already_existed = true;
            }
        }
        if fd == TR_BAD_SYS_FILE {
            fd = tr_sys_file_open(filename.operator_auto() as *const c_char, flags, 0o666, Some(&mut error));
        }
//|     if (!is_open(fd))
//|     {
        if !is_open(fd) {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't open '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
// [deviation: open_files.006]
            tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't open '{path}': {error} ({error_code})"), &[("path", &B(filename.sv()) as &dyn std::fmt::Display), ("error", &B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|         return {};
            return None;
//|     }
        }
//|
//|     if (writable && !already_existed && allocation != Preallocation::None)
//|     {
        if writable && !already_existed && allocation != tr_open_files__Preallocation::None {
//|         bool success = false;
            let mut success: bool = false;
//|         char const* type = nullptr;
            let mut r#type: *const c_char = std::ptr::null();
//|
//|         if (allocation == Preallocation::Full)
//|         {
            if allocation == tr_open_files__Preallocation::Full {
//|             success = preallocate_file_full(fd, file_size, &error);
                success = preallocate_file_full(fd, file_size, Some(&mut error));
//|             type = "full";
                r#type = c"full".as_ptr();
//|         }
//|         else if (allocation == Preallocation::Sparse)
//|         {
            } else if allocation == tr_open_files__Preallocation::Sparse {
//|             success = preallocate_file_sparse(fd, file_size, &error);
                success = preallocate_file_sparse(fd, file_size, Some(&mut error));
//|             type = "sparse";
                r#type = c"sparse".as_ptr();
//|         }
            }
//|
//|         TR_ASSERT(type != nullptr);
            TR_ASSERT!(!r#type.is_null());
//|
//|         if (!success)
//|         {
            if !success {
//|             tr_logAddError(
//|                 fmt::format(
//|                     fmt::runtime(_("Couldn't preallocate '{path}': {error} ({error_code})")),
//|                     fmt::arg("path", filename),
//|                     fmt::arg("error", error.message()),
//|                     fmt::arg("error_code", error.code())));
// [deviation: open_files.007]
                tr_logAddError!(shim::fmt_runtime(__!(b"Couldn't preallocate '{path}': {error} ({error_code})"), &[("path", &B(filename.sv()) as &dyn std::fmt::Display), ("error", &B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|             tr_sys_file_close(fd);
                tr_sys_file_close(fd, None);
//|             return {};
                return None;
//|         }
            }
//|
//|         tr_logAddDebug(fmt::format("Preallocated file '{}' ({}, size: {})", filename, type, file_size));
// [deviation: open_files.008]
            // SAFETY: r#type is the non-null C string literal assigned above.
            tr_logAddDebug!(bformat!("Preallocated file '{}' ({}, size: {})", B(filename.sv()), B(unsafe { shim::cstr_to_sv(r#type) }), file_size));
//|     }
        }
//|
//|     // If the file already exists and it's too large, truncate it.
//|     // This is a fringe case that happens if a torrent's been updated
//|     // and one of the updated torrent's files is smaller.
//|     // https://trac.transmissionbt.com/ticket/2228
//|     // https://bugs.launchpad.net/ubuntu/+source/transmission/+bug/318249
//|     if (resize_needed && !tr_sys_file_truncate(fd, file_size, &error))
//|     {
        if resize_needed && !tr_sys_file_truncate(fd, file_size, Some(&mut error)) {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't truncate '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
// [deviation: open_files.009]
            tr_logAddWarn!(shim::fmt_runtime(__!(b"Couldn't truncate '{path}': {error} ({error_code})"), &[("path", &B(filename.sv()) as &dyn std::fmt::Display), ("error", &B(error.message()) as &dyn std::fmt::Display), ("error_code", &error.code() as &dyn std::fmt::Display)]));
//|         tr_sys_file_close(fd);
            tr_sys_file_close(fd, None);
//|         return {};
            return None;
//|     }
        }
//|
//|     // cache it
//|     auto& entry = pool_.add(std::move(key));
        let entry = self.pool_.add(key);
//|     entry.fd_ = fd;
        entry.fd_ = fd;
//|     entry.writable_ = writable;
        entry.writable_ = writable;
//|
//|     return fd;
        return Some(fd);
//| }
    }
}
//|
//| void tr_open_files::close_all()
//| {
impl tr_open_files {
    pub fn close_all(&mut self) {
//|     pool_.clear();
        self.pool_.clear();
//| }
    }
}
//|
//| void tr_open_files::close_torrent(tr_torrent_id_t tor_id)
//| {
impl tr_open_files {
    pub fn close_torrent(&mut self, tor_id: tr_torrent_id_t) {
//|     pool_.erase_if([&tor_id](Key const& key, Val const& /*unused*/) { return key.first == tor_id; });
        self.pool_.erase_if(&mut |key: &tr_open_files__Key, _: &tr_open_files__Val| key.0 == tor_id);
//| }
    }
}
//|
//| void tr_open_files::close_file(tr_torrent_id_t tor_id, tr_file_index_t file_num)
//| {
impl tr_open_files {
    pub fn close_file(&mut self, tor_id: tr_torrent_id_t, file_num: tr_file_index_t) {
//|     pool_.erase(make_key(tor_id, file_num));
        self.pool_.erase(&Self::make_key(tor_id, file_num));
//| }
    }
}
//|
//| tr_open_files::Val::~Val()
//| {
impl Drop for tr_open_files__Val {
    fn drop(&mut self) {
//|     if (is_open(fd_))
//|     {
        if is_open(self.fd_) {
//|         tr_sys_file_close(fd_);
            tr_sys_file_close(self.fd_, None);
//|     }
        }
//| }
    }
}
