#![forbid(unsafe_code)]

use std::fs;
use std::process::Command;

use serde_json::{Value, json};
use tr_engine::{EnvMode, PrivacyProfile, VERSION};
use transmission_daemon::cli::Cli;

#[path = "../../tr-engine/src/seams/temp_root.rs"]
mod temp_root;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn command() -> Command {
    let mut child = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
    child.env_clear();
    child
}

#[test]
fn settings_dump_combines_file_environment_and_cli() -> TestResult {
    let config = temp_root::unique_temp_root("tr-cli");
    fs::create_dir(&config)?;
    let output = (|| {
        fs::write(
            config.join("settings.json"),
            br#"{"rpc-port":4321,"speed-limit-down":57,"preferred_transports":["tcp"]}"#,
        )?;
        command()
            .arg("-g")
            .arg(&config)
            .args([
                "--dump-settings",
                "--utp",
                "-p",
                "4323",
                "-x",
                "fixture.pid",
            ])
            .env("TR_SETTING_RPC_PORT", "4322")
            .output()
    })();
    fs::remove_dir_all(config)?;
    let output = output?;
    assert!(output.status.success(), "{:?}", output);
    let settings: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(settings.get("rpc_port"), Some(&json!(4323)));
    assert_eq!(settings.get("speed_limit_down"), Some(&json!(57)));
    assert_eq!(settings.get("pidfile"), Some(&json!("fixture.pid")));
    assert_eq!(
        settings.get("preferred_transports"),
        Some(&json!(["utp", "tcp"]))
    );
    assert!(settings.get("rpc_authentication_required").is_some());
    assert!(settings.get("rpc-port").is_none());
    Ok(())
}

#[test]
fn transport_lists_and_privacy_options_follow_cli_order() -> TestResult {
    let output = command()
        .args(["-d", "--preferred-transports=utp,tcp", "--no-utp"])
        .output()?;
    assert!(output.status.success(), "{:?}", output);
    let settings: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(settings.get("preferred_transports"), Some(&json!(["tcp"])));

    let cli = Cli::parse(["--privacy-profile", "vpn-strict"])?;
    let profile = cli.profile(&EnvMode::Process)?;
    assert_eq!(profile, PrivacyProfile::VpnStrict);
    assert!(!cli.effective_private_fetch(profile));
    assert!(!cli.effective_scripts(profile));
    let cli = Cli::parse([
        "--privacy-profile=upstream-compat",
        "--allow-private-fetch=false",
        "--allow-any-fetch-target",
        "--allow-scripts=false",
    ])?;
    let profile = cli.profile(&EnvMode::Process)?;
    assert_eq!(profile, PrivacyProfile::UpstreamCompat);
    assert!(!cli.effective_private_fetch(profile));
    assert!(!cli.effective_scripts(profile));
    assert!(cli.allow_any_fetch_target);
    assert!(Cli::parse(["--privacy-profile", "unknown"]).is_err());
    Ok(())
}

#[test]
fn version_and_usage_have_expected_exit_channels() -> TestResult {
    let version = command().arg("-V").output()?;
    assert!(version.status.success());
    assert!(version.stdout.is_empty());
    assert_eq!(
        String::from_utf8(version.stderr)?.trim(),
        format!("transmission-daemon {VERSION}")
    );
    let unexpected = command().arg("unexpected.torrent").output()?;
    assert_eq!(unexpected.status.code(), Some(1));
    assert!(unexpected.stdout.is_empty());
    assert!(String::from_utf8(unexpected.stderr)?.contains("unexpected argument"));
    Ok(())
}
