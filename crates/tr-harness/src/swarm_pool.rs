//! Bounded subnet leases for the expensive swarm matrix.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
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
            if matches!(case.kind, Kind::SpeedDown | Kind::SpeedUp) {
                solo.push(job);
            } else {
                pooled.push(job);
            }
            index += 1;
        }
    }
    pooled.sort_by_key(|(case, round, _)| std::cmp::Reverse(weight(*case, *round)));
    run_pool(&root, &pooled)?;
    for (case, round, index) in solo {
        run_job(&root, case, round, index, 0)?;
    }
    Ok(())
}

fn run_pool(root: &Path, jobs: &[Job]) -> Result<()> {
    let queue = Arc::new(Mutex::new(VecDeque::from(jobs.to_vec())));
    let failures = Arc::new(Mutex::new(Vec::new()));
    thread::scope(|scope| {
        for subnet in 1..=4u8 {
            let queue = Arc::clone(&queue);
            let failures = Arc::clone(&failures);
            scope.spawn(move || {
                loop {
                    let job = queue.lock().expect("swarm queue poisoned").pop_front();
                    let Some((case, round, index)) = job else {
                        break;
                    };
                    if let Err(error) = run_job(root, case, round, index, subnet) {
                        failures
                            .lock()
                            .expect("swarm failures poisoned")
                            .push(error);
                    }
                }
            });
        }
    });
    let failures = Arc::try_unwrap(failures)
        .expect("swarm workers joined")
        .into_inner()
        .expect("swarm failures poisoned");
    failures.into_iter().next().map_or(Ok(()), Err)
}

fn run_job(root: &Path, case: Case, round: Round, index: usize, subnet: u8) -> Result<()> {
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
    let result = super::transfer::run_round(&name, &work, case, round, index, subnet)
        .map_err(|error| fail(format!("{} round {}: {error}", case.name, index + 1)));
    let cleanup = fs::remove_dir_all(&work);
    result?;
    cleanup?;
    Ok(())
}

fn weight(case: Case, round: Round) -> usize {
    let peers = round.seeders.len() + round.leechers.len();
    let payload = match round.trace {
        super::matrix::Trace::Payload(size) if size == super::matrix::Payload::Multi => 7,
        _ => 1,
    };
    payload * peers + usize::from(matches!(case.kind, Kind::Encryption | Kind::Transport)) * 10
}
