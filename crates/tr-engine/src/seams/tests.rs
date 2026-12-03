use std::process::Command;
use std::time::{Duration, Instant};

use super::DnsHandle;
use super::hooks::wait_or_kill;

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
