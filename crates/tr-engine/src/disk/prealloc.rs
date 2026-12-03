//! File reservation and available storage capacity.

use std::fs::File;
use std::io;

use nix::sys::statvfs::fstatvfs;
use nix::unistd::ftruncate;

use super::ConfinedDir;
use super::inout::write_at_all;
use crate::error::EngineError;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Preallocation {
    #[default]
    None,
    Sparse,
    Full,
}

impl Preallocation {
    /// Reserves space for a new file according to the selected allocation policy.
    pub fn apply(self, file: &File, length: u64) -> io::Result<()> {
        if length == 0 || self == Self::None {
            return Ok(());
        }
        let length_i64 = i64::try_from(length)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        if self == Self::Sparse {
            return ftruncate(file, length_i64).map_err(io::Error::from);
        }

        #[cfg(target_os = "linux")]
        {
            use nix::errno::Errno;
            loop {
                match nix::fcntl::posix_fallocate(file, 0, length_i64) {
                    Ok(()) => return Ok(()),
                    Err(Errno::EINTR) => continue,
                    Err(Errno::EOPNOTSUPP | Errno::ENOSYS | Errno::EINVAL) => break,
                    Err(error) => return Err(error.into()),
                }
            }
        }
        extend_with_zeroes(file, length)
    }
}

#[cfg(test)]
mod tests;

const ZERO_CHUNK: usize = 256 * 1024;

fn extend_with_zeroes(file: &File, length: u64) -> io::Result<()> {
    let zeros = vec![0u8; ZERO_CHUNK];
    let mut offset = file.metadata()?.len();
    while offset < length {
        let count = (length - offset).min(zeros.len() as u64) as usize;
        let chunk = zeros.get(..count).ok_or(io::ErrorKind::InvalidData)?;
        write_at_all(file, chunk, offset)?;
        offset += count as u64;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskSpace {
    pub available_bytes: u64,
    pub total_bytes: u64,
}

/// Reports capacity available to the calling user on the directory's filesystem.
pub fn disk_space(dir: &ConfinedDir) -> Result<DiskSpace, EngineError> {
    let stat = fstatvfs(dir).map_err(super::confined_fs::io_error)?;
    let unit = stat.fragment_size();
    let filesystem = DiskSpace {
        available_bytes: blocks_to_bytes(stat.blocks_available(), unit),
        total_bytes: blocks_to_bytes(stat.blocks(), unit),
    };
    #[cfg(target_os = "linux")]
    if let Some(quota) = user_quota(dir) {
        return Ok(DiskSpace {
            available_bytes: filesystem.available_bytes.min(quota.available_bytes),
            total_bytes: filesystem.total_bytes.min(quota.total_bytes),
        });
    }
    Ok(filesystem)
}

fn blocks_to_bytes(blocks: impl Into<u64>, unit: impl Into<u64>) -> u64 {
    blocks.into().saturating_mul(unit.into())
}

#[cfg(target_os = "linux")]
fn user_quota(dir: &ConfinedDir) -> Option<DiskSpace> {
    use nix::sys::quota::{QuotaType, quotactl_get};
    use nix::sys::stat::{major, minor};
    use std::fs;

    let device = dir.dev().ok()?;
    let number = format!("{}:{}", major(device), minor(device));
    let mountinfo = fs::read("/proc/self/mountinfo").ok()?;
    let status = fs::read("/proc/self/status").ok()?;
    let uid = status
        .split(|&byte| byte == b'\n')
        .find_map(|line| line.strip_prefix(b"Uid:"))?
        .split(u8::is_ascii_whitespace)
        .find(|field| !field.is_empty())?;
    let uid = std::str::from_utf8(uid).ok()?.parse::<u32>().ok()? as nix::libc::c_int;
    for line in mountinfo.split(|&byte| byte == b'\n') {
        if let Some(source) = quota_source(line, number.as_bytes())
            && let Ok(quota) = quotactl_get(QuotaType::USRQUOTA, source.as_os_str(), uid)
        {
            let limit = quota
                .blocks_soft_limit()
                .filter(|&blocks| blocks > 0)
                .or_else(|| quota.blocks_hard_limit().filter(|&blocks| blocks > 0));
            if let (Some(limit), Some(used)) = (limit, quota.occupied_space()) {
                let total_bytes = limit.saturating_mul(1024);
                return Some(DiskSpace {
                    total_bytes,
                    available_bytes: total_bytes.saturating_sub(used),
                });
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn quota_source(line: &[u8], device: &[u8]) -> Option<std::ffi::OsString> {
    use std::os::unix::ffi::OsStringExt;

    let mut fields = line.split(|&byte| byte == b' ');
    (fields.nth(2)? == device).then_some(())?;
    fields.find(|field| *field == b"-")?;
    (fields.next()? != b"xfs").then_some(())?;
    let source = fields.next()?;
    source.starts_with(b"/").then_some(())?;

    let mut decoded = Vec::with_capacity(source.len());
    let mut bytes = source.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == b'\\' {
            let high = bytes.next()?.checked_sub(b'0')?;
            let middle = bytes.next()?.checked_sub(b'0')?;
            let low = bytes.next()?.checked_sub(b'0')?;
            (high <= 3 && middle <= 7 && low <= 7).then_some(())?;
            decoded.push(high * 64 + middle * 8 + low);
        } else {
            decoded.push(byte);
        }
    }
    Some(std::ffi::OsString::from_vec(decoded))
}
