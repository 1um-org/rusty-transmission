use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/file.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #pragma once
// [no-equivalent: include guard]
//|
//| #include <cstdint> // uint64_t
// [no-equivalent: #include of C++ standard library]
use crate::error::*;
//| #include <ctime> // time_t
use libc;
//| #include <functional>
// [no-equivalent: #include of C++ standard library]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//| #include <windows.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| struct tr_error;
// [no-equivalent: forward declaration]
//|
//| /**
//|  * @addtogroup file_io File IO
//|  * @{
//|  */
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|
//| /** @brief Platform-specific file descriptor type. */
//| using tr_sys_file_t = int;
pub type tr_sys_file_t = i32;
//| /** @brief Platform-specific invalid file descriptor constant. */
//| #define TR_BAD_SYS_FILE (-1)
pub const TR_BAD_SYS_FILE: tr_sys_file_t = -1;
//| /** @brief Platform-specific directory descriptor type. */
//| using tr_sys_dir_t = void*;
pub type tr_sys_dir_t = *mut c_void;
//|
//| #else
// [no-equivalent-block: out-of-scope platform]
//|
//| using tr_sys_file_t = HANDLE;
//| #define TR_BAD_SYS_FILE INVALID_HANDLE_VALUE
//| struct tr_sys_dir_win32;
//| using tr_sys_dir_t = tr_sys_dir_win32*;
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /** @brief Platform-specific invalid directory descriptor constant. */
//| #define TR_BAD_SYS_DIR ((tr_sys_dir_t) nullptr)
pub const TR_BAD_SYS_DIR: tr_sys_dir_t = std::ptr::null_mut();
//|
//| enum tr_sys_file_open_flags_t : uint8_t
//| {
//|     TR_SYS_FILE_READ = (1 << 0),
pub const TR_SYS_FILE_READ: tr_sys_file_open_flags_t = tr_sys_file_open_flags_t(1 << 0);
//|     TR_SYS_FILE_WRITE = (1 << 1),
pub const TR_SYS_FILE_WRITE: tr_sys_file_open_flags_t = tr_sys_file_open_flags_t(1 << 1);
//|     TR_SYS_FILE_CREATE = (1 << 2),
pub const TR_SYS_FILE_CREATE: tr_sys_file_open_flags_t = tr_sys_file_open_flags_t(1 << 2);
//|     TR_SYS_FILE_TRUNCATE = (1 << 3),
pub const TR_SYS_FILE_TRUNCATE: tr_sys_file_open_flags_t = tr_sys_file_open_flags_t(1 << 3);
//|     TR_SYS_FILE_SEQUENTIAL = (1 << 4)
pub const TR_SYS_FILE_SEQUENTIAL: tr_sys_file_open_flags_t = tr_sys_file_open_flags_t(1 << 4);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sys_file_open_flags_t(pub u8);
// [deviation: file.103]
// [p6-fix: BUG-36] Rust-only flag: with TR_SYS_FILE_CREATE it maps to O_EXCL, so the open itself tells whether the file already existed
pub const TR_SYS_FILE_EXCL: tr_sys_file_open_flags_t = tr_sys_file_open_flags_t(1 << 5);
//|
//| enum tr_sys_file_lock_flags_t : uint8_t
//| {
//|     TR_SYS_FILE_LOCK_SH = (1 << 0),
pub const TR_SYS_FILE_LOCK_SH: tr_sys_file_lock_flags_t = tr_sys_file_lock_flags_t(1 << 0);
//|     TR_SYS_FILE_LOCK_EX = (1 << 1),
pub const TR_SYS_FILE_LOCK_EX: tr_sys_file_lock_flags_t = tr_sys_file_lock_flags_t(1 << 1);
//|     TR_SYS_FILE_LOCK_NB = (1 << 2)
pub const TR_SYS_FILE_LOCK_NB: tr_sys_file_lock_flags_t = tr_sys_file_lock_flags_t(1 << 2);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sys_file_lock_flags_t(pub u8);
//|
//| enum tr_sys_path_get_info_flags_t : uint8_t
//| {
//|     TR_SYS_PATH_NO_FOLLOW = (1 << 0)
pub const TR_SYS_PATH_NO_FOLLOW: tr_sys_path_get_info_flags_t = tr_sys_path_get_info_flags_t(1 << 0);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sys_path_get_info_flags_t(pub u8);
//|
//| enum tr_sys_file_preallocate_flags_t : uint8_t
//| {
//|     TR_SYS_FILE_PREALLOC_SPARSE = (1 << 0)
pub const TR_SYS_FILE_PREALLOC_SPARSE: tr_sys_file_preallocate_flags_t = tr_sys_file_preallocate_flags_t(1 << 0);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sys_file_preallocate_flags_t(pub u8);
//|
//| enum tr_sys_dir_create_flags_t : uint8_t
//| {
//|     TR_SYS_DIR_CREATE_PARENTS = (1 << 0)
pub const TR_SYS_DIR_CREATE_PARENTS: tr_sys_dir_create_flags_t = tr_sys_dir_create_flags_t(1 << 0);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sys_dir_create_flags_t(pub u8);
//|
//| enum tr_sys_path_type_t : uint8_t
//| {
//|     TR_SYS_PATH_IS_FILE,
pub const TR_SYS_PATH_IS_FILE: tr_sys_path_type_t = tr_sys_path_type_t(0);
//|     TR_SYS_PATH_IS_DIRECTORY,
pub const TR_SYS_PATH_IS_DIRECTORY: tr_sys_path_type_t = tr_sys_path_type_t(TR_SYS_PATH_IS_FILE.0 + 1);
//|     TR_SYS_PATH_IS_OTHER
pub const TR_SYS_PATH_IS_OTHER: tr_sys_path_type_t = tr_sys_path_type_t(TR_SYS_PATH_IS_DIRECTORY.0 + 1);
//| };
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct tr_sys_path_type_t(pub u8);
//|
//| struct tr_sys_path_info
//| {
//|     tr_sys_path_type_t type = {};
// [no-equivalent: field; see struct tr_sys_path_info below]
//|     uint64_t size = {};
// [no-equivalent: field; see struct tr_sys_path_info below]
//|     time_t last_modified_at = {};
// [no-equivalent: field; see struct tr_sys_path_info below]
//|
//|     [[nodiscard]] constexpr auto isFile() const noexcept
//|     {
impl tr_sys_path_info {
    pub fn isFile(&self) -> bool {
//|         return type == TR_SYS_PATH_IS_FILE;
        return self.r#type == TR_SYS_PATH_IS_FILE;
//|     }
    }
}
//|
//|     [[nodiscard]] constexpr auto isFolder() const noexcept
//|     {
impl tr_sys_path_info {
    pub fn isFolder(&self) -> bool {
//|         return type == TR_SYS_PATH_IS_DIRECTORY;
        return self.r#type == TR_SYS_PATH_IS_DIRECTORY;
//|     }
    }
}
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_sys_path_info {
    pub r#type: tr_sys_path_type_t,
    pub size: u64,
    pub last_modified_at: i64,
}
impl tr_sys_path_info {
    pub fn new() -> Self {
        Self { r#type: Default::default(), size: 0, last_modified_at: 0 }
    }
}
impl Default for tr_sys_path_info {
    fn default() -> Self { Self::new() }
}
//|
//| struct tr_sys_path_capacity
//| {
//|     int64_t free = -1;
// [no-equivalent: field; see struct tr_sys_path_capacity below]
//|     int64_t total = -1;
// [no-equivalent: field; see struct tr_sys_path_capacity below]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_sys_path_capacity {
    pub free: i64,
    pub total: i64,
}
impl tr_sys_path_capacity {
    pub fn new() -> Self {
        Self { free: -1, total: -1 }
    }
}
impl Default for tr_sys_path_capacity {
    fn default() -> Self { Self::new() }
}
//|
//| /**
//|  * @name Platform-specific wrapper functions
//|  *
//|  * Following functions accept paths in UTF-8 encoding and convert them to native
//|  * encoding internally if needed.
//|  * Descriptors returned (@ref tr_sys_file_t and @ref tr_sys_dir_t) may have
//|  * different type depending on platform and should generally not be passed to
//|  * native functions, but to wrapper functions instead.
//|  *
//|  * @{
//|  */
//|
//| /* Path-related wrappers */
//|
//| /**
//|  * @brief Portability wrapper for various in-kernel file copy functions, with a
//|  *        fallback to a userspace read/write loop.
//|  *
//|  * @param[in]  src_path  Path to source file.
//|  * @param[in]  dst_path  Path to destination file.
//|  * @param[out] error     Pointer to error object. Optional, pass `nullptr` if
//|  *                       you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_path_copy(char const* src_path, char const* dst_path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_copy;
//|
//| /**
//|  * @brief Portability wrapper for `stat()`.
//|  *
//|  * @param[in]  path  Path to file or directory.
//|  * @param[in]  flags Combination of @ref tr_sys_path_get_info_flags_t values.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you
//|  *                   are not interested in error details.
//|  *
//|  * @return info on success, or nullopt with `error` set accordingly.
//|  */
//| [[nodiscard]] std::optional<tr_sys_path_info> tr_sys_path_get_info(
//|     std::string_view path,
//|     int flags = 0,
//|     tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_get_info;
//|
//| /**
//|  * @brief Get disk capacity and free disk space (in bytes) for the specified folder.
//|  *
//|  * @param[in]  path  Path to directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you
//|  *                   are not interested in error details.
//|  */
//| [[nodiscard]] std::optional<tr_sys_path_capacity> tr_sys_path_get_capacity(std::string_view path, tr_error* error = nullptr);
pub use crate::file_capacity::tr_sys_path_get_capacity;
//|
//| /**
//|  * @brief Portability wrapper for `access()`.
//|  *
//|  * @param[in]  path  Path to file or directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you
//|  *                   are not interested in error details.
//|  *
//|  * @return `True` if path exists, `false` otherwise. Note that `false` will also
//|  *         be returned in case of error; if you need to distinguish the two,
//|  *         check if `error` is `nullptr` afterwards.
//|  */
//| bool tr_sys_path_exists(char const* path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_exists;
//|
//| template<typename T, typename = decltype(&T::c_str)>
//| bool tr_sys_path_exists(T const& path, tr_error* error = nullptr)
//| {
pub fn tr_sys_path_exists__2<T: shim::HasCStr>(path: &T, error: Option<&mut tr_error>) -> bool {
//|     return tr_sys_path_exists(path.c_str(), error);
    return tr_sys_path_exists(path.c_str().as_ptr(), error);
//| }
}
//|
//| /**
//|  * @brief Check whether path is relative.
//|  *
//|  * This function only analyzes the string, so no error reporting is needed.
//|  *
//|  * @param[in] path Path to file or directory.
//|  *
//|  * @return `True` if path is relative, `false` otherwise
//|  */
//| bool tr_sys_path_is_relative(std::string_view path);
pub use crate::file_posix::tr_sys_path_is_relative;
//|
//| /**
//|  * @brief Test to see if the two filenames point to the same file.
//|  *
//|  * @param[in]  path1 Path to first file or directory.
//|  * @param[in]  path2 Path to second file or directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if
//|  *                   you are not interested in error details.
//|  *
//|  * @return `True` if two paths point to the same file or directory, `false`
//|  *         otherwise. Note that `false` will also be returned in case of error;
//|  *         if you need to distinguish the two, check if `error` is `nullptr`
//|  *         afterwards.
//|  */
//| bool tr_sys_path_is_same(char const* path1, char const* path2, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_is_same;
//|
//| template<typename T, typename U, typename = decltype(&T::c_str), typename = decltype(&U::c_str)>
//| bool tr_sys_path_is_same(T const& path1, U const& path2, tr_error* error = nullptr)
//| {
pub fn tr_sys_path_is_same__2<T: shim::HasCStr, U: shim::HasCStr>(path1: &T, path2: &U, error: Option<&mut tr_error>) -> bool {
//|     return tr_sys_path_is_same(path1.c_str(), path2.c_str(), error);
    return tr_sys_path_is_same(path1.c_str().as_ptr(), path2.c_str().as_ptr(), error);
//| }
}
//|
//| /**
//|  * @brief Portability wrapper for `realpath()`.
//|  *
//|  * @param[in]  path  Path to file or directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you
//|  *                   are not interested in error details.
//|  *
//|  * @return Full path with symbolic links, `.` and `..` resolved on success,
//|  *         or an empty string otherwise (with `error` set accordingly).
//|  */
//| std::string tr_sys_path_resolve(std::string_view path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_resolve;
//|
//| /**
//|  * @brief Portability wrapper for `basename()`.
//|  *
//|  * @param[in]  path  Path to file or directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you
//|  *                   are not interested in error details.
//|  *
//|  * @return base name (last path component; parent path removed) on success,
//|  *         or empty string otherwise (with `error` set accordingly).
//|  */
//| std::string_view tr_sys_path_basename(std::string_view path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_basename;
//|
//| /**
//|  * @brief Portability wrapper for `dirname()`.
//|  *
//|  * @param[in]  path  Path to file or directory.
//|  *
//|  * @return parent path substring of `path` (last path component removed) on
//|  *         success, or empty string otherwise with `error` set accordingly).
//|  */
//| std::string_view tr_sys_path_dirname(std::string_view path);
pub use crate::file_posix::tr_sys_path_dirname;
//|
//| /**
//|  * @brief Portability wrapper for `rename()`.
//|  *
//|  * @param[in]  src_path Path to source file or directory.
//|  * @param[in]  dst_path Path to destination file or directory.
//|  * @param[out] error    Pointer to error object. Optional, pass `nullptr` if you
//|  *                      are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  *         Rename will generally only succeed if both source and destination are
//|  *         on the same partition.
//|  */
//| bool tr_sys_path_rename(char const* src_path, char const* dst_path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_rename;
//|
//| template<typename T, typename U, typename = decltype(&T::c_str), typename = decltype(&U::c_str)>
//| bool tr_sys_path_rename(T const& src_path, U const& dst_path, tr_error* error = nullptr)
//| {
pub fn tr_sys_path_rename__2<T: shim::HasCStr, U: shim::HasCStr>(src_path: &T, dst_path: &U, error: Option<&mut tr_error>) -> bool {
//|     return tr_sys_path_rename(src_path.c_str(), dst_path.c_str(), error);
    return tr_sys_path_rename(src_path.c_str().as_ptr(), dst_path.c_str().as_ptr(), error);
//| }
}
//|
//| /**
//|  * @brief Portability wrapper for `remove()`.
//|  *
//|  * @param[in]  path  Path to file or directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you
//|  *                   are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  *         Directory removal will only succeed if it is empty (contains no other
//|  *         files and directories).
//|  */
//| bool tr_sys_path_remove(char const* path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_path_remove;
//|
//| template<typename T, typename = decltype(&T::c_str)>
//| bool tr_sys_path_remove(T const& path, tr_error* error = nullptr)
//| {
pub fn tr_sys_path_remove__2<T: shim::HasCStr>(path: &T, error: Option<&mut tr_error>) -> bool {
//|     return tr_sys_path_remove(path.c_str(), error);
    return tr_sys_path_remove(path.c_str().as_ptr(), error);
//| }
}
//|
//| /**
//|  * @brief Transform path separators to native ones, in-place.
//|  *
//|  * @param[in,out] path Path to transform.
//|  *
//|  * @return Same path but with native (and uniform) separators.
//|  */
//| char* tr_sys_path_native_separators(char* path);
pub use crate::file_posix::tr_sys_path_native_separators;
//|
//| /* File-related wrappers */
//|
//| /**
//|  * @brief Portability wrapper for `open()`.
//|  *
//|  * @param[in]  path        Path to file.
//|  * @param[in]  flags       Combination of @ref tr_sys_file_open_flags_t values.
//|  * @param[in]  permissions Permissions to create file with (in case
//|                            @ref TR_SYS_FILE_CREATE is used). Not used on Windows.
//|  * @param[out] error       Pointer to error object. Optional, pass `nullptr` if
//|  *                         you are not interested in error details.
//|  *
//|  * @return Opened file descriptor on success, `TR_BAD_SYS_FILE` otherwise (with
//|  *         `error` set accordingly).
//|  */
//| tr_sys_file_t tr_sys_file_open(char const* path, int flags, int permissions, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_open;
//|
//| /**
//|  * @brief Portability wrapper for `mkstemp()`.
//|  *
//|  * @param[in,out] path_template Template path to file. Should end with at least
//|  *                              six 'X' characters. Upon success, trailing 'X'
//|  *                              characters are replaced with actual random
//|  *                              characters used to form a unique path to
//|  *                              temporary file.
//|  * @param[out]    error         Pointer to error object. Optional, pass `nullptr`
//|  *                              if you are not interested in error details.
//|  *
//|  * @return Opened file descriptor on success, `TR_BAD_SYS_FILE` otherwise (with
//|  *         `error` set accordingly).
//|  */
//| tr_sys_file_t tr_sys_file_open_temp(char* path_template, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_open_temp;
//|
//| /**
//|  * @brief Portability wrapper for `close()`.
//|  *
//|  * @param[in]  handle Valid file descriptor.
//|  * @param[out] error  Pointer to error object. Optional, pass `nullptr` if you
//|  *                    are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_close(tr_sys_file_t handle, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_close;
//|
//| /**
//|  * @brief Portability wrapper for `read()`.
//|  *
//|  * @param[in]  handle     Valid file descriptor.
//|  * @param[out] buffer     Buffer to store read data to.
//|  * @param[in]  size       Number of bytes to read.
//|  * @param[out] bytes_read Number of bytes actually read. Optional, pass `nullptr`
//|  *                        if you are not interested.
//|  * @param[out] error      Pointer to error object. Optional, pass `nullptr` if
//|  *                        you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_read(tr_sys_file_t handle, void* buffer, uint64_t size, uint64_t* bytes_read, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_read;
//|
//| /**
//|  * @brief Like `pread()`, except that the position is undefined afterwards.
//|  *        Not thread-safe.
//|  *
//|  * @param[in]  handle     Valid file descriptor.
//|  * @param[out] buffer     Buffer to store read data to.
//|  * @param[in]  size       Number of bytes to read.
//|  * @param[in]  offset     File offset in bytes to start reading from.
//|  * @param[out] bytes_read Number of bytes actually read. Optional, pass `nullptr`
//|  *                        if you are not interested.
//|  * @param[out] error      Pointer to error object. Optional, pass `nullptr` if
//|  *                        you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_read_at(
//|     tr_sys_file_t handle,
//|     void* buffer,
//|     uint64_t size,
//|     uint64_t offset,
//|     uint64_t* bytes_read,
//|     tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_read_at;
//|
//| /**
//|  * @brief Portability wrapper for `write()`.
//|  *
//|  * @param[in]  handle        Valid file descriptor.
//|  * @param[in]  buffer        Buffer to get data being written from.
//|  * @param[in]  size          Number of bytes to write.
//|  * @param[out] bytes_written Number of bytes actually written. Optional, pass
//|  *                           `nullptr` if you are not interested.
//|  * @param[out] error         Pointer to error object. Optional, pass `nullptr` if
//|  *                           you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_write(
//|     tr_sys_file_t handle,
//|     void const* buffer,
//|     uint64_t size,
//|     uint64_t* bytes_written,
//|     tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_write;
//|
//| /**
//|  * @brief Like `pwrite()`, except that the position is undefined afterwards.
//|  *        Not thread-safe.
//|  *
//|  * @param[in]  handle        Valid file descriptor.
//|  * @param[in]  buffer        Buffer to get data being written from.
//|  * @param[in]  size          Number of bytes to write.
//|  * @param[in]  offset        File offset in bytes to start writing from.
//|  * @param[out] bytes_written Number of bytes actually written. Optional, pass
//|  *                           `nullptr` if you are not interested.
//|  * @param[out] error         Pointer to error object. Optional, pass `nullptr`
//|  *                          if you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_write_at(
//|     tr_sys_file_t handle,
//|     void const* buffer,
//|     uint64_t size,
//|     uint64_t offset,
//|     uint64_t* bytes_written,
//|     tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_write_at;
//|
//| /**
//|  * @brief Portability wrapper for `ftruncate()`.
//|  *
//|  * @param[in]  handle Valid file descriptor.
//|  * @param[in]  size   Number of bytes to truncate (or extend) file to.
//|  * @param[out] error  Pointer to error object. Optional, pass `nullptr` if you
//|  *                    are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_truncate(tr_sys_file_t handle, uint64_t size, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_truncate;
//|
//| /**
//|  * @brief Preallocate file to specified size in full or sparse mode.
//|  *
//|  * @param[in]  handle Valid file descriptor.
//|  * @param[in]  size   Number of bytes to preallocate file to.
//|  * @param[in]  flags  Combination of @ref tr_sys_file_preallocate_flags_t values.
//|  * @param[out] error  Pointer to error object. Optional, pass `nullptr` if you
//|  *                    are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_preallocate(tr_sys_file_t handle, uint64_t size, int flags, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_preallocate;
//|
//| /**
//|  * @brief Portability wrapper for `flock()`.
//|  *
//|  * Don't try to upgrade or downgrade the lock unless you know what you are
//|  * doing, as behavior varies a bit between platforms.
//|  *
//|  * @param[in]  handle    Valid file descriptor.
//|  * @param[in]  operation Combination of @ref tr_sys_file_lock_flags_t values.
//|  * @param[out] error     Pointer to error object. Optional, pass `nullptr` if you
//|  *                       are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_file_lock(tr_sys_file_t handle, int operation, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_file_lock;
//|
//| /** @brief Return whether a failed nonblocking lock was held by another process. */
//| [[nodiscard]] bool tr_sys_file_lock_error_is_contended(tr_error const& error) noexcept;
pub use crate::file_posix::tr_sys_file_lock_error_is_contended;
//|
//| /* Directory-related wrappers */
//|
//| /**
//|  * @brief Portability wrapper for `getcwd()`.
//|  *
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you are
//|  *                   not interested in error details.
//|  *
//|  * @return current directory on success, or an empty string otherwise
//|  *         (with `error` set accordingly).
//|  */
//| std::string tr_sys_dir_get_current(tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_dir_get_current;
//|
//| /**
//|  * @brief Like `mkdir()`, but makes parent directories if needed.
//|  *
//|  * @param[in]  path        Path to directory.
//|  * @param[in]  flags       Combination of @ref tr_sys_dir_create_flags_t values.
//|  * @param[in]  permissions Permissions to create directory with. Not used on
//|                            Windows.
//|  * @param[out] error       Pointer to error object. Optional, pass `nullptr` if
//|  *                         you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_dir_create(char const* path, int flags, int permissions, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_dir_create;
//|
//| template<typename T, typename = decltype(&T::c_str)>
//| bool tr_sys_dir_create(T const& path, int flags, int permissions, tr_error* error = nullptr)
//| {
pub fn tr_sys_dir_create__2<T: shim::HasCStr>(path: &T, flags: i32, permissions: i32, error: Option<&mut tr_error>) -> bool {
//|     return tr_sys_dir_create(path.c_str(), flags, permissions, error);
    return tr_sys_dir_create(path.c_str().as_ptr(), flags, permissions, error);
//| }
}
//|
//| /**
//|  * @brief Portability wrapper for `mkdtemp()`.
//|  *
//|  * @param[in,out] path_template Template path to directory. Should end with at
//|  *                              least six 'X' characters. Upon success, trailing
//|  *                              'X' characters are replaced with actual random
//|  *                              characters used to form a unique path to
//|  *                              temporary directory.
//|  * @param[out]    error         Pointer to error object. Optional, pass `nullptr`
//|  *                              if you are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_dir_create_temp(char* path_template, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_dir_create_temp;
//|
//| /**
//|  * @brief Portability wrapper for `opendir()`.
//|  *
//|  * @param[in]  path  Path to directory.
//|  * @param[out] error Pointer to error object. Optional, pass `nullptr` if you are
//|  *                   not interested in error details.
//|  *
//|  * @return Opened directory descriptor on success, `TR_BAD_SYS_DIR` otherwise
//|  *         (with `error` set accordingly).
//|  */
//| tr_sys_dir_t tr_sys_dir_open(std::string_view path, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_dir_open;
//|
//| /**
//|  * @brief Portability wrapper for `readdir()`.
//|  *
//|  * @param[in]  handle Valid directory descriptor.
//|  * @param[out] error  Pointer to error object. Optional, pass `nullptr` if you
//|  *                    are not interested in error details.
//|  *
//|  * @return Pointer to next directory entry name (stored internally, DO NOT free
//|  *         it) on success, `nullptr` otherwise (with `error` set accordingly).
//|  *         Note that `nullptr` will also be returned in case of end of directory.
//|  *         If you need to distinguish the two, check if `error` is `nullptr`
//|  *         afterwards.
//|  */
//| char const* tr_sys_dir_read_name(tr_sys_dir_t handle, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_dir_read_name;
//|
//| /**
//|  * @brief Portability wrapper for `closedir()`.
//|  *
//|  * @param[in]  handle Valid directory descriptor.
//|  * @param[out] error  Pointer to error object. Optional, pass `nullptr` if you
//|  *                    are not interested in error details.
//|  *
//|  * @return `True` on success, `false` otherwise (with `error` set accordingly).
//|  */
//| bool tr_sys_dir_close(tr_sys_dir_t handle, tr_error* error = nullptr);
pub use crate::file_posix::tr_sys_dir_close;
//|
//| [[nodiscard]] constexpr bool tr_basename_is_not_dotfile(std::string_view sv)
//| {
pub fn tr_basename_is_not_dotfile(sv: &[u8]) -> bool {
//|     return std::empty(sv) || sv.front() != '.';
    return sv.is_empty() || *sv.first().unwrap() != b'.';
//| }
}
//|
//| [[nodiscard]] std::vector<std::string> tr_sys_dir_get_files(
// [no-equivalent: declaration; definition in source section]
//|     std::string_view folder,
// [no-equivalent: declaration; definition in source section]
//|     std::function<bool(std::string_view name)> const& test = tr_basename_is_not_dotfile,
// [no-equivalent: declaration; definition in source section]
//|     tr_error* error = nullptr);
// [no-equivalent: declaration; definition in source section]
//|
//| /** @} */
//| /** @} */
//@ upstream: libtransmission/file.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
// [no-equivalent: header of this module is in the same file]
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//|
//| std::vector<std::string> tr_sys_dir_get_files(
//|     std::string_view folder,
//|     std::function<bool(std::string_view)> const& test,
//|     tr_error* error)
//| {
// [deviation: file.102]
// [p6-fix: BUG-36, BUG-38] the Result form is the only form: Err when the folder cannot be listed. The upstream `tr_error* error` out-parameter becomes the Err value (named _checked; the single function)
pub fn tr_sys_dir_get_files_checked(folder: &[u8], test: &mut dyn FnMut(&[u8]) -> bool) -> Result<Vec<Vec<u8>>, tr_error> {
    let mut error_storage = tr_error::new();
    let files = tr_sys_dir_get_files_impl(folder, test, &mut error_storage);
    if error_storage.operator_bool() { Err(error_storage) } else { Ok(files) }
}
fn tr_sys_dir_get_files_impl(folder: &[u8], test: &mut dyn FnMut(&[u8]) -> bool, error_storage: &mut tr_error) -> Vec<Vec<u8>> {
    let mut error: Option<&mut tr_error> = Some(error_storage);
//|     if (auto const info = tr_sys_path_get_info(folder); !info || !info->isFolder())
//|     {
    { let info = tr_sys_path_get_info(folder, 0, None); if !info.is_some() || !info.as_ref().unwrap().isFolder() {
//|         return {};
        // [deviation: file.101]
        // [p6-fix: BUG-36] a missing or non-folder path records an error (the stat errno, or ENOTDIR) instead of looking like an empty folder
        if let Some(e) = error.as_deref_mut() {
            if info.is_none() {
                tr_sys_path_get_info(folder, 0, Some(e));
            } else {
                e.set_from_errno(libc::ENOTDIR);
            }
        }
        return Vec::new();
//|     }
    } }
//|
//|     auto const odir = tr_sys_dir_open(folder, error);
    let odir = tr_sys_dir_open(folder, error.as_deref_mut());
//|     if (odir == TR_BAD_SYS_DIR)
//|     {
    if odir == TR_BAD_SYS_DIR {
//|         return {};
        return Vec::new();
//|     }
    }
//|
//|     auto filenames = std::vector<std::string>{};
    let mut filenames: Vec<Vec<u8>> = Vec::new();
//|     for (;;)
//|     {
    loop {
//|         char const* const name = tr_sys_dir_read_name(odir, error);
        let name = tr_sys_dir_read_name(odir, error.as_deref_mut());
//|
//|         if (name == nullptr)
//|         {
        if name.is_null() {
//|             tr_sys_dir_close(odir, error);
            tr_sys_dir_close(odir, error.as_deref_mut());
//|             return filenames;
            return filenames;
//|         }
        }
//|
//|         if (test(name))
//|         {
        // SAFETY: name is non-null and NUL-terminated, as returned by tr_sys_dir_read_name.
        let name_sv = unsafe { shim::cstr_to_sv(name) };
        if test(name_sv) {
//|             filenames.emplace_back(name);
            // SAFETY: name is non-null and NUL-terminated, as returned by tr_sys_dir_read_name.
            filenames.push(unsafe { shim::cstr_to_sv(name) }.to_vec());
//|         }
        }
//|     }
    }
//| }
}
