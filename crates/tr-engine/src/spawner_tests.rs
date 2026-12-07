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
    let (started_tx, started_rx) = tokio::sync::oneshot::channel::<()>();
    let (gate_tx, gate_rx) = std::sync::mpsc::channel::<()>();
    let (ran_tx, mut ran_rx) = tokio::sync::mpsc::channel::<()>(1);
    let first = submit_dns(&handle, move || {
        let _ = started_tx.send(());
        let _ = gate_rx.recv();
    })?;
    started_rx.await?;
    let second = submit_dns(&handle, move || {
        let _ = ran_tx.try_send(());
    })?;
    assert!(submit_dns(&handle, || ()).is_err());
    drop(second);
    gate_tx.send(())?;
    first.await?;
    while handle.pending() > 0 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(
        ran_rx.recv().await.is_none(),
        "dropped receiver must cancel queued DNS job before execution"
    );
    Ok(())
}

#[tokio::test]
async fn blocking_pool_dropped_receiver_cancels_io_but_runs_durable_write() -> TestResult {
    let mut pool = crate::spawner::DnsProcPool::new(4);
    let (s1_tx, s1_rx) = tokio::sync::oneshot::channel::<()>();
    let (s2_tx, s2_rx) = tokio::sync::oneshot::channel::<()>();
    let (g1_tx, g1_rx) = std::sync::mpsc::channel::<()>();
    let (g2_tx, g2_rx) = std::sync::mpsc::channel::<()>();
    let (cancel_tx, mut cancel_rx) = tokio::sync::mpsc::channel::<()>(1);
    let (durable_tx, mut durable_rx) = tokio::sync::mpsc::channel::<()>(1);

    let j1 = pool.try_submit(move || {
        let _ = s1_tx.send(());
        let _ = g1_rx.recv();
    })?;
    let j2 = pool.try_submit(move || {
        let _ = s2_tx.send(());
        let _ = g2_rx.recv();
    })?;
    s1_rx.await?;
    s2_rx.await?;

    let cancelled = pool.try_submit_cancellable(move || {
        let _ = cancel_tx.try_send(());
    })?;
    let durable = pool.try_submit(move || {
        let _ = durable_tx.try_send(());
    })?;
    drop(cancelled);
    drop(durable);

    g1_tx.send(())?;
    g2_tx.send(())?;
    while pool.has_active() {
        pool.wait_next().await;
    }
    j1.await?;
    j2.await?;
    assert!(
        cancel_rx.recv().await.is_none(),
        "cancellable blocking job must not run after receiver drops"
    );
    assert_eq!(
        durable_rx.recv().await,
        Some(()),
        "durable blocking job must still run after receiver drops"
    );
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
