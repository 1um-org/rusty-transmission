//! Metadata lookups that do not open the target file.

use std::path::Path;

use nix::errno::Errno;

use super::{ConfinedDir, check_regular, io_error, is_errno};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

impl ConfinedDir {
    /// Returns the byte length of a regular entry via `fstatat`, or `None` when absent.
    pub fn stat_len(
        &self,
        name: impl AsRef<Path>,
        profile: PrivacyProfile,
    ) -> Result<Option<u64>, EngineError> {
        let path = name.as_ref();
        let stat = match self.stat_entry(path, !profile.is_strict()) {
            Ok(stat) => stat,
            Err(error) if is_errno(&error, Errno::ENOENT) => return Ok(None),
            Err(error) => return Err(error),
        };
        check_regular(&stat, profile, path)?;
        let len = u64::try_from(stat.st_size).map_err(|_| io_error(Errno::EINVAL))?;
        Ok(Some(len))
    }
}
