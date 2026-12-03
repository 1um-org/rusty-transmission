//! Native comparative benchmark and release thresholds.

use std::ffi::OsString;
use std::io::{self, Write as _};

use serde::Serialize;
use serde_json::json;
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::cli::BenchOpts;
use crate::oracle::Target;

#[path = "bench_live.rs"]
mod live;
#[path = "bench_peers.rs"]
mod peers;
#[path = "bench_proc.rs"]
mod process;
#[path = "bench_tracker.rs"]
mod tracker;

pub(crate) use live::{Daemon, Launch, native_platform};
use process::median;
pub(crate) use process::{ProcSample, RunDirectory, ensure, error};
pub use tracker::worker as tracker_worker;

const PORT_REVISION: &str = "ab90006112d72e49cbbc2ffedbdd89f549486b93";
const STABILITY: f64 = 0.05;
const RSS_CAPS: [f64; 3] = [12.0, 44.0, 66.0];

#[derive(Debug, Clone, Copy, Serialize)]
struct Trial {
    rss_mib: [f64; 3],
    threads: usize,
    fds: usize,
    cpu_ticks: f64,
    rate_mib_s: f64,
    rpc_p95_ms: f64,
    stop_s: f64,
}

impl Trial {
    fn primary(self) -> [f64; 5] {
        let [i, s, p] = self.rss_mib;
        [i, s, p, self.cpu_ticks, self.rate_mib_s]
    }

    fn absolute(self) -> Result<(), HarnessError> {
        for (value, cap) in self.rss_mib.into_iter().zip(RSS_CAPS) {
            ensure(
                value <= cap,
                format!("RSS {value:.2} MiB exceeds {cap} MiB"),
            )?;
        }
        ensure(
            self.threads <= 6 && self.fds <= 346,
            format!("threads/FD limit exceeded: {self:?}"),
        )?;
        ensure(
            self.stop_s <= 8.0,
            format!("shutdown exceeded eight seconds: {}s", self.stop_s),
        )?;
        ensure(
            self.rpc_p95_ms <= 15.0,
            format!("RPC p95 exceeded 15 ms: {}", self.rpc_p95_ms),
        )
    }
}

pub fn run(options: &BenchOpts, env: &EnvMode) -> Result<(), HarnessError> {
    ensure(
        options.runs == 7,
        "bench requires exactly seven measured runs",
    )?;
    ensure(
        !(options.waive_port_bench && options.port_image.is_some()),
        "--port-image conflicts with --waive-port-bench",
    )?;
    let platform = native_platform()?;
    let images: Vec<_> = [Target::Reference, Target::Port, Target::Product]
        .into_iter()
        .filter(|&target| target != Target::Port || !options.waive_port_bench)
        .map(|target| {
            let explicit = match target {
                Target::Port => options.port_image.as_ref(),
                Target::Product => options.image.as_ref(),
                Target::Reference => None,
            };
            Image::inspect(
                target,
                explicit.cloned().unwrap_or_else(|| target.image(env)),
                platform,
            )
        })
        .collect::<Result<_, _>>()?;

    let dh_ms = process::time_dh()?;
    ensure(
        dh_ms <= 0.25,
        format!("DH768 keypair plus shared secret took {dh_ms:.3} ms"),
    )?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let directory = RunDirectory::new("bench")?;
    let reference = images
        .iter()
        .find(|image| image.target == Target::Reference)
        .ok_or_else(|| error("missing native C++ reference image"))?;
    let fixture = runtime.block_on(process::Fixture::start(
        &directory, reference, platform, env,
    ))?;
    for image in &images {
        runtime.block_on(fixture.trial(image, platform, env))?;
    }
    let mut err = io::stderr().lock();
    for attempt in 1..=4 {
        let mut samples = vec![Vec::new(); images.len()];
        for rotate in 0..options.runs as usize {
            let split = rotate % images.len();
            let (before, after) = samples.split_at_mut(split);
            let (image_before, image_after) = images.split_at(split);
            for (image, output) in image_after
                .iter()
                .zip(after)
                .chain(image_before.iter().zip(before))
            {
                let t = runtime.block_on(fixture.trial(image, platform, env))?;
                let _ = writeln!(err, "bench a{attempt} r{rotate} {:?}: {t:?}", image.target);
                output.push(t);
            }
        }
        if samples.iter().all(|series| stable(series)) {
            return report(&images, &samples, attempt, dh_ms, options.waive_port_bench);
        }
        for (img, s) in images.iter().zip(&samples) {
            let _ = writeln!(err, "bench a{attempt} {:?} cv={:?}", img.target, cvs(s));
        }
    }
    Err(error(
        "coefficient of variation exceeded 5% after four complete benchmark attempts",
    ))
}

struct Image {
    target: Target,
    name: OsString,
    digest: String,
}

impl Image {
    fn inspect(target: Target, name: OsString, platform: &str) -> Result<Self, HarnessError> {
        ensure(
            !name.is_empty() && !name.as_encoded_bytes().starts_with(b"-"),
            "invalid image reference",
        )?;
        let format = "{{.Architecture}} {{.Id}} {{with .Config.Labels}}{{index . \"org.opencontainers.image.revision\"}}{{end}}";
        let output = live::docker(
            std::process::Command::new("docker")
                .args(["image", "inspect", "--format", format])
                .arg(&name),
        )?;
        let mut parts = output.split_whitespace();
        let arch = parts
            .next()
            .ok_or_else(|| error("missing image architecture"))?;
        let digest = parts
            .next()
            .ok_or_else(|| error("missing local image ID"))?;
        ensure(
            platform.strip_prefix("linux/") == Some(arch),
            format!("selected image is not native {platform}"),
        )?;
        ensure(
            digest.strip_prefix("sha256:").is_some_and(|hex| {
                hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
            }),
            "invalid local image digest",
        )?;
        if target == Target::Port {
            ensure(
                parts.next() == Some(PORT_REVISION),
                "port image has the wrong OCI revision",
            )?;
        }
        Ok(Self {
            target,
            name,
            digest: digest.to_owned(),
        })
    }
}

fn cvs(series: &[Trial]) -> [f64; 5] {
    std::array::from_fn(|index| {
        let data: Vec<_> = series
            .iter()
            .filter_map(|t| t.primary().get(index).copied())
            .collect();
        if data.len() != 7 || data.iter().any(|s| !s.is_finite() || *s < 0.0) {
            return f64::NAN;
        }
        let mean = data.iter().sum::<f64>() / data.len() as f64;
        let var = data.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / (data.len() - 1) as f64;
        if mean > 0.0 {
            return var.sqrt() / mean;
        }
        f64::NAN
    })
}

fn stable(series: &[Trial]) -> bool {
    cvs(series)
        .into_iter()
        .all(|v| v.is_finite() && v <= STABILITY)
}

fn report(
    images: &[Image],
    samples: &[Vec<Trial>],
    attempt: u32,
    dh_ms: f64,
    waived: bool,
) -> Result<(), HarnessError> {
    let series = |target| {
        images
            .iter()
            .zip(samples)
            .find_map(|(image, samples)| (image.target == target).then_some(samples))
    };
    let product = series(Target::Product).ok_or_else(|| error("missing product samples"))?;
    let reference = series(Target::Reference).ok_or_else(|| error("missing C++ samples"))?;
    for sample in product {
        sample.absolute()?;
    }
    compare(product, reference, 1.15, 0.85, false)?;
    if let Some(port) = series(Target::Port) {
        compare(product, port, 1.10, 0.95, true)?;
    }
    let targets: Vec<_> = images
        .iter()
        .zip(samples)
        .map(|(image, trials)| {
            json!({
                "target": format!("{:?}", image.target),
                "image": image.name.to_string_lossy(),
                "local_digest": image.digest,
                "samples": trials,
            })
        })
        .collect();
    let mut stdout = io::stdout().lock();
    if waived {
        writeln!(stdout, "PORT_BENCH_WAIVED Q-09")?;
    }
    writeln!(
        stdout,
        "{}",
        json!({"attempt":attempt,"dh768_ms":dh_ms,"port_waiver":waived.then_some("PORT_BENCH_WAIVED Q-09"),"targets":targets})
    )?;
    Ok(())
}

fn compare(
    product: &[Trial],
    baseline: &[Trial],
    max_cpu: f64,
    min_rate: f64,
    port: bool,
) -> Result<(), HarnessError> {
    let mid = |data: &[Trial], field: fn(&Trial) -> f64| median(data.iter().map(field));
    let rss = |s: &[Trial], i: usize| median(s.iter().filter_map(|t| t.rss_mib.get(i).copied()));
    ensure(
        mid(product, |t| t.cpu_ticks) <= max_cpu * mid(baseline, |t| t.cpu_ticks),
        "CPU ratio exceeded baseline ceiling",
    )?;
    ensure(
        mid(product, |t| t.rate_mib_s) >= min_rate * mid(baseline, |t| t.rate_mib_s),
        "transfer rate below baseline floor",
    )?;
    if port {
        ensure(
            mid(product, |t| t.rpc_p95_ms) <= 1.10 * mid(baseline, |t| t.rpc_p95_ms),
            "RPC p95 exceeded port ratio",
        )?;
        for index in 0..RSS_CAPS.len() {
            ensure(
                rss(product, index) <= 1.05 * rss(baseline, index),
                "RSS exceeded port ratio",
            )?;
        }
    }
    Ok(())
}
