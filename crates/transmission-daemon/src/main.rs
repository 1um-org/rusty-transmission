#![forbid(unsafe_code)]

use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use tr_engine::{EngineError, EnvMode, LogRing, VERSION};
use transmission_daemon::DaemonError;
use transmission_daemon::cli::{Cli, CliError, Mode, usage};
use transmission_daemon::run::{DaemonApp, run_healthcheck, run_telemetry};
use transmission_daemon::signals;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr().lock(), "{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), DaemonError> {
    signals::set_no_new_privs().map_err(EngineError::from)?;
    let mut args = std::env::args_os().skip(1).peekable();
    if args.next_if(|arg| arg == "entrypoint").is_some() {
        let ring = LogRing::default();
        ring.set_level(log::LevelFilter::Warn);
        ring.register()
            .map_err(io::Error::other)
            .map_err(CliError::from)?;
        return transmission_daemon::entrypoint::run(args).map(|never| match never {});
    }
    let mut args = args
        .map(|arg| {
            arg.into_string()
                .map_err(|_| CliError::Message("argument is not UTF-8".into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let env = EnvMode::Process;
    let health = args.iter().position(|arg| arg == "--healthcheck");
    let telemetry = args.iter().position(|arg| arg == "--telemetry");
    if let Some(position) = health.or(telemetry) {
        if health.is_some() && telemetry.is_some() {
            return Err(CliError::Unexpected("--telemetry".into()).into());
        }
        args.remove(position);
        let cli = Cli::parse(args)?;
        let directory = probe_config_dir(&cli, &env);
        if telemetry.is_some() {
            let json = run_telemetry(&directory, &cli, &env).map_err(|err| match err {
                DaemonError::HealthcheckFailed(msg) => {
                    DaemonError::Cli(CliError::Message(format!("telemetry failed: {msg}")))
                }
                other => other,
            })?;
            writeln!(io::stdout().lock(), "{json}").map_err(CliError::from)?;
            return Ok(());
        }
        return run_healthcheck(&directory, &cli, &env);
    }

    let cli = Cli::parse(&args)?;
    match cli.mode {
        Mode::Help => write!(io::stdout().lock(), "{}", usage()).map_err(CliError::from)?,
        Mode::Version => writeln!(io::stderr().lock(), "transmission-daemon {VERSION}")
            .map_err(CliError::from)?,
        Mode::DumpSettings => {
            let vars = std::env::vars_os().filter_map(|(key, value)| {
                Some((key.into_string().ok()?, value.into_string().ok()?))
            });
            let json = cli.dump_settings(&env, vars)?;
            writeln!(io::stdout().lock(), "{json}").map_err(CliError::from)?;
        }
        Mode::Run => return DaemonApp::run(cli),
    }
    Ok(())
}

fn probe_config_dir(cli: &Cli, env: &EnvMode) -> PathBuf {
    cli.config_dir
        .clone()
        .or_else(|| {
            env.var_os("TRANSMISSION_HOME")
                .filter(|dir| !dir.is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| PathBuf::from("/config"))
}
