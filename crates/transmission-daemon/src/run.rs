//! Single-threaded daemon runtime and shutdown ownership.

use std::time::{Duration, Instant};
use std::{fs, io, path::Path};

use tokio::runtime::{Builder, Runtime};
use tokio::sync::watch;
use tr_engine::{ConfigLock, Engine, EngineError, EngineEvent, EngineSeams, EnvMode};
use tr_engine::{acquire_config_lock, recover_settings_backup};

use crate::DaemonError;
use crate::cli::Cli;
use crate::config_load::{LoadedConfig, config_load};
use crate::rpc::{AntiBruteForce, BoundRpcServer, MethodCtx, RpcServer, RpcShutdown};
use crate::signals::{self, PidFile, SignalEvent, Signals};
use crate::watchdir::Watchdir;

#[path = "run_helper.rs"]
mod run_helper;
#[path = "run_logging.rs"]
mod run_logging;

use run_helper::{
    ReloadFuture, Reloaded, boot_load_torrents, close_engine, optional, reject_empty_settings,
    start_paused, sync_session, watch_with_logs,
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
    pub fn run(cli: Cli) -> Result<(), DaemonError> {
        let app = Self {
            cli,
            env: EnvMode::Process,
        };
        signals::protect_process().map_err(EngineError::from)?;
        let (config, lock) = prepare(&app.cli, &app.env)?;
        signals::apply_umask(&config.engine);
        #[cfg(target_os = "linux")]
        if !app.cli.foreground {
            nix::unistd::daemon(true, false)
                .map_err(io::Error::from)
                .map_err(EngineError::from)?;
        }
        let runtime = runtime().map_err(EngineError::from)?;
        match runtime.block_on(app.run_session(config, lock)) {
            Ok(exit) => {
                finish_runtime(runtime, exit.lock, exit.deadline);
                exit.result
            }
            Err(error) => {
                runtime.shutdown_timeout(Duration::ZERO);
                Err(error)
            }
        }
    }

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
        let engine = Engine::start(
            loaded.engine,
            EngineSeams {
                env: self.env.clone(),
                ..EngineSeams::default()
            },
            lock,
        )
        .await?;
        if let Err(error) = boot_load_torrents(&engine.handle(), start_paused).await {
            let deadline = Instant::now() + SHUTDOWN_GRACE;
            let lock = close_engine(engine, deadline).await;
            return Ok(Exit {
                result: Err(error.into()),
                lock,
                deadline,
            });
        }
        let result = logs
            .register(engine.log_ring(), level)
            .map_err(EngineError::from)
            .map_err(DaemonError::from)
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
                signals::notify(
                    &self.env,
                    &format!("READY=1\nMAINPID={}", std::process::id()),
                );
                self.drive(engine, &mut signals, watcher, &mut logs, rpc)
                    .await
            }
            Err(error) => {
                let deadline = Instant::now() + SHUTDOWN_GRACE;
                let lock = close_engine(engine, deadline).await;
                Exit {
                    result: Err(error),
                    lock,
                    deadline,
                }
            }
        };
        logs.flush();
        Ok(exit)
    }

    async fn drive(
        &self,
        engine: Engine,
        signals: &mut Signals,
        mut watcher: Option<Watchdir>,
        logs: &mut LogOutput,
        rpc: RpcDriver,
    ) -> Exit {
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
        let rpc = server.run();
        tokio::pin!(rpc);
        let mut reload: Option<ReloadFuture<'_>> = None;
        let exit = loop {
            tokio::select! {
                biased;
                event = signals.next() => match event {
                    SignalEvent::Stop => break DriveExit::Stop(Ok(())),
                    SignalEvent::Reload if reload.is_none() => {
                        logs.reopen(self.cli.logfile.as_deref());
                        log::info!("Reloading settings");
                        signals::notify(&self.env, "RELOADING=1\nSTATUS=Reloading settings");
                        reload = Some(Box::pin(self.reload(&engine, &abf)));
                    }
                    SignalEvent::Reload => {}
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
                        sync_session(&handle, watcher.as_mut(), &abf).await;
                    }
                    Ok(_) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => events_open = false,
                },
                result = &mut rpc => break DriveExit::RpcFinished(result),
                result = optional(reload.as_mut().map(|reload| reload.as_mut())) => {
                    reload = None;
                    match result {
                        Ok((level, next_watcher)) => {
                            watcher = next_watcher;
                            logs.set_level(level);
                            log::info!("Settings reload complete");
                            signals::notify(&self.env, "READY=1\nSTATUS=Reload complete");
                        }
                        Err(error) => {
                            log::warn!("Settings reload failed: {error}");
                            signals::notify(&self.env, "READY=1\nSTATUS=Reload failed");
                        }
                    }
                }
                result = watch_with_logs(
                    optional(watcher.as_mut().map(|watcher| watcher.next(&handle))),
                    &mut tick,
                    logs,
                ) => {
                    if let Err(error) = result {
                        log::warn!("Watch directory stopped: {error}");
                        watcher = None;
                    }
                }
            }
        };
        drop(reload);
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

    async fn reload(&self, engine: &Engine, abf: &AntiBruteForce) -> Result<Reloaded, DaemonError> {
        let directory = self.cli.config_path(&self.env);
        let profile = self.cli.profile(&self.env)?;
        recover_settings_backup(&directory, engine.config_lock(), profile)?;
        reject_empty_settings(&directory)?;
        let loaded = config_load(&directory, engine.config_lock(), &self.cli, &self.env)?;
        loaded.warnings.iter().for_each(|line| log::warn!("{line}"));
        let watcher = Watchdir::from_config(&loaded.engine)?;
        abf.apply(&loaded.rpc);
        let level = log_level(&loaded.engine);
        engine.handle().reload(loaded.engine).await?;
        Ok((level, watcher))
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

struct Exit {
    result: Result<(), DaemonError>,
    lock: ConfigLock,
    deadline: Instant,
}

pub(crate) fn prepare(cli: &Cli, env: &EnvMode) -> Result<(LoadedConfig, ConfigLock), DaemonError> {
    let directory = cli.config_path(env);
    let profile = cli.profile(env)?;
    fs::create_dir_all(&directory).map_err(EngineError::from)?;
    let lock = acquire_config_lock(&directory)?;
    recover_settings_backup(&directory, &lock, profile)?;
    let loaded = config_load(&directory, &lock, cli, env)?;
    if loaded.secret_mode {
        crate::entrypoint::enforce_mode(&directory, profile)?;
    }
    Ok((loaded, lock))
}

pub(crate) fn finish_runtime(runtime: Runtime, lock: ConfigLock, deadline: Instant) {
    runtime.shutdown_timeout(deadline.saturating_duration_since(Instant::now()));
    drop(lock);
}

pub fn run_healthcheck(directory: &Path, env: &EnvMode) -> Result<(), DaemonError> {
    let runtime = runtime().map_err(EngineError::from)?;
    let result = runtime.block_on(crate::healthcheck::check(directory, env));
    runtime.shutdown_timeout(Duration::ZERO);
    result
}

fn runtime() -> io::Result<Runtime> {
    Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()
}
