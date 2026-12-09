//! Container startup and exec passthrough.

use std::convert::Infallible;
use std::ffi::{CString, OsStr, OsString};
use std::io;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

use nix::unistd::{AccessFlags, access, execvp, getgid, getuid};
use serde_json::{Map, Value};
use tr_codec::compat::{Style, convert_outgoing};
use tr_codec::json::state_files::encode_settings;
use tr_engine::{
    EngineError, EnvMode, PrivacyProfile, RngMode, acquire_config_lock, recover_settings_backup,
    write_settings_atomic,
};

use crate::DaemonError;
use crate::cli::{Cli, CliError};
use crate::config_load::{apply_overrides, config_load_with, open_settings, salt_password};
use crate::rpc::{RpcBind, RpcSettings};

const CONFIG_DIR: &str = "/config";
const DOWNLOADS_DIR: &str = "/downloads";
const WATCH_DIR: &str = "/watch";
const DAEMON: &str = "transmission-daemon";

/// Prepare the container settings and replace this process with the requested command.
pub fn run(args: impl IntoIterator<Item = OsString>) -> Result<Infallible, DaemonError> {
    let args: Vec<_> = args.into_iter().collect();
    let directory = Path::new(CONFIG_DIR);
    let (command, daemon) = command_args(directory, args);
    let encoded: Vec<_> = command
        .iter()
        .map(|arg| CString::new(arg.as_bytes()).map_err(|_| CliError::Invalid("command argument")))
        .collect::<Result<_, _>>()?;
    let program = encoded.first().ok_or(CliError::Missing("command"))?;
    if daemon {
        let env = EnvMode::Process;
        let (uid, gid) = (getuid().as_raw(), getgid().as_raw());
        validate_ids(&env, uid, gid)?;
        let cli = Cli::parse(
            command
                .iter()
                .skip(1)
                .map(|arg| arg.to_str().ok_or(CliError::Invalid("daemon argument")))
                .collect::<Result<Vec<_>, _>>()?,
        )?;
        let settings = prepare_config(directory, &cli, &env, &mut RngMode::Os)?;
        for volume in used_volumes(&settings) {
            check_writable(Path::new(volume), uid, gid)?;
        }
        ensure_download_dirs(Path::new(DOWNLOADS_DIR));
    }

    execvp(program, &encoded).map_err(|error| CliError::Io(io::Error::from(error)).into())
}

pub(crate) fn command_args(directory: &Path, args: Vec<OsString>) -> (Vec<OsString>, bool) {
    if args
        .first()
        .is_some_and(|arg| !arg.as_bytes().starts_with(b"-"))
    {
        return (args, false);
    }
    let mut command: Vec<_> = [
        OsStr::new(DAEMON),
        OsStr::new("-f"),
        OsStr::new("-g"),
        directory.as_os_str(),
    ]
    .into_iter()
    .map(OsStr::to_os_string)
    .collect();
    command.extend(args);
    (command, true)
}

pub(crate) fn validate_ids(env: &EnvMode, uid: u32, gid: u32) -> Result<(), DaemonError> {
    let read_id = |name, current| {
        env.var_os(name)
            .filter(|value| !value.is_empty())
            .map_or(Ok(current), |value| {
                value
                    .to_str()
                    .and_then(|value| value.parse().ok())
                    .ok_or(CliError::Invalid(name))
            })
    };
    let expected_uid = read_id("PUID", uid)?;
    let expected_gid = read_id("PGID", gid)?;
    if (expected_uid, expected_gid) != (uid, gid) {
        return Err(DaemonError::UidGidMismatch {
            expected_uid,
            expected_gid,
            uid,
            gid,
        });
    }
    Ok(())
}

/// Fails with the path, its owner and the Unraid fix when a volume is not writable by this process.
pub fn check_writable(path: &Path, uid: u32, gid: u32) -> Result<(), DaemonError> {
    let found = match std::fs::metadata(path) {
        Ok(meta) if meta.is_dir() => {
            if access(path, AccessFlags::W_OK | AccessFlags::X_OK).is_ok() {
                return Ok(());
            }
            let mode = meta.mode() & 0o7777;
            format!("owned by {}:{}, mode {mode:o}", meta.uid(), meta.gid())
        }
        Ok(_) => "not a directory".into(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => "does not exist".into(),
        Err(error) => format!("cannot be inspected: {error}"),
    };
    Err(DaemonError::DirUnwritable {
        path: path.into(),
        uid,
        gid,
        found,
    })
}

/// The image volumes the merged settings write to: `/downloads` when the download or
/// active incomplete folder is under it, `/watch` when the watch folder is enabled there.
pub fn used_volumes(settings: &Value) -> Vec<&'static str> {
    let path = |key: &str| settings.get(key).and_then(Value::as_str).map(Path::new);
    let enabled = |key: &str| settings.get(key).and_then(Value::as_bool) == Some(true);
    let under = |key: &str, volume: &str| path(key).is_some_and(|dir| dir.starts_with(volume));
    let downloads = under("download_dir", DOWNLOADS_DIR)
        || (enabled("incomplete_dir_enabled") && under("incomplete_dir", DOWNLOADS_DIR));
    let watch = enabled("watch_dir_enabled") && under("watch_dir", WATCH_DIR);
    [(downloads, DOWNLOADS_DIR), (watch, WATCH_DIR)]
        .into_iter()
        .filter_map(|(used, volume)| used.then_some(volume))
        .collect()
}

pub(crate) fn prepare_config(
    directory: &Path,
    cli: &Cli,
    env: &EnvMode,
    rng: &mut RngMode,
) -> Result<Value, DaemonError> {
    check_writable(directory, getuid().as_raw(), getgid().as_raw())?;
    let lock = acquire_config_lock(directory)?;
    let profile = cli.profile(env)?;
    recover_settings_backup(directory, &lock, profile)?;
    let (loaded, (changed, persisted)) =
        config_load_with(directory, &lock, cli, env, rng, |existing, profile, rng| {
            let mut persisted = existing.clone().unwrap_or_else(|| seed(profile));
            apply_overrides(&mut persisted, env, rng)?;
            salt_password(&mut persisted, rng)?;
            let changed = existing.as_ref() != Some(&persisted);
            Ok((persisted.clone(), (changed, persisted)))
        })?;
    warn_unauthenticated_rpc(&loaded.rpc);
    let settings = loaded.engine.raw_settings;
    if !changed && enforce_mode(directory, profile)? {
        return Ok(settings);
    }
    let payload = encode_for_disk(persisted, env)?;
    write_settings_atomic(directory, &lock, profile, payload.as_bytes(), true)?;
    Ok(settings)
}

pub(crate) fn is_unauthenticated_wildcard(rpc: &RpcSettings) -> bool {
    let RpcBind::Tcp(addr) = rpc.bind else {
        return false;
    };
    rpc.enabled && !rpc.authentication_required && addr.ip().to_canonical().is_unspecified()
}

fn warn_unauthenticated_rpc(rpc: &RpcSettings) {
    if is_unauthenticated_wildcard(rpc)
        && let RpcBind::Tcp(addr) = rpc.bind
    {
        log::warn!(
            "WARNING: RPC is bound to {addr} with authentication disabled; \
             set RPC credentials or bind to 127.0.0.1"
        );
    }
}

pub(crate) fn ensure_download_dirs(base: &Path) {
    if !base.is_dir() || access(base, AccessFlags::W_OK | AccessFlags::X_OK).is_err() {
        return;
    }
    for sub in ["complete", "incomplete"] {
        let path = base.join(sub);
        if let Err(error) = std::fs::create_dir_all(&path) {
            log::warn!(
                "Could not create download directory {}: {error}",
                path.display()
            );
        }
    }
}

/// An unchanged read-only mount can remain active. A symlink with incorrect mode is
/// replaced by the atomic writer, which leaves the link target untouched.
pub(crate) fn enforce_mode(directory: &Path, profile: PrivacyProfile) -> Result<bool, DaemonError> {
    let file = match open_settings(directory, profile, true) {
        Ok(Some(file)) => file,
        Ok(None) => return Ok(false),
        Err(DaemonError::Engine(EngineError::PathEscape(_))) if !profile.is_strict() => {
            return Ok(false);
        }
        Err(error) => return Err(error),
    };
    if file.metadata().map_err(EngineError::from)?.mode() & 0o7777 == 0o600 {
        return Ok(true);
    }
    match file.set_permissions(std::fs::Permissions::from_mode(0o600)) {
        Ok(()) => Ok(true),
        Err(error) if error.raw_os_error() == Some(nix::errno::Errno::EROFS as i32) => Ok(true),
        Err(error) => Err(EngineError::from(error).into()),
    }
}

fn seed(profile: PrivacyProfile) -> Map<String, Value> {
    let bind = if profile.is_strict() {
        "127.0.0.1"
    } else {
        "0.0.0.0"
    };
    [
        ("rpc_bind_address", Value::from(bind)),
        ("rpc_whitelist_enabled", false.into()),
        ("rpc_host_whitelist_enabled", true.into()),
        ("download_dir", "/downloads/complete".into()),
        ("incomplete_dir", "/downloads/incomplete".into()),
        ("incomplete_dir_enabled", true.into()),
        ("watch_dir", "/watch".into()),
        ("watch_dir_enabled", true.into()),
        ("peer_port", 51413.into()),
        ("umask", "002".into()),
    ]
    .into_iter()
    .map(|(key, value)| (key.into(), value))
    .collect()
}

fn encode_for_disk(settings: Map<String, Value>, env: &EnvMode) -> Result<String, EngineError> {
    let style = if env.var("TR_SAVE_VERSION_FORMAT").as_deref() == Some("5") {
        Style::Tr5
    } else {
        Style::Tr4
    };
    let mut value = Value::Object(settings);
    convert_outgoing(&mut value, style);
    let Value::Object(settings) = value else {
        return Err(EngineError::ConfigCorrupt);
    };
    Ok(encode_settings(&settings)?)
}
