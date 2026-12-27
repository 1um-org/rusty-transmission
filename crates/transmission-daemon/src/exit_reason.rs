//! Why the last run exited, carried to the next one for telemetry
//! (`process.prev_exit_reason`).

use std::fs;
use std::path::Path;

const FILE: &str = "last-exit-reason";
const NETNS_REJOIN: &str = "netns_rejoin";

/// Records that this run exits to re-join the VPN sidecar's network namespace.
pub fn record_netns_rejoin(config_dir: &Path) {
    if let Err(error) = fs::write(config_dir.join(FILE), NETNS_REJOIN) {
        log::warn!("Could not record the exit reason: {error}");
    }
}

/// Consumes the previous run's record: 1 for `netns_rejoin`, otherwise 0.
pub fn take(config_dir: &Path) -> u64 {
    let path = config_dir.join(FILE);
    let Ok(text) = fs::read_to_string(&path) else {
        return 0;
    };
    if let Err(error) = fs::remove_file(&path) {
        log::warn!("Could not clear the exit reason: {error}");
    }
    u64::from(text.trim() == NETNS_REJOIN)
}

#[cfg(test)]
mod tests {
    use super::{record_netns_rejoin, take};
    use crate::temp_root::unique_temp_root;

    #[test]
    fn record_is_reported_once() -> Result<(), Box<dyn std::error::Error>> {
        let dir = unique_temp_root("tr-exit-reason");
        std::fs::create_dir_all(&dir)?;
        assert_eq!(take(&dir), 0);
        record_netns_rejoin(&dir);
        assert_eq!(take(&dir), 1);
        assert_eq!(take(&dir), 0);
        std::fs::remove_dir(&dir)?;
        Ok(())
    }
}
