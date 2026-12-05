//! Confined on-disk lookup of a torrent file for resume validation.

use std::ffi::OsStr;
use std::path::{Component, Path};

use nix::sys::stat::SFlag;

use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::torrent::storage_loc::PART_SUFFIX;

const MAX_ROOT_CACHE: usize = 32;

pub(super) enum DiskFile {
    Found {
        len: u64,
        mtime: i64,
    },
    Missing,
    /// A transient error (EACCES/EIO…): the file may exist, so progress must be kept.
    Transient,
}

enum Probe {
    Found(DiskFile),
    Absent,
    Transient,
}

enum CachedRoot {
    Open(ConfinedDir),
    Absent,
    Transient,
}

#[derive(Default)]
pub(super) struct RootCache {
    entries: Vec<(String, CachedRoot)>,
}

impl RootCache {
    fn probe_root(
        &mut self,
        root: &str,
        last: &OsStr,
        parents: &[&OsStr],
        profile: PrivacyProfile,
    ) -> Probe {
        if !self.entries.iter().any(|(k, _)| k == root) {
            let entry = match ConfinedDir::open_root(root, profile) {
                Ok(dir) => CachedRoot::Open(dir),
                Err(error) => match classify(&error) {
                    Probe::Transient => CachedRoot::Transient,
                    Probe::Absent | Probe::Found(_) => CachedRoot::Absent,
                },
            };
            if self.entries.len() >= MAX_ROOT_CACHE {
                self.entries.pop();
            }
            self.entries.insert(0, (root.to_owned(), entry));
        }
        let Some((_, cached)) = self.entries.iter().find(|(k, _)| k == root) else {
            return Probe::Absent;
        };
        let root_dir = match cached {
            CachedRoot::Open(dir) => dir,
            CachedRoot::Absent => return Probe::Absent,
            CachedRoot::Transient => return Probe::Transient,
        };
        probe_dir(root_dir, last, parents, profile)
    }
}

fn classify(error: &EngineError) -> Probe {
    match error {
        EngineError::Io(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Probe::Absent
        }
        EngineError::Io(_) => Probe::Transient,
        _ => Probe::Absent,
    }
}

fn probe_dir(
    root_dir: &ConfinedDir,
    last: &OsStr,
    parents: &[&OsStr],
    profile: PrivacyProfile,
) -> Probe {
    let owned = if let Some((first, rest)) = parents.split_first() {
        let mut dir = match root_dir.open_subdir(first, profile) {
            Ok(next) => next,
            Err(error) => return classify(&error),
        };
        for seg in rest {
            dir = match dir.open_subdir(seg, profile) {
                Ok(next) => next,
                Err(error) => return classify(&error),
            };
        }
        Some(dir)
    } else {
        None
    };
    let dir = owned.as_ref().unwrap_or(root_dir);
    let mut transient = false;
    for suffix in ["", PART_SUFFIX] {
        let mut name = last.to_os_string();
        name.push(suffix);
        match dir.stat_entry(&name, !profile.is_strict()) {
            Ok(stat) => {
                // Only a plain regular file counts (hardlinked cross-seeds are valid).
                if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG {
                    continue;
                }
                return Probe::Found(DiskFile::Found {
                    len: u64::try_from(stat.st_size).unwrap_or(0),
                    mtime: stat.st_mtime,
                });
            }
            Err(error) => {
                if matches!(classify(&error), Probe::Transient) {
                    transient = true;
                }
            }
        }
    }
    if transient {
        Probe::Transient
    } else {
        Probe::Absent
    }
}

/// Finds `rel` (or its `.part` twin) under the first root that has it.
pub(super) fn probe_file(
    roots: &[&str],
    rel: &str,
    profile: PrivacyProfile,
    cache: &mut RootCache,
) -> DiskFile {
    let mut names = Vec::new();
    for part in Path::new(rel).components() {
        let Component::Normal(name) = part else {
            return DiskFile::Missing;
        };
        names.push(name);
    }
    let Some((&last, parents)) = names.split_last() else {
        return DiskFile::Missing;
    };
    let mut transient = false;
    for root in roots {
        match cache.probe_root(root, last, parents, profile) {
            Probe::Found(found) => return found,
            Probe::Transient => transient = true,
            Probe::Absent => {}
        }
    }
    if transient {
        DiskFile::Transient
    } else {
        DiskFile::Missing
    }
}
