use crate::*;
//@ upstream: libtransmission/error.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
use std::os::raw::c_char;
//|
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//|
//| /** @brief Structure holding error information. */
//| struct tr_error
//| {
//| public:
// [no-equivalent: access specifier]
//|     tr_error() = default;
impl tr_error {
    pub fn new() -> Self {
        Self { message_: Vec::new(), code_: 0 }
    }
}
impl Default for tr_error {
    fn default() -> Self { Self::new() }
}
//|
//|     tr_error(int code, std::string message)
//|         : message_{ std::move(message) }
//|         , code_{ code }
//|     {
impl tr_error {
    pub fn new__2(code: i32, message: Vec<u8>) -> Self {
        let mut this = Self { message_: message, code_: code };
//|     }
        this
    }
}
//|
//|     [[nodiscard]] constexpr auto code() const noexcept
//|     {
impl tr_error {
    pub fn code(&self) -> i32 {
//|         return code_;
        return self.code_;
//|     }
    }
}
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto message() const noexcept
//|     {
impl tr_error {
    pub fn message(&self) -> &[u8] {
//|         return std::string_view{ message_ };
        return &self.message_[..];
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto has_value() const noexcept
//|     {
impl tr_error {
    pub fn has_value(&self) -> bool {
//|         return code_ != 0;
        return self.code_ != 0;
//|     }
    }
}
//|
//|     [[nodiscard]] explicit constexpr operator bool() const noexcept
//|     {
impl tr_error {
    pub fn operator_bool(&self) -> bool {
//|         return has_value();
        return self.has_value();
//|     }
    }
}
//|
//|     void set(int code, std::string&& message)
//|     {
impl tr_error {
    pub fn set(&mut self, code: i32, message: Vec<u8>) {
//|         code_ = code;
        self.code_ = code;
//|         message_ = std::move(message);
        self.message_ = message;
//|     }
    }
}
//|
//|     void set(int code, std::string_view message)
//|     {
impl tr_error {
    pub fn set__2(&mut self, code: i32, message: &[u8]) {
//|         code_ = code;
        self.code_ = code;
//|         message_.assign(message);
        self.message_ = message.to_vec();
//|     }
    }
}
//|
//|     void set(int code, char const* const message)
//|     {
impl tr_error {
    pub fn set__3(&mut self, code: i32, message: *const c_char) {
//|         set(code, std::string_view{ message != nullptr ? message : "" });
        // SAFETY: a non-null `message` is a NUL-terminated C string supplied by the caller, as in upstream.
        self.set__2(code, unsafe { cstr_to_sv(if !message.is_null() { message } else { c"".as_ptr() }) });
//|     }
    }
}
// [no-equivalent: BUG-49 (A12-B1) &CStr form of set(int, char const*); the raw-pointer set__3 stays: test-only caller left (set_cstr_matches_set_raw); removal belongs to DC (TEST-ONLY)]
impl tr_error {
    pub fn set__3_cstr(&mut self, code: i32, message: &std::ffi::CStr) {
        self.set__2(code, message.to_bytes());
    }
}
//|
//|     void prefix_message(std::string_view prefix)
//|     {
impl tr_error {
    pub fn prefix_message(&mut self, prefix: &[u8]) {
//|         message_.insert(std::begin(message_), std::begin(prefix), std::end(prefix));
        self.message_.splice(0..0, prefix.iter().copied()).for_each(drop);
//|     }
    }
}
//|
//|     // convenience utility for `set(errno, tr_strerror(errno))`
//|     void set_from_errno(int errnum);
// [no-equivalent: declaration; definition in source section]
//|
//| private:
// [no-equivalent: access specifier]
//|     /** @brief Error message */
//|     std::string message_;
// [no-equivalent: field; see struct tr_error below]
//|
//|     /** @brief Error code, platform-specific */
//|     int code_ = 0;
// [no-equivalent: field; see struct tr_error below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
pub struct tr_error {
    message_: Vec<u8>,
    code_: i32,
}
//@ upstream: libtransmission/error.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include "libtransmission/error.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/utils.h"
use crate::utils::*;
//|
//| void tr_error::set_from_errno(int errnum)
//| {
impl tr_error {
    pub fn set_from_errno(&mut self, errnum: i32) {
//|     code_ = errnum;
        self.code_ = errnum;
//|
//|     message_ = errnum != 0 ? tr_strerror(errnum) : "";
        // [deviation: utils.103] BUG-44 (A12-B16): tr_strerror returns owned text (strerror_r), safe off the session thread
        self.message_ = if errnum != 0 { tr_strerror(errnum) } else { Vec::new() };
//| }
    }
}

#[cfg(test)]
mod bug49_tests {
    use super::*;

    // BUG-49 (A12-B1): the &CStr form agrees with the raw-pointer form (and cannot be given a dangling pointer)
    #[test]
    fn set_cstr_matches_set_raw() {
        let mut a = tr_error::new();
        a.set__3_cstr(libc::EINVAL, c"bad thing");
        let mut b = tr_error::new();
        b.set__3(libc::EINVAL, c"bad thing".as_ptr());
        assert_eq!(a.message(), b.message());
        assert_eq!(a.code(), libc::EINVAL);
        assert_eq!(a.message(), b"bad thing");
    }
}
