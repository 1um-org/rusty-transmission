use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use tr_engine::{EnvMode, PrivacyProfile};

use crate::cli::{Cli, CliError, Mode, usage};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn settings(
    args: &[&str],
    file: Map<String, Value>,
    env: &[(&str, &str)],
) -> Result<Map<String, Value>, CliError> {
    Cli::parse(args)?
        .merged_settings(
            file,
            env.iter()
                .map(|&(key, value)| (key.to_owned(), value.to_owned())),
            Path::new("/home/test/Downloads"),
        )
        .map(|(settings, _)| settings)
}

#[test]
fn cli_tests_upstream_setting_flags() -> TestResult {
    let cases: &[(&[&str], &str, Value)] = &[
        (&["--allowed", "10.*"], "rpc_whitelist", json!("10.*")),
        (&["--blocklist"], "blocklist_enabled", json!(true)),
        (&["-b", "--no-blocklist"], "blocklist_enabled", json!(false)),
        (&["--watch-dir=/watch"], "watch_dir", json!("/watch")),
        (
            &["-c/watch", "--no-watch-dir"],
            "watch_dir_enabled",
            json!(false),
        ),
        (
            &["--incomplete-dir", "/incomplete"],
            "incomplete_dir",
            json!("/incomplete"),
        ),
        (
            &["--incomplete-dir=/incomplete", "--no-incomplete-dir"],
            "incomplete_dir_enabled",
            json!(false),
        ),
        (
            &["--default-trackers", "udp://tracker.test"],
            "default_trackers",
            json!("udp://tracker.test"),
        ),
        (&["--port=9977"], "rpc_port", json!(9977)),
        (&["--auth"], "rpc_authentication_required", json!(true)),
        (
            &["-t", "--no-auth"],
            "rpc_authentication_required",
            json!(false),
        ),
        (&["--username=cli"], "rpc_username", json!("cli")),
        (&["--password=fixture"], "rpc_password", json!("fixture")),
        (&["--log-level", "trace"], "message_level", json!(6)),
        (&["--log-error"], "message_level", json!(2)),
        (&["--log-debug", "--log-info"], "message_level", json!(4)),
        (&["--log-debug"], "message_level", json!(5)),
        (
            &["--download-dir=/download"],
            "download_dir",
            json!("/download"),
        ),
        (&["--paused"], "start_paused", json!(true)),
        (&["--dht"], "dht_enabled", json!(true)),
        (&["-o", "--no-dht"], "dht_enabled", json!(false)),
        (&["--lpd"], "lpd_enabled", json!(true)),
        (&["-y", "--no-lpd"], "lpd_enabled", json!(false)),
        (
            &["--preferred-transports=tcp,utp"],
            "preferred_transports",
            json!(["tcp", "utp"]),
        ),
        (
            &["--preferred-transports=tcp", "--utp"],
            "preferred_transports",
            json!(["utp", "tcp"]),
        ),
        (
            &["--preferred-transports=utp,tcp", "--no-utp"],
            "preferred_transports",
            json!(["tcp"]),
        ),
        (&["--peerport=9988"], "peer_port", json!(9988)),
        (&["--portmap"], "port_forwarding_enabled", json!(true)),
        (
            &["-m", "--no-portmap"],
            "port_forwarding_enabled",
            json!(false),
        ),
        (&["--peerlimit-global", "3"], "peer_limit_global", json!(3)),
        (
            &["--peerlimit-torrent", "2"],
            "peer_limit_per_torrent",
            json!(2),
        ),
        (&["--encryption-required"], "encryption", json!("required")),
        (
            &["-er", "--encryption-preferred"],
            "encryption",
            json!("preferred"),
        ),
        (&["--encryption-tolerated"], "encryption", json!("allowed")),
        (
            &["--bind-address-ipv4=127.0.0.1"],
            "bind_address_ipv4",
            json!("127.0.0.1"),
        ),
        (
            &["--bind-address-ipv6=::1"],
            "bind_address_ipv6",
            json!("::1"),
        ),
        (
            &["--rpc-bind-address=unix:/rpc"],
            "rpc_bind_address",
            json!("unix:/rpc"),
        ),
        (&["--global-seedratio=3.25"], "ratio_limit", json!(3.25)),
        (
            &["-gsr2.5", "--no-global-seedratio"],
            "ratio_limit_enabled",
            json!(false),
        ),
        (
            &["--sequential-download"],
            "sequential_download",
            json!(true),
        ),
        (
            &["-seq", "--no-sequential-download"],
            "sequential_download",
            json!(false),
        ),
        (
            &["--pid-file=/run/daemon.pid"],
            "pidfile",
            json!("/run/daemon.pid"),
        ),
    ];
    for (args, key, expected) in cases {
        let actual = settings(args, Map::new(), &[])?;
        assert_eq!(actual.get(*key), Some(expected), "{args:?}");
    }
    assert_eq!(cases.len(), 42);
    Ok(())
}

#[test]
fn cli_tests_control_flags_and_longest_short_args() -> TestResult {
    let cli = Cli::parse([
        "--config-dir=/config",
        "--logfile=/log",
        "--foreground",
        "--dump-settings",
    ])?;
    assert_eq!(cli.mode, Mode::DumpSettings);
    assert_eq!(cli.config_dir, Some(PathBuf::from("/config")));
    assert_eq!(cli.logfile, Some(PathBuf::from("/log")));
    assert!(cli.foreground);
    assert_eq!(Cli::parse(["--version"])?.mode, Mode::Version);
    assert_eq!(Cli::parse(["unrecognized", "-h"])?.mode, Mode::Help);
    let shortest = Cli::parse(["-e=file", "-er", "-gsr1.2", "-SEQ", "-g/config"])?;
    assert_eq!(shortest.logfile, Some(PathBuf::from("file")));
    assert_eq!(shortest.config_dir, Some(PathBuf::from("/config")));
    let (s, _) = shortest.merged_settings(Map::new(), [], Path::new("/downloads"))?;
    assert_eq!(
        (
            s.get("encryption"),
            s.get("ratio_limit"),
            s.get("sequential_download")
        ),
        (
            Some(&json!("required")),
            Some(&json!(1.2)),
            Some(&json!(false))
        )
    );
    assert_eq!(usage().lines().filter(|l| l.contains("--")).count(), 52);
    Ok(())
}

#[test]
fn cli_tests_positional_and_invalid_flags_are_errors() {
    for arg in ["file.torrent", "--unknown", "--foreground=yes", "--"] {
        assert!(matches!(Cli::parse([arg]), Err(CliError::Unexpected(f)) if f == arg));
    }
    assert!(matches!(
        Cli::parse(["--port", "-f"]),
        Err(CliError::Missing("port"))
    ));
    let bad = Cli::parse(["--allow-private-fetch=maybe"]);
    assert!(matches!(bad, Err(CliError::Invalid("allow-private-fetch"))));
}

#[test]
fn cli_tests_privacy_flags_and_profile_precedence() -> TestResult {
    let env = EnvMode::Fixed([("TR_PRIVACY_PROFILE".into(), "vpn-strict".into())].into());
    let defaults = Cli::default();
    let strict = defaults.profile(&env)?;
    assert_eq!(strict, PrivacyProfile::VpnStrict);
    assert!(!defaults.effective_private_fetch(strict) && !defaults.effective_scripts(strict));
    let cli = Cli::parse([
        "--privacy-profile",
        "upstream-compat",
        "--allow-private-fetch=false",
        "--allow-any-fetch-target",
        "--allow-scripts",
    ])?;
    let compat = cli.profile(&env)?;
    assert_eq!(compat, PrivacyProfile::UpstreamCompat);
    assert!(!cli.effective_private_fetch(compat) && cli.allow_any_fetch_target);
    assert!(cli.effective_scripts(compat));
    Ok(())
}

#[test]
fn cli_tests_schema_union_and_layer_precedence() -> TestResult {
    let original = |text: &str| tr_codec::json::state_files::parse_settings(text.as_bytes());
    let base = settings(&[], Map::new(), &[])?;
    assert_eq!(base.len(), 86);
    assert_eq!(base.get("rpc_enabled"), Some(&json!(true)));
    assert_eq!(
        base.get("download_dir"),
        Some(&json!("/home/test/Downloads"))
    );
    assert!(!base.contains_key("preferred_transports"));
    let env = [
        ("TR_SETTING_RPC_PORT", "9095"),
        ("TR_SETTING_PREFERRED_TRANSPORTS", "[\"tcp\"]"),
        ("TR_SETTING_PROXY_URL", "null"),
        ("tr_setting_message_level", "0"),
    ];
    let file = original(
        r#"{"rpc-port":9094,"rpc-password":"disk","cache-size-mb":8,"proxy_url":"http://proxy.test"}"#,
    )?;
    let merged = settings(&["-p9096", "--utp", "--password=cli"], file, &env)?;
    assert!(!merged.contains_key("rpc-port"));
    for (k, v) in [
        ("rpc_port", json!(9096)),
        ("preferred_transports", json!(["utp", "tcp"])),
        ("rpc_password", json!("cli")),
        ("cache_size_mib", json!(8)),
        ("proxy_url", Value::Null),
        ("message_level", json!(4)),
    ] {
        assert_eq!(merged.get(k), Some(&v), "{k}");
    }
    let single = settings(
        &[],
        Map::new(),
        &[("TR_SETTING_PREFERRED_TRANSPORTS", "\"tcp\"")],
    )?;
    assert_eq!(single.get("preferred_transports"), Some(&json!(["tcp"])));
    for env in [
        ("TR_SETTING_PREFERRED_TRANSPORTS", "\"udp\""),
        ("TR_SETTING_UNKNOWN", "1"),
    ] {
        assert!(matches!(
            settings(&[], Map::new(), &[env]),
            Err(CliError::Environment(_))
        ));
    }
    Ok(())
}

#[test]
fn cli_tests_config_directory_from_first_option_and_environment() -> TestResult {
    let env = EnvMode::Fixed([("TRANSMISSION_HOME".into(), "/env".into())].into());
    assert_eq!(Cli::default().config_path(&env), Path::new("/env"));
    assert_eq!(
        Cli::parse(["-g/config", "--config-dir", "/later"])?.config_path(&env),
        Path::new("/config")
    );
    Ok(())
}

#[path = "cli_tests_file_types.rs"]
mod file_types;
#[path = "cli_tests_probe.rs"]
mod probe;
