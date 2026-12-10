//! Unique scratch paths under the system temp folder.
#![allow(
    clippy::disallowed_types,
    reason = "a process-wide counter is what makes the names unique"
)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEQ: AtomicU64 = AtomicU64::new(0);

/// Returns `<temp>/<prefix>-<pid>-<seq>-<nanos>` without creating it.
///
/// The process-wide sequence keeps names distinct when the clock is coarse
/// (macOS reports microseconds), so parallel callers never share a path.
/// The temp folder is canonicalized when possible.
pub fn unique_temp_root(prefix: &str) -> PathBuf {
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let base = std::env::temp_dir();
    let base = base.canonicalize().unwrap_or(base);
    base.join(format!("{prefix}-{}-{seq}-{nanos}", std::process::id()))
}
