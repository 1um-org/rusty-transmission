//! Bounded subnet leases for the expensive swarm matrix.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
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
        let (sender, ticket) = mpsc::channel();
        let result = run_job(&root, case, round, index, 0, sender);
        let teardown = ticket
            .recv()
            .map_err(std::io::Error::other)?
            .1
            .map_err(fail);
        result?;
        teardown?;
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

fn run_pool(root: &Path, jobs: &[Job]) -> Result<()> {
    if jobs.is_empty() {
        return Ok(());
    }
    thread::scope(|scope| {
        let (events, receive) = mpsc::channel();
        let mut workers = Vec::new();
        for worker in 0..4 {
            let (sender, commands) = mpsc::channel();
            let events = events.clone();
            let root = root;
            scope.spawn(move || {
                while let Ok(Some((job, slot, subnet))) = commands.recv() {
                    let (case, round, index) = job;
                    let (sender, ticket) = mpsc::channel();
                    let outcome = catch_unwind(AssertUnwindSafe(|| {
                        run_job(root, case, round, index, subnet, sender)
                    }));
                    let result = outcome.unwrap_or_else(|_| Err(fail("swarm worker panicked")));
                    if events
                        .send(PoolEvent::Finished {
                            worker,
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
        let mut slots: Vec<_> = (1..=8u8)
            .map(|subnet| (subnet, SlotState::Ready, 0usize))
            .collect();
        let mut monitors = Vec::new();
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
                let cost = container_cost(jobs[next].1);
                if cost > 12 {
                    cancelled = true;
                    failure
                        .get_or_insert_with(|| fail("swarm round exceeds the 12-container budget"));
                    break;
                }
                if used + cost > 12 {
                    break;
                }
                let subnet = slots[slot].0;
                workers[worker].1 = false;
                slots[slot].1 = SlotState::Running;
                slots[slot].2 = cost;
                used += cost;
                if workers[worker]
                    .0
                    .send(Some((jobs[next], slot, subnet)))
                    .is_err()
                {
                    used -= cost;
                    slots[slot].1 = SlotState::Poisoned;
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
                    cancelled = true;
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
                    workers[worker].1 = true;
                    slots[slot].1 = SlotState::TearingDown;
                    if let Err(error) = result {
                        cancelled = true;
                        failure.get_or_insert(error);
                    }
                    monitors.push(thread::spawn(move || {
                        let result = ticket.recv().map(|(_, result)| result).unwrap_or_else(|_| {
                            Err("teardown acknowledgement channel disconnected".into())
                        });
                        let _ = teardown_events.send(PoolEvent::TornDown { slot, result });
                    }));
                }
                PoolEvent::TornDown { slot, result } => match result {
                    Ok(()) => {
                        used -= slots[slot].2;
                        slots[slot].1 = SlotState::Ready;
                    }
                    Err(error) => {
                        slots[slot].1 = SlotState::Poisoned;
                        cancelled = true;
                        failure.get_or_insert_with(|| {
                            fail(format!("subnet {} teardown failed: {error}", slots[slot].0))
                        });
                    }
                },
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

fn container_cost(round: Round) -> usize {
    let nodes: Vec<_> = round
        .seeders
        .iter()
        .chain(round.leechers)
        .copied()
        .collect();
    nodes
        .iter()
        .enumerate()
        .filter(|(index, node)| !nodes[..*index].contains(*node))
        .count()
        + 1
}

fn run_job(
    root: &Path,
    case: Case,
    round: Round,
    index: usize,
    subnet: u8,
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
        let result = super::transfer::run_round(&name, &work, case, round, index, subnet, sender)
            .map_err(|error| fail(format!("{} round {}: {error}", case.name, index + 1)));
        let cleanup = fs::remove_dir_all(&work);
        result?;
        cleanup?;
        Ok(())
    })()
}

fn weight(case: Case, round: Round) -> usize {
    let peers = round.seeders.len() + round.leechers.len();
    let payload = match round.trace {
        super::matrix::Trace::Payload(size) if size == super::matrix::Payload::Multi => 7,
        _ => 1,
    };
    payload * peers + usize::from(matches!(case.kind, Kind::Encryption | Kind::Transport)) * 10
}
