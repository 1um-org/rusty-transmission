use std::path::PathBuf;

fn upstream_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("TR_UPSTREAM_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("upstream")
}

/// Returns the path to upstream `tests/libtransmission/assets`.
pub fn assets_dir() -> PathBuf {
    upstream_root()
        .join("tests")
        .join("libtransmission")
        .join("assets")
}

/// Returns the path to upstream `tests/utils/assets`.
pub fn utils_assets_dir() -> PathBuf {
    upstream_root()
        .join("tests")
        .join("utils")
        .join("assets")
}

/// Reads an asset file from [`assets_dir`].
pub fn asset(name: &str) -> Result<Vec<u8>, String> {
    let path = assets_dir().join(name);
    std::fs::read(&path).map_err(|err| format!("failed to read asset {}: {err}", path.display()))
}

/// Reads an asset file from [`utils_assets_dir`].
pub fn utils_asset(name: &str) -> Result<Vec<u8>, String> {
    let path = utils_assets_dir().join(name);
    std::fs::read(&path)
        .map_err(|err| format!("failed to read utils asset {}: {err}", path.display()))
}
