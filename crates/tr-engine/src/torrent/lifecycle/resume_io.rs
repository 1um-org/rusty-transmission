//! Resume-file reads with legacy-name fallback.

use std::io::Read;

use nix::errno::Errno;
use nix::fcntl::OFlag;
use tr_codec::InfoHash;
use tr_codec::resume::{legacy_resume_filename, resume_filename};

use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

pub fn read_resume_file(
    dir: &ConfinedDir,
    hash: &InfoHash,
    legacy: Option<&str>,
    profile: PrivacyProfile,
) -> Result<Option<Vec<u8>>, EngineError> {
    let opts = FileOpenOptions::new(OFlag::O_RDONLY, 0);
    let extra = legacy.map(|n| legacy_resume_filename(n, hash));
    for name in std::iter::once(resume_filename(hash)).chain(extra) {
        match dir.open_file(&name, opts, profile) {
            Ok((mut f, _)) => {
                let mut b = Vec::new();
                f.read_to_end(&mut b)?;
                return Ok(Some(b));
            }
            Err(EngineError::Io(e)) if e.raw_os_error() == Some(Errno::ENOENT as i32) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(None)
}
