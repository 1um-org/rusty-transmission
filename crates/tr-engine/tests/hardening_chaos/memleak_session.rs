//! Regression tests for session core memory and FD leaks (`AGY-01`, `AGY-02A`, `AGY-03`, `AGY-08`, `AGY-NOTE-1`).

use std::{fs, time::Duration};

use tokio::time::timeout;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{Value, parse};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};
use tr_codec::{InfoHash, Port};
use tr_engine::discovery::{DiscoveryPolicy, DiscoveryToggles, lpd::Lpd};
use tr_engine::net::bind::BindAddresses;
use tr_engine::{
    ClockMode, Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, ManualClock,
    PrivacyProfile, RngMode, StorageRoots, TorrentGetFormat, TorrentGetIds, TorrentGetReq,
    acquire_config_lock,
};

use super::common::{COMPAT, Fixture, TestResult, build, pattern};

fn obj<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

fn local_config(fixture: &Fixture, bind_v4: &str, lpd_enabled: bool) -> TestResult<EngineConfig> {
    let env = EnvMode::Fixed(Default::default());
    let roots =
        StorageRoots::new(&fixture.download, None, None, &env)?.with_config_dir(&fixture.config)?;
    let text = format!(
        r#"{{"download_dir":{:?},"peer_port":0,"bind_address_ipv4":{bind_v4:?},"bind_address_ipv6":"","utp_enabled":false,"dht_enabled":false,"lpd_enabled":{lpd_enabled},"port_forwarding_enabled":false,"download_queue_enabled":false,"seed_queue_enabled":false}}"#,
        fixture.download.to_string_lossy()
    );
    Ok(EngineConfig {
        raw_settings: parse(text.as_bytes())?,
        config_dir: fixture.config.clone(),
        profile: COMPAT,
        roots,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

fn test_seams(clock: Option<&ManualClock>, seed: u64) -> EngineSeams {
    let mut seams = EngineSeams {
        env: EnvMode::Fixed(Default::default()),
        rng: RngMode::Seeded(seed),
        ..EngineSeams::default()
    };
    if let Some(clock) = clock {
        seams.clock = ClockMode::Manual(clock.clone());
    }
    seams
}

async fn close_ok(engine: Engine) {
    let (report, _lock) = engine.close(Duration::from_secs(10)).await;
    assert!(!report.timed_out && report.disk_pool_drained);
}

async fn remove_ids(handle: &EngineHandle, ids: Vec<Value>, delete_data: bool) -> TestResult {
    handle
        .torrent_remove(obj([
            ("ids", Value::Array(ids)),
            ("delete_local_data", delete_data.into()),
        ]))
        .await?;
    Ok(())
}

async fn drain_lpd(observer: &mut Lpd) {
    while timeout(Duration::from_millis(50), observer.recv())
        .await
        .is_ok()
    {}
}

async fn wait_lpd(observer: &mut Lpd, target: InfoHash, clock: &ManualClock) -> bool {
    // The actor schedules another attempt five clock seconds after each pulse,
    // including a cold socket's WouldBlock. Keep the entire test below the
    // 240s per-hash deadline so a stale entry can never expire during a retry.
    for _ in 0..10 {
        clock.advance(Duration::from_secs(5));
        let until = tokio::time::Instant::now() + Duration::from_millis(500);
        while let Ok(Ok((src, bytes))) = tokio::time::timeout_at(until, observer.recv()).await {
            let peers =
                observer.handle_packet(src, &bytes, clock.now_millis() / 1000, |h| h == target);
            if peers.iter().any(|p| p.info_hash == target) {
                return true;
            }
        }
    }
    false
}

async fn wait_running(handle: &EngineHandle, expected_count: usize) -> TestResult {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["id".to_owned(), "status".to_owned()],
        format: TorrentGetFormat::Object,
    };
    for _ in 0..200 {
        let rows = handle.torrent_get(req.clone()).await?.torrents;
        let ready = rows.as_array().is_some_and(|arr| {
            arr.len() == expected_count
                && arr
                    .iter()
                    .all(|r| matches!(r.get("status").and_then(Value::as_i64), Some(4 | 6)))
        });
        if ready {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    Err("torrents did not enter running state in time".into())
}

#[tokio::test(flavor = "current_thread")]
async fn lpd_due_evicts_removed_torrent_and_clears_on_lpd_toggle() -> TestResult {
    let fixture = Fixture::new("memleak-lpd")?;
    let clock = ManualClock::new(10_000_000);
    let built = build("lpd-item", &[("lpd.bin", pattern(16_384, 5))], 16_384)?;
    let torrent_path = fixture.root.join("lpd.torrent");
    fs::write(&torrent_path, &built.bytes)?;
    let bind = BindAddresses::parse("0.0.0.0", "", PrivacyProfile::UpstreamCompat)?;
    let mut toggles = DiscoveryToggles::defaults_for(PrivacyProfile::UpstreamCompat);
    toggles.lpd = true;
    let policy = DiscoveryPolicy::new(PrivacyProfile::UpstreamCompat, bind, toggles);
    let mut observer = Lpd::bind(policy, Port::new(51_413)?, &mut RngMode::Seeded(99))?;

    let engine = Engine::start(
        local_config(&fixture, "0.0.0.0", true)?,
        test_seams(Some(&clock), 11),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let add_args = obj([
        ("filename", torrent_path.to_string_lossy().as_ref().into()),
        ("paused", false.into()),
    ]);
    let added = handle.torrent_add(add_args.clone()).await?;
    let id = added
        .pointer("/torrent_added/id")
        .and_then(Value::as_u64)
        .ok_or("missing torrent_added id")?;
    wait_running(&handle, 1).await?;
    assert!(
        wait_lpd(&mut observer, built.hash, &clock).await,
        "initial LPD announce was not observed"
    );
    drain_lpd(&mut observer).await;

    // Removing the torrent must evict its hash from lpd_due instead of waiting 240s.
    remove_ids(&handle, vec![Value::from(id)], false).await?;
    handle.torrent_add(add_args).await?;
    wait_running(&handle, 1).await?;
    assert!(
        wait_lpd(&mut observer, built.hash, &clock).await,
        "AGY-01: lpd_due retained removed hash across TorrentRemoved"
    );
    drain_lpd(&mut observer).await;

    // Toggling lpd_enabled off and back on must clear lpd_due inside reset_lpd().
    handle
        .session_set(obj([("lpd_enabled", false.into())]))
        .await?;
    handle
        .session_set(obj([("lpd_enabled", true.into())]))
        .await?;
    assert!(
        wait_lpd(&mut observer, built.hash, &clock).await,
        "AGY-01: reset_lpd() retained stale lpd_due entries across toggle"
    );
    close_ok(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn torrent_remove_at_work_capacity_does_not_leak_jobs_or_zombies() -> TestResult {
    let fixture = Fixture::new("memleak-workcap")?;
    // 52 torrents x 256 distinct-path tiers = 13_312 tiers => announce_budget() = 266 > 256.
    let tiers_vec: Vec<Vec<String>> = (0..256u16)
        .map(|i| vec![format!("udp://localhost:6900/a{i}")])
        .collect();
    let announce_list = AnnounceList::from_tiers(&tiers_vec);
    let tor_dir = fixture.config.join("torrents");
    fs::create_dir_all(&tor_dir)?;
    for idx in 0..52u8 {
        let data = pattern(16_384, idx.wrapping_add(1));
        let hashes = [sha1_digest(&data)];
        let name = format!("workcap-{idx}.bin");
        let raw = makemeta(&MakemetaInput {
            name: &name,
            files: &[(&name, data.len() as u64)],
            piece_size: 16_384,
            piece_hashes: &hashes,
            announce_list: Some(&announce_list),
            ..MakemetaInput::default()
        })?;
        let hash = parse_torrent(&raw)?.info_hash.ok_or("missing hash")?;
        fs::write(tor_dir.join(format!("{}.torrent", hash.to_hex())), &raw)?;
    }

    let engine = Engine::start(
        local_config(&fixture, "127.0.0.1", false)?,
        test_seams(None, 21),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 52);
    wait_running(&handle, 52).await?;
    tokio::time::sleep(Duration::from_millis(300)).await;

    let get_all = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec!["id".to_owned()],
        format: TorrentGetFormat::Object,
    };
    let before = handle.torrent_get(get_all.clone()).await?.torrents;
    let ids_json: Vec<Value> = before
        .as_array()
        .ok_or("torrents array")?
        .iter()
        .filter_map(|r| r.get("id").and_then(Value::as_u64).map(Value::from))
        .collect();
    assert_eq!(ids_json.len(), 52);

    // Removing all 52 running torrents dispatches 266 UDP stopped-announces (> WORK_CAPACITY=256).
    let removed = remove_ids(&handle, ids_json, true).await;
    assert!(
        removed.is_ok(),
        "AGY-03: torrent_remove failed when announce_stopped saturated WORK_CAPACITY: {removed:?}"
    );
    let after = handle.torrent_get(get_all).await?.torrents;
    assert_eq!(after.as_array().map(Vec::len), Some(0));
    close_ok(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn remove_churn_and_recently_active_window_stay_clean() -> TestResult {
    let fixture = Fixture::new("memleak-churn")?;
    let clock = ManualClock::new(20_000_000);
    let engine = Engine::start(
        local_config(&fixture, "127.0.0.1", false)?,
        test_seams(Some(&clock), 31),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let mut removed_ids = Vec::new();
    for idx in 0..4u8 {
        let name = format!("churn-{idx}.bin");
        let built = build(&name, &[(&name, pattern(32_768, idx))], 16_384)?;
        built.write_payload(&fixture, "")?;
        let path = fixture.root.join(format!("c{idx}.torrent"));
        fs::write(&path, &built.bytes)?;
        let res = handle
            .torrent_add(obj([
                ("filename", path.to_string_lossy().as_ref().into()),
                ("paused", false.into()),
            ]))
            .await?;
        let id = res
            .pointer("/torrent_added/id")
            .and_then(Value::as_u64)
            .ok_or("missing added id")?;
        wait_running(&handle, 1).await?;
        remove_ids(&handle, vec![Value::from(id)], true).await?;
        assert!(!fixture.download.join(&name).exists());
        removed_ids.push(u32::try_from(id)?);
    }
    let recent_req = TorrentGetReq {
        ids: TorrentGetIds::RecentlyActive,
        fields: vec!["id".to_owned()],
        format: TorrentGetFormat::Object,
    };
    assert_eq!(
        handle.torrent_get(recent_req.clone()).await?.removed,
        Some(removed_ids)
    );
    clock.advance(Duration::from_secs(65));
    assert_eq!(
        handle.torrent_get(recent_req).await?.removed,
        Some(Vec::new())
    );
    close_ok(engine).await;
    Ok(())
}
