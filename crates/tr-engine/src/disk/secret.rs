//! A small persisted secret in the config folder.

use std::fs::File;
use std::io;

use nix::fcntl::OFlag;
use nix::sys::stat::{SFlag, fstat};

use super::ConfinedDir;
use super::confined_fs::{io_error, optional, read_existing};
use super::lock::write_state_atomic;
use super::lock_recover::private_mode;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

/// Reads the 32-byte secret `name`, creating it (mode 0600) when missing or the wrong length.
/// Symlinks, hard links and non-regular files are refused and left in place. A readable
/// secret with group or other access is tightened to 0600, or refused when that fails.
pub(crate) fn read_or_create_secret(
    dir: &ConfinedDir,
    name: &str,
    fill: impl FnOnce(&mut [u8]) -> io::Result<()>,
) -> Result<[u8; 32], EngineError> {
    read_or_create(dir, name, private_mode, fill)
}

fn read_or_create(
    dir: &ConfinedDir,
    name: &str,
    restrict: impl FnOnce(&File) -> nix::Result<()>,
    fill: impl FnOnce(&mut [u8]) -> io::Result<()>,
) -> Result<[u8; 32], EngineError> {
    // Check the entry before opening it: opening a FIFO would block the boot.
    if let Some(stat) = optional(dir.stat_entry(name, false))? {
        let kind = SFlag::from_bits_truncate(stat.st_mode) & SFlag::S_IFMT;
        if kind != SFlag::S_IFREG || stat.st_nlink > 1 {
            return Err(EngineError::PathEscape(name.into()));
        }
        let flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK;
        if let Some((file, bytes)) = read_existing(dir, name, PrivacyProfile::VpnStrict, flags)? {
            if let Ok(secret) = <[u8; 32]>::try_from(bytes.as_slice()) {
                if fstat(&file).map_err(io_error)?.st_mode & 0o077 != 0 {
                    restrict(&file).map_err(io_error)?;
                }
                return Ok(secret);
            }
            log::warn!("{name} has the wrong length; creating a new one");
        }
    }
    let mut secret = [0; 32];
    fill(&mut secret)?;
    write_state_atomic(dir, name, &secret, true)?;
    Ok(secret)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::Path;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn read(dir: &ConfinedDir, byte: u8) -> Result<[u8; 32], EngineError> {
        read_or_create_secret(dir, "s", |out| {
            out.fill(byte);
            Ok(())
        })
    }

    fn mode(path: &Path) -> io::Result<u32> {
        Ok(std::fs::metadata(path)?.permissions().mode() & 0o777)
    }

    #[test]
    fn a_permissive_secret_that_cannot_be_restricted_is_refused() -> TestResult {
        let root = crate::seams::temp_root::unique_temp_root("tr-secret-chmod");
        std::fs::create_dir_all(&root)?;
        let dir = ConfinedDir::open_root(&root, PrivacyProfile::UpstreamCompat)?;
        let path = root.join("s");
        std::fs::write(&path, [5; 32])?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644))?;

        let denied = |_: &File| Err(nix::errno::Errno::EPERM);
        assert!(read_or_create(&dir, "s", denied, |_| Ok(())).is_err());
        assert_eq!(std::fs::read(&path)?, [5; 32]);
        assert_eq!(mode(&path)?, 0o644);
        std::fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn secret_persists_is_private_and_refuses_links() -> TestResult {
        let root = crate::seams::temp_root::unique_temp_root("tr-secret");
        std::fs::create_dir_all(&root)?;
        let dir = ConfinedDir::open_root(&root, PrivacyProfile::UpstreamCompat)?;
        let path = root.join("s");

        assert_eq!(read(&dir, 1)?, [1; 32]);
        assert_eq!(mode(&path)?, 0o600);
        assert_eq!(read(&dir, 2)?, [1; 32]);

        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666))?;
        assert_eq!(read(&dir, 2)?, [1; 32]);
        assert_eq!(mode(&path)?, 0o600);

        std::fs::write(&path, b"short")?;
        assert_eq!(read(&dir, 3)?, [3; 32]);
        assert_eq!(std::fs::read(&path)?, [3; 32]);

        std::fs::hard_link(&path, root.join("other"))?;
        assert!(read(&dir, 4).is_err());
        std::fs::remove_file(root.join("other"))?;

        std::fs::rename(&path, root.join("target"))?;
        symlink(root.join("target"), &path)?;
        assert!(read(&dir, 4).is_err());
        assert!(std::fs::symlink_metadata(&path)?.is_symlink());
        assert_eq!(std::fs::read(root.join("target"))?, [3; 32]);

        std::fs::remove_file(&path)?;
        std::fs::create_dir(&path)?;
        assert!(read(&dir, 4).is_err());
        std::fs::remove_dir_all(&root)?;
        Ok(())
    }
}
