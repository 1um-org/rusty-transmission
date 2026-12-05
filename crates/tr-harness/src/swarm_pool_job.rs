//! Per-round input sizing and temporary directory runner.
use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

use super::matrix::{Case, Round};
use super::{Result, fail};

pub(super) fn container_cost(round: Round) -> usize {
    let mut nodes = Vec::new();
    for node in round.seeders.iter().chain(round.leechers) {
        if !nodes.contains(node) {
            nodes.push(*node);
        }
    }
    nodes.len() + 1
}

pub(super) fn run_job<'scope, 'env: 'scope>(
    root: &Path,
    case: Case,
    round: Round,
    index: usize,
    subnet: u8,
    scope: &'scope std::thread::Scope<'scope, 'env>,
    sender: mpsc::Sender<super::teardown::Ticket>,
) -> Result<()> {
    (|| {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(std::io::Error::other)?;
        let name = format!(
            "trswarm-{}-{:x}-s{subnet}",
            std::process::id(),
            stamp.as_nanos()
        );
        let work = root.join(&name);
        fs::create_dir(&work)?;
        let result =
            super::transfer::run_round(&name, &work, (case, round, index, subnet), scope, sender)
                .map_err(|error| fail(format!("{} round {}: {error}", case.name, index + 1)));
        let cleanup = fs::remove_dir_all(&work);
        result?;
        cleanup?;
        Ok(())
    })()
}
