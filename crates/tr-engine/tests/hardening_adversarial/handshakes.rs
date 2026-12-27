use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use tokio::time::Instant;
use tr_engine::session::listeners::{
    HANDSHAKE_TIMEOUT, PENDING_HANDSHAKE_CAPACITY, PENDING_PER_IP, PendingHandshakes,
};

use super::TestResult;

const PER_DIRECTION: usize = PENDING_HANDSHAKE_CAPACITY / 2;

fn ip(a: u8, b: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(10, 0, a, b))
}

#[tokio::test(start_paused = true)]
async fn directions_are_partitioned_and_slots_release_on_completion() -> TestResult {
    let mut pending = PendingHandshakes::<()>::default();
    let expires = Instant::now() + HANDSHAKE_TIMEOUT;
    for i in 0..PER_DIRECTION {
        let (a, b) = (u8::try_from(i)?, 1);
        assert!(pending.try_start_peer(ip(a, b), true, expires, std::future::pending())?);
    }
    assert!(pending.is_full_for(true));
    assert!(
        !pending.is_full_for(false),
        "inbound flood must not starve outbound"
    );
    assert!(!pending.try_start_peer(ip(200, 1), true, expires, std::future::pending())?);
    for i in 0..PER_DIRECTION {
        let (a, b) = (u8::try_from(i)?, 2);
        assert!(pending.try_start_peer(ip(a, b), false, expires, std::future::pending())?);
    }
    assert!(pending.is_full_for(true) && pending.is_full_for(false));
    assert!(!pending.try_start_peer(ip(201, 1), false, expires, std::future::pending())?);
    // Every pending handshake times out and releases its slot.
    for _ in 0..PENDING_HANDSHAKE_CAPACITY {
        let joined = pending.join_next().await.ok_or("missing handshake")?;
        assert!(joined?.is_err());
    }
    assert!(!pending.is_full_for(true) && !pending.is_full_for(false));
    let later = Instant::now() + HANDSHAKE_TIMEOUT;
    assert!(pending.try_start_peer(ip(200, 1), true, later, std::future::ready(Ok(())))?);
    pending.shutdown().await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn per_ip_cap_is_enforced_and_released_when_tasks_drop() -> TestResult {
    let mut pending = PendingHandshakes::<()>::default();
    let expires = Instant::now() + HANDSHAKE_TIMEOUT;
    let greedy = ip(9, 9);
    for i in 0..PENDING_PER_IP {
        let inbound = i % 2 == 0;
        assert!(pending.try_start_peer(greedy, inbound, expires, std::future::pending())?);
    }
    assert_eq!(PENDING_PER_IP, 16);
    for inbound in [true, false] {
        assert!(!pending.try_start_peer(greedy, inbound, expires, std::future::pending())?);
    }
    // Other IPs are unaffected.
    assert!(pending.try_start_peer(ip(9, 10), true, expires, std::future::pending())?);
    pending.shutdown().await;
    // Dropping the tasks released every slot, including the per-IP one.
    for _ in 0..PENDING_PER_IP {
        assert!(pending.try_start_peer(greedy, true, expires, std::future::pending())?);
    }
    assert!(!pending.try_start_peer(greedy, true, expires, std::future::pending())?);
    pending.shutdown().await;
    tokio::time::advance(Duration::from_secs(1)).await;
    Ok(())
}
