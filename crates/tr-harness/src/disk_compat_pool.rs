//! Three workers bound matrix/cold jobs to three networks and daemon containers.

use std::sync::mpsc;
use std::thread;

use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::Target;

use super::platform::Platforms;
use super::{Sandbox, boot, clone_state, cold, prepare};

#[derive(Clone, Copy)]
enum Job {
    Matrix(&'static str, bool),
    Cold(&'static str, bool, usize),
}

pub(super) fn run(env: &EnvMode, platforms: &Platforms) -> Vec<String> {
    let jobs = [
        Job::Matrix("compat", false),
        Job::Matrix("strict", true),
        Job::Cold("compat", false, 1),
        Job::Cold("compat", false, 2),
        Job::Cold("compat", false, 3),
        Job::Cold("compat", false, 4),
        Job::Cold("strict", true, 1),
        Job::Cold("strict", true, 2),
        Job::Cold("strict", true, 3),
        Job::Cold("strict", true, 4),
    ];
    run_jobs(&jobs, |job| match job {
        Job::Matrix(profile, strict) => {
            super::run_profile(env, profile, strict, platforms).map_err(|error| error.to_string())
        }
        Job::Cold(profile, strict, index) => {
            run_cold(env, profile, strict, index, platforms).map_err(|error| error.to_string())
        }
    })
}

fn run_cold(
    env: &EnvMode,
    profile: &str,
    strict: bool,
    index: usize,
    platforms: &Platforms,
) -> Result<(), HarnessError> {
    let label = format!("cold{index}");
    let sandbox = Sandbox::start(profile, &label, platforms)?;
    let stage = |suffix: &str| sandbox.root.join(format!("{label}-{suffix}"));
    let prep = stage("prep");
    let seed = stage("seed");
    prepare(&prep)?;
    clone_state(&prep, &seed)?;
    cold(&seed, index)?;
    let left = stage("reference");
    let right = stage("product");
    clone_state(&seed, &left)?;
    clone_state(&seed, &right)?;
    let a = boot(env, &sandbox, &left, Target::Reference, strict, false)?;
    let b = boot(env, &sandbox, &right, Target::Product, strict, false)?;
    a.compare_cold(&b, &format!("{profile} {label}"))
}

fn run_jobs<T, F>(tasks: &[T], work: F) -> Vec<String>
where
    T: Sync,
    F: Fn(&T) -> Result<(), String> + Sync,
{
    if tasks.is_empty() {
        return Vec::new();
    }
    let workers = tasks.len().min(3);
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for worker in 0..workers {
            let sender = sender.clone();
            let work = &work;
            scope.spawn(move || {
                for (index, task) in tasks.iter().enumerate().skip(worker).step_by(workers) {
                    let result = work(task);
                    if let Err(message) = result {
                        if sender.send((index, message)).is_err() {
                            return;
                        }
                    }
                }
            });
        }
        drop(sender);
        let mut failures: Vec<_> = receiver.into_iter().collect();
        failures.sort_by_key(|(index, _)| *index);
        failures.into_iter().map(|(_, message)| message).collect()
    })
}
