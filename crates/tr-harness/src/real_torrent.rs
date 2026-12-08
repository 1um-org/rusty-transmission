//! Explicit manual Sintel comparison and a separate offline selftest.

use std::fs::{self, File};
use std::io::{self, Read as _, Write as _};
use std::path::{Component, Path};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::crypto::sha256_digest;
use tr_codec::metainfo::{TorrentMetainfo, parse_torrent};
use tr_codec::{InfoHash, InfoHashV2};
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::bench::{Daemon, Launch, RunDirectory, ensure, error, native_platform};
use crate::cli::RealTorrentOpts;
use crate::oracle::Target;

#[path = "real_torrent_live.rs"]
mod live;

const SINTEL_HASH: &str = "08ada5a7a6183aae1e09d831df6748d566095a10";
const SINTEL_META_SHA256: &str = "4c8fdad0414b4767546a0f92fe3d660a66edc32471874e7a1cfa97120317b84a";
const SINTEL_BYTES: u64 = 129_302_391;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(1800);
const PRODUCT_STOP_TIMEOUT_SECS: u64 = 10;
// Upstream C++ 4.1.4 `tr_sessionClose()` defaults to a 15s shutdown wait for
// tracker `event=stopped` announces plus post-deadline UDP/uTP teardown.
const REFERENCE_STOP_TIMEOUT_SECS: u64 = 60;

const fn stop_timeout_secs(target: Target) -> u64 {
    match target {
        Target::Reference => REFERENCE_STOP_TIMEOUT_SECS,
        Target::Product | Target::Port => PRODUCT_STOP_TIMEOUT_SECS,
    }
}

pub fn run(options: &RealTorrentOpts, env: &EnvMode) -> Result<(), HarnessError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(5)
        .build()?;
    match (options.local_selftest, options.torrent.as_deref()) {
        (true, None) => runtime.block_on(live::selftest()),
        (false, Some(torrent)) => {
            let (bytes, meta) = load_sintel(torrent)?;
            runtime.block_on(compare(&bytes, &meta, env))
        }
        _ => Err(error(
            "choose exactly one of --local-selftest or --torrent <sintel.torrent>",
        )),
    }
}

fn load_sintel(path: &Path) -> Result<(Vec<u8>, TorrentMetainfo), HarnessError> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(4 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    ensure(
        InfoHashV2::from_bytes(sha256_digest(&bytes)).to_hex() == SINTEL_META_SHA256,
        "unexpected Sintel metainfo SHA-256",
    )?;
    let meta = parse_torrent(&bytes).map_err(error)?;
    ensure(
        meta.total_size == SINTEL_BYTES
            && meta.file_count() == 11
            && meta.piece_size == 128 * 1024
            && meta.info_hash == Some(InfoHash::from_hex(SINTEL_HASH).map_err(error)?),
        "unexpected Sintel metainfo geometry",
    )?;
    Ok((bytes, meta))
}

async fn compare(bytes: &[u8], meta: &TorrentMetainfo, env: &EnvMode) -> Result<(), HarnessError> {
    let platform = native_platform()?;
    let reference = RunDirectory::new("sintel-ref")?;
    let product = RunDirectory::new("sintel-product")?;
    let (reference, product) = tokio::try_join!(
        download(&reference, Target::Reference, bytes, meta, platform, env),
        download(&product, Target::Product, bytes, meta, platform, env),
    )?;
    ensure(
        reference == product,
        "Sintel payload SHA-256 differs between C++ and Rust",
    )?;
    let _ = writeln!(
        io::stderr().lock(),
        "real-torrent matched {}/{} Sintel files ({SINTEL_BYTES} B, corrupt_ever=0)",
        product.len(),
        meta.file_count(),
    );
    Ok(())
}

async fn download(
    directory: &RunDirectory,
    target: Target,
    metainfo: &[u8],
    meta: &TorrentMetainfo,
    platform: &str,
    env: &EnvMode,
) -> Result<Vec<InfoHashV2>, HarnessError> {
    let data = directory.path().join("downloads");
    fs::create_dir(&data)?;
    fs::write(data.join("sintel.torrent"), metainfo)?;
    let mut daemon = Daemon::start(
        directory,
        Launch {
            target,
            image: &target.image(env),
            platform,
            network: "bridge",
            public_swarm: true,
            seeder: false,
        },
        env,
    )
    .await?;
    let started = Instant::now();
    let added = daemon
        .call(
            "torrent_add",
            json!({"filename":"/downloads/sintel.torrent","paused":false}),
        )
        .await?;
    ensure(
        added
            .pointer("/torrent_added/hash_string")
            .and_then(Value::as_str)
            == Some(SINTEL_HASH),
        "daemon added a different torrent",
    )?;
    tokio::time::timeout(DOWNLOAD_TIMEOUT, async {
        loop {
            let view = daemon.call("torrent_get", json!({
                "ids":[SINTEL_HASH],"fields":["hash_string","have_valid","corrupt_ever","total_size"]
            })).await?;
            let item = view.get("torrents").and_then(|value| value.get(0))
                .ok_or_else(|| error("missing Sintel torrent view"))?;
            ensure(item.get("corrupt_ever").and_then(Value::as_u64) == Some(0), "corrupt Sintel data")?;
            if item.get("have_valid").and_then(Value::as_u64) == Some(SINTEL_BYTES) {
                ensure(item.get("total_size").and_then(Value::as_u64) == Some(SINTEL_BYTES), "unexpected Sintel view size")?;
                return Ok::<(), HarnessError>(());
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }).await.map_err(error)??;
    let download_elapsed = started.elapsed();
    let stop_elapsed = daemon.stop_with_timeout(stop_timeout_secs(target))?;
    let digests = hashes(&data.join("complete"), meta)?;
    let _ = writeln!(
        io::stderr().lock(),
        "real-torrent {target:?}: download={:.3}s stop={:.3}s files={} corrupt_ever=0",
        download_elapsed.as_secs_f64(),
        stop_elapsed.as_secs_f64(),
        digests.len(),
    );
    Ok(digests)
}

fn hashes(directory: &Path, meta: &TorrentMetainfo) -> Result<Vec<InfoHashV2>, HarnessError> {
    let directory = directory.canonicalize()?;
    meta.files
        .iter()
        .map(|entry| {
            let relative = Path::new(&entry.path);
            ensure(
                relative
                    .components()
                    .all(|part| matches!(part, Component::Normal(_))),
                "invalid Sintel file path",
            )?;
            let path = directory.join(relative).canonicalize()?;
            ensure(
                path.starts_with(&directory),
                "Sintel file escaped the fixture directory",
            )?;
            let mut file = Vec::new();
            File::open(path)?
                .take(entry.length + 1)
                .read_to_end(&mut file)?;
            ensure(
                file.len() as u64 == entry.length,
                format!("unexpected size for {}", entry.path),
            )?;
            Ok(InfoHashV2::from_bytes(sha256_digest(&file)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{PRODUCT_STOP_TIMEOUT_SECS, REFERENCE_STOP_TIMEOUT_SECS, stop_timeout_secs};
    use crate::oracle::Target;

    #[test]
    fn real_torrent_stop_timeouts_keep_product_strict() {
        assert_eq!(stop_timeout_secs(Target::Product), 10);
        assert_eq!(stop_timeout_secs(Target::Port), 10);
        assert_eq!(
            stop_timeout_secs(Target::Product),
            PRODUCT_STOP_TIMEOUT_SECS
        );
        assert_eq!(stop_timeout_secs(Target::Reference), 60);
        assert_eq!(
            stop_timeout_secs(Target::Reference),
            REFERENCE_STOP_TIMEOUT_SECS
        );
    }
}
