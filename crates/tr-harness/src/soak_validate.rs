//! Soak process ceilings, RSS trend validation, and resident-file checks.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};
use tr_codec::IpAddr;
use tr_codec::blocklist::{Range, encode_v3};
use tr_codec::crypto::{sha1_digest, sha256_digest};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta};
use tr_engine::EngineHandle;

use crate::HarnessError;
use crate::bench::{ProcSample, ensure, error};

use super::relay::TRACKER;

pub(super) const PIECE: usize = 16_384;
pub(super) type ResidentFiles = Vec<(PathBuf, [u8; 32])>;

pub(super) async fn populate(
    root: &Path,
    downloads: &Path,
    handle: &EngineHandle,
    count: usize,
) -> Result<(ResidentFiles, u64), HarnessError> {
    let trackers = AnnounceList::from_tiers(&[vec![format!("udp://{TRACKER}/announce")]]);
    let mut items = Vec::new();
    let mut first_id = None;
    for index in 0..count {
        let name = format!("soak-{index:03}.dat");
        let content = vec![index as u8; PIECE];
        let path = downloads.join(&name);
        let metainfo = root.join(format!("soak-{index:03}.torrent"));
        fs::write(&path, &content)?;
        fs::write(
            &metainfo,
            makemeta(&MakemetaInput {
                name: &name,
                files: &[(&name, PIECE as u64)],
                piece_size: PIECE as u32,
                piece_hashes: &[sha1_digest(&content)],
                announce_list: Some(&trackers),
                ..MakemetaInput::default()
            })
            .map_err(error)?,
        )?;
        let reply = handle
            .torrent_add(json!({"filename":metainfo,"paused":false}))
            .await
            .map_err(error)?;
        let id = reply
            .pointer("/torrent_added/id")
            .and_then(Value::as_u64)
            .ok_or_else(|| error("missing soak torrent id"))?;
        first_id.get_or_insert(id);
        items.push((path, sha256_digest(&content)));
    }
    Ok((items, first_id.ok_or_else(|| error("no soak torrents"))?))
}

pub(super) fn install_blocklist(config: &Path, count: usize) -> io::Result<()> {
    let ranges: Vec<_> = (0..count as u32)
        .map(|i| {
            let ip = IpAddr::V4((0x0a00_0000 + i * 2).to_be_bytes());
            Range {
                first: ip,
                second: ip,
            }
        })
        .collect();
    fs::write(config.join("blocklists/soak.bin"), encode_v3(&ranges))
}

pub(super) fn verify_resident_files(
    resident: &[(PathBuf, [u8; 32])],
    relocated: &Path,
) -> Result<(), HarnessError> {
    for (path, expected) in resident {
        let actual = if path.is_file() {
            path.clone()
        } else {
            relocated.join(
                path.file_name()
                    .ok_or_else(|| error("missing fixture path name"))?,
            )
        };
        ensure(
            sha256_digest(&fs::read(actual)?) == *expected,
            format!("soak SHA-256 mismatch at {}", path.display()),
        )?;
    }
    Ok(())
}

pub(super) fn enforce_sample(sample: ProcSample, steady: bool) -> Result<(), HarnessError> {
    let max_fds = if steady { 75 } else { 346 };
    ensure(
        sample.rss_mib <= 66.0 && sample.threads <= 6 && sample.fds <= max_fds,
        format!("soak resource ceiling exceeded: {sample:?}, fd limit {max_fds}"),
    )
}

pub(super) fn validate(values: &[(f64, ProcSample)], target: Duration) -> Result<(), HarnessError> {
    ensure(values.len() >= 2, "soak requires at least 2 observations")?;
    let (Some((_, initial)), Some((end, final_sample))) = (values.first(), values.last()) else {
        return Err(error("no soak observations"));
    };
    let target_s = target.as_secs_f64();
    ensure(
        *end >= target_s,
        format!("soak ended early: {end:.1}s < {target_s:.1}s"),
    )?;
    let total = slope(values.iter().copied());
    let tail = slope(
        values
            .iter()
            .copied()
            .filter(|(time, _)| *time >= end - 6.0 * 3600.0),
    );
    let delta = final_sample.rss_mib - initial.rss_mib;
    writeln!(
        io::stdout().lock(),
        "{}",
        json!({
            "samples":values.len(),"rss_slope_mib_per_hour":total,"tail_mib_per_hour":tail,
            "delta_mib":delta
        })
    )?;
    ensure(
        total <= 0.20 && tail <= 0.20,
        "RSS slope exceeds 0.20 MiB/h acceptance bar",
    )?;
    ensure(delta <= 8.0, "RSS start-to-end delta exceeds 8 MiB")
}

pub(super) fn slope(values: impl Iterator<Item = (f64, ProcSample)> + Clone) -> f64 {
    let n = values.clone().count() as f64;
    if n < 2.0 {
        return 0.0;
    }
    let (time, rss) = values.clone().fold((0.0, 0.0), |(time, rss), (x, y)| {
        (time + x, rss + y.rss_mib)
    });
    let (time, rss) = (time / n, rss / n);
    let (cov, variance) = values.fold((0.0, 0.0), |(cov, var), (x, y)| {
        let dx = x - time;
        (cov + dx * (y.rss_mib - rss), var + dx * dx)
    });
    if variance == 0.0 {
        0.0
    } else {
        3600.0 * cov / variance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soak_slope_and_thresholds() -> Result<(), HarnessError> {
        let sample = |rss_mib| ProcSample {
            rss_mib,
            threads: 6,
            fds: 75,
            cpu_ticks: 0,
        };
        let observations = [
            (0.0, sample(21.0)),
            (3600.0, sample(21.1)),
            (7200.0, sample(21.2)),
        ];
        assert!((slope(observations.into_iter()) - 0.1).abs() < 1.0e-8);
        validate(&observations, Duration::from_secs(7200))?;
        assert!(validate(&[(7200.0, sample(21.0))], Duration::from_secs(7200)).is_err());
        assert!(validate(&observations, Duration::from_secs(10_800)).is_err());
        assert!(
            validate(
                &[(0.0, sample(21.0)), (3600.0, sample(21.25))],
                Duration::from_secs(3600)
            )
            .is_err()
        );
        assert!(
            enforce_sample(
                ProcSample {
                    fds: 76,
                    ..sample(40.0)
                },
                true
            )
            .is_err()
        );
        assert!(enforce_sample(sample(67.0), false).is_err());
        Ok(())
    }
}
