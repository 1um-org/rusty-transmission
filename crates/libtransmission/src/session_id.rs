use crate::*;
use std::cell::Cell;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/session-id.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // for size_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <ctime> // for time_t
// [no-equivalent: #include of C/C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/file.h" // tr_sys_file_t
use crate::file::*;
//|
//| class tr_session_id
//| {
//| public:
// [no-equivalent: access specifier]
//|     using current_time_func_t = time_t (*)();
pub type tr_session_id__current_time_func_t = Option<fn() -> i64>;
//|
//|     explicit tr_session_id(current_time_func_t get_current_time)
//|         : get_current_time_{ get_current_time }
//|     {
impl tr_session_id {
    pub fn new(get_current_time: tr_session_id__current_time_func_t) -> Self {
        let mut this = Self {
            get_current_time_: get_current_time,
            current_value_: Cell::new([0u8; tr_session_id::SessionIdSize + 1]),
            previous_value_: Cell::new([0u8; tr_session_id::SessionIdSize + 1]),
            current_lock_file_: Cell::new(TR_BAD_SYS_FILE),
            previous_lock_file_: Cell::new(TR_BAD_SYS_FILE),
            expires_at_: Cell::new(0),
        };
//|     }
        this
    }
}
//|
//|     tr_session_id(tr_session_id&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_session_id(tr_session_id const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_session_id& operator=(tr_session_id&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_session_id& operator=(tr_session_id const&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_session_id();
// [no-equivalent: declaration; definition in source section]
//|
//|     /**
//|      * Check if session ID corresponds to session running on the same machine as
//|      * the caller.
//|      *
//|      * This is useful for various behavior alterations, such as transforming
//|      * relative paths to absolute before passing through RPC, or presenting
//|      * different UI for local and remote sessions.
//|      */
//|     [[nodiscard]] static bool is_local(std::string_view session_id) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//|     // current session identifier
//|     [[nodiscard]] std::string_view sv() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|     [[nodiscard]] char const* c_str() const noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     static auto constexpr SessionIdSize = size_t{ 48 };
impl tr_session_id {
    const SessionIdSize: usize = 48;
}
//|     static auto constexpr SessionIdDurationSec = time_t{ 60 * 60 }; /* expire in an hour */
impl tr_session_id {
    const SessionIdDurationSec: i64 = 60 * 60;
}
//|
//|     using session_id_t = std::array<char, SessionIdSize + 1>; // add one for '\0'
pub type tr_session_id__session_id_t = [u8; tr_session_id::SessionIdSize + 1];
//|     [[nodiscard]] static session_id_t make_session_id();
// [no-equivalent: declaration; definition in source section]
//|
//|     current_time_func_t const get_current_time_;
// [no-equivalent: field; see struct tr_session_id below]
//|
//|     mutable session_id_t current_value_ = {};
// [no-equivalent: field; see struct tr_session_id below]
//|     mutable session_id_t previous_value_ = {};
// [no-equivalent: field; see struct tr_session_id below]
//|     mutable tr_sys_file_t current_lock_file_ = TR_BAD_SYS_FILE;
// [no-equivalent: field; see struct tr_session_id below]
//|     mutable tr_sys_file_t previous_lock_file_ = TR_BAD_SYS_FILE;
// [no-equivalent: field; see struct tr_session_id below]
//|     mutable time_t expires_at_ = 0;
// [no-equivalent: field; see struct tr_session_id below]
//| };
// [gap: drop order]
// [deviation: session_id.004]
#[repr(C)]
pub struct tr_session_id {
    expires_at_: Cell<i64>,
    previous_lock_file_: Cell<tr_sys_file_t>,
    current_lock_file_: Cell<tr_sys_file_t>,
    previous_value_: Cell<tr_session_id__session_id_t>,
    current_value_: Cell<tr_session_id__session_id_t>,
    get_current_time_: tr_session_id__current_time_func_t,
}

//@ upstream: libtransmission/session-id.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // for std::back_inserter
// [no-equivalent: #include of C++ standard library]
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #include <cerrno>
// [no-equivalent: #include of C/C++ standard library]
//| #include <sys/stat.h>
use libc;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
use crate::shim::*;
//|
//| #include "libtransmission/crypto-utils.h" // for tr_rand_obj()
use crate::crypto_utils::*;
//| #include "libtransmission/error-types.h"
use crate::error_types::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/platform.h"
use crate::platform::*;
//| #include "libtransmission/session-id.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-strbuf.h" // for tr_pathbuf
use crate::tr_strbuf::*;
//| #include "libtransmission/utils.h" // for _()
use crate::utils::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//|
//| void get_lockfile_path(std::string_view session_id, tr_pathbuf& path)
//| {
fn get_lockfile_path(session_id: &[u8], path: &mut tr_pathbuf) {
//|     fmt::format_to(std::back_inserter(path), "{:s}/tr_session_id_{:s}", tr_getSessionIdDir(), session_id);
    // [deviation: session_id.001]
    path.append__2(&bformat!("{}/tr_session_id_{}", shim::B(&tr_getSessionIdDir()), shim::B(session_id)));
//| }
}
//|
//| tr_sys_file_t create_lockfile(std::string_view session_id)
//| {
fn create_lockfile(session_id: &[u8]) -> tr_sys_file_t {
//|     if (std::empty(session_id))
//|     {
    if session_id.is_empty() {
//|         return TR_BAD_SYS_FILE;
        return TR_BAD_SYS_FILE;
//|     }
    }
//|
//|     auto lockfile_path = tr_pathbuf{};
    let mut lockfile_path = tr_pathbuf::new();
//|     get_lockfile_path(session_id, lockfile_path);
    get_lockfile_path(session_id, &mut lockfile_path);
//|
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     auto lockfile_fd = tr_sys_file_open(lockfile_path, TR_SYS_FILE_READ | TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0600, &error);
    let mut lockfile_fd = tr_sys_file_open(lockfile_path.operator_auto() as *const c_char, ((TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32)), 0o600, Some(&mut error));
//|
//|     if (lockfile_fd != TR_BAD_SYS_FILE)
//|     {
    if lockfile_fd != TR_BAD_SYS_FILE {
//|         if (tr_sys_file_lock(lockfile_fd, TR_SYS_FILE_LOCK_EX | TR_SYS_FILE_LOCK_NB, &error))
//|         {
        if tr_sys_file_lock(lockfile_fd, ((TR_SYS_FILE_LOCK_EX.0 as i32) | (TR_SYS_FILE_LOCK_NB.0 as i32)), Some(&mut error)) {
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|             /* Allow any user to lock the file regardless of current umask */
//|             fchmod(lockfile_fd, 0644);
            // SAFETY: lockfile_fd is an open descriptor that the lock above has just succeeded on
            unsafe { libc::fchmod(lockfile_fd, 0o644) };
//| #endif
// [no-equivalent: preprocessor directive]
//|         }
        }
//|         else
//|         {
        else {
//|             tr_sys_file_close(lockfile_fd);
            tr_sys_file_close(lockfile_fd, None);
//|             lockfile_fd = TR_BAD_SYS_FILE;
            lockfile_fd = TR_BAD_SYS_FILE;
//|         }
        }
//|     }
    }
//|
//|     if (error)
//|     {
    if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't create '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", lockfile_path),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
        // [deviation: session_id.002]
        tr_logAddWarn!(shim::fmt_runtime(
            __!(b"Couldn't create '{path}': {error} ({error_code})"),
            &[
                ("path", &shim::B(lockfile_path.sv()) as &dyn std::fmt::Display),
                ("error", &shim::B(error.message()) as &dyn std::fmt::Display),
                ("error_code", &error.code() as &dyn std::fmt::Display),
            ]
        ));
//|     }
    }
//|
//|     return lockfile_fd;
    return lockfile_fd;
//| }
}
//|
//| void destroy_lockfile(tr_sys_file_t lockfile_fd, std::string_view session_id)
//| {
fn destroy_lockfile(lockfile_fd: tr_sys_file_t, session_id: &[u8]) {
//|     if (lockfile_fd != TR_BAD_SYS_FILE)
//|     {
    if lockfile_fd != TR_BAD_SYS_FILE {
//|         tr_sys_file_close(lockfile_fd);
        tr_sys_file_close(lockfile_fd, None);
//|     }
    }
//|
//|     if (!std::empty(session_id))
//|     {
    if !session_id.is_empty() {
//|         auto lockfile_path = tr_pathbuf{};
        let mut lockfile_path = tr_pathbuf::new();
//|         get_lockfile_path(session_id, lockfile_path);
        get_lockfile_path(session_id, &mut lockfile_path);
//|         tr_sys_path_remove(lockfile_path);
        tr_sys_path_remove__2(&lockfile_path, None);
//|     }
    }
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_session_id::session_id_t tr_session_id::make_session_id()
//| {
impl tr_session_id {
    // [deviation: session_id.006] pub(crate) so the alphabet test can sample it
    pub(crate) fn make_session_id() -> tr_session_id__session_id_t {
//|     auto session_id = tr_rand_obj<session_id_t>();
        let mut session_id = tr_rand_obj::<tr_session_id__session_id_t>();
//|     static auto constexpr Pool = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"sv;
        const Pool: &[u8] = sv!("0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ");
//|     for (auto& chr : session_id)
//|     {
        for chr in session_id.iter_mut() {
//|         chr = Pool[static_cast<unsigned char>(chr) % std::size(Pool)];
            // [deviation: session_id.007] rejection sampling: 248 = 62*4, so bytes >= 248 are redrawn (no modulo bias)
            let mut byte = *chr;
            while (byte as usize) >= 248 {
                byte = tr_rand_obj::<u8>();
            }
            *chr = Pool[(byte as usize) % Pool.len()];
//|     }
        }
//|     session_id.back() = '\0';
        *session_id.last_mut().unwrap() = b'\0';
//|     return session_id;
        return session_id;
//| }
    }
}
//|
//| tr_session_id::~tr_session_id()
//| {
impl Drop for tr_session_id {
    fn drop(&mut self) {
//|     destroy_lockfile(current_lock_file_, std::data(current_value_));
        // SAFETY: current_value_ is NUL-terminated, being zeroed or filled by make_session_id
        destroy_lockfile(self.current_lock_file_.get(), unsafe { shim::cstr_to_sv(self.current_value_.as_ptr() as *const c_char) });
//|     destroy_lockfile(previous_lock_file_, std::data(previous_value_));
        // SAFETY: previous_value_ is NUL-terminated, being zeroed or copied from current_value_
        destroy_lockfile(self.previous_lock_file_.get(), unsafe { shim::cstr_to_sv(self.previous_value_.as_ptr() as *const c_char) });
//| }
    }
}
//|
//| bool tr_session_id::is_local(std::string_view session_id) noexcept
//| {
impl tr_session_id {
    pub fn is_local(session_id: &[u8]) -> bool {
//|     if (std::empty(session_id))
//|     {
        if session_id.is_empty() {
//|         return false;
            return false;
//|     }
        }
//|
//|     auto is_local = false;
        let mut is_local = false;
//|     auto lockfile_path = tr_pathbuf{};
        let mut lockfile_path = tr_pathbuf::new();
//|     get_lockfile_path(session_id, lockfile_path);
        get_lockfile_path(session_id, &mut lockfile_path);
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     if (auto lockfile_fd = tr_sys_file_open(lockfile_path, TR_SYS_FILE_READ, 0, &error); lockfile_fd == TR_BAD_SYS_FILE)
//|     {
        { let mut lockfile_fd = tr_sys_file_open(lockfile_path.operator_auto() as *const c_char, (TR_SYS_FILE_READ.0 as i32), 0, Some(&mut error)); if lockfile_fd == TR_BAD_SYS_FILE {
//|         if (tr_error_is_enoent(error.code()))
//|         {
            if tr_error_is_enoent(error.code()) {
//|             error = {};
                error = tr_error::new();
//|         }
            }
//|     }
        }
//|     else
//|     {
        else {
//|         if (!tr_sys_file_lock(lockfile_fd, TR_SYS_FILE_LOCK_SH | TR_SYS_FILE_LOCK_NB, &error) &&
//|             tr_sys_file_lock_error_is_contended(error))
//|         {
            if !tr_sys_file_lock(lockfile_fd, ((TR_SYS_FILE_LOCK_SH.0 as i32) | (TR_SYS_FILE_LOCK_NB.0 as i32)), Some(&mut error)) && tr_sys_file_lock_error_is_contended(&error) {
//|             is_local = true;
                is_local = true;
//|             error = {};
                error = tr_error::new();
//|         }
            }
//|
//|         tr_sys_file_close(lockfile_fd);
            tr_sys_file_close(lockfile_fd, None);
//|     }
        } }
//|
//|     if (error)
//|     {
        if error.operator_bool() {
//|         tr_logAddWarn(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't open session lock file '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", lockfile_path),
//|                 fmt::arg("error", error.message()),
//|                 fmt::arg("error_code", error.code())));
            // [deviation: session_id.003]
            tr_logAddWarn!(shim::fmt_runtime(
                __!(b"Couldn't open session lock file '{path}': {error} ({error_code})"),
                &[
                    ("path", &shim::B(lockfile_path.sv()) as &dyn std::fmt::Display),
                    ("error", &shim::B(error.message()) as &dyn std::fmt::Display),
                    ("error_code", &error.code() as &dyn std::fmt::Display),
                ]
            ));
//|     }
        }
//|
//|     return is_local;
        return is_local;
//| }
    }
}
//|
//| std::string_view tr_session_id::sv() const noexcept
//| {
impl tr_session_id {
    // [deviation: session_id.008] returns the id by value: a borrow into the Cell would see bytes rewritten at expiry (SESSION-B8)
    pub fn sv(&self) -> [u8; tr_session_id::SessionIdSize] {
//|     if (auto const now = get_current_time_(); now >= expires_at_)
//|     {
        { let now = (self.get_current_time_.unwrap())(); if now >= self.expires_at_.get() {
//|         destroy_lockfile(previous_lock_file_, std::data(previous_value_));
            // SAFETY: previous_value_ is NUL-terminated, being zeroed or copied from current_value_
            destroy_lockfile(self.previous_lock_file_.get(), unsafe { shim::cstr_to_sv(self.previous_value_.as_ptr() as *const c_char) });
//|         previous_value_ = current_value_;
            self.previous_value_.set(self.current_value_.get());
//|         previous_lock_file_ = current_lock_file_;
            self.previous_lock_file_.set(self.current_lock_file_.get());
//|         current_value_ = make_session_id();
            self.current_value_.set(Self::make_session_id());
//|         current_lock_file_ = create_lockfile(std::data(current_value_));
            // SAFETY: current_value_ is NUL-terminated, as make_session_id leaves it
            self.current_lock_file_.set(create_lockfile(unsafe { shim::cstr_to_sv(self.current_value_.as_ptr() as *const c_char) }));
//|         expires_at_ = now + SessionIdDurationSec;
            self.expires_at_.set(now + Self::SessionIdDurationSec);
//|     }
        } }
//|
//|     // -1 to strip the '\0'
//|     return std::string_view{ std::data(current_value_), std::size(current_value_) - 1 };
        let current = self.current_value_.get();
        let mut id = [0u8; tr_session_id::SessionIdSize];
        id.copy_from_slice(&current[..tr_session_id::SessionIdSize]);
        return id;
//| }
    }
}
//|
//| char const* tr_session_id::c_str() const noexcept
//| {
impl tr_session_id {
    pub fn c_str(&self) -> *const c_char {
//|     return std::data(sv()); // current_value_ is zero-terminated
        // [deviation: session_id.008] sv() is by value now; refresh expiry, then point at the stored NUL-terminated value
        let _ = self.sv();
        return self.current_value_.as_ptr() as *const c_char;
//| }
    }
}
