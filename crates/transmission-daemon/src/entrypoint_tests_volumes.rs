//! Volume writability: the actionable 99:100 error and which image volumes are checked.

use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::PathBuf;
use std::time::SystemTime;

use serde_json::json;
use tr_engine::{EnvMode, RngMode};

use crate::DaemonError;
use crate::cli::Cli;
use crate::entrypoint::{check_writable, prepare_config, used_volumes};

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
            .join(format!("tr-volume-{}-{label}-{nanos}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for ConfigDir {
    fn drop(&mut self) {
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn unwritable_volume_names_path_owner_and_unraid_fix() -> TestResult {
    if nix::unistd::getuid().is_root() {
        return Ok(()); // root bypasses mode bits, so the dir would be writable
    }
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
    if nix::unistd::getuid().is_root() {
        return Ok(()); // root bypasses mode bits, so the dir would be writable
    }
    let directory = ConfigDir::new("ro-config")?;
    fs::set_permissions(&directory.0, fs::Permissions::from_mode(0o555))?;
    let env = EnvMode::Fixed(Default::default());
    let result = prepare_config(
        &directory.0,
        &Cli::default(),
        &env,
        &mut RngMode::Seeded(19),
    );
    fs::set_permissions(&directory.0, fs::Permissions::from_mode(0o755))?;
    assert!(matches!(result, Err(DaemonError::DirUnwritable { .. })));
    Ok(())
}

#[test]
fn only_volumes_the_settings_write_to_are_checked() {
    let seeded = json!({
        "download_dir": "/downloads/complete", "incomplete_dir": "/downloads/incomplete",
        "incomplete_dir_enabled": true, "watch_dir": "/watch", "watch_dir_enabled": true
    });
    assert_eq!(used_volumes(&seeded), ["/downloads", "/watch"]);
    let custom = json!({
        "download_dir": "/data", "incomplete_dir": "/downloads/incomplete",
        "incomplete_dir_enabled": false, "watch_dir": "/watch", "watch_dir_enabled": false
    });
    assert!(used_volumes(&custom).is_empty());
    let incomplete_only = json!({
        "download_dir": "/data", "incomplete_dir": "/downloads/incomplete",
        "incomplete_dir_enabled": true, "watch_dir": "/watchers", "watch_dir_enabled": true
    });
    assert_eq!(used_volumes(&incomplete_only), ["/downloads"]);
}
