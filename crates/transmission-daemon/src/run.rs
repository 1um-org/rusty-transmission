//! Single-threaded daemon runtime and shutdown ownership.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use tokio::sync::watch;
use tr_engine::{ConfigLock, Engine, EngineError, EngineEvent, EngineSeams, EnvMode};

use crate::DaemonError;
use crate::cli::Cli;
use crate::config_load::LoadedConfig;
use crate::peer_port_file::PeerPortFile;
use crate::rpc::{AntiBruteForce, BoundRpcServer, MethodCtx, RpcBind, RpcServer, RpcShutdown};
use crate::signals::{self, PidFile, SignalEvent, Signals};
use crate::watchdir::Watchdir;

#[path = "run_helper.rs"]
mod run_helper;
#[path = "run_logging.rs"]
mod run_logging;
#[path = "run_probe.rs"]
mod run_probe;
#[path = "run_reload.rs"]
mod run_reload;

pub use run_probe::{finish_runtime, prepare, run_healthcheck, run_telemetry};

use run_helper::{
    Exit, ReloadFuture, WatchDriver, boot_load_torrents, close_engine, fail_exit, optional,
    start_paused, sync_session,
};

#[cfg(test)]
#[path = "run_boot_tests.rs"]
mod run_boot_tests;
use run_logging::{LogOutput, log_level};

const SHUTDOWN_GRACE: Duration = Duration::from_secs(8);
const LOG_INTERVAL: Duration = Duration::from_secs(1);

pub struct DaemonApp {
    cli: Cli,
    env: EnvMode,
}

impl DaemonApp {
    async fn run_session(
        &self,
        loaded: LoadedConfig,
        lock: ConfigLock,
    ) -> Result<Exit, DaemonError> {
        let mut signals = Signals::new().map_err(EngineError::from)?;
        let mut logs = LogOutput::open(self.cli.logfile.as_deref()).map_err(EngineError::from)?;
        let watcher = Watchdir::from_config(&loaded.engine)?;
        let _pidfile = PidFile::from_config(&loaded.engine).map_err(EngineError::from)?;
        let level = log_level(&loaded.engine);
        let methods = (loaded.engine.roots.clone(), loaded.engine.profile);
        let start_paused = start_paused(&loaded.engine.raw_settings);
        let peer_port = crate::peer_port_file::settings_port(&loaded.engine.raw_settings);
        let port_file = PeerPortFile::from_env(&self.env, peer_port);
        let config_dir = loaded.engine.config_dir.clone();
        let engine = Engine::start(
            loaded.engine,
            EngineSeams {
                env: self.env.clone(),
                ..EngineSeams::default()
            },
            lock,
        )
        .await?;
        let previous_exit = crate::exit_reason::take(&config_dir);
        if let Err(error) = engine.handle().note_previous_exit(previous_exit).await {
            return Ok(fail_exit(engine, error.into(), SHUTDOWN_GRACE).await);
        }
        if let Err(error) = boot_load_torrents(&engine.handle(), start_paused).await {
            return Ok(fail_exit(engine, error.into(), SHUTDOWN_GRACE).await);
        }
        let result = logs
            .register(engine.log_ring(), level)
            .map_err(|error| DaemonError::from(EngineError::from(error)))
            .and_then(|()| {
                let ctx = MethodCtx::new(engine.handle(), methods.0, methods.1);
                let (server, shutdown) = RpcServer::new(loaded.rpc, ctx);
                let closed = server.shutdown.clone();
                Ok(RpcDriver {
                    server: server.bind()?,
                    shutdown,
                    closed,
                })
            });
        let exit = match result {
            Ok(rpc) => {
                loaded.warnings.iter().for_each(|line| log::warn!("{line}"));
                log::info!("Transmission session started");
                run_helper::warn_low_nofile();
                logs.flush();
                let pid = std::process::id();
                signals::notify(&self.env, &format!("READY=1\nMAINPID={pid}"));
                let port_file = port_file.map(|file| (file, config_dir));
                self.drive(engine, &mut signals, watcher, &mut logs, rpc, port_file)
                    .await
            }
            Err(error) => fail_exit(engine, error, SHUTDOWN_GRACE).await,
        };
        logs.flush();
        Ok(exit)
    }

    async fn drive(
        &self,
        engine: Engine,
        signals: &mut Signals,
        watcher: Option<Watchdir>,
        logs: &mut LogOutput,
        rpc: RpcDriver,
        port_file: Option<(PeerPortFile, PathBuf)>,
    ) -> Exit {
        let (mut port_file, config_dir) = port_file.unzip();
        let RpcDriver {
            server,
            shutdown,
            closed: mut rpc_closed,
        } = rpc;
        let handle = engine.handle();
        let mut died = engine.died();
        let mut events = engine.events();
        let mut events_open = true;
        let mut tick = tokio::time::interval(LOG_INTERVAL);
        let abf = server.anti_brute_force_handle();
        let live_bind = server.local_bind();
        let rpc = server.run();
        tokio::pin!(rpc);
        let mut reload: Option<ReloadFuture<'_>> = None;
        let mut reload_pending = false;
        let mut watcher = WatchDriver::new(&handle, watcher);
        let exit = loop {
            tokio::select! {
                biased;
                event = signals.next() => match event {
                    SignalEvent::Stop => break DriveExit::Stop(Ok(())),
                    SignalEvent::Reload if reload.is_none() => {
                        reload = Some(self.start_reload(&engine, &abf, live_bind.clone(), logs));
                    }
                    SignalEvent::Reload => reload_pending = true,
                },
                _ = rpc_closed.wait_for(|closed| *closed) => break DriveExit::Stop(Ok(())),
                died = died.wait_for(Option::is_some) => {
                    let reason = died.ok().and_then(|reason| reason.clone())
                        .unwrap_or_else(|| "Session reactor stopped".into());
                    break DriveExit::Stop(Err(EngineError::from(io::Error::other(reason)).into()));
                }
                event = events.recv(), if events_open => match event {
                    Ok(EngineEvent::SessionChanged)
                    | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        sync_session(&handle, &watcher, &abf).await;
                    }
                    Ok(_) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => events_open = false,
                },
                result = &mut rpc => break DriveExit::RpcFinished(result),
                result = optional(reload.as_mut().map(|reload| reload.as_mut())) => {
                    reload = None;
                    match result {
                        Ok((level, next_watcher, peer_port)) => {
                            watcher.replace(next_watcher);
                            port_file.iter_mut().for_each(|file| file.reset(peer_port));
                            logs.set_level(level);
                            log::info!("Settings reload complete");
                            signals::notify(&self.env, "READY=1\nSTATUS=Reload complete");
                        }
                        Err(error) => {
                            log::warn!("Settings reload failed: {error}");
                            signals::notify(&self.env, "READY=1\nSTATUS=Reload failed");
                        }
                    }
                    logs.flush();
                    if std::mem::take(&mut reload_pending) {
                        reload = Some(self.start_reload(&engine, &abf, live_bind.clone(), logs));
                    }
                }
                _ = tick.tick() => logs.flush(),
                port = optional(port_file.as_mut().map(PeerPortFile::next_port)) => match port {
                    Ok(port) => PeerPortFile::apply_opt(port_file.as_mut(), &handle, port).await,
                    // `next_port` only fails when the sidecar's namespace changed.
                    Err(error) => {
                        config_dir.iter().for_each(|dir| crate::exit_reason::record_netns_rejoin(dir));
                        break DriveExit::Stop(Err(error));
                    }
                },
                result = watcher.poll_step() => {
                    let (added, errors) = watcher.take_telemetry();
                    abf.record_watchdir(added, errors);
                    if let Err(error) = result {
                        log::warn!("Watch directory stopped: {error}");
                    }
                }
            }
        };
        drop((watcher, reload));
        let deadline = Instant::now() + SHUTDOWN_GRACE;
        log::info!("Closing transmission session");
        signals::notify(&self.env, "STOPPING=1\nSTATUS=Closing transmission session");
        shutdown.request();
        let finish_rpc = async {
            match exit {
                DriveExit::RpcFinished(result) => result,
                DriveExit::Stop(result) => {
                    let wait = tokio::time::timeout_at(deadline.into(), rpc).await;
                    result.and(wait.unwrap_or(Ok(())))
                }
            }
        };
        let (result, lock) = tokio::join!(biased; finish_rpc, close_engine(engine, deadline));
        Exit {
            result,
            lock,
            deadline,
        }
    }

    fn start_reload<'a>(
        &'a self,
        engine: &'a Engine,
        abf: &'a AntiBruteForce,
        live_bind: Option<RpcBind>,
        logs: &mut LogOutput,
    ) -> ReloadFuture<'a> {
        logs.reopen(self.cli.logfile.as_deref());
        log::info!("Reloading settings");
        logs.flush();
        signals::notify(&self.env, "RELOADING=1\nSTATUS=Reloading settings");
        Box::pin(run_reload::reload(
            &self.cli, &self.env, engine, abf, live_bind,
        ))
    }
}

struct RpcDriver {
    server: BoundRpcServer,
    shutdown: RpcShutdown,
    closed: watch::Receiver<bool>,
}

enum DriveExit {
    RpcFinished(Result<(), DaemonError>),
    Stop(Result<(), DaemonError>),
}
