//! Dynamic worker pool for independent disk-compat matrix and cold jobs.

#![allow(clippy::disallowed_types)]

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;

use serde_json::Value;
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::Target;

use super::platform::Platforms;
use super::{Rpc, Sandbox, boot, cold, ensure, failure, prepare};

const DEFAULT_WORKERS: usize = 3;
const MAX_WORKERS: usize = 6;

#[derive(Clone, Copy)]
enum Job {
    Matrix(&'static str, bool, Target),
    Cold(&'static str, bool, u8),
}

fn worker_limit(env: &EnvMode) -> usize {
    env.var("TR_DISK_COMPAT_JOBS")
        .and_then(|value| value.parse::<usize>().ok())
        .map_or(DEFAULT_WORKERS, |n| n.clamp(1, MAX_WORKERS))
}

pub(super) fn run(env: &EnvMode, platforms: &Platforms) -> Vec<String> {
    let jobs = [
        Job::Matrix("compat", false, Target::Reference),
        Job::Matrix("compat", false, Target::Product),
        Job::Matrix("strict", true, Target::Reference),
        Job::Matrix("strict", true, Target::Product),
        Job::Cold("compat", false, 1),
        Job::Cold("compat", false, 2),
        Job::Cold("compat", false, 3),
        Job::Cold("compat", false, 4),
        Job::Cold("strict", true, 1),
        Job::Cold("strict", true, 2),
        Job::Cold("strict", true, 3),
        Job::Cold("strict", true, 4),
    ];
    run_jobs(&jobs, worker_limit(env), |&job| match job {
        Job::Matrix(profile, strict, writer) => {
            super::run_profile(env, profile, strict, writer, platforms)
                .map_err(|error| error.to_string())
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
    index: u8,
    platforms: &Platforms,
) -> Result<(), HarnessError> {
    let label = format!("cold{index}");
    let left_box = Sandbox::start(profile, &format!("{label}-ref"), platforms)?;
    let right_box = Sandbox::start(profile, &format!("{label}-prod"), platforms)?;
    let prep = left_box.root.join(format!("{label}-prep"));
    let seed = left_box.root.join(format!("{label}-seed"));
    prepare(&prep)?;
    clone_state(&prep, &seed)?;
    cold(&seed, index)?;
    let left = left_box.root.join(format!("{label}-reference"));
    let right = right_box.root.join(format!("{label}-product"));
    clone_state(&seed, &left)?;
    clone_state(&seed, &right)?;
    let (a, b) = thread::scope(|scope| {
        let right_handle =
            scope.spawn(|| boot(env, &right_box, &right, Target::Product, strict, false));
        let left_result = boot(env, &left_box, &left, Target::Reference, strict, false);
        let right_result = right_handle
            .join()
            .map_err(|_| failure("disk-compat cold worker panicked"))?;
        Ok::<_, HarnessError>((left_result?, right_result?))
    })?;
    a.compare_cold(&b, &format!("{profile} {label}"), index == 4)
}

pub(super) fn clone_state(source: &Path, destination: &Path) -> Result<(), HarnessError> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if kind.is_dir() {
            clone_state(&entry.path(), &target)?;
        } else {
            ensure(kind.is_file(), "unexpected staged disk file type")?;
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

pub(super) fn settle(rpc: &mut Rpc) -> Result<(), HarnessError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        let res = rpc.call("torrent_get", serde_json::json!({"fields":["status"]}))?;
        let busy = res
            .get("torrents")
            .and_then(Value::as_array)
            .is_some_and(|xs| {
                xs.iter()
                    .any(|t| matches!(t.get("status").and_then(Value::as_u64), Some(1 | 2)))
            });
        if !busy {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    Err(failure("torrents did not settle"))
}

fn run_jobs<T, F>(tasks: &[T], max_workers: usize, work: F) -> Vec<String>
where
    T: Sync,
    F: Fn(&T) -> Result<(), String> + Sync,
{
    if tasks.is_empty() {
        return Vec::new();
    }
    let workers = tasks.len().min(max_workers.max(1));
    let next = AtomicUsize::new(0);
    let (sender, receiver) = mpsc::channel();
    thread::scope(|scope| {
        for _ in 0..workers {
            let sender = sender.clone();
            let work = &work;
            let next = &next;
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(task) = tasks.get(index) else {
                        return;
                    };
                    if let Err(message) = work(task)
                        && sender.send((index, message)).is_err()
                    {
                        return;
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::ffi::OsString;

    use tr_engine::EnvMode;

    use super::{run_jobs, worker_limit};

    #[test]
    fn worker_limit_defaults_and_clamps_env() {
        let with_env = |val: Option<&str>| {
            let mut map = BTreeMap::new();
            if let Some(val) = val {
                map.insert(OsString::from("TR_DISK_COMPAT_JOBS"), OsString::from(val));
            }
            worker_limit(&EnvMode::Fixed(map))
        };
        assert_eq!(with_env(None), 3);
        assert_eq!(with_env(Some("0")), 1);
        assert_eq!(with_env(Some("5")), 5);
        assert_eq!(with_env(Some("99")), 6);
        assert_eq!(with_env(Some("bad")), 3);
    }

    #[test]
    fn run_jobs_steals_dynamically_and_sorts_failures() {
        let tasks = [0usize, 1, 2, 3];
        let failures = run_jobs(&tasks, 2, |&item| {
            if item == 1 {
                Ok(())
            } else {
                Err(format!("fail-{item}"))
            }
        });
        assert_eq!(failures, vec!["fail-0", "fail-2", "fail-3"]);
    }
}
