//! Regressions for AGY-09 (`stage` `.tmp` unlink), AGY-NOTE-3 (tracker node budget),
//! and AGY-04/S6 (bandwidth group caps, atomic `torrent_set`, shutdown prune, legacy load & `.bak`).

use super::common::{TempFixture, obj};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tr_codec::CodecError;
use tr_codec::bencode::MAX_NODES_NETWORK;
use tr_codec::json::{Map, Value, state_files::parse_bandwidth_groups};
use tr_engine::bandwidth::{BandwidthTree, MAX_BANDWIDTH_GROUPS, MAX_GROUP_NAME_BYTES};
use tr_engine::discovery::tracker_http::{parse_announce, parse_scrape};
use tr_engine::session::init::StartupState;
use tr_engine::{
    Engine, EngineError, EngineHandle, PrivacyProfile, TorrentError, TorrentGetFormat,
    TorrentGetIds, TorrentGetReq, acquire_config_lock, write_settings_atomic,
};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;
const STAGE_CHILD_ENV: &str = "TR_MEMLEAK_STAGE_CHILD_DIR";
const RETRY_CHILD_ENV: &str = "TR_MEMLEAK_RETRY_BAK_CHILD";
const GRP: &str = "bandwidth-groups.json";

fn run_fsize_child(env_key: &str, env_val: &std::ffi::OsStr, test: &str) -> Res {
    let cmd = "ulimit -f 1 && trap '' XFSZ && exec \"$1\" --exact \"$2\" --test-threads=1";
    let mut c = Command::new("/bin/sh");
    c.args(["-c", cmd, "_"])
        .arg(std::env::current_exe()?)
        .arg(test)
        .env(env_key, env_val);
    let out = c.output()?;
    let (so, se) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert!(out.status.success(), "child failed: {se}");
    assert!(so.contains("1 passed"), "child did not run: {so}");
    Ok(())
}

fn assert_invalid(res: Result<Value, EngineError>, ctx: &str) -> Res {
    let err = res.err().ok_or(ctx)?;
    let ok = matches!(&err, EngineError::Codec(CodecError::Invalid(_)))
        || matches!(&err, EngineError::Io(e) if e.get_ref().and_then(|i| i.downcast_ref::<TorrentError>()).is_some_and(|t| matches!(t, TorrentError::InvalidArgument(_))));
    assert!(ok, "{ctx}: expected invalid-arg error, got {err:?}");
    Ok(())
}

async fn gset(h: &EngineHandle, name: &str) -> Result<Value, EngineError> {
    h.group_set(obj([("name", name.into())])).await
}

async fn gset_lim(h: &EngineHandle, name: &str, down: i64, en: bool) -> Result<Value, EngineError> {
    h.group_set(obj([
        ("name", name.into()),
        ("speed_limit_down", down.into()),
        ("speed_limit_down_enabled", en.into()),
    ]))
    .await
}

async fn tset(h: &EngineHandle, id: u64, g: &str, up: Option<u64>) -> Result<Value, EngineError> {
    let mut map = Map::from_iter([("ids".into(), id.into()), ("group".into(), g.into())]);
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
    let g = r
        .get("group")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let up = r.get("upload_limit").and_then(Value::as_u64).unwrap_or(0);
    Ok((g, up))
}

#[test]
fn stage_unlinks_tmp_on_write_failure() -> Res {
    if let Some(dir) = std::env::var_os(STAGE_CHILD_ENV) {
        let (path, p) = (Path::new(&dir), PrivacyProfile::VpnStrict);
        let (lock, body) = (
            acquire_config_lock(path)?,
            format!(r#"{{"pad":"{}"}}"#, "a".repeat(16_384)),
        );
        assert!(write_settings_atomic(path, &lock, p, body.as_bytes(), true).is_err());
        return Ok(());
    }
    let fx = TempFixture::new("stage-tmp")?;
    let name = "memleak_disk_groups::stage_unlinks_tmp_on_write_failure";
    run_fsize_child(STAGE_CHILD_ENV, fx.cfg_dir().as_os_str(), name)?;
    for entry in fs::read_dir(fx.cfg_dir())? {
        assert!(!entry?.file_name().to_string_lossy().ends_with(".tmp"));
    }
    assert!(!fx.cfg_dir().join("settings.json").exists());
    Ok(())
}

#[test]
fn tracker_http_rejects_over_network_node_budget() -> Res {
    let mut payload = b"d1:kl".to_vec();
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
    let (over, max_n) = (
        "x".repeat(MAX_GROUP_NAME_BYTES + 1),
        "m".repeat(MAX_GROUP_NAME_BYTES),
    );
    assert_invalid(gset(&h, &over).await, "group_set >256")?;
    gset(&h, &max_n).await?;
    assert_invalid(tset(&h, id, &over, Some(555)).await, "torrent_set >256")?;
    let (g, up) = row_state(&h).await?;
    assert!(g.is_empty() && up != 555);
    for i in 1..MAX_BANDWIDTH_GROUPS {
        gset(&h, &format!("g{i:04}")).await?;
    }
    gset_lim(&h, &max_n, 42, true).await?;
    assert_invalid(gset(&h, "overflow").await, "group_set >1024")?;
    tset(&h, id, &max_n, None).await?;
    assert_invalid(tset(&h, id, "overflow", Some(777)).await, "tset >1024")?;
    let (g, up) = row_state(&h).await?;
    assert!(g == max_n && up != 777);
    tset(&h, id, "", None).await?;
    assert!(row_state(&h).await?.0.is_empty());
    close_ok(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn shutdown_prunes_unused_default_groups() -> Res {
    let fx = TempFixture::new("shutdown-prune")?;
    let (engine, id) = fx.start_with_torrent().await?;
    let h = engine.handle();
    gset(&h, "unused_default").await?;
    gset_lim(&h, "kept_limited", 50, true).await?;
    tset(&h, id, "kept_used", None).await?;
    close_ok(engine).await;
    let (path, bak) = grp_paths(&fx.cfg_dir());
    let saved = parse_bandwidth_groups(&fs::read(&path)?)?;
    assert!(!saved.contains_key("unused_default") && !bak.exists());
    assert!(saved.contains_key("kept_limited") && saved.contains_key("kept_used"));
    Ok(())
}

fn grp_paths(cfg: &Path) -> (PathBuf, PathBuf) {
    (cfg.join(GRP), cfg.join(format!("{GRP}.bak")))
}

async fn close_ok(engine: Engine) {
    assert!(!engine.close(Duration::from_secs(5)).await.0.timed_out);
}

async fn verify_retry_ok(engine: Engine, path: &Path, bak: &Path, orig: &[u8]) -> Res {
    engine.handle().save_state().await?;
    assert_eq!(fs::read(bak)?, orig);
    assert!(parse_bandwidth_groups(&fs::read(path)?)?.is_empty());
    close_ok(engine).await;
    assert_eq!(fs::read(bak)?, orig);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn legacy_decode_groups_skips_over_cap_and_preserves_bak_before_overwrite() -> Res {
    let long_name = "l".repeat(MAX_GROUP_NAME_BYTES + 44);
    let mut map = Map::new();
    map.insert(long_name.clone(), obj([("download_limit", 10.into())]));
    let lim = obj([
        ("download_limit", 5.into()),
        ("download_limited", true.into()),
    ]);
    for i in 0..(MAX_BANDWIDTH_GROUPS + 6) {
        map.insert(format!("g{i:04}"), lim.clone());
    }
    let bytes = tr_codec::json::encode_rpc(&Value::Object(map))?;
    let mut tree = BandwidthTree::default();
    assert_eq!(tree.decode_groups_checked(bytes.as_bytes())?, 7);
    assert_eq!(tree.groups().len(), MAX_BANDWIDTH_GROUPS);
    assert!(tree.group(&long_name).is_none());
    assert!(
        tree.groups()
            .iter()
            .all(|g| g.name().len() <= MAX_GROUP_NAME_BYTES)
    );
    let fx = TempFixture::new("legacy-bak")?;
    let (path, bak) = grp_paths(&fx.cfg_dir());
    fs::write(&path, bytes.as_bytes())?;
    let seams = TempFixture::seams();
    let state = StartupState::load(&fx.config(&seams)?, &seams)?;
    assert!(
        state.bandwidth.groups().len() == MAX_BANDWIDTH_GROUPS && state.backup_bandwidth_groups
    );
    close_ok(fx.start_engine().await?).await;
    assert_eq!(fs::read(&bak)?, bytes.as_bytes());
    let saved = parse_bandwidth_groups(&fs::read(&path)?)?;
    assert!(saved.len() == MAX_BANDWIDTH_GROUPS && !saved.contains_key(&long_name));
    close_ok(fx.start_engine().await?).await;
    assert_eq!(fs::read(&bak)?, bytes.as_bytes());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn init_preserves_bak_on_oversized_and_corrupt_bandwidth_groups() -> Res {
    let (fx_big, big_len) = (
        TempFixture::new("oversized-groups")?,
        32 * 1024 * 1024 + 1024,
    );
    let (big_path, big_bak) = grp_paths(&fx_big.cfg_dir());
    File::create(&big_path)?.set_len(big_len)?;
    close_ok(fx_big.start_engine().await?).await;
    assert_eq!(fs::metadata(&big_bak)?.len(), big_len);
    assert!(parse_bandwidth_groups(&fs::read(&big_path)?)?.is_empty());

    let fx_bad = TempFixture::new("corrupt-groups")?;
    let (bad_path, bad_bak) = grp_paths(&fx_bad.cfg_dir());
    fs::write(&bad_path, b"{corrupt")?;
    close_ok(fx_bad.start_engine().await?).await;
    assert_eq!(fs::read(&bad_bak)?, b"{corrupt");
    assert!(parse_bandwidth_groups(&fs::read(&bad_path)?)?.is_empty());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn bak_conflict_fails_save_without_clobbering_or_clearing_backup_intent() -> Res {
    let fx = TempFixture::new("bak-conflict")?;
    let (cfg, orig) = (fx.cfg_dir(), b"{legacy-corrupt");
    let (path, bak) = grp_paths(&cfg);
    fs::write(&path, orig)?;
    fs::create_dir(&bak)?;
    let (engine, _) = fx.start_with_torrent().await?;
    assert!(engine.handle().save_state().await.is_err());
    assert_eq!(fs::read(&path)?, orig);
    assert!(bak.is_dir() && cfg.join("queue.json").exists() && cfg.join("stats.json").exists());
    assert!(fs::read_dir(cfg.join("resume"))?.next().is_some());
    fs::remove_dir(&bak)?;
    verify_retry_ok(engine, &path, &bak, orig).await
}

#[tokio::test(flavor = "current_thread")]
async fn queue_failure_before_groups_save_preserves_backup_intent_for_retry() -> Res {
    let fx = TempFixture::new("queue-fail-bak")?;
    let (cfg, orig) = (fx.cfg_dir(), b"{legacy-queue-fail");
    let (path, bak) = grp_paths(&cfg);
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
    if std::env::var_os(RETRY_CHILD_ENV).is_none() {
        let name = "memleak_disk_groups::partial_retry_after_bak_rename_preserves_original_bak";
        return run_fsize_child(RETRY_CHILD_ENV, std::ffi::OsStr::new("1"), name);
    }
    let fx = TempFixture::new("partial-retry-bak")?;
    let ((path, bak), orig) = (grp_paths(&fx.cfg_dir()), b"{legacy-partial-retry");
    fs::write(&path, orig)?;
    let engine = fx.start_engine().await?;
    let h = engine.handle();
    for i in 0..8 {
        gset_lim(&h, &format!("grp-{i}-padding-name"), 42, true).await?;
    }
    assert!(h.save_state().await.is_err());
    assert_eq!(fs::read(&bak)?, orig);
    for i in 0..8 {
        gset_lim(&h, &format!("grp-{i}-padding-name"), 0, false).await?;
    }
    fs::write(&path, b"{}")?;
    verify_retry_ok(engine, &path, &bak, orig).await
}
