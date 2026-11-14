//@ upstream: libtransmission/error.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard; a Rust module is compiled once]
//|
//| #include <string>
// [no-equivalent: String is in the Rust prelude]
//| #include <string_view>
// [no-equivalent: &str plays the role of std::string_view]
//|
//| #include "libtransmission/tr-macros.h"
// [no-equivalent: no constexpr/macro layer in Rust]
//|
//| /** @brief Structure holding error information. */
//| struct tr_error
//| {
//| public:
// [no-equivalent: Rust visibility is per item, not per block]
//|     tr_error() = default;
    // Default is derived on TrError below.
//|
//|     tr_error(int code, std::string message)
//|         : message_{ std::move(message) }
//|         , code_{ code }
//|     {
//|     }
//|
//|     [[nodiscard]] constexpr auto code() const noexcept
    // pub fn code(&self) -> i32
//|     {
//|         return code_;
//|     }
//|
//|     [[nodiscard]] TR_CONSTEXPR20 auto message() const noexcept
//|     {
//|         return std::string_view{ message_ };
//|     }
//|
//|     [[nodiscard]] constexpr auto has_value() const noexcept
//|     {
//|         return code_ != 0;
//|     }
//|
//|     [[nodiscard]] explicit constexpr operator bool() const noexcept
//|     {
//|         return has_value();
//|     }
//|
//|     void set(int code, std::string&& message)
//|     {
//|         code_ = code;
//|         message_ = std::move(message);
//|     }
//|
//|     void set(int code, std::string_view message)
//|     {
//|         code_ = code;
//|         message_.assign(message);
//|     }
//|
//|     void set(int code, char const* const message)
//|     {
//|         set(code, std::string_view{ message != nullptr ? message : "" });
//|     }
//|
//|     void prefix_message(std::string_view prefix)
//|     {
//|         message_.insert(std::begin(message_), std::begin(prefix), std::end(prefix));
//|     }
//|
//|     // convenience utility for `set(errno, tr_strerror(errno))`
//|     void set_from_errno(int errnum);
//|
//| private:
// [no-equivalent: Rust struct fields are private by default]
//|     /** @brief Error message */
//|     std::string message_;
//|
//|     /** @brief Error code, platform-specific */
//|     int code_ = 0;
//| };

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrError {
    message: String,
    code: i32,
}

impl TrError {
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self { message: message.into(), code }
    }

    pub fn code(&self) -> i32 {
        self.code
    }

    pub fn has_value(&self) -> bool {
        self.code != 0
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn prefix_message(&mut self, prefix: &str) {
        self.message.insert_str(0, prefix);
    }
}
//| // invented extra line

//@ upstream: libtransmission/error.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include "libtransmission/error.h"
// [no-equivalent: Rust imports items with use; see below]
//| #include "libtransmission/utils.h"
use crate::error::TrError;
use crate::utils::tr_strerror;
//|
//| void tr_error::set_from_errno(int errnum)
// impl TrError { pub fn set_from_errno(&mut self, errnum: i32) }
//| {
//|     code_ = errnum;
        self.code = errnum;
//|
//|     message_ = errnum != 0 ? tr_strerror(errnum) : "";
        self.message = if errnum != 0 { tr_strerror(errnum) } else { String::new() };
//| }
// [no-equivalent: closing brace of set_from_errno; the impl block closes below]
