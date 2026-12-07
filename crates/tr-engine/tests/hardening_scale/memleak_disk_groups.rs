//! Regressions for AGY-09 (`stage` `.tmp` unlink), AGY-NOTE-3 (tracker node budget),
//! and AGY-04/S6 (bandwidth group caps, atomic `torrent_set`, shutdown prune, legacy load & `.bak`).

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use tr_codec::CodecError;
use tr_codec::bencode::MAX_NODES_NETWORK;
use tr_codec::json::state_files::parse_bandwidth_groups;
use tr_codec::json::{Map, Value};
use tr_engine::bandwidth::{BandwidthTree, MAX_BANDWIDTH_GROUPS, MAX_GROUP_NAME_BYTES};
use tr_engine::discovery::tracker_http::{parse_announce, parse_scrape};
use tr_engine::session::init::StartupState;
use tr_engine::{
    Engine, EngineError, EngineHandle, PrivacyProfile, TorrentError, TorrentGetFormat,
    TorrentGetIds, TorrentGetReq, acquire_config_lock, write_settings_atomic,
};

use super::common::{TempFixture, obj};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
const STAGE_CHILD_ENV: &str = "TR_MEMLEAK_STAGE_CHILD_DIR";
const GRP: &str = "bandwidth-groups.json";

fn assert_invalid(res: Result<Value, EngineError>, ctx: &str) -> Res {
    let err = res.err().ok_or(ctx)?;
    let ok = match &err {
        EngineError::Codec(CodecError::Invalid(_)) => true,
        EngineError::Io(e) => e
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<TorrentError>())
            .is_some_and(|te| matches!(te, TorrentError::InvalidArgument(_))),
        _ => false,
    };
    assert!(ok, "{ctx}: expected invalid-arg error, got {err:?}");
    Ok(())
}

async fn gset(h: &EngineHandle, name: &str) -> Result<Value, EngineError> {
    h.group_set(obj([("name", name.into())])).await
}

async fn gset_down(h: &EngineHandle, name: &str, down: i64) -> Result<Value, EngineError> {
    let args = obj([
        ("name", name.into()),
        ("speed_limit_down", down.into()),
        ("speed_limit_down_enabled", true.into()),
    ]);
    h.group_set(args).await
}

async fn tset(h: &EngineHandle, id: u64, g: &str, up: Option<u64>) -> Result<Value, EngineError> {
    let mut map = Map::new();
    map.insert("ids".into(), id.into());
    map.insert("group".into(), g.into());
    if let Some(limit) = up {
        map.insert("upload_limit".into(), limit.into());
    }
    h.torrent_set(Value::Object(map)).await
}

async fn row_state(h: &EngineHandle) -> Res<(String, u64)> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["group".into(), "upload_limit".into()],
        format: TorrentGetFormat::Object,
    };
    let rows = h.torrent_get(req).await?.torrents;
    let r = rows.as_array().and_then(|a| a.first()).ok_or("no row")?;
    let g = r.get("group").and_then(Value::as_str).unwrap_or("");
    let up = r.get("upload_limit").and_then(Value::as_u64).unwrap_or(0);
    Ok((g.to_owned(), up))
}

#[test]
fn stage_unlinks_tmp_on_write_failure() -> Res {
    if let Some(dir) = std::env::var_os(STAGE_CHILD_ENV) {
        let path = Path::new(&dir);
        let lock = acquire_config_lock(path)?;
        let body = format!(r#"{{"pad":"{}"}}"#, "a".repeat(16_384));
        let p = PrivacyProfile::VpnStrict;
        let res = write_settings_atomic(path, &lock, p, body.as_bytes(), true);
        assert!(res.is_err(), "RLIMIT_FSIZE must fail write_all in stage()");
        return Ok(());
    }
    let fx = TempFixture::new("stage-tmp")?;
    let cmd = "ulimit -f 1 && trap '' XFSZ && exec \"$1\" --exact \"$2\" --test-threads=1";
    let out = Command::new("/bin/sh")
        .args(["-c", cmd, "_"])
        .arg(std::env::current_exe()?)
        .arg("memleak_disk_groups::stage_unlinks_tmp_on_write_failure")
        .env(STAGE_CHILD_ENV, fx.cfg_dir())
        .output()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "child failed: {stderr}");
    let tmp = fx.cfg_dir().join("settings.json.tmp");
    assert!(!tmp.exists(), "leaked .tmp");
    assert!(!fx.cfg_dir().join("settings.json").exists());
    Ok(())
}

#[test]
fn tracker_http_rejects_over_network_node_budget() -> Res {
    let mut payload = Vec::with_capacity(7 + (MAX_NODES_NETWORK + 1) * 3);
    payload.extend_from_slice(b"d1:kl");
    for _ in 0..=MAX_NODES_NETWORK {
        payload.extend_from_slice(b"i0e");
    }
    payload.extend_from_slice(b"ee");
    let exp = || CodecError::TooLarge {
        max: MAX_NODES_NETWORK,
    };
    assert_eq!(parse_announce(&payload, false), Err(exp()));
    assert_eq!(parse_scrape(&payload), Err(exp()));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn rpc_group_set_and_torrent_set_enforce_caps_atomically() -> Res {
    let fx = TempFixture::new("group-caps")?;
    let (engine, id) = fx.start_with_torrent().await?;
    let h = engine.handle();
    let over = "x".repeat(MAX_GROUP_NAME_BYTES + 1);
    let max_n = "m".repeat(MAX_GROUP_NAME_BYTES);
    assert_invalid(gset(&h, &over).await, "group_set >256")?;
    gset(&h, &max_n).await?;
    assert_invalid(tset(&h, id, &over, Some(555)).await, "torrent_set >256")?;
    let (g, up) = row_state(&h).await?;
    assert!(g.is_empty() && up != 555);
    for i in 1..MAX_BANDWIDTH_GROUPS {
        gset(&h, &format!("g{i:04}")).await?;
    }
    gset_down(&h, &max_n, 42).await?;
    assert_invalid(gset(&h, "overflow").await, "group_set >1024")?;
    tset(&h, id, &max_n, None).await?;
    assert_invalid(tset(&h, id, "overflow", Some(777)).await, "tset >1024")?;
    let (g, up) = row_state(&h).await?;
    assert!(g == max_n && up != 777);
    tset(&h, id, "", None).await?;
    assert!(row_state(&h).await?.0.is_empty());
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn shutdown_prunes_unused_default_groups() -> Res {
    let fx = TempFixture::new("shutdown-prune")?;
    let (engine, id) = fx.start_with_torrent().await?;
    let h = engine.handle();
    gset(&h, "unused_default").await?;
    gset_down(&h, "kept_limited", 50).await?;
    tset(&h, id, "kept_used", None).await?;
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
    let saved = parse_bandwidth_groups(&fs::read(fx.cfg_dir().join("bandwidth-groups.json"))?)?;
    assert!(!saved.contains_key("unused_default"));
    assert!(saved.contains_key("kept_limited") && saved.contains_key("kept_used"));
    assert!(!fx.cfg_dir().join("bandwidth-groups.json.bak").exists());
    Ok(())
}

fn grp_paths(cfg: &Path) -> (PathBuf, PathBuf) {
    (cfg.join(GRP), cfg.join(format!("{GRP}.bak")))
}

async fn verify_retry_ok(engine: Engine, path: &Path, bak: &Path, orig: &[u8]) -> Res {
    engine.handle().save_state().await?;
    assert_eq!(fs::read(bak)?, orig);
    assert!(parse_bandwidth_groups(&fs::read(path)?)?.is_empty());
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
    assert_eq!(fs::read(bak)?, orig);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn legacy_decode_groups_skips_over_cap_and_preserves_bak_before_overwrite() -> Res {
    let long_name = "l".repeat(MAX_GROUP_NAME_BYTES + 44);
    let mut map = Map::new();
    map.insert(long_name.clone(), obj([("download_limit", 10.into())]));
    let (k1, k2) = ("download_limit", "download_limited");
    let lim = obj([(k1, 5.into()), (k2, true.into())]);
    for i in 0..(MAX_BANDWIDTH_GROUPS + 6) {
        map.insert(format!("g{i:04}"), lim.clone());
    }
    let bytes = tr_codec::json::encode_rpc(&Value::Object(map))?;
    let mut tree = BandwidthTree::default();
    assert_eq!(tree.decode_groups_checked(bytes.as_bytes())?, 7);
    assert_eq!(tree.groups().len(), MAX_BANDWIDTH_GROUPS);
    assert!(tree.group(&long_name).is_none());
    let max_n = MAX_GROUP_NAME_BYTES;
    assert!(tree.groups().iter().all(|g| g.name().len() <= max_n));
    let fx = TempFixture::new("legacy-bak")?;
    let (path, bak) = grp_paths(&fx.cfg_dir());
    fs::write(&path, bytes.as_bytes())?;
    let seams = TempFixture::seams();
    let state = StartupState::load(&fx.config(&seams)?, &seams)?;
    assert_eq!(state.bandwidth.groups().len(), MAX_BANDWIDTH_GROUPS);
    assert!(state.backup_bandwidth_groups);
    // Boot + close overwrites bandwidth-groups.json but preserves exact legacy bytes in .bak.
    let engine = fx.start_engine().await?;
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
    assert_eq!(fs::read(&bak)?, bytes.as_bytes());
    let saved = parse_bandwidth_groups(&fs::read(&path)?)?;
    assert_eq!(saved.len(), MAX_BANDWIDTH_GROUPS);
    assert!(!saved.contains_key(&long_name));
    // A second clean boot + close MUST NOT clobber the preserved .bak file.
    let engine2 = fx.start_engine().await?;
    assert!(!engine2.close(Duration::from_secs(5)).await.0.timed_out);
    assert_eq!(fs::read(&bak)?, bytes.as_bytes());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn init_preserves_bak_on_oversized_and_corrupt_bandwidth_groups() -> Res {
    let fx_big = TempFixture::new("oversized-groups")?;
    let big_len = 32 * 1024 * 1024 + 1024;
    let (big_path, big_bak) = grp_paths(&fx_big.cfg_dir());
    File::create(&big_path)?.set_len(big_len)?;
    let engine = fx_big.start_engine().await?;
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
    assert_eq!(fs::metadata(&big_bak)?.len(), big_len);
    assert!(parse_bandwidth_groups(&fs::read(&big_path)?)?.is_empty());

    let fx_bad = TempFixture::new("corrupt-groups")?;
    let (bad_path, bad_bak) = grp_paths(&fx_bad.cfg_dir());
    fs::write(&bad_path, b"{corrupt")?;
    let engine = fx_bad.start_engine().await?;
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
    assert_eq!(fs::read(&bad_bak)?, b"{corrupt");
    assert!(parse_bandwidth_groups(&fs::read(&bad_path)?)?.is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn bak_conflict_fails_save_without_clobbering_or_clearing_backup_intent() -> Res {
    let fx = TempFixture::new("bak-conflict")?;
    let cfg = fx.cfg_dir();
    let (path, bak) = grp_paths(&cfg);
    let orig = b"{legacy-corrupt";
    fs::write(&path, orig)?;
    fs::create_dir(&bak)?;

    let (engine, _) = fx.start_with_torrent().await?;
    assert!(engine.handle().save_state().await.is_err());
    assert_eq!(fs::read(&path)?, orig);
    assert!(bak.is_dir());
    assert!(cfg.join("queue.json").exists() && cfg.join("stats.json").exists());
    assert!(fs::read_dir(cfg.join("resume"))?.next().is_some());

    fs::remove_dir(&bak)?;
    verify_retry_ok(engine, &path, &bak, orig).await
}

#[tokio::test(flavor = "current_thread")]
async fn queue_failure_before_groups_save_preserves_backup_intent_for_retry() -> Res {
    let fx = TempFixture::new("queue-fail-bak")?;
    let cfg = fx.cfg_dir();
    let (path, bak) = grp_paths(&cfg);
    let orig = b"{legacy-queue-fail";
    fs::write(&path, orig)?;

    let (engine, _) = fx.start_with_torrent().await?;
    let queue_path = cfg.join("queue.json");
    fs::create_dir(&queue_path)?;
    assert!(engine.handle().save_state().await.is_err());
    assert_eq!(fs::read(&path)?, orig);
    assert!(!bak.exists());

    fs::remove_dir(&queue_path)?;
    verify_retry_ok(engine, &path, &bak, orig).await
}

#[tokio::test(flavor = "current_thread")]
async fn partial_retry_after_bak_rename_preserves_original_bak() -> Res {
    let fx = TempFixture::new("partial-retry-bak")?;
    let cfg = fx.cfg_dir();
    let (path, bak) = grp_paths(&cfg);
    let tmp = cfg.join("bandwidth-groups.json.tmp");
    let orig = b"{legacy-partial-retry";
    fs::write(&path, orig)?;
    fs::create_dir(&tmp)?;

    let engine = fx.start_engine().await?;
    assert!(engine.handle().save_state().await.is_err());
    assert_eq!(fs::read(&bak)?, orig);

    // Model sanitized primary installed before a post-rename write/sync failure, then retry.
    fs::remove_dir(&tmp)?;
    fs::write(&path, b"{}")?;
    verify_retry_ok(engine, &path, &bak, orig).await
}
