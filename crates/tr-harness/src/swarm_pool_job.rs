//! Per-round input sizing, pool budgets, round selection and temp runner.
use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

use super::data::PayloadCache;
use super::matrix::{Case, Round};
use super::{Result, ensure, fail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PoolBudget {
    pub workers: usize,
    pub max_containers: usize,
    pub subnets: u8,
}

pub(super) struct PoolEnv<'a> {
    pub root: &'a Path,
    pub cache: &'a PayloadCache,
    pub product_platform: &'a str,
}

pub(super) fn heavy_budget() -> Result<PoolBudget> {
    let workers = env_usize("TR_SWARM_JOBS", 6, 1, 10)?;
    let max_containers = env_usize("TR_SWARM_MAX_CONTAINERS", 18, 5, 32)?;
    let subnets = (workers + 4).min(20) as u8;
    Ok(PoolBudget {
        workers,
        max_containers,
        subnets,
    })
}

pub(super) fn speed_budget() -> Result<PoolBudget> {
    let workers = env_usize("TR_SWARM_SPEED_JOBS", 2, 1, 6)?;
    let max_containers = workers * 4;
    let subnets = (workers + 3).min(12) as u8;
    Ok(PoolBudget {
        workers,
        max_containers,
        subnets,
    })
}

pub(super) fn speed_pool_startup(rounds: usize, active: usize, configured: usize) -> String {
    format!("swarm speed pool: rounds={rounds} workers={active} TR_SWARM_SPEED_JOBS={configured}")
}

pub(super) fn speed_pool_error(
    err: &crate::HarnessError,
    active: usize,
    configured: usize,
) -> crate::HarnessError {
    fail(format!(
        "{err} (workers={active} TR_SWARM_SPEED_JOBS={configured})"
    ))
}

pub(super) fn selected_round(cases: &[Case]) -> Result<Option<usize>> {
    match std::env::var("TR_SWARM_ROUND") {
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(err) => Err(fail(format!("TR_SWARM_ROUND is not valid UTF-8: {err}"))),
        Ok(raw) => parse_selected_round(&raw, cases).map(Some),
    }
}

fn env_usize(name: &str, default: usize, min: usize, max: usize) -> Result<usize> {
    match std::env::var(name) {
        Err(std::env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(fail(format!("{name} is not valid UTF-8: {err}"))),
        Ok(raw) => parse_clamped_usize(name, &raw, min, max),
    }
}

fn parse_clamped_usize(name: &str, raw: &str, min: usize, max: usize) -> Result<usize> {
    let value = raw.trim().parse::<usize>().map_err(|_| {
        fail(format!(
            "{name} must be an integer ({min}..={max}), got {raw:?}"
        ))
    })?;
    Ok(value.clamp(min, max))
}

fn parse_selected_round(raw: &str, cases: &[Case]) -> Result<usize> {
    let round = raw
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|&n| n >= 1)
        .ok_or_else(|| {
            fail(format!(
                "TR_SWARM_ROUND must be a 1-based positive integer, got {raw:?}"
            ))
        })?;
    ensure(
        cases.len() == 1,
        format!(
            "TR_SWARM_ROUND={round} requires selecting exactly one scenario (got {})",
            cases.len()
        ),
    )?;
    let Some(case) = cases.first() else {
        return Err(fail(
            "TR_SWARM_ROUND requires selecting exactly one scenario",
        ));
    };
    let total = case.rounds().len();
    ensure(
        round <= total,
        format!(
            "TR_SWARM_ROUND={round} is out of range for {} (1..={total})",
            case.name
        ),
    )?;
    Ok(round - 1)
}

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
    env: &PoolEnv<'_>,
    (case, round, index): (Case, Round, usize),
    subnet: u8,
    scope: &'scope std::thread::Scope<'scope, 'env>,
    sender: mpsc::Sender<super::teardown::Ticket>,
) -> Result<()> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(std::io::Error::other)?;
    let name = format!(
        "trswarm-{}-{:x}-s{subnet}",
        std::process::id(),
        stamp.as_nanos()
    );
    let work = env.root.join(&name);
    fs::create_dir(&work)?;
    let result = super::transfer::run_round(
        &name,
        &work,
        (case, round, index, subnet),
        env,
        scope,
        sender,
    )
    .map_err(|error| fail(format!("{} round {}: {error}", case.name, index + 1)));
    let cleanup = fs::remove_dir_all(&work);
    result?;
    cleanup?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::swarm::matrix::CASES;

    #[test]
    fn budget_and_round_parsing_fail_closed() -> Result<()> {
        assert_eq!(parse_clamped_usize("X", "0", 1, 10)?, 1);
        assert_eq!(parse_clamped_usize("X", "99", 1, 10)?, 10);
        assert_eq!(parse_clamped_usize("X", " 6 ", 1, 10)?, 6);
        assert!(parse_clamped_usize("X", "abc", 1, 10).is_err());

        let speed = CASES
            .iter()
            .find(|c| c.name == "u8-speed-down")
            .copied()
            .ok_or_else(|| fail("missing u8-speed-down"))?;
        assert_eq!(parse_selected_round("15", &[speed])?, 14);
        assert!(parse_selected_round("0", &[speed]).is_err());
        assert!(parse_selected_round("22", &[speed]).is_err());
        assert!(parse_selected_round("1", &[]).is_err());
        assert!(parse_selected_round("1", &CASES).is_err());

        let start = speed_pool_startup(42, 2, 2);
        assert!(start.contains("workers=2") && start.contains("TR_SWARM_SPEED_JOBS=2"));
        let err = speed_pool_error(&fail("u8-speed-down round 21: rate drift"), 2, 2).to_string();
        assert!(
            err.contains("u8-speed-down round 21")
                && err.contains("workers=2")
                && err.contains("TR_SWARM_SPEED_JOBS=2")
        );
        Ok(())
    }
}
