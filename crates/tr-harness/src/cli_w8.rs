#![forbid(unsafe_code)]

//! Options for local workload verification and manual torrent acceptance.

use std::ffi::OsString;

use super::{Command, argument, number};
use crate::HarnessError;

/// Duration for the in-process soak.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SoakOpts {
    pub hours: u64,
}

impl Default for SoakOpts {
    fn default() -> Self {
        Self { hours: 24 }
    }
}

/// Sample count and optional port-baseline selection for the benchmark.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BenchOpts {
    pub runs: u32,
    pub image: Option<OsString>,
    /// An explicit override. The runner selects the pinned baseline by default.
    pub port_image: Option<OsString>,
    pub waive_port_bench: bool,
}

impl Default for BenchOpts {
    fn default() -> Self {
        Self {
            runs: 7,
            image: None,
            port_image: None,
            waive_port_bench: false,
        }
    }
}

/// A user-supplied torrent path or a request for the isolated selftest.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RealTorrentOpts {
    pub torrent: Option<std::path::PathBuf>,
    pub local_selftest: bool,
}

pub(super) fn parse_soak(
    mut args: impl Iterator<Item = OsString>,
) -> Result<SoakOpts, HarnessError> {
    let mut options = SoakOpts::default();
    if let Some(flag) = args.next() {
        if flag != "--hours" {
            return Err(argument("expected --hours N"));
        }
        options.hours = positive(&mut args, "--hours")?;
        end(args)?;
    }
    Ok(options)
}

pub(super) fn parse_bench(args: impl Iterator<Item = OsString>) -> Result<Command, HarnessError> {
    let mut args = args.peekable();
    if args.peek().is_some_and(|flag| flag == "--tracker-worker") {
        let _ = args.next();
        let mut peer = || {
            let value = args
                .next()
                .ok_or_else(|| argument("missing benchmark seed address"))?;
            number(&value, "--tracker-worker")
        };
        let peers = [peer()?, peer()?];
        end(args)?;
        return Ok(Command::BenchTracker(peers));
    }
    let mut options = BenchOpts::default();
    let mut seen_runs = false;
    while let Some(flag) = args.next() {
        match flag.to_str() {
            Some("--runs") if !seen_runs => {
                options.runs = positive(&mut args, "--runs")?;
                seen_runs = true;
            }
            Some("--image") if options.image.is_none() => {
                options.image = Some(image(&mut args, "--image")?);
            }
            Some("--port-image") if options.port_image.is_none() && !options.waive_port_bench => {
                options.port_image = Some(image(&mut args, "--port-image")?);
            }
            Some("--waive-port-bench")
                if options.port_image.is_none() && !options.waive_port_bench =>
            {
                options.waive_port_bench = true;
            }
            _ => return Err(argument("unknown or conflicting bench option")),
        }
    }
    Ok(Command::Bench(options))
}

pub(super) fn parse_real_torrent(
    mut args: impl Iterator<Item = OsString>,
) -> Result<RealTorrentOpts, HarnessError> {
    let options = match args.next().as_deref().and_then(|value| value.to_str()) {
        Some("--torrent") => RealTorrentOpts {
            torrent: Some(
                args.next()
                    .filter(|path| !path.is_empty() && !path.as_encoded_bytes().starts_with(b"--"))
                    .ok_or_else(|| argument("--torrent requires a path"))?
                    .into(),
            ),
            local_selftest: false,
        },
        Some("--local-selftest") => RealTorrentOpts {
            torrent: None,
            local_selftest: true,
        },
        _ => {
            return Err(argument(
                "real-torrent requires --torrent PATH or --local-selftest",
            ));
        }
    };
    end(args)?;
    Ok(options)
}

fn image(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<OsString, HarnessError> {
    args.next()
        .filter(|value| !value.is_empty() && !value.as_encoded_bytes().starts_with(b"-"))
        .ok_or_else(|| argument(format!("{flag} requires an image reference")))
}

fn positive<T>(args: &mut impl Iterator<Item = OsString>, flag: &str) -> Result<T, HarnessError>
where
    T: std::str::FromStr + From<u8> + Ord,
{
    let value = args
        .next()
        .ok_or_else(|| argument(format!("{flag} requires a value")))?;
    let parsed = number(&value, flag)?;
    if parsed > T::from(0) {
        return Ok(parsed);
    }
    Err(argument(format!("{flag} requires a positive integer")))
}

fn end(mut args: impl Iterator<Item = OsString>) -> Result<(), HarnessError> {
    if args.next().is_some() {
        return Err(argument("unexpected extra harness arguments"));
    }
    Ok(())
}
