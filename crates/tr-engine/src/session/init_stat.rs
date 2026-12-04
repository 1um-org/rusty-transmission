//! Confined on-disk lookup of a torrent file for resume validation.

use std::path::{Component, Path};

use nix::sys::stat::SFlag;

use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::torrent::storage_loc::PART_SUFFIX;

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

fn probe_one(root: &str, rel: &Path, suffix: &str, profile: PrivacyProfile) -> Probe {
    let mut names = Vec::new();
    for part in rel.components() {
        let Component::Normal(name) = part else {
            return Probe::Absent;
        };
        names.push(name);
    }
    let Some((last, parents)) = names.split_last() else {
        return Probe::Absent;
    };
    let mut dir = match ConfinedDir::open_root(root, profile) {
        Ok(dir) => dir,
        Err(error) => return classify(&error),
    };
    for seg in parents {
        dir = match dir.open_subdir(seg, profile) {
            Ok(next) => next,
            Err(error) => return classify(&error),
        };
    }
    let mut name = last.to_os_string();
    name.push(suffix);
    match dir.stat_entry(&name, !profile.is_strict()) {
        Ok(stat) => {
            // Only a plain regular file counts; strict mode also rejects multi-hardlinks.
            if SFlag::from_bits_truncate(stat.st_mode) != SFlag::S_IFREG
                || (profile.is_strict() && stat.st_nlink > 1)
            {
                return Probe::Absent;
            }
            Probe::Found(DiskFile::Found {
                len: u64::try_from(stat.st_size).unwrap_or(0),
                mtime: stat.st_mtime,
            })
        }
        Err(error) => classify(&error),
    }
}

/// Finds `rel` (or its `.part` twin) under the first root that has it.
pub(super) fn probe_file(roots: &[&str], rel: &str, profile: PrivacyProfile) -> DiskFile {
    let rel = Path::new(rel);
    let mut transient = false;
    for root in roots {
        for suffix in ["", PART_SUFFIX] {
            match probe_one(root, rel, suffix, profile) {
                Probe::Found(found) => return found,
                Probe::Transient => transient = true,
                Probe::Absent => {}
            }
        }
    }
    if transient {
        DiskFile::Transient
    } else {
        DiskFile::Missing
    }
}
