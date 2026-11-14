use crate::*;
//@ upstream: libtransmission/error-types.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #ifdef _WIN32
// [no-equivalent: preprocessor directive]
//|
//| #include <windows.h>
// [no-equivalent: out-of-scope platform]
//|
//| /* MinGW :( */
//| #ifndef ERROR_DIRECTORY_NOT_SUPPORTED
// [no-equivalent: preprocessor directive]
//| #define ERROR_DIRECTORY_NOT_SUPPORTED 336
// [no-equivalent: out-of-scope platform]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #define TR_ERROR_EINVAL ERROR_INVALID_PARAMETER
// [no-equivalent: out-of-scope platform]
//| #define TR_ERROR_EISDIR ERROR_DIRECTORY_NOT_SUPPORTED
// [no-equivalent: out-of-scope platform]
//|
//| #else /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|
//| #include <cerrno>
use libc;
//|
//| #define TR_ERROR_EINVAL EINVAL
pub const TR_ERROR_EINVAL: i32 = libc::EINVAL;
//| #define TR_ERROR_EISDIR EISDIR
pub const TR_ERROR_EISDIR: i32 = libc::EISDIR;
//|
//| #endif /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|
//| constexpr bool tr_error_is_enoent(int code) noexcept
//| {
pub fn tr_error_is_enoent(code: i32) -> bool {
//| #ifdef _WIN32
// [no-equivalent: preprocessor directive]
//|     return code == ERROR_FILE_NOT_FOUND || code == ERROR_PATH_NOT_FOUND;
// [no-equivalent: out-of-scope platform]
//| #else
// [no-equivalent: preprocessor directive]
//|     return code == ENOENT;
        return code == libc::ENOENT;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| constexpr bool tr_error_is_enospc(int code) noexcept
//| {
pub fn tr_error_is_enospc(code: i32) -> bool {
//| #ifdef _WIN32
// [no-equivalent: preprocessor directive]
//|     return code == ERROR_DISK_FULL;
// [no-equivalent: out-of-scope platform]
//| #else
// [no-equivalent: preprocessor directive]
//|     return code == ENOSPC;
        return code == libc::ENOSPC;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
