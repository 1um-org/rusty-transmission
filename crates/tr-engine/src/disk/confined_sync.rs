//! Directory fsync with tolerance for filesystems where directory sync is unsupported.

use nix::errno::Errno;
use nix::unistd::fsync;

use super::confined_fs::{ConfinedDir, io_error};
use crate::error::EngineError;

impl ConfinedDir {
    pub(crate) fn sync_dir(&self) -> Result<(), EngineError> {
        sync_dir_result(fsync(self))
    }
}

fn sync_dir_result(res: nix::Result<()>) -> Result<(), EngineError> {
    match res {
        Ok(()) | Err(Errno::EINVAL | Errno::EOPNOTSUPP | Errno::ENOSYS) => Ok(()),
        Err(err) => Err(io_error(err)),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use nix::errno::Errno;

    use super::sync_dir_result;
    use crate::disk::ConfinedDir;
    use crate::disk::confined_fs::is_errno;
    use crate::seams::PrivacyProfile;

    struct Guard(PathBuf);
    impl Drop for Guard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn sync_dir_tolerates_unsupported_errnos_and_propagates_io_errors()
    -> Result<(), Box<dyn std::error::Error>> {
        assert!(sync_dir_result(Ok(())).is_ok());
        for tolerated in [Errno::EINVAL, Errno::EOPNOTSUPP, Errno::ENOSYS] {
            assert!(
                sync_dir_result(Err(tolerated)).is_ok(),
                "expected {tolerated:?} to be tolerated"
            );
        }
        for fatal in [Errno::EIO, Errno::EROFS, Errno::ENOSPC, Errno::EBADF] {
            let res = sync_dir_result(Err(fatal));
            assert!(
                matches!(res, Err(ref err) if is_errno(err, fatal)),
                "expected {fatal:?} to propagate, got {res:?}"
            );
        }

        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-syncdir-{}-{nanos}", std::process::id()));
        fs::create_dir(&path)?;
        let _guard = Guard(path.clone());
        let dir = ConfinedDir::open_root(&path, PrivacyProfile::UpstreamCompat)?;
        dir.sync_dir()?;
        Ok(())
    }
}
