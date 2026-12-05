//! Verify scenario: corrupt a downloaded file, verify drops it, re-download restores it.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::matrix::Node;
use super::runtime::{DOWNLOADS, Swarm, wait};
use super::transfer::{entry, verify_files};
use super::{Data, Result, fail};

pub(super) fn verify_corrupt(
    swarm: &Swarm<'_, '_>,
    node: Node,
    work: &Path,
    data: &Data,
) -> Result<()> {
    let (path, _) = data
        .files
        .first()
        .ok_or_else(|| fail("verify fixture missing"))?;
    let remote = format!("{DOWNLOADS}/{path}");
    super::storage::action(swarm, node, data, "torrent_stop")?;
    wait(Duration::from_secs(15), || {
        Ok(entry(swarm, node, data, &["status"])?.get("status") == Some(&json!(0)))
    })?;
    let local = work.join("flip");
    swarm.pull(node, &remote, &local)?;
    let mut bytes = fs::read(&local)?;
    let first = bytes
        .first_mut()
        .ok_or_else(|| fail("verify fixture file is empty"))?;
    *first ^= 0xff;
    fs::write(&local, &bytes)?;
    swarm.push(node, &local, &remote)?;
    fs::remove_file(&local)?;
    super::storage::action(swarm, node, data, "torrent_verify")?;
    wait(Duration::from_secs(45), || {
        let row = entry(swarm, node, data, &["status", "have_valid"])?;
        Ok(row.get("status") == Some(&json!(0))
            && row
                .get("have_valid")
                .and_then(Value::as_u64)
                .is_some_and(|have| have < data.size))
    })?;
    super::storage::action(swarm, node, data, "torrent_start")?;
    wait(Duration::from_secs(120), || {
        let row = entry(swarm, node, data, &["have_valid"])?;
        Ok(row.get("have_valid") == Some(&json!(data.size)))
    })?;
    verify_files(swarm, node, work, DOWNLOADS, data)
}
