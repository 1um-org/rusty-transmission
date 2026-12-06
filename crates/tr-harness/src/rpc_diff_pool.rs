//! Dynamic, ordered worker pool for independent RPC groups.

#![allow(clippy::disallowed_types)]

use std::cmp::Reverse;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

use tr_engine::EnvMode;

use crate::HarnessError;

#[cfg(test)]
use super::Inputs;
use super::http_client::Client;
use super::live::{Container, Sandbox};
use super::{Case, Profile, error};
use crate::oracle::Target;

const DEFAULT_WORKERS: usize = 3;
const MAX_WORKERS: usize = 6;

#[derive(Clone, Copy)]
pub(super) struct Task<'a> {
    pub(super) profile_idx: usize,
    pub(super) profile: Profile,
    pub(super) group_idx: usize,
    pub(super) group: &'a [Case],
}

pub(super) fn plan_tasks<'a>(
    cases: &'a [Case],
    profiles: &[Profile],
    group_filter: Option<&str>,
) -> Result<(Vec<Task<'a>>, Vec<usize>), HarnessError> {
    let groups: Vec<_> = cases
        .chunk_by(|a, b| a.group == b.group)
        .filter(|g| group_filter.is_none_or(|w| g.first().is_some_and(|c| c.group == w)))
        .collect();
    if groups.is_empty() {
        return Err(match group_filter {
            Some(name) => error(format!("unknown RPC diff group `{name}` (matched 0 cases)")),
            None => error("RPC diff matched 0 groups"),
        });
    }
    let tasks: Vec<_> = profiles
        .iter()
        .enumerate()
        .flat_map(|(profile_idx, &profile)| {
            groups
                .iter()
                .enumerate()
                .map(move |(group_idx, &group)| Task {
                    profile_idx,
                    profile,
                    group_idx,
                    group,
                })
        })
        .collect();
    let matched_cases: usize = tasks
        .iter()
        .map(|t| {
            t.group
                .iter()
                .filter(|c| c.profile.is_none_or(|p| p == t.profile))
                .count()
        })
        .sum();
    if matched_cases == 0 {
        return Err(error(format!(
            "RPC diff matched 0 cases (group={group_filter:?})"
        )));
    }
    let mut order: Vec<usize> = (0..tasks.len()).collect();
    order.sort_by_key(|&i| (Reverse(tasks.get(i).map_or(0, |t| t.group.len())), i));
    Ok((tasks, order))
}

pub(super) fn worker_limit(env: &EnvMode) -> usize {
    env.var("TR_RPC_DIFF_JOBS")
        .and_then(|value| value.parse::<usize>().ok())
        .map_or(DEFAULT_WORKERS, |n| n.clamp(1, MAX_WORKERS))
}

pub(super) fn run<T, F>(
    order: &[usize],
    max_workers: usize,
    work: F,
) -> Result<Vec<T>, HarnessError>
where
    T: Send,
    F: Fn(usize) -> Result<T, HarnessError> + Sync,
{
    if order.is_empty() {
        return Ok(Vec::new());
    }
    let workers = order.len().min(max_workers.max(1));
    let next = AtomicUsize::new(0);
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for _ in 0..workers {
            let sender = sender.clone();
            let work = &work;
            let next = &next;
            scope.spawn(move || {
                loop {
                    let pos = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&index) = order.get(pos) else {
                        return;
                    };
                    if sender.send((index, work(index))).is_err() {
                        return;
                    }
                }
            });
        }
        drop(sender);
        let mut results = Vec::with_capacity(order.len());
        for _ in 0..order.len() {
            let result = receiver
                .recv()
                .map_err(|_| crate::HarnessError::Argument("RPC worker stopped".into()))?;
            results.push(result);
        }
        results.sort_by_key(|(index, _)| *index);
        results.into_iter().map(|(_, result)| result).collect()
    })
}

pub(super) fn execute_group<'a>(
    group: &'a [Case],
    idx: usize,
    profile: Profile,
    reference: (Target, &str),
    product: (Target, &str),
    env: &EnvMode,
) -> Result<Vec<(&'a Case, serde_json::Value, serde_json::Value)>, HarnessError> {
    let name = group.first().map_or("", |c| c.group.as_str());
    let sandbox = Sandbox::create(profile, idx)?;
    let left = Container::launch(&sandbox, "ref", idx, reference, profile, env)?;
    let right = Container::launch(&sandbox, "prod", idx, product, profile, env)?;
    let endpoints = (left.endpoint()?, right.endpoint()?);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime
        .block_on(compare_group(group, profile, endpoints))
        .map_err(|failure| error(format!("{profile:?}/{name}: {failure}")))
}

async fn compare_group(
    group: &[Case],
    profile: Profile,
    endpoints: (SocketAddr, SocketAddr),
) -> Result<Vec<(&Case, serde_json::Value, serde_json::Value)>, HarnessError> {
    let (mut left, mut right) = (Client::new(endpoints.0), Client::new(endpoints.1));
    tokio::try_join!(left.ready(), right.ready())?;
    let mut delta = Vec::new();
    for case in group {
        if case
            .profile
            .is_some_and(|case_profile| case_profile != profile)
        {
            continue;
        }
        let (method, path, pad_header, bytes) = case.wire_request()?;
        let extra = pad_header.as_deref().map(|value| ("x-pad", value));
        let (reference, product) = tokio::try_join!(
            left.request(&method, path, bytes.clone(), extra, case.timeout_ms),
            right.request(
                &method,
                path,
                bytes,
                extra,
                product_timeout_ms(case.timeout_ms),
            )
        )
        .map_err(|failure| error(format!("{}/{}: {failure}", case.group, case.id)))?;
        delta.push((case, reference, product));
        if case.settle.unwrap_or(false) {
            tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
        }
    }
    Ok(delta)
}

const MIN_PRODUCT_TIMEOUT_MS: u64 = 5_000;

/// Short corpus timeouts bound upstream reference hangs; keep at least 5s on
/// the product side so parallel amd64 emulation jitter does not turn a slow
/// fresh-TCP reply into a spurious timeout while genuine hangs still fail.
fn product_timeout_ms(timeout_ms: Option<u64>) -> Option<u64> {
    timeout_ms.map(|ms| ms.max(MIN_PRODUCT_TIMEOUT_MS))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::ffi::OsString;

    use tr_engine::EnvMode;

    use crate::HarnessError;

    use super::{Inputs, Profile, plan_tasks, product_timeout_ms, run, worker_limit};

    #[test]
    fn product_timeout_floors_short_corpus_timeouts_without_affecting_default() {
        assert_eq!(product_timeout_ms(Some(1_000)), Some(5_000));
        assert_eq!(product_timeout_ms(Some(8_000)), Some(8_000));
        assert_eq!(product_timeout_ms(None), None);
    }

    #[test]
    fn worker_limit_defaults_and_clamps_env() {
        let with_env = |val: Option<&str>| {
            let mut map = BTreeMap::new();
            if let Some(val) = val {
                map.insert(OsString::from("TR_RPC_DIFF_JOBS"), OsString::from(val));
            }
            worker_limit(&EnvMode::Fixed(map))
        };
        assert_eq!(with_env(None), 3);
        assert_eq!(with_env(Some("0")), 1);
        assert_eq!(with_env(Some("4")), 4);
        assert_eq!(with_env(Some("99")), 6);
        assert_eq!(with_env(Some("invalid")), 3);
    }

    #[test]
    fn run_dispatches_largest_first_and_replays_canonically() -> Result<(), HarnessError> {
        let out = run(&[3, 1, 2, 0], 2, |idx| Ok(idx * 10))?;
        assert_eq!(out, vec![0, 10, 20, 30]);
        Ok(())
    }

    #[test]
    fn plan_tasks_flattens_profiles_and_orders_largest_first() -> Result<(), HarnessError> {
        let inputs = Inputs::load()?;
        let (tasks, order) = plan_tasks(&inputs.cases, &[Profile::Compat, Profile::Strict], None)?;
        assert_eq!(tasks.len(), 78);
        assert_eq!(order.len(), 78);
        let sizes: Vec<_> = order
            .iter()
            .map(|&i| tasks.get(i).map_or(0, |t| t.group.len()))
            .collect();
        assert!(sizes.windows(2).all(|w| w.first() >= w.get(1)));
        assert_eq!(sizes.first().copied(), Some(1156));
        let (single, _) = plan_tasks(&inputs.cases, &[Profile::Strict], None)?;
        assert_eq!(single.len(), 39);
        assert!(single.iter().all(|t| t.profile == Profile::Strict));
        Ok(())
    }

    #[test]
    fn plan_tasks_and_run_fail_closed_on_unknown_group_or_zero_cases() -> Result<(), HarnessError> {
        let inputs = Inputs::load()?;
        let err = plan_tasks(&inputs.cases, &[Profile::Compat], Some("no-such-group"))
            .err()
            .ok_or_else(|| HarnessError::Argument("unknown group accepted".into()))?;
        assert!(err.to_string().contains("no-such-group"));
        assert!(plan_tasks(&inputs.cases, &[], Some("add")).is_err());
        let (filtered, order) = plan_tasks(&inputs.cases, &[Profile::Compat], Some("add"))?;
        assert_eq!(filtered.len(), 1);
        assert_eq!(order, vec![0]);
        let opts = crate::rpc_diff::Options::parse(
            ["--group", "no-such-group"].into_iter().map(OsString::from),
        )?;
        let run_err = crate::rpc_diff::run(&opts, &EnvMode::Fixed(BTreeMap::new()))
            .err()
            .ok_or_else(|| HarnessError::Argument("run accepted unknown group".into()))?;
        assert!(run_err.to_string().contains("no-such-group"));
        Ok(())
    }
}
