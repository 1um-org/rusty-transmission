//! Helpers shared by the unit tests in `src/lib.rs` and the integration tests in `cli.rs`.

use std::fs;
use std::path::{Path, PathBuf};

/// The real `upstream/` checkout, canonicalised.
pub fn upstream_dir() -> PathBuf {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../upstream"))
        .expect("upstream/ checkout is present")
}
