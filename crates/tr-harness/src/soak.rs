//! In-process soak schedule and process resource checks.

use std::io::{self, Write as _};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::signal::unix::{SignalKind, signal};
use tokio::time::{Instant, MissedTickBehavior};
use tr_engine::spawner::ReactorTasks;
use tr_engine::{EngineHandle, TorrentGetReq};

use crate::HarnessError;
use crate::bench::{ProcSample, RunDirectory, ensure, error};
use crate::cli::SoakOpts;

#[path = "soak_relay.rs"]
mod relay;
#[path = "soak_validate.rs"]
mod validate;
#[path = "soak_workload.rs"]
mod workload;

const TORRENTS: usize = 100;
const PEERS: usize = 200;
const RPC_CLIENTS: usize = 16;
const BLOCKLIST: usize = 200_000;
const SAMPLE: Duration = Duration::from_secs(10);
const FAULTS: Duration = Duration::from_secs(15 * 60);
const CLOSE: Duration = Duration::from_secs(8);

pub fn run(options: &SoakOpts) -> Result<(), HarnessError> {
    let seconds = options
        .hours
        .checked_mul(3600)
        .filter(|&seconds| seconds > 0)
        .ok_or_else(|| error("soak duration must be a positive number of hours"))?;
    ensure(
        cfg!(target_os = "linux"),
        "soak resource validation requires native Linux /proc",
    )?;
    runtime()?.block_on(execute(Duration::from_secs(seconds)))
}

fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()
}

async fn execute(duration: Duration) -> Result<(), HarnessError> {
    let work = RunDirectory::new("soak")?;
    let mut lab = workload::Lab::start(work.path(), TORRENTS, PEERS, BLOCKLIST).await?;
    let observations = observe(&mut lab, duration).await;
    let integrity = lab.verify_files();
    let close = lab.close().await;
    let observations = observations?;
    integrity?;
    close?;
    validate::validate(&observations, duration)
}

async fn observe(
    lab: &mut workload::Lab,
    duration: Duration,
) -> Result<Vec<(f64, ProcSample)>, HarnessError> {
    let started = Instant::now();
    let finish = started
        .checked_add(duration)
        .ok_or_else(|| error("soak deadline overflow"))?;
    let mut sampling = tokio::time::interval(SAMPLE);
    sampling.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut operations = tokio::time::interval_at(started + FAULTS, FAULTS);
    operations.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut observations = Vec::new();
    let mut died = lab.died();
    let mut epoch = 0_u64;
    let mut last_fault = started;
    let mut clients = rpc_clients(lab.handle(), RPC_CLIENTS)?;
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut interrupted = false;
    loop {
        tokio::select! {
            _ = tokio::time::sleep_until(finish) => break,
            _ = terminate.recv() => { interrupted = true; break }
            _ = interrupt.recv() => { interrupted = true; break }
            failure = died.changed() => {
                failure.map_err(error)?;
                if let Some(reason) = died.borrow().as_ref() {
                    return Err(error(reason));
                }
            }
            result = clients.join_next() => {
                if let Some(result) = result {
                    result.map_err(error)??;
                }
                return Err(error("soak RPC client stopped early"));
            }
            _ = sampling.tick() => {
                lab.check_relay()?;
                let elapsed = started.elapsed();
                let value = ProcSample::read(std::process::id())?;
                let steady = last_fault.elapsed() >= SAMPLE;
                validate::enforce_sample(value, steady)?;
                observations.push((elapsed.as_secs_f64(), value));
                writeln!(io::stdout().lock(), "{}", json!({
                    "elapsed_s":elapsed.as_secs_f64(),"rss_mib":value.rss_mib,"fds":value.fds,
                    "threads":value.threads,"fault_epoch":epoch
                }))?;
            }
            _ = operations.tick() => {
                epoch += 1;
                last_fault = Instant::now();
                lab.fault(epoch).await?;
                lab.verify_torrents().await?;
            }
        }
    }
    clients.shutdown().await;
    if interrupted {
        return Err(error("soak interrupted before target duration"));
    }
    lab.verify_torrents().await?;
    lab.check_relay()?;
    lab.assert_relay_activity()?;
    let final_sample = ProcSample::read(std::process::id())?;
    validate::enforce_sample(final_sample, true)?;
    observations.push((started.elapsed().as_secs_f64(), final_sample));
    Ok(observations)
}

fn rpc_clients(
    handle: EngineHandle,
    count: usize,
) -> Result<ReactorTasks<Result<(), HarnessError>>, HarnessError> {
    let mut tasks = ReactorTasks::default();
    for client in 0..count {
        let handle = handle.clone();
        tasks
            .spawn(async move {
                tokio::time::sleep(Duration::from_millis(client as u64 * 11)).await;
                loop {
                    exercise_rpc(&handle).await?;
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            })
            .map_err(error)?;
    }
    Ok(tasks)
}

async fn exercise_rpc(handle: &EngineHandle) -> Result<(), HarnessError> {
    handle.session_stats().await.map_err(error)?;
    view(handle).await?;
    Ok(())
}

async fn view(handle: &EngineHandle) -> Result<Vec<Value>, HarnessError> {
    let reply = handle
        .torrent_get(TorrentGetReq {
            fields: ["corrupt_ever", "have_valid"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            ..TorrentGetReq::default()
        })
        .await
        .map_err(error)?;
    match reply.torrents {
        Value::Array(items) => Ok(items),
        _ => Err(error("unexpected soak view")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soak_short_engine_session() -> Result<(), HarnessError> {
        let dir = RunDirectory::new("soak-test")?;
        runtime()?.block_on(async {
            let mut lab = workload::Lab::start(dir.path(), 2, 4, 12).await?;
            let result = async {
                let handle = lab.handle();
                tokio::try_join!(exercise_rpc(&handle), exercise_rpc(&handle))?;
                lab.fault(3).await?;
                lab.verify_torrents().await?;
                lab.wait_relay_activity(Duration::from_secs(5)).await?;
                lab.check_relay()?;
                lab.verify_files()
            }
            .await;
            let close = lab.close().await;
            result?;
            close
        })
    }
}
