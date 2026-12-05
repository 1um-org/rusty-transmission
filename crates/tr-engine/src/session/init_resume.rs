//! Load resume files at boot and invalidate progress the disk no longer backs.

use std::path::Path;

use tr_codec::InfoHash;
use tr_codec::bitfield::Bitfield;
use tr_codec::metainfo::TorrentMetainfo;
use tr_codec::resume::{ResumeData, ResumeShape, decode, legacy_resume_filename, resume_filename};

use crate::disk::ConfinedDir;
use crate::seams::PrivacyProfile;
use crate::session::EngineConfig;
use crate::torrent::Torrent;
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::file_subpath;

use super::init_stat::{DiskFile, RootCache, probe_file};

use super::read_optional;

/// Resume files may be large (many pieces); cap well above ordinary state files.
const MAX_RESUME_FILE: usize = 128 * 1024 * 1024;

pub(super) enum ResumeLoad {
    Found(Box<ResumeData>),
    /// No usable file; the torrent restarts cold and its resume may be rewritten.
    Missing,
    /// A resume file exists but could not be read (EIO/EACCES): it must not be overwritten.
    Unreadable,
}

/// A missing or corrupt resume file restarts the torrent cold; a transient read error also
/// does, but flags the file so a blank snapshot never replaces it.
pub(super) fn load_resume(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
    hash: InfoHash,
    meta: Option<&TorrentMetainfo>,
    legacy: Option<&str>,
) -> ResumeLoad {
    let sizes: Vec<u64> =
        meta.map_or_else(Vec::new, |m| m.files.iter().map(|f| f.length).collect());
    let shape = meta
        .filter(|m| m.has_v1_metadata())
        .and_then(|m| {
            tr_codec::geometry::BlockInfo::new(m.total_size, m.piece_size)
                .ok()
                .map(|b| (b.piece_count(), b.block_count()))
        })
        .map(|(piece_count, block_count)| ResumeShape {
            file_sizes: &sizes,
            piece_count,
            block_count,
        });
    let mut unreadable = false;
    let names_iter = std::iter::once(resume_filename(&hash))
        .chain(legacy.map(|n| legacy_resume_filename(n, &hash)));
    for name in names_iter {
        let bytes = match read_optional(dir, &name, cfg.profile, MAX_RESUME_FILE) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(error) => {
                log::warn!("Ignoring unreadable resume file {name}: {error}");
                unreadable = true;
                continue;
            }
        };
        let data = match decode(&bytes, shape) {
            Ok(data) => data,
            Err(error) => {
                log::warn!("Ignoring corrupt or mismatched resume file {name}: {error}");
                continue;
            }
        };
        if cfg.profile.is_strict() {
            let outside = [data.download_dir.as_deref(), data.incomplete_dir.as_deref()]
                .into_iter()
                .flatten()
                .filter(|p| !p.is_empty())
                .find_map(|path| cfg.roots.validate(Path::new(path)).err());
            if let Some(error) = outside {
                log::warn!("Ignoring resume file {name} outside allowed roots: {error}");
                continue;
            }
        }
        return ResumeLoad::Found(Box::new(data));
    }
    if unreadable {
        ResumeLoad::Unreadable
    } else {
        ResumeLoad::Missing
    }
}

fn clear_range(bits: &mut Bitfield, begin: usize, end: usize) {
    if !bits.is_empty() {
        bits.unset_span(begin, end);
    }
}

fn file_backing(t: &Torrent, begin: u64, end: u64) -> Option<(bool, u64)> {
    if !t.checked_pieces.is_empty() && t.checked_pieces.has_all() {
        return Some((true, end - begin));
    }
    let first = t.blocks.byte_loc(begin);
    let last = t.blocks.byte_loc(end - 1);
    let mut highest: u64 = 0;
    let mut backed = false;
    if !t.checked_pieces.is_empty() && !t.checked_pieces.has_none() {
        let p_begin = first.piece as usize;
        let p_end = (last.piece as usize).saturating_add(1);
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

/// Unsets progress for files that are missing, resized or modified since the resume was
/// written. Returns true when any piece lost its verified state.
pub(super) fn invalidate_stale_files(
    entry: &mut TorrentEntry,
    profile: PrivacyProfile,
    roots: &mut RootCache,
) -> bool {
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
    let dirs: Vec<&str> = [&entry.resume.incomplete_dir, &entry.resume.download_dir]
        .into_iter()
        .filter_map(|d| d.as_deref().filter(|s| !s.is_empty()))
        .collect();
    let mut stale = Vec::new();
    for (index, file) in meta.files.iter().enumerate() {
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
        let Some(rel) = file_subpath(entry, index) else {
            continue;
        };
        let recorded = entry.resume.mtimes.get(index).copied().unwrap_or(0);
        let bad = match probe_file(&dirs, rel, profile, roots) {
            DiskFile::Transient => false,
            DiskFile::Missing => true,
            DiskFile::Found { len, mtime } => {
                len > file.length
                    || (complete && len != file.length)
                    || (!complete && len < backed_len)
                    || (recorded > 0 && mtime != recorded)
            }
        };
        if bad {
            stale.push((span.begin, span.end));
        }
    }
    let t = &mut entry.torrent;
    for &(begin, end) in &stale {
        clear_range(&mut t.checked_pieces, begin as usize, end as usize);
        let first = t.blocks.block_span_for_piece(begin).begin;
        let last = t.blocks.block_span_for_piece(end.saturating_sub(1)).end;
        clear_range(&mut t.completed_blocks, first as usize, last as usize);
    }
    if !stale.is_empty() {
        entry.flags.mark_dirty(&mut entry.torrent);
    }
    !stale.is_empty()
}
