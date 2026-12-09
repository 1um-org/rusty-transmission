//! In-process soak schedule and process resource checks.

use std::io::{self, Write};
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

fn observations_capacity(duration: Duration) -> usize {
    usize::try_from(duration.as_secs() / SAMPLE.as_secs())
        .unwrap_or(0)
        .saturating_add(4)
}

fn emit_sample(
    out: &mut impl Write,
    elapsed_s: f64,
    value: ProcSample,
    epoch: u64,
) -> io::Result<()> {
    writeln!(
        out,
        "{}",
        json!({
            "elapsed_s": elapsed_s,
            "rss_mib": value.rss_mib,
            "fds": value.fds,
            "threads": value.threads,
            "fault_epoch": epoch
        })
    )
}

async fn observe(
    lab: &mut workload::Lab,
    duration: Duration,
) -> Result<Vec<(f64, ProcSample)>, HarnessError> {
    observe_with(
        lab,
        duration,
        FAULTS,
        || ProcSample::read(std::process::id()),
        |elapsed_s, value, epoch| emit_sample(&mut io::stdout().lock(), elapsed_s, value, epoch),
    )
    .await
}

async fn observe_with(
    lab: &mut workload::Lab,
    duration: Duration,
    first_fault: Duration,
    mut read_sample: impl FnMut() -> Result<ProcSample, HarnessError>,
    mut emit: impl FnMut(f64, ProcSample, u64) -> io::Result<()>,
) -> Result<Vec<(f64, ProcSample)>, HarnessError> {
    let started = Instant::now();
    let finish = started
        .checked_add(duration)
        .ok_or_else(|| error("soak deadline overflow"))?;
    let mut sampling = tokio::time::interval(SAMPLE);
    sampling.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut operations = tokio::time::interval_at(started + first_fault, FAULTS);
    operations.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut observations = Vec::with_capacity(observations_capacity(duration));
    let mut died = lab.died();
    let mut epoch = 0_u64;
    let mut last_fault = started;
    let mut clients = rpc_clients(lab.handle(), RPC_CLIENTS)?;
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut interrupted = false;
    loop {
        tokio::select! {
            biased;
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
                let elapsed_s = started.elapsed().as_secs_f64();
                let value = read_sample()?;
                let steady = last_fault.elapsed() >= SAMPLE;
                validate::enforce_sample(value, steady)?;
                emit(elapsed_s, value, epoch)?;
                observations.push((elapsed_s, value));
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
    let elapsed_s = started.elapsed().as_secs_f64();
    let final_sample = read_sample()?;
    validate::enforce_sample(final_sample, true)?;
    emit(elapsed_s, final_sample, epoch)?;
    observations.push((elapsed_s, final_sample));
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

    #[test]
    fn soak_prealloc_biased_finish_and_transparent_final_sample() -> Result<(), HarnessError> {
        let cap_24h = observations_capacity(Duration::from_secs(24 * 3600));
        assert_eq!(cap_24h, 8_644);
        assert_eq!(observations_capacity(Duration::from_secs(3600)), 364);
        assert_eq!(observations_capacity(Duration::ZERO), 4);
        let sample = ProcSample {
            rss_mib: 22.5,
            threads: 4,
            fds: 42,
            cpu_ticks: 10,
        };
        let mut prealloc = Vec::with_capacity(cap_24h);
        for i in 0..8_642_u32 {
            prealloc.push((f64::from(i) * 10.0, sample));
        }
        assert_eq!(prealloc.capacity(), cap_24h);
        let dir = RunDirectory::new("soak-finish-test")?;
        runtime()?.block_on(async {
            let mut lab = workload::Lab::start(dir.path(), 2, 4, 12).await?;
            let result = async {
                lab.wait_relay_activity(Duration::from_secs(5)).await?;
                let mut ndjson = Vec::new();
                let obs = observe_with(
                    &mut lab,
                    Duration::ZERO,
                    Duration::ZERO,
                    || Ok(sample),
                    |t, v, e| emit_sample(&mut ndjson, t, v, e),
                )
                .await?;
                assert_eq!(obs.len(), 1);
                assert_eq!(obs.capacity(), observations_capacity(Duration::ZERO));
                let text = String::from_utf8(ndjson).map_err(error)?;
                let lines: Vec<&str> = text.lines().collect();
                assert_eq!(lines.len(), obs.len());
                let parsed: Value =
                    serde_json::from_str(lines.first().copied().ok_or_else(|| error("no sample"))?)
                        .map_err(error)?;
                assert_eq!(parsed.get("fault_epoch").and_then(Value::as_u64), Some(0));
                assert_eq!(parsed.get("rss_mib").and_then(Value::as_f64), Some(22.5));
                Ok::<(), HarnessError>(())
            }
            .await;
            let close = lab.close().await;
            result?;
            close
        })
    }
}
