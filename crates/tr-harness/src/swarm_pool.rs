//! Bounded subnet leases for the expensive swarm matrix.

use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use super::data::PayloadCache;
use super::matrix::{Case, Kind, Round};
use super::pool_job::{
    PoolBudget, PoolEnv, container_cost, heavy_budget, run_job, selected_round, speed_budget,
    speed_pool_error, speed_pool_startup,
};
use super::{Result, fail};

type Job = (Case, Round, usize);

pub(super) fn run_cases(cases: &[Case]) -> Result<()> {
    let only_round = selected_round(cases)?;
    let heavy = heavy_budget()?;
    let speed = speed_budget()?;
    let root = std::env::var_os("RUSTY_SHARED_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .canonicalize()?;
    let mut pooled = Vec::new();
    let mut solo = Vec::new();
    for &case in cases {
        writeln!(io::stdout(), "swarm {}", case.name)?;
    }
    for &case in cases {
        for (round_index, round) in case.rounds().into_iter().enumerate() {
            if only_round.is_some_and(|target| round_index != target) {
                continue;
            }
            let job = (case, round, round_index);
            if matches!(case.kind, Kind::SpeedDown | Kind::SpeedUp) {
                solo.push(job);
            } else {
                pooled.push(job);
            }
        }
    }
    pooled.sort_by_key(|(case, round, _)| std::cmp::Reverse(weight(*case, *round)));
    let cache = PayloadCache::new(&root)?;
    let product_platform = super::runtime::product_platform()?;
    let env = PoolEnv {
        root: &root,
        cache: &cache,
        product_platform: &product_platform,
    };
    run_pool(&env, &pooled, heavy)?;
    if !solo.is_empty() {
        let active = speed.workers.min(solo.len());
        writeln!(
            io::stdout(),
            "{}",
            speed_pool_startup(solo.len(), active, speed.workers)
        )?;
        run_pool(&env, &solo, speed)
            .map_err(|err| speed_pool_error(&err, active, speed.workers))?;
    }
    Ok(())
}

enum PoolEvent {
    Finished {
        worker: usize,
        slot: usize,
        result: Result<()>,
        ticket: mpsc::Receiver<super::teardown::Ticket>,
        teardown_events: mpsc::Sender<PoolEvent>,
    },
    TornDown {
        slot: usize,
        result: std::result::Result<(), String>,
    },
}

#[expect(
    clippy::too_many_lines,
    reason = "pool execution keeps scheduling and teardown in one coordinated pass"
)]
fn run_pool(env: &PoolEnv<'_>, jobs: &[Job], budget: PoolBudget) -> Result<()> {
    if jobs.is_empty() {
        return Ok(());
    }
    thread::scope(|scope| {
        let (events, receive) = mpsc::channel();
        let mut workers = Vec::new();
        for worker_id in 0..budget.workers.min(jobs.len()) {
            let (sender, commands) = mpsc::channel();
            let events = events.clone();
            let worker_scope = scope;
            scope.spawn(move || {
                while let Ok(Some((job, slot, subnet))) = commands.recv() {
                    let (ticket_sender, ticket) = mpsc::channel();
                    let result = catch_unwind(AssertUnwindSafe(|| {
                        run_job(env, job, subnet, worker_scope, ticket_sender)
                    }))
                    .unwrap_or_else(|_| Err(fail("swarm worker panicked")));
                    if events
                        .send(PoolEvent::Finished {
                            worker: worker_id,
                            slot,
                            result,
                            ticket,
                            teardown_events: events.clone(),
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            workers.push((sender, true));
        }
        drop(events);
        let mut slots: Vec<_> = (1..=budget.subnets)
            .map(|subnet| (subnet, SlotState::Ready, 0usize))
            .collect();
        let mut monitors: Vec<thread::ScopedJoinHandle<'_, ()>> = Vec::new();
        let mut next = 0;
        let mut used = 0;
        let mut cancelled = false;
        let mut failure = None;
        loop {
            while !cancelled && next < jobs.len() {
                let Some(worker) = workers.iter().position(|(_, idle)| *idle) else {
                    break;
                };
                let Some(slot) = slots
                    .iter()
                    .position(|(_, state, _)| *state == SlotState::Ready)
                else {
                    break;
                };
                let Some(job) = jobs.get(next).copied() else {
                    cancelled = true;
                    failure.get_or_insert_with(|| fail("swarm queue index is invalid"));
                    break;
                };
                let cost = container_cost(job.1);
                if cost > budget.max_containers {
                    cancelled = true;
                    failure.get_or_insert_with(|| {
                        fail(format!(
                            "swarm round exceeds the {}-container budget",
                            budget.max_containers
                        ))
                    });
                    break;
                }
                if used + cost > budget.max_containers {
                    break;
                }
                let Some((subnet, _, _)) = slots.get(slot).copied() else {
                    cancelled = true;
                    failure.get_or_insert_with(|| fail("swarm lease index is invalid"));
                    break;
                };
                let Some(worker_sender) = workers.get(worker).map(|(sender, _)| sender.clone())
                else {
                    cancelled = true;
                    failure.get_or_insert_with(|| fail("swarm worker index is invalid"));
                    break;
                };
                if let Some((_, idle)) = workers.get_mut(worker) {
                    *idle = false;
                }
                if let Some((_, state, reserved)) = slots.get_mut(slot) {
                    *state = SlotState::Running;
                    *reserved = cost;
                }
                used += cost;
                if worker_sender.send(Some((job, slot, subnet))).is_err() {
                    used -= cost;
                    if let Some((_, state, _)) = slots.get_mut(slot) {
                        *state = SlotState::Poisoned;
                    }
                    cancelled = true;
                    failure.get_or_insert_with(|| fail("swarm worker exited before dispatch"));
                    break;
                }
                next += 1;
            }
            let active = slots
                .iter()
                .any(|(_, state, _)| matches!(state, SlotState::Running | SlotState::TearingDown));
            if !active && (cancelled || next == jobs.len()) {
                break;
            }
            if !active && !cancelled && slots.iter().all(|(_, state, _)| *state != SlotState::Ready)
            {
                failure.get_or_insert_with(|| fail("all swarm subnet leases were lost"));
                break;
            }
            let event = match receive.recv() {
                Ok(event) => event,
                Err(_) => {
                    failure.get_or_insert_with(|| fail("swarm event channel disconnected"));
                    for (sender, _) in &workers {
                        let _ = sender.send(None);
                    }
                    for monitor in monitors {
                        let _ = monitor.join();
                    }
                    return failure.map_or(Ok(()), Err);
                }
            };
            match event {
                PoolEvent::Finished {
                    worker,
                    slot,
                    result,
                    ticket,
                    teardown_events,
                } => {
                    if let Some((_, idle)) = workers.get_mut(worker) {
                        *idle = true;
                    }
                    if let Some((_, state, _)) = slots.get_mut(slot) {
                        *state = SlotState::TearingDown;
                    }
                    if let Err(error) = result {
                        cancelled = true;
                        failure.get_or_insert(error);
                    }
                    monitors.push(scope.spawn(move || {
                        let result = ticket.recv().map(|(_, result)| result).unwrap_or_else(|_| {
                            Err("teardown acknowledgement channel disconnected".into())
                        });
                        let _ = teardown_events.send(PoolEvent::TornDown { slot, result });
                    }));
                }
                PoolEvent::TornDown { slot, result } => {
                    let Some((subnet, _, cost)) = slots.get(slot).copied() else {
                        cancelled = true;
                        failure
                            .get_or_insert_with(|| fail("swarm teardown lease index is invalid"));
                        continue;
                    };
                    match result {
                        Ok(()) => {
                            used -= cost;
                            if let Some((_, state, _)) = slots.get_mut(slot) {
                                *state = SlotState::Ready;
                            }
                        }
                        Err(error) => {
                            if let Some((_, state, _)) = slots.get_mut(slot) {
                                *state = SlotState::Poisoned;
                            }
                            cancelled = true;
                            failure.get_or_insert_with(|| {
                                fail(format!("subnet {subnet} teardown failed: {error}"))
                            });
                        }
                    }
                }
            }
        }
        for (sender, _) in &workers {
            let _ = sender.send(None);
        }
        for monitor in monitors {
            let _ = monitor.join();
        }
        failure.map_or(Ok(()), Err)
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SlotState {
    Ready,
    Running,
    TearingDown,
    Poisoned,
}

fn weight(case: Case, round: Round) -> usize {
    let peers = round.seeders.len() + round.leechers.len();
    let payload = match round.trace {
        super::matrix::Trace::Payload(super::matrix::Payload::Multi) => 7,
        _ => 1,
    };
    payload * peers + usize::from(matches!(case.kind, Kind::Encryption | Kind::Transport)) * 10
}
