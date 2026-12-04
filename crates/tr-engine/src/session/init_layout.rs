//! Resolve torrent file layouts against the on-disk download root.

use std::path::PathBuf;

use tr_codec::geometry::FilePieceMap;

use crate::disk::ConfinedDir;
use crate::disk::prealloc::Preallocation;
use crate::error::EngineError;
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

pub(in crate::session) fn open_layout(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<CacheLayout, EngineError> {
    open_layout_checked(spec, profile).map(|(layout, _)| layout)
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
    let probe = |dir: &ConfinedDir, p: &PathBuf| find_file(dir, p, profile).ok().flatten();
    let dl = spec.download_dir.as_deref().and_then(|d| {
        ConfinedDir::open_root(d, profile)
            .ok()
            .map(|f| (d.to_path_buf(), f))
    });
    let (rp, root) = match dl {
        Some((dp, fd)) if spec.paths.iter().any(|p| probe(&fd, p).is_some()) => (dp, fd),
        _ => (
            spec.base.clone(),
            ConfinedDir::open_root(&spec.base, profile)?,
        ),
    };
    let mut any_found = false;
    let paths = spec
        .paths
        .into_iter()
        .map(|p| match probe(&root, &p) {
            Some(found) => {
                any_found = true;
                found
            }
            None => p,
        })
        .collect();
    let layout = CacheLayout {
        root,
        file_pieces: spec.pieces,
        paths,
        preallocation: Default::default(),
    };
    Ok((rp, layout, any_found))
}
