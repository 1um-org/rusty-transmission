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
use crate::cli::{Cli, CliError, apply_environment, default_download_dir};
use crate::rpc::{RpcBind, RpcSettings};

#[path = "config_credentials.rs"]
mod credentials;

#[cfg(test)]
#[path = "config_wildcard_tests.rs"]
mod wildcard_tests;

use credentials::apply_rpc_environment;
pub(crate) use credentials::salt_password;

pub struct LoadedConfig {
    pub engine: EngineConfig,
    pub rpc: RpcSettings,
    pub secret_mode: bool,
    /// Settings-merge warnings; the caller logs them once the logger exists.
    pub warnings: Vec<String>,
}

pub fn config_load(
    directory: &Path,
    lock: &ConfigLock,
    cli: &Cli,
    env: &EnvMode,
) -> Result<LoadedConfig, DaemonError> {
    let (loaded, _) = config_load_with(
        directory,
        lock,
        cli,
        env,
        &mut RngMode::Os,
        |file, _, rng| {
            let mut settings = file.unwrap_or_default();
            apply_overrides(&mut settings, env, rng)?;
            Ok((settings, ()))
        },
    )?;
    Ok(loaded)
}

/// The entrypoint preserves its sparse on-disk settings while validating the same merged
/// configuration as the daemon. Both callers have already performed backup recovery.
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
    let loaded = assemble(directory, cli, env, profile, file, rng)?;
    Ok((loaded, persistence))
}

pub(crate) fn read_existing(
    directory: &Path,
    profile: PrivacyProfile,
) -> Result<Option<Map<String, Value>>, DaemonError> {
    let file = open_settings(directory, profile, profile.is_strict())?;
    let Some(mut file) = file else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(EngineError::from)?;
    if bytes.is_empty() {
        return Ok(None);
    }
    let mut value = Value::Object(parse_settings(&bytes).map_err(|_| EngineError::ConfigCorrupt)?);
    convert_incoming(&mut value, Style::Tr5);
    let Value::Object(settings) = value else {
        return Err(EngineError::ConfigCorrupt.into());
    };
    Ok(Some(settings))
}

pub(crate) fn open_settings(
    directory: &Path,
    profile: PrivacyProfile,
    no_follow: bool,
) -> Result<Option<File>, DaemonError> {
    let path = directory.join("settings.json");
    let flags = OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC;
    let flags = if no_follow {
        flags | OFlag::O_NOFOLLOW
    } else {
        flags
    };
    let file = match open(&path, flags, Mode::empty()) {
        Ok(fd) => File::from(fd),
        Err(nix::errno::Errno::ENOENT) => return Ok(None),
        Err(nix::errno::Errno::ELOOP) if no_follow => {
            return Err(EngineError::PathEscape(path).into());
        }
        Err(error) => return Err(EngineError::from(io::Error::from(error)).into()),
    };
    let meta = file.metadata().map_err(EngineError::from)?;
    if !meta.is_file() || (profile.is_strict() && meta.nlink() > 1) {
        return Err(EngineError::PathEscape(path).into());
    }
    Ok(Some(file))
}

pub(crate) fn apply_overrides(
    settings: &mut Map<String, Value>,
    env: &EnvMode,
    rng: &mut RngMode,
) -> Result<(), DaemonError> {
    let previous_password = settings.get("rpc_password").cloned();
    let vars = match env {
        EnvMode::Fixed(vars) => vars.clone(),
        EnvMode::Process => std::env::vars_os().collect(),
    };
    let mut overrides = Vec::new();
    for (key, value) in vars {
        let Some(key) = key.to_str() else { continue };
        if key.to_ascii_uppercase().starts_with("TR_SETTING_") {
            if !key.starts_with("TR_SETTING_") {
                log::warn!("Ignoring mixed-case setting environment name {key:?}");
                continue;
            }
            let value = value
                .into_string()
                .map_err(|_| CliError::Environment(key.into()))?;
            overrides.push((key.to_owned(), value));
        }
    }
    apply_environment(settings, overrides)?;
    apply_rpc_environment(settings, previous_password.as_ref(), env, rng)
}

fn assemble(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
    profile: PrivacyProfile,
    mut file: Map<String, Value>,
    rng: &mut RngMode,
) -> Result<LoadedConfig, DaemonError> {
    if profile.is_strict() {
        for (key, value) in [
            ("rpc_bind_address", Value::from("127.0.0.1")),
            ("dht_enabled", Value::Bool(false)),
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
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect();
    let secret_mode = ["rpc_password", "proxy_url"].into_iter().any(|key| {
        settings
            .get(key)
            .and_then(Value::as_str)
            .is_some_and(|value| !value.is_empty())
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

/// True for ACL entries that admit every address: `*`, `*.*`, `**`, `*:*`, `::ffff:*`, ...
fn is_wildcard_entry(entry: &str) -> bool {
    let lower = entry.to_ascii_lowercase();
    let rest = lower.strip_prefix("::ffff:").unwrap_or(&lower);
    !rest.is_empty() && rest.contains('*') && rest.chars().all(|c| matches!(c, '*' | '.' | ':'))
}

fn check_rpc_bind(profile: PrivacyProfile, rpc: &RpcSettings) -> Result<(), EngineError> {
    let RpcBind::Tcp(addr) = rpc.bind else {
        return Ok(());
    };
    let ip = addr.ip();
    let wildcard = ip.is_unspecified()
        || match ip {
            std::net::IpAddr::V6(v6) => v6.to_ipv4_mapped().is_some_and(|v4| v4.is_unspecified()),
            std::net::IpAddr::V4(_) => false,
        };
    if profile.is_strict() && rpc.enabled && wildcard {
        let mut entries = rpc.whitelist.split([',', ';']).map(str::trim);
        let restricted_acl = rpc.whitelist_enabled
            && entries.clone().any(|entry| !entry.is_empty())
            && !entries.any(is_wildcard_entry);
        let credentials =
            rpc.authentication_required && !rpc.username.is_empty() && !rpc.password.is_empty();
        if !credentials && !restricted_acl {
            return Err(EngineError::PrivacyBlocked(
                "wildcard RPC bind requires authentication or a restricted IP whitelist".into(),
            ));
        }
    }
    Ok(())
}
