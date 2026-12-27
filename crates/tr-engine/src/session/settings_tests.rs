#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use tr_codec::CodecError;
use tr_codec::json::Value;
use tr_codec::metainfo::AnnounceList;

use crate::error::EngineError;
use crate::seams::{
    ClockMode, EngineSeams, EnvMode, HookMode, HookRecorder, ManualClock, PrivacyProfile, RngMode,
    StorageRoots,
};
use crate::session::{EngineConfig, init::StartupState};

use super::{apply, merge_default_trackers, prepare};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

struct Fixture {
    root: PathBuf,
    config: PathBuf,
    downloads: PathBuf,
}

impl Fixture {
    fn new() -> TestResult<Self> {
        let root = crate::seams::temp_root::unique_temp_root("tr-settings");
        let config = root.join("config");
        let downloads = root.join("downloads");
        fs::create_dir_all(&config)?;
        fs::create_dir_all(&downloads)?;
        Ok(Self {
            root,
            config,
            downloads,
        })
    }

    fn config(&self, profile: PrivacyProfile, raw_settings: Value) -> TestResult<EngineConfig> {
        let env = EnvMode::Fixed(Default::default());
        let roots =
            StorageRoots::new(&self.downloads, None, None, &env)?.with_config_dir(&self.config)?;
        Ok(EngineConfig {
            raw_settings,
            config_dir: self.config.clone(),
            profile,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        })
    }

    fn seams(&self) -> EngineSeams {
        EngineSeams {
            clock: ClockMode::Manual(ManualClock::new(200_000)),
            rng: RngMode::Seeded(73),
            env: EnvMode::Fixed(Default::default()),
            hooks: HookMode::DryRun(HookRecorder::default()),
            ..EngineSeams::default()
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn obj<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn str_array<const N: usize>(items: [&str; N]) -> Value {
    Value::Array(items.into_iter().map(Value::from).collect())
}

fn path_value(path: &Path) -> Value {
    path.to_string_lossy().as_ref().into()
}

#[test]
fn utp_enabled_patch_syncs_preferred_transports() -> TestResult {
    let fixture = Fixture::new()?;
    let cfg = fixture.config(
        PrivacyProfile::UpstreamCompat,
        obj([
            ("utp_enabled", true.into()),
            ("preferred_transports", str_array(["utp", "tcp"])),
        ]),
    )?;
    let disabled = prepare(&cfg, &obj([("utp_enabled", false.into())]))?;
    assert_eq!(disabled.raw.get("utp_enabled"), Some(&Value::Bool(false)));
    assert_eq!(
        disabled.raw.get("preferred_transports"),
        Some(&str_array(["tcp"]))
    );

    let tcp_only = fixture.config(
        PrivacyProfile::UpstreamCompat,
        obj([
            ("utp_enabled", false.into()),
            ("preferred_transports", str_array(["tcp"])),
        ]),
    )?;
    let enabled = prepare(&tcp_only, &obj([("utp_enabled", true.into())]))?;
    assert_eq!(
        enabled.raw.get("preferred_transports"),
        Some(&str_array(["utp", "tcp"]))
    );

    let absent = fixture.config(PrivacyProfile::UpstreamCompat, obj([]))?;
    let absent_off = prepare(&absent, &obj([("utp_enabled", false.into())]))?;
    assert_eq!(
        absent_off.raw.get("preferred_transports"),
        Some(&str_array(["tcp"]))
    );

    let explicit = prepare(
        &tcp_only,
        &obj([
            ("utp_enabled", false.into()),
            ("preferred_transports", str_array(["utp", "tcp"])),
        ]),
    )?;
    assert_eq!(
        explicit.raw.get("preferred_transports"),
        Some(&str_array(["utp", "tcp"]))
    );
    Ok(())
}

#[test]
fn download_and_incomplete_dirs_require_absolute_non_empty_paths() -> TestResult {
    let fixture = Fixture::new()?;
    let compat = fixture.config(PrivacyProfile::UpstreamCompat, obj([]))?;
    for key in ["download_dir", "incomplete_dir"] {
        for bad in ["", "   ", "relative/dir", "/tmp/bad\0dir"] {
            let err = prepare(&compat, &obj([(key, bad.into())]))
                .err()
                .ok_or("expected invalid dir error")?;
            assert!(matches!(err, EngineError::Codec(CodecError::Invalid(_))));
        }
        assert!(prepare(&compat, &obj([(key, "/tmp/valid_dir".into())])).is_ok());
    }

    let strict = fixture.config(PrivacyProfile::VpnStrict, obj([]))?;
    let escaped = fixture.config.join("escape");
    let inside = fixture.downloads.join("sub");
    for key in ["download_dir", "incomplete_dir"] {
        let rel_err = prepare(&strict, &obj([(key, "relative".into())]))
            .err()
            .ok_or("expected invalid relative dir")?;
        assert!(matches!(
            rel_err,
            EngineError::Codec(CodecError::Invalid(_))
        ));
        let esc_err = prepare(&strict, &obj([(key, path_value(&escaped))]))
            .err()
            .ok_or("expected path escape error")?;
        assert!(matches!(esc_err, EngineError::PathEscape(_)));
        assert!(prepare(&strict, &obj([(key, path_value(&inside))])).is_ok());
    }
    Ok(())
}

#[test]
fn merge_default_trackers_handles_delimiters_and_private_torrents() {
    let raw = obj([(
        "default_trackers",
        concat!(
            "http://t1.example/announce\nudp://t2.example:6969/announce, ",
            "http://t3.example/announce\thttp://orig.example/announce, bad url ,",
        )
        .into(),
    )]);
    let mut public = AnnounceList::from_tiers(&[vec!["http://orig.example/announce".to_owned()]]);
    merge_default_trackers(&raw, &mut public, false);
    let urls: Vec<_> = public
        .entries()
        .iter()
        .map(|e| e.announce.as_str())
        .collect();
    assert_eq!(
        urls,
        vec![
            "http://orig.example/announce",
            "http://t1.example/announce",
            "udp://t2.example:6969/announce",
            "http://t3.example/announce",
        ]
    );

    let mut private = AnnounceList::from_tiers(&[vec!["http://orig.example/announce".to_owned()]]);
    merge_default_trackers(&raw, &mut private, true);
    let private_urls: Vec<_> = private
        .entries()
        .iter()
        .map(|e| e.announce.as_str())
        .collect();
    assert_eq!(private_urls, vec!["http://orig.example/announce"]);
}

#[test]
fn apply_uses_set_active_when_only_alt_speed_enabled_changes() -> TestResult {
    let fixture = Fixture::new()?;
    let seams = fixture.seams();
    let mut cfg = fixture.config(
        PrivacyProfile::UpstreamCompat,
        obj([
            ("alt_speed_enabled", true.into()),
            ("alt_speed_time_enabled", true.into()),
            ("alt_speed_time_begin", 0.into()),
            ("alt_speed_time_end", 1440.into()),
            ("alt_speed_time_day", 127.into()),
            ("alt_speed_down", 50.into()),
            ("alt_speed_up", 50.into()),
            ("speed_limit_down_enabled", true.into()),
            ("speed_limit_down", 200.into()),
        ]),
    )?;
    let mut state = StartupState::load(&cfg, &seams)?;
    assert!(state.alt_speeds.is_active());
    assert_eq!(state.bandwidth.session.download, Some(50_000));

    let disable = prepare(&cfg, &obj([("alt_speed_enabled", false.into())]))?;
    apply(&mut cfg, &mut state, disable, &seams.clock);
    assert!(!state.alt_speeds.is_active());
    assert_eq!(
        cfg.raw_settings.get("alt_speed_enabled"),
        Some(&false.into())
    );
    assert_eq!(state.bandwidth.session.download, Some(200_000));

    let reload = prepare(&cfg, &obj([("alt_speed_down", 25.into())]))?;
    apply(&mut cfg, &mut state, reload, &seams.clock);
    assert!(state.alt_speeds.is_active());
    assert_eq!(
        cfg.raw_settings.get("alt_speed_enabled"),
        Some(&true.into())
    );
    assert_eq!(state.bandwidth.session.download, Some(25_000));
    Ok(())
}

#[test]
fn encryption_tolerated_is_stored_as_allowed() -> TestResult {
    let fixture = Fixture::new()?;
    let cfg = fixture.config(PrivacyProfile::UpstreamCompat, obj([]))?;
    let change = prepare(&cfg, &obj([("encryption", "tolerated".into())]))?;
    assert_eq!(change.raw.get("encryption"), Some(&Value::from("allowed")));
    assert!(prepare(&cfg, &obj([("encryption", "off".into())])).is_err());
    Ok(())
}

#[test]
fn scale_options_are_writable_and_reported() -> TestResult {
    let fixture = Fixture::new()?;
    let cfg = fixture.config(PrivacyProfile::UpstreamCompat, obj([]))?;
    let wanted: [(&str, Value); 3] = [
        ("upload_slots_per_torrent", 20u64.into()),
        ("scrape_paused_torrents_enabled", false.into()),
        ("preallocation", 2u64.into()),
    ];
    let change = prepare(&cfg, &obj(wanted.clone()))?;
    let view = crate::view::session_view::SessionView {
        settings: &change.raw,
        config_dir: &fixture.config,
        download_dir_free_space: 0,
        blocklist_size: 0,
        session_id: "",
        tcp_enabled: true,
    };
    let fields: Vec<String> = wanted.iter().map(|(k, _)| (*k).to_owned()).collect();
    let got = view.session_get(Some(&fields));
    for (key, value) in &wanted {
        assert!(tr_codec::rpc_types::lookup_session_key(key).is_some_and(|k| k.writable));
        assert_eq!(got.get(key), Some(value), "{key}");
    }
    assert!(prepare(&cfg, &obj([("preallocation", 3u64.into())])).is_err());
    Ok(())
}

#[test]
fn omitted_upload_slots_match_the_schema_default() {
    let schema = tr_codec::settings_schema::SettingsSchema::canonical()
        .lookup("upload_slots_per_torrent")
        .and_then(|spec| spec.default.to_json())
        .and_then(|value| value.as_u64());
    let applied = super::upload_slots_per_torrent(&tr_codec::json::Value::Null);
    assert_eq!(schema, u64::try_from(applied).ok());
}
