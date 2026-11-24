use crate::*;
use std::ffi::{c_char, c_void};
use crate::shim::*;
//@ upstream: libtransmission/file-posix.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #undef _GNU_SOURCE
// [no-equivalent: preprocessor directive]
//| #define _GNU_SOURCE // NOLINT
// [no-equivalent: preprocessor directive]
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
use libc;
//| #include <climits> /* PATH_MAX */
// [no-equivalent: already imported]
//| #include <cstdint> /* SIZE_MAX */
// [no-equivalent: already imported]
//| #include <cstdio> // remove, rename
// [no-equivalent: already imported]
//| #include <cstdlib> // mkdtemp, mkstemp, realpath
// [no-equivalent: already imported]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <dirent.h>
// [no-equivalent: already imported]
//| #include <fcntl.h> /* O_LARGEFILE, posix_fadvise(), [posix_]fallocate(), fcntl() */
// [no-equivalent: already imported]
//| #include <sys/stat.h>
// [no-equivalent: already imported]
//| #include <unistd.h> /* lseek(), write(), ftruncate(), pread(), pwrite(), pathconf(), etc */
// [no-equivalent: already imported]
//|
//| #ifdef HAVE_FLOCK
// [no-equivalent: preprocessor directive]
//| #include <sys/file.h> /* flock() */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef HAVE_XFS_XFS_H
// [no-equivalent-block: inactive configuration (HAVE_XFS_XFS_H)]
//| #include <xfs/xfs.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /* OS-specific file copy (copy_file_range, sendfile64, or copyfile). */
//| #if defined(__linux__)
// [no-equivalent: preprocessor directive]
//| #include <linux/version.h>
// [no-equivalent: already imported]
//| /* Linux's copy_file_range(2) is buggy prior to 5.3. */
//| #if defined(HAVE_COPY_FILE_RANGE) && LINUX_VERSION_CODE >= KERNEL_VERSION(5, 3, 0)
// [no-equivalent: preprocessor directive]
//| #define USE_COPY_FILE_RANGE
// [no-equivalent: preprocessor directive]
//| #elif defined(HAVE_SENDFILE64)
// [no-equivalent-block: inactive: the #if defined(__linux__) branch above is taken]
//| #include <sys/sendfile.h>
//| #define USE_SENDFILE64
//| #endif
// [no-equivalent: preprocessor directive]
//| #elif defined(__APPLE__) && defined(HAVE_COPYFILE)
// [no-equivalent-block: out-of-scope platform]
//| #include <copyfile.h>
//| #ifndef COPYFILE_CLONE /* macos < 10.12 */
//| #define COPYFILE_CLONE 0
//| #endif
//| #define USE_COPYFILE
//| #elif defined(HAVE_COPY_FILE_RANGE)
// [no-equivalent-block: out-of-scope platform]
//| /* Presently this is only FreeBSD 13+. */
//| #define USE_COPY_FILE_RANGE
//| #endif /* __linux__ */
// [no-equivalent: preprocessor directive]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/tr-assert.h"
use crate::tr_assert::*;
//| #include "libtransmission/tr-macros.h" // TR_UCLIBC_CHECK_VERSION
use crate::tr_macros::*;
//| #include "libtransmission/tr-strbuf.h"
use crate::tr_strbuf::*;
//|
//| #ifndef O_LARGEFILE
// [no-equivalent-block: inactive configuration (O_LARGEFILE)]
//| #define O_LARGEFILE 0
//| #endif
// [no-equivalent: preprocessor directive]
//| #ifndef O_BINARY
// [no-equivalent: preprocessor directive]
//| #define O_BINARY 0
const O_BINARY: i32 = 0;
//| #endif
// [no-equivalent: preprocessor directive]
//| #ifndef O_SEQUENTIAL
// [no-equivalent: preprocessor directive]
//| #define O_SEQUENTIAL 0
const O_SEQUENTIAL: i32 = 0;
//| #endif
// [no-equivalent: preprocessor directive]
//| #ifndef O_CLOEXEC
// [no-equivalent-block: inactive configuration (O_CLOEXEC)]
//| #define O_CLOEXEC 0
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifndef PATH_MAX
// [no-equivalent-block: inactive configuration (PATH_MAX)]
//| #define PATH_MAX 4096
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| /* don't use pread/pwrite on old versions of uClibc because they're buggy.
//|  * https://trac.transmissionbt.com/ticket/3826 */
//| #if defined(__UCLIBC__) && !TR_UCLIBC_CHECK_VERSION(0, 9, 28)
// [no-equivalent-block: inactive configuration (__UCLIBC__)]
//| #undef HAVE_PREAD
//| #undef HAVE_PWRITE
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//| #ifndef HAVE_PREAD
//| #define HAVE_PREAD
//| #endif
//| #ifndef HAVE_PWRITE
//| #define HAVE_PWRITE
//| #endif
//| #ifndef HAVE_MKDTEMP
//| #define HAVE_MKDTEMP
//| #endif
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
// UNS-13a: the file layer is built on std; these private helpers are the only places that touch raw descriptors or C strings.
use std::ffi::{CStr, CString, OsStr};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::{DirBuilderExt, FileExt, MetadataExt, OpenOptionsExt};
use std::os::unix::io::{FromRawFd, IntoRawFd};
use std::path::Path;

/// Records the errno of a failed std call (callers and the tr_error read errno afterwards) and returns it.
fn os_errno(e: &std::io::Error) -> i32 {
    let code: i32 = e.raw_os_error().unwrap_or(libc::EIO);
    shim::set_errno(code);
    return code;
}

/// Fills the caller's `tr_error` (which every caller has checked is present, as upstream's `error != nullptr` guards do) from an errno.
fn set_error_from_errno(error: &mut Option<&mut tr_error>, errnum: i32) {
    error.as_deref_mut().unwrap().set_from_errno(errnum);
}

/// A byte string as a path (an embedded NUL makes the std call fail with EINVAL).
// [deviation: file_posix.111]
fn bytes_path(path: &[u8]) -> &Path {
    return Path::new(OsStr::from_bytes(path));
}

/// The C string handed to the raw-pointer entry points as a path.
fn c_path<'a>(path: *const c_char) -> &'a Path {
    // SAFETY: the raw-pointer entry points keep their C contract: path is a live NUL-terminated string for the whole call.
    return bytes_path(unsafe { CStr::from_ptr(path) }.to_bytes());
}

/// Runs `f` on a `File` view of an open descriptor. The descriptor is not owned and never closed here; an invalid
/// descriptor value fails with EBADF, as the system call would.
fn with_fd<R>(fd: tr_sys_file_t, f: impl FnOnce(&File) -> std::io::Result<R>) -> std::io::Result<R> {
    if fd < 0 {
        return Err(std::io::Error::from_raw_os_error(libc::EBADF));
    }
    // SAFETY: fd is a non-negative descriptor value; the File is wrapped in ManuallyDrop so it never closes it, and it does not outlive f.
    let file = std::mem::ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
    return f(&file);
}

/// copy_file_range(2) with both file positions (std has no equivalent).
fn copy_file_range_fds(src: tr_sys_file_t, dst: tr_sys_file_t, len: usize) -> isize {
    // SAFETY: plain system call on two descriptor values; null offsets make the kernel use and advance the file positions.
    return unsafe { libc::copy_file_range(src, std::ptr::null_mut(), dst, std::ptr::null_mut(), len, 0) };
}

/// close(2) (std cannot report the result of closing a raw descriptor).
fn close_fd(fd: tr_sys_file_t) -> bool {
    // SAFETY: close() on a descriptor value; an invalid descriptor only yields an error return.
    return unsafe { libc::close(fd) } != -1;
}

/// fallocate(2).
fn fallocate_fd(fd: tr_sys_file_t, size: u64) -> bool {
    // SAFETY: fallocate64() on a descriptor value; failure is reported by the return value.
    return unsafe { libc::fallocate64(fd, 0, 0, size as libc::off64_t) } == 0;
}

/// posix_fallocate(3).
fn posix_fallocate_fd(fd: tr_sys_file_t, size: u64) -> bool {
    // SAFETY: posix_fallocate64() on a descriptor value; failure is reported by the return value.
    return unsafe { libc::posix_fallocate64(fd, 0, size as libc::off64_t) } == 0;
}

/// fcntl(2) with an OFD lock request (std has no equivalent); the result of the call is returned as is.
fn lock_ofd(fd: tr_sys_file_t, operation: i32, fl: &mut libc::flock) -> bool {
    // SAFETY: fl is a live flock struct and fd a descriptor value, per fcntl(2).
    return unsafe { libc::fcntl(fd, operation, fl as *mut libc::flock) } != -1;
}

/// Six random characters for a temporary name (the mkstemp / mkdtemp alphabet).
fn temp_suffix() -> [u8; 6] {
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

/// The mkstemp / mkdtemp loop: fills the trailing "XXXXXX" of `template` with random characters and calls `create`
/// until it stops failing with EEXIST. Fails with EINVAL when the template does not end in six X.
// [deviation: file_posix.112]
fn create_from_template<T>(template: &mut [u8], mut create: impl FnMut(&Path) -> std::io::Result<T>) -> Result<T, i32> {
    const Tries: usize = 10_000;
    let n = template.len();
    if n < 6 || &template[n - 6..] != b"XXXXXX" {
        shim::set_errno(libc::EINVAL);
        return Err(libc::EINVAL);
    }
    for _ in 0..Tries {
        template[n - 6..].copy_from_slice(&temp_suffix());
        match create(bytes_path(template)) {
            Ok(v) => return Ok(v),
            Err(e) if e.raw_os_error() == Some(libc::EEXIST) => continue,
            Err(e) => return Err(os_errno(&e)),
        }
    }
    shim::set_errno(libc::EEXIST);
    return Err(libc::EEXIST);
}

/// mkdir(2) through std (`DirBuilder`, not recursive).
fn mkdir_mode(path: &[u8], permissions: i32) -> Result<(), i32> {
    return std::fs::DirBuilder::new().mode(permissions as u32).create(bytes_path(path)).map_err(|e| os_errno(&e));
}

/// An open directory: the std iterator, the dot entries readdir would return, and the name last returned.
struct DirHandle {
    entries: std::fs::ReadDir,
    dots: u8,
    current: CString,
}
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| void set_file_for_single_pass(tr_sys_file_t handle)
//| {
fn set_file_for_single_pass(handle: tr_sys_file_t) {
//|     /* Set hints about the lookahead buffer and caching. It's okay
//|        for these to fail silently, so don't let them affect errno */
//|
//|     int const err = errno;
let err: i32 = shim::errno();
//|
//|     if (handle == TR_BAD_SYS_FILE)
//|     {
if handle == TR_BAD_SYS_FILE {
//|         return;
    return;
//|     }
}
//|
//| #ifdef HAVE_POSIX_FADVISE
// [no-equivalent: preprocessor directive]
//|
//|     (void)posix_fadvise(handle, 0, 0, POSIX_FADV_SEQUENTIAL);
// SAFETY: plain libc call on a descriptor; a failure is ignored, as upstream.
unsafe { libc::posix_fadvise(handle, 0, 0, libc::POSIX_FADV_SEQUENTIAL); }
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//|
//|     (void)fcntl(handle, F_RDAHEAD, 1);
//|     (void)fcntl(handle, F_NOCACHE, 1);
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     errno = err;
shim::set_errno(err);
//| }
}
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool tr_sys_path_exists(char const* path, tr_error* error)
//| {
pub fn tr_sys_path_exists(path: *const c_char, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(path != nullptr);
TR_ASSERT!(!path.is_null());
//|
//|     bool const ret = access(path, F_OK) != -1;
let ret: bool = match std::fs::metadata(c_path(path)) {
    Ok(_) => true,
    Err(e) => { os_errno(&e); false }
};
//|
//|     if (error != nullptr && !ret && errno != ENOENT)
//|     {
if error.is_some() && !ret && shim::errno() != libc::ENOENT {
//|         error->set_from_errno(errno);
    set_error_from_errno(&mut error, shim::errno());
//|     }
}
//|
//|     return ret;
return ret;
//| }
}
//|
//| std::optional<tr_sys_path_info> tr_sys_path_get_info(std::string_view path, int flags, tr_error* error)
//| {
pub fn tr_sys_path_get_info(path: &[u8], flags: i32, mut error: Option<&mut tr_error>) -> Option<tr_sys_path_info> {
//|     struct stat sb = {};
//|
//|     bool ok = false;
let mut ok: bool = false;
//|     auto const szpath = tr_pathbuf{ path };
let stat_result: std::io::Result<std::fs::Metadata>;
//|
//|     if ((flags & TR_SYS_PATH_NO_FOLLOW) == 0)
//|     {
if (flags & (TR_SYS_PATH_NO_FOLLOW.0 as i32)) == 0 {
//|         ok = stat(szpath, &sb) != -1;
stat_result = std::fs::metadata(bytes_path(path));
//|     }
}
//|     else
//|     {
else {
//|         ok = lstat(szpath, &sb) != -1;
stat_result = std::fs::symlink_metadata(bytes_path(path));
//|     }
}
//|
let sb_opt: Option<std::fs::Metadata> = match stat_result {
    Ok(m) => Some(m),
    Err(e) => { os_errno(&e); None }
};
ok = sb_opt.is_some();
//|     if (!ok)
//|     {
if !ok {
//|         if (error != nullptr)
//|         {
if let Some(error) = error.as_deref_mut() {
//|             error->set_from_errno(errno);
    error.set_from_errno(shim::errno());
//|         }
}
//|
//|         return {};
    return None;
//|     }
}
//|
//|     auto info = tr_sys_path_info{};
let sb: std::fs::Metadata = sb_opt.unwrap();
let mut info = tr_sys_path_info { r#type: tr_sys_path_type_t(0), size: 0, last_modified_at: 0 };
//|
//|     if (S_ISREG(sb.st_mode))
//|     {
if sb.file_type().is_file() {
//|         info.type = TR_SYS_PATH_IS_FILE;
    info.r#type = TR_SYS_PATH_IS_FILE;
//|     }
}
//|     else if (S_ISDIR(sb.st_mode))
//|     {
else if sb.file_type().is_dir() {
//|         info.type = TR_SYS_PATH_IS_DIRECTORY;
    info.r#type = TR_SYS_PATH_IS_DIRECTORY;
//|     }
}
//|     else
//|     {
else {
//|         info.type = TR_SYS_PATH_IS_OTHER;
    info.r#type = TR_SYS_PATH_IS_OTHER;
//|     }
}
//|
//|     info.size = static_cast<uint64_t>(sb.st_size);
info.size = sb.len();
//|     info.last_modified_at = sb.st_mtime;
info.last_modified_at = sb.mtime();
//|
//|     return info;
return Some(info);
//| }
}
//|
//| bool tr_sys_path_is_relative(std::string_view path)
//| {
pub fn tr_sys_path_is_relative(path: &[u8]) -> bool {
//|     return std::empty(path) || path.front() != '/';
return path.is_empty() || path[0] != b'/';
//| }
}
//|
//| bool tr_sys_path_is_same(char const* path1, char const* path2, tr_error* error)
//| {
pub fn tr_sys_path_is_same(path1: *const c_char, path2: *const c_char, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(path1 != nullptr);
TR_ASSERT!(!path1.is_null());
//|     TR_ASSERT(path2 != nullptr);
TR_ASSERT!(!path2.is_null());
//|
//|     bool ret = false;
let mut ret: bool = false;
//|     struct stat sb1 = {};
//|     struct stat sb2 = {};
//|
//|     if (stat(path1, &sb1) != -1 && stat(path2, &sb2) != -1)
//|     {
let stat_both = match std::fs::metadata(c_path(path1)) {
    Ok(sb1) => match std::fs::metadata(c_path(path2)) {
        Ok(sb2) => Some((sb1, sb2)),
        Err(e) => { os_errno(&e); None }
    },
    Err(e) => { os_errno(&e); None }
};
if let Some((sb1, sb2)) = stat_both {
//|         ret = sb1.st_dev == sb2.st_dev && sb1.st_ino == sb2.st_ino;
    ret = sb1.dev() == sb2.dev() && sb1.ino() == sb2.ino();
//|     }
}
//|     else if (error != nullptr && errno != ENOENT)
//|     {
else if error.is_some() && shim::errno() != libc::ENOENT {
//|         error->set_from_errno(errno);
    set_error_from_errno(&mut error, shim::errno());
//|     }
}
//|
//|     return ret;
return ret;
//| }
}
//|
//| std::string tr_sys_path_resolve(std::string_view path, tr_error* error)
//| {
pub fn tr_sys_path_resolve(path: &[u8], mut error: Option<&mut tr_error>) -> Vec<u8> {
//|     auto const szpath = tr_pathbuf{ path };
//|     auto buf = std::array<char, PATH_MAX>{};
//|
//|     if (auto const* const ret = realpath(szpath, std::data(buf)); ret != nullptr)
//|     {
{
match std::fs::canonicalize(bytes_path(path)) {
    Ok(resolved) => {
//|         return ret;
        return resolved.into_os_string().into_vec();
//|     }
    }
    Err(e) => { os_errno(&e); }
} }
//|
//|     if (error != nullptr)
//|     {
if let Some(error) = error.as_deref_mut() {
//|         error->set_from_errno(errno);
    error.set_from_errno(shim::errno());
//|     }
}
//|
//|     return {};
return Vec::new();
//| }
}
//|
//| std::string_view tr_sys_path_basename(std::string_view path, tr_error* /*error*/)
//| {
pub fn tr_sys_path_basename<'a>(mut path: &'a [u8], error: Option<&mut tr_error>) -> &'a [u8] {
//|     // As per the basename() manpage:
//|     // If path [is] an empty string, then basename() return[s] the string "."
//|     if (std::empty(path))
//|     {
if path.is_empty() {
//|         return "."sv;
    return sv!(".");
//|     }
}
//|
//|     // Remove all trailing slashes.
//|     // If nothing is left, return "/"
//|     if (auto pos = path.find_last_not_of('/'); pos != std::string_view::npos)
//|     {
{
let pos: usize = shim::sv_find_last_not_of(path, b"/");
if pos != usize::MAX {
//|         path = path.substr(0, pos + 1);
    path = &path[0..std::cmp::min(pos.wrapping_add(1), path.len())];
//|     }
}
//|     else // all slashes
//|     {
else {
//|         return "/"sv;
    return sv!("/");
//|     }
} }
//|
//|     if (auto pos = path.find_last_of('/'); pos != std::string_view::npos)
//|     {
{
let pos: usize = shim::sv_find_last_of(path, b"/");
if pos != usize::MAX {
//|         path.remove_prefix(pos + 1);
    path = &path[pos.wrapping_add(1)..];
//|     }
} }
//|
//|     return std::empty(path) ? "/"sv : path;
return if path.is_empty() { sv!("/") } else { path };
//| }
}
//|
//| // This function is adapted from Node.js's path.posix.dirname() function,
//| // which is copyrighted by Joyent, Inc. and other Node contributors
//| // and is distributed under MIT (SPDX:MIT) license.
//| std::string_view tr_sys_path_dirname(std::string_view path)
//| {
pub fn tr_sys_path_dirname(path: &[u8]) -> &[u8] {
//|     auto const len = std::size(path);
let len: usize = path.len();
//|
//|     if (len == 0U)
//|     {
if len == 0 {
//|         return "."sv;
    return sv!(".");
//|     }
}
//|
//|     auto const has_root = path[0] == '/';
let has_root: bool = path[0] == b'/';
//|     auto end = std::string_view::npos;
let mut end: usize = usize::MAX;
//|     auto matched_slash = true;
let mut matched_slash: bool = true;
//|
//|     for (auto i = len - 1; i >= 1U; --i)
//|     {
{
let mut i: usize = len.wrapping_sub(1);
while i >= 1 {
//|         if (path[i] == '/')
//|         {
if path[i] == b'/' {
//|             if (!matched_slash)
//|             {
if !matched_slash {
//|                 end = i;
    end = i;
//|                 break;
    break;
//|             }
}
//|         }
}
//|         else
//|         {
else {
//|             // We saw the first non-path separator
//|             matched_slash = false;
    matched_slash = false;
//|         }
}
//|     }
    i = i.wrapping_sub(1);
} }
//|
//|     if (end == std::string_view::npos)
//|     {
if end == usize::MAX {
//|         return has_root ? "/"sv : "."sv;
    return if has_root { sv!("/") } else { sv!(".") };
//|     }
}
//|
//|     if (has_root && end == 1)
//|     {
if has_root && end == 1 {
//|         return "//"sv;
    return sv!("//");
//|     }
}
//|
//|     return path.substr(0, end);
return &path[0..std::cmp::min(end, path.len())];
//| }
}
//|
//| bool tr_sys_path_rename(char const* src_path, char const* dst_path, tr_error* error)
//| {
pub fn tr_sys_path_rename(src_path: *const c_char, dst_path: *const c_char, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(src_path != nullptr);
TR_ASSERT!(!src_path.is_null());
//|     TR_ASSERT(dst_path != nullptr);
TR_ASSERT!(!dst_path.is_null());
//|
//|     bool const ret = rename(src_path, dst_path) != -1;
let ret: bool = match std::fs::rename(c_path(src_path), c_path(dst_path)) {
    Ok(()) => true,
    Err(e) => { os_errno(&e); false }
};
//|
//|     if (error != nullptr && !ret)
//|     {
if error.is_some() && !ret {
//|         error->set_from_errno(errno);
    set_error_from_errno(&mut error, shim::errno());
//|     }
}
//|
//|     return ret;
return ret;
//| }
}
//|
//| /* We try to do a fast (in-kernel) copy using a variety of non-portable system
//|  * calls. If the current implementation does not support in-kernel copying, we
//|  * use a user-space fallback instead. */
//| bool tr_sys_path_copy(char const* src_path, char const* dst_path, tr_error* error)
//| {
pub fn tr_sys_path_copy(src_path: *const c_char, dst_path: *const c_char, error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(src_path != nullptr);
TR_ASSERT!(!src_path.is_null());
//|     TR_ASSERT(dst_path != nullptr);
TR_ASSERT!(!dst_path.is_null());
//|
//|     auto local_error = tr_error{};
let mut local_error = tr_error::new();
// [deviation: file_posix.101]
let mut error = error;
//|     if (error == nullptr)
//|     {
if error.is_none() {
//|         error = &local_error;
    error = Some(&mut local_error);
//|     }
}
//|
//| #if defined(USE_COPYFILE)
// [no-equivalent-block: inactive configuration (USE_COPYFILE)]
//|     if (copyfile(src_path, dst_path, nullptr, COPYFILE_CLONE | COPYFILE_ALL) < 0)
//|     {
//|         error->set_from_errno(errno);
//|         return false;
//|     }
//|
//|     return true;
//|
//| #else /* USE_COPYFILE */
// [no-equivalent: preprocessor directive]
//|
//|     auto const info = tr_sys_path_get_info(src_path, 0, error);
let info = tr_sys_path_get_info(c_path(src_path).as_os_str().as_bytes(), 0, error.as_deref_mut());
//|     if (!info)
//|     {
if info.is_none() {
//|         error->prefix_message("Unable to get information on source file: ");
    error.as_deref_mut().unwrap().prefix_message(b"Unable to get information on source file: ");
//|         return false;
    return false;
//|     }
}
//|
//|     /* Other OSes require us to copy between file descriptors, so open them. */
//|     tr_sys_file_t const in = tr_sys_file_open(src_path, TR_SYS_FILE_READ | TR_SYS_FILE_SEQUENTIAL, 0, error);
let r#in: tr_sys_file_t = tr_sys_file_open(src_path, (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_SEQUENTIAL.0 as i32), 0, error.as_deref_mut());
//|     if (in == TR_BAD_SYS_FILE)
//|     {
if r#in == TR_BAD_SYS_FILE {
//|         error->prefix_message("Unable to open source file: ");
    error.as_deref_mut().unwrap().prefix_message(b"Unable to open source file: ");
//|         return false;
    return false;
//|     }
}
//|
//|     tr_sys_file_t const out = tr_sys_file_open(
//|         dst_path,
//|         TR_SYS_FILE_WRITE | TR_SYS_FILE_CREATE | TR_SYS_FILE_TRUNCATE,
//|         0666,
//|         error);
let out: tr_sys_file_t = tr_sys_file_open(
    dst_path,
    (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32),
    0o666,
    error.as_deref_mut(),
);
//|     if (out == TR_BAD_SYS_FILE)
//|     {
if out == TR_BAD_SYS_FILE {
//|         tr_sys_file_close(in);
    tr_sys_file_close(r#in, None);
//|         error->prefix_message("Unable to open destination file: ");
    error.as_deref_mut().unwrap().prefix_message(b"Unable to open destination file: ");
//|         return false;
    return false;
//|     }
}
//|
//|     uint64_t file_size = info->size;
let mut file_size: u64 = info.as_ref().unwrap().size;
//|     int errno_cpy = 0; /* keep errno intact across copy attempts */
let mut errno_cpy: i32 = 0;
//|
//| #if defined(USE_COPY_FILE_RANGE)
// [no-equivalent: preprocessor directive]
//|
//|     /* Kernel copy by copy_file_range */
//|     /* try this first if available, no need to check previous copy attempts */
//|     /* might throw EXDEV when used between filesystems in most kernels */
//|
//|     while (file_size > 0U)
//|     {
while file_size > 0 {
//|         size_t const chunk_size = std::min({ file_size, uint64_t{ SSIZE_MAX }, uint64_t{ INT32_MAX } });
    let chunk_size: usize = std::cmp::min(std::cmp::min(file_size, isize::MAX as u64), i32::MAX as u64) as usize;
//|         auto const copied = copy_file_range(in, nullptr, out, nullptr, chunk_size, 0);
    let copied = copy_file_range_fds(r#in, out, chunk_size);
//|
//|         TR_ASSERT(copied == -1 || copied >= 0); /* -1 for error; some non-negative value otherwise. */
    TR_ASSERT!(copied == -1 || copied >= 0);
//|
//|         if (copied == -1)
//|         {
    if copied == -1 {
//|             errno_cpy = errno; /* remember me for later */
        errno_cpy = shim::errno();
//|             if (errno != EXDEV) /* EXDEV is expected, don't log error */
//|             {
        // [upstream-bug: UB-file_posix-001]
        if shim::errno() != libc::EXDEV {
//|                 error->set_from_errno(errno);
            set_error_from_errno(&mut error, shim::errno());
//|             }
        }
//|             if (file_size > 0U)
//|             {
        if file_size > 0 {
//|                 file_size = info->size; /* restore file_size for next fallback */
            file_size = info.as_ref().unwrap().size;
//|             }
        }
//|             break; /* break copy */
        break;
//|         }
    }
//|
    // [deviation: file_posix.105]
    // [p6-fix: BUG-36] a 0-byte copy_file_range with data left means the source is shorter than stat said: fail instead of looping forever
    if copied == 0 {
        errno_cpy = libc::EIO;
        set_error_from_errno(&mut error, libc::EIO);
        break;
    }
//|         TR_ASSERT(copied >= 0 && ((uint64_t)copied) <= file_size);
    TR_ASSERT!(copied >= 0 && ((copied as u64) <= file_size));
//|         TR_ASSERT(copied >= 0 && ((uint64_t)copied) <= chunk_size);
    TR_ASSERT!(copied >= 0 && ((copied as u64) <= (chunk_size as u64)));
//|         file_size -= copied;
    file_size = file_size.wrapping_sub(copied as u64);
//|     } /* end file_size loop */
}
//|     /* at this point errno_cpy is either set or file_size is 0 due to while condition */
//|
//| #endif /* USE_COPY_FILE_RANGE */
// [no-equivalent: preprocessor directive]
//|
//| #if defined(USE_SENDFILE64)
// [no-equivalent-block: inactive configuration (USE_SENDFILE64)]
//|
//|     /* Kernel copy by sendfile64 */
//|     /* if file_size>0 and errno_cpy==0, we probably never entered any previous copy attempt, also: */
//|     /* if we (still) got something to copy and we encountered certain error in copy_file_range */
//|
//|     /* duplicated code, this could be refactored in a function */
//|     /* keeping the copy paths in blocks helps with error tracing though */
//|     /* trying sendfile after EXDEV is more efficient than falling to user-space straight away */
//|
//|     if (file_size > 0U && (errno_cpy == 0 || errno_cpy == EXDEV))
//|     {
//|         /* set file offsets to 0 in case previous copy did move them */
//|         /* TR_BAD_SYS_FILE has previously been checked, we can directly lseek */
//|         /* in case we have no pending errno, be kind enough to report any error */
//|         if (lseek(in, 0, SEEK_SET) == -1 || lseek(out, 0, SEEK_SET) == -1)
//|         {
//|             if (errno_cpy == 0)
//|             {
//|                 error->set_from_errno(errno);
//|             }
//|         }
//|         else
//|         {
//|             while (file_size > 0U)
//|             {
//|                 size_t const chunk_size = std::min({ file_size, uint64_t{ SSIZE_MAX }, uint64_t{ INT32_MAX } });
//|                 auto const copied = sendfile64(out, in, nullptr, chunk_size);
//|                 TR_ASSERT(copied == -1 || copied >= 0); /* -1 for error; some non-negative value otherwise. */
//|
//|                 if (copied == -1)
//|                 {
//|                     errno_cpy = errno; /* remember me for later */
//|                     /* use sendfile with EINVAL (invalid argument) for falling to user-space copy */
//|                     if (errno != EINVAL) /* EINVAL is expected on some 32-bit devices (of Synology), don't log error */
//|                     {
//|                         error->set_from_errno(errno);
//|                     }
//|                     if (file_size > 0U)
//|                     {
//|                         file_size = info->size; /* restore file_size for next fallback */
//|                     }
//|                     break; /* break copy */
//|                 }
//|
//|                 TR_ASSERT(copied >= 0 && ((uint64_t)copied) <= file_size);
//|                 TR_ASSERT(copied >= 0 && ((uint64_t)copied) <= chunk_size);
//|                 file_size -= copied;
//|             } /* end file_size loop */
//|         } /* end lseek error */
//|     } /* end fallback check */
//|     /* at this point errno_cpy is either set or file_size is 0 due to while condition */
//|
//| #endif /* USE_SENDFILE64 */
// [no-equivalent: preprocessor directive]
//|
//|     /* Fallback to user-space copy. */
//|     /* if file_size>0 and errno_cpy==0, we probably never entered any copy attempt, also: */
//|     /* if we (still) got something to copy and we encountered certain error in previous attempts */
//|     if (file_size > 0U && (errno_cpy == 0 || errno_cpy == EXDEV || errno_cpy == EINVAL))
//|     {
// [upstream-bug: UB-file_posix-002]
// [deviation: file_posix.103]
// [p6-fix: UB-file_posix-002] condition moved into p6_copy_fallback_errno (also ENOSYS, EOPNOTSUPP, EPERM)
if file_size > 0 && p6_copy_fallback_errno(errno_cpy) {
//|         static auto constexpr Buflen = size_t{ 1024U * 1024U }; /* 1024 KiB buffer */
    const Buflen: usize = 1024 * 1024;
//|         auto buf = std::vector<char>{};
    let mut buf: Vec<u8> = Vec::new();
//|         buf.resize(Buflen);
    buf.resize(Buflen, Default::default());
//|
//|         /* set file offsets to 0 in case previous copy did move them */
//|         /* TR_BAD_SYS_FILE has previously been checked, we can directly lseek */
//|         /* in case we have no pending errno, be kind enough to report any error */
//|         if (lseek(in, 0, SEEK_SET) == -1 || lseek(out, 0, SEEK_SET) == -1)
//|         {
    let rewound = with_fd(r#in, |f| (&*f).seek(SeekFrom::Start(0))).and_then(|_| with_fd(out, |f| (&*f).seek(SeekFrom::Start(0))));
    if let Err(e) = &rewound {
        os_errno(e);
    }
    if rewound.is_err() {
//|             if (errno_cpy == 0)
//|             {
    if errno_cpy == 0 {
//|                 error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|             }
    }
//|         }
    }
//|         else
//|         {
    else {
//|             while (file_size > 0U)
//|             {
    while file_size > 0 {
//|                 uint64_t const chunk_size = std::min(file_size, uint64_t{ Buflen });
        let chunk_size: u64 = std::cmp::min(file_size, Buflen as u64);
//|                 uint64_t bytes_read = 0;
        let mut bytes_read: u64 = 0;
//|                 uint64_t bytes_written = 0;
        let mut bytes_written: u64 = 0;
//|
//|                 if (!tr_sys_file_read(in, std::data(buf), chunk_size, &bytes_read, error))
//|                 {
        if !tr_sys_file_read(r#in, &mut buf[..chunk_size as usize], Some(&mut bytes_read), error.as_deref_mut()) {
//|                     break;
            break;
//|                 }
        }
//|
//|                 if (!tr_sys_file_write(out, std::data(buf), bytes_read, &bytes_written, error))
//|                 {
        if !tr_sys_file_write(out, &buf[..bytes_read as usize], Some(&mut bytes_written), error.as_deref_mut()) {
//|                     break;
            break;
//|                 }
        }
        // [deviation: file_posix.130]
        // [p6-fix: BUG-114] a short write is continued until all bytes read are written (upstream takes it as an error below)
        let mut write_failed = false;
        while bytes_written < bytes_read {
            let mut more: u64 = 0;
            if !tr_sys_file_write(out, &buf[bytes_written as usize..bytes_read as usize], Some(&mut more), error.as_deref_mut()) {
                write_failed = true;
                break;
            }
            if more == 0 {
                break;
            }
            bytes_written = bytes_written.wrapping_add(more);
        }
        if write_failed {
            break;
        }
//|
        // [deviation: file_posix.105]
        // [p6-fix: BUG-36] 0 bytes read (source shorter than stat said) or a short/zero write makes no progress: fail instead of looping forever
        if bytes_read == 0 || bytes_written != bytes_read {
            set_error_from_errno(&mut error, libc::EIO);
            break;
        }
//|                 TR_ASSERT(bytes_read == bytes_written);
        TR_ASSERT!(bytes_read == bytes_written);
//|                 TR_ASSERT(bytes_written <= file_size);
        TR_ASSERT!(bytes_written <= file_size);
//|                 file_size -= bytes_written;
        file_size = file_size.wrapping_sub(bytes_written);
//|             } /* end file_size loop */
    }
//|         } /* end lseek error */
    }
//|     } /* end fallback check */
}
//|
//|     /* all copy paths will end here, file_size>0 signifies error */
//|
//|     /* cleanup */
//|     tr_sys_file_close(out);
// [deviation: file_posix.106]
// [p6-fix: BUG-36] the destination close is checked: on failure the partial destination is removed and the source kept
let mut out_close_error = tr_error::new();
let out_closed = tr_sys_file_close(out, Some(&mut out_close_error));
//|     tr_sys_file_close(in);
tr_sys_file_close(r#in, None);
if !out_closed {
    set_error_from_errno(&mut error, out_close_error.code());
    error.as_deref_mut().unwrap().prefix_message(b"Unable to close destination file: ");
    tr_sys_path_remove(dst_path, None);
    return false;
}
//|
//|     if (file_size != 0)
//|     {
if file_size != 0 {
//|         error->prefix_message("Unable to read/write: ");
    error.as_deref_mut().unwrap().prefix_message(b"Unable to read/write: ");
//|         return false;
    return false;
//|     }
}
//|
//|     return true;
// [deviation: file_posix.104]
// [p6-fix: UB-file_posix-001] the error recorded for the failed copy_file_range is stale once the fallback succeeded
if errno_cpy != 0 && errno_cpy != libc::EXDEV {
    set_error_from_errno(&mut error, 0);
}
return true;
//|
//| #endif /* USE_COPYFILE */
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| bool tr_sys_path_remove(char const* path, tr_error* error)
//| {
pub fn tr_sys_path_remove(path: *const c_char, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(path != nullptr);
TR_ASSERT!(!path.is_null());
//|
//|     bool const ret = remove(path) != -1;
// remove(3): unlink, then rmdir when the path is a directory (EISDIR)
let ret: bool = match std::fs::remove_file(c_path(path)) {
    Ok(()) => true,
    Err(e) if e.raw_os_error() == Some(libc::EISDIR) => match std::fs::remove_dir(c_path(path)) {
        Ok(()) => true,
        Err(e) => { os_errno(&e); false }
    },
    Err(e) => { os_errno(&e); false }
};
//|
//|     if (error != nullptr && !ret)
//|     {
if error.is_some() && !ret {
//|         error->set_from_errno(errno);
    set_error_from_errno(&mut error, shim::errno());
//|     }
}
//|
//|     return ret;
return ret;
//| }
}
//|
//| char* tr_sys_path_native_separators(char* path)
//| {
pub fn tr_sys_path_native_separators(path: *mut c_char) -> *mut c_char {
//|     return path;
return path;
//| }
}
//|
//| tr_sys_file_t tr_sys_file_open(char const* path, int flags, int permissions, tr_error* error)
//| {
pub fn tr_sys_file_open(path: *const c_char, flags: i32, permissions: i32, mut error: Option<&mut tr_error>) -> tr_sys_file_t {
//|     TR_ASSERT(path != nullptr);
TR_ASSERT!(!path.is_null());
//|     TR_ASSERT((flags & (TR_SYS_FILE_READ | TR_SYS_FILE_WRITE)) != 0);
TR_ASSERT!((flags & ((TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32))) != 0);
//|
//|     struct native_map_item
//|     {
//|         int symbolic_mask;
// [no-equivalent: field; see struct native_map_item below]
//|         int symbolic_value;
// [no-equivalent: field; see struct native_map_item below]
//|         int native_value;
// [no-equivalent: field; see struct native_map_item below]
//|     };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct native_map_item {
    symbolic_mask: i32,
    symbolic_value: i32,
    native_value: i32,
}
//|
//|     auto constexpr NativeMap = std::array<native_map_item, 7U>{
//|         { { TR_SYS_FILE_READ | TR_SYS_FILE_WRITE, TR_SYS_FILE_READ | TR_SYS_FILE_WRITE, O_RDWR },
//|           { TR_SYS_FILE_READ | TR_SYS_FILE_WRITE, TR_SYS_FILE_READ, O_RDONLY },
//|           { TR_SYS_FILE_READ | TR_SYS_FILE_WRITE, TR_SYS_FILE_WRITE, O_WRONLY },
//|           { TR_SYS_FILE_CREATE, TR_SYS_FILE_CREATE, O_CREAT },
//|           { TR_SYS_FILE_TRUNCATE, TR_SYS_FILE_TRUNCATE, O_TRUNC },
//|           { TR_SYS_FILE_SEQUENTIAL, TR_SYS_FILE_SEQUENTIAL, O_SEQUENTIAL } }
//|     };
const NativeMap: [native_map_item; 7] = [
    native_map_item { symbolic_mask: (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32), symbolic_value: (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32), native_value: libc::O_RDWR },
    native_map_item { symbolic_mask: (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32), symbolic_value: TR_SYS_FILE_READ.0 as i32, native_value: libc::O_RDONLY },
    native_map_item { symbolic_mask: (TR_SYS_FILE_READ.0 as i32) | (TR_SYS_FILE_WRITE.0 as i32), symbolic_value: TR_SYS_FILE_WRITE.0 as i32, native_value: libc::O_WRONLY },
    native_map_item { symbolic_mask: TR_SYS_FILE_CREATE.0 as i32, symbolic_value: TR_SYS_FILE_CREATE.0 as i32, native_value: libc::O_CREAT },
    native_map_item { symbolic_mask: TR_SYS_FILE_TRUNCATE.0 as i32, symbolic_value: TR_SYS_FILE_TRUNCATE.0 as i32, native_value: libc::O_TRUNC },
    native_map_item { symbolic_mask: TR_SYS_FILE_SEQUENTIAL.0 as i32, symbolic_value: TR_SYS_FILE_SEQUENTIAL.0 as i32, native_value: O_SEQUENTIAL },
    native_map_item { symbolic_mask: 0, symbolic_value: 0, native_value: 0 },
];
//|
//|     int native_flags = O_BINARY | O_LARGEFILE | O_CLOEXEC; // NOLINT(misc-redundant-expression)
let mut native_flags: i32 = O_BINARY | libc::O_LARGEFILE | libc::O_CLOEXEC;
//|
//|     for (auto const& item : NativeMap)
//|     {
for item in NativeMap.iter() {
//|         if ((flags & item.symbolic_mask) == item.symbolic_value)
//|         {
if (flags & item.symbolic_mask) == item.symbolic_value {
//|             native_flags |= item.native_value;
    native_flags |= item.native_value;
//|         }
}
//|     }
}
//|
    // [deviation: file.103]
    if (flags & (TR_SYS_FILE_EXCL.0 as i32)) != 0 {
        native_flags |= libc::O_EXCL;
    }
//|     tr_sys_file_t const ret = open(path, native_flags, permissions);
let mut open_options = std::fs::OpenOptions::new();
match native_flags & libc::O_ACCMODE {
    libc::O_RDWR => { open_options.read(true).write(true); }
    libc::O_WRONLY => { open_options.write(true); }
    _ => { open_options.read(true); }
}
// everything but the access mode (O_CREAT, O_TRUNC, O_EXCL, ...) goes through as raw flags; std adds O_CLOEXEC itself
open_options.custom_flags(native_flags & !libc::O_ACCMODE).mode(permissions as u32);
let ret: tr_sys_file_t = match open_options.open(c_path(path)) {
    Ok(file) => file.into_raw_fd(),
    Err(e) => { os_errno(&e); TR_BAD_SYS_FILE }
};
//|
//|     if (ret != TR_BAD_SYS_FILE)
//|     {
if ret != TR_BAD_SYS_FILE {
//|         if ((flags & TR_SYS_FILE_SEQUENTIAL) != 0)
//|         {
if (flags & (TR_SYS_FILE_SEQUENTIAL.0 as i32)) != 0 {
//|             set_file_for_single_pass(ret);
    set_file_for_single_pass(ret);
//|         }
}
//|     }
}
//|     else if (error != nullptr)
//|     {
else if error.is_some() {
//|         error->set_from_errno(errno);
    set_error_from_errno(&mut error, shim::errno());
//|     }
}
//|
//|     return ret;
return ret;
//| }
}
//|
//| tr_sys_file_t tr_sys_file_open_temp(char* path_template, tr_error* error)
//| {
/// # Safety
/// `path_template` must point to a NUL-terminated, writable template (as mkstemp requires).
// SAFETY: the contract is the `# Safety` section above
pub unsafe fn tr_sys_file_open_temp(path_template: *mut c_char, mut error: Option<&mut tr_error>) -> tr_sys_file_t {
//|     TR_ASSERT(path_template != nullptr);
    TR_ASSERT!(!path_template.is_null());
//|
//|     tr_sys_file_t const ret = mkstemp(path_template);
    // SAFETY: path_template is a caller-supplied, NUL-terminated, writable template, as mkstemp requires; the slice covers its characters (not the NUL) and is dropped before this function returns.
    let template: &mut [u8] = unsafe { std::slice::from_raw_parts_mut(path_template as *mut u8, CStr::from_ptr(path_template).to_bytes().len()) };
    let ret: tr_sys_file_t = match create_from_template(template, |p| std::fs::OpenOptions::new().read(true).write(true).create_new(true).mode(0o600).open(p)) {
        Ok(file) => file.into_raw_fd(),
        Err(_) => TR_BAD_SYS_FILE,
    };
//|
//|     if (error != nullptr && ret == TR_BAD_SYS_FILE)
//|     {
    if error.is_some() && ret == TR_BAD_SYS_FILE {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     set_file_for_single_pass(ret);
    set_file_for_single_pass(ret);
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool tr_sys_file_close(tr_sys_file_t handle, tr_error* error)
//| {
pub fn tr_sys_file_close(handle: tr_sys_file_t, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|
//|     bool const ret = close(handle) != -1;
    let ret: bool = close_fd(handle);
//|
//|     if (error != nullptr && !ret)
//|     {
    if error.is_some() && !ret {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool tr_sys_file_read(tr_sys_file_t handle, void* buffer, uint64_t size, uint64_t* bytes_read, tr_error* error)
//| {
// [deviation: file_posix.109]
pub fn tr_sys_file_read(handle: tr_sys_file_t, buffer: &mut [u8], mut bytes_read: Option<&mut u64>, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|     TR_ASSERT(buffer != nullptr || size == 0);
//|
//|     bool ret = false;
    let mut ret: bool = false;
//|
//|     auto const my_bytes_read = read(handle, buffer, size);
    let my_bytes_read: isize = match with_fd(handle, |f| (&*f).read(buffer)) {
        Ok(n) => n as isize,
        Err(e) => { os_errno(&e); -1 }
    };
//|     static_assert(sizeof(*bytes_read) >= sizeof(my_bytes_read));
    const _: () = assert!(std::mem::size_of::<u64>() >= std::mem::size_of::<isize>());
//|
//|     if (my_bytes_read != -1)
//|     {
    if my_bytes_read != -1 {
//|         if (bytes_read != nullptr)
//|         {
        if let Some(bytes_read) = bytes_read.as_deref_mut() {
//|             *bytes_read = my_bytes_read;
            *bytes_read = my_bytes_read as u64;
//|         }
        }
//|
//|         ret = true;
        ret = true;
//|     }
    }
//|     else if (error != nullptr)
//|     {
    else if error.is_some() {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool tr_sys_file_read_at(
//|     tr_sys_file_t handle,
//|     void* buffer,
//|     uint64_t size,
//|     uint64_t offset,
//|     uint64_t* bytes_read,
//|     tr_error* error)
//| {
// [deviation: file_posix.109]
/// Positioned read into a slice: the slice length is the size, so the read cannot run past the buffer.
/// The raw-pointer form `tr_sys_file_read_at` is gone (BUG-38, DISKIO-B13):
///
/// ```compile_fail
/// use libtransmission::file_posix::tr_sys_file_read_at;
/// ```
///
/// ```
/// use libtransmission::file_posix::tr_sys_file_read_at_slice;
/// ```
// [deviation: file_posix.114]
pub fn tr_sys_file_read_at_slice(handle: tr_sys_file_t, buffer: &mut [u8], offset: u64, mut bytes_read: Option<&mut u64>, mut error: Option<&mut tr_error>) -> bool {
    let size: u64 = buffer.len() as u64;
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|     TR_ASSERT(buffer != nullptr || size == 0);
//|     /* seek requires signed offset, so it should be in mod range */
//|     TR_ASSERT(offset < UINT64_MAX / 2);
    TR_ASSERT!(offset < u64::MAX / 2);
//|
//|     bool ret = false;
    let mut ret: bool = false;
//|
//| #ifdef HAVE_PREAD
// [no-equivalent: preprocessor directive]
//|
//|     auto const my_bytes_read = pread(handle, buffer, size, offset);
    let my_bytes_read: isize = match with_fd(handle, |f| f.read_at(buffer, offset)) {
        Ok(n) => n as isize,
        Err(e) => { os_errno(&e); -1 }
    };
//|
//| #else
// [no-equivalent-block: inactive configuration (HAVE_PREAD)]
//|
//|     ssize_t const my_bytes_read = lseek(handle, offset, SEEK_SET) == -1 ? -1 : read(handle, buffer, size);
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     static_assert(sizeof(*bytes_read) >= sizeof(my_bytes_read));
    const _: () = assert!(std::mem::size_of::<u64>() >= std::mem::size_of::<isize>());
//|
//|     if (my_bytes_read > 0)
//|     {
    if my_bytes_read > 0 {
//|         if (bytes_read != nullptr)
//|         {
        if let Some(bytes_read) = bytes_read.as_deref_mut() {
//|             *bytes_read = my_bytes_read;
            *bytes_read = my_bytes_read as u64;
//|         }
        }
//|
//|         ret = true;
        ret = true;
//|     }
    }
//|     else if (error != nullptr && my_bytes_read == -1)
//|     {
    // [upstream-bug: UB-file_posix-004]
    else if error.is_some() && my_bytes_read == -1 {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
    // [deviation: file_posix.107]
    // [p6-fix: UB-file_posix-004] a read that hits end of file (0 bytes, size > 0) records an error instead of leaving a stale errno
    else if error.is_some() && my_bytes_read == 0 && size > 0 {
        set_error_from_errno(&mut error, libc::EIO);
    }
//|
//|     return ret;
    return ret;
//| }
}

//|
//| bool tr_sys_file_write(tr_sys_file_t handle, void const* buffer, uint64_t size, uint64_t* bytes_written, tr_error* error)
//| {
// [deviation: file_posix.109]
pub fn tr_sys_file_write(handle: tr_sys_file_t, buffer: &[u8], mut bytes_written: Option<&mut u64>, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|     TR_ASSERT(buffer != nullptr || size == 0);
//|
//|     bool ret = false;
    let mut ret: bool = false;
//|
//|     auto const my_bytes_written = write(handle, buffer, size);
    let my_bytes_written: isize = match with_fd(handle, |f| (&*f).write(buffer)) {
        Ok(n) => n as isize,
        Err(e) => { os_errno(&e); -1 }
    };
//|     static_assert(sizeof(*bytes_written) >= sizeof(my_bytes_written));
    const _: () = assert!(std::mem::size_of::<u64>() >= std::mem::size_of::<isize>());
//|
//|     if (my_bytes_written != -1)
//|     {
    if my_bytes_written != -1 {
//|         if (bytes_written != nullptr)
//|         {
        if let Some(bytes_written) = bytes_written.as_deref_mut() {
//|             *bytes_written = my_bytes_written;
            *bytes_written = my_bytes_written as u64;
//|         }
        }
//|
//|         ret = true;
        ret = true;
//|     }
    }
//|     else if (error != nullptr)
//|     {
    else if error.is_some() {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool tr_sys_file_write_at(
//|     tr_sys_file_t handle,
//|     void const* buffer,
//|     uint64_t size,
//|     uint64_t offset,
//|     uint64_t* bytes_written,
//|     tr_error* error)
//| {
// [deviation: file_posix.109]
pub fn tr_sys_file_write_at(handle: tr_sys_file_t, buffer: &[u8], offset: u64, mut bytes_written: Option<&mut u64>, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|     TR_ASSERT(buffer != nullptr || size == 0);
//|     /* seek requires signed offset, so it should be in mod range */
//|     TR_ASSERT(offset < UINT64_MAX / 2);
    TR_ASSERT!(offset < u64::MAX / 2);
//|
//|     bool ret = false;
    let mut ret: bool = false;
//|
//| #ifdef HAVE_PWRITE
// [no-equivalent: preprocessor directive]
//|
//|     auto const my_bytes_written = pwrite(handle, buffer, size, offset);
    let my_bytes_written: isize = match with_fd(handle, |f| f.write_at(buffer, offset)) {
        Ok(n) => n as isize,
        Err(e) => { os_errno(&e); -1 }
    };
//|
//| #else
// [no-equivalent-block: inactive configuration (HAVE_PWRITE)]
//|
//|     ssize_t const my_bytes_written = lseek(handle, offset, SEEK_SET) == -1 ? -1 : write(handle, buffer, size);
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     static_assert(sizeof(*bytes_written) >= sizeof(my_bytes_written));
    const _: () = assert!(std::mem::size_of::<u64>() >= std::mem::size_of::<isize>());
//|
//|     if (my_bytes_written != -1)
//|     {
    if my_bytes_written != -1 {
//|         if (bytes_written != nullptr)
//|         {
        if let Some(bytes_written) = bytes_written.as_deref_mut() {
//|             *bytes_written = my_bytes_written;
            *bytes_written = my_bytes_written as u64;
//|         }
        }
//|
//|         ret = true;
        ret = true;
//|     }
    }
//|     else if (error != nullptr)
//|     {
    else if error.is_some() {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool tr_sys_file_truncate(tr_sys_file_t handle, uint64_t size, tr_error* error)
//| {
pub fn tr_sys_file_truncate(handle: tr_sys_file_t, size: u64, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|
//|     bool const ret = ftruncate(handle, size) != -1;
    let ret: bool = match with_fd(handle, |f| f.set_len(size)) {
        Ok(()) => true,
        Err(e) => { os_errno(&e); false }
    };
//|
//|     if (error != nullptr && !ret)
//|     {
    if error.is_some() && !ret {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| namespace preallocate_helpers
//| {
mod preallocate_helpers {
    use super::*;
//| #ifdef HAVE_FALLOCATE64
// [no-equivalent: preprocessor directive]
//| bool preallocate_fallocate64(tr_sys_file_t handle, uint64_t size)
//| {
    pub fn preallocate_fallocate64(handle: tr_sys_file_t, size: u64) -> bool {
//|     return fallocate64(handle, 0, 0, size) == 0;
        return fallocate_fd(handle, size);
//| }
    }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef HAVE_XFS_XFS_H
// [no-equivalent-block: inactive configuration (HAVE_XFS_XFS_H)]
//| bool full_preallocate_xfs(tr_sys_file_t handle, uint64_t size)
//| {
//|     if (platform_test_xfs_fd(handle) == 0) // true if on xfs filesystem
//|     {
//|         return false;
//|     }
//|
//|     xfs_flock64_t fl;
//|     fl.l_whence = 0;
//|     fl.l_start = 0;
//|     fl.l_len = size;
//|
//|     // The blocks are allocated, but not zeroed, and the file size does not change
//|     bool ok = xfsctl(nullptr, handle, XFS_IOC_RESVSP64, &fl) != -1;
//|
//|     if (ok)
//|     {
//|         ok = ftruncate(handle, size) == 0;
//|     }
//|
//|     return ok;
//| }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//| bool full_preallocate_apple(tr_sys_file_t handle, uint64_t size)
//| {
//|     fstore_t fst;
//|
//|     fst.fst_flags = F_ALLOCATEALL;
//|     fst.fst_posmode = F_PEOFPOSMODE;
//|     fst.fst_offset = 0;
//|     fst.fst_length = size;
//|     fst.fst_bytesalloc = 0;
//|
//|     bool ok = fcntl(handle, F_PREALLOCATE, &fst) != -1;
//|
//|     if (ok)
//|     {
//|         ok = ftruncate(handle, size) == 0;
//|     }
//|
//|     return ok;
//| }
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef HAVE_POSIX_FALLOCATE
// [no-equivalent: preprocessor directive]
//| bool full_preallocate_posix(tr_sys_file_t handle, uint64_t size)
//| {
    pub fn full_preallocate_posix(handle: tr_sys_file_t, size: u64) -> bool {
//|     return posix_fallocate(handle, 0, size) == 0;
        return posix_fallocate_fd(handle, size);
//| }
    }
//| #endif
// [no-equivalent: preprocessor directive]
//| } // namespace preallocate_helpers
}
//| } // unnamed namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool tr_sys_file_preallocate(tr_sys_file_t handle, uint64_t size, int flags, tr_error* error)
//| {
pub fn tr_sys_file_preallocate(handle: tr_sys_file_t, size: u64, flags: i32, mut error: Option<&mut tr_error>) -> bool {
//|     using namespace preallocate_helpers;
// [no-equivalent: using-directive]
    use preallocate_helpers::*;
//|
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|
//|     using prealloc_func = bool (*)(tr_sys_file_t, uint64_t);
//|
//|     // these approaches are fast and should be tried first
//|     auto approaches = std::vector<prealloc_func>{
//| #ifdef HAVE_FALLOCATE64
// [no-equivalent: preprocessor directive]
//|         preallocate_fallocate64
//| #endif
// [no-equivalent: preprocessor directive]
//|     };
    // the fast approach is tried first; errno is reset before each attempt, and ENOSPC stops the later ones
    shim::set_errno(0);
    let mut success: bool = preallocate_fallocate64(handle, size);
//|
//|     // these approaches are sometimes slower in some settings (e.g.
//|     // a slow zeroing of all the preallocated space) so only use them
//|     // if specified by `flags`
//|     if ((flags & TR_SYS_FILE_PREALLOC_SPARSE) == 0)
//|     {
    if (flags & (TR_SYS_FILE_PREALLOC_SPARSE.0 as i32)) == 0 {
//|         // TODO: these functions haven't been reviewed in awhile.
//|         // It's possible that some are faster now & should be promoted
//|         // to 'always try' and/or replaced with fresher platform API.
//|         approaches.insert(
//|             std::end(approaches),
//|             {
//| #ifdef HAVE_XFS_XFS_H
// [no-equivalent-block: inactive configuration (HAVE_XFS_XFS_H)]
//|                 full_preallocate_xfs,
//| #endif
// [no-equivalent: preprocessor directive]
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//|                 full_preallocate_apple,
//| #endif
// [no-equivalent: preprocessor directive]
//| #ifdef HAVE_POSIX_FALLOCATE
// [no-equivalent: preprocessor directive]
//|                 full_preallocate_posix,
//| #endif
// [no-equivalent: preprocessor directive]
//|             });
        if !success && shim::errno() != libc::ENOSPC {
            shim::set_errno(0);
            success = full_preallocate_posix(handle, size);
        }
//|     }
    }
//|
//|     for (auto& approach : approaches) // try until one of them works
//|     {
    {
//|         errno = 0;
//|
//|         if (auto const success = approach(handle, size); success)
//|         {
        if success {
//|             return success;
            return success;
//|         }
        }
//|
//|         if (errno == ENOSPC) // disk full, so subsequent approaches will fail too
//|         {
//|             break;
//|         }
//|     }
    }
//|
//|     if (error != nullptr)
//|     {
    if error.is_some() {
//|         error->set_from_errno(errno ? errno : ENOSYS);
        set_error_from_errno(&mut error, if shim::errno() != 0 { shim::errno() } else { libc::ENOSYS });
//|     }
    }
//|
//|     return false;
    return false;
//| }
}
//|
//| bool tr_sys_file_lock([[maybe_unused]] tr_sys_file_t handle, [[maybe_unused]] int operation, tr_error* error)
//| {
pub fn tr_sys_file_lock(handle: tr_sys_file_t, operation: i32, mut error: Option<&mut tr_error>) -> bool {
// [deviation: file_posix.108]
// [p6-fix: UB-file_posix-003] an invalid operation fails with EINVAL before the (debug-build) asserts and before any fcntl
{
    const __SHX: i32 = (TR_SYS_FILE_LOCK_SH.0 as i32) | (TR_SYS_FILE_LOCK_EX.0 as i32);
    let known: i32 = __SHX | (TR_SYS_FILE_LOCK_NB.0 as i32);
    let sh_or_ex = operation & __SHX;
    if (operation & !known) != 0 || sh_or_ex == 0 || sh_or_ex == __SHX {
        if let Some(e) = error.as_deref_mut() {
            e.set_from_errno(libc::EINVAL);
        }
        return false;
    }
}
//|     TR_ASSERT(handle != TR_BAD_SYS_FILE);
    TR_ASSERT!(handle != TR_BAD_SYS_FILE);
//|     TR_ASSERT((operation & ~(TR_SYS_FILE_LOCK_SH | TR_SYS_FILE_LOCK_EX | TR_SYS_FILE_LOCK_NB)) == 0);
    TR_ASSERT!((operation & !((TR_SYS_FILE_LOCK_SH.0 as i32) | (TR_SYS_FILE_LOCK_EX.0 as i32) | (TR_SYS_FILE_LOCK_NB.0 as i32))) == 0);
//|     TR_ASSERT(!!(operation & TR_SYS_FILE_LOCK_SH) + !!(operation & TR_SYS_FILE_LOCK_EX) == 1);
    TR_ASSERT!(((((operation & (TR_SYS_FILE_LOCK_SH.0 as i32)) != 0) as i32) + (((operation & (TR_SYS_FILE_LOCK_EX.0 as i32)) != 0) as i32)) == 1);
//|
//| #if defined(F_OFD_SETLK)
// [no-equivalent: preprocessor directive]
//|
//|     struct flock fl = {};
    let mut fl = libc::flock { l_type: 0, l_whence: 0, l_start: 0, l_len: 0, l_pid: 0 };
//|
//|     switch (operation & (TR_SYS_FILE_LOCK_SH | TR_SYS_FILE_LOCK_EX))
//|     {
    const __SH: i32 = TR_SYS_FILE_LOCK_SH.0 as i32;
    const __EX: i32 = TR_SYS_FILE_LOCK_EX.0 as i32;
    match operation & (__SH | __EX) {
//|     case TR_SYS_FILE_LOCK_SH:
        __SH => {
//|         fl.l_type = F_RDLCK;
            fl.l_type = libc::F_RDLCK as i16;
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|
//|     case TR_SYS_FILE_LOCK_EX:
        __EX => {
//|         fl.l_type = F_WRLCK;
            fl.l_type = libc::F_WRLCK as i16;
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|
//|     default:
        // [upstream-bug: UB-file_posix-003]
        _ => {
//|         errno = EINVAL;
            shim::set_errno(libc::EINVAL);
//|         break;
// [no-equivalent: trailing break; the match arm ends the case]
        }
//|     }
    }
//|
//|     fl.l_whence = SEEK_SET;
    fl.l_whence = libc::SEEK_SET as i16;
//|
//|     int const native_operation = (operation & TR_SYS_FILE_LOCK_NB) != 0 ? F_OFD_SETLK : F_OFD_SETLKW;
    let native_operation: i32 = if (operation & (TR_SYS_FILE_LOCK_NB.0 as i32)) != 0 { libc::F_OFD_SETLK } else { libc::F_OFD_SETLKW };
//|
//|     auto result = std::optional<bool>{};
    let mut result: Option<bool> = if (operation & (__SH | __EX)) != __SH && (operation & (__SH | __EX)) != __EX { Some(false) } else { None };
//|     while (!result)
//|     {
    while result.is_none() {
//|         if (fcntl(handle, native_operation, &fl) != -1)
//|         {
        if lock_ofd(handle, native_operation, &mut fl) {
//|             result = true;
            result = Some(true);
//|         }
        }
//|         else if (errno != EINTR)
//|         {
        else if shim::errno() != libc::EINTR {
//|             result = false;
            result = Some(false);
//|         }
        }
//|     }
    }
//|
//| #elif defined(HAVE_FLOCK)
// [no-equivalent-block: inactive configuration (F_OFD_SETLK)]
//|
//|     int const native_operation = //
//|         (((operation & TR_SYS_FILE_LOCK_SH) != 0) ? LOCK_SH : 0) | //
//|         (((operation & TR_SYS_FILE_LOCK_EX) != 0) ? LOCK_EX : 0) | //
//|         (((operation & TR_SYS_FILE_LOCK_NB) != 0) ? LOCK_NB : 0);
//|
//|     auto result = std::optional<bool>{};
//|     while (!result)
//|     {
//|         if (flock(handle, native_operation) != -1)
//|         {
//|             result = true;
//|         }
//|         else if (errno != EINTR)
//|         {
//|             result = false;
//|         }
//|     }
//|
//| #else
// [no-equivalent-block: inactive configuration (F_OFD_SETLK)]
//|
//|     errno = ENOSYS;
//|     auto const result = std::optional<bool>{ false };
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     TR_ASSERT(result);
    TR_ASSERT!(result.is_some());
//|     if (!*result && errno == EAGAIN)
//|     {
    if !result.unwrap() && shim::errno() == libc::EAGAIN {
//|         errno = EWOULDBLOCK;
        shim::set_errno(libc::EWOULDBLOCK);
//|     }
    }
//|
//|     if (error != nullptr && !*result)
//|     {
    if error.is_some() && !result.unwrap() {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return *result;
    return result.unwrap();
//| }
}
//|
//| bool tr_sys_file_lock_error_is_contended(tr_error const& error) noexcept
//| {
pub fn tr_sys_file_lock_error_is_contended(error: &tr_error) -> bool {
//|     return error.code() == EWOULDBLOCK || error.code() == EACCES;
    return error.code() == libc::EWOULDBLOCK || error.code() == libc::EACCES;
//| }
}
//|
//| std::string tr_sys_dir_get_current(tr_error* error)
//| {
pub fn tr_sys_dir_get_current(mut error: Option<&mut tr_error>) -> Vec<u8> {
//|     auto buf = std::vector<char>{};
//|     buf.resize(PATH_MAX);
//|
//|     for (;;)
//|     {
    loop {
//|         if (char const* const ret = getcwd(std::data(buf), std::size(buf)); ret != nullptr)
//|         {
        {
            match std::env::current_dir() {
                Ok(cwd) => {
//|             return ret;
                    return cwd.into_os_string().into_vec();
//|         }
                }
                Err(e) => { os_errno(&e); }
            }
        }
//|
//|         if (errno == ERANGE)
//|         {
        if shim::errno() == libc::ERANGE {
//|             buf.resize(std::size(buf) * 2U);
//|             continue;
            // std::env::current_dir grows its buffer itself, so ERANGE never reaches here; keep the loop shape anyway
            continue;
//|         }
        }
//|
//|         if (error != nullptr)
//|         {
        if error.is_some() {
//|             error->set_from_errno(errno);
            set_error_from_errno(&mut error, shim::errno());
//|         }
        }
//|
//|         return {};
        return Vec::new();
//|     }
    }
//| }
}
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| #ifndef HAVE_MKDIRP
// [no-equivalent: preprocessor directive]
//| [[nodiscard]] bool tr_mkdirp_(std::string_view path, int permissions, tr_error* error)
//| {
fn tr_mkdirp_(path: &[u8], permissions: i32, mut error: Option<&mut tr_error>) -> bool {
//|     auto walk = path.find_first_not_of('/'); // walk past the root
    let mut walk: usize = shim::sv_find_first_not_of(path, b"/");
//|     auto subpath = tr_pathbuf{};
    let mut subpath = tr_pathbuf::new();
//|
//|     while (walk < std::size(path))
//|     {
    while walk < path.len() {
//|         auto const end = path.find('/', walk);
        let end: usize = { let __f: usize = sv_find(&path[walk..], &b'/'); if __f == usize::MAX { usize::MAX } else { walk.wrapping_add(__f) } };
//|         subpath.assign(path.substr(0, end));
        subpath.assign(&[&path[..std::cmp::min(end, path.len())]]);
//|         auto const info = tr_sys_path_get_info(subpath, 0);
        let info = tr_sys_path_get_info(subpath.sv(), 0, None);
//|         if (info && !info->isFolder())
//|         {
        if info.is_some() && !info.as_ref().unwrap().isFolder() {
//|             if (error != nullptr)
//|             {
            if error.is_some() {
//|                 error->set(ENOTDIR, fmt::format("File is in the way: {:s}", path));
                error.as_deref_mut().unwrap().set(libc::ENOTDIR, bformat!("File is in the way: {}", B(path)));
//|             }
            }
//|
//|             return false;
            return false;
//|         }
        }
//|         if (!info && mkdir(subpath, permissions) == -1)
//|         {
        if info.is_none() && mkdir_mode(subpath.sv(), permissions).is_err() {
//|             if (error != nullptr)
//|             {
            if error.is_some() {
//|                 error->set_from_errno(errno);
                set_error_from_errno(&mut error, shim::errno());
//|             }
            }
//|
//|             return false;
            return false;
//|         }
        }
//|         if (end == std::string_view::npos)
//|         {
        if end == usize::MAX {
//|             break;
            break;
//|         }
        }
//|         walk = end + 1;
        walk = end.wrapping_add(1);
//|     }
    }
//|
//|     return true;
    return true;
//| }
}
//| #endif
// [no-equivalent: preprocessor directive]
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| bool tr_sys_dir_create(char const* path, int flags, int permissions, tr_error* error)
//| {
// [deviation: file_posix.109]
pub fn tr_sys_dir_create(path: &[u8], flags: i32, permissions: i32, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(path != nullptr);
//|
//|     auto ret = false;
    let mut ret: bool = false;
//|     auto local_error = tr_error{};
    let mut local_error = tr_error::new();
//|
//|     if ((flags & TR_SYS_DIR_CREATE_PARENTS) != 0)
//|     {
    if (flags & (TR_SYS_DIR_CREATE_PARENTS.0 as i32)) != 0 {
//| #ifdef HAVE_MKDIRP
// [no-equivalent-block: inactive configuration (HAVE_MKDIRP)]
//|         ret = mkdirp(path, permissions) != -1;
//| #else
// [no-equivalent: preprocessor directive]
//|         ret = tr_mkdirp_(path, permissions, &local_error);
        ret = tr_mkdirp_(path, permissions, Some(&mut local_error));
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
    }
//|     else
//|     {
    else {
//|         ret = mkdir(path, permissions) != -1;
        ret = mkdir_mode(path, permissions).is_ok();
//|     }
    }
//|
//|     if (!ret && errno == EEXIST)
//|     {
    if !ret && shim::errno() == libc::EEXIST {
//|         if (auto const info = tr_sys_path_get_info(path); info && info->type == TR_SYS_PATH_IS_DIRECTORY)
//|         {
        {
            let info = tr_sys_path_get_info(path, 0, None);
            if info.is_some() && info.as_ref().unwrap().r#type == TR_SYS_PATH_IS_DIRECTORY {
//|             local_error = {};
                local_error = tr_error::new();
//|             ret = true;
                ret = true;
//|         }
            }
//|         else
//|         {
            else {
//|             errno = EEXIST;
                shim::set_errno(libc::EEXIST);
//|         }
            }
        }
//|     }
    }
//|
//|     if (error != nullptr && !ret)
//|     {
    if error.is_some() && !ret {
//|         if (!local_error)
//|         {
        if !local_error.operator_bool() {
//|             local_error.set_from_errno(errno);
            local_error.set_from_errno(shim::errno());
//|         }
        }
//|
//|         *error = std::move(local_error);
        *error.as_deref_mut().unwrap() = local_error;
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| bool tr_sys_dir_create_temp(char* path_template, tr_error* error)
//| {
// [deviation: file_posix.109]
pub fn tr_sys_dir_create_temp(path_template: &mut [u8], mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(path_template != nullptr);
//|
//| #ifdef HAVE_MKDTEMP
// [no-equivalent: preprocessor directive]
//|
//|     bool const ret = mkdtemp(path_template) != nullptr;
    let ret: bool = create_from_template(path_template, |p| std::fs::DirBuilder::new().mode(0o700).create(p)).is_ok();
//|
//| #else
// [no-equivalent-block: inactive configuration (HAVE_MKDTEMP)]
//|
//|     bool const ret = mktemp(path_template) != nullptr && mkdir(path_template, 0700) != -1;
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     if (error != nullptr && !ret)
//|     {
    if error.is_some() && !ret {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return ret;
    return ret;
//| }
}
//|
//| tr_sys_dir_t tr_sys_dir_open(std::string_view path, tr_error* error)
//| {
pub fn tr_sys_dir_open(path: &[u8], mut error: Option<&mut tr_error>) -> tr_sys_dir_t {
//|     if (auto* const ret = opendir(tr_pathbuf{ path }); ret != nullptr)
//|     {
    {
        match std::fs::read_dir(bytes_path(path)) {
            Ok(entries) => {
//|         return (tr_sys_dir_t)ret;
                return Box::into_raw(Box::new(DirHandle { entries, dots: 0, current: CString::default() })) as tr_sys_dir_t;
//|     }
            }
            Err(e) => { os_errno(&e); }
        }
    }
//|
//|     if (error != nullptr)
//|     {
    if error.is_some() {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return TR_BAD_SYS_DIR;
    return TR_BAD_SYS_DIR;
//| }
}
//|
//| char const* tr_sys_dir_read_name(tr_sys_dir_t handle, tr_error* error)
//| {
// [deviation: file_posix.109]
pub fn tr_sys_dir_read_name<'a>(handle: &'a mut tr_sys_dir_t, mut error: Option<&mut tr_error>) -> Option<&'a std::ffi::CStr> {
//|     TR_ASSERT(handle != TR_BAD_SYS_DIR);
    TR_ASSERT!(*handle != TR_BAD_SYS_DIR);
//|
//|     errno = 0;
    shim::set_errno(0);
//|
//|     if (auto const* const entry = readdir(static_cast<DIR*>(handle)); entry != nullptr)
//|     {
    {
        // SAFETY: handle came from tr_sys_dir_open() (a leaked Box<DirHandle>) and is not closed yet; the &'a mut borrow of the handle variable forbids closing it, or reading the next name, while the returned name lives.
        let dir: &'a mut DirHandle = unsafe { &mut *(*handle as *mut DirHandle) };
        // readdir returns "." and ".."; std's read_dir omits them, so they come first
        // [deviation: file_posix.110]
        let next: Option<CString> = if dir.dots < 2 {
            dir.dots += 1;
            Some(if dir.dots == 1 { c".".to_owned() } else { c"..".to_owned() })
        } else {
            match dir.entries.next() {
                Some(Ok(entry)) => Some(CString::new(entry.file_name().as_bytes()).unwrap_or_default()),
                Some(Err(e)) => { os_errno(&e); None }
                None => None,
            }
        };
        if let Some(name) = next {
//|         return entry->d_name;
            // [deviation: file_posix.102]
            dir.current = name;
            return Some(dir.current.as_c_str());
//|     }
        }
    }
//|
//|     if (error != nullptr && errno != 0)
//|     {
    if error.is_some() && shim::errno() != 0 {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return {};
    return None;
//| }
}
//|
//| bool tr_sys_dir_close(tr_sys_dir_t handle, tr_error* error)
//| {
pub fn tr_sys_dir_close(handle: tr_sys_dir_t, mut error: Option<&mut tr_error>) -> bool {
//|     TR_ASSERT(handle != TR_BAD_SYS_DIR);
    TR_ASSERT!(handle != TR_BAD_SYS_DIR);
//|
//|     if (auto const ret = closedir(static_cast<DIR*>(handle)) != -1; ret)
//|     {
    {
        // SAFETY: handle came from tr_sys_dir_open() (a leaked Box<DirHandle>) and, as with closedir(3), is closed exactly once and not used afterwards.
        drop(unsafe { Box::from_raw(handle as *mut DirHandle) });
        // [deviation: file_posix.113]
        let ret: bool = true;
        if ret {
//|         return ret;
            return ret;
//|     }
        }
    }
//|
//|     if (error != nullptr)
//|     {
    if error.is_some() {
//|         error->set_from_errno(errno);
        set_error_from_errno(&mut error, shim::errno());
//|     }
    }
//|
//|     return {};
    return false;
//| }
}

// P6 U-C: not translated. Pure predicate for the user-space copy fallback of tr_sys_path_copy.
// [p6-fix: UB-file_posix-002]
fn p6_copy_fallback_errno(errno_cpy: i32) -> bool {
    errno_cpy == 0 || errno_cpy == libc::EXDEV || errno_cpy == libc::EINVAL || errno_cpy == libc::ENOSYS || errno_cpy == libc::EOPNOTSUPP || errno_cpy == libc::EPERM
}

// P6 U-C: regression tests for UB-file_posix-001 and UB-file_posix-002. Not translated.
#[cfg(test)]
mod p6_uc_tests {
    use super::*;
    use std::ffi::CString;

    // UB-file_posix-002: ENOSYS / EOPNOTSUPP / EPERM from copy_file_range (old kernels, NFS, seccomp) must
    // fall back to the user-space copy, like EXDEV and EINVAL; genuine I/O errors must not.
    #[test]
    fn uc_copy_fallback_errno_predicate() {
        for e in [0, libc::EXDEV, libc::EINVAL, libc::ENOSYS, libc::EOPNOTSUPP, libc::EPERM] {
            assert!(p6_copy_fallback_errno(e), "errno {e} must fall back to the user-space copy");
        }
        for e in [libc::EIO, libc::ENOSPC, libc::EACCES] {
            assert!(!p6_copy_fallback_errno(e), "errno {e} must not fall back");
        }
    }

    // UB-file_posix-001: copy_file_range to a non-regular destination (/dev/null) fails with EINVAL, which is not
    // EXDEV, so the error is recorded; the user-space fallback then succeeds. A successful copy must leave the
    // error empty.
    #[test]
    fn uc_copy_fallback_success_leaves_no_error() {
        let dir = std::env::temp_dir().join(format!("p6-uc-copy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("src.bin");
        std::fs::write(&src, vec![0x5au8; 100_000]).unwrap();
        let src_c = CString::new(src.to_str().unwrap()).unwrap();
        let dst_c = CString::new("/dev/null").unwrap();
        let mut error = tr_error::new();
        let ok = tr_sys_path_copy(src_c.as_ptr(), dst_c.as_ptr(), Some(&mut error));
        std::fs::remove_dir_all(&dir).ok();
        assert!(ok, "copy to /dev/null failed: {}", String::from_utf8_lossy(error.message()));
        assert!(!error.operator_bool(), "stale error after a successful copy: {} ({})", String::from_utf8_lossy(error.message()), error.code());
    }
}
