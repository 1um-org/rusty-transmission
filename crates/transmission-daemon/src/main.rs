#![forbid(unsafe_code)]

use std::io::{self, Write as _};
use std::process::ExitCode;

use tr_engine::{EnvMode, VERSION};
use transmission_daemon::DaemonError;
use transmission_daemon::cli::{Cli, CliError, Mode, usage};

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
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| CliError::Message("argument is not UTF-8".into()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if matches!(args.as_slice(), [flag] if flag == "--healthcheck") {
        return Err(DaemonError::HealthcheckFailed(
            "daemon RPC healthcheck inactive".into(),
        ));
    }

    let cli = Cli::parse(&args)?;
    match cli.mode {
        Mode::Help => write!(io::stdout().lock(), "{}", usage()).map_err(CliError::from)?,
        Mode::Version => writeln!(io::stderr().lock(), "transmission-daemon {VERSION}")
            .map_err(CliError::from)?,
        Mode::DumpSettings => {
            let env = EnvMode::Process;
            let vars = std::env::vars_os().filter_map(|(key, value)| {
                Some((key.into_string().ok()?, value.into_string().ok()?))
            });
            let json = cli.dump_settings(&env, vars)?;
            writeln!(io::stdout().lock(), "{json}").map_err(CliError::from)?;
        }
        Mode::Run => {
            return Err(CliError::Message(
                "daemon event loop not active without runtime runner".into(),
            )
            .into());
        }
    }
    Ok(())
}
