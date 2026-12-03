use std::process::Command;
use std::time::Duration;

use super::submit_dns;
use crate::seams::DnsHandle;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn clonable_dns_handle_serves_concurrent_lookups() -> TestResult {
    let handle = DnsHandle::new(2, 8);
    let other = handle.clone();
    let slow = submit_dns(&handle, || {
        std::thread::sleep(Duration::from_millis(50));
        1
    })?;
    let fast = submit_dns(&other, || 2)?;
    let script = submit_dns(&handle, || {
        Command::new("true").status().map(|s| s.success())
    })?;
    assert_eq!((slow.await?, fast.await?), (1, 2));
    assert!(script.await??);
    while handle.pending() > 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    Ok(())
}

#[tokio::test]
async fn full_queue_rejects_and_dropped_receiver_cancels() -> TestResult {
    let handle = DnsHandle::new(1, 2);
    let first = submit_dns(&handle, || std::thread::sleep(Duration::from_millis(100)))?;
    let second = submit_dns(&handle, || ())?;
    assert!(submit_dns(&handle, || ()).is_err());
    drop(second);
    first.await?;
    while handle.pending() > 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    Ok(())
}

#[tokio::test]
async fn disk_pool_wait_next_drains_queue_without_timer() -> TestResult {
    let mut pool = crate::spawner::DiskPool::new(16);
    let mut jobs = Vec::new();
    for i in 0..8u32 {
        jobs.push(pool.try_submit(crate::spawner::DiskJobKind::Read, move || i)?);
    }
    while pool.has_active() {
        pool.wait_next().await;
    }
    for (i, job) in jobs.into_iter().enumerate() {
        assert_eq!(job.await?, i as u32);
    }
    assert!(!pool.has_active());
    Ok(())
}
