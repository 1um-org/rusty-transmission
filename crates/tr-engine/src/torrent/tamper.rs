//! In-memory file identity/mtime stamps and live-start tamper detection.

use std::os::unix::fs::MetadataExt;

use nix::sys::stat::FileStat;

use super::{Torrent, TorrentEntry};

/// In-memory file identity and modification stamp (never uses `ctime`, never serialized).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    pub ino: u64,
    pub len: u64,
    pub mtime: i64,
    pub mtime_nsec: i64,
}

impl FileStamp {
    pub fn from_stat(stat: &FileStat) -> Self {
        Self {
            ino: stat.st_ino,
            len: u64::try_from(stat.st_size).unwrap_or(0),
            mtime: stat.st_mtime,
            mtime_nsec: stat.st_mtime_nsec,
        }
    }

    pub fn from_meta(meta: &std::fs::Metadata) -> Self {
        Self {
            ino: meta.ino(),
            len: meta.len(),
            mtime: meta.mtime(),
            mtime_nsec: meta.mtime_nsec(),
        }
    }
}

pub fn record_file_stamp(entry: &mut TorrentEntry, file: usize, stamp: FileStamp) {
    let count = entry
        .torrent
        .file_pieces
        .as_ref()
        .map_or(0, |m| m.file_count())
        .max(file + 1);
    if entry.file_stamps.len() < count {
        entry.file_stamps.resize(count, None);
    }
    if let Some(slot) = entry.file_stamps.get_mut(file) {
        *slot = Some(stamp);
    }
}

pub fn file_backing(t: &Torrent, begin: u64, end: u64) -> Option<(bool, u64)> {
    if !t.checked_pieces.is_empty() && t.checked_pieces.has_all() {
        return Some((true, end - begin));
    }
    let first = t.blocks.byte_loc(begin);
    let last = t.blocks.byte_loc(end - 1);
    let (mut highest, mut backed) = (0u64, false);
    if !t.checked_pieces.is_empty() && !t.checked_pieces.has_none() {
        let (p_begin, p_end) = (
            first.piece as usize,
            (last.piece as usize).saturating_add(1),
        );
        let checked = t.checked_pieces.count_range(p_begin, p_end);
        if checked == p_end - p_begin {
            return Some((true, end - begin));
        }
        if checked > 0 {
            backed = true;
            for p in (first.piece..=last.piece).rev() {
                if t.checked_pieces.test(p as usize) {
                    highest = t.blocks.byte_span_for_piece(p).end.min(end);
                    break;
                }
            }
        }
    }
    if !t.completed_blocks.is_empty() && t.completed_blocks.has_all() {
        return Some((false, end - begin));
    }
    if !t.completed_blocks.is_empty() && !t.completed_blocks.has_none() {
        for b in (first.block..=last.block).rev() {
            let b_end = t.blocks.block_last_loc(b).byte.saturating_add(1).min(end);
            if backed && b_end <= highest {
                break;
            }
            if t.completed_blocks.test(b as usize) {
                backed = true;
                highest = highest.max(b_end);
                break;
            }
        }
    }
    backed.then(|| (false, highest.saturating_sub(begin)))
}

/// Returns `true` if any file with backed progress is missing, mis-sized, or stamp-changed.
pub fn check_tampered_files(entry: &TorrentEntry, stamps: &[Option<FileStamp>]) -> bool {
    let (Some(meta), Some(map)) = (&entry.torrent.metainfo, &entry.torrent.file_pieces) else {
        return false;
    };
    let t = &entry.torrent;
    if (!t.checked_pieces.has_all() && (t.checked_pieces.is_empty() || t.checked_pieces.has_none()))
        && (!t.completed_blocks.has_all()
            && (t.completed_blocks.is_empty() || t.completed_blocks.has_none()))
    {
        return false;
    }
    for (index, file) in meta.files.iter().enumerate() {
        if file.is_pad {
            continue;
        }
        let (Some(span), Some(bytes)) = (
            map.piece_span_for_file(index),
            map.byte_span_for_file(index),
        ) else {
            continue;
        };
        if span.begin >= span.end || bytes.begin >= bytes.end {
            continue;
        }
        let Some((complete, backed_len)) = file_backing(t, bytes.begin, bytes.end) else {
            continue;
        };
        let Some(fresh) = stamps.get(index).copied().flatten() else {
            return true;
        };
        if fresh.len > file.length
            || (complete && fresh.len != file.length)
            || (!complete && fresh.len < backed_len)
        {
            return true;
        }
        let mismatch = match entry.file_stamps.get(index).copied().flatten() {
            Some(stored) => stored != fresh,
            None => entry
                .resume
                .mtimes
                .get(index)
                .copied()
                .is_some_and(|rec| rec > 0 && fresh.mtime != rec),
        };
        if mismatch {
            return true;
        }
    }
    false
}

/// Applies fresh in-memory `FileStamp`s and persisted `resume.mtimes` for written/moved/verified files.
pub fn apply_file_stamps(entry: &mut TorrentEntry, stamps: &[(usize, FileStamp)]) {
    let mut changed = false;
    for &(file, stamp) in stamps {
        record_file_stamp(entry, file, stamp);
        let mtimes = &mut entry.resume.mtimes;
        if mtimes.len() <= file {
            mtimes.resize(file + 1, 0);
            changed = true;
        }
        if let Some(slot) = mtimes.get_mut(file)
            && *slot != stamp.mtime
        {
            *slot = stamp.mtime;
            changed = true;
        }
    }
    if changed {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
}

/// Stats existing files (`p` or `p.part`) inside `dir` to capture post-move stamps.
pub fn stamp_dir_files(
    dir: &crate::disk::ConfinedDir,
    paths: &[std::path::PathBuf],
    profile: crate::seams::PrivacyProfile,
) -> Vec<(usize, FileStamp)> {
    let opts = crate::disk::FileOpenOptions::new(nix::fcntl::OFlag::O_RDONLY, 0);
    let mut out = Vec::new();
    for (idx, path) in paths.iter().enumerate() {
        if let Ok(Some(found)) = crate::torrent::storage_loc::find_file(dir, path, profile)
            && let Ok((file, _)) = dir.open_file(&found, opts, profile)
            && let Ok(meta) = file.metadata()
        {
            out.push((idx, FileStamp::from_meta(&meta)));
        }
    }
    out
}
