use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::{Map, Value, json};
use tr_codec::crypto::ssha1;
use tr_codec::json::state_files::parse_settings;
use tr_engine::{
    EngineError, EnvMode, PrivacyProfile, RngMode, acquire_config_lock, recover_settings_backup,
};

use crate::DaemonError;
use crate::cli::Cli;
use crate::config_load::config_load;
use crate::entrypoint::{command_args, prepare_config, validate_ids};
use crate::rpc::RpcBind;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct ConfigDir(PathBuf);

impl ConfigDir {
    fn new(label: &str) -> io::Result<Self> {
        let time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(io::Error::other)?;
        let root = std::env::temp_dir().canonicalize()?;
        let path = root.join(format!(
            "tr-entry-{}-{label}-{}",
            std::process::id(),
            time.as_nanos()
        ));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }

    fn settings(&self) -> PathBuf {
        self.0.join("settings.json")
    }

    fn read(&self) -> Result<Map<String, Value>, Box<dyn std::error::Error>> {
        Ok(parse_settings(&fs::read(self.settings())?)?)
    }

    fn prepare(&self, variables: &EnvMode) -> Result<(), DaemonError> {
        prepare_config(
            &self.0,
            &Cli::default(),
            variables,
            &mut RngMode::Seeded(19),
        )
    }
}

impl Drop for ConfigDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn env(entries: &[(&str, &str)]) -> EnvMode {
    EnvMode::Fixed(
        entries
            .iter()
            .map(|&(key, value)| (key.into(), value.into()))
            .collect(),
    )
}

#[test]
fn uid_gid_and_exec_arguments() -> TestResult {
    validate_ids(&env(&[]), 1000, 4242)?;
    validate_ids(&env(&[("PUID", "1000"), ("PGID", "4242")]), 1000, 4242)?;
    let result = validate_ids(&env(&[("PUID", "2000")]), 1000, 4242);
    assert!(matches!(
        result,
        Err(DaemonError::UidGidMismatch {
            expected_uid: 2000,
            expected_gid: 4242,
            ..
        })
    ));
    assert!(result.is_err_and(|error| error.to_string().contains("--user 2000:4242")));
    assert!(validate_ids(&env(&[("PGID", "-1")]), 1000, 4242).is_err());
    let args = |args: &[&str]| args.iter().map(OsString::from).collect::<Vec<_>>();
    assert_eq!(
        command_args(Path::new("/config"), args(&["echo", "file"])),
        (args(&["echo", "file"]), false)
    );
    assert_eq!(
        command_args(Path::new("/config"), args(&["--paused"])),
        (
            args(&["transmission-daemon", "-f", "-g", "/config", "--paused"]),
            true
        )
    );
    Ok(())
}

#[test]
fn settings_cases_one_and_two_seed_and_mode() -> TestResult {
    for (name, profile, bind) in [
        ("missing", "upstream-compat", "0.0.0.0"),
        ("empty", "vpn-strict", "127.0.0.1"),
    ] {
        let directory = ConfigDir::new(name)?;
        if name == "empty" {
            fs::write(directory.settings(), "")?;
        }
        let env = env(&[("TR_PRIVACY_PROFILE", profile)]);
        directory.prepare(&env)?;
        let saved = directory.read()?;
        assert_eq!(saved.len(), 10);
        assert_eq!(saved.get("rpc-bind-address"), Some(&json!(bind)));
        assert_eq!(
            saved.get("download-dir"),
            Some(&json!("/downloads/complete"))
        );
        assert_eq!(saved.get("peer-port"), Some(&json!(51413)));
        assert_eq!(fs::metadata(directory.settings())?.mode() & 0o777, 0o600);
        fs::set_permissions(directory.settings(), fs::Permissions::from_mode(0o644))?;
        let inode = fs::metadata(directory.settings())?.ino();
        directory.prepare(&env)?;
        let meta = fs::metadata(directory.settings())?;
        assert_eq!(meta.mode() & 0o777, 0o600);
        assert_eq!(meta.ino(), inode);
    }
    Ok(())
}

#[test]
fn settings_cases_three_four_five_recover_and_sweep() -> TestResult {
    for (label, prior) in [
        ("pinned", Some("bad")),
        ("missing", None),
        ("valid", Some(r#"{"rpc-port":9843}"#)),
    ] {
        let directory = ConfigDir::new(label)?;
        if let Some(prior) = prior {
            fs::write(directory.settings(), prior)?;
        }
        let inode = fs::metadata(directory.settings())
            .ok()
            .map(|meta| meta.ino());
        let backup = directory.0.join("settings.json.bak");
        let scratch = directory.0.join("settings.json.tmp");
        fs::write(
            &backup,
            if label == "valid" {
                "{}"
            } else {
                r#"{"rpc-port":9843}"#
            },
        )?;
        fs::write(&scratch, "partial")?;
        directory.prepare(&env(&[]))?;
        assert_eq!(directory.read()?.get("rpc-port"), Some(&json!(9843)));
        assert!(!backup.exists());
        assert!(!scratch.exists());
        if let Some(inode) = inode {
            assert_eq!(fs::metadata(directory.settings())?.ino(), inode);
        }
    }
    Ok(())
}

#[test]
fn settings_case_six_corrupt_has_no_defaults_and_loader_does_not_recover() -> TestResult {
    for (name, prior, backup) in [
        ("corrupt", Some("broken"), None),
        ("empty-invalid-backup", Some(""), Some("bad")),
        ("missing-invalid-backup", None, Some("bad")),
        ("corrupt-invalid-backup", Some("[]"), Some("bad")),
    ] {
        let directory = ConfigDir::new(name)?;
        if let Some(prior) = prior {
            fs::write(directory.settings(), prior)?;
        }
        let backup_path = directory.0.join("settings.json.bak");
        if let Some(backup) = backup {
            fs::write(&backup_path, backup)?;
        }
        assert!(matches!(
            directory.prepare(&env(&[])),
            Err(DaemonError::Engine(EngineError::ConfigCorrupt))
        ));
        assert_eq!(
            fs::read_to_string(directory.settings()).ok().as_deref(),
            prior
        );
        assert_eq!(fs::read_to_string(backup_path).ok().as_deref(), backup);
    }

    let directory = ConfigDir::new("held-lock")?;
    fs::write(directory.settings(), "broken")?;
    let backup = directory.0.join("settings.json.bak");
    fs::write(&backup, "{}")?;
    let lock = acquire_config_lock(&directory.0)?;
    assert!(matches!(
        config_load(&directory.0, &lock, &Cli::default(), &env(&[])),
        Err(DaemonError::Engine(EngineError::ConfigCorrupt))
    ));
    assert!(backup.exists());
    recover_settings_backup(&directory.0, &lock, PrivacyProfile::UpstreamCompat)?;
    assert!(config_load(&directory.0, &lock, &Cli::default(), &env(&[])).is_ok());
    Ok(())
}

#[test]
fn env_typed_aliases_credentials_and_precedence() -> TestResult {
    let directory = ConfigDir::new("overrides")?;
    fs::write(
        directory.settings(),
        r#"{"cache-size-mb":5,"peer-port":51413}"#,
    )?;
    for (key, value) in [
        ("TR_SETTING_UNKNOWN", "anything"),
        ("TR_SETTING_PEER_PORT", "string"),
        ("TR_SETTING_PREFERRED_TRANSPORTS", r#""tcp""#),
        ("TRANSMISSION_RPC_USERNAME", "user"),
    ] {
        assert!(directory.prepare(&env(&[(key, value)])).is_err());
        assert_eq!(directory.read()?.get("cache-size-mb"), Some(&json!(5)));
    }

    let env = env(&[
        ("TR_SAVE_VERSION_FORMAT", "5"),
        ("TR_SETTING_CACHE_SIZE_MIB", "12"),
        ("TR_SETTING_PREFERRED_TRANSPORTS", r#"["tcp","utp"]"#),
        ("TR_SETTING_PROXY_URL", "null"),
        ("TR_SETTING_RPC_PORT", "9000"),
        ("TR_SETTING_RPC_PASSWORD", "lower-priority"),
        ("tr_setting_peer_port", "12"),
        ("TRANSMISSION_RPC_USERNAME", "name"),
        ("TRANSMISSION_RPC_PASSWORD", "test-password"),
    ]);
    directory.prepare(&env)?;
    let first = fs::read(directory.settings())?;
    directory.prepare(&env)?;
    assert_eq!(fs::read(directory.settings())?, first);
    let map = parse_settings(&first)?;
    assert_eq!(map.get("cache_size_mib"), Some(&json!(12)));
    assert!(!map.contains_key("cache-size-mb"));
    assert_eq!(
        map.get("preferred_transports"),
        Some(&json!(["tcp", "utp"]))
    );
    assert_eq!(map.get("proxy_url"), Some(&Value::Null));
    assert_eq!(map.get("peer_port"), Some(&json!(51413)));
    assert_eq!(
        map.get("rpc_authentication_required"),
        Some(&Value::Bool(true))
    );
    let hash = map
        .get("rpc_password")
        .and_then(Value::as_str)
        .ok_or_else(|| io::Error::other("missing salted password"))?;
    assert_eq!(hash.len(), 49);
    assert!(ssha1::verify(hash, "test-password"));
    let lock = acquire_config_lock(&directory.0)?;
    let cli = Cli::parse(["--port=9010"])?;
    let loaded = config_load(&directory.0, &lock, &cli, &env)?;
    assert_eq!(loaded.rpc.bind, RpcBind::Tcp("0.0.0.0:9010".parse()?));
    assert!(loaded.secret_mode);
    assert_eq!(loaded.rpc.username, "name");
    assert!(ssha1::verify(&loaded.rpc.password, "test-password"));
    Ok(())
}

#[test]
fn strict_wildcard_rpc_requires_auth_or_restricted_acl() -> TestResult {
    let directory = ConfigDir::new("strict-acl")?;
    let env = env(&[
        ("TR_PRIVACY_PROFILE", "vpn-strict"),
        ("TR_SETTING_RPC_BIND_ADDRESS", "0.0.0.0"),
    ]);
    assert!(matches!(
        directory.prepare(&env),
        Err(DaemonError::Engine(EngineError::PrivacyBlocked(_)))
    ));
    assert!(!directory.settings().exists());
    fs::write(
        directory.settings(),
        br#"{"rpc-whitelist-enabled":true,"rpc-whitelist":"127.0.0.1"}"#,
    )?;
    directory.prepare(&env)?;
    let lock = acquire_config_lock(&directory.0)?;
    let loaded = config_load(&directory.0, &lock, &Cli::default(), &env)?;
    assert_eq!(loaded.rpc.bind, RpcBind::Tcp("0.0.0.0:9091".parse()?));
    assert!(!loaded.engine.allow_private_fetch);
    assert!(!loaded.engine.allow_scripts);
    Ok(())
}

#[path = "healthcheck_tests.rs"]
mod healthcheck;
