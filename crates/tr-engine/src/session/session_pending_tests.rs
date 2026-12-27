//! Pending-handshake deduplication.

use super::*;

#[tokio::test(start_paused = true)]
async fn pending_handshakes_blocks_concurrent_redial_of_blackholed_target() -> TestResult {
    use crate::session::listeners::{HANDSHAKE_TIMEOUT, PendingHandshakes};
    use tokio::time::{Duration, Instant, advance};

    let mut pending = PendingHandshakes::<()>::default();
    let hash = InfoHash([0xab; 20]);
    let other_hash = InfoHash([0xcd; 20]);
    let addr: SocketAddr = "198.51.100.7:6881".parse()?;
    let expires = Instant::now() + HANDSHAKE_TIMEOUT;
    assert!(pending.try_start_outbound((hash, addr), expires, std::future::pending())?);
    assert!(pending.has_outbound(&(hash, addr)));
    for _ in 0..5 {
        advance(Duration::from_secs(5)).await;
        let next_exp = Instant::now() + HANDSHAKE_TIMEOUT;
        assert!(!pending.try_start_outbound((hash, addr), next_exp, std::future::pending())?);
    }
    // A distinct torrent sharing the same seeder IP is still allowed to dial concurrently.
    let other_exp = Instant::now() + HANDSHAKE_TIMEOUT;
    let err_fut = std::future::ready(Err(crate::error::EngineError::Io(std::io::Error::new(
        std::io::ErrorKind::ConnectionRefused,
        "refused",
    ))));
    assert!(pending.try_start_outbound((other_hash, addr), other_exp, err_fut)?);
    let refused = pending.join_next().await.ok_or("missing refusal")??;
    assert!(refused.is_err());
    assert_eq!(pending.take_failed(), vec![((other_hash, addr), false)]);
    let res = pending.join_next().await.ok_or("missing timeout")??;
    assert!(res.is_err());
    assert!(!pending.has_outbound(&(hash, addr)));
    assert_eq!(pending.take_failed(), vec![((hash, addr), true)]);
    pending.shutdown().await;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn pending_handshakes_tracks_ip_and_dedups_same_torrent_ip_across_ports() -> TestResult {
    use crate::session::listeners::{HANDSHAKE_TIMEOUT, PendingHandshakes};
    use tokio::time::Instant;

    let mut pending = PendingHandshakes::<()>::default();
    let hash = InfoHash([0x12; 20]);
    let other_hash = InfoHash([0x34; 20]);
    let addr1: SocketAddr = "198.51.100.10:6881".parse()?;
    let addr2: SocketAddr = "198.51.100.10:51413".parse()?;
    let exp = Instant::now() + HANDSHAKE_TIMEOUT;

    assert!(!pending.has_pending_ip(addr1.ip()));
    assert!(pending.try_start_outbound((hash, addr1), exp, std::future::pending())?);
    assert!(pending.has_pending_ip(addr1.ip()));
    // Same torrent + same IP on a different port is rejected by can_start_outbound.
    assert!(!pending.try_start_outbound((hash, addr2), exp, std::future::pending())?);
    // Distinct torrent on the same IP is still permitted.
    assert!(pending.try_start_outbound((other_hash, addr2), exp, std::future::pending())?);
    pending.shutdown().await;
    assert!(!pending.has_pending_ip(addr1.ip()));
    Ok(())
}
