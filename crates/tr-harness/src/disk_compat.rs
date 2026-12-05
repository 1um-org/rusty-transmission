//! Bidirectional disk-state interoperability through isolated daemon runs.

use std::path::Path;

use serde_json::{Value, json};
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::Target;

#[path = "disk_compat_compare.rs"]
mod compare;
#[path = "disk_compat_docker.rs"]
mod docker;
#[path = "disk_compat_fixtures.rs"]
mod fixtures;
#[path = "disk_compat_platform.rs"]
mod platform;
#[path = "disk_compat_pool.rs"]
mod pool;

use compare::{Snapshot, clone_state};
use docker::{Daemon, Rpc, Sandbox};
use fixtures::{cold, prepare};

const TARGETS: [Target; 2] = [Target::Reference, Target::Product];

pub fn run(env: &EnvMode) -> Result<(), HarnessError> {
    let failures = pool::run(
        &[("compat", false), ("strict", true)],
        |(profile, strict)| run_profile(env, profile, strict).map_err(|error| error.to_string()),
    );
    ensure(failures.is_empty(), failures.join("\n"))
}

fn run_profile(env: &EnvMode, profile: &str, strict: bool) -> Result<(), HarnessError> {
    let sandbox = Sandbox::start(profile, env)?;
    let stage = |label: &str| sandbox.root.join(format!("{profile}-{label}"));
    let prep = stage("prep");
    prepare(&prep)?;
    let mut failures = Vec::new();
    for writer in TARGETS {
        let source = stage(&format!("a-{}", tag(writer)));
        clone_state(&prep, &source)?;
        let a = boot(env, &sandbox, &source, writer, strict, true)?;
        let mut self_boot = None;
        for reader in TARGETS {
            let dest = stage(&format!("b-{}-by-{}", tag(writer), tag(reader)));
            clone_state(&source, &dest)?;
            let b = boot(env, &sandbox, &dest, reader, strict, false)?;
            let label = format!("{profile} B {}→{}", tag(writer), tag(reader));
            if writer != Target::Reference || reader != Target::Reference {
                failures.extend(a.compare(&b, &label).err());
            }
            if reader != writer {
                let dest_roundtrip = stage(&format!("c-{}-via-{}", tag(writer), tag(reader)));
                clone_state(&dest, &dest_roundtrip)?;
                let c = boot(env, &sandbox, &dest_roundtrip, writer, strict, false)?;
                let files = if writer == Target::Reference {
                    self_boot.as_ref().unwrap_or(&b)
                } else {
                    &b
                };
                let (w, r) = (tag(writer), tag(reader));
                let label = format!("{profile} C {w}→{r}→{w}");
                failures.extend(b.compare_split(files, &c, &label, false).err());
            } else {
                self_boot = Some(b);
            }
        }
    }
    for index in 1..=4 {
        let seed = stage(&format!("cold{index}-seed"));
        clone_state(&prep, &seed)?;
        cold(&seed, index)?;
        let left = stage(&format!("cold{index}-reference"));
        let right = stage(&format!("cold{index}-product"));
        clone_state(&seed, &left)?;
        clone_state(&seed, &right)?;
        let a = boot(env, &sandbox, &left, Target::Reference, strict, false)?;
        let b = boot(env, &sandbox, &right, Target::Product, strict, false)?;
        failures.extend(a.compare_cold(&b, &format!("{profile} cold{index}")).err());
    }
    let messages: Vec<_> = failures.iter().map(ToString::to_string).collect();
    ensure(messages.is_empty(), messages.join("\n"))
}

fn tag(target: Target) -> &'static str {
    match target {
        Target::Reference => "ref",
        Target::Product => "rust",
        Target::Port => "port",
    }
}

fn boot(
    env: &EnvMode,
    sandbox: &Sandbox,
    stage: &Path,
    target: Target,
    strict: bool,
    populate: bool,
) -> Result<Snapshot, HarnessError> {
    let daemon = Daemon::start(sandbox, stage, target, strict, env)?;
    let mut rpc = daemon
        .connect()
        .map_err(|error| failure(format!("{}: {error}", stage.display())))?;
    if populate {
        populate_state(&mut rpc)?;
    }
    compare::settle(&mut rpc)?;
    let views = [
        rpc.call("session_get", json!({"fields":["download_dir","speed_limit_down","start_added_torrents"]}))?,
        rpc.call("torrent_get", json!({"fields":["hash_string","name","status","labels","download_dir","is_private","group","have_valid","percent_done"]}))?,
        rpc.call("group_get", json!({}))?,
    ];
    daemon.stop()?;
    Snapshot::scan(stage, target, views)
}

fn populate_state(rpc: &mut Rpc) -> Result<(), HarnessError> {
    rpc.call(
        "session_set",
        json!({"speed_limit_down":71,"speed_limit_down_enabled":true}),
    )?;
    rpc.call(
        "group_set",
        json!({"name":"fixture","speed_limit_down":62,"speed_limit_down_enabled":true}),
    )?;
    for (index, name) in ["single", "multi", "private"].into_iter().enumerate() {
        let added = rpc.call(
            "torrent_add",
            json!({
                "filename":format!("/downloads/{name}.torrent"), "paused":true,
                "download_dir":"/downloads", "labels":[format!("label-{index}")], "peer_limit":12
            }),
        )?;
        let hash = added
            .pointer("/torrent_added/hash_string")
            .and_then(Value::as_str)
            .ok_or_else(|| failure(format!("missing added {name} torrent")))?;
        rpc.call(
            "torrent_set",
            json!({"ids":[hash],"group":"fixture","download_limit":32,"download_limited":true}),
        )?;
        rpc.call("queue_move_top", json!({"ids":[hash]}))?;
    }
    rpc.call("torrent_add", json!({
        "filename":"magnet:?xt=urn:btih:0123456789012345678901234567890123456789&dn=disk-magnet",
        "paused":true, "download_dir":"/downloads"
    }))?;
    Ok(())
}

fn ensure(ok: bool, message: impl std::fmt::Display) -> Result<(), HarnessError> {
    if ok { Ok(()) } else { Err(failure(message)) }
}

fn failure(message: impl std::fmt::Display) -> HarnessError {
    HarnessError::Argument(message.to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::{MetadataExt as _, symlink};
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    use tr_engine::disk::lock::write_settings_atomic_with_ebusy_sim;
    use tr_engine::{EngineError, PrivacyProfile, SettingsRecovery};
    use tr_engine::{acquire_config_lock_with_timeout, recover_settings_backup};

    use super::*;

    pub(super) struct TempDir(PathBuf);

    impl TempDir {
        pub(super) fn new(label: &str) -> Result<Self, HarnessError> {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(failure)?;
            let path = std::env::temp_dir().canonicalize()?.join(format!(
                "tr-disk-{label}-{}-{}",
                std::process::id(),
                stamp.as_nanos()
            ));
            fs::create_dir(&path)?;
            Ok(Self(path))
        }

        pub(super) fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn prepares_the_four_cold_configurations_without_docker() -> Result<(), HarnessError> {
        let temp = TempDir::new("prep")?;
        let original = temp.path().join("original");
        prepare(&original)?;
        for index in 1..=4 {
            let staged = temp.path().join(format!("cold{index}"));
            clone_state(&original, &staged)?;
            cold(&staged, index)?;
            assert!(staged.join("config/settings.json").is_file());
        }
        assert!(original.join("config/dht.dat").is_file());
        Ok(())
    }

    #[test]
    fn pins_linux_platforms_and_direct_entrypoint_without_docker() -> Result<(), HarnessError> {
        for (target, platform) in [
            (Target::Product, "linux/amd64"),
            (Target::Reference, "linux/arm64"),
            (Target::Port, "linux/arm64"),
        ] {
            let command = docker::command(
                target,
                &Default::default(),
                "1000:1000",
                platform,
                &EnvMode::Fixed(Default::default()),
            )?;
            let args: Vec<_> = command.get_args().filter_map(|arg| arg.to_str()).collect();
            assert!(args.windows(2).any(|pair| pair == ["--platform", platform]));
            assert!(
                args.windows(2)
                    .any(|pair| pair == ["--entrypoint", crate::oracle::DAEMON])
            );
            assert!(args.contains(&"--pull=never"));
        }
        Ok(())
    }

    #[test]
    fn settings_lock_pinned_recovery_and_strict_file_admission() -> Result<(), HarnessError> {
        let temp = TempDir::new("lock")?;
        let dir = temp.path();
        let profile = PrivacyProfile::VpnStrict;
        let acquire = || acquire_config_lock_with_timeout(dir, Duration::ZERO, Duration::ZERO);
        let lock = acquire().map_err(failure)?;
        assert!(matches!(acquire(), Err(EngineError::ConfigLockContended)));
        #[cfg(target_os = "linux")]
        compare::check_ofd(dir)?;
        let primary = dir.join("settings.json");
        let backup = dir.join("settings.json.bak");
        let good = br#"{"peer-port":48123}"#;
        fs::write(&primary, b"{}")?;
        let pinned = fs::metadata(&primary)?;
        for existing in [b"{}".as_slice(), b"{"] {
            fs::write(&primary, existing)?;
            write_settings_atomic_with_ebusy_sim(dir, &lock, profile, good, true)
                .map_err(failure)?;
        }
        assert_eq!(fs::metadata(&primary)?.ino(), pinned.ino());
        assert_eq!(fs::metadata(&primary)?.mode() & 0o777, 0o600);
        assert_eq!(fs::read(&primary)?, good);
        assert!(!backup.exists());
        fs::write(&backup, good)?;
        fs::write(&primary, b"{")?;
        assert_eq!(
            recover_settings_backup(dir, &lock, profile).map_err(failure)?,
            SettingsRecovery::RestoredFromBackup
        );
        assert_eq!(fs::metadata(&primary)?.ino(), pinned.ino());
        fs::write(&primary, b"{")?;
        fs::write(&backup, b"{")?;
        assert!(matches!(
            recover_settings_backup(dir, &lock, profile),
            Err(EngineError::ConfigCorrupt)
        ));
        fs::remove_file(backup)?;
        let peer = dir.join("alternate");
        fs::hard_link(&primary, &peer)?;
        assert!(matches!(
            recover_settings_backup(dir, &lock, profile),
            Err(EngineError::PathEscape(_))
        ));
        fs::remove_file(&primary)?;
        symlink(&peer, &primary)?;
        assert!(matches!(
            recover_settings_backup(dir, &lock, profile),
            Err(EngineError::PathEscape(_))
        ));
        drop(lock);
        acquire().map_err(failure)?;
        Ok(())
    }
}
