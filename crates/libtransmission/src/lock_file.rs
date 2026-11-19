use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/lock-file.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//|
//| /**
//|  * A nonblocking exclusive lock on one named file, created if absent.
//|  *
//|  * The lock lives on an open file descriptor, so the kernel releases it however the process ends.
//|  * A killed holder leaves nothing to clean up, and the next process can lock the file it left behind.
//|  */
//| class tr_lock_file
//| {
//| public:
// [no-equivalent: access specifier]
//|     enum class Status : uint8_t
//|     {
//|         Acquired,
//|         Contended, // another process holds it
//|         Unavailable // could not be locked at all: unwritable, or a filesystem without locking
//|     };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_lock_file__Status(pub u8);
impl tr_lock_file__Status {
    pub const Acquired: tr_lock_file__Status = tr_lock_file__Status(0);
    pub const Contended: tr_lock_file__Status = tr_lock_file__Status(tr_lock_file__Status::Acquired.0 + 1);
    pub const Unavailable: tr_lock_file__Status = tr_lock_file__Status(tr_lock_file__Status::Contended.0 + 1);
}
//|
//|     explicit tr_lock_file(std::string_view const filename)
//|         : filename_{ filename }
//|     {
impl tr_lock_file {
    pub fn new(filename: &[u8]) -> Self {
        let mut this = Self {
            filename_: tr_pathbuf::new__2((&filename,)),
            handle_: TR_BAD_SYS_FILE,
            status_: tr_lock_file__Status::Unavailable,
        };
//|     }
        this
    }
}
//|
//|     tr_lock_file(tr_lock_file const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_lock_file& operator=(tr_lock_file const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_lock_file(tr_lock_file&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_lock_file& operator=(tr_lock_file&&) = delete;
// [no-equivalent: deleted special member]
//|
//|     ~tr_lock_file()
//|     {
impl Drop for tr_lock_file {
    fn drop(&mut self) {
//|         release();
        self.release();
//|     }
    }
}
//|
//|     // Safe to call again after a failure or a release.
//|     [[nodiscard]] bool try_acquire();
// [no-equivalent: declaration; definition in source section]
//|
//|     void release();
// [no-equivalent: declaration; definition in source section]
//|
//|     [[nodiscard]] bool is_held() const noexcept
//|     {
impl tr_lock_file {
    #[must_use]
    pub fn is_held(&self) -> bool {
//|         return handle_ != TR_BAD_SYS_FILE;
        return self.handle_ != TR_BAD_SYS_FILE;
//|     }
    }
}
//|
//|     // The outcome of the most recent try_acquire(). release() does not change it.
//|     [[nodiscard]] constexpr Status status() const noexcept
//|     {
impl tr_lock_file {
    #[must_use]
    pub fn status(&self) -> tr_lock_file__Status {
//|         return status_;
        return self.status_;
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_pathbuf const filename_;
// [no-equivalent: field; see struct tr_lock_file below]
//|     tr_sys_file_t handle_ = TR_BAD_SYS_FILE;
// [no-equivalent: field; see struct tr_lock_file below]
//|     Status status_ = Status::Unavailable;
// [no-equivalent: field; see struct tr_lock_file below]
//| };
#[repr(C)]
#[derive(Debug)]
pub struct tr_lock_file {
    filename_: tr_pathbuf,
    handle_: tr_sys_file_t,
    status_: tr_lock_file__Status,
}
//@ upstream: libtransmission/lock-file.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include "libtransmission/lock-file.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//|
//| bool tr_lock_file::try_acquire()
//| {
impl tr_lock_file {
    #[must_use]
    pub fn try_acquire(&mut self) -> bool {
//|     if (is_held())
//|     {
        if self.is_held() {
//|         return true;
        return true;
//|     }
        }
//|
//|     auto const handle = tr_sys_file_open(filename_, TR_SYS_FILE_READ | TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE, 0600);
        let handle = tr_sys_file_open(self.filename_.operator_auto() as *const c_char, ((TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32)), 0o600, None);
//|     if (handle == TR_BAD_SYS_FILE)
//|     {
        if handle == TR_BAD_SYS_FILE {
//|         status_ = Status::Unavailable;
        self.status_ = tr_lock_file__Status::Unavailable;
//|         return false;
        return false;
//|     }
        }
//|
//|     auto error = tr_error{};
        let mut error = tr_error::new();
//|     if (!tr_sys_file_lock(handle, TR_SYS_FILE_LOCK_EX | TR_SYS_FILE_LOCK_NB, &error))
//|     {
        if !tr_sys_file_lock(handle, ((TR_SYS_FILE_LOCK_EX.0 as i32) | (TR_SYS_FILE_LOCK_NB.0 as i32)), Some(&mut error)) {
//|         // Close what this attempt opened. The descriptor holds no lock,
//|         // so closing it cannot disturb the one its holder owns.
//|         status_ = tr_sys_file_lock_error_is_contended(error) ? Status::Contended : Status::Unavailable;
        self.status_ = if tr_sys_file_lock_error_is_contended(&error) { tr_lock_file__Status::Contended } else { tr_lock_file__Status::Unavailable };
//|         tr_sys_file_close(handle);
        tr_sys_file_close(handle, None);
//|         return false;
        return false;
//|     }
        }
//|
//|     handle_ = handle;
        self.handle_ = handle;
//|     status_ = Status::Acquired;
        self.status_ = tr_lock_file__Status::Acquired;
//|     return true;
        return true;
//| }
    }
}
//|
//| void tr_lock_file::release()
//| {
impl tr_lock_file {
    pub fn release(&mut self) {
//|     if (handle_ != TR_BAD_SYS_FILE)
//|     {
        if self.handle_ != TR_BAD_SYS_FILE {
//|         // Closing the descriptor releases the lock.
//|         tr_sys_file_close(handle_);
        tr_sys_file_close(self.handle_, None);
//|         handle_ = TR_BAD_SYS_FILE;
        self.handle_ = TR_BAD_SYS_FILE;
//|     }
        }
//| }
    }
}
