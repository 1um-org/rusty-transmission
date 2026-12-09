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
use crate::entrypoint::{
    check_writable, command_args, ensure_download_dirs, is_unauthenticated_wildcard,
    prepare_config, validate_ids,
};
use crate::rpc::RpcBind;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct ConfigDir(PathBuf);

impl ConfigDir {
    fn new(label: &str) -> io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let path = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-entry-{}-{label}-{nanos}", std::process::id()));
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
    EnvMode::Fixed(entries.iter().map(|&(k, v)| (k.into(), v.into())).collect())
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
    let expected = args(&["transmission-daemon", "-f", "-g", "/config", "--paused"]);
    assert_eq!(
        command_args(Path::new("/config"), args(&["--paused"])),
        (expected, true)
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
        for (k, v) in [
            ("rpc-bind-address", json!(bind)),
            ("rpc-host-whitelist-enabled", json!(true)),
            ("download-dir", json!("/downloads/complete")),
            ("peer-port", json!(51413)),
        ] {
            assert_eq!(saved.get(k), Some(&v), "{k}");
        }
        assert_eq!(fs::metadata(directory.settings())?.mode() & 0o777, 0o600);
        let lock = acquire_config_lock(&directory.0)?;
        let loaded = config_load(&directory.0, &lock, &Cli::default(), &env)?;
        assert_eq!(is_unauthenticated_wildcard(&loaded.rpc), bind == "0.0.0.0");
        drop(lock);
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
        let inode = fs::metadata(directory.settings()).ok().map(|m| m.ino());
        let backup = directory.0.join("settings.json.bak");
        let scratch = directory.0.join("settings.json.tmp");
        let bak = if label == "valid" {
            "{}"
        } else {
            r#"{"rpc-port":9843}"#
        };
        fs::write(&backup, bak)?;
        fs::write(&scratch, "partial")?;
        directory.prepare(&env(&[]))?;
        assert_eq!(directory.read()?.get("rpc-port"), Some(&json!(9843)));
        assert!(!backup.exists() && !scratch.exists());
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
    let res = config_load(&directory.0, &lock, &Cli::default(), &env(&[]));
    assert!(matches!(
        res,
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
        ("TR_SETTING_PREFERRED_TRANSPORTS", r#""udp""#),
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
    assert!(!map.contains_key("cache-size-mb"));
    for (k, v) in [
        ("cache_size_mib", json!(12)),
        ("preferred_transports", json!(["tcp", "utp"])),
        ("proxy_url", Value::Null),
        ("peer_port", json!(51413)),
        ("rpc_authentication_required", Value::Bool(true)),
    ] {
        assert_eq!(map.get(k), Some(&v), "{k}");
    }
    let hash = map
        .get("rpc_password")
        .and_then(Value::as_str)
        .ok_or_else(|| io::Error::other("missing salted password"))?;
    assert_eq!(hash.len(), 49);
    assert!(ssha1::verify(hash, "test-password"));
    let lock = acquire_config_lock(&directory.0)?;
    let loaded = config_load(&directory.0, &lock, &Cli::parse(["--port=9010"])?, &env)?;
    assert_eq!(loaded.rpc.bind, RpcBind::Tcp("0.0.0.0:9010".parse()?));
    assert!(!is_unauthenticated_wildcard(&loaded.rpc) && loaded.secret_mode);
    assert_eq!(loaded.rpc.username, "name");
    assert!(ssha1::verify(&loaded.rpc.password, "test-password"));
    Ok(())
}

#[test]
fn ensure_download_dirs_creates_subdirs_when_writable() -> TestResult {
    let base = ConfigDir::new("dl")?;
    ensure_download_dirs(&base.0);
    assert!(base.0.join("complete").is_dir() && base.0.join("incomplete").is_dir());
    ensure_download_dirs(&base.0.join("missing"));
    assert!(!base.0.join("missing").exists());
    Ok(())
}

#[test]
fn strict_wildcard_rpc_requires_auth_or_restricted_acl() -> TestResult {
    let directory = ConfigDir::new("strict-acl")?;
    let env = env(&[
        ("TR_PRIVACY_PROFILE", "vpn-strict"),
        ("TR_SETTING_RPC_BIND_ADDRESS", "0.0.0.0"),
    ]);
    let blocked = directory.prepare(&env);
    assert!(matches!(
        blocked,
        Err(DaemonError::Engine(EngineError::PrivacyBlocked(_)))
    ));
    assert!(!directory.settings().exists());
    let cfg = br#"{"rpc-whitelist-enabled":true,"rpc-whitelist":"127.0.0.1"}"#;
    fs::write(directory.settings(), cfg)?;
    directory.prepare(&env)?;
    let lock = acquire_config_lock(&directory.0)?;
    let loaded = config_load(&directory.0, &lock, &Cli::default(), &env)?;
    assert_eq!(loaded.rpc.bind, RpcBind::Tcp("0.0.0.0:9091".parse()?));
    assert!(!loaded.engine.allow_private_fetch && !loaded.engine.allow_scripts);
    Ok(())
}

#[path = "healthcheck_tests.rs"]
mod healthcheck;

#[test]
fn unwritable_volume_names_path_owner_and_unraid_fix() -> TestResult {
    let base = ConfigDir::new("perm")?;
    check_writable(&base.0, 99, 100)?;
    let locked = base.0.join("locked");
    fs::create_dir(&locked)?;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555))?;
    let error = check_writable(&locked, 99, 100);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755))?;
    let message = error.err().ok_or("read-only dir passed")?.to_string();
    let owner = fs::metadata(&locked)?;
    for needle in [
        locked.display().to_string(),
        "uid 99 gid 100".into(),
        format!("owned by {}:{}", owner.uid(), owner.gid()),
        "mode 555".into(),
        "Docker Safe New Perms".into(),
        "chown -R 99:100".into(),
    ] {
        assert!(message.contains(&needle), "{needle:?} not in {message:?}");
    }
    let missing = check_writable(&base.0.join("missing"), 99, 100);
    let message = missing.err().ok_or("missing dir passed")?.to_string();
    assert!(message.contains("does not exist"), "{message}");
    Ok(())
}

#[test]
fn prepare_config_reports_an_unwritable_config_dir() -> TestResult {
    let directory = ConfigDir::new("ro-config")?;
    fs::set_permissions(&directory.0, fs::Permissions::from_mode(0o555))?;
    let result = directory.prepare(&env(&[]));
    fs::set_permissions(&directory.0, fs::Permissions::from_mode(0o755))?;
    assert!(matches!(result, Err(DaemonError::DirUnwritable { .. })));
    Ok(())
}
