//! Daemon command-line options and settings precedence.

use std::path::PathBuf;

use serde_json::Value;
use tr_engine::{EnvMode, PrivacyProfile};

#[path = "cli_flags.rs"]
mod cli_flags;
#[path = "cli_settings.rs"]
mod cli_settings;

use cli_flags::Effect::{
    AnyFetch, Bool, Config, FixedInt, FixedText, Foreground, Level, Logfile, Number as Numeric,
    Privacy, PrivateFetch, Scripts, Text, Transports, Utp,
};
use cli_flags::Number::{Count, Port, Ratio};
use cli_flags::{Effect, FLAGS, Flag, Number, find_flag};

pub(crate) use cli_settings::apply_env_mode;
pub use cli_settings::{apply_environment, default_config_dir, default_download_dir};

#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("unexpected argument {0:?}")]
    Unexpected(String),
    #[error("invalid value for --{0}")]
    Invalid(&'static str),
    #[error("--{0} requires a value")]
    Missing(&'static str),
    #[error("invalid environment setting {0}")]
    Environment(String),
    #[error("invalid settings file: {0}")]
    Settings(#[from] tr_codec::CodecError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Message(String),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Run,
    Help,
    Version,
    DumpSettings,
    Healthcheck,
    Telemetry,
}

#[derive(Clone, Default)]
pub struct Cli {
    pub mode: Mode,
    pub config_dir: Option<PathBuf>,
    pub logfile: Option<PathBuf>,
    pub foreground: bool,
    pub privacy_profile: Option<PrivacyProfile>,
    pub allow_private_fetch: Option<bool>,
    pub allow_any_fetch_target: bool,
    pub allow_scripts: Option<bool>,
    edits: Vec<Edit>,
}

#[derive(Clone)]
enum Edit {
    Set(&'static str, Value),
    Utp(bool),
}

/// Probe modes live outside the upstream option table so `--help` stays at parity.
fn probe_mode(arg: &str) -> Option<Mode> {
    match arg {
        "--healthcheck" => Some(Mode::Healthcheck),
        "--telemetry" => Some(Mode::Telemetry),
        _ => None,
    }
}

impl Cli {
    pub fn parse(args: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self, CliError> {
        let args: Vec<_> = args.into_iter().collect();
        if args
            .iter()
            .any(|arg| matches!(arg.as_ref(), "-h" | "--help"))
        {
            return Ok(Self {
                mode: Mode::Help,
                ..Self::default()
            });
        }
        let mut this = Self::default();
        let mut probe: Option<Mode> = None;
        let mut args = args.iter().map(AsRef::as_ref).peekable();
        while let Some(arg) = args.next() {
            if let Some(mode) = probe_mode(arg) {
                if probe.is_some_and(|prior| prior != mode) {
                    return Err(CliError::Unexpected("--telemetry".into()));
                }
                probe = Some(mode);
                continue;
            }
            let (flag, attached) =
                find_flag(arg).ok_or_else(|| CliError::Unexpected(arg.to_owned()))?;
            let arg = match (attached, flag.requires_arg(), flag.permits_bool()) {
                (Some(arg), _, _) => arg,
                (None, true, _) => args
                    .next_if(|arg| find_flag(arg).is_none() && probe_mode(arg).is_none())
                    .ok_or(CliError::Missing(flag.1))?,
                (None, _, true) => args
                    .next_if(|arg| matches!(*arg, "true" | "false"))
                    .unwrap_or("true"),
                _ => "",
            };
            this.apply(flag, arg)?;
            if this.mode == Mode::Version {
                break;
            }
        }
        if let Some(mode) = probe
            && matches!(this.mode, Mode::Run | Mode::DumpSettings)
        {
            this.mode = mode;
        }
        Ok(this)
    }

    fn set(&mut self, key: &'static str, value: impl Into<Value>) {
        self.edits.push(Edit::Set(key, value.into()));
    }

    fn apply(&mut self, flag: &Flag, arg: &str) -> Result<(), CliError> {
        match flag.2 {
            Effect::Mode(mode) => self.mode = mode,
            Config => {
                self.config_dir.get_or_insert_with(|| arg.into());
            }
            Logfile => self.logfile = Some(arg.into()),
            Foreground => self.foreground = true,
            Bool(key, value) => self.set(key, value),
            FixedInt(key, value) => self.set(key, value),
            FixedText(key, value) => self.set(key, value),
            Text(key, enable) => {
                self.set(key, arg);
                if let Some(key) = enable {
                    self.set(key, true);
                }
            }
            Numeric(key, kind) => return self.number(key, kind, arg),
            Level => {
                let level = ["off", "critical", "error", "warn", "info", "debug", "trace"]
                    .iter()
                    .position(|level| level.eq_ignore_ascii_case(arg))
                    .ok_or(CliError::Invalid(flag.1))?;
                self.set("message_level", level);
            }
            Transports => self.set(
                "preferred_transports",
                Value::Array(arg.split_terminator(',').map(Value::from).collect()),
            ),
            Utp(enable) => self.edits.push(Edit::Utp(enable)),
            Privacy => self.privacy_profile = Some(parse_profile(arg)?),
            PrivateFetch => self.allow_private_fetch = Some(bool_value(flag, arg)?),
            AnyFetch => self.allow_any_fetch_target = bool_value(flag, arg)?,
            Scripts => self.allow_scripts = Some(bool_value(flag, arg)?),
        }
        Ok(())
    }

    fn number(&mut self, key: &'static str, kind: Number, arg: &str) -> Result<(), CliError> {
        let invalid = || CliError::Invalid(key);
        let value = match kind {
            Port => Value::from(arg.parse::<u16>().map_err(|_| invalid())?),
            Count => Value::from(
                arg.parse::<i64>()
                    .ok()
                    .filter(|&n| n >= 0)
                    .ok_or_else(invalid)?,
            ),
            Ratio => {
                let ratio = arg
                    .parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite())
                    .ok_or_else(invalid)?;
                self.set("ratio_limit_enabled", true);
                Value::from(ratio)
            }
        };
        self.set(key, value);
        Ok(())
    }

    pub fn profile(&self, env: &EnvMode) -> Result<PrivacyProfile, CliError> {
        if let Some(profile) = self.privacy_profile {
            return Ok(profile);
        }
        env.var("TR_PRIVACY_PROFILE")
            .filter(|value| !value.is_empty())
            .map_or(Ok(PrivacyProfile::UpstreamCompat), |value| {
                parse_profile(&value)
            })
    }

    pub fn effective_private_fetch(&self, profile: PrivacyProfile) -> bool {
        self.allow_private_fetch.unwrap_or(!profile.is_strict())
    }

    pub fn effective_scripts(&self, profile: PrivacyProfile) -> bool {
        self.allow_scripts.unwrap_or(!profile.is_strict())
    }
}

fn parse_profile(value: &str) -> Result<PrivacyProfile, CliError> {
    match value {
        "upstream-compat" => Ok(PrivacyProfile::UpstreamCompat),
        "vpn-strict" => Ok(PrivacyProfile::VpnStrict),
        "vpn-netns" => Ok(PrivacyProfile::VpnNetns),
        _ => Err(CliError::Invalid("privacy-profile")),
    }
}

fn bool_value(flag: &Flag, arg: &str) -> Result<bool, CliError> {
    arg.parse().map_err(|_| CliError::Invalid(flag.1))
}

pub fn usage() -> String {
    use std::fmt::Write as _;
    let mut out = String::from("Usage: transmission-daemon [options]\n\nOptions:\n  -h, --help\n");
    for flag in &FLAGS {
        let short = if flag.0.is_empty() {
            String::new()
        } else {
            format!("-{}, ", flag.0)
        };
        let argument = if flag.requires_arg() {
            " <value>"
        } else if flag.permits_bool() {
            "[=true|false]"
        } else {
            ""
        };
        let _ = writeln!(out, "  {short}--{}{argument}", flag.1);
    }
    out
}

#[cfg(test)]
mod numeric_tests {
    use super::*;

    #[test]
    fn invalid_numeric_flags_are_errors() {
        for args in [
            ["-p", "x"],
            ["-p", "70000"],
            ["-L", "-1"],
            ["-gsr", "nan"],
            ["--log-level", "verbose"],
        ] {
            assert!(
                matches!(Cli::parse(args), Err(CliError::Invalid(_))),
                "{args:?}"
            );
        }
        assert!(Cli::parse(["-p", "51413"]).is_ok());
    }

    #[test]
    fn merged_settings_enforces_numerics_utp_and_env_warnings() -> Result<(), CliError> {
        let dl = std::path::Path::new("/downloads");
        for bad in [Value::from(-1), Value::from(1.5)] {
            let file = serde_json::Map::from_iter([("peer-port".to_owned(), bad)]);
            assert!(Cli::default().merged_settings(file, [], dl).is_err());
        }
        let cli = Cli::parse(["--preferred-transports=tcp", "--utp"])?;
        let (merged, warnings) = cli.merged_settings(
            serde_json::Map::new(),
            [("tr_setting_peer_port".to_owned(), "12".to_owned())],
            dl,
        )?;
        assert_eq!(merged.get("utp_enabled"), Some(&Value::Bool(true)));
        assert_eq!(warnings.len(), 1);
        Ok(())
    }
}
