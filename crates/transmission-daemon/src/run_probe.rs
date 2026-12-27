#![forbid(unsafe_code)]

//! Daemon startup preparation, single-threaded runtime setup, and CLI probe runners.

use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, io};

use tokio::runtime::{Builder, Runtime};
use tr_engine::{ConfigLock, EngineError, EnvMode, acquire_config_lock, recover_settings_backup};

use super::DaemonApp;
use crate::DaemonError;
use crate::cli::Cli;
use crate::config_load::{LoadedConfig, load_with_policy};
use crate::signals;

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
}

pub fn prepare(cli: &Cli, env: &EnvMode) -> Result<(LoadedConfig, ConfigLock), DaemonError> {
    let directory = cli.config_path(env);
    let profile = cli.profile(env)?;
    fs::create_dir_all(&directory).map_err(EngineError::from)?;
    let lock = acquire_config_lock(&directory)?;
    recover_settings_backup(&directory, &lock, profile)?;
    let loaded = load_with_policy(&directory, &lock, cli, env, true)?;
    if loaded.secret_mode {
        crate::entrypoint::enforce_mode(&directory, profile)?;
    }
    Ok((loaded, lock))
}

pub fn finish_runtime(runtime: Runtime, lock: ConfigLock, deadline: Instant) {
    runtime.shutdown_timeout(deadline.saturating_duration_since(Instant::now()));
    drop(lock);
}

pub fn run_healthcheck(directory: &Path, cli: &Cli, env: &EnvMode) -> Result<(), DaemonError> {
    run_probe(crate::healthcheck::check_with_cli(directory, cli, env))
}

pub fn run_telemetry(directory: &Path, cli: &Cli, env: &EnvMode) -> Result<String, DaemonError> {
    run_probe(crate::healthcheck::telemetry_with_cli(directory, cli, env))
}

fn run_probe<T>(
    future: impl std::future::Future<Output = Result<T, DaemonError>>,
) -> Result<T, DaemonError> {
    let runtime = probe_runtime().map_err(EngineError::from)?;
    let result = runtime.block_on(future);
    runtime.shutdown_timeout(Duration::ZERO);
    result
}

fn probe_runtime() -> io::Result<Runtime> {
    Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
}

fn runtime() -> io::Result<Runtime> {
    Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(32)
        .build()
}
