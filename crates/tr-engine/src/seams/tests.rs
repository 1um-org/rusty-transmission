use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

use super::hooks::wait_or_kill;
use super::{
    CLIENT_LTEP_NAME, DnsHandle, EnvMode, HookInvocation, HookMode, RngMode, StorageRoots,
    cached_urandom_fd, fill_from_slot,
};
use crate::error::EngineError;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn timed_out_script_is_killed_and_reaped() -> TestResult {
    let child = Command::new("sleep").arg("30").spawn()?;
    let started = Instant::now();
    let status = wait_or_kill(child, Duration::from_millis(100))?;
    assert!(!status.success());
    assert!(started.elapsed() < Duration::from_secs(10));
    Ok(())
}

#[test]
fn quick_script_exits_normally() -> TestResult {
    let child = Command::new("true").spawn()?;
    assert!(wait_or_kill(child, Duration::from_secs(10))?.success());
    Ok(())
}

#[test]
fn hook_exec_reports_spawn_and_nonzero_failures() -> TestResult {
    let vars = BTreeMap::new();
    let missing = HookInvocation::new(
        PathBuf::from("/nonexistent/tr-hook-missing"),
        &EnvMode::Fixed(BTreeMap::new()),
        &vars,
    );
    assert!(HookMode::Exec.run(missing).is_err());

    let failing = HookInvocation::new(PathBuf::from("false"), &EnvMode::Process, &vars);
    let status = HookMode::Exec.run(failing)?.ok_or("exec exit status")?;
    assert!(!status.success());

    let child = Command::new("false").spawn()?;
    assert!(!wait_or_kill(child, Duration::from_secs(10))?.success());
    Ok(())
}

#[test]
fn admit_rejects_when_queue_full() -> TestResult {
    let handle = DnsHandle::new(1, 2);
    let (a, b) = (handle.admit()?, handle.admit()?);
    assert!(handle.admit().is_err());
    assert_eq!(handle.pending(), 2);
    a.release();
    b.release();
    assert_eq!(handle.pending(), 0);
    Ok(())
}

#[test]
fn os_rng_reuses_single_urandom_fd() -> TestResult {
    let mut first = [0u8; 32];
    RngMode::Os.fill_bytes(&mut first)?;
    let fd = cached_urandom_fd().ok_or("cached urandom fd")?;

    let mut next = [0u8; 32];
    for _ in 0..32 {
        RngMode::Os.fill_bytes(&mut next)?;
        let _ = RngMode::Os.next_u64()?;
        assert_eq!(cached_urandom_fd(), Some(fd));
    }
    assert_ne!(first, next);

    RngMode::Os.fill_bytes(&mut [])?;
    assert_eq!(cached_urandom_fd(), Some(fd));
    Ok(())
}

#[test]
fn os_rng_drops_cached_handle_on_read_error() -> TestResult {
    let mut slot = Some(File::open("/dev/null")?);
    let mut buf = [0u8; 16];
    let err = fill_from_slot(&mut slot, &mut buf);
    assert!(err.is_err());
    assert!(slot.is_none());

    fill_from_slot(&mut slot, &mut buf)?;
    assert!(slot.is_some());
    Ok(())
}

#[test]
fn client_ltep_name_matches_transmission_version() {
    assert_eq!(CLIENT_LTEP_NAME, "Transmission 4.1.4");
}

#[test]
fn storage_roots_rejects_parent_of_config_dir() -> TestResult {
    struct Sandbox(PathBuf);
    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    let base = fs::canonicalize(std::env::temp_dir())?.join(format!(
        "tr-seams-privacy-{}-{:x}",
        std::process::id(),
        RngMode::Os.next_u64()?,
    ));
    fs::create_dir(&base)?;
    let sandbox = Sandbox(base);

    let download = sandbox.0.join("download");
    let nested = download.join("nested");
    let config = nested.join("config");
    let complete = download.join("complete");
    let sibling = download.join("nested-sibling");
    for dir in [&config, &complete, &sibling] {
        fs::create_dir_all(dir)?;
    }

    let env = EnvMode::Fixed(BTreeMap::new());
    let roots =
        StorageRoots::new(&download, Some(&complete), None, &env)?.with_config_dir(&config)?;

    for rejected in [
        download.clone(),
        nested.clone(),
        config.clone(),
        config.join("settings.json"),
        PathBuf::from("/"),
        PathBuf::from("/config"),
    ] {
        assert!(
            matches!(roots.validate(&rejected), Err(EngineError::PathEscape(_))),
            "expected rejection for {rejected:?}"
        );
    }

    let ok_complete = complete.join("ok.torrent");
    assert_eq!(roots.validate(&ok_complete)?.as_path(), ok_complete);
    let ok_sibling = sibling.join("ok.torrent");
    assert_eq!(roots.validate(&ok_sibling)?.as_path(), ok_sibling);
    assert_eq!(roots.validate(&sibling)?.root(), download);
    Ok(())
}
