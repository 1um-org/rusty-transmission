//! Settings loading after process-entry recovery under the caller's config lock.

use std::fs::{self, File};
use std::io::{self, Read as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use nix::fcntl::{OFlag, open};
use nix::sys::stat::Mode;
use serde_json::{Map, Value};
use tr_codec::compat::{Style, convert_incoming};
use tr_codec::json::state_files::parse_settings;
use tr_engine::{
    ConfigLock, EngineConfig, EngineError, EnvMode, PrivacyProfile, RngMode, StorageRoots,
};

use crate::DaemonError;
use crate::cli::{Cli, apply_env_mode, default_download_dir};
use crate::rpc::{RpcBind, RpcSettings, Whitelist};

const MAX_SETTINGS_BYTES: usize = 32 * 1024 * 1024;
type Res<T> = Result<T, DaemonError>;

#[path = "config_credentials.rs"]
mod credentials;

#[cfg(test)]
#[path = "config_wildcard_tests.rs"]
mod wildcard_tests;

#[cfg(test)]
#[path = "config_profile_tests.rs"]
mod profile_tests;

use credentials::apply_rpc_environment;
pub(crate) use credentials::salt_password;

pub struct LoadedConfig {
    pub engine: EngineConfig,
    pub rpc: RpcSettings,
    pub secret_mode: bool,
    /// Settings-merge warnings; the caller logs them once the logger exists.
    pub warnings: Vec<String>,
}

pub fn config_load(dir: &Path, lock: &ConfigLock, cli: &Cli, env: &EnvMode) -> Res<LoadedConfig> {
    load_with_policy(dir, lock, cli, env, false)
}

pub(crate) fn load_with_policy(
    dir: &Path,
    _lock: &ConfigLock,
    cli: &Cli,
    env: &EnvMode,
    reject_empty: bool,
) -> Res<LoadedConfig> {
    let profile = cli.profile(env)?;
    let file = read_existing_checked(dir, profile, reject_empty)?.unwrap_or_default();
    finish_load(dir, cli, env, profile, file)
}

pub(crate) fn finish_load(
    dir: &Path,
    cli: &Cli,
    env: &EnvMode,
    profile: PrivacyProfile,
    mut file: Map<String, Value>,
) -> Res<LoadedConfig> {
    let mut rng = RngMode::Os;
    let env_warnings = apply_overrides_with_warnings(&mut file, env, &mut rng)?;
    let mut loaded = assemble(dir, cli, env, profile, file, &mut rng)?;
    loaded.warnings.extend(env_warnings);
    Ok(loaded)
}

/// Preserves sparse on-disk settings while validating the merged configuration.
pub(crate) fn config_load_with<T>(
    directory: &Path,
    _lock: &ConfigLock,
    cli: &Cli,
    env: &EnvMode,
    rng: &mut RngMode,
    prepare: impl FnOnce(
        Option<Map<String, Value>>,
        PrivacyProfile,
        &mut RngMode,
    ) -> Result<(Map<String, Value>, T), DaemonError>,
) -> Result<(LoadedConfig, T), DaemonError> {
    let profile = cli.profile(env)?;
    let (file, persistence) = prepare(read_existing(directory, profile)?, profile, rng)?;
    Ok((
        assemble(directory, cli, env, profile, file, rng)?,
        persistence,
    ))
}

pub(crate) fn read_existing(dir: &Path, p: PrivacyProfile) -> Res<Option<Map<String, Value>>> {
    read_existing_checked(dir, p, false)
}

pub(crate) fn read_existing_checked(
    dir: &Path,
    profile: PrivacyProfile,
    reject_empty: bool,
) -> Res<Option<Map<String, Value>>> {
    let Some(file) = open_settings(dir, profile, profile.is_strict())? else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    file.take(MAX_SETTINGS_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(EngineError::from)?;
    if bytes.len() > MAX_SETTINGS_BYTES || (bytes.is_empty() && reject_empty) {
        return Err(EngineError::ConfigCorrupt.into());
    }
    if bytes.is_empty() {
        return Ok(None);
    }
    let mut value = Value::Object(parse_settings(&bytes).map_err(|_| EngineError::ConfigCorrupt)?);
    convert_incoming(&mut value, Style::Tr5);
    match value {
        Value::Object(settings) => Ok(Some(settings)),
        _ => Err(EngineError::ConfigCorrupt.into()),
    }
}

pub(crate) fn open_settings(dir: &Path, p: PrivacyProfile, no_follow: bool) -> Res<Option<File>> {
    let path = dir.join("settings.json");
    let mut flags = OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC;
    if no_follow {
        flags |= OFlag::O_NOFOLLOW;
    }
    let file = match open(&path, flags, Mode::empty()) {
        Ok(fd) => File::from(fd),
        Err(nix::errno::Errno::ENOENT) => return Ok(None),
        Err(nix::errno::Errno::ELOOP) if no_follow => {
            return Err(EngineError::PathEscape(path).into());
        }
        Err(error) => return Err(EngineError::from(io::Error::from(error)).into()),
    };
    let meta = file.metadata().map_err(EngineError::from)?;
    if !meta.is_file() || (p.is_strict() && meta.nlink() > 1) {
        return Err(EngineError::PathEscape(path).into());
    }
    Ok(Some(file))
}

pub(crate) fn apply_overrides(
    settings: &mut Map<String, Value>,
    env: &EnvMode,
    rng: &mut RngMode,
) -> Result<(), DaemonError> {
    for warning in apply_overrides_with_warnings(settings, env, rng)? {
        log::warn!("{warning}");
    }
    Ok(())
}

fn apply_overrides_with_warnings(
    settings: &mut Map<String, Value>,
    env: &EnvMode,
    rng: &mut RngMode,
) -> Result<Vec<String>, DaemonError> {
    let previous_password = settings.get("rpc_password").cloned();
    let warnings = apply_env_mode(settings, env)?;
    apply_rpc_environment(settings, previous_password.as_ref(), env, rng)?;
    Ok(warnings)
}

/// Side-effect-free merged settings shared by the daemon and probes (no salting or writes).
pub(crate) fn merged_settings_readonly(
    cli: &Cli,
    env: &EnvMode,
    profile: PrivacyProfile,
    mut file: Map<String, Value>,
) -> Res<(Map<String, Value>, Vec<String>)> {
    let mut warnings = apply_env_mode(&mut file, env)?;
    let has_cred = |name| -> Res<bool> {
        Ok(env
            .var_os(name)
            .filter(|v| !v.is_empty())
            .map(|v| {
                v.into_string()
                    .map_err(|_| crate::cli::CliError::Invalid(name))
            })
            .transpose()?
            .is_some())
    };
    match (
        has_cred("TRANSMISSION_RPC_USERNAME")?,
        has_cred("TRANSMISSION_RPC_PASSWORD")?,
    ) {
        (true, true) => {
            file.insert("rpc_authentication_required".into(), true.into());
        }
        (false, false) => {}
        _ => {
            return Err(crate::cli::CliError::Message(
                "set both TRANSMISSION_RPC_USERNAME and TRANSMISSION_RPC_PASSWORD".into(),
            )
            .into());
        }
    }
    let (settings, merge_warnings) = merge_profile_settings(cli, env, profile, file)?;
    warnings.extend(merge_warnings);
    Ok((settings, warnings))
}

fn merge_profile_settings(
    cli: &Cli,
    env: &EnvMode,
    profile: PrivacyProfile,
    mut file: Map<String, Value>,
) -> Res<(Map<String, Value>, Vec<String>)> {
    if profile.is_strict() {
        for (key, value) in [
            ("rpc_bind_address", Value::from("127.0.0.1")),
            ("dht_enabled", Value::Bool(profile.allows_unbound_dht())),
            ("lpd_enabled", Value::Bool(false)),
            ("port_forwarding_enabled", Value::Bool(false)),
        ] {
            file.entry(key).or_insert(value);
        }
    }
    let download = default_download_dir(env);
    let download = if profile.is_strict() {
        std::path::absolute(download).map_err(EngineError::from)?
    } else {
        download
    };
    let (mut settings, warnings) = cli.merged_settings(file, [], &download)?;
    if profile.is_strict() {
        settings.insert("blocklist_url".into(), "".into());
    }
    Ok((settings, warnings))
}

fn assemble(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
    profile: PrivacyProfile,
    file: Map<String, Value>,
    rng: &mut RngMode,
) -> Result<LoadedConfig, DaemonError> {
    let (mut settings, mut warnings) = merge_profile_settings(cli, env, profile, file)?;
    crate::peer_port_file::apply_startup(env, &mut settings, &mut warnings);
    salt_password(&mut settings, rng)?;

    let rpc = RpcSettings::from_settings(&settings, profile)?;
    check_rpc_bind(profile, &rpc)?;
    let roots = storage_roots(directory, &settings, env, profile)?;
    let hook_root = env
        .var_os("TR_TORRENT_HOOK_ROOT")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .map(validate_hook_root)
        .transpose()?;
    let allow_scripts =
        cli.effective_scripts(profile) && (!profile.is_strict() || hook_root.is_some());
    let allowed_redirect_origins = env
        .var("TR_ALLOWED_REDIRECT_ORIGINS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| {
            let s = s.trim();
            (!s.is_empty()).then(|| s.to_owned())
        })
        .collect();
    let secret_mode = ["rpc_password", "proxy_url"].into_iter().any(|k| {
        settings
            .get(k)
            .and_then(Value::as_str)
            .is_some_and(|v| !v.is_empty())
    });
    let engine = EngineConfig {
        raw_settings: Value::Object(settings),
        config_dir: directory.into(),
        profile,
        roots,
        allow_scripts,
        hook_root,
        allow_private_fetch: cli.effective_private_fetch(profile),
        allow_any_fetch_target: cli.allow_any_fetch_target,
        allowed_redirect_origins,
    };
    Ok(LoadedConfig {
        engine,
        rpc,
        secret_mode,
        warnings,
    })
}

fn storage_roots(
    directory: &Path,
    settings: &Map<String, Value>,
    env: &EnvMode,
    profile: PrivacyProfile,
) -> Result<StorageRoots, EngineError> {
    if !profile.is_strict() {
        return Ok(StorageRoots::default());
    }
    let path = |key: &str| {
        settings
            .get(key)
            .and_then(Value::as_str)
            .filter(|path| !path.is_empty())
            .map(Path::new)
    };
    let download = path("download_dir").ok_or_else(|| EngineError::PathEscape(PathBuf::new()))?;
    let directory = std::path::absolute(directory)?;
    StorageRoots::new(download, path("incomplete_dir"), path("watch_dir"), env)?
        .with_config_dir(&directory)
}

fn validate_hook_root(root: PathBuf) -> Result<PathBuf, EngineError> {
    let canonical = fs::canonicalize(&root)?;
    canonical
        .is_dir()
        .then_some(canonical)
        .ok_or(EngineError::PathEscape(root))
}

#[cfg(test)]
fn is_wildcard_entry(entry: &str) -> bool {
    Whitelist::parse(entry).has_wildcard()
}

pub(crate) fn check_rpc_bind(
    profile: PrivacyProfile,
    rpc: &RpcSettings,
) -> Result<(), EngineError> {
    let RpcBind::Tcp(addr) = rpc.bind else {
        return Ok(());
    };
    if profile.is_strict() && rpc.enabled && !addr.ip().to_canonical().is_loopback() {
        let wl = Whitelist::parse(&rpc.whitelist);
        let restricted = rpc.whitelist_enabled && !wl.is_empty() && !wl.has_wildcard();
        let creds =
            rpc.authentication_required && !rpc.username.is_empty() && !rpc.password.is_empty();
        if !creds && !restricted {
            let msg = "non-loopback RPC bind requires authentication or a restricted IP whitelist";
            return Err(EngineError::PrivacyBlocked(msg.into()));
        }
    }
    Ok(())
}
