//! Load resume files at boot and invalidate progress the disk no longer backs.

use std::path::Path;

use tr_codec::metainfo::{
    MagnetMetainfo, TorrentMetainfo, is_subpath_sanitized, parse_magnet, parse_torrent,
};
use tr_codec::resume::{ResumeData, ResumeShape, decode, legacy_resume_filename, resume_filename};
use tr_codec::{InfoHash, bitfield::Bitfield};

use crate::disk::{ConfinedDir, lock::write_state_atomic};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::session::EngineConfig;
use crate::torrent::state::{TorrentEntry, file_backing, record_file_stamp};
use crate::torrent::storage_loc::{file_subpath, probe_dirs};

use super::init_stat::{DiskFile, RootCache, probe_file};
use super::read_optional;

/// Resume files may be large (10 TiB torrents); cap well above ordinary state files.
const MAX_RESUME_FILE: usize = 160 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StaleCheck {
    Clean,
    Invalidated,
    NoData,
}

/// Returns `(resume, unreadable)`. Missing or corrupt files restart cold; transient read errors
/// (EIO/EACCES) set `unreadable = true` so a blank snapshot never replaces the file.
pub(super) fn load_resume(
    dir: &ConfinedDir,
    cfg: &EngineConfig,
    hash: InfoHash,
    meta: Option<&TorrentMetainfo>,
    legacy: Option<&str>,
) -> (Option<Box<ResumeData>>, bool) {
    let sizes: Vec<u64> =
        meta.map_or_else(Vec::new, |m| m.files.iter().map(|f| f.length).collect());
    let shape = meta
        .filter(|m| m.has_v1_metadata())
        .and_then(|m| tr_codec::geometry::BlockInfo::new(m.total_size, m.piece_size).ok())
        .map(|b| ResumeShape {
            file_sizes: &sizes,
            piece_count: b.piece_count(),
            block_count: b.block_count(),
        });
    let canonical = resume_filename(&hash);
    let legacy_name = legacy.and_then(|n| safe_legacy_resume(n, &hash));
    let mut unreadable = false;
    let names_iter =
        std::iter::once((false, canonical.clone())).chain(legacy_name.clone().map(|n| (true, n)));
    for (is_legacy, name) in names_iter {
        let bytes = match read_optional(dir, &name, cfg.profile, MAX_RESUME_FILE) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(error) if is_legacy && is_legacy_ignorable(&error) => continue,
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
        if is_legacy && !unreadable {
            if let Err(err) = write_state_atomic(dir, &canonical, &bytes, false) {
                log::warn!("Migrating legacy resume {name} failed: {err}");
            } else {
                unlink_sync(dir, Path::new(&name));
            }
        } else if !is_legacy && let Some(old) = legacy_name.as_deref() {
            unlink_sync(dir, Path::new(old));
        }
        return (Some(Box::new(data)), false);
    }
    (None, unreadable)
}

fn safe_legacy_resume(name: &str, hash: &InfoHash) -> Option<String> {
    let bad = name.is_empty()
        || name.contains(['/', '\0'])
        || matches!(name, "." | "..")
        || !is_subpath_sanitized(name, true);
    if bad {
        return None;
    }
    let candidate = legacy_resume_filename(name, hash);
    (candidate.len() <= 255).then_some(candidate)
}

fn is_legacy_ignorable(error: &EngineError) -> bool {
    matches!(error, EngineError::PathEscape(_))
        || matches!(
            error,
            EngineError::Io(e) if e.raw_os_error() == Some(nix::errno::Errno::ENAMETOOLONG as i32)
        )
}

fn clear_range(bits: &mut Bitfield, begin: usize, end: usize) {
    if !bits.is_empty() {
        bits.unset_span(begin, end);
    }
}

/// Unsets progress for files that are missing, resized or modified since the resume was
/// written, or signals `NoData` when an entire backed torrent's volume appears unmounted.
pub(super) fn invalidate_stale_files(
    entry: &mut TorrentEntry,
    profile: PrivacyProfile,
    roots: &mut RootCache,
) -> StaleCheck {
    let (Some(meta), Some(map)) = (&entry.torrent.metainfo, &entry.torrent.file_pieces) else {
        return StaleCheck::Clean;
    };
    let t = &entry.torrent;
    if (!t.checked_pieces.has_all() && (t.checked_pieces.is_empty() || t.checked_pieces.has_none()))
        && (!t.completed_blocks.has_all()
            && (t.completed_blocks.is_empty() || t.completed_blocks.has_none()))
    {
        return StaleCheck::Clean;
    }
    let dirs: Vec<&str> = probe_dirs(entry).into_iter().flatten().collect();
    let (mut stale, mut stamps) = (Vec::new(), Vec::new());
    let (mut backed, mut found, mut any_transient) = (0usize, 0usize, false);
    for (index, file) in meta.files.iter().enumerate() {
        let (Some(span), Some(bytes)) = (
            map.piece_span_for_file(index),
            map.byte_span_for_file(index),
        ) else {
            continue;
        };
        if file.is_pad || span.begin >= span.end || bytes.begin >= bytes.end {
            continue;
        }
        let Some((complete, backed_len)) = file_backing(t, bytes.begin, bytes.end) else {
            continue;
        };
        let Some(rel) = file_subpath(entry, index) else {
            continue;
        };
        backed += 1;
        let recorded = entry.resume.mtimes.get(index).copied().unwrap_or(0);
        let bad = match probe_file(&dirs, rel, profile, roots) {
            DiskFile::Transient => {
                any_transient = true;
                false
            }
            DiskFile::Missing => true,
            DiskFile::Found(stamp) => {
                found += 1;
                let bad = stamp.len > file.length
                    || (complete && stamp.len != file.length)
                    || (!complete && stamp.len < backed_len)
                    || (recorded > 0 && stamp.mtime != recorded);
                if !bad {
                    stamps.push((index, stamp));
                }
                bad
            }
        };
        if bad {
            stale.push((span.begin, span.end));
        }
    }
    if backed > 0 && found == 0 && !any_transient {
        return StaleCheck::NoData;
    }
    for (index, stamp) in stamps {
        record_file_stamp(entry, index, stamp);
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
        StaleCheck::Invalidated
    } else {
        StaleCheck::Clean
    }
}

pub(super) fn unlink_sync(dir: &ConfinedDir, path: &Path) {
    if dir.unlink(path).is_ok() {
        let _ = dir.sync_dir();
    }
}

pub(super) fn parse_stored(
    bytes: &[u8],
    magnet: bool,
) -> Result<(Option<TorrentMetainfo>, Option<MagnetMetainfo>), EngineError> {
    if magnet {
        let text = std::str::from_utf8(bytes).map_err(std::io::Error::other)?;
        return Ok((None, Some(parse_magnet(text.trim())?)));
    }
    let p = parse_torrent(bytes)?;
    if p.has_v1_metadata() {
        return Ok((Some(p), None));
    }
    let link = MagnetMetainfo {
        info_hash: p.info_hash,
        info_hash_v2: p.info_hash_v2,
        name: p.name,
        announce_list: p.announce_list,
        webseeds: p.webseeds,
    };
    Ok((None, Some(link)))
}

pub(super) fn torrent_file_rank(name: Option<&str>) -> u8 {
    let Some(name) = name else { return 3 };
    if let Some(stem) = name.strip_suffix(".torrent") {
        u8::from(!(stem.len() == 40 && InfoHash::from_hex(stem).is_ok()))
    } else if name.ends_with(".magnet") {
        2
    } else {
        3
    }
}

/// True for Transmission 3.x `<name>.<16hex>.{torrent,magnet}` or canonical `<40hex>.magnet`.
pub(super) fn is_migratable_legacy(path: &Path, hex: &str) -> bool {
    let Some(name) = path.to_str() else {
        return false;
    };
    if name.strip_suffix(".magnet") == Some(hex) {
        return true;
    }
    let stem = name
        .strip_suffix(".torrent")
        .or_else(|| name.strip_suffix(".magnet"));
    stem.zip(hex.get(..16))
        .and_then(|(s, p)| s.strip_suffix(p)?.strip_suffix('.'))
        .is_some_and(|base| !base.is_empty())
}

#[cfg(test)]
#[test]
fn max_resume_cap_and_legacy_name_filter() {
    assert_eq!(MAX_RESUME_FILE, 160 * 1024 * 1024);
    let (hash, long) = (InfoHash::from_bytes([0xab; 20]), "a".repeat(240));
    let (hex, yes_tail) = (hash.to_hex(), "u.abababababababab.torrent");
    for bad in [long.as_str(), "/leading", "a/b", "..", ".", ""] {
        assert!(safe_legacy_resume(bad, &hash).is_none(), "{bad}");
    }
    assert!(safe_legacy_resume("ubuntu", &hash).is_some());
    let (m, t) = (format!("{hex}.magnet"), format!("{hex}.torrent"));
    assert_eq!(
        (
            torrent_file_rank(Some(&t)),
            torrent_file_rank(Some(yes_tail)),
            torrent_file_rank(Some(&m)),
        ),
        (0, 1, 2)
    );
    let ok = |s: &str| is_migratable_legacy(Path::new(s), &hex);
    for s in [
        yes_tail,
        "a.b.abababababababab.torrent",
        "u.abababababababab.magnet",
        &m,
    ] {
        assert!(ok(s), "{s}");
    }
    for s in [
        "fixture.torrent",
        ".abababababababab.torrent",
        "u.0123456789abcdef.torrent",
        &t,
        "f.magnet",
    ] {
        assert!(!ok(s), "{s}");
    }
}
