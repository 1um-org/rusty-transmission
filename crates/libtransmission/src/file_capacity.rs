use crate::*;
use std::ffi::{c_char, c_void};
//@ upstream: libtransmission/file-capacity.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <cerrno>
use libc;
use libc::quotactl;
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdio> // FILE
// [no-equivalent: already imported]
//| #include <optional>
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//| #include <unistd.h> /* getuid() */
// [no-equivalent: already imported]
//| #include <sys/types.h> /* types needed by quota.h */
// [no-equivalent: already imported]
//| #if defined(__FreeBSD__) || defined(__OpenBSD__)
// [no-equivalent-block: out-of-scope platform]
//| #include <ufs/ufs/quota.h> /* quotactl() */
//| #elif defined(__DragonFly__)
// [no-equivalent-block: out-of-scope platform]
//| #include <vfs/ufs/quota.h> /* quotactl */
//| #elif defined(__NetBSD__)
// [no-equivalent-block: out-of-scope platform]
//| #include <sys/param.h>
//| #ifndef statfs
//| #define statfs statvfs
//| #endif
//| #elif defined(__sun)
// [no-equivalent-block: out-of-scope platform]
//| #include <sys/fs/ufs_quota.h> /* quotactl */
//| #else
// [no-equivalent: preprocessor directive]
//| #include <sys/quota.h> /* quotactl() */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//| #if !defined(btodb) && defined(QIF_DQBLKSIZE_BITS)
// [no-equivalent: preprocessor directive]
//| #define btodb(num) ((num) >> QIF_DQBLKSIZE_BITS)
macro_rules! btodb {
    ($num:expr) => {
        (($num) >> crate::shim::sys::QIF_DQBLKSIZE_BITS)
    };
}
//| #endif
// [no-equivalent: preprocessor directive]
//| #ifdef HAVE_GETMNTENT
// [no-equivalent: preprocessor directive]
//| #ifdef __sun
// [no-equivalent-block: out-of-scope platform]
//| #include <fcntl.h>
//| #include <stdio.h>
//| #include <sys/mntent.h>
//| #include <sys/mnttab.h>
//| #define _PATH_MOUNTED MNTTAB
//| #else
// [no-equivalent: preprocessor directive]
//| #include <mntent.h>
// [no-equivalent: already imported]
//| #include <paths.h> /* _PATH_MOUNTED */
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//| #else /* BSD derived systems */
// [no-equivalent-block: out-of-scope platform]
//| #include <sys/param.h>
//| #include <sys/ucred.h>
//| #include <sys/mount.h>
//| #endif
// [no-equivalent: preprocessor directive]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//| #ifndef HAVE_SYS_STATVFS_H
//| #define HAVE_SYS_STATVFS_H
//| #endif
//| #ifndef HAVE_STATVFS
//| #define HAVE_STATVFS
//| #endif
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef HAVE_SYS_STATVFS_H
// [no-equivalent: preprocessor directive]
//| #include <sys/statvfs.h>
// [no-equivalent: already imported]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef HAVE_XFS_XFS_H
// [no-equivalent-block: inactive configuration (HAVE_XFS_XFS_H)]
//| #define HAVE_XQM
//| #include <xfs/xqm.h>
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #include "libtransmission/error.h"
use crate::error::*;
//| #include "libtransmission/file.h"
use crate::file::*;
//| #include "libtransmission/tr-macros.h"
use crate::tr_macros::*;
//| #include "libtransmission/utils.h" // tr_win32_utf8_to_native
use crate::utils::*;
//|
//| namespace
//| {
// [no-equivalent: anonymous namespace; items are private]
//| struct tr_device_info
//| {
//|     std::string path;
// [no-equivalent: field; see struct tr_device_info below]
//|     std::string device;
// [no-equivalent: field; see struct tr_device_info below]
//|     std::string fstype;
// [no-equivalent: field; see struct tr_device_info below]
//| };
#[repr(C)]
#[derive(Clone, Debug)]
struct tr_device_info {
    pub path: Vec<u8>,
    pub device: Vec<u8>,
    pub fstype: Vec<u8>,
}
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|
//| [[nodiscard]] char const* getdev(std::string_view path)
//| {
fn getdev(path: &[u8]) -> *const c_char {
//| #ifdef HAVE_GETMNTENT
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __sun
// [no-equivalent-block: out-of-scope platform]
//|
//|     FILE* const fp = fopen(_PATH_MOUNTED, "r");
//|     if (fp == nullptr)
//|     {
//|         return nullptr;
//|     }
//|
//|     struct mnttab mnt;
//|     while (getmntent(fp, &mnt) != -1)
//|     {
//|         if (mnt.mnt_mountp != nullptr && path == mnt.mnt_mountp)
//|         {
//|             break;
//|         }
//|     }
//|
//|     fclose(fp);
//|     return mnt.mnt_special;
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     FILE* const fp = setmntent(_PATH_MOUNTED, "r");
// SAFETY: the path and mode arguments are NUL-terminated literals.
let fp: *mut libc::FILE = unsafe { libc::setmntent(crate::shim::sys::_PATH_MOUNTED, c"r".as_ptr()) };
//|     if (fp == nullptr)
//|     {
if fp.is_null() {
//|         return nullptr;
return std::ptr::null();
//|     }
}
//|
//|     struct mntent const* mnt = nullptr;
let mut mnt: *const libc::mntent = std::ptr::null();
//|     while ((mnt = getmntent(fp)) != nullptr)
//|     {
while {
// SAFETY: fp is the live stream opened by setmntent above.
mnt = unsafe { libc::getmntent(fp) } as *const libc::mntent;
!mnt.is_null()
} {
//|         if (mnt->mnt_dir != nullptr && path == mnt->mnt_dir)
//|         {
// SAFETY: mnt is non-null here and points at a live entry of the stream's buffer, as upstream.
if unsafe { !(*mnt).mnt_dir.is_null() && path == crate::shim::cstr_to_sv((*mnt).mnt_dir) } {
//|             break;
break;
//|         }
}
//|     }
}
//|
//|     endmntent(fp);
// SAFETY: fp is the live stream opened by setmntent above.
unsafe { libc::endmntent(fp) };
//|     return mnt != nullptr ? mnt->mnt_fsname : nullptr;
// SAFETY: mnt is checked for null before it is dereferenced.
return if !mnt.is_null() { unsafe { (*mnt).mnt_fsname as *const c_char } } else { std::ptr::null() };
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #else /* BSD derived systems */
// [no-equivalent-block: out-of-scope platform]
//|
//|     struct statfs* mnt = nullptr;
//|     int const n = getmntinfo(&mnt, MNT_WAIT);
//|     if (n == 0)
//|     {
//|         return nullptr;
//|     }
//|
//|     for (int i = 0; i < n; i++)
//|     {
//|         if (path == mnt[i].f_mntonname)
//|         {
//|             return mnt[i].f_mntfromname;
//|         }
//|     }
//|
//|     return nullptr;
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| [[nodiscard]] char const* getfstype(std::string_view device)
//| {
fn getfstype(device: &[u8]) -> *const c_char {
//| #ifdef HAVE_GETMNTENT
// [no-equivalent: preprocessor directive]
//|
//| #ifdef __sun
// [no-equivalent-block: out-of-scope platform]
//|
//|     FILE* const fp = fopen(_PATH_MOUNTED, "r");
//|     if (fp == nullptr)
//|     {
//|         return nullptr;
//|     }
//|
//|     struct mnttab mnt;
//|     while (getmntent(fp, &mnt) != -1)
//|     {
//|         if (device == mnt.mnt_mountp)
//|         {
//|             break;
//|         }
//|     }
//|
//|     fclose(fp);
//|     return mnt.mnt_fstype;
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//|     FILE* const fp = setmntent(_PATH_MOUNTED, "r");
// SAFETY: the path and mode arguments are NUL-terminated literals.
let fp: *mut libc::FILE = unsafe { libc::setmntent(crate::shim::sys::_PATH_MOUNTED, c"r".as_ptr()) };
//|     if (fp == nullptr)
//|     {
if fp.is_null() {
//|         return nullptr;
return std::ptr::null();
//|     }
}
//|
//|     struct mntent const* mnt = nullptr;
let mut mnt: *const libc::mntent = std::ptr::null();
//|     while ((mnt = getmntent(fp)) != nullptr)
//|     {
while {
// SAFETY: fp is the live stream opened by setmntent above.
mnt = unsafe { libc::getmntent(fp) } as *const libc::mntent;
!mnt.is_null()
} {
//|         if (device == mnt->mnt_fsname)
//|         {
// SAFETY: mnt is non-null here and points at a live entry of the stream's buffer, as upstream.
if unsafe { device == crate::shim::cstr_to_sv((*mnt).mnt_fsname) } {
//|             break;
break;
//|         }
}
//|     }
}
//|
//|     endmntent(fp);
// SAFETY: fp is the live stream opened by setmntent above.
unsafe { libc::endmntent(fp) };
//|     return mnt != nullptr ? mnt->mnt_type : nullptr;
// SAFETY: mnt is checked for null before it is dereferenced.
return if !mnt.is_null() { unsafe { (*mnt).mnt_type as *const c_char } } else { std::ptr::null() };
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #else /* BSD derived systems */
// [no-equivalent-block: out-of-scope platform]
//|
//|     struct statfs* mnt = nullptr;
//|     int const n = getmntinfo(&mnt, MNT_WAIT);
//|     if (n == 0)
//|     {
//|         return nullptr;
//|     }
//|
//|     for (int i = 0; i < n; i++)
//|     {
//|         if (device == mnt[i].f_mntfromname)
//|         {
//|             return mnt[i].f_fstypename;
//|         }
//|     }
//|
//|     return nullptr;
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| std::string getblkdev(std::string_view path)
//| {
fn getblkdev(mut path: &[u8]) -> Vec<u8> {
//|     for (;;)
//|     {
loop {
//|         if (auto const* const device = getdev(path); device != nullptr)
//|         {
{
let device = getdev(path);
if !device.is_null() {
//|             return device;
// SAFETY: device is non-null and NUL-terminated, as returned by getdev.
return unsafe { crate::shim::cstr_to_sv(device) }.to_vec();
//|         }
} }
//|
//|         auto const pos = path.rfind('/');
let pos = path.iter().rposition(|c| *c == b'/').unwrap_or(usize::MAX);
//|         if (pos == std::string_view::npos)
//|         {
if pos == usize::MAX {
//|             return {};
return Vec::new();
//|         }
}
//|
//|         path = path.substr(0, pos);
path = &path[..std::cmp::min(pos, path.len())];
//|     }
}
//| }
}
//|
//| #if defined(__NetBSD__) && __NetBSD_Version__ >= 600000000
// [no-equivalent-block: out-of-scope platform]
//|
//| extern "C"
//| {
//| #include <quota.h>
//| }
//|
//| [[nodiscard]] tr_sys_path_capacity getquota(char const* device)
//| {
//|     struct quotahandle* qh;
//|     struct quotakey qk;
//|     struct quotaval qv;
//|     struct tr_sys_path_capacity disk_space = { -1, -1 };
//|
//|     qh = quota_open(device);
//|
//|     if (qh == nullptr)
//|     {
//|         return disk_space;
//|     }
//|
//|     qk.qk_idtype = QUOTA_IDTYPE_USER;
//|     qk.qk_id = getuid();
//|     qk.qk_objtype = QUOTA_OBJTYPE_BLOCKS;
//|
//|     if (quota_get(qh, &qk, &qv) == -1)
//|     {
//|         quota_close(qh);
//|         return disk_space;
//|     }
//|
//|     int64_t limit;
//|     if (qv.qv_softlimit > 0)
//|     {
//|         limit = qv.qv_softlimit;
//|     }
//|     else if (qv.qv_hardlimit > 0)
//|     {
//|         limit = qv.qv_hardlimit;
//|     }
//|     else
//|     {
//|         quota_close(qh);
//|         return disk_space;
//|     }
//|
//|     int64_t const spaceused = qv.qv_usage;
//|     quota_close(qh);
//|
//|     int64_t const freespace = limit - spaceused;
//|     disk_space.free = freespace < 0 ? 0 : freespace;
//|     disk_space.total = limit;
//|     return disk_space;
//| }
//|
//| #else
// [no-equivalent: preprocessor directive]
//|
//| [[nodiscard]] tr_sys_path_capacity getquota(char const* device)
//| {
fn getquota(device: *const c_char) -> tr_sys_path_capacity {
//| #if defined(__DragonFly__)
// [no-equivalent-block: out-of-scope platform]
//|     struct ufs_dqblk dq = {};
//| #else
// [no-equivalent: preprocessor directive]
//|     struct dqblk dq = {};
// SAFETY: an all-zero dqblk is the value-initialised C struct.
let mut dq: libc::dqblk = unsafe { std::mem::zeroed() };
//| #endif
// [no-equivalent: preprocessor directive]
//|     auto disk_space = tr_sys_path_capacity{ -1, -1 };
let mut disk_space = tr_sys_path_capacity { free: -1, total: -1 };
//|
//| #if defined(__FreeBSD__) || defined(__OpenBSD__) || defined(__DragonFly__) || defined(__APPLE__)
// [no-equivalent-block: out-of-scope platform]
//|     if (quotactl(device, QCMD(Q_GETQUOTA, USRQUOTA), getuid(), (caddr_t)&dq) != 0)
//|     {
//|         return disk_space;
//|     }
//| #elif defined(__sun)
// [no-equivalent-block: out-of-scope platform]
//|     struct quotctl op;
//|     int fd = open(device, O_RDONLY);
//|
//|     if (fd < 0)
//|     {
//|         return disk_space;
//|     }
//|
//|     op.op = Q_GETQUOTA;
//|     op.uid = getuid();
//|     op.addr = (caddr_t)&dq;
//|
//|     if (ioctl(fd, Q_QUOTACTL, &op) != 0)
//|     {
//|         close(fd);
//|         return disk_space;
//|     }
//|
//|     close(fd);
//| #else
// [no-equivalent: preprocessor directive]
//|     if (quotactl(QCMD(Q_GETQUOTA, USRQUOTA), device, getuid(), reinterpret_cast<caddr_t>(&dq)) != 0)
//|     {
// SAFETY: device is a NUL-terminated string, and dq is a live dqblk for the duration of the call.
if unsafe {
    quotactl(crate::shim::sys::QCMD(libc::Q_GETQUOTA, libc::USRQUOTA), device, libc::getuid() as i32, &mut dq as *mut libc::dqblk as *mut c_char)
} != 0 {
//|         return disk_space;
return disk_space;
//|     }
}
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     int64_t limit = 0;
let mut limit: i64 = 0;
//|     if (dq.dqb_bsoftlimit > 0)
//|     {
if dq.dqb_bsoftlimit > 0 {
//|         /* Use soft limit first */
//|         limit = dq.dqb_bsoftlimit;
limit = dq.dqb_bsoftlimit as i64;
//|     }
//|     else if (dq.dqb_bhardlimit > 0)
//|     {
} else if dq.dqb_bhardlimit > 0 {
//|         limit = dq.dqb_bhardlimit;
limit = dq.dqb_bhardlimit as i64;
//|     }
//|     else
//|     {
} else {
//|         /* No quota enabled for this user */
//|         return disk_space;
return disk_space;
//|     }
}
//|
//| #if defined(__FreeBSD__) || defined(__OpenBSD__) || defined(__DragonFly__)
// [no-equivalent-block: out-of-scope platform]
//|     int64_t const spaceused = (int64_t)dq.dqb_curblocks >> 1;
//| #elif defined(__APPLE__)
// [no-equivalent-block: out-of-scope platform]
//|     int64_t const spaceused = (int64_t)dq.dqb_curbytes;
//| #elif defined(__UCLIBC__) && !TR_UCLIBC_CHECK_VERSION(1, 0, 18)
// [no-equivalent-block: out-of-scope platform]
//|     int64_t const spaceused = (int64_t)btodb(dq.dqb_curblocks);
//| #elif defined(__sun) || (defined(_LINUX_QUOTA_VERSION) && _LINUX_QUOTA_VERSION < 2)
// [no-equivalent-block: out-of-scope platform]
//|     int64_t const spaceused = (int64_t)dq.dqb_curblocks >> 1;
//| #else
// [no-equivalent: preprocessor directive]
//|     int64_t const spaceused = btodb(dq.dqb_curspace);
let spaceused: i64 = btodb!(dq.dqb_curspace) as i64;
//| #endif
// [no-equivalent: preprocessor directive]
//|
//|     int64_t const freespace = limit - spaceused;
let freespace: i64 = limit - spaceused;
//|
//| #ifdef __APPLE__
// [no-equivalent-block: out-of-scope platform]
//|     disk_space.free = std::max(int64_t{ 0 }, freespace);
//|     disk_space.total = std::max(int64_t{ 0 }, limit);
//|     return disk_space;
//| #else
// [no-equivalent: preprocessor directive]
//|     disk_space.free = std::max(int64_t{ 0 }, freespace * 1024);
disk_space.free = std::cmp::max(0, freespace * 1024);
//|     disk_space.total = std::max(int64_t{ 0 }, limit * 1024);
disk_space.total = std::cmp::max(0, limit * 1024);
//|     return disk_space;
return disk_space;
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #ifdef HAVE_XQM
// [no-equivalent-block: inactive configuration (HAVE_XQM)]
//|
//| [[nodiscard]] tr_sys_path_capacity getxfsquota(char const* device)
//| {
//|     struct tr_sys_path_capacity disk_space = { -1, -1 };
//|     struct fs_disk_quota dq;
//|
//|     if (quotactl(QCMD(Q_XGETQUOTA, USRQUOTA), device, getuid(), (caddr_t)&dq) == 0)
//|     {
//|         int64_t limit = 0;
//|         if (dq.d_blk_softlimit > 0)
//|         {
//|             /* Use soft limit first */
//|             limit = dq.d_blk_softlimit >> 1;
//|         }
//|         else if (dq.d_blk_hardlimit > 0)
//|         {
//|             limit = dq.d_blk_hardlimit >> 1;
//|         }
//|         else
//|         {
//|             /* No quota enabled for this user */
//|             return disk_space;
//|         }
//|
//|         int64_t freespace = limit - (dq.d_bcount >> 1);
//|         freespace = freespace < 0 ? 0 : (freespace * 1024);
//|         limit = limit * 1024;
//|         disk_space.free = freespace;
//|         disk_space.total = limit;
//|         return disk_space;
//|     }
//|
//|     /* something went wrong */
//|     return disk_space;
//| }
//|
//| #endif /* HAVE_XQM */
// [no-equivalent: preprocessor directive]
//|
//| #endif /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|
//| [[nodiscard]] tr_sys_path_capacity get_quota_space([[maybe_unused]] tr_device_info const& info)
//| {
fn get_quota_space(info: &tr_device_info) -> tr_sys_path_capacity {
//|     struct tr_sys_path_capacity ret = { -1, -1 };
let mut ret = tr_sys_path_capacity { free: -1, total: -1 };
//|
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|
//|     if (tr_strlower(info.fstype) == "xfs")
//|     {
if tr_strlower(&info.fstype) == b"xfs" {
//| #ifdef HAVE_XQM
// [no-equivalent-block: inactive configuration (HAVE_XQM)]
//|         ret = getxfsquota(info.device.c_str());
//| #endif
// [no-equivalent: preprocessor directive]
//|     }
//|     else
//|     {
} else {
//|         ret = getquota(info.device.c_str());
ret = getquota(crate::shim::c_str(&info.device).as_ptr());
//|     }
}
//|
//| #endif /* _WIN32 */
// [no-equivalent: preprocessor directive]
//|
//|     return ret;
return ret;
//| }
}
//|
//| [[nodiscard]] tr_sys_path_capacity getDiskSpace(char const* path)
//| {
fn getDiskSpace(path: *const c_char) -> tr_sys_path_capacity {
//| #ifdef _WIN32
// [no-equivalent-block: out-of-scope platform]
//|
//|     struct tr_sys_path_capacity ret = { -1, -1 };
//|
//|     if (auto const wide_path = tr_win32_utf8_to_native(path); !std::empty(wide_path))
//|     {
//|         ULARGE_INTEGER free_bytes_available;
//|         ULARGE_INTEGER total_bytes_available;
//|
//|         if (GetDiskFreeSpaceExW(wide_path.c_str(), &free_bytes_available, &total_bytes_available, nullptr) != 0)
//|         {
//|             ret.free = free_bytes_available.QuadPart;
//|             ret.total = total_bytes_available.QuadPart;
//|         }
//|     }
//|
//|     return ret;
//|
//| #elif defined(HAVE_STATVFS)
// [no-equivalent: preprocessor directive]
//|
//|     struct statvfs buf = {};
// SAFETY: an all-zero statvfs is the value-initialised C struct.
let mut buf: libc::statvfs = unsafe { std::mem::zeroed() };
//|     return statvfs(path, &buf) != 0 ? (struct tr_sys_path_capacity){ -1, -1 } :
//|                                       (struct tr_sys_path_capacity){ (int64_t)buf.f_bavail * (int64_t)buf.f_frsize,
//|                                                                      (int64_t)buf.f_blocks * (int64_t)buf.f_frsize };
// SAFETY: path is a NUL-terminated string and buf is a live statvfs.
return if unsafe { libc::statvfs(path, &mut buf) } != 0 {
    tr_sys_path_capacity { free: -1, total: -1 }
} else {
    tr_sys_path_capacity {
        free: buf.f_bavail as i64 * buf.f_frsize as i64,
        total: buf.f_blocks as i64 * buf.f_frsize as i64,
    }
};
//|
//| #else
// [no-equivalent-block: inactive configuration (HAVE_STATVFS)]
//|
//| #warning FIXME: not implemented
//|
//|     return { -1, -1 };
//|
//| #endif
// [no-equivalent: preprocessor directive]
//| }
}
//|
//| tr_device_info tr_device_info_create(std::string_view path)
//| {
fn tr_device_info_create(path: &[u8]) -> tr_device_info {
//|     auto out = tr_device_info{};
let mut out = tr_device_info { path: Vec::new(), device: Vec::new(), fstype: Vec::new() };
//|     out.path = path;
out.path = path.to_vec();
//| #ifndef _WIN32
// [no-equivalent: preprocessor directive]
//|     out.device = getblkdev(out.path);
out.device = getblkdev(&out.path);
//|     auto const* const fstype = getfstype(out.path);
let fstype = getfstype(&out.path);
//|     out.fstype = fstype != nullptr ? fstype : "";
// SAFETY: fstype is non-null here and NUL-terminated, as returned by getfstype.
out.fstype = if !fstype.is_null() { unsafe { crate::shim::cstr_to_sv(fstype) }.to_vec() } else { Vec::new() };
//| #endif
// [no-equivalent: preprocessor directive]
//|     return out;
return out;
//| }
}
//|
//| tr_sys_path_capacity tr_device_info_get_disk_space(struct tr_device_info const& info)
//| {
fn tr_device_info_get_disk_space(info: &tr_device_info) -> tr_sys_path_capacity {
//|     if (std::empty(info.path))
//|     {
if info.path.is_empty() {
//|         errno = EINVAL;
crate::shim::set_errno(libc::EINVAL);
//|         return { -1, -1 };
return tr_sys_path_capacity { free: -1, total: -1 };
//|     }
}
//|
//|     auto space = get_quota_space(info);
let mut space = get_quota_space(info);
//|
//|     if (space.free < 0 || space.total < 0)
//|     {
if space.free < 0 || space.total < 0 {
//|         space = getDiskSpace(info.path.c_str());
space = getDiskSpace(crate::shim::c_str(&info.path).as_ptr());
//|     }
}
//|
//|     return space;
return space;
//| }
}
//|
//| } // namespace
// [no-equivalent: anonymous namespace; items are private]
//|
//| std::optional<tr_sys_path_capacity> tr_sys_path_get_capacity(std::string_view path, tr_error* error)
//| {
// [deviation: file_capacity.002]
pub fn tr_sys_path_get_capacity(path: &[u8]) -> Result<tr_sys_path_capacity, tr_error> {
//|     auto local_error = tr_error{};
let mut error = tr_error::new();
// [no-equivalent: error is the Err value of the Result; see file_capacity.002 (replaces file_capacity.001)]
//|     if (error == nullptr)
//|     {
//|         error = &local_error;
//|     }
// [no-equivalent: error is always present]
//|
//|     auto const info = tr_sys_path_get_info(path, 0, error);
let info = tr_sys_path_get_info(path, 0, Some(&mut error));
//|     if (!info)
//|     {
if info.is_none() {
//|         return {};
return Err(error);
//|     }
}
//|
//|     if (!info->isFolder())
//|     {
if !info.as_ref().unwrap().isFolder() {
//|         error->set_from_errno(ENOTDIR);
error.set_from_errno(libc::ENOTDIR);
//|         return {};
return Err(error);
//|     }
}
//|
//|     auto const device = tr_device_info_create(path);
let device = tr_device_info_create(path);
//|     auto capacity = tr_device_info_get_disk_space(device);
let mut capacity = tr_device_info_get_disk_space(&device);
//|     if (capacity.free < 0 || capacity.total < 0)
//|     {
if capacity.free < 0 || capacity.total < 0 {
//|         error->set_from_errno(EINVAL);
error.set_from_errno(libc::EINVAL);
//|         return {};
return Err(error);
//|     }
}
//|
//|     return capacity;
return Ok(capacity);
//| }
}

#[cfg(test)]
mod p6_u16_tests {
    use super::*;

    #[test]
    fn get_capacity_ok_on_existing_directory() {
        let dir = std::env::temp_dir();
        let capacity = tr_sys_path_get_capacity(dir.to_str().unwrap().as_bytes()).expect("capacity of the temp dir");
        assert!(capacity.free >= 0);
        assert!(capacity.total > 0);
        assert!(capacity.free <= capacity.total);
    }

    #[test]
    fn get_capacity_nonexistent_path_is_enoent() {
        let path = std::env::temp_dir().join("p6-u16-no-such-dir-xyz").join("sub");
        let error = tr_sys_path_get_capacity(path.to_str().unwrap().as_bytes()).expect_err("path does not exist");
        assert_eq!(error.code(), libc::ENOENT);
        assert!(!error.message().is_empty());
    }

    #[test]
    fn get_capacity_regular_file_is_enotdir() {
        let path = std::env::temp_dir().join(format!("p6-u16-capacity-file-{}", std::process::id()));
        std::fs::write(&path, b"x").unwrap();
        let result = tr_sys_path_get_capacity(path.to_str().unwrap().as_bytes());
        let _ = std::fs::remove_file(&path);
        assert_eq!(result.expect_err("not a folder").code(), libc::ENOTDIR);
    }
}
