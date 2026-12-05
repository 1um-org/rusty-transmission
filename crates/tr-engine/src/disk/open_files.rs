#![allow(clippy::disallowed_types)]

use std::collections::VecDeque;
use std::fs::File;
use std::os::fd::{AsFd, BorrowedFd};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::fcntl::OFlag;

use super::confined_fs::single_component;
use super::prealloc::Preallocation;
use super::{ConfinedDir, FileIdentity, FileOpenOptions};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

mod layout;
#[cfg(test)]
mod tests;

pub use layout::LayoutCache;

pub const MAX_OPEN_FILES: usize = 32;

/// An open file shared for the duration of a positioned I/O operation.
#[derive(Debug, Clone)]
pub struct SharedFd(Arc<File>);

impl SharedFd {
    pub fn as_file(&self) -> &File {
        &self.0
    }
}

impl AsFd for SharedFd {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}

pub struct OpenFileRequest<'a> {
    pub root: &'a ConfinedDir,
    pub path: &'a Path,
    pub writable: bool,
    pub expected_len: u64,
    pub preallocation: Preallocation,
    pub profile: PrivacyProfile,
}

type Key = (u64, u32);

#[derive(Debug)]
struct Entry {
    key: Key,
    file: SharedFd,
    writable: bool,
    last_used: Instant,
}

/// Idle duration after which an open file is evicted.
pub const IDLE_EVICT: Duration = Duration::from_secs(60);

/// The storage owner's bounded cache, ordered from least to most recently used.
#[derive(Debug)]
pub struct OpenFiles {
    entries: VecDeque<Entry>,
    limit: usize,
    idle: Duration,
}

impl Default for OpenFiles {
    fn default() -> Self {
        Self::new()
    }
}

impl OpenFiles {
    pub fn new() -> Self {
        Self::with_limit(MAX_OPEN_FILES)
    }

    pub fn with_limit(limit: usize) -> Self {
        Self::with_limit_and_idle(limit, IDLE_EVICT)
    }

    pub fn with_limit_and_idle(limit: usize, idle: Duration) -> Self {
        let limit = limit.max(1);
        Self {
            entries: VecDeque::with_capacity(limit),
            limit,
            idle,
        }
    }

    /// Periodic tick: closes files idle longer than the configured duration.
    pub fn prune(&mut self) -> usize {
        self.evict_idle(self.idle)
    }

    pub fn get_cached(&mut self, torrent_id: u64, index: u32, writable: bool) -> Option<SharedFd> {
        let key = (torrent_id, index);
        let position = self.position(key)?;
        let entry = self.entries.remove(position)?;
        let file = (!writable || entry.writable).then(|| entry.file.clone());
        let mut entry = entry;
        entry.last_used = Instant::now();
        self.entries.push_back(entry);
        file
    }

    pub fn get_or_open(
        &mut self,
        torrent_id: u64,
        index: u32,
        request: OpenFileRequest<'_>,
    ) -> Result<SharedFd, EngineError> {
        self.prune();
        if let Some(file) = self.get_cached(torrent_id, index, request.writable) {
            return Ok(file);
        }
        self.close_file(torrent_id, index);
        while self.entries.len() >= self.limit {
            self.entries.pop_front();
        }
        let (file, writable) = open_file(request)?;
        let file = SharedFd(Arc::new(file));
        self.entries.push_back(Entry {
            key: (torrent_id, index),
            file: file.clone(),
            writable,
            last_used: Instant::now(),
        });
        Ok(file)
    }

    pub fn close_file(&mut self, torrent_id: u64, index: u32) {
        if let Some(position) = self.position((torrent_id, index)) {
            self.entries.remove(position);
        }
    }

    pub fn close_torrent(&mut self, torrent_id: u64) {
        self.entries.retain(|entry| entry.key.0 != torrent_id);
    }

    /// Closes cached files not used within `idle`; returns how many were closed.
    pub fn evict_idle(&mut self, idle: Duration) -> usize {
        if self.entries.is_empty() {
            return 0;
        }
        let now = Instant::now();
        let mut closed = 0;
        while self
            .entries
            .front()
            .is_some_and(|e| now.saturating_duration_since(e.last_used) >= idle)
        {
            self.entries.pop_front();
            closed += 1;
        }
        closed
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn close_all(&mut self) {
        self.entries.clear();
    }

    fn position(&self, key: Key) -> Option<usize> {
        self.entries.iter().position(|entry| entry.key == key)
    }
}

fn options(flags: OFlag) -> FileOpenOptions {
    FileOpenOptions::new(flags, 0o666)
}

fn open_file(request: OpenFileRequest<'_>) -> Result<(File, bool), EngineError> {
    let OpenFileRequest {
        root,
        path,
        writable,
        expected_len,
        preallocation,
        profile,
    } = request;
    if !writable {
        // Read-only opens never truncate; reads are clamped to `expected_len`.
        let (file, _) = root.open_file(path, options(OFlag::O_RDONLY), profile)?;
        return Ok((file, false));
    }

    let parent = path
        .parent()
        .ok_or_else(|| EngineError::PathEscape(path.into()))?;
    let name = path
        .file_name()
        .ok_or_else(|| EngineError::PathEscape(path.into()))?;
    if path.as_os_str().as_encoded_bytes().ends_with(b"/") {
        return Err(EngineError::PathEscape(path.into()));
    }
    let name = single_component(Path::new(name))?;
    let parent_dir = (!parent.as_os_str().is_empty())
        .then(|| root.create_subdir_all(parent, profile))
        .transpose()?;
    let dir = parent_dir.as_ref().unwrap_or(root);
    match dir.open_file(name, options(OFlag::O_RDWR), profile) {
        Ok((file, _)) => {
            if file.metadata()?.len() > expected_len {
                file.set_len(expected_len)?;
            }
            return Ok((file, true));
        }
        Err(EngineError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let create = OFlag::O_RDWR | OFlag::O_CREAT;
    match dir.open_file(name, options(create | OFlag::O_EXCL), profile) {
        Ok((file, identity)) => {
            if let Err(error) = preallocation.apply(&file, expected_len) {
                discard_created(dir, name, identity);
                return Err(error.into());
            }
            Ok((file, true))
        }
        Err(EngineError::Io(error)) if error.raw_os_error() == Some(Errno::EEXIST as i32) => {
            let (file, _) = dir.open_file(name, options(create), profile)?;
            if file.metadata()?.len() > expected_len {
                file.set_len(expected_len)?;
            }
            Ok((file, true))
        }
        Err(error) => Err(error),
    }
}

fn discard_created(dir: &ConfinedDir, name: &std::ffi::OsStr, identity: FileIdentity) {
    // Leave a replacement entry alone if another process changed the name.
    if let Ok(stat) = dir.stat_entry(name, false)
        && FileIdentity::from(&stat) == identity
    {
        let _ = dir.unlink(name);
    }
}

#[cfg(test)]
mod read_only_tests {
    use super::*;

    #[test]
    fn read_only_open_does_not_truncate_overlong_file() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().canonicalize()?.join(format!(
            "tr-ro-open-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        std::fs::create_dir(&dir)?;
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            std::fs::write(dir.join("long.bin"), vec![7u8; 10])?;
            let root = ConfinedDir::open_root(&dir, PrivacyProfile::UpstreamCompat)?;
            let (file, writable) = open_file(OpenFileRequest {
                root: &root,
                path: Path::new("long.bin"),
                writable: false,
                expected_len: 4,
                preallocation: Preallocation::None,
                profile: PrivacyProfile::UpstreamCompat,
            })?;
            assert!(!writable);
            assert_eq!(file.metadata()?.len(), 10);
            assert_eq!(std::fs::metadata(dir.join("long.bin"))?.len(), 10);
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&dir);
        result
    }
}
