//! Bounded subnet leases for the expensive swarm matrix.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use super::matrix::{Case, Kind, Round};
use super::{Result, fail};

type Job = (Case, Round, usize);

pub(super) fn run_cases(cases: &[Case]) -> Result<()> {
    let root = std::env::var_os("RUSTY_SHARED_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .canonicalize()?;
    let mut pooled = Vec::new();
    let mut solo = Vec::new();
    let mut index = 0;
    for &case in cases {
        for round in case.rounds() {
            let job = (case, round, index);
            if matches!(case.kind, Kind::SpeedDown | Kind::SpeedUp) { solo.push(job); } else { pooled.push(job); }
            index += 1;
        }
    }
    pooled.sort_by_key(|(case, round, _)| std::cmp::Reverse(weight(*case, *round)));
    run_pool(&root, &pooled)?;
    for (case, round, index) in solo { run_job(&root, case, round, index, 0)?; }
    Ok(())
}

fn run_pool(root: &Path, jobs: &[Job]) -> Result<()> {
    let mut senders = Vec::new();
    let (results, receive) = mpsc::channel();
    thread::scope(|scope| {
        for subnet in 1..=4u8 {
            let (sender, receiver) = mpsc::channel();
            senders.push(sender);
            let results = results.clone();
            scope.spawn(move || {
                while let Ok((case, round, index)) = receiver.recv() {
                    let result = run_job(root, case, round, index, subnet);
                    let failed = result.is_err();
                    let _ = results.send(result);
                    if failed { break; }
                }
            });
        }
        for (index, job) in jobs.iter().copied().enumerate() {
            if senders[index % senders.len()].send(job).is_err() { break; }
        }
        drop(senders);
        drop(results);
    });
    for result in receive { result?; }
    Ok(())
}

fn run_job(root: &Path, case: Case, round: Round, index: usize, subnet: u8) -> Result<()> {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(std::io::Error::other)?;
    let name = format!("trswarm-{}-{:x}-s{subnet}", std::process::id(), stamp.as_nanos());
    let work = root.join(&name);
    fs::create_dir(&work)?;
    let result = super::transfer::run_round(&name, &work, case, round, index, subnet)
        .map_err(|error| fail(format!("{} round {}: {error}", case.name, index + 1)));
    let cleanup = fs::remove_dir_all(&work);
    result?;
    cleanup?;
    Ok(())
}

fn weight(case: Case, round: Round) -> usize {
    let peers = round.seeders.len() + round.leechers.len();
    let payload = match round.trace { super::matrix::Trace::Payload(size) if size == super::matrix::Payload::Multi => 7, _ => 1 };
    payload * peers + usize::from(matches!(case.kind, Kind::Encryption | Kind::Transport)) * 10
}

