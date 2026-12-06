//! Bounded deterministic compatibility cases and build-profile comparison.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use tr_codec::InfoHash;
use tr_codec::crypto::{Sha1Hasher, Xoshiro256};
use tr_engine::EnvMode;

use crate::HarnessError;

#[path = "difftest_lib.rs"]
mod library;
#[path = "difftest_parsers.rs"]
mod parsers;
#[path = "difftest_peer.rs"]
mod peer;

const DEFAULT_SEED: u64 = 20_261_115;
const DEFAULT_CASES: u32 = 3000;
const DEFAULT_SESSIONS: u32 = 1500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suite {
    All,
    Parsers,
    Peer,
    Library,
}

impl Suite {
    fn selector(self) -> &'static str {
        match self {
            Self::All => "--all",
            Self::Parsers => "--parsers",
            Self::Peer => "--peer",
            Self::Library => "--lib",
        }
    }
}

#[derive(Debug)]
pub struct Options {
    suite: Suite,
    seed: u64,
    count: u32,
    session_count: u32,
    worker: bool,
    oracle: bool,
}

impl Options {
    pub fn parse(
        suite: Suite,
        mut args: impl Iterator<Item = OsString>,
    ) -> Result<Self, HarnessError> {
        let mut options = Self {
            suite,
            seed: DEFAULT_SEED,
            count: DEFAULT_CASES,
            session_count: DEFAULT_SESSIONS,
            worker: false,
            oracle: false,
        };
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--all") => options.suite = Suite::All,
                Some("--parsers") => options.suite = Suite::Parsers,
                Some("--peer") => options.suite = Suite::Peer,
                Some("--lib") => options.suite = Suite::Library,
                Some("--seed") => options.seed = number(args.next(), "--seed")?,
                Some("--count") => options.count = number(args.next(), "--count")?,
                Some("--session-count") => {
                    options.session_count = number(args.next(), "--session-count")?;
                }
                Some("--oracle") => options.oracle = true,
                Some("--emit-digest") => options.worker = true,
                _ => return Err(failure("unknown difftest option")),
            }
        }
        ensure(
            (1..=10_000).contains(&options.count) && (1..=5000).contains(&options.session_count),
            "--count must be 1–10000 and --session-count 1–5000",
        )?;
        ensure(
            !(options.worker && options.oracle),
            "--emit-digest cannot be combined with --oracle",
        )?;
        Ok(options)
    }
}

fn number<T: std::str::FromStr>(value: Option<OsString>, option: &str) -> Result<T, HarnessError> {
    value
        .as_deref()
        .and_then(|value| value.to_str())
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| failure(format!("invalid value for {option}")))
}

pub fn run(options: &Options, env: &EnvMode) -> Result<(), HarnessError> {
    let other_child = (!options.worker)
        .then(|| spawn_other(options))
        .transpose()?;
    let local = execute(options);
    let other_output = match other_child {
        Some(mut child) => {
            if local.is_err() {
                let _ = child.kill();
                let _ = child.wait();
                None
            } else {
                Some(child.wait_with_output()?)
            }
        }
        None => None,
    };
    let mut outputs = local?;
    if let Some(output) = &other_output {
        ensure(
            output.status.success(),
            format!(
                "other build profile failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ),
        )?;
    }
    if matches!(options.suite, Suite::All | Suite::Library) {
        library::daemon_parity(&mut outputs)?;
    }
    let transcript = outputs.finish();
    if let Some(output) = other_output {
        let other = String::from_utf8_lossy(&output.stdout);
        ensure(
            other.trim() == transcript,
            format!(
                "debug/release differ: local {transcript}, other {}",
                other.trim()
            ),
        )?;
    }
    writeln!(std::io::stdout().lock(), "{transcript}")?;
    if !options.worker && options.oracle {
        crate::disk_compat::run(env)?;
    }
    Ok(())
}

fn spawn_other(options: &Options) -> Result<Child, HarnessError> {
    let mut other = Command::new(env!("CARGO"));
    other
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args([
            "run",
            "--quiet",
            "--locked",
            "--offline",
            "-p",
            "tr-harness",
        ]);
    if cfg!(debug_assertions) {
        other.arg("--release");
    }
    other
        .args([
            "--",
            "difftest",
            options.suite.selector(),
            "--emit-digest",
            "--seed",
        ])
        .arg(options.seed.to_string())
        .arg("--count")
        .arg(options.count.to_string())
        .arg("--session-count")
        .arg(options.session_count.to_string())
        .spawn()
        .map_err(HarnessError::from)
}

fn execute(options: &Options) -> Result<Transcript, HarnessError> {
    let mut rng = Xoshiro256::from_seed(options.seed);
    let mut outputs = Transcript::new();
    if matches!(options.suite, Suite::All | Suite::Parsers) {
        parsers::run(&mut rng, options.count, &mut outputs)?;
    }
    if matches!(options.suite, Suite::All | Suite::Peer) {
        peer::run(&mut rng, options.count, options.session_count, &mut outputs)?;
    }
    if matches!(options.suite, Suite::All | Suite::Library) {
        library::run(&mut rng, options.count, &mut outputs)?;
    }
    Ok(outputs)
}

struct Transcript {
    hash: Sha1Hasher,
    counts: BTreeMap<&'static str, u32>,
    records: Vec<(&'static str, Vec<u8>)>,
}

impl Transcript {
    fn new() -> Self {
        Self {
            hash: Sha1Hasher::new(),
            counts: BTreeMap::new(),
            records: Vec::new(),
        }
    }

    fn record(&mut self, mode: &'static str, bytes: impl AsRef<[u8]>) {
        let bytes = bytes.as_ref();
        self.hash.update(&(mode.len() as u64).to_be_bytes());
        self.hash.update(mode.as_bytes());
        self.hash.update(&(bytes.len() as u64).to_be_bytes());
        self.hash.update(bytes);
        *self.counts.entry(mode).or_default() += 1;
        self.records.push((mode, bytes.to_vec()));
    }

    fn append(&mut self, other: Self) {
        for (mode, bytes) in other.records {
            self.record(mode, bytes);
        }
    }

    fn finish(self) -> String {
        format!(
            "difftest {} {:?}",
            InfoHash::from_bytes(self.hash.finalize()),
            self.counts
        )
    }
}

fn ensure(ok: bool, what: impl std::fmt::Display) -> Result<(), HarnessError> {
    if ok { Ok(()) } else { Err(failure(what)) }
}

fn failure(what: impl std::fmt::Display) -> HarnessError {
    HarnessError::Argument(what.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_modes_repeat_for_the_same_seed() -> Result<(), HarnessError> {
        let options = Options::parse(
            Suite::All,
            ["--count", "12", "--session-count", "4"]
                .into_iter()
                .map(OsString::from),
        )?;
        let first = execute(&options)?.finish();
        assert_eq!(first, execute(&options)?.finish());
        for mode in [
            "benc",
            "json",
            "metainfo",
            "magnet",
            "mse",
            "handshake",
            "msgs",
            "constants",
            "dht",
        ] {
            assert!(first.contains(&format!("\"{mode}\"")));
        }
        Ok(())
    }

    #[test]
    fn invalid_modes_and_unbounded_counts_fail() {
        for args in [
            ["--count", "0"],
            ["--session-count", "5001"],
            ["--unknown", "1"],
        ] {
            assert!(Options::parse(Suite::All, args.into_iter().map(OsString::from)).is_err());
        }
    }
}
