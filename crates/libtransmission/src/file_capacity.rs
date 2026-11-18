use crate::*;
use std::ffi::{c_char, c_void};
//@ rewritten-from: libtransmission/file-capacity.cc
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
/// One line of `/proc/self/mounts`, with the octal escapes undone.
#[derive(Clone, Debug, PartialEq, Eq)]
struct MountEntry {
    device: Vec<u8>,
    dir: Vec<u8>,
    fstype: Vec<u8>,
}

fn to_i64_saturating(v: u64) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}

/// Undoes the `\NNN` octal escapes `/proc/self/mounts` uses for space, tab, newline and backslash.
fn unescape_mount_field(field: &str) -> Vec<u8> {
    let b = field.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 3 < b.len() && b[i + 1..i + 4].iter().all(|c| (b'0'..=b'7').contains(c)) {
            let v = (b[i + 1] - b'0') as u16 * 64 + (b[i + 2] - b'0') as u16 * 8 + (b[i + 3] - b'0') as u16;
            if v <= 255 {
                out.push(v as u8);
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

// [deviation: file_capacity.003] /proc/self/mounts parse replaces getmntent; fstype from the owning entry (BUG-37, DISKIO-B7, B8)
/// Parses the text of `/proc/self/mounts` (fsname, dir, type, options, ...). Malformed lines are skipped.
fn parse_mounts(text: &str) -> Vec<MountEntry> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.split_ascii_whitespace();
            let device = unescape_mount_field(fields.next()?);
            let dir = unescape_mount_field(fields.next()?);
            let fstype = unescape_mount_field(fields.next()?);
            Some(MountEntry { device, dir, fstype })
        })
        .collect()
}

/// The mount whose directory is `path`, else the nearest ancestor of `path` that is a mount directory.
/// The walk tries `path`, then each shorter prefix, and finally `/` (DISKIO-B8).
fn mount_for<'a>(mounts: &'a [MountEntry], path: &[u8]) -> Option<&'a MountEntry> {
    let mut candidate = path;
    loop {
        if let Some(entry) = mounts.iter().find(|m| m.dir == candidate) {
            return Some(entry);
        }
        if candidate == b"/".as_slice() {
            return None;
        }
        let pos = candidate.iter().rposition(|&c| c == b'/')?;
        candidate = if pos == 0 { b"/".as_slice() } else { &candidate[..pos] };
    }
}

/// Reads the mount table of the running process. A missing or unreadable table yields no entries.
fn read_mounts() -> Vec<MountEntry> {
    match std::fs::read("/proc/self/mounts") {
        Ok(bytes) => parse_mounts(&String::from_utf8_lossy(&bytes)),
        Err(_) => Vec::new(),
    }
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
/// Pure quota math. `soft` is used as the limit, or `hard` when there is no soft limit; `curspace` is in bytes.
// [deviation: file_capacity.004] saturating quota math on u64 inputs (BUG-37, DISKIO-B9)
/// All arithmetic saturates, so huge kernel values neither panic nor wrap negative (DISKIO-B9).
fn quota_capacity(soft: u64, hard: u64, curspace: u64) -> tr_sys_path_capacity {
    let limit = if soft > 0 {
        soft
    } else if hard > 0 {
        hard
    } else {
        return tr_sys_path_capacity { free: -1, total: -1 };
    };
    let limit = to_i64_saturating(limit);
    let used = to_i64_saturating(btodb!(curspace));
    tr_sys_path_capacity {
        free: limit.saturating_sub(used).saturating_mul(1024).max(0),
        total: limit.saturating_mul(1024).max(0),
    }
}

fn getquota(device: *const c_char) -> tr_sys_path_capacity {
    // SAFETY: an all-zero dqblk is the value-initialised C struct.
    let mut dq: libc::dqblk = unsafe { std::mem::zeroed() };
    // SAFETY: device is a NUL-terminated string, and dq is a live dqblk for the duration of the call.
    if unsafe {
        quotactl(crate::shim::sys::QCMD(libc::Q_GETQUOTA, libc::USRQUOTA), device, libc::getuid() as i32, &mut dq as *mut libc::dqblk as *mut c_char)
    } != 0 {
        return tr_sys_path_capacity { free: -1, total: -1 };
    }
    quota_capacity(dq.dqb_bsoftlimit, dq.dqb_bhardlimit, dq.dqb_curspace)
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
// SAFETY: an all-zero statvfs64 is the value-initialised C struct.
let mut buf: libc::statvfs64 = unsafe { std::mem::zeroed() };
//|     return statvfs(path, &buf) != 0 ? (struct tr_sys_path_capacity){ -1, -1 } :
//|                                       (struct tr_sys_path_capacity){ (int64_t)buf.f_bavail * (int64_t)buf.f_frsize,
//|                                                                      (int64_t)buf.f_blocks * (int64_t)buf.f_frsize };
// SAFETY: path is a NUL-terminated string and buf is a live statvfs64.
return if unsafe { libc::statvfs64(path, &mut buf) } != 0 {
    tr_sys_path_capacity { free: -1, total: -1 }
} else {
    tr_sys_path_capacity {
        free: to_i64_saturating((buf.f_bavail as u64).saturating_mul(buf.f_frsize as u64)),
        total: to_i64_saturating((buf.f_blocks as u64).saturating_mul(buf.f_frsize as u64)),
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
    let mut out = tr_device_info { path: path.to_vec(), device: Vec::new(), fstype: Vec::new() };
    if let Some(mount) = mount_for(&read_mounts(), path) {
        out.device = mount.device.clone();
        out.fstype = mount.fstype.clone();
    }
    out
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
        assert!(capacity.total >= 0);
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

#[cfg(test)]
mod bug37_mount_quota_tests {
    use super::*;

    const MOUNTS: &str = "/dev/sda1 / ext4 rw,relatime 0 0\n\
        /dev/sdb1 /home ext4 rw 0 0\n\
        //server/share /mnt/my\\040disk cifs rw 0 0\n\
        tmpfs /tmp\\011x tmpfs rw 0 0\n\
        malformed\n";

    #[test]
    fn mount_for_exact_dir_with_unescaped_space() {
        let mounts = parse_mounts(MOUNTS);
        let entry = mount_for(&mounts, b"/mnt/my disk/sub").expect("mount found");
        assert_eq!(entry.device, b"//server/share");
        assert_eq!(entry.fstype, b"cifs");
        assert_eq!(entry.dir, b"/mnt/my disk");
    }

    #[test]
    fn mount_for_unescapes_tab_and_backslash() {
        assert_eq!(unescape_mount_field("a\\011b\\134c"), b"a\tb\\c".to_vec());
        // Not an octal escape: kept literally.
        assert_eq!(unescape_mount_field("a\\9bc\\777"), b"a\\9bc\\777".to_vec());
    }

    #[test]
    fn mount_for_picks_longest_ancestor() {
        let mounts = parse_mounts(MOUNTS);
        assert_eq!(mount_for(&mounts, b"/home/user/x").unwrap().device, b"/dev/sdb1");
        assert_eq!(mount_for(&mounts, b"/var/log").unwrap().device, b"/dev/sda1");
    }

    /// DISKIO-B8: a path on the root filesystem must reach the `/` probe.
    #[test]
    fn mount_for_probes_root_mount() {
        let mounts = parse_mounts("/dev/root / ext4 rw 0 0\n");
        let entry = mount_for(&mounts, b"/nonexistent/x").expect("root mount found");
        assert_eq!(entry.device, b"/dev/root");
        assert!(mount_for(&parse_mounts("/dev/sdb1 /home ext4 rw 0 0\n"), b"/nonexistent").is_none());
        assert!(mount_for(&mounts, b"relative/path").is_none());
    }

    /// DISKIO-B9: kernel quota values at the extremes must neither panic nor go negative.
    #[test]
    fn quota_capacity_saturates() {
        let c = quota_capacity(u64::MAX, u64::MAX, u64::MAX);
        assert_eq!(c.total, i64::MAX);
        assert_eq!(c.free, i64::MAX);
        let c = quota_capacity(u64::MAX, 0, 0);
        assert_eq!(c.total, i64::MAX);
        assert_eq!(c.free, i64::MAX);
        let c = quota_capacity(0, 1000, 0);
        assert_eq!(c.total, 1000 * 1024);
        assert_eq!(c.free, 1000 * 1024);
        let c = quota_capacity(0, 0, 0);
        assert_eq!((c.free, c.total), (-1, -1));
    }

    #[test]
    fn get_capacity_eight_threads_match_single_thread() {
        let base = std::env::temp_dir().join(format!("bug37-capacity-{}", std::process::id()));
        let dirs: Vec<std::path::PathBuf> = (0..8).map(|i| base.join(format!("t{i}"))).collect();
        for d in &dirs {
            std::fs::create_dir_all(d).unwrap();
        }
        let expected: Vec<tr_sys_path_capacity> = dirs
            .iter()
            .map(|d| tr_sys_path_get_capacity(d.to_str().unwrap().as_bytes()).expect("single-thread capacity"))
            .collect();
        let handles: Vec<_> = dirs
            .iter()
            .cloned()
            .map(|d| {
                std::thread::spawn(move || {
                    (0..20)
                        .map(|_| tr_sys_path_get_capacity(d.to_str().unwrap().as_bytes()).expect("threaded capacity"))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for (h, exp) in handles.into_iter().zip(expected.iter()) {
            for got in h.join().expect("thread panicked") {
                // Total is stable; free space may move under concurrent writers, so only its sign is checked.
                assert_eq!(got.total, exp.total);
                assert!(got.free >= 0);
            }
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}
