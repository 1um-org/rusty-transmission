//! Resolve torrent file layouts against the on-disk download root.

use std::path::{Path, PathBuf};

use nix::sys::stat::SFlag;

use tr_codec::geometry::FilePieceMap;

use crate::disk::ConfinedDir;
use crate::disk::prealloc::Preallocation;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::session::on_io::LayoutSpec;
use crate::session::shutdown::CacheLayout;
use crate::torrent::state::FileStamp;
use crate::torrent::storage_loc::with_part_suffix;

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
    let (root_path, l, stamps, any_found) = resolve_with_root(spec, profile)?;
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
) -> Result<(CacheLayout, bool), EngineError> {
    resolve_with_root(spec, profile).map(|(_, layout, _, found)| (layout, found))
}

type ResolvedLayout = (PathBuf, CacheLayout, Vec<Option<FileStamp>>, bool);
type ProbeResult = (Vec<PathBuf>, Vec<Option<FileStamp>>, bool);

fn resolve_with_root(
    spec: LayoutSpec,
    profile: PrivacyProfile,
) -> Result<ResolvedLayout, EngineError> {
    let dl = match spec.download_dir.as_deref() {
        Some(d) => match ConfinedDir::open_root(d, profile) {
            Ok(f) => Some((d.to_path_buf(), f)),
            Err(e) if is_fatal(&e) => return Err(e),
            Err(_) => None,
        },
        None => None,
    };
    let (rp, root, any_found, paths, stamps) = match dl {
        Some((dp, fd)) => {
            let (paths, stamps, any) = probe_paths(&fd, &spec.paths, &spec.missing_part, profile)?;
            if any {
                (dp, fd, true, paths, stamps)
            } else {
                let root = ConfinedDir::open_root(&spec.base, profile)?;
                let (paths, stamps, any) =
                    probe_paths(&root, &spec.paths, &spec.missing_part, profile)?;
                (spec.base.clone(), root, any, paths, stamps)
            }
        }
        None => {
            let root = ConfinedDir::open_root(&spec.base, profile)?;
            let (paths, stamps, any) =
                probe_paths(&root, &spec.paths, &spec.missing_part, profile)?;
            (spec.base.clone(), root, any, paths, stamps)
        }
    };
    let layout = CacheLayout {
        root,
        file_pieces: spec.pieces,
        paths,
        preallocation: spec.preallocation,
    };
    Ok((rp, layout, stamps, any_found))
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

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use tr_codec::InfoHash;
    use tr_codec::json::Value;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use super::*;
    use crate::session::on_io::{layout_spec, layout_spec_with};
    use crate::torrent::{Torrent, TorrentId, state::TorrentEntry};

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    type TestResult<T = ()> = Result<T, Box<dyn Error>>;

    fn make_entry(dir: &Path) -> TestResult<TorrentEntry> {
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([7u8; 20])),
            name: "sample".into(),
            piece_size: 16_384,
            piece_count: 1,
            pieces: vec![[7u8; 20]],
            total_size: 1024,
            files: vec![TorrentFile {
                path: "sample.bin".into(),
                length: 1024,
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            }],
            ..TorrentMetainfo::default()
        };
        let tor = Torrent::from_metainfo(TorrentId(1), meta)?;
        Ok(TorrentEntry::new(
            tor,
            dir.to_string_lossy().into_owned(),
            None,
            100,
        ))
    }

    fn raw_prealloc(mode: u64) -> Value {
        Value::Object(
            [("preallocation".to_owned(), Value::from(mode))]
                .into_iter()
                .collect(),
        )
    }

    #[test]
    fn layout_preallocation_flows_from_settings_into_resolved_layout() -> TestResult {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-init-layout-{}-{stamp}", std::process::id()));
        fs::create_dir_all(&root)?;
        let _guard = Dir(root.clone());
        let entry = make_entry(&root)?;

        assert_eq!(layout_spec(&entry)?.preallocation, Preallocation::None);
        assert_eq!(
            layout_spec_with(&entry, &Value::Null)?.preallocation,
            Preallocation::Sparse
        );
        for (mode, expected) in [
            (0, Preallocation::None),
            (1, Preallocation::Sparse),
            (2, Preallocation::Full),
            (9, Preallocation::None),
        ] {
            let spec = layout_spec_with(&entry, &raw_prealloc(mode))?;
            assert_eq!(spec.preallocation, expected);
        }

        let full = resolve_layout(
            layout_spec_with(&entry, &raw_prealloc(2))?,
            PrivacyProfile::UpstreamCompat,
        )?;
        assert_eq!(full.preallocation, Preallocation::Full);

        let (sparse, _) = open_layout_checked(
            layout_spec_with(&entry, &raw_prealloc(1))?,
            PrivacyProfile::UpstreamCompat,
        )?;
        assert_eq!(sparse.preallocation, Preallocation::Sparse);
        Ok(())
    }
}
