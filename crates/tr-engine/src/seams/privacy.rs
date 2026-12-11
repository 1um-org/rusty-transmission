use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::EnvMode;
use crate::error::EngineError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrivacyProfile {
    #[default]
    UpstreamCompat,
    VpnStrict,
    /// `VpnStrict` inside a VPN sidecar's network namespace: the tunnel is the only route, so DHT
    /// may run without an explicit bind address. Every other strict rule still applies.
    VpnNetns,
}

impl PrivacyProfile {
    pub const fn is_strict(self) -> bool {
        matches!(self, Self::VpnStrict | Self::VpnNetns)
    }

    /// DHT is allowed on unspecified binds (the namespace confines it to the tunnel).
    pub const fn allows_unbound_dht(self) -> bool {
        matches!(self, Self::VpnNetns)
    }
}

#[derive(Clone, Debug, Default)]
pub struct StorageRoots {
    roots: Vec<PathBuf>,
    config_dir: Option<PathBuf>,
}

impl StorageRoots {
    pub fn new(
        download: &Path,
        incomplete: Option<&Path>,
        watch: Option<&Path>,
        env: &EnvMode,
    ) -> Result<Self, EngineError> {
        let extras = env.var_os("TR_ALLOWED_FILE_ROOTS");
        let extras = extras
            .as_deref()
            .filter(|value| !value.is_empty())
            .into_iter()
            .flat_map(std::env::split_paths)
            .filter(|path| !path.as_os_str().is_empty());
        let mut roots = Vec::new();
        for path in [Some(download), incomplete, watch]
            .into_iter()
            .flatten()
            .map(Path::to_path_buf)
            .chain(extras)
        {
            check_absolute(&path)?;
            check_components(&path, false)?;
            if !roots.contains(&path) {
                roots.push(path);
            }
        }
        Ok(Self {
            roots,
            config_dir: None,
        })
    }

    /// Exclude a custom configuration directory even when it sits inside a storage root.
    pub fn with_config_dir(mut self, config_dir: &Path) -> Result<Self, EngineError> {
        check_absolute(config_dir)?;
        check_components(config_dir, false)?;
        self.config_dir = Some(config_dir.to_path_buf());
        Ok(self)
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    pub fn validate(&self, path: &Path) -> Result<ValidatedRootPath, EngineError> {
        check_absolute(path)?;
        let excluded = [Some(Path::new("/config")), self.config_dir.as_deref()];
        if excluded
            .into_iter()
            .flatten()
            .any(|excl| path.starts_with(excl) || excl.starts_with(path))
        {
            return Err(escape(path));
        }
        let root = self
            .roots
            .iter()
            .filter(|root| path.starts_with(root))
            .max_by_key(|root| root.components().count())
            .ok_or_else(|| escape(path))?;
        check_components(path, true)?;
        Ok(ValidatedRootPath {
            path: path.to_path_buf(),
            root: root.clone(),
        })
    }
}

/// A path under a startup root. Open it with the confined storage APIs so the component
/// checks are enforced again at the point of use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedRootPath {
    path: PathBuf,
    root: PathBuf,
}

impl ValidatedRootPath {
    pub fn as_path(&self) -> &Path {
        &self.path
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn into_path_buf(self) -> PathBuf {
        self.path
    }
}

impl AsRef<Path> for ValidatedRootPath {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

fn escape(path: &Path) -> EngineError {
    EngineError::PathEscape(path.to_path_buf())
}

fn check_absolute(path: &Path) -> Result<(), EngineError> {
    if !path.is_absolute()
        || path.as_os_str().as_encoded_bytes().contains(&0)
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(escape(path));
    }
    Ok(())
}

/// Check existing components first. A missing tail may legitimately be created by a caller.
fn check_components(path: &Path, allow_file: bool) -> Result<(), EngineError> {
    let mut cursor = PathBuf::from("/");
    let mut components = path.components().peekable();
    while let Some(part) = components.next() {
        let Component::Normal(name) = part else {
            continue;
        };
        cursor.push(name);
        match fs::symlink_metadata(&cursor) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(metadata)
                if allow_file && components.peek().is_none() && regular_unlinked(&metadata) => {}
            Ok(_) => return Err(escape(path)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => break,
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

fn regular_unlinked(metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt as _;

    metadata.is_file() && metadata.nlink() <= 1
}
