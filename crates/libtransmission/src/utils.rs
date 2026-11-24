use crate::*;
//@ upstream: libtransmission/utils.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
//|
//| #include <algorithm> // for std::for_each()
// [no-equivalent: #include of C++ standard library]
//| #include <cctype>
use libc;
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t, uint32_t, uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <ctime> // time_t
// [no-equivalent: already imported]
//| #include <locale>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
use crate::shim::*;
use std::fmt::Display;
use std::os::raw::{c_char, c_void};
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//|
//| /**
//|  * @addtogroup utils Utilities
//|  * @{
//|  */
//|
//| #ifdef ENABLE_GETTEXT
// [no-equivalent-block: inactive configuration (ENABLE_GETTEXT)]
//| #include <libintl.h>
//| #define _ gettext
//| #define tr_ngettext ngettext
//| #else
// [no-equivalent: preprocessor directive]
//| #define _(a) (a)
// [gap: `_` is not a valid macro name; spelled `__` (COORD v0.3)]
#[macro_export]
macro_rules! __ {
    ($a:expr) => {
        ($a)
    };
}
//| #define tr_ngettext(singular, plural, count) ((count) == 1 ? (singular) : (plural))
#[macro_export]
macro_rules! tr_ngettext {
    ($singular:expr, $plural:expr, $count:expr) => {
        if ($count) == 1 { $singular } else { $plural }
    };
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| std::optional<std::locale> tr_locale_set_global(char const* locale_name) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| std::optional<std::locale> tr_locale_set_global(std::locale const& locale) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| [[nodiscard]] std::string_view tr_get_mime_type_for_filename(std::string_view filename);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_file_read(std::string_view filename, std::vector<char>& contents, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * Tries to move a file by renaming, and [optionally] if that fails, by copying.
//|  *
//|  * Creates the destination directory if it doesn't exist.
//|  */
//| bool tr_file_move(std::string_view oldpath, std::string_view newpath, bool allow_copy, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//| bool tr_file_save(std::string_view filename, std::string_view contents, tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//| template<typename ContiguousRange>
//| constexpr auto tr_file_save(std::string_view filename, ContiguousRange const& x, tr_error* error = nullptr)
//| {
pub fn tr_file_save__2<ContiguousRange: AsRef<[u8]>>(filename: &[u8], x: &ContiguousRange, error: Option<&mut tr_error>) -> bool {
//|     return tr_file_save(filename, std::string_view{ std::data(x), std::size(x) }, error);
return tr_file_save(filename, x.as_ref(), error);
//| }
}
//|
//| /** @brief return the current date in milliseconds */
//| [[nodiscard]] uint64_t tr_time_msec();
// [no-equivalent: declaration; definition in source section]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|
//| [[nodiscard]] std::string tr_win32_format_message(uint32_t code);
//| [[nodiscard]] std::string tr_win32_native_to_utf8(std::wstring_view);
//| [[nodiscard]] std::wstring tr_win32_utf8_to_native(std::string_view);
//|
//| int tr_main_win32(int argc, char** argv, int (*real_main)(int, char**));
//|
//| #define tr_main(...) \
//|     main_impl(__VA_ARGS__); \
//|     int main(int argc, char* argv[]) \
//|     { \
//|         return tr_main_win32(argc, argv, &main_impl); \
//|     } \
//|     int main_impl(__VA_ARGS__)
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//| #define tr_main main
// [gap: object-like macro that names the function `main` (tr_main); callers write `fn main`]
// [no-equivalent: macro alias of main]
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| // ---
//|
//| /** @brief Convenience wrapper around `strerorr()` guaranteed to not return nullptr
//|     @param errnum the error number to describe */
//| [[nodiscard]] char const* tr_strerror(int errnum);
// [no-equivalent: declaration; definition in source section]
//|
//| template<typename T>
//| [[nodiscard]] std::string tr_strlower(T in)
//| {
pub fn tr_strlower<T: AsRef<[u8]>>(r#in: T) -> Vec<u8> {
//|     auto out = std::string{ std::move(in) };
let mut out: Vec<u8> = r#in.as_ref().to_vec();
//|     std::for_each(std::begin(out), std::end(out), [](char& ch) { ch = std::tolower(ch); });
// [gap: stl for_each]
// [upstream-bug: UB-utils-001]
// [deviation: utils.111] UNS-15: ASCII-only case mapping (C locale behaviour); upstream std::tolower follows the process locale in 8-bit locales
out.make_ascii_lowercase();
//|     return out;
return out;
//| }
}
//|
//| template<typename T>
//| [[nodiscard]] std::string tr_strupper(T in)
//| {
pub fn tr_strupper<T: AsRef<[u8]>>(r#in: T) -> Vec<u8> {
//|     auto out = std::string{ std::move(in) };
let mut out: Vec<u8> = r#in.as_ref().to_vec();
//|     std::for_each(std::begin(out), std::end(out), [](char& ch) { ch = std::toupper(ch); });
// [gap: stl for_each]
// [upstream-bug: UB-utils-001]
// [deviation: utils.111] UNS-15: ASCII-only case mapping (C locale behaviour); upstream std::toupper follows the process locale in 8-bit locales
out.make_ascii_uppercase();
//|     return out;
return out;
//| }
}
//|
//| // --- std::string_view utils
//|
//| /**
//|  * @brief Rich Salz's classic implementation of shell-style pattern matching for `?`, `\`, `[]`, and `*` characters.
//|  * @return 1 if the pattern matches, 0 if it doesn't, or -1 if an error occurred
//|  */
//| [[nodiscard]] bool tr_wildmat(char const* text, char const* pattern);
// [no-equivalent: declaration; definition in source section]
//|
//| template<typename T>
//| [[nodiscard]] constexpr bool tr_strv_contains(std::string_view sv, T key) noexcept // c++23
//| {
pub fn tr_strv_contains<T: SvNeedle>(sv: &[u8], key: T) -> bool {
//|     return sv.find(key) != std::string_view::npos;
return sv_find(sv, &key) != usize::MAX;
//| }
}
//|
//| [[nodiscard]] constexpr bool tr_strv_starts_with(std::string_view sv, char key) // c++20
//| {
pub fn tr_strv_starts_with(sv: &[u8], key: u8) -> bool {
//|     return !std::empty(sv) && sv.front() == key;
return !sv.is_empty() && sv[0] == key;
//| }
}
//|
//| [[nodiscard]] constexpr bool tr_strv_starts_with(std::string_view sv, std::string_view key) // c++20
//| {
pub fn tr_strv_starts_with__2(sv: &[u8], key: &[u8]) -> bool {
//|     return std::size(key) <= std::size(sv) && sv.substr(0, std::size(key)) == key;
return key.len() <= sv.len() && sv[..key.len()] == *key;
//| }
}
//|
//| [[nodiscard]] constexpr bool tr_strv_starts_with(std::wstring_view sv, std::wstring_view key) // c++20
//| {
//|     return std::size(key) <= std::size(sv) && sv.substr(0, std::size(key)) == key;
// [no-equivalent: std::wstring_view overload; no Rust mapping, wide strings are not used on Linux]
//| }
//|
//| [[nodiscard]] constexpr bool tr_strv_ends_with(std::string_view sv, std::string_view key) // c++20
//| {
pub fn tr_strv_ends_with(sv: &[u8], key: &[u8]) -> bool {
//|     return std::size(key) <= std::size(sv) && sv.substr(std::size(sv) - std::size(key)) == key;
return key.len() <= sv.len() && sv[sv.len().wrapping_sub(key.len())..] == *key;
//| }
}
//|
//| [[nodiscard]] constexpr bool tr_strv_ends_with(std::string_view sv, char key) // c++20
//| {
pub fn tr_strv_ends_with__2(sv: &[u8], key: u8) -> bool {
//|     return !std::empty(sv) && sv.back() == key;
return !sv.is_empty() && sv[sv.len() - 1] == key;
//| }
}
//|
//| template<typename T>
//| [[nodiscard]] constexpr int tr_compare_3way(T const& left, T const& right)
//| {
pub fn tr_compare_3way<T: PartialOrd>(left: &T, right: &T) -> std::cmp::Ordering {
//|     if (left < right)
//|     {
if left < right {
//|         return -1;
return std::cmp::Ordering::Less;
//|     }
}
//|
//|     if (right < left)
//|     {
if right < left {
//|         return 1;
return std::cmp::Ordering::Greater;
//|     }
}
//|
//|     return 0;
return std::cmp::Ordering::Equal;
//| }
}
//|
//| constexpr std::string_view tr_strv_sep(std::string_view* sv, std::string_view delim)
//| {
pub fn tr_strv_sep<'a>(sv: &mut &'a [u8], delim: &[u8]) -> &'a [u8] {
//|     auto pos = sv->find_first_of(delim);
// [gap: stl find_first_of]
let pos: usize = (*sv).iter().position(|c| delim.contains(c)).unwrap_or(usize::MAX);
//|     auto const ret = sv->substr(0, pos);
let ret: &'a [u8] = &(*sv)[..std::cmp::min(pos, (*sv).len())];
//|     sv->remove_prefix(pos != std::string_view::npos ? pos + 1 : std::size(*sv));
*sv = &(*sv)[(if pos != usize::MAX { pos.wrapping_add(1) } else { (*sv).len() })..];
//|     return ret;
return ret;
//| }
}
//|
//| constexpr bool tr_strv_sep(std::string_view* sv, std::string_view* token, std::string_view delim)
//| {
pub fn tr_strv_sep__2<'a>(sv: &mut &'a [u8], token: &mut &'a [u8], delim: &[u8]) -> bool {
//|     if (std::empty(*sv))
//|     {
if (*sv).is_empty() {
//|         return false;
return false;
//|     }
}
//|
//|     *token = tr_strv_sep(sv, delim);
*token = tr_strv_sep(sv, delim);
//|     return true;
return true;
//| }
}
//|
//| constexpr std::string_view tr_strv_sep(std::string_view* sv, char delim)
//| {
pub fn tr_strv_sep__3<'a>(sv: &mut &'a [u8], delim: u8) -> &'a [u8] {
//|     return tr_strv_sep(sv, { &delim, 1U });
return tr_strv_sep(sv, std::slice::from_ref(&delim));
//| }
}
//|
//| constexpr bool tr_strv_sep(std::string_view* sv, std::string_view* token, char delim)
//| {
pub fn tr_strv_sep__4<'a>(sv: &mut &'a [u8], token: &mut &'a [u8], delim: u8) -> bool {
//|     return tr_strv_sep(sv, token, { &delim, 1U });
return tr_strv_sep__2(sv, token, std::slice::from_ref(&delim));
//| }
}
//|
//| [[nodiscard]] std::string_view tr_strv_strip(std::string_view str);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] std::string tr_strv_convert_utf8(std::string_view sv);
// [no-equivalent: declaration; definition in source section]
//|
//| [[nodiscard]] std::string tr_strv_replace_invalid(std::string_view sv, uint32_t replacement = 0xFFFD /*�*/);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief copies `src` into `buf`.
//|  *
//|  * - Always returns std::size(src).
//|  * - `src` will be copied into `buf` iff `buflen >= std::size(src)`
//|  * - `buf` will also be zero terminated iff `buflen >= std::size(src) + 1`.
//|  */
//| size_t tr_strv_to_buf(std::string_view src, char* buf, size_t buflen);
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| template<typename T, std::enable_if_t<std::is_integral_v<T>, bool> = true>
//| [[nodiscard]] std::optional<T> tr_num_parse(std::string_view str, std::string_view* setme_remainder = nullptr, int base = 10);
// [no-equivalent: declaration; definition in source section]
//|
//| template<typename T, std::enable_if_t<std::is_floating_point_v<T>, bool> = true>
//| [[nodiscard]] std::optional<T> tr_num_parse(std::string_view str, std::string_view* setme_remainder = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief Given a string like "1-4" or "1-4,6,9,14-51", this returns a
//|  *        newly-allocated array of all the integers in the set.
//|  * @return a vector of integers, which is empty if the string can't be parsed.
//|  *
//|  * For example, "5-8" will return [ 5, 6, 7, 8 ] and setmeCount will be 4.
//|  */
//| [[nodiscard]] std::vector<int> tr_num_parse_range(std::string_view str);
// [no-equivalent: declaration; definition in source section]
//|
//| /**
//|  * @brief truncate a double value at a given number of decimal places.
//|  *
//|  * this can be used to prevent a `printf()` call from rounding up:
//|  * call with the `decimal_places` argument equal to the number of
//|  * decimal places in the `printf()`'s precision:
//|  *
//|  * - printf("%.2f%%", 99.999) ==> "100.00%"
//|  *
//|  * - printf("%.2f%%", tr_truncd(99.999, 2)) ==> "99.99%"
//|  *             ^                        ^
//|  *             |   These should match   |
//|  *             +------------------------+
//|  */
//| [[nodiscard]] double tr_truncd(double x, int decimal_places);
// [no-equivalent: declaration; definition in source section]
//|
//| /* return a percent formatted string of either x.xx, xx.x or xxx */
//| [[nodiscard]] std::string tr_strpercent(double x);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief return `TR_RATIO_NA`, `TR_RATIO_INF`, or a number in [0..1]
//|     @return `TR_RATIO_NA`, `TR_RATIO_INF`, or a number in [0..1] */
//| [[nodiscard]] double tr_getRatio(uint64_t numerator, uint64_t denominator);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @param ratio    the ratio to convert to a string
//|     @param infinity the string representation of "infinity" */
//| [[nodiscard]] std::string tr_strratio(double ratio, std::string_view none, std::string_view infinity);
//|
//| // ---
//|
//| namespace libtransmission::detail::tr_time
//| {
pub mod tr_time {
//| extern time_t current_time;
pub static current_time: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
//| }
}
//|
//| /**
//|  * @brief very inexpensive form of time(nullptr)
//|  * @return the current epoch time in seconds
//|  *
//|  * This function returns a second counter that is updated once per second.
//|  * If something blocks the libtransmission thread for more than a second,
//|  * that counter may be thrown off, so this function is not guaranteed
//|  * to always be accurate. However, it is *much* faster when 100% accuracy
//|  * isn't needed
//|  */
//| [[nodiscard]] static inline time_t tr_time() noexcept
//| {
pub fn tr_time() -> i64 {
//|     return libtransmission::detail::tr_time::current_time;
return tr_time::current_time.load(std::sync::atomic::Ordering::Relaxed);
//| }
}
//|
//| /** @brief Private libtransmission function to update `tr_time()`'s counter */
//| constexpr void tr_timeUpdate(time_t now) noexcept
//| {
pub fn tr_timeUpdate(now: i64) {
//|     libtransmission::detail::tr_time::current_time = now;
tr_time::current_time.store(now, std::sync::atomic::Ordering::Relaxed);
//| }
}
//|
//| /** @brief Portability wrapper for `htonll()` that uses the system implementation if available */
//| [[nodiscard]] uint64_t tr_htonll(uint64_t hostlonglong);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief Portability wrapper for `ntohll()` that uses the system implementation if available */
//| [[nodiscard]] uint64_t tr_ntohll(uint64_t netlonglong);
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| /** @brief Check if environment variable exists. */
//| [[nodiscard]] bool tr_env_key_exists(char const* key) noexcept;
// [no-equivalent: declaration; definition in source section]
//|
//| /** @brief Get environment variable value as string. */
//| [[nodiscard]] std::string tr_env_get_string(std::string_view key, std::string_view default_value = {});
// [no-equivalent: declaration; definition in source section]
//|
//| // ---
//|
//| /** @brief Initialise libtransmission for each app */
//| void tr_lib_init();
// [no-equivalent: declaration; definition in source section]

//@ upstream: libtransmission/utils.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm> // for std::sort, std::transform
// [no-equivalent: #include of C++ standard library]
//| #include <array> // std::array
// [no-equivalent: #include of C++ standard library]
//| #include <cctype>
// [no-equivalent: already imported]
//| #include <cfloat> // DBL_DIG
// [no-equivalent: already imported]
//| #include <chrono>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // SIZE_MAX
// [no-equivalent: #include of C++ standard library]
//| #include <cstdlib> // getenv()
// [no-equivalent: already imported]
//| #include <cstring> /* strerror() */
// [no-equivalent: already imported]
//| #include <ctime>
// [no-equivalent: already imported]
//| #include <exception>
// [no-equivalent: #include of C++ standard library]
//| #include <iostream>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator> // for std::back_inserter
// [no-equivalent: #include of C++ standard library]
//| #include <locale>
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <mutex>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <stdexcept> // std::runtime_error
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <system_error>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//| #include <utility> // std::move
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h> /* Sleep(), GetEnvironmentVariable() */
//| #include <ws2tcpip.h> /* htonl(), ntohl() */
//|
//| #include <shellapi.h> /* CommandLineToArgv() */
//| #else
// [no-equivalent: preprocessor directive]
//| #include <arpa/inet.h>
// [no-equivalent: already imported]
//| #include <sys/stat.h> /* umask() */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #define UTF_CPP_CPLUSPLUS 201703L
// [no-equivalent: replaced library utfcpp]
//| #include <utf8.h>
// [no-equivalent: replaced library utfcpp]
//|
//| #include <curl/curl.h>
use curl_sys::{curl_global_cleanup, curl_global_init, CURLE_OK, CURL_GLOBAL_ALL, CURL_GLOBAL_WIN32};
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <fast_float/fast_float.h>
// [no-equivalent: replaced library fast_float]
//| #include <wildmat.h>
//|
//| #include "libtransmission/transmission.h"
use crate::transmission::*;
//|
//| #include "libtransmission/error-types.h"
use crate::error_types::*;
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/log.h"
use crate::log::*;
//| #include "libtransmission/mime-types.h"
use crate::mime_types::*;
//| #include "libtransmission/serializer.h"
use crate::serializer::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
// [deviation: utils.017]
use crate::tr_strbuf::tr_strbuf;
//| #include "libtransmission/utils.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/values.h"
use crate::values::*;
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| time_t libtransmission::detail::tr_time::current_time = {};
// [no-equivalent: definition; the static current_time is declared in the header section (mod tr_time)]
//|
//| // ---
//|
//| namespace libtransmission::Values
//| {
// [no-equivalent: namespace flattened]
//|
//| // default values; can be overridden by client apps
//| Config::Units<MemoryUnits> Config::memory{ Config::Base::Kibi, "B"sv, "KiB"sv, "MiB"sv, "GiB"sv, "TiB"sv };
pub static Config__memory: std::sync::LazyLock<Config__Units<MemoryUnits>> = std::sync::LazyLock::new(|| Config__Units::<MemoryUnits>::new(Config__Base::Kibi, (sv!("B"), sv!("KiB"), sv!("MiB"), sv!("GiB"), sv!("TiB"))));
//| Config::Units<SpeedUnits> Config::speed{ Config::Base::Kilo, "B/s"sv, "kB/s"sv, "MB/s"sv, "GB/s"sv, "TB/s"sv };
pub static Config__speed: std::sync::LazyLock<Config__Units<SpeedUnits>> = std::sync::LazyLock::new(|| Config__Units::<SpeedUnits>::new(Config__Base::Kilo, (sv!("B/s"), sv!("kB/s"), sv!("MB/s"), sv!("GB/s"), sv!("TB/s"))));
//| Config::Units<StorageUnits> Config::storage{ Config::Base::Kilo, "B"sv, "kB"sv, "MB"sv, "GB"sv, "TB"sv };
pub static Config__storage: std::sync::LazyLock<Config__Units<StorageUnits>> = std::sync::LazyLock::new(|| Config__Units::<StorageUnits>::new(Config__Base::Kilo, (sv!("B"), sv!("kB"), sv!("MB"), sv!("GB"), sv!("TB"))));
//|
//| } // namespace libtransmission::Values
// [no-equivalent: namespace flattened]
//|
//| // ---
//|
//| #if defined(_WIN32) && defined(__clang_analyzer__)
// [no-equivalent-block: inactive configuration (_WIN32)]
//| // See https://github.com/llvm/llvm-project/issues/44701
//| #define WORKAROUND_CLANG_TIDY_GH44701
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| std::optional<std::locale> tr_locale_set_global(char const* locale_name) noexcept
//| {
pub fn tr_locale_set_global(locale_name: &std::ffi::CStr) -> Option<std_locale> {
//| #ifndef WORKAROUND_CLANG_TIDY_GH44701
// [no-equivalent: preprocessor directive]
//|     try
//| #endif
// [no-equivalent: preprocessor directive]
//|     {
match std_locale::new(locale_name) {
Some(__loc) => {
//|         return tr_locale_set_global(std::locale{ locale_name });
return tr_locale_set_global__2(&__loc);
//|     }
}
//| #ifndef WORKAROUND_CLANG_TIDY_GH44701
// [no-equivalent: preprocessor directive]
//|     catch (std::runtime_error const&)
//|     {
None => {
//|         return {};
return None;
//|     }
} }
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| std::optional<std::locale> tr_locale_set_global(std::locale const& locale) noexcept
//| {
pub fn tr_locale_set_global__2(locale: &std_locale) -> Option<std_locale> {
//| #ifndef WORKAROUND_CLANG_TIDY_GH44701
// [no-equivalent: preprocessor directive]
//|     try
//| #endif
// [no-equivalent: preprocessor directive]
//|     {
//|         auto old_locale = std::locale::global(locale);
let old_locale = std_locale::global(locale);
//|
//|         std::cout.imbue(std::locale{});
// [no-equivalent: iostream imbue; Rust output does not use C++ locales]
//|         std::cerr.imbue(std::locale{});
// [no-equivalent: iostream imbue; Rust output does not use C++ locales]
//|
//|         return old_locale;
// [deviation: utils.019]
return Some(old_locale);
//|     }
//| #ifndef WORKAROUND_CLANG_TIDY_GH44701
// [no-equivalent: preprocessor directive]
//|     catch (std::exception const&)
//|     {
//|         return {};
// [no-equivalent: catch branch; std_locale::global cannot raise]
//|     }
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| // ---
//|
// [deviation: utils.130]
// [no-equivalent: BUG-114] Reads into `buf` until it is full, EOF (a read of 0 bytes) or an error; returns (bytes read, no error).
// Upstream's single tr_sys_file_read takes a short read (pipe, signal, Miri's short fd reads) for the whole file.
pub fn tr_file_read_full(fd: tr_sys_file_t, buf: &mut [u8], mut error: Option<&mut tr_error>) -> (usize, bool) {
    let mut filled: usize = 0;
    while filled < buf.len() {
        let mut n_read: u64 = 0;
        if !tr_sys_file_read(fd, &mut buf[filled..], Some(&mut n_read), error.as_deref_mut()) {
            return (filled, false);
        }
        if n_read == 0 {
            break;
        }
        filled = filled.wrapping_add(n_read as usize);
    }
    (filled, true)
}

//| bool tr_file_read(std::string_view filename, std::vector<char>& contents, tr_error* error)
//| {
pub fn tr_file_read(filename: &[u8], contents: &mut Vec<u8>, error: Option<&mut tr_error>) -> bool {
//|     auto const szfilename = tr_pathbuf{ filename };
let szfilename = tr_pathbuf::from_parts(&[&filename]);
//|
//|     /* try to stat the file */
//|     auto local_error = tr_error{};
let mut local_error = tr_error::new();
// [deviation: utils.002]
let mut error = error;
//|     if (error == nullptr)
//|     {
if error.is_none() {
//|         error = &local_error;
error = Some(&mut local_error);
//|     }
}
//|
//|     auto const info = tr_sys_path_get_info(szfilename, 0, error);
// one macro, not a fn: the log call keeps the line of each use
macro_rules! log_read_error {
    () => {
        tr_logAddError!(fmt_runtime(__!(b"Couldn't read '{path}': {error} ({error_code})"), &[("path", &B(filename)), ("error", &B(error.as_ref().unwrap().message())), ("error_code", &error.as_ref().unwrap().code())]));
    };
}
let info = tr_sys_path_get_info(szfilename.sv(), 0, error.as_deref_mut());
//|     if (*error)
//|     {
// [deviation: utils.105] BUG-44 (A12-B6): branch on the stat result; a stale error in the caller's tr_error is output only
if info.is_none() {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error->message()),
//|                 fmt::arg("error_code", error->code())));
// [deviation: utils.003]
log_read_error!();
//|         return false;
return false;
//|     }
}
//|
//|     if (!info || !info->isFile())
//|     {
if info.is_none() || !info.as_ref().unwrap().isFile() {
//|         tr_logAddError(fmt::format(fmt::runtime(_("Couldn't read '{path}': Not a regular file")), fmt::arg("path", filename)));
// [deviation: utils.004]
tr_logAddError!(fmt_runtime(__!(b"Couldn't read '{path}': Not a regular file"), &[("path", &B(filename))]));
//|         error->set(TR_ERROR_EISDIR, "Not a regular file"sv);
error.as_mut().unwrap().set__2(TR_ERROR_EISDIR, sv!("Not a regular file"));
//|         return false;
return false;
//|     }
}
//|
//|     /* Load the torrent file into our buffer */
//|     auto const fd = tr_sys_file_open(szfilename, TR_SYS_FILE_READ | TR_SYS_FILE_SEQUENTIAL, 0, error);
let fd = tr_sys_file_open(szfilename.c_str().as_ptr(), ((TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_SEQUENTIAL.0 as i32)), 0, error.as_deref_mut());
//|     if (fd == TR_BAD_SYS_FILE)
//|     {
if fd == TR_BAD_SYS_FILE {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error->message()),
//|                 fmt::arg("error_code", error->code())));
// [deviation: utils.005]
log_read_error!();
//|         return false;
return false;
//|     }
}
//|
//|     contents.resize(info->size);
// [deviation: utils.105] BUG-44 (A12-B6): a size that does not fit usize is EFBIG, not a truncated length
let Ok(size) = usize::try_from(info.as_ref().unwrap().size) else {
    error.as_mut().unwrap().set_from_errno(libc::EFBIG);
    log_read_error!();
    tr_sys_file_close(fd, None);
    return false;
};
contents.resize(size, 0);
//|     if (!tr_sys_file_read(fd, std::data(contents), info->size, nullptr, error))
//|     {
// [deviation: utils.130] BUG-114: upstream reads once and takes a short read for the whole file; tr_file_read_full loops until `size` bytes or EOF
// (a file that shrank after the stat keeps the bytes read), a failed read is the failure of the call
let (filled, read_ok) = tr_file_read_full(fd, &mut contents[..], error.as_deref_mut());
contents.truncate(filled);
if !read_ok {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't read '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", filename),
//|                 fmt::arg("error", error->message()),
//|                 fmt::arg("error_code", error->code())));
// [deviation: utils.006]
log_read_error!();
//|         tr_sys_file_close(fd);
tr_sys_file_close(fd, None);
//|         return false;
return false;
//|     }
}
//|
//|     tr_sys_file_close(fd);
tr_sys_file_close(fd, None);
//|     return true;
return true;
//| }
}
//|
// [deviation: utils.106] BUG-44 (A12-B5): six random characters for the `.tmp.XXXXXX` suffix (mkstemp's alphabet)
fn save_temp_suffix() -> [u8; 6] {
    use std::hash::{BuildHasher, Hasher};
    const Alphabet: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u32(std::process::id());
    hasher.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let mut bits: u64 = hasher.finish();
    let mut out: [u8; 6] = [0; 6];
    for ch in out.iter_mut() {
        *ch = Alphabet[(bits % 62) as usize];
        bits /= 62;
    }
    return out;
}

// [deviation: utils.106] the `<filename>.tmp.XXXXXX` file for tr_file_save: create_new with mode 0666 (the kernel applies
// the umask), retried with a new suffix while the name exists. Returns the path and the descriptor, or an errno.
fn save_temp_create(filename: &[u8]) -> Result<(tr_pathbuf, tr_sys_file_t), i32> {
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::IntoRawFd;
    for _ in 0..10_000 {
        let mut name = filename.to_vec();
        name.extend_from_slice(b".tmp.");
        name.extend_from_slice(&save_temp_suffix());
        match std::fs::OpenOptions::new().write(true).create_new(true).mode(0o666).open(save_temp_path_of(&name)) {
            Ok(file) => {
                let name_sv: &[u8] = &name;
                return Ok((tr_pathbuf::from_parts(&[&name_sv]), file.into_raw_fd()));
            }
            Err(e) if e.raw_os_error() == Some(libc::EEXIST) => continue,
            Err(e) => return Err(e.raw_os_error().unwrap_or(libc::EINVAL)),
        }
    }
    return Err(libc::EEXIST);
}

fn save_temp_path_of(name: &[u8]) -> &std::path::Path {
    use std::os::unix::ffi::OsStrExt;
    return std::path::Path::new(std::ffi::OsStr::from_bytes(name));
}

fn save_temp_path(tmp: &tr_pathbuf) -> &std::path::Path {
    return save_temp_path_of(tmp.sv());
}

//| bool tr_file_save(std::string_view filename, std::string_view contents, tr_error* error)
//| {
pub fn tr_file_save(filename: &[u8], mut contents: &[u8], mut error: Option<&mut tr_error>) -> bool {
//|     // follow symlinks to find the "real" file, to make sure the temporary
//|     // we build with tr_sys_file_open_temp() is created on the right partition
//|     if (auto const realname = tr_sys_path_resolve(filename); !std::empty(realname) && realname != filename)
//|     {
{
let realname = tr_sys_path_resolve(filename, None);
if !realname.is_empty() && realname != filename {
//|         return tr_file_save(realname, contents, error);
return tr_file_save(&realname, contents, error);
//|     }
} }
//|
//|     // Write it to a temp file first.
//|     // This is a safeguard against edge cases, e.g. disk full, crash while writing, etc.
//|     auto tmp = tr_pathbuf{ filename, ".tmp.XXXXXX"sv };
// [deviation: utils.106] BUG-44 (A12-B5): the temp file is created with create_new + mode 0666, so the kernel applies the
// umask (no process-wide umask(0) window, no fchmod); on any later failure it is unlinked.
let (tmp, fd) = match save_temp_create(filename) {
    Ok(v) => v,
//|     auto const fd = tr_sys_file_open_temp(std::data(tmp), error);
//|     if (fd == TR_BAD_SYS_FILE)
//|     {
    Err(code) => {
        if let Some(e) = error.as_deref_mut() {
            e.set_from_errno(code);
        }
//|         return false;
        return false;
//|     }
    }
};
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|     // set file mode per settings umask()
//|     {
//|         auto const val = ::umask(0);
//|         ::umask(val);
//|         fchmod(fd, 0666 & ~val);
//|     }
// [deviation: utils.106] mode set at creation (see above)
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     // Save the contents. This might take >1 pass.
//|     auto ok = true;
let mut ok = true;
//|     while (!std::empty(contents))
//|     {
while !contents.is_empty() {
//|         auto n_written = uint64_t{};
let mut n_written: u64 = 0;
//|         if (!tr_sys_file_write(fd, std::data(contents), std::size(contents), &n_written, error))
//|         {
if !tr_sys_file_write(fd, contents, Some(&mut n_written), error.as_deref_mut()) {
//|             ok = false;
ok = false;
//|             break;
break;
//|         }
}
// [deviation: utils.106] BUG-44 (A12-B5): a write that makes no progress is EIO, not an endless loop
if n_written == 0 {
    if let Some(e) = error.as_deref_mut() {
        e.set_from_errno(libc::EIO);
    }
    ok = false;
    break;
}
//|         contents.remove_prefix(n_written);
contents = &contents[(n_written as usize).min(contents.len())..];
//|     }
}
//|
//|     // If we saved it to disk successfully, move it from '.tmp' to the correct filename
//|     if (!tr_sys_file_close(fd, error) || !ok || !tr_sys_path_rename(tmp, tr_pathbuf{ filename }, error))
//|     {
if !tr_sys_file_close(fd, error.as_deref_mut()) || !ok || !tr_sys_path_rename__2(&tmp, &tr_pathbuf::from_parts(&[&filename]), error.as_deref_mut()) {
// [deviation: utils.106] BUG-44 (A12-B5): do not leave the temp file behind
let _ = std::fs::remove_file(save_temp_path(&tmp));
//|         return false;
return false;
//|     }
}
//|
//|     tr_logAddTrace(fmt::format("Saved '{}'", filename));
tr_logAddTrace!(bformat!("Saved '{}'", B(filename)));
//|     return true;
return true;
//| }
}
// [no-equivalent: BUG-49 slice form of tr_strv_to_buf, utils.109] BUG-49 (A12-B1): the slice form; `buflen` is `buf.len()`, so no write can leave the buffer.
pub fn tr_strv_to_buf_slice(src: &[u8], buf: &mut [u8]) -> usize {
    let len: usize = src.len();
    if buf.len() >= len {
        buf[..len].copy_from_slice(src);
        if buf.len() > len {
            buf[len] = 0;
        }
    }
    len
}

//|
//| // ---
//|
//| size_t tr_strv_to_buf(std::string_view src, char* buf, size_t buflen)
//| {
/// # Safety
/// `buf` must be null or valid for writes of `buflen` bytes.
// SAFETY: the contract is the `# Safety` section above
pub unsafe fn tr_strv_to_buf(src: &[u8], buf: *mut u8, buflen: usize) -> usize {
//|     size_t const len = std::size(src);
let len: usize = src.len();
//|
//|     if (buflen >= len)
//|     {
if buflen >= len {
//|         auto const out = std::copy(std::begin(src), std::end(src), buf);
// SAFETY: the caller guarantees `buf` points at `buflen` writable bytes (the one raw view; the
// copy and the NUL below are then bounds-checked slice writes).
let dst: &mut [u8] = if buf.is_null() { &mut [] } else { unsafe { std::slice::from_raw_parts_mut(buf, buflen) } };
dst[..len].copy_from_slice(src);
let out: usize = len;
//|
//|         if (buflen > len)
//|         {
if buflen > len {
//|             *out = '\0';
dst[out] = 0;
//|         }
}
//|     }
}
//|
//|     return len;
return len;
//| }
}
//|
/// The C string view of a byte slice: cut at the first NUL (wildmat takes `char const*`).
fn cstr_view(b: &[u8]) -> &[u8] {
    match b.iter().position(|&c| c == 0) {
        Some(n) => &b[..n],
        None => b,
    }
}


//| /* User-level routine. returns whether or not 'text' and 'pattern' matched */
//| bool tr_wildmat(char const* text, char const* pattern)
//| {
pub fn tr_wildmat(text: &[u8], pattern: &[u8]) -> bool {
//|     // TODO(ckerr): replace wildmat with base/strings/pattern.cc
//|     // wildmat wants these to be zero-terminated.
//|     return (pattern[0] == '*' && pattern[1] == '\0') || DoMatch(text, pattern) > 0;
let text = cstr_view(text);
let pattern = cstr_view(pattern);
return pattern == b"*" || wildmat_do_match(text, 0, pattern, 0) > 0;
//| }
}
//|
//| char const* tr_strerror(int errnum)
//| {
// [deviation: utils.103] BUG-44 (A12-B16): owned text from the XSI strerror_r into a local buffer (strerror is not thread-safe)
pub fn tr_strerror(errnum: i32) -> Vec<u8> {
//|     if (char const* const ret = strerror(errnum); ret != nullptr)
//|     {
{
let mut buf = [0u8; 1024];
// SAFETY: buf is a writable local buffer of buf.len() bytes; libc::strerror_r is the XSI variant
// (__xpg_strerror_r on glibc), which writes at most buflen bytes, NUL-terminated, into it.
let rc = unsafe { libc::strerror_r(errnum, buf.as_mut_ptr() as *mut c_char, buf.len()) };
let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
// an unknown errno gives EINVAL with "Unknown error N" in buf, the text strerror returns
if (rc == 0 || rc == libc::EINVAL) && len > 0 {
//|         return ret;
return buf[..len].to_vec();
//|     }
} }
//|
//|     return "Unknown Error";
return b"Unknown Error".to_vec();
//| }
}
//|
//| // ---
//|
//| std::string_view tr_strv_strip(std::string_view str)
//| {
pub fn tr_strv_strip(mut str: &[u8]) -> &[u8] {
//|     auto constexpr Test = [](auto ch)
//|     {
let Test = |ch: u8| -> i32 {
//|         return isspace(static_cast<unsigned char>(ch));
// the C-locale isspace set: space, \t \n \v \f \r
return matches!(ch, b' ' | b'\t'..=b'\r') as i32;
//|     };
};
//|
//|     auto const it = std::find_if_not(std::begin(str), std::end(str), Test);
// [gap: stl find_if_not]
let it: usize = str.iter().position(|e| Test(*e) == 0).unwrap_or(str.len());
//|     str.remove_prefix(std::distance(std::begin(str), it));
str = &str[it..];
//|
//|     auto const rit = std::find_if_not(std::rbegin(str), std::rend(str), Test);
let rit: usize = str.iter().rev().position(|e| Test(*e) == 0).unwrap_or(str.len());
//|     str.remove_suffix(std::distance(std::rbegin(str), rit));
str = &str[..str.len().wrapping_sub(rit)];
//|
//|     return str;
return str;
//| }
}
//|
//| // ---
//|
//| uint64_t tr_time_msec()
//| {
pub fn tr_time_msec() -> u64 {
//|     return std::chrono::system_clock::now().time_since_epoch() / 1ms;
return (system_clock::now().time_since_epoch() / nanoseconds::from(milliseconds(1))) as u64;
//| }
}
//|
//| // ---
//|
//| double tr_getRatio(uint64_t numerator, uint64_t denominator)
//| {
pub fn tr_getRatio(numerator: u64, denominator: u64) -> f64 {
//|     if (denominator > 0)
//|     {
if denominator > 0 {
//|         return numerator / static_cast<double>(denominator);
return (numerator as f64) / (denominator as f64);
//|     }
}
//|
//|     if (numerator > 0)
//|     {
if numerator > 0 {
//|         return TR_RATIO_INF;
return TR_RATIO_INF as f64;
//|     }
}
//|
//|     return TR_RATIO_NA;
return TR_RATIO_NA as f64;
//| }
}
//|
//| // ---
//|
//| #if !(defined(__APPLE__) && defined(__clang__))
// [no-equivalent: preprocessor directive]
//|
//| std::string tr_strv_convert_utf8(std::string_view sv)
//| {
pub fn tr_strv_convert_utf8(sv: &[u8]) -> Vec<u8> {
//|     return tr_strv_replace_invalid(sv);
return tr_strv_replace_invalid(sv, 0xFFFD);
//| }
}
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| std::string tr_strv_replace_invalid(std::string_view sv, uint32_t replacement)
//| {
pub fn tr_strv_replace_invalid(mut sv: &[u8], replacement: u32) -> Vec<u8> {
//|     // stripping characters after first \0
//|     if (auto first_null = sv.find('\0'); first_null != std::string::npos)
//|     {
{
let first_null = sv_find(sv, &b'\0');
if first_null != usize::MAX {
//|         sv = { std::data(sv), first_null };
sv = &sv[..first_null];
//|     }
} }
//|     auto out = std::string{};
let mut out: Vec<u8> = Vec::new();
//|     out.reserve(std::size(sv));
out.reserve(sv.len());
//|     utf8::unchecked::replace_invalid(std::data(sv), std::data(sv) + std::size(sv), std::back_inserter(out), replacement);
// [deviation: utils.008]
// [gap: shim::utf8_replace_invalid signature assumed (sv, u32) -> Vec<u8>]
out.extend_from_slice(&utf8_replace_invalid(sv, replacement));
//|     return out;
return out;
//| }
}
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|
//| std::string tr_win32_native_to_utf8(std::wstring_view in)
//| {
//|     auto out = std::string{};
//|     out.resize(WideCharToMultiByte(CP_UTF8, 0, std::data(in), std::size(in), nullptr, 0, nullptr, nullptr));
//|     [[maybe_unused]] auto
//|         len = WideCharToMultiByte(CP_UTF8, 0, std::data(in), std::size(in), std::data(out), std::size(out), nullptr, nullptr);
//|     TR_ASSERT(len == std::size(out));
//|     return out;
//| }
//|
//| std::wstring tr_win32_utf8_to_native(std::string_view in)
//| {
//|     auto out = std::wstring{};
//|     out.resize(MultiByteToWideChar(CP_UTF8, 0, std::data(in), std::size(in), nullptr, 0));
//|     [[maybe_unused]] auto len = MultiByteToWideChar(CP_UTF8, 0, std::data(in), std::size(in), std::data(out), std::size(out));
//|     TR_ASSERT(len == std::size(out));
//|     return out;
//| }
//|
//| std::string tr_win32_format_message(uint32_t code)
//| {
//|     wchar_t* wide_text = nullptr;
//|     auto const wide_size = FormatMessageW(
//|         FORMAT_MESSAGE_ALLOCATE_BUFFER | FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS,
//|         nullptr,
//|         code,
//|         0,
//|         reinterpret_cast<LPWSTR>(&wide_text),
//|         0,
//|         nullptr);
//|
//|     if (wide_size == 0)
//|     {
//|         return fmt::format("Unknown error ({:#08x})", code);
//|     }
//|
//|     auto text = std::string{};
//|
//|     if (wide_size != 0 && wide_text != nullptr)
//|     {
//|         text = tr_win32_native_to_utf8({ wide_text, wide_size });
//|     }
//|
//|     LocalFree(wide_text);
//|
//|     // Most (all?) messages contain "\r\n" in the end, chop it
//|     while (!std::empty(text) && isspace(text.back()) != 0)
//|     {
//|         text.resize(text.size() - 1);
//|     }
//|
//|     return text;
//| }
//|
//| namespace
//| {
//| namespace tr_main_win32_impl
//| {
//|
//| std::optional<std::vector<std::string>> win32MakeUtf8Argv()
//| {
//|     int argc = 0;
//|     auto argv = std::vector<std::string>{};
//|     if (wchar_t** wargv = CommandLineToArgvW(GetCommandLineW(), &argc); wargv != nullptr)
//|     {
//|         for (int i = 0; i < argc; ++i)
//|         {
//|             if (wargv[i] == nullptr)
//|             {
//|                 break;
//|             }
//|
//|             auto str = tr_win32_native_to_utf8(wargv[i]);
//|             if (std::empty(str))
//|             {
//|                 break;
//|             }
//|
//|             argv.emplace_back(std::move(str));
//|         }
//|
//|         LocalFree(reinterpret_cast<HLOCAL>(wargv));
//|     }
//|
//|     if (static_cast<int>(std::size(argv)) == argc)
//|     {
//|         return argv;
//|     }
//|
//|     return {};
//| }
//|
//| } // namespace tr_main_win32_impl
//| } // namespace
//|
//| int tr_main_win32(int argc, char** argv, int (*real_main)(int, char**))
//| {
//|     using namespace tr_main_win32_impl;
//|
//|     SetConsoleCP(CP_UTF8);
//|     SetConsoleOutputCP(CP_UTF8);
//|
//|     // build an argv from GetCommandLineW + CommandLineToArgvW
//|     if (auto argv_strs = win32MakeUtf8Argv(); argv_strs)
//|     {
//|         auto argv_cstrs = std::vector<char*>{};
//|         argv_cstrs.reserve(std::size(*argv_strs));
//|         std::transform(
//|             std::begin(*argv_strs),
//|             std::end(*argv_strs),
//|             std::back_inserter(argv_cstrs),
//|             [](auto& str) { return std::data(str); });
//|         argv_cstrs.push_back(nullptr); // argv is nullptr-terminated
//|         return (*real_main)(std::size(*argv_strs), std::data(argv_cstrs));
//|     }
//|
//|     return (*real_main)(argc, argv);
//| }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace tr_num_parse_range_impl
//| {
mod tr_num_parse_range_impl {
use super::*;
//|
//| struct number_range
//| {
//|     int low;
// [no-equivalent: field; see struct number_range below]
//|     int high;
// [no-equivalent: field; see struct number_range below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct number_range {
    pub low: i32,
    pub high: i32,
}
//|
//| /**
//|  * This should be a single number (ex. "6") or a range (ex. "6-9").
//|  * Anything else is an error and will return failure.
//|  */
//| bool parseNumberSection(std::string_view str, number_range& range)
//| {
pub fn parseNumberSection(mut str: &[u8], range: &mut number_range) -> bool {
//|     auto constexpr Delimiter = "-"sv;
const Delimiter: &[u8] = sv!("-");
//|
//|     auto const first = tr_num_parse<int>(str, &str);
let first = tr_num_parse::<i32>(str, Some(&mut str), 10);
//|     if (!first)
//|     {
if first.is_none() {
//|         return false;
return false;
//|     }
}
//|
//|     range.low = range.high = *first;
range.high = first.unwrap();
range.low = range.high;
//|     if (std::empty(str))
//|     {
if str.is_empty() {
//|         return true;
return true;
//|     }
}
//|
//|     if (!tr_strv_starts_with(str, Delimiter))
//|     {
if !tr_strv_starts_with__2(str, Delimiter) {
//|         return false;
return false;
//|     }
}
//|
//|     str.remove_prefix(std::size(Delimiter));
str = &str[Delimiter.len()..];
//|     auto const second = tr_num_parse<int>(str);
let second = tr_num_parse::<i32>(str, None, 10);
//|     if (!second)
//|     {
if second.is_none() {
//|         return false;
return false;
//|     }
}
//|
//|     range.high = *second;
range.high = second.unwrap();
//|     return true;
return true;
//| }
}
//|
//| } // namespace tr_num_parse_range_impl
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| /**
//|  * Given a string like "1-4" or "1-4,6,9,14-51", this allocates and returns an
//|  * array of setmeCount ints of all the values in the array.
//|  * For example, "5-8" will return [ 5, 6, 7, 8 ] and setmeCount will be 4.
//|  * If a fragment of the string can't be parsed, nullptr is returned.
//|  */
//| std::vector<int> tr_num_parse_range(std::string_view str)
//| {
// [deviation: utils.107] BUG-44 (A12-B7): a malformed fragment empties the result (upstream kept the values parsed before
// it, contradicting the comment above), and `max` caps how many values the ranges may expand to (counted before the
// duplicates are removed); more than `max` also gives an empty result instead of an unbounded allocation.
pub fn tr_num_parse_range(mut str: &[u8], max: usize) -> Vec<i32> {
//|     using namespace tr_num_parse_range_impl;
use tr_num_parse_range_impl::*;
//|
//|     auto values = std::vector<int>{};
let mut values: Vec<i32> = Vec::new();
//|     auto token = std::string_view{};
let mut token: &[u8] = b"";
//|     auto range = number_range{};
let mut range = number_range { low: 0, high: 0 };
//|     while (tr_strv_sep(&str, &token, ',') && parseNumberSection(token, range))
//|     {
while tr_strv_sep__4(&mut str, &mut token, b',') {
if !parseNumberSection(token, &mut range) {
    return Vec::new();
}
if range.low <= range.high && (range.high as i64 - range.low as i64 + 1) as u64 > max.saturating_sub(values.len()) as u64 {
    return Vec::new();
}
//|         for (auto i = range.low; i <= range.high; ++i)
//|         {
{
// [upstream-bug: UB-utils-004]
// [deviation: utils.020]
// [p6-fix: UB-utils-004] `i <= INT_MAX` is always true for high == INT_MAX; the inclusive range stops at high without overflowing.
//|             values.emplace_back(i);
values.extend(range.low..=range.high);
//|         }
}
//|     }
}
//|
//|     std::sort(std::begin(values), std::end(values));
values.sort_unstable();
//|     values.erase(std::unique(std::begin(values), std::end(values)), std::end(values));
// [gap: stl unique]
values.dedup();
//|     return values;
return values;
//| }
}
//|
//| // ---
//|
//| double tr_truncd(double x, int decimal_places)
//| {
pub fn tr_truncd(x: f64, decimal_places: i32) -> f64 {
//|     auto buf = std::array<char, 128>{};
// [deviation: utils.104] BUG-44 (A12-B2): a String instead of the stack buffer, cut at 127 characters as format_to_n
// does, so the '.' cut below can never write past the text (upstream overflows for |x| around 1e124..1e126)
//|     auto const [out, len] = fmt::format_to_n(std::data(buf), std::size(buf) - 1, "{:.{}f}", x, DBL_DIG);
// [deviation: utils.009]
let mut buf: String = fmt_fixed(x, f64::DIGITS as usize);
buf.truncate(127);
//|     *out = '\0';
//|
//|     if (auto* const pt = strchr(std::data(buf), '.'); pt != nullptr)
//|     {
if let Some(pt) = buf.find('.') {
//|         pt[decimal_places != 0 ? decimal_places + 1 : 0] = '\0';
// [deviation: utils.104] a negative decimal_places counts as 0 (upstream indexes before the '.' or far past the buffer)
let decimal_places = decimal_places.max(0) as usize;
buf.truncate(if decimal_places != 0 { pt + decimal_places + 1 } else { pt });
//|     }
}
//|
//|     return tr_num_parse<double>(std::data(buf)).value_or(0.0);
return tr_num_parse__2::<f64>(buf.as_bytes(), None).unwrap_or(0.0);
//| }
}
//|
//| std::string tr_strpercent(double x)
//| {
pub fn tr_strpercent(x: f64) -> Vec<u8> {
//|     if (x < 5.0)
//|     {
if x < 5.0 {
//|         return fmt::format("{:.2Lf}", tr_truncd(x, 2));
// [deviation: utils.010]
return fmt_locale_float(tr_truncd(x, 2), 2).into_bytes();
//|     }
}
//|
//|     if (x < 100.0)
//|     {
if x < 100.0 {
//|         return fmt::format("{:.1Lf}", tr_truncd(x, 1));
// [deviation: utils.011]
return fmt_locale_float(tr_truncd(x, 1), 1).into_bytes();
//|     }
}
//|
//|     return fmt::format("{:.0Lf}", x);
// [deviation: utils.012]
return fmt_locale_float(x, 0).into_bytes();
//| }
}
//|
//| std::string tr_strratio(double ratio, std::string_view const none, std::string_view const infinity)
//| {
pub fn tr_strratio(ratio: f64, none: &[u8], infinity: &[u8]) -> Vec<u8> {
//|     if ((int)ratio == TR_RATIO_NA)
//|     {
// [upstream-bug: UB-utils-002]
// [deviation: utils.108] BUG-44 (UB-utils-002): compare with the exact sentinel, not the truncated value (-1.5 is not NA)
if ratio == TR_RATIO_NA as f64 {
//|         return std::string{ none };
return none.to_vec();
//|     }
}
//|
//|     if ((int)ratio == TR_RATIO_INF)
//|     {
if ratio == TR_RATIO_INF as f64 {
//|         return std::string{ infinity };
return infinity.to_vec();
//|     }
}
//|
//|     return tr_strpercent(ratio);
return tr_strpercent(ratio);
//| }
}
//|
//| // ---
//|
//| bool tr_file_move(std::string_view oldpath_in, std::string_view newpath_in, bool allow_copy, tr_error* error)
//| {
pub fn tr_file_move(oldpath_in: &[u8], newpath_in: &[u8], allow_copy: bool, error: Option<&mut tr_error>) -> bool {
//|     auto const oldpath = tr_pathbuf{ oldpath_in };
let oldpath = tr_pathbuf::from_parts(&[&oldpath_in]);
//|     auto const newpath = tr_pathbuf{ newpath_in };
let newpath = tr_pathbuf::from_parts(&[&newpath_in]);
//|
//|     auto local_error = tr_error{};
let mut local_error = tr_error::new();
// [deviation: utils.013]
let mut error = error;
//|     if (error == nullptr)
//|     {
if error.is_none() {
//|         error = &local_error;
error = Some(&mut local_error);
//|     }
}
//|
//|     // make sure the old file exists
//|     auto const info = tr_sys_path_get_info(oldpath, 0, error);
let info = tr_sys_path_get_info(oldpath.sv(), 0, error.as_deref_mut());
//|     if (!info)
//|     {
if info.is_none() {
//|         error->prefix_message("Unable to get information on old file: ");
error.as_mut().unwrap().prefix_message(b"Unable to get information on old file: ");
//|         return false;
return false;
//|     }
}
//|     if (!info->isFile())
//|     {
if !info.as_ref().unwrap().isFile() {
//|         error->set(TR_ERROR_EINVAL, "Old path does not point to a file."sv);
error.as_mut().unwrap().set__2(TR_ERROR_EINVAL, sv!("Old path does not point to a file."));
//|         return false;
return false;
//|     }
}
//|
//|     // ensure the target directory exists
//|     auto newdir = tr_pathbuf{ newpath };
let mut newdir = tr_pathbuf::from_parts(&[&newpath]);
//|     newdir.popdir();
newdir.popdir();
//|     if (!tr_sys_dir_create(newdir, TR_SYS_DIR_CREATE_PARENTS, 0777, error))
//|     {
if !tr_sys_dir_create__2(&newdir, TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o777, error.as_deref_mut()) {
//|         error->prefix_message("Unable to create directory for new file: ");
error.as_mut().unwrap().prefix_message(b"Unable to create directory for new file: ");
//|         return false;
return false;
//|     }
}
//|
//|     if (allow_copy)
//|     {
if allow_copy {
//|         // they might be on the same filesystem...
//|         if (tr_sys_path_rename(oldpath, newpath))
//|         {
if tr_sys_path_rename__2(&oldpath, &newpath, None) {
//|             return true;
return true;
//|         }
}
//|     }
}
//|     else
//|     {
else {
//|         // do the actual moving
//|         if (tr_sys_path_rename(oldpath, newpath, error))
//|         {
if tr_sys_path_rename__2(&oldpath, &newpath, error.as_deref_mut()) {
//|             return true;
return true;
//|         }
}
//|         error->prefix_message("Unable to move file: ");
error.as_mut().unwrap().prefix_message(b"Unable to move file: ");
//|         return false;
return false;
//|     }
}
//|
//|     /* Otherwise, copy the file. */
//|     if (!tr_sys_path_copy(oldpath, newpath, error))
//|     {
if !tr_sys_path_copy(oldpath.c_str().as_ptr(), newpath.c_str().as_ptr(), error.as_deref_mut()) {
//|         error->prefix_message("Unable to copy: ");
error.as_mut().unwrap().prefix_message(b"Unable to copy: ");
//|         return false;
return false;
//|     }
}
//|
//|     if (auto log_error = tr_error{}; !tr_sys_path_remove(oldpath, &log_error))
//|     {
{
let mut log_error = tr_error::new();
if !tr_sys_path_remove__2(&oldpath, Some(&mut log_error)) {
//|         tr_logAddError(
//|             fmt::format(
//|                 fmt::runtime(_("Couldn't remove '{path}': {error} ({error_code})")),
//|                 fmt::arg("path", oldpath),
//|                 fmt::arg("error", log_error.message()),
//|                 fmt::arg("error_code", log_error.code())));
// [deviation: utils.014]
tr_logAddError!(fmt_runtime(__!(b"Couldn't remove '{path}': {error} ({error_code})"), &[("path", &oldpath), ("error", &B(log_error.message())), ("error_code", &log_error.code())]));
//|     }
} }
//|
//|     return true;
return true;
//| }
}
//|
//| // ---
//|
//| uint64_t tr_htonll(uint64_t hostlonglong)
//| {
pub fn tr_htonll(hostlonglong: u64) -> u64 {
//| #ifdef HAVE_HTONLL
// [no-equivalent-block: inactive configuration (HAVE_HTONLL)]
//|
//|     return htonll(hostlonglong);
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     /* fallback code by bdonlan at https://stackoverflow.com/questions/809902/64-bit-ntohl-in-c/875505#875505 */
//|     union
//|     {
//|         std::array<uint32_t, 2> lx;
// [no-equivalent: field; the union is not needed, see to_be/from_be below]
//|         uint64_t llx;
// [no-equivalent: field; the union is not needed, see to_be/from_be below]
//|     } u = {};
//|     u.lx[0] = htonl(hostlonglong >> 32);
// [gap: the two htonl halves read back as one u64 are exactly `u64::to_be`]
//|     u.lx[1] = htonl(hostlonglong & 0xFFFFFFFFULL);
// [gap: see the line above]
//|     return u.llx;
return hostlonglong.to_be();
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| uint64_t tr_ntohll(uint64_t netlonglong)
//| {
pub fn tr_ntohll(netlonglong: u64) -> u64 {
//| #ifdef HAVE_NTOHLL
// [no-equivalent-block: inactive configuration (HAVE_NTOHLL)]
//|
//|     return ntohll(netlonglong);
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     /* fallback code by bdonlan at https://stackoverflow.com/questions/809902/64-bit-ntohl-in-c/875505#875505 */
//|     union
//|     {
//|         std::array<uint32_t, 2> lx;
// [no-equivalent: field; the union is not needed, see to_be/from_be below]
//|         uint64_t llx;
// [no-equivalent: field; the union is not needed, see to_be/from_be below]
//|     } u = {};
//|     u.llx = netlonglong;
// [gap: the union store is not needed, see `u64::from_be` below]
//|     return ((uint64_t)ntohl(u.lx[0]) << 32) | (uint64_t)ntohl(u.lx[1]);
return u64::from_be(netlonglong);
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| // --- ENVIRONMENT
//|
// [no-equivalent: BUG-49 &CStr form of tr_env_key_exists, utils.110] BUG-49 (A12-B1): the `&CStr` form, a safe API; the raw-pointer form is deleted (BUG-49, no caller left).
pub fn tr_env_key_exists_cstr(key: &std::ffi::CStr) -> bool {
    std::env::var_os(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(key.to_bytes())).is_some()
}

//| bool tr_env_key_exists(char const* key) noexcept
//| {
// [no-equivalent: BUG-49 the raw-pointer form is deleted, no caller left; the body is tr_env_key_exists_cstr above]
//|     TR_ASSERT(key != nullptr);
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|     return GetEnvironmentVariableA(key, nullptr, 0) != 0;
//| #else
// [no-equivalent: preprocessor directive]
//|     return getenv(key) != nullptr;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
//|
//| std::string tr_env_get_string(std::string_view key, std::string_view default_value)
//| {
pub fn tr_env_get_string(key: &[u8], default_value: &[u8]) -> Vec<u8> {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|
//|     if (auto const wide_key = tr_win32_utf8_to_native(key); !std::empty(wide_key))
//|     {
//|         if (auto const size = GetEnvironmentVariableW(wide_key.c_str(), nullptr, 0); size != 0)
//|         {
//|             auto wide_val = std::wstring{};
//|             wide_val.resize(size);
//|             if (GetEnvironmentVariableW(wide_key.c_str(), std::data(wide_val), std::size(wide_val)) == std::size(wide_val) - 1)
//|             {
//|                 TR_ASSERT(wide_val.back() == L'\0');
//|                 wide_val.resize(std::size(wide_val) - 1);
//|                 return tr_win32_native_to_utf8(wide_val);
//|             }
//|         }
//|     }
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     auto const szkey = tr_strbuf<char, 256>{ key };
let szkey = tr_strbuf::<256>::from_parts(&[&key]);
//|
//|     if (auto const* const value = getenv(szkey); value != nullptr)
//|     {
{
// getenv sees the key up to its first NUL (the tr_strbuf copy is NUL-terminated)
let key_c: &[u8] = key.split(|&c| c == 0).next().unwrap_or(&[]);
let value: Option<std::ffi::OsString> = std::env::var_os(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(key_c));
if let Some(value) = value {
//|         return value;
return std::os::unix::ffi::OsStringExt::into_vec(value);
//|     }
} }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     return std::string{ default_value };
return default_value.to_vec();
//| }
}
//|
//| // ---
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace tr_net_init_impl
//| {
mod tr_net_init_impl {
use super::*;
//| class tr_net_init_mgr
//| {
//| private:
// [no-equivalent: access specifier]
//|     tr_net_init_mgr()
//|     {
impl tr_net_init_mgr {
fn new() -> Self {
let mut this = Self;
//|         // try to init curl with default settings (currently ssl support + win32 sockets)
//|         // but if that fails, we need to init win32 sockets as a bare minimum
//|         if (curl_global_init(CURL_GLOBAL_ALL) != CURLE_OK)
// SAFETY: plain libcurl global initialisation call.
if unsafe { curl_global_init(CURL_GLOBAL_ALL as std::os::raw::c_long) } != CURLE_OK {
//|         {
//|             curl_global_init(CURL_GLOBAL_WIN32);
// SAFETY: as above.
unsafe { curl_global_init(CURL_GLOBAL_WIN32 as std::os::raw::c_long); }
//|         }
}
//|     }
this
}
}
//|
//| public:
// [no-equivalent: access specifier]
//|     tr_net_init_mgr(tr_net_init_mgr const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_net_init_mgr(tr_net_init_mgr&&) = delete;
// [no-equivalent: deleted special member]
//|     tr_net_init_mgr& operator=(tr_net_init_mgr const&) = delete;
// [no-equivalent: deleted special member]
//|     tr_net_init_mgr& operator=(tr_net_init_mgr&&) = delete;
// [no-equivalent: deleted special member]
//|     ~tr_net_init_mgr()
//|     {
impl Drop for tr_net_init_mgr {
fn drop(&mut self) {
//|         curl_global_cleanup();
// SAFETY: plain libcurl global cleanup call.
unsafe { curl_global_cleanup(); }
//|     }
}
}
//|
//|     static void create()
//|     {
impl tr_net_init_mgr {
pub fn create() {
//|         if (!instance)
//|         {
if tr_net_init_mgr__instance.get().is_none() {
//|             instance = std::unique_ptr<tr_net_init_mgr>{ new tr_net_init_mgr };
let _ = tr_net_init_mgr__instance.set(Box::new(tr_net_init_mgr::new())); // set once: runs under call_once and only when get() is None, so Err cannot happen
//|         }
}
//|     }
}
}
//|
//| private:
// [no-equivalent: access specifier]
//|     static std::unique_ptr<tr_net_init_mgr> instance;
// [no-equivalent: static member declaration; definition below]
//| };
pub struct tr_net_init_mgr;
//|
//| std::unique_ptr<tr_net_init_mgr> tr_net_init_mgr::instance;
// [deviation: utils.018]
static tr_net_init_mgr__instance: std::sync::OnceLock<Box<tr_net_init_mgr>> = std::sync::OnceLock::new();
//|
//| } // namespace tr_net_init_impl
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| void tr_lib_init()
//| {
pub fn tr_lib_init() {
//|     static auto once = std::once_flag{};
static once: std::sync::Once = std::sync::Once::new();
//|     std::call_once(
//|         once,
//|         []
//|         {
once.call_once(|| {
//|             tr_net_init_impl::tr_net_init_mgr::create();
tr_net_init_impl::tr_net_init_mgr::create();
//|
//|             libtransmission::serializer::Converters::ensure_default_converters();
serializer::Converters::ensure_default_converters();
//|         });
});
//| }
}
//|
//| // --- mime-type
//|
//| std::string_view tr_get_mime_type_for_filename(std::string_view filename)
//| {
pub fn tr_get_mime_type_for_filename(filename: &[u8]) -> &'static [u8] {
//|     auto constexpr Compare = [](mime_type_suffix const& entry, auto const& suffix)
//|     {
let Compare = |entry: &mime_type_suffix, suffix: &Vec<u8>| -> bool {
//|         return entry.suffix < suffix;
return entry.suffix < &suffix[..];
//|     };
};
//|
//|     if (auto const pos = filename.rfind('.'); pos != std::string_view::npos)
//|     {
{
// [gap: stl rfind]
let pos: usize = filename.iter().rposition(|c| *c == b'.').unwrap_or(usize::MAX);
if pos != usize::MAX {
//|         auto const suffix_lc = tr_strlower(filename.substr(pos + 1));
let suffix_lc = tr_strlower(&filename[pos.wrapping_add(1)..]);
//|         auto const it = std::lower_bound(std::begin(MimeTypeSuffixes), std::end(MimeTypeSuffixes), suffix_lc, Compare);
let it: usize = MimeTypeSuffixes.partition_point(|e| Compare(e, &suffix_lc));
//|         if (it != std::end(MimeTypeSuffixes) && suffix_lc == it->suffix)
//|         {
if it != MimeTypeSuffixes.len() && suffix_lc == MimeTypeSuffixes[it].suffix {
//|             std::string_view mime_type = it->mime_type;
let mut mime_type: &'static [u8] = MimeTypeSuffixes[it].mime_type;
//|
//|             // https://github.com/transmission/transmission/issues/5965#issuecomment-1704421231
//|             // An mp4 file's correct mime-type depends on the codecs used in the file,
//|             // which we have no way of inspecting and which might not be downloaded yet.
//|             // Let's use `video/mp4` since that's by far the most common use case for torrents.
//|             if (mime_type == "application/mp4")
//|             {
if mime_type == sv!("application/mp4") {
//|                 mime_type = "video/mp4";
mime_type = sv!("video/mp4");
//|             }
}
//|
//|             return mime_type;
return mime_type;
//|         }
}
//|     }
} }
//|
//|     // https://developer.mozilla.org/en-US/docs/Web/HTTP/Basics_of_HTTP/MIME_types/Common_types
//|     // application/octet-stream is the default value.
//|     // An unknown file type should use this type.
//|     auto constexpr Fallback = "application/octet-stream"sv;
const Fallback: &[u8] = sv!("application/octet-stream");
//|     return Fallback;
return Fallback;
//| }
}
//|
//| // --- parseNum()
//|
//| #if defined(__GNUC__) && !__has_include(<charconv>)
// [no-equivalent-block: inactive configuration (__has_include(<charconv>))]
//|
//| #include <iomanip> // std::setbase
//| #include <sstream>
//|
//| template<typename T, std::enable_if_t<std::is_integral_v<T>, bool> = true>
//| [[nodiscard]] std::optional<T> tr_num_parse(std::string_view str, std::string_view* remainder, int base)
//| {
//|     auto val = T{};
//|     auto const tmpstr = std::string(std::data(str), std::min(std::size(str), size_t{ 64 }));
//|     auto sstream = std::stringstream{ tmpstr };
//|     auto const oldpos = sstream.tellg();
//|     /* The base parameter only works for bases 8, 10 and 16.
//|        All other bases will be converted to 0 which activates the
//|        prefix based parsing and therefore decimal in our usual cases.
//|        This differs from the from_chars solution below. */
//|     sstream >> std::setbase(base) >> val;
//|     auto const newpos = sstream.tellg();
//|     if ((newpos == oldpos) || (sstream.fail() && !sstream.eof()))
//|     {
//|         return std::nullopt;
//|     }
//|     if (remainder != nullptr)
//|     {
//|         *remainder = str;
//|         remainder->remove_prefix(sstream.eof() ? std::size(str) : newpos - oldpos);
//|     }
//|     return val;
//| }
//|
//| #else // #if defined(__GNUC__) && !__has_include(<charconv>)
// [no-equivalent: preprocessor directive]
//|
//| #include <charconv> // std::from_chars()
// [no-equivalent: #include of C++ standard library]
//|
//| template<typename T, std::enable_if_t<std::is_integral_v<T>, bool>>
//| [[nodiscard]] std::optional<T> tr_num_parse(std::string_view str, std::string_view* remainder, int base)
//| {
pub fn tr_num_parse<'a, T: CInt>(str: &'a [u8], remainder: Option<&mut &'a [u8]>, base: i32) -> Option<T> {
//|     auto val = T{};
// [gap: the initial value is overwritten by the parse result below]
//|     auto const* const begin_ch = std::data(str);
// [gap: the pointer pair is the slice `str` itself]
//|     auto const* const end_ch = begin_ch + std::size(str);
// [gap: the pointer pair is the slice `str` itself]
//|     /* The base parameter works for any base from 2 to 36 (inclusive).
//|        This is different from the behaviour of the stringstream
//|        based solution above. */
//|     auto const result = std::from_chars(begin_ch, end_ch, val, base);
// [deviation: utils.015]
let result = shim::from_chars_int::<T>(str, base);
let val = result.value;
//|     if (result.ec != std::errc{})
//|     {
if result.ec != shim::fast_float::Errc::Ok {
//|         return std::nullopt;
return None;
//|     }
}
//|     if (remainder != nullptr)
//|     {
if let Some(remainder) = remainder {
//|         *remainder = str;
*remainder = str;
//|         remainder->remove_prefix(result.ptr - std::data(str));
*remainder = &(*remainder)[result.ptr..];
//|     }
}
//|     return val;
return Some(val);
//| }
}
//|
//| #endif // #if defined(__GNUC__) && !__has_include(<charconv>)
// [no-equivalent: preprocessor directive]
//|
//| template std::optional<long long> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<long> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<int> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<char> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//|
//| template std::optional<unsigned long long> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<unsigned long> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<unsigned int> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<unsigned short> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//| template std::optional<unsigned char> tr_num_parse(std::string_view str, std::string_view* remainder, int base);
// [no-equivalent: explicit template instantiation]
//|
//| template<typename T, std::enable_if_t<std::is_floating_point_v<T>, bool>>
//| [[nodiscard]] std::optional<T> tr_num_parse(std::string_view str, std::string_view* remainder)
//| {
// [gap: floating-point bound trait; the shim has no float counterpart of CInt]
pub trait tr_num_parse__Float: Copy + Default {
fn from_f64(x: f64) -> Self;
}
impl tr_num_parse__Float for f64 {
fn from_f64(x: f64) -> Self { x }
}
impl tr_num_parse__Float for f32 {
fn from_f64(x: f64) -> Self { x as f32 }
}
pub fn tr_num_parse__2<'a, T: tr_num_parse__Float>(str: &'a [u8], remainder: Option<&mut &'a [u8]>) -> Option<T> {
//|     auto const* const begin_ch = std::data(str);
// [gap: the pointer pair is the slice `str` itself]
//|     auto const* const end_ch = begin_ch + std::size(str);
// [gap: the pointer pair is the slice `str` itself]
//|     auto val = T{};
// [gap: the initial value is overwritten by the parse result below]
//|     auto const result = fast_float::from_chars(begin_ch, end_ch, val);
// [deviation: utils.016]
let result = from_chars_f64(str);
let val = T::from_f64(result.value);
//|     if (result.ec != std::errc{})
//|     {
if result.ec != crate::shim::fast_float::Errc::Ok {
//|         return std::nullopt;
return None;
//|     }
}
//|     if (remainder != nullptr)
//|     {
if let Some(remainder) = remainder {
//|         *remainder = str;
*remainder = str;
//|         remainder->remove_prefix(result.ptr - std::data(str));
// result.ptr is the offset of the end of the parsed prefix within str.
*remainder = &(*remainder)[result.ptr..];
//|     }
}
//|     return val;
return Some(val);
//| }
}
//|
//| template std::optional<double> tr_num_parse(std::string_view sv, std::string_view* remainder);
// [no-equivalent: explicit template instantiation]
// PORT-02a (D-695, D-697): the wildmat port in the 1:1 form. The two sections below hold wildmat.h and wildmat.c complete;
// `//|` lines are the C lines, the Rust line follows its C line. The wrapper `tr_wildmat` stays in the utils.cc section above.
// Code is unchanged from its earlier place above the wrapper; only comments were added (docs/audit/batches/P02/A78-P02a-note.md).
//@ upstream: third-party/wildmat/wildmat.h
//| #pragma once
//|
//| #ifdef __cplusplus
//| extern "C" {
//| #endif
//|
//| int
//| DoMatch (const char * text, const char * p);
//|
//| #ifdef __cplusplus
//| }
//| #endif
// [no-equivalent: header declaration of DoMatch; the Rust fn `wildmat_do_match` below is its definition (private, Rust-typed), no header needed]
//@ upstream: third-party/wildmat/wildmat.c
//| /* $XConsortium: wildmat.c,v 1.2 94/04/13 18:40:59 rws Exp $ */
//| /*
//| **
//| **  Do shell-style pattern matching for ?, \, [], and * characters.
//| **  Might not be robust in face of malformed patterns; e.g., "foo[a-"
//| **  could cause a segmentation violation. It is 8bit clean.
//| **
//| **  Written by Rich $alz, mirror!rs, Wed Nov 26 19:03:17 EST 1986.
//| **  Rich $alz is now <rsalz@bbn.com>.
//| **  April, 1991:  Replaced mutually-recursive calls with in-line code
//| **  for the star character.
//| **
//| **  Special thanks to Lars Mathiesen <thorinn@diku.dk> for the ABORT code.
//| **  This can greatly speed up failing wildcard patterns. For example:
//| **	pattern: -*-*-*-*-*-*-12-*-*-*-m-*-*-*
//| **	text 1:	 -adobe-courier-bold-o-normal--12-120-75-75-m-70-iso8859-1
//| **	text 2:	 -adobe-courier-bold-o-normal--12-120-75-75-X-70-iso8859-1
//| **  Text 1 matches with 51 calls, while text 2 fails with 54 calls. Without
//| **  the ABORT, then it takes 22310 calls to fail. Ugh. The following
//| **  explanation is from Lars:
//| **  The precondition that must be fulfilled is that DoMatch will consume
//| **  at least one character in text. This is true if *p is neither '*' nor
//| **  '\0'.)  The last return has ABORT instead of false to avoid quadratic
//| **  behaviour in cases like pattern "*a*b*c*d" with text "abcxxxxx". With
//| **  false, each star-loop has to run to the end of the text; with ABORT
//| **  only the last one does.
//| **
//| **  Once the control of one instance of DoMatch enters the star-loop, that
//| **  instance will return either true or ABORT, and any calling instance
//| **  will therefore return immediately after (without calling recursively
//| **  again). In effect, only one star-loop is ever active. It would be
//| **  possible to modify the code to maintain this context explicitly,
//| **  eliminating all recursive calls at the cost of some complication and
//| **  loss of clarity (and the ABORT stuff seems to be unclear enough by
//| **  itself). I think it would be unwise to try to get this into a
//| **  released version unless you have a good test data base to try it out
//| **  on.
//| */
//|
// [no-equivalent: file header and algorithm notes above are C comments; the doc comment below describes the Rust port]
//| #include "wildmat.h"
//| #include <stdbool.h>
// [no-equivalent: #include of wildmat.h and stdbool.h, Rust needs neither (bool and `use crate::*` are in scope)]
//|
//| #define ABORT -1
//|
//|     /* What character marks an inverted character class? */
//| #define NEGATE_CLASS		'^'
//|     /* Is "*" a common pattern? */
//| #define OPTIMIZE_JUST_STAR
//|     /* Do tar (1) matching rules, which ignore a trailing slash? */
//| #undef MATCH_TAR_PATTERN
    // [no-equivalent: NEGATE_CLASS, OPTIMIZE_JUST_STAR and MATCH_TAR_PATTERN are macros; Rust writes b'^' inline, the star shortcut is the `pattern == b"*"` test in tr_wildmat, MATCH_TAR_PATTERN is #undef so its code is dropped (see the end of the function)]
//|
//|
//| /*
//| **  Match text and p, return true, false, or ABORT.
//| */
/// Port of wildmat.c `DoMatch` (Rich $alz): returns 1 (match), 0 (no match) or -1 (ABORT).
/// `text` and `p` are NUL-free views; reading past their end yields NUL, exactly as the C
/// string would, so malformed patterns ("foo[a-", trailing '\\') end the scan instead of
/// reading out of bounds. `char` signedness follows the target (`c_char`) for range compares.
//| int
//| DoMatch (const char * text, const char * p)
//| {
// [C: the C `(const char* text, const char* p)` become a NUL-free slice plus an index each (`t`, `i`), because Rust has no pointer arithmetic on slices]
fn wildmat_do_match(text: &[u8], mut t: usize, p: &[u8], mut i: usize) -> i32 {
    // [C: `#define ABORT -1` (line 43) is a local const, the `int` result of true/false/ABORT is i32 1/0/-1 with the same values]
    const ABORT: i32 = -1;
    // [no-equivalent: Rust helpers for the C `*text`/`*p` reads (NUL past the end) and the `char` conversion for the range compares]
    let at = |s: &[u8], k: usize| -> u8 { s.get(k).copied().unwrap_or(0) };
    let ci = |b: u8| -> i32 { b as c_char as i32 };
//|     register int	last;
//|     register int	matched;
//|     register int	reverse;
//|
    // [no-equivalent: `last`, `matched` and `reverse` are declared at their first use below (Rust declares at the use site)]
//|     for (; *p; text++, p++) {
    // [C: `for (; *p; text++, p++)` is a while loop; the two increments are the last two lines of the loop body]
    while at(p, i) != 0 {
//| 	if (*text == '\0' && *p != '*')
//| 	    return ABORT;
        if at(text, t) == 0 && at(p, i) != b'*' {
            return ABORT;
        }
//| 	switch (*p) {
        match at(p, i) {
//| 	case '\\':
//| 	    /* Literal match with following character. */
//| 	    p++;
//| 	    /* FALLTHROUGH */
//| 	default:
//| 	    if (*text != *p)
//| 		return false;
//| 	    continue;
            // [C lines 67-74 (case '\\', default): the Rust arm is the catch-all `c =>` after the '[' arm below, because a catch-all must come last in a Rust match]
//| 	case '?':
//| 	    /* Match anything. */
//| 	    continue;
            b'?' => {}
//| 	case '*':
//| 	    while (*++p == '*')
            b'*' => {
                i += 1;
                while at(p, i) == b'*' {
//| 		/* Consecutive stars act just like one. */
//| 		continue;
                    i += 1;
                }
//| 	    if (*p == '\0')
//| 		/* Trailing star matches everything. */
//| 		return true;
                if at(p, i) == 0 {
                    return 1;
                }
//| 	    while (*text)
//| 		if ((matched = DoMatch (text++, p)) != false)
//| 		    return matched;
                while at(text, t) != 0 {
                    let matched = wildmat_do_match(text, t, p, i);
                    t += 1;
                    if matched != 0 {
                        return matched;
                    }
                }
//| 	    return ABORT;
                return ABORT;
            }
//| 	case '[':
//| 	    reverse = p[1] == NEGATE_CLASS ? true : false;
            b'[' => {
                let reverse = at(p, i + 1) == b'^';
//| 	    if (reverse)
//| 		/* Inverted character class. */
//| 		p++;
                if reverse {
                    i += 1;
                }
//| 	    for (last = 0400, matched = false; *++p && *p != ']'; last = *p)
                let mut last: i32 = 0o400;
                let mut matched = false;
                loop {
                    i += 1;
                    if at(p, i) == 0 || at(p, i) == b']' {
                        break;
                    }
//| 		/* This next line requires a good C compiler. */
//| 		if (*p == '-' ? *text <= *++p && *text >= last : *text == *p)
                    let hit = if at(p, i) == b'-' {
                        i += 1;
                        ci(at(text, t)) <= ci(at(p, i)) && ci(at(text, t)) >= last
                    } else {
                        at(text, t) == at(p, i)
                    };
//| 		    matched = true;
                    if hit {
                        matched = true;
                    }
                    // [C: the for-loop's `last = *p` step]
                    last = ci(at(p, i));
                }
//| 	    if (matched == reverse)
//| 		return false;
                if matched == reverse {
                    return 0;
                }
//| 	    continue;
                // [C: `continue` is the fall-out of this arm to the loop increment below]
            }
            // [C lines 67-74 above: case '\\' and default]
            c => {
                // '\\' is a literal match with the following character
                let lit = if c == b'\\' {
                    i += 1;
                    at(p, i)
                } else {
                    c
                };
                if at(text, t) != lit {
                    return 0;
                }
                // [C: `continue` is the fall-out of this arm to the loop increment below]
            }
//| 	}
        }
        // [C: the for-loop's `text++, p++` step]
        t += 1;
        i += 1;
//|     }
//|
    }
//| #ifdef	MATCH_TAR_PATTERN
//|     if (*text == '/')
//| 	return true;
//| #endif	/* MATCH_TAR_ATTERN */
    // [no-equivalent: MATCH_TAR_PATTERN is #undef, so the C compiler drops the four lines above; the Rust port has no counterpart]
//|     return *text == '\0';
    return (at(text, t) == 0) as i32;
//| }
}

// P6 U-D: regression test for UB-utils-004 (docs/phase6/ud.md). Not translated.
#[cfg(test)]
mod p6_ud_tests {
    use super::*;

    // `tr_num_parse_range("2147483647")` must return [i32::MAX]. Upstream (and the unfixed translation) loop on
    // `i <= INT_MAX` for ever; the call runs in a thread so a regression fails by deadline instead of hanging.
    #[test]
    fn num_parse_range_int_max_terminates() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send((tr_num_parse_range(b"2147483647", usize::MAX), tr_num_parse_range(b"2147483646-2147483647", usize::MAX), tr_num_parse_range(b"1-3,7", usize::MAX)));
        });
        let (single, top_pair, ordinary) = rx.recv_timeout(std::time::Duration::from_secs(20)).expect("tr_num_parse_range did not terminate (or panicked) for INT_MAX");
        assert_eq!(single, vec![i32::MAX]);
        assert_eq!(top_pair, vec![i32::MAX - 1, i32::MAX]);
        assert_eq!(ordinary, vec![1, 2, 3, 7]);
    }
}
