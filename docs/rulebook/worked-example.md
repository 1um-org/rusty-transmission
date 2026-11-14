# worked-example.md

Rule IDs detailed here: §10. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

## 10. Worked example: `error.h`, `error.cc`, `error-test.cc`

Output file: `crates/libtransmission/src/error.rs` (header section then source section) and `crates/libtransmission/src/tests/error_test.rs`. This is the exact shape the line checker and reviewers expect. Rust that rules require but that is not a translation of a particular line (glue) is marked `// [glue]` in this example only for explanation; translators do not write that tag.

### 10.1 `error.rs`

```rust
use crate::*;
use std::ffi::c_char;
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
//|
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
use crate::shim::*;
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
impl Default for tr_error { // [glue]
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
        // SAFETY: tr_strerror() returns a NUL-terminated string that stays valid for the duration of this call.
        self.message_ = unsafe { cstr_to_sv(if errnum != 0 { tr_strerror(errnum) } else { c"".as_ptr() }) }.to_vec();
//| }
    }
}
```

(The `//|` lines in these three listings are the complete upstream files and were checked against `upstream/` with the D-005 comparison, so they are exact. `cstr_to_sv` is an `unsafe fn` of the shim, hence the `unsafe` blocks and `SAFETY` notes.)

Notes on the example: the constructor placement (`new__2`: `let mut this = Self {…}` after `//| {`, `this` returned after `//| }`, R4.8); `explicit operator bool` is `operator_bool` (R4.21); `set`/`set__2`/`set__3` follow header declaration order (§2.2); `std::move(message)` of a by-value parameter is plain `message` (R4.9); the struct is emitted after `//| };` with the fields tagged earlier (R4.2); the member declaration `set_from_errno` is tagged and its definition is an `impl` block in the source section (R4.3); `constexpr`/`TR_CONSTEXPR20` are dropped (R4.20); `std::string_view` is `&[u8]` (R4.15); the `char const*` overload is `*const c_char` (R4.1); the `//| #include "libtransmission/tr-macros.h"` line is followed by `use crate::tr_macros::*;` (R4.26).

### 10.2 What the line checker sees

Only the `//|` lines (and `//@` section starts), in order, per section. Everything else in the example, including the tags, the Rust and the `use` lines, is ignored by it.

### 10.3 `tests/error_test.rs`

`upstream/tests/libtransmission/error-test.cc` (37 lines), translated by a different agent. Uses §9, R4.15 (`sv!`), R4.21:

```rust
use crate::*;
//@ upstream: tests/libtransmission/error-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST(Error, errorSet)
//| {
TEST!(Error, errorSet, {
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(error.has_value()) << error;
    EXPECT_FALSE!(error.has_value(); error);
//|     error.set(2, "oops"sv);
    error.set__2(2, sv!("oops"));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(error.has_value()) << error;
    EXPECT_TRUE!(error.has_value(); error);
//|     EXPECT_EQ(2, error.code());
    EXPECT_EQ!(2, error.code());
//|     EXPECT_EQ("oops"sv, error.message());
    EXPECT_EQ!(sv!("oops"), error.message());
//|
//|     error.prefix_message("error: ");
    error.prefix_message(sv!("error: "));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(error.has_value()) << error;
    EXPECT_TRUE!(error.has_value(); error);
//|     EXPECT_EQ(2, error.code());
    EXPECT_EQ!(2, error.code());
//|     EXPECT_EQ("error: oops"sv, error.message());
    EXPECT_EQ!(sv!("error: oops"), error.message());
//|
//|     error = {};
    error = tr_error::new();
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(error.has_value()) << error;
    EXPECT_FALSE!(error.has_value(); error);
//| }
});
```

`error.set(2, "oops"sv)`: the second argument is `std::string_view`, so overload 2 (`set__2`). The streamed `error` requires `impl Display for tr_error`, which comes from the translated `operator<<` in `test-fixtures.h:34` (R4.21).


