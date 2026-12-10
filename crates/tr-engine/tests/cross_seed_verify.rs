//! Cross-seed / paused-verify / strict-storage regressions (X-01..X-17a).
#![forbid(unsafe_code)]

#[path = "timing_transfer_a/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};
use tr_codec::json::Value;
use tr_codec::json::parse;
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    acquire_config_lock,
};

#[path = "cross_seed_verify/magnet.rs"]
mod magnet;

const SEEDING: i64 = 6;

async fn start(
    env: &Env,
    extra: &str,
    profile: PrivacyProfile,
    scripts: bool,
) -> TestResult<Engine> {
    let fixed = EnvMode::Fixed(Default::default());
    let roots =
        StorageRoots::new(&env.download, None, None, &fixed)?.with_config_dir(&env.config)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let text = format!(
        r#"{{"download_dir":{:?},"peer_port":{port},"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","utp_enabled":false,"dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false{extra}}}"#,
        env.download.to_string_lossy()
    );
    let cfg = EngineConfig {
        raw_settings: parse(text.as_bytes())?,
        config_dir: env.config.clone(),
        profile,
        roots,
        allow_scripts: scripts,
        hook_root: scripts.then(|| env.root.clone()),
        allow_private_fetch: true,
        allow_any_fetch_target: true,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        env: fixed,
        ..EngineSeams::default()
    };
    let lock = acquire_config_lock(&env.config)?;
    Ok(Engine::start(cfg, seams, lock).await?)
}

async fn add_file(
    handle: &EngineHandle,
    env: &Env,
    t: &std::path::Path,
    paused: bool,
) -> TestResult<i64> {
    add(
        handle,
        vec![
            ("filename", path_value(t)),
            ("download_dir", path_value(&env.download)),
            ("paused", paused.into()),
        ],
    )
    .await
}

fn settled(v: &Value) -> bool {
    !matches!(v.as_i64(), Some(1 | 2))
}

#[tokio::test(flavor = "current_thread")]
async fn x02_paused_add_over_partial_file_verifies_without_rename_or_overwrite() -> TestResult {
    let env = Env::new("x02")?;
    let full = pattern(40_000, 3);
    // Verify only hashes files whose on-disk length matches, so pad to full size.
    let mut partial = full.get(..20_000).ok_or("slice")?.to_vec();
    partial.resize(40_000, 0);
    env.write(&env.download, "a.bin", &partial)?;
    let torrent = env.torrent("a.bin", &[("a.bin", full)], 16 * 1024, &[], &[])?;
    let engine = env.start(r#","rename_partial_files":true"#).await?;
    let handle = engine.handle();
    add_file(&handle, &env, &torrent, true).await?;
    handle
        .torrent_action(
            tr_engine::TorrentGetIds::All,
            tr_engine::TorrentAction::Verify,
        )
        .await?;
    wait_field(&handle, "have_valid", 20, |v| {
        v.as_i64().is_some_and(|n| n > 0)
    })
    .await?;
    wait_field(&handle, "status", 20, |v| v.as_i64() == Some(0)).await?;
    let have = field(&handle, "have_valid").await?;
    assert_eq!(have.as_i64(), Some(16_384));
    let pct = field(&handle, "percent_done").await?;
    assert!(pct.as_f64().is_some_and(|p| p > 0.0 && p < 1.0));
    assert_eq!(field(&handle, "status").await?.as_i64(), Some(0));
    assert!(!env.download.join("a.bin.part").exists());
    assert_eq!(fs::read(env.download.join("a.bin"))?, partial);
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn x04_x05_complete_file_in_download_dir_sets_done_date_and_no_done_script() -> TestResult {
    let env = Env::new("x04")?;
    let data = pattern(40_000, 5);
    env.write(&env.download, "a.bin", &data)?;
    let inc = env.root.join("inc");
    fs::create_dir_all(&inc)?;
    let marker = env.root.join("done.marker");
    let script = env.root.join("done.sh");
    fs::write(
        &script,
        format!("#!/bin/sh\ntouch {:?}\n", marker.to_string_lossy()),
    )?;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))?;
    let torrent = env.torrent("a.bin", &[("a.bin", data.clone())], 16 * 1024, &[], &[])?;
    let extra = format!(
        r#","incomplete_dir":{:?},"incomplete_dir_enabled":true,"script_torrent_done_enabled":true,"script_torrent_done_filename":{:?}"#,
        inc.to_string_lossy(),
        script.to_string_lossy()
    );
    let engine = start(&env, &extra, PrivacyProfile::UpstreamCompat, true).await?;
    let handle = engine.handle();
    add_file(&handle, &env, &torrent, false).await?;
    wait_field(&handle, "status", 20, |v| v.as_i64() == Some(SEEDING)).await?;
    let done = field(&handle, "done_date").await?;
    assert!(
        done.as_i64().is_some_and(|d| d > 0),
        "done_date unset: {done}"
    );
    let dir = field(&handle, "download_dir").await?;
    assert_eq!(dir.as_str(), env.download.to_str());
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert!(!marker.exists(), "done script ran for pre-existing data");
    assert_eq!(fs::read(env.download.join("a.bin"))?, data);
    shutdown(engine).await;
    let resume = fs::read_dir(env.config.join("resume"))?
        .filter_map(Result::ok)
        .filter_map(|e| fs::read(e.path()).ok())
        .filter_map(|b| tr_codec::bencode::decode(&b, 32).ok())
        .any(
            |v| match v.get(b"progress").and_then(|p| p.get(b"mtimes")) {
                Some(m) => {
                    m.as_list().is_some_and(|l| !l.is_empty())
                        || m.as_dict().is_some_and(|d| !d.is_empty())
                }
                None => false,
            },
        );
    assert!(resume, "resume lacks non-empty mtimes");
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn x06_readonly_hardlinked_file_seeds_under_vpn_strict() -> TestResult {
    let env = Env::new("x06")?;
    let data = pattern(40_000, 6);
    let origin = env.root.join("origin.bin");
    fs::write(&origin, &data)?;
    fs::hard_link(&origin, env.download.join("a.bin"))?;
    fs::set_permissions(&origin, fs::Permissions::from_mode(0o444))?;
    let torrent = env.torrent("a.bin", &[("a.bin", data.clone())], 16 * 1024, &[], &[])?;
    fs::copy(&torrent, env.download.join("a.torrent"))?;
    let torrent = env.download.join("a.torrent");
    let engine = start(&env, "", PrivacyProfile::VpnStrict, false).await?;
    let handle = engine.handle();
    add_file(&handle, &env, &torrent, false).await?;
    wait_field(&handle, "status", 20, |v| v.as_i64() == Some(SEEDING)).await?;
    assert_eq!(fs::read(env.download.join("a.bin"))?, data);
    let meta = fs::metadata(env.download.join("a.bin"))?;
    assert_eq!(std::os::unix::fs::MetadataExt::nlink(&meta), 2);
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn x12_oversized_prefix_matching_file_is_not_complete() -> TestResult {
    let env = Env::new("x12")?;
    let data = pattern(40_000, 7);
    let mut big = data.clone();
    big.extend_from_slice(&[9u8; 100]);
    env.write(&env.download, "a.bin", &big)?;
    let torrent = env.torrent("a.bin", &[("a.bin", data)], 16 * 1024, &[], &[])?;
    let engine = start(&env, "", PrivacyProfile::UpstreamCompat, false).await?;
    let handle = engine.handle();
    add_file(&handle, &env, &torrent, false).await?;
    wait_field(&handle, "status", 20, settled).await?;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let pct = field(&handle, "percent_done").await?;
    assert!(
        pct.as_f64().is_some_and(|p| p < 1.0),
        "oversized accepted: {pct}"
    );
    let status = field(&handle, "status").await?;
    assert_ne!(status.as_i64(), Some(SEEDING));
    assert!(env.download.join("a.bin").exists() || env.download.join("a.bin.part").exists());
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn x13_missing_wanted_zero_byte_file_is_not_complete() -> TestResult {
    let env = Env::new("x13")?;
    let data = pattern(40_000, 8);
    env.write(&env.download, "set/a.bin", &data)?;
    let torrent = env.torrent(
        "set",
        &[("a.bin", data), ("empty.bin", Vec::new())],
        16 * 1024,
        &[],
        &[],
    )?;
    let engine = start(&env, "", PrivacyProfile::UpstreamCompat, false).await?;
    let handle = engine.handle();
    add_file(&handle, &env, &torrent, false).await?;
    wait_field(&handle, "status", 20, settled).await?;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    let status = field(&handle, "status").await?;
    assert_ne!(
        status.as_i64(),
        Some(SEEDING),
        "seeded despite missing 0 B file"
    );
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn x17a_incomplete_dir_with_trailing_slash_matches_download_dir() -> TestResult {
    let env = Env::new("x17a")?;
    let data = pattern(40_000, 9);
    env.write(&env.download, "a.bin", &data)?;
    let torrent = env.torrent("a.bin", &[("a.bin", data.clone())], 16 * 1024, &[], &[])?;
    let slashed = format!("{}/", env.download.to_string_lossy());
    let extra = format!(r#","incomplete_dir":{slashed:?},"incomplete_dir_enabled":true"#);
    let engine = start(&env, &extra, PrivacyProfile::UpstreamCompat, false).await?;
    let handle = engine.handle();
    let id = add_file(&handle, &env, &torrent, false).await?;
    wait_field(&handle, "status", 20, |v| v.as_i64() == Some(SEEDING)).await?;
    let args = obj([
        ("ids", id.into()),
        ("location", path_value(&env.download)),
        ("move", true.into()),
    ]);
    handle.torrent_set_location(args).await?;
    assert_eq!(fs::read(env.download.join("a.bin"))?, data);
    assert!(!env.download.join("a.bin.part").exists());
    shutdown(engine).await;
    Ok(())
}
