use crate::*;
//@ upstream: libtransmission/tr-assert.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #if !defined(NDEBUG) || defined(TR_FORCE_ASSERTIONS)
// [no-equivalent: preprocessor directive]
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-macros.h"
#[cfg(debug_assertions)]
use crate::tr_macros::*;
//|
//| [[noreturn]] void tr_assert_report(std::string_view file, long line, std::string_view message);
// [no-equivalent: declaration; definition in source section]
// [gap: free-function declaration in a header; the standard tag names member declarations only]
//|
//| #define TR_ASSERT(x) ((x) ? (void)0 : tr_assert_report(__FILE__, __LINE__, #x))
#[cfg(debug_assertions)]
#[macro_export]
macro_rules! TR_ASSERT {
    ($x:expr) => {
        if $x { () } else { $crate::tr_assert::tr_assert_report(file!().as_bytes(), line!() as i64, stringify!($x).as_bytes()) }
    };
}
//| #define TR_ASSERT_MSG(x, message) ((x) ? (void)0 : tr_assert_report(__FILE__, __LINE__, message))
#[cfg(debug_assertions)]
#[macro_export]
macro_rules! TR_ASSERT_MSG {
    ($x:expr, $message:expr) => {
        if $x { () } else { $crate::tr_assert::tr_assert_report(file!().as_bytes(), line!() as i64, $message) }
    };
}
//|
//| #define TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//| #define TR_ASSERT(x) ((void)0)
#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! TR_ASSERT {
    ($x:expr) => {
        ()
    };
}
//| #define TR_ASSERT_MSG(x, ...) ((void)0)
#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! TR_ASSERT_MSG {
    ($x:expr, $($args:tt)*) => {
        ()
    };
}
//|
//| #undef TR_ENABLE_ASSERTS
// [no-equivalent: preprocessor directive]
//|
//| #endif
// [no-equivalent: preprocessor directive]
//@ upstream: libtransmission/tr-assert.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #if !defined(NDEBUG) || defined(TR_FORCE_ASSERTIONS)
// [no-equivalent: preprocessor directive]
//|
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/tr-assert.h"
// [no-equivalent: header of this module is in the same file]
//|
//| [[noreturn]] void tr_assert_report(std::string_view file, long line, std::string_view message)
//| {
#[cfg(debug_assertions)]
pub fn tr_assert_report(file: &[u8], line: i64, message: &[u8]) -> ! {
//|     std::cerr << "assertion failed: " << message << " (" << file << ':' << line << ")\n";
    // [gap: std::cerr stream output; no rule, written as fmt::print(stderr) (§5.1)]
    eprint!("assertion failed: {} ({}:{})\n", crate::shim::B(message), crate::shim::B(file), line);
//|     abort();
    std::process::abort();
//| }
}
//|
//| #endif
// [no-equivalent: preprocessor directive]
