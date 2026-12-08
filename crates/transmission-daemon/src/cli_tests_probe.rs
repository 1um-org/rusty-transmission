use std::path::PathBuf;

use crate::cli::{Cli, CliError, Mode};

#[test]
fn probe_telemetry_parses_with_config_dir() -> Result<(), CliError> {
    let cli = Cli::parse(["--telemetry", "-g", "/cfg"])?;
    assert_eq!(cli.mode, Mode::Telemetry);
    assert_eq!(cli.config_dir, Some(PathBuf::from("/cfg")));
    let cli = Cli::parse(["-g", "/cfg", "--healthcheck"])?;
    assert_eq!(cli.mode, Mode::Healthcheck);
    Ok(())
}

#[test]
fn probe_help_wins_over_probe_modes() -> Result<(), CliError> {
    for args in [["--telemetry", "--help"], ["-h", "--healthcheck"]] {
        assert_eq!(Cli::parse(args)?.mode, Mode::Help);
    }
    Ok(())
}

#[test]
fn probe_modes_are_mutually_exclusive() {
    for args in [
        ["--healthcheck", "--telemetry"],
        ["--telemetry", "--healthcheck"],
    ] {
        assert!(matches!(Cli::parse(args), Err(CliError::Unexpected(_))));
    }
}

#[test]
fn probe_flag_is_never_consumed_as_option_value() {
    assert!(matches!(
        Cli::parse(["-g", "--telemetry"]),
        Err(CliError::Missing(_))
    ));
}
