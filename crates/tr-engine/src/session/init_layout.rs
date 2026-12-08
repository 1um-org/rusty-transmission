//! Resolve torrent file layouts against the on-disk download root.

use std::path::{Path, PathBuf};

use nix::sys::stat::SFlag;

use tr_codec::geometry::FilePieceMap;

use crate::disk::ConfinedDir;
use crate::disk::cache::is_pad_path;
use crate::disk::prealloc::Preallocation;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::session::on_io::LayoutSpec;
use crate::session::shutdown::CacheLayout;
use crate::torrent::state::FileStamp;
use crate::torrent::storage_loc::with_part_suffix;

#[path = "init_layout_root.rs"]
mod root;
pub(in crate::session) use root::open_or_create_root;

#[derive(Clone)]
pub(in crate::session) struct ReadyLayout {
    pub(in crate::session) root_path: PathBuf,
    pub(in crate::session) file_pieces: FilePieceMap,
    pub(in crate::session) paths: Vec<PathBuf>,
    pub(in crate::session) preallocation: Preallocation,
    pub(in crate::session) any_found: bool,
    pub(in crate::session) stamps: Vec<Option<FileStamp>>,
}

pub(in crate::session) fn resolve_layout(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<ReadyLayout, EngineError> {
    let (root_path, l, stamps, any_found) = resolve_with_root(spec, profile, true)?;
    let (file_pieces, paths, preallocation) = (l.file_pieces, l.paths, l.preallocation);
    Ok(ReadyLayout {
        root_path,
        file_pieces,
        paths,
        preallocation,
        any_found,
        stamps,
    })
}

pub(in crate::session) fn open_layout_checked(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<(PathBuf, CacheLayout, bool), EngineError> {
    resolve_with_root(spec, profile, false).map(|(root, layout, _, found)| (root, layout, found))
}

type ResolvedLayout = (PathBuf, CacheLayout, Vec<Option<FileStamp>>, bool);
type ProbeResult = (Vec<PathBuf>, Vec<Option<FileStamp>>, bool);

fn resolve_with_root(
    spec: LayoutSpec,
    profile: PrivacyProfile,
    create_missing: bool,
) -> Result<ResolvedLayout, EngineError> {
    if let Some(base_dir) = root::open_optional_root(&spec.base, profile)? {
        let (paths, stamps, any) =
            probe_paths(&base_dir, &spec.paths, &spec.missing_part, profile)?;
        if any || spec.download_dir.is_none() {
            return Ok(finish_resolved(spec, None, base_dir, paths, stamps, any));
        }
        if let Some(dl_path) = spec.download_dir.as_deref()
            && let Some(dl_dir) = open_secondary_root(dl_path, profile)?
        {
            let (dl_paths, dl_stamps, dl_any) =
                probe_paths(&dl_dir, &spec.paths, &spec.missing_part, profile)?;
            if dl_any {
                let rp = dl_path.to_path_buf();
                return Ok(finish_resolved(
                    spec,
                    Some(rp),
                    dl_dir,
                    dl_paths,
                    dl_stamps,
                    true,
                ));
            }
        }
        return Ok(finish_resolved(spec, None, base_dir, paths, stamps, false));
    }
    if let Some(dl_path) = spec.download_dir.as_deref()
        && let Some(dl_dir) = open_secondary_root(dl_path, profile)?
    {
        let (dl_paths, dl_stamps, dl_any) =
            probe_paths(&dl_dir, &spec.paths, &spec.missing_part, profile)?;
        if dl_any {
            let rp = dl_path.to_path_buf();
            return Ok(finish_resolved(
                spec,
                Some(rp),
                dl_dir,
                dl_paths,
                dl_stamps,
                true,
            ));
        }
    }
    let dir = if create_missing {
        root::open_or_create_root(&spec.base, profile)?
    } else {
        root::open_existing_ancestor(&spec.base, profile)?
    };
    let paths = missing_paths(&spec.paths, &spec.missing_part);
    let stamps = vec![None; spec.paths.len()];
    Ok(finish_resolved(spec, None, dir, paths, stamps, false))
}

fn open_secondary_root(
    path: &Path,
    profile: PrivacyProfile,
) -> Result<Option<ConfinedDir>, EngineError> {
    match ConfinedDir::open_root(path, profile) {
        Ok(dir) => Ok(Some(dir)),
        Err(e) if is_fatal(&e) => Err(e),
        Err(_) => Ok(None),
    }
}

fn missing_paths(spec_paths: &[PathBuf], missing_part: &[bool]) -> Vec<PathBuf> {
    spec_paths
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            if is_pad_path(p) {
                PathBuf::new()
            } else if missing_part.get(idx).copied().unwrap_or(false) {
                with_part_suffix(p)
            } else {
                p.clone()
            }
        })
        .collect()
}

fn finish_resolved(
    spec: LayoutSpec,
    override_root: Option<PathBuf>,
    root: ConfinedDir,
    paths: Vec<PathBuf>,
    stamps: Vec<Option<FileStamp>>,
    any_found: bool,
) -> ResolvedLayout {
    let rp = override_root.unwrap_or(spec.base);
    let layout = CacheLayout {
        root,
        file_pieces: spec.pieces,
        paths,
        preallocation: spec.preallocation,
    };
    (rp, layout, stamps, any_found)
}

fn is_fatal(e: &EngineError) -> bool {
    matches!(e, EngineError::PathEscape(_))
        || matches!(e, EngineError::Io(io) if io.kind() == std::io::ErrorKind::PermissionDenied)
}

fn is_fatal_torrent(e: &TorrentError) -> bool {
    matches!(e, TorrentError::Storage(inner) if is_fatal(inner))
}

fn fatal_error(e: TorrentError) -> EngineError {
    match e {
        TorrentError::Storage(inner) => inner,
        other => EngineError::Io(std::io::Error::other(other.to_string())),
    }
}

fn find_file_stamp(
    dir: &ConfinedDir,
    path: &Path,
    profile: PrivacyProfile,
) -> Result<Option<(PathBuf, FileStamp)>, TorrentError> {
    let opts = crate::disk::FileOpenOptions::new(nix::fcntl::OFlag::O_RDONLY, 0);
    for cand in [path.to_path_buf(), with_part_suffix(path)] {
        match dir.open_file(&cand, opts, profile) {
            Ok((file, _)) => {
                let meta = file.metadata().map_err(EngineError::from)?;
                return Ok(Some((cand, FileStamp::from_meta(&meta))));
            }
            Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        }
    }
    Ok(None)
}

fn probe_paths(
    dir: &ConfinedDir,
    spec_paths: &[PathBuf],
    missing_part: &[bool],
    profile: PrivacyProfile,
) -> Result<ProbeResult, EngineError> {
    let mut any_found = false;
    let mut paths = Vec::with_capacity(spec_paths.len());
    let mut stamps = Vec::with_capacity(spec_paths.len());
    for (idx, p) in spec_paths.iter().enumerate() {
        if is_pad_path(p) {
            paths.push(PathBuf::new());
            stamps.push(None);
            continue;
        }
        let miss = || {
            if missing_part.get(idx).copied().unwrap_or(false) {
                with_part_suffix(p)
            } else {
                p.clone()
            }
        };
        match find_file_stamp(dir, p, profile) {
            Ok(Some((found, stamp))) => {
                any_found = true;
                paths.push(found);
                stamps.push(Some(stamp));
            }
            Ok(None) => {
                paths.push(miss());
                stamps.push(None);
            }
            Err(TorrentError::Storage(EngineError::PathEscape(_)))
                if is_plain_dir(dir, p, profile) =>
            {
                paths.push(p.clone());
                stamps.push(None);
            }
            Err(e) if is_fatal_torrent(&e) => return Err(fatal_error(e)),
            Err(_) => {
                paths.push(miss());
                stamps.push(None);
            }
        }
    }
    Ok((paths, stamps, any_found))
}

fn is_plain_dir(dir: &ConfinedDir, p: &Path, profile: PrivacyProfile) -> bool {
    let mut cur = match dir.try_clone() {
        Ok(c) => c,
        Err(_) => return false,
    };
    let mut it = p.components().peekable();
    while let Some(c) = it.next() {
        let name = c.as_os_str();
        if it.peek().is_some() {
            cur = match cur.open_subdir(name, profile) {
                Ok(n) => n,
                Err(_) => return false,
            };
        } else {
            return cur
                .stat_entry(name, false)
                .is_ok_and(|st| SFlag::from_bits_truncate(st.st_mode) == SFlag::S_IFDIR);
        }
    }
    false
}
