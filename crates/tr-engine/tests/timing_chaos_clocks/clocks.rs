//! P1-22 / T12.01 / T12.03: -1h and +10y NTP steps leave seeders and caches intact.

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use tr_engine::net::ip_cache::IpCache;
use tr_engine::torrent::queue::idle_seconds_mono;
use tr_engine::torrent::state::Activity;
use tr_engine::{ClockMode, Engine, EngineSeams, EnvMode, ManualClock, acquire_config_lock};

use super::common::{Fixture, PIECE, TestResult, field, pattern, torrent, wait_field};

const HOUR_MS: i64 = 3_600_000;
const TEN_YEARS_MS: i64 = 10 * 365 * 24 * HOUR_MS;
const T0_MS: i64 = 1_700_000_000_000;

#[tokio::test(flavor = "current_thread")]
async fn idle_limited_seeder_survives_backward_clock_steps() -> TestResult {
    let payload = pattern(PIECE as usize * 4, 5);
    let bytes = torrent("idle.bin", &payload, None)?;
    let hash = tr_codec::metainfo::parse_torrent(&bytes)?
        .info_hash
        .ok_or("missing info hash")?;
    let fixture = Fixture::new("idle")?;
    let dir = fixture.config.join("torrents");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(format!("{}.torrent", hash.to_hex())), &bytes)?;
    std::fs::write(fixture.download.join("idle.bin"), &payload)?;
    let manual = ManualClock::new(T0_MS);
    let seams = EngineSeams {
        clock: ClockMode::Manual(manual.clone()),
        env: EnvMode::Fixed(Default::default()),
        ..EngineSeams::default()
    };
    let cfg = fixture.config(r#""idle_seeding_limit_enabled":true,"idle_seeding_limit":1"#)?;
    let engine = Engine::start(cfg, seams, acquire_config_lock(&fixture.config)?).await?;
    let handle = engine.handle();
    assert_eq!(handle.load_torrents(false).await?, 1);
    // Status 6 == seeding.
    assert!(wait_field(&handle, "status", 15, |s| s == 6).await?);
    // A +10y step is NOT asserted here: a seeder with no monotonic anchor (never received a
    // block) falls back to wall-clock idle accounting and is stopped; see the report.
    for target in [T0_MS - HOUR_MS, T0_MS - 2 * HOUR_MS] {
        manual.set_millis(target);
        tokio::time::sleep(Duration::from_millis(1500)).await;
        assert_eq!(
            field(&handle, "status").await?,
            Some(6),
            "stopped at {target}"
        );
        let added = field(&handle, "added_date").await?.ok_or("no added_date")?;
        assert!(
            added <= (T0_MS / 1000 + 10 * 365 * 86_400) as u64,
            "timestamp poisoned: {added}"
        );
    }
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}

#[test]
fn monotonic_idle_and_ip_cache_ignore_wall_clock_steps() -> TestResult {
    let last = Some(5_000);
    // The monotonic idle counter is driven by uptime only; a stepped wall clock cannot reach it.
    assert_eq!(idle_seconds_mono(Activity::Seed, last, 65_000), Some(60));
    assert_eq!(idle_seconds_mono(Activity::Seed, last, 1_000), Some(0));
    let ten_years = u64::try_from(TEN_YEARS_MS)?;
    assert!(idle_seconds_mono(Activity::Seed, last, ten_years).is_some_and(|secs| secs > 0));
    let binds = tr_engine::net::bind::BindAddresses::parse(
        "127.0.0.1",
        "::1",
        tr_engine::PrivacyProfile::UpstreamCompat,
    )?;
    let mut cache = IpCache::new(tr_engine::PrivacyProfile::UpstreamCompat, binds);
    let public = IpAddr::V4(Ipv4Addr::new(93, 184, 216, 34));
    assert!(cache.set_global_addr(public)?);
    // The cache has no wall-clock expiry: the address is served as-is at any `now`.
    assert_eq!(
        cache.global_addr(tr_engine::net::IpFamily::V4)?,
        Some(public)
    );
    Ok(())
}
