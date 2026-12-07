//! Watch-directory error classification and failed-entry cache eviction.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::ErrorKind;

use nix::errno::Errno;
use nix::sys::stat::FileStat;
use tr_engine::{EngineError, TorrentError};

use super::watchdir_input::FailKey;

pub(super) const MAX_FAILED_ENTRIES: usize = 4_096;

pub(super) struct IngestError {
    pub(super) error: EngineError,
    pub(super) stat: Option<FileStat>,
    pub(super) permanent_finalize: bool,
}

impl IngestError {
    pub(super) fn new(error: EngineError, stat: Option<FileStat>) -> Box<Self> {
        Box::new(Self {
            error,
            stat,
            permanent_finalize: false,
        })
    }

    pub(super) fn from_finalize(error: EngineError, stat: FileStat) -> Box<Self> {
        let permanent_finalize = is_permanent_finalize(&error);
        Box::new(Self {
            error,
            stat: Some(stat),
            permanent_finalize,
        })
    }
}

pub(super) fn record_failed_key(
    failed: &mut HashMap<OsString, FailKey>,
    name: OsString,
    key: FailKey,
) -> bool {
    if let Some(existing) = failed.get_mut(&name) {
        *existing = key;
        return false;
    }
    let evicted = failed.len() >= MAX_FAILED_ENTRIES;
    while failed.len() >= MAX_FAILED_ENTRIES {
        let Some(evict) = failed.keys().next().cloned() else {
            break;
        };
        failed.remove(&evict);
    }
    failed.insert(name, key);
    !evicted
}

/// Transient I/O and back-pressure errors retry; only permanent codec/parse/path errors are cached.
pub(super) fn is_transient(error: &EngineError) -> bool {
    matches!(
        error,
        EngineError::Io(io) if io.get_ref().and_then(|s| s.downcast_ref::<TorrentError>()).is_none()
    )
}

/// Read-only fs, permission denial, or overlong name during `finalize` won't heal by spinning.
pub(super) fn is_permanent_finalize(error: &EngineError) -> bool {
    let EngineError::Io(io) = error else {
        return false;
    };
    matches!(
        io.raw_os_error().map(Errno::from_raw),
        Some(Errno::EROFS | Errno::EACCES | Errno::EPERM | Errno::ENAMETOOLONG)
    ) || io.kind() == ErrorKind::PermissionDenied
}

#[cfg(test)]
mod tests {
    use std::io;

    use nix::errno::Errno;
    use tr_engine::EngineError;

    use super::{is_permanent_finalize, is_transient};

    #[test]
    fn erofs_and_eacces_finalize_errors_are_permanent() {
        for errno in [
            Errno::EROFS,
            Errno::EACCES,
            Errno::EPERM,
            Errno::ENAMETOOLONG,
        ] {
            let err = EngineError::from(io::Error::from(errno));
            assert!(is_permanent_finalize(&err), "{errno:?}");
        }
        assert!(is_permanent_finalize(&EngineError::from(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "denied",
        ))));
        for errno in [Errno::EAGAIN, Errno::EINTR, Errno::ENOENT] {
            let err = EngineError::from(io::Error::from(errno));
            assert!(!is_permanent_finalize(&err), "{errno:?}");
            assert!(is_transient(&err), "{errno:?}");
        }
        let changed = EngineError::from(io::Error::other("watch input changed"));
        assert!(!is_permanent_finalize(&changed));
        assert!(is_transient(&changed));
    }
}
