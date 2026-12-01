#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io;
use std::path::Path;
use std::time::Duration;

use tr_codec::json::Value;
use tr_codec::json::state_files::BandwidthGroup;
use tr_codec::rpc_types::SESSION_GET_KEYS;

use crate::seams::{ClockMode, ManualClock, VERSION};
use crate::stats::{SessionStats, StatsData};
use crate::view::object;
use crate::view::session_view::{SessionStatsView, SessionView, group_get};

use super::TestResult;

#[test]
fn session_snapshot_exposes_all_sixty_two_fields_and_units() -> TestResult {
    let settings = object([
        ("download_dir", "/downloads".into()),
        ("speed_limit_down", 123.into()),
        ("rpc_password", "private fixture".into()),
    ]);
    let view = SessionView {
        settings: &settings,
        config_dir: Path::new("/config"),
        blocklist_size: 9,
        download_dir_free_space: -1,
        session_id: "fixture-id",
        tcp_enabled: true,
    };
    let all = view.session_get(None);
    let values = all
        .as_object()
        .ok_or_else(|| io::Error::other("expected session object"))?;
    assert_eq!(values.len(), 62);
    for spec in SESSION_GET_KEYS {
        assert!(values.contains_key(spec.name), "{}", spec.name);
    }
    assert_eq!(values.get("download_dir"), Some(&"/downloads".into()));
    assert_eq!(values.get("config_dir"), Some(&"/config".into()));
    assert_eq!(values.get("speed_limit_down"), Some(&123.into()));
    assert_eq!(values.get("blocklist_size"), Some(&9.into()));
    assert_eq!(values.get("download_dir_free_space"), Some(&(-1).into()));
    assert_eq!(values.get("tcp_enabled"), Some(&true.into()));
    assert_eq!(values.get("session_id"), Some(&"fixture-id".into()));
    assert_eq!(values.get("version"), Some(&VERSION.into()));
    assert_eq!(values.get("rpc_version"), Some(&19.into()));
    assert_eq!(values.get("rpc_version_minimum"), Some(&14.into()));
    assert_eq!(values.get("rpc_version_semver"), Some(&"6.0.1".into()));
    assert_eq!(values.get("seed_ratio_limit"), Some(&2.0.into()));
    assert_eq!(values.get("seed_ratio_limited"), Some(&false.into()));
    assert!(!values.contains_key("rpc_password"));
    let units = values
        .get("units")
        .and_then(Value::as_object)
        .ok_or_else(|| io::Error::other("expected units"))?;
    assert_eq!(units.len(), 6);
    assert_eq!(units.get("memory_bytes"), Some(&1024.into()));
    assert_eq!(units.get("size_bytes"), Some(&1000.into()));
    assert_eq!(units.get("speed_bytes"), Some(&1000.into()));
    assert_eq!(
        units.get("memory_units"),
        Some(&Value::from(["B", "KiB", "MiB", "GiB", "TiB"].to_vec()))
    );
    assert_eq!(
        units.get("size_units"),
        Some(&Value::from(["B", "kB", "MB", "GB", "TB"].to_vec()))
    );
    assert_eq!(
        units.get("speed_units"),
        Some(&Value::from(
            ["B/s", "kB/s", "MB/s", "GB/s", "TB/s"].to_vec()
        ))
    );
    assert_eq!(view.session_get(Some(&[])), all);
    assert_eq!(view.session_get(Some(&["bogus_key_fixture".into()])), all);
    assert_eq!(
        view.session_get(Some(&["rpc_version".into(), "bogus_field".into()])),
        object([("rpc_version", 19.into())])
    );
    let ratio_settings = object([
        ("ratio_limit", 3.5.into()),
        ("ratio_limit_enabled", true.into()),
    ]);
    let ratio_view = SessionView {
        settings: &ratio_settings,
        ..view
    };
    assert_eq!(
        ratio_view.session_get(Some(&[
            "seed_ratio_limit".into(),
            "seed_ratio_limited".into(),
        ])),
        object([
            ("seed_ratio_limit", 3.5.into()),
            ("seed_ratio_limited", true.into()),
        ])
    );
    Ok(())
}

#[test]
fn session_stats_and_group_limits_use_canonical_values() -> TestResult {
    let clock = ManualClock::new(10_000);
    let mode = ClockMode::Manual(clock.clone());
    let mut stats = SessionStats::new(
        StatsData {
            downloaded_bytes: 16,
            seconds_active: 4,
            ..StatsData::default()
        },
        &mode,
    );
    stats.add_uploaded(420);
    stats.add_downloaded(900);
    stats.add_file_created();
    clock.advance(Duration::from_secs(7));
    let stats = SessionStatsView {
        stats: &stats,
        clock: &mode,
        torrent_count: 9,
        active_torrent_count: 3,
        download_bps: 512,
        upload_bps: 941,
    }
    .session_stats();
    let object = stats
        .as_object()
        .ok_or_else(|| io::Error::other("expected stats object"))?;
    assert_eq!(object.len(), 7);
    assert_eq!(object.get("paused_torrent_count"), Some(&6.into()));
    assert_eq!(object.get("download_speed"), Some(&512.into()));
    assert_eq!(object.get("upload_speed"), Some(&941.into()));
    let current = stats
        .pointer("/current_stats")
        .and_then(Value::as_object)
        .ok_or_else(|| io::Error::other("expected current stats"))?;
    let cumulative = stats
        .pointer("/cumulative_stats")
        .and_then(Value::as_object)
        .ok_or_else(|| io::Error::other("expected cumulative stats"))?;
    assert_eq!(current.len(), 5);
    assert_eq!(cumulative.len(), 5);
    assert_eq!(current.get("downloaded_bytes"), Some(&900.into()));
    assert_eq!(current.get("files_added"), Some(&1.into()));
    assert_eq!(current.get("seconds_active"), Some(&7.into()));
    assert_eq!(current.get("session_count"), Some(&1.into()));
    assert_eq!(current.get("uploaded_bytes"), Some(&420.into()));
    assert_eq!(cumulative.get("downloaded_bytes"), Some(&916.into()));
    assert_eq!(cumulative.get("seconds_active"), Some(&11.into()));
    let groups = BTreeMap::from([
        (
            "a".into(),
            BandwidthGroup {
                name: "a".into(),
                download_limit: 19,
                upload_limit: 25,
                upload_limited: true,
                ..BandwidthGroup::default()
            },
        ),
        ("b".into(), BandwidthGroup::default()),
    ]);
    let projected = group_get(&groups, Some(&["a".into()]));
    let row = projected
        .pointer("/group/0")
        .and_then(Value::as_object)
        .ok_or_else(|| io::Error::other("expected group"))?;
    assert_eq!(row.len(), 6);
    assert_eq!(row.get("name"), Some(&"a".into()));
    assert_eq!(row.get("honors_session_limits"), Some(&true.into()));
    assert_eq!(row.get("speed_limit_down"), Some(&19.into()));
    assert_eq!(row.get("speed_limit_up"), Some(&25.into()));
    assert_eq!(row.get("speed_limit_up_enabled"), Some(&true.into()));
    assert_eq!(row.get("speed_limit_down_enabled"), Some(&false.into()));
    assert_eq!(
        group_get(&groups, Some(&[]))
            .pointer("/group")
            .and_then(Value::as_array)
            .map(Vec::len),
        Some(2)
    );
    Ok(())
}
