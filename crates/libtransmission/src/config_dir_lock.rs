use crate::*;
//@ upstream: libtransmission/config-dir-lock.h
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
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/lock-file.h"
use crate::lock_file::*;
//|
//| /**
//|  * Marks a config dir as in use for as long as this object is alive.
//|  *
//|  * Everything a session writes to its config dir assumes a single owner.
//|  * A second session takes this lock to find out the dir is not its own,
//|  * and stops writing there when it finds the lock held.
//|  * See tr_session::mayWriteConfigDir().
//|  */
//| class tr_config_dir_lock
//| {
//| public:
// [no-equivalent: access specifier]
//|     using Status = tr_lock_file::Status;
pub type tr_config_dir_lock__Status = tr_lock_file__Status;
//|
//|     explicit tr_config_dir_lock(std::string_view config_dir);
// [no-equivalent: declaration; definition in source section]
//|     tr_config_dir_lock(tr_config_dir_lock const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_config_dir_lock& operator=(tr_config_dir_lock const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_config_dir_lock(tr_config_dir_lock&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_config_dir_lock& operator=(tr_config_dir_lock&&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_config_dir_lock() = default;
// [no-equivalent: destructor is implicit]
//|
//|     [[nodiscard]] bool is_held() const noexcept
//|     {
impl tr_config_dir_lock {
    pub fn is_held(&self) -> bool {
//|         return lock_.is_held();
        return self.lock_.is_held();
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr Status status() const noexcept
//|     {
impl tr_config_dir_lock {
    pub fn status(&self) -> tr_config_dir_lock__Status {
//|         return lock_.status();
        return self.lock_.status();
//|     }
    }
}
//|
//| private:
// [no-equivalent: access specifier]
//|     tr_lock_file lock_;
// [no-equivalent: field; see struct tr_config_dir_lock below]
//| };
#[repr(C)]
#[derive(Debug)]
pub struct tr_config_dir_lock {
    lock_: tr_lock_file,
}
//@ upstream: libtransmission/config-dir-lock.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/config-dir-lock.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| namespace
// [no-equivalent: anonymous namespace; items are private]
//| {
// [no-equivalent: anonymous namespace; items are private]
//| // Interop contract, shared with separately-built clients. Two products that spell this
//| // differently each hold a lock the other never looks at, so both start on one config dir.
//| // `libtransmission-app/interop-names.h` inventories every shared name.
//| auto constexpr LockFilename = "lock"sv;
const LockFilename: &[u8] = sv!("lock");
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| tr_config_dir_lock::tr_config_dir_lock(std::string_view const config_dir)
//|     : lock_{ tr_pathbuf{ config_dir, '/', LockFilename } }
//| {
impl tr_config_dir_lock {
    pub fn new(config_dir: &[u8]) -> Self {
        let mut this = Self {
            lock_: tr_lock_file::new(tr_pathbuf::new__2((&config_dir, &b'/', &LockFilename)).operator_basic_string_view()),
        };
//|     (void)lock_.try_acquire();
// [gap: (void) cast of a discarded [[nodiscard]] result]
        let _ = this.lock_.try_acquire();
//| }
        this
    }
}
//|
//| bool tr_configDirIsContended(std::string_view const config_dir)
//| {
pub fn tr_configDirIsContended(config_dir: &[u8]) -> bool {
//|     // We can only ask by taking the lock, so we hold it for the length of this call and
//|     // release it on return. The answer describes that instant and nothing after it.
//|     return tr_config_dir_lock{ config_dir }.status() == tr_config_dir_lock::Status::Contended;
    return tr_config_dir_lock::new(config_dir).status() == tr_config_dir_lock__Status::Contended;
//| }
}
