//! Resolve torrent file layouts against the on-disk download root.

use std::path::PathBuf;

use tr_codec::geometry::FilePieceMap;

use crate::disk::ConfinedDir;
use crate::disk::prealloc::Preallocation;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::session::on_io::LayoutSpec;
use crate::session::shutdown::CacheLayout;
use crate::torrent::storage_loc::find_file;

#[derive(Clone)]
pub(in crate::session) struct ReadyLayout {
    pub(in crate::session) root_path: PathBuf,
    pub(in crate::session) file_pieces: FilePieceMap,
    pub(in crate::session) paths: Vec<PathBuf>,
    pub(in crate::session) preallocation: Preallocation,
    pub(in crate::session) any_found: bool,
}

pub(in crate::session) fn resolve_layout(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<ReadyLayout, EngineError> {
    let (root_path, l, any_found) = resolve_with_root(spec, profile)?;
    let (file_pieces, paths, preallocation) = (l.file_pieces, l.paths, l.preallocation);
    Ok(ReadyLayout {
        root_path,
        file_pieces,
        paths,
        preallocation,
        any_found,
    })
}

pub(in crate::session) fn open_layout_checked(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<(CacheLayout, bool), EngineError> {
    resolve_with_root(spec, profile).map(|(_, layout, found)| (layout, found))
}

fn resolve_with_root(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<(PathBuf, CacheLayout, bool), EngineError> {
    let probe = |dir: &ConfinedDir, p: &PathBuf| find_file(dir, p, profile);
    let dl = match spec.download_dir.as_deref() {
        Some(d) => match ConfinedDir::open_root(d, profile) {
            Ok(f) => Some((d.to_path_buf(), f)),
            Err(e) if is_fatal(&e) => return Err(e),
            Err(_) => None,
        },
        None => None,
    };
    let (rp, root) = match dl {
        Some((dp, fd)) if has_any(&fd, &spec.paths, &probe)? => (dp, fd),
        _ => (
            spec.base.clone(),
            ConfinedDir::open_root(&spec.base, profile)?,
        ),
    };
    let mut any_found = false;
    let mut paths = Vec::with_capacity(spec.paths.len());
    for p in spec.paths {
        match probe(&root, &p) {
            Ok(Some(found)) => {
                any_found = true;
                paths.push(found);
            }
            Ok(None) => paths.push(p),
            Err(e) if is_fatal_torrent(&e) => return Err(fatal_error(e)),
            Err(_) => paths.push(p),
        }
    }
    let layout = CacheLayout {
        root,
        file_pieces: spec.pieces,
        paths,
        preallocation: Default::default(),
    };
    Ok((rp, layout, any_found))
}

fn is_fatal(e: &EngineError) -> bool {
    match e {
        EngineError::PathEscape(_) => true,
        EngineError::Io(io) => io.kind() == std::io::ErrorKind::PermissionDenied,
        _ => false,
    }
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

type Probe<'a> = dyn Fn(&ConfinedDir, &PathBuf) -> Result<Option<PathBuf>, TorrentError> + 'a;

fn has_any(dir: &ConfinedDir, paths: &[PathBuf], probe: &Probe<'_>) -> Result<bool, EngineError> {
    for p in paths {
        match probe(dir, p) {
            Ok(Some(_)) => return Ok(true),
            Err(e) if is_fatal_torrent(&e) => return Err(fatal_error(e)),
            _ => {}
        }
    }
    Ok(false)
}
