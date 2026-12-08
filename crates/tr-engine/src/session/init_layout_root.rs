#![forbid(unsafe_code)]

//! Confined root directory probing and auto-creation for torrent layouts.

use std::io;
use std::path::Path;

use crate::disk::ConfinedDir;
use crate::error::EngineError;
use crate::seams::PrivacyProfile;

pub(super) fn open_optional_root(
    path: &Path,
    profile: PrivacyProfile,
) -> Result<Option<ConfinedDir>, EngineError> {
    match ConfinedDir::open_root(path, profile) {
        Ok(dir) => Ok(Some(dir)),
        Err(EngineError::Io(err)) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Opens `path`, creating missing tail directories through the deepest existing ancestor.
pub(in crate::session) fn open_or_create_root(
    path: &Path,
    profile: PrivacyProfile,
) -> Result<ConfinedDir, EngineError> {
    if let Some(dir) = open_optional_root(path, profile)? {
        return Ok(dir);
    }
    if !path.is_absolute() {
        return Err(EngineError::PathEscape(path.to_path_buf()));
    }
    for ancestor in path.ancestors().skip(1) {
        if let Some(dir) = open_optional_root(ancestor, profile)? {
            let rel = path
                .strip_prefix(ancestor)
                .map_err(|_| EngineError::PathEscape(path.to_path_buf()))?;
            return dir.create_subdir_all(rel, profile);
        }
    }
    Err(EngineError::Io(io::Error::new(
        io::ErrorKind::NotFound,
        "missing root directory",
    )))
}

/// Opens the deepest existing ancestor of `path` without modifying the filesystem.
pub(super) fn open_existing_ancestor(
    path: &Path,
    profile: PrivacyProfile,
) -> Result<ConfinedDir, EngineError> {
    for ancestor in path.ancestors().skip(1) {
        let probe = if ancestor.as_os_str().is_empty() {
            Path::new(".")
        } else {
            ancestor
        };
        if let Some(dir) = open_optional_root(probe, profile)? {
            return Ok(dir);
        }
    }
    ConfinedDir::open_root(Path::new("/"), profile)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use tr_codec::InfoHash;
    use tr_codec::json::Value;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use super::open_or_create_root;
    use crate::disk::prealloc::Preallocation;
    use crate::seams::PrivacyProfile;
    use crate::session::on_io::{
        layout_spec, layout_spec_with, open_layout_checked, resolve_layout,
    };
    use crate::torrent::{Torrent, TorrentId, state::TorrentEntry};

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    type TestResult<T = ()> = Result<T, Box<dyn Error>>;

    fn temp_root(tag: &str) -> TestResult<Dir> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let root = std::env::temp_dir().canonicalize()?.join(format!(
            "tr-init-layout-{tag}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&root)?;
        Ok(Dir(root))
    }

    fn make_entry(dir: &Path, inc: Option<&Path>) -> TestResult<TorrentEntry> {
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
            inc.map(|p| p.to_string_lossy().into_owned()),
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
        let guard = temp_root("prealloc")?;
        let entry = make_entry(&guard.0, None)?;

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

        let (_, sparse, _) = open_layout_checked(
            layout_spec_with(&entry, &raw_prealloc(1))?,
            PrivacyProfile::UpstreamCompat,
        )?;
        assert_eq!(sparse.preallocation, Preallocation::Sparse);
        Ok(())
    }

    #[test]
    fn incomplete_dir_is_probed_before_download_dir() -> TestResult {
        let guard = temp_root("inc-first")?;
        let (dl, inc) = (guard.0.join("dl"), guard.0.join("inc"));
        fs::create_dir_all(&dl)?;
        fs::create_dir_all(&inc)?;
        fs::write(dl.join("sample.bin"), vec![1u8; 1024])?;
        fs::write(inc.join("sample.bin.part"), vec![2u8; 1024])?;
        let entry = make_entry(&dl, Some(&inc))?;

        let ready = resolve_layout(layout_spec(&entry)?, PrivacyProfile::UpstreamCompat)?;
        assert!(ready.any_found);
        assert_eq!(ready.root_path, inc);
        assert_eq!(ready.paths, vec![PathBuf::from("sample.bin.part")]);

        fs::remove_file(inc.join("sample.bin.part"))?;
        let fallback = resolve_layout(layout_spec(&entry)?, PrivacyProfile::UpstreamCompat)?;
        assert!(fallback.any_found);
        assert_eq!(fallback.root_path, dl);
        assert_eq!(fallback.paths, vec![PathBuf::from("sample.bin")]);
        Ok(())
    }

    #[test]
    fn missing_root_is_readonly_for_verify_and_autocreated_for_resolve() -> TestResult {
        let guard = temp_root("missing-root")?;
        let missing = guard.0.join("nested/category/dl");
        let entry = make_entry(&missing, None)?;

        let (_, _, found) =
            open_layout_checked(layout_spec(&entry)?, PrivacyProfile::UpstreamCompat)?;
        assert!(!found);
        assert!(!missing.exists(), "read-only verify must not create dirs");

        let ready = resolve_layout(layout_spec(&entry)?, PrivacyProfile::UpstreamCompat)?;
        assert!(!ready.any_found);
        assert_eq!(ready.root_path, missing);
        assert!(missing.is_dir(), "resolve_layout must create missing root");

        let _ = open_or_create_root(&guard.0.join("extra/sub"), PrivacyProfile::VpnStrict)?;
        assert!(guard.0.join("extra/sub").is_dir());
        Ok(())
    }

    #[test]
    fn load_blocklist_preserves_v4_and_v6_ranges() -> TestResult {
        use crate::disk::ConfinedDir;
        use crate::seams::{EnvMode, StorageRoots};
        use crate::session::EngineConfig;
        let guard = temp_root("blocklist")?;
        fs::write(guard.0.join("a.txt"), b"v4:10.0.0.1-10.0.0.10\n")?;
        fs::write(guard.0.join("b.txt"), b"v6:2001:db8::1-2001:db8::ff\n")?;
        let dir = ConfinedDir::open_root(&guard.0, PrivacyProfile::UpstreamCompat)?;
        let env = EnvMode::Fixed(Default::default());
        let cfg = EngineConfig {
            raw_settings: tr_codec::json::parse(br#"{"blocklist_enabled":true}"#)?,
            config_dir: guard.0.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots: StorageRoots::new(&guard.0, None, None, &env)?,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let list = crate::session::init::load_blocklist(&dir, &cfg)?;
        assert!(list.is_enabled() && list.is_blocked("10.0.0.5".parse()?));
        assert!(list.is_blocked("2001:db8::42".parse()?));
        assert!(!list.is_blocked("2001:db8::100".parse()?));
        Ok(())
    }
}
