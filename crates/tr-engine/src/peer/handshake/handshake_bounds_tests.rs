use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tr_codec::CodecError;
use tr_codec::wire::handshake_frame::{
    EncryptionMode, crypto_provide, encode_bt_handshake, encode_mse_step3_payload,
    encode_mse_step4_payload, req3_xor_hash,
};
use tr_codec::wire::{BT_HANDSHAKE_LEN, CRYPTO_PROVIDE_RC4};

use super::{
    MockMediator, TestResult, attempt, mse_owned, peer, rc4_pair, req1_secret, scan_until, torrent,
};
use crate::peer::handshake::HandshakeError;
use crate::peer::handshake::mse::{
    DH_POOL_MAX_SIZE, DhKeyPair, DhPool, MSE_CRYPTO_CACHE_CAP, MSE_CRYPTO_TTL_SEC, MseCryptoCache,
    MseIo, RetryPlan, is_connect_level_error, plan_reconnect,
};
use crate::peer::{PeerDirection, TransportKind};
use crate::seams::RngMode;

#[tokio::test]
async fn resync_512_bounds_ub_101_102_and_dh_pool_recycle() -> TestResult {
    // UB-handshake-101/102: 65_536 bytes after 96B DH key must NOT wrap u16 to 0; must reject > 512!
    let (mut s_a, _s_b) = duplex(64);
    let mut have_read = false;
    let mut rx_big = MseIo::new(&mut s_a, vec![0xaa; 96 + 65_536], &mut have_read);
    let err = rx_big
        .read_pub_and_pad(EncryptionMode::EncryptionRequired)
        .await;
    assert!(matches!(
        err,
        Err(HandshakeError::Codec(CodecError::TooLarge { max: 512 }))
    ));

    let p = peer(51416)?;
    let t_a = torrent(30, 0x55, b"-TR4140-aaaaaaaaaaaa", false);
    let t_b = torrent(30, 0x55, b"-TR4140-bbbbbbbbbbbb", false);
    let (m_a, m_b) = (
        MockMediator::with_torrent(t_a, true, false),
        MockMediator::with_torrent(t_b, true, false),
    );
    let (mut rng_a, mut rng_b) = (RngMode::Seeded(11), RngMode::Seeded(22));
    let out_att = attempt(
        p,
        TransportKind::Tcp,
        PeerDirection::Outbound,
        Some(t_a.info_hash),
    );
    let in_att = attempt(p, TransportKind::Tcp, PeerDirection::Inbound, None);

    for (pad_len, want_ok) in [(512usize, true), (513usize, false)] {
        let mut pool = DhPool::default();
        let dh_a = DhKeyPair::generate(&mut rng_a)?;
        let (mut s_a, s_b) = duplex(4096);
        let (ra, rb) = tokio::join!(
            async {
                s_a.write_all(&dh_a.public_key).await?;
                s_a.flush().await?;
                let mut yb = [0u8; 96];
                s_a.read_exact(&mut yb).await?;
                let (secret, r1) = req1_secret(&dh_a, &yb)?;
                s_a.write_all(&vec![0x5a; pad_len]).await?;
                s_a.write_all(&r1).await?;
                s_a.write_all(&req3_xor_hash(&secret, &t_a.info_hash))
                    .await?;
                let (mut enc, mut dec) = rc4_pair(&secret, &t_a.info_hash)?;
                let mut p3 = Vec::new();
                let bt = encode_bt_handshake(Default::default(), &t_a.info_hash, &t_a.peer_id);
                encode_mse_step3_payload(
                    crypto_provide(EncryptionMode::EncryptionRequired),
                    &[],
                    &bt,
                    &mut p3,
                )?;
                enc.apply(&mut p3);
                s_a.write_all(&p3).await?;
                s_a.flush().await?;
                if want_ok {
                    let mut s4 = [0u8; 14];
                    s_a.read_exact(&mut s4).await?;
                    dec.apply(&mut s4);
                    let mut pbt = [0u8; BT_HANDSHAKE_LEN];
                    s_a.read_exact(&mut pbt).await?;
                }
                Ok::<_, HandshakeError>(())
            },
            mse_owned(
                s_b,
                in_att,
                EncryptionMode::EncryptionRequired,
                &m_b,
                &mut pool,
                &mut rng_b
            )
        );
        if want_ok {
            ra?;
            rb?;
        } else {
            assert!(matches!(
                rb,
                Err(HandshakeError::Codec(CodecError::TooLarge { max: 512 }))
            ));
        }

        let mut pool2 = DhPool::default();
        let dh_b = DhKeyPair::generate(&mut rng_b)?;
        let (s_a, mut s_b) = duplex(4096);
        let (ra, _) = tokio::join!(
            mse_owned(
                s_a,
                out_att,
                EncryptionMode::EncryptionRequired,
                &m_a,
                &mut pool2,
                &mut rng_a
            ),
            async {
                let mut ya = [0u8; 96];
                s_b.read_exact(&mut ya).await?;
                s_b.write_all(&dh_b.public_key).await?;
                s_b.flush().await?;
                let (secret, r1) = req1_secret(&dh_b, &ya)?;
                scan_until(&mut s_b, &r1).await?;
                let mut rest = [0u8; 20 + 14 + 2 + BT_HANDSHAKE_LEN];
                s_b.read_exact(&mut rest).await?;
                let (_, mut enc) = rc4_pair(&secret, &t_b.info_hash)?;
                s_b.write_all(&vec![0x7c; pad_len]).await?;
                let mut s4 = Vec::new();
                encode_mse_step4_payload(CRYPTO_PROVIDE_RC4, &[], &mut s4)?;
                enc.apply(&mut s4);
                s_b.write_all(&s4).await?;
                if want_ok {
                    let mut bt =
                        encode_bt_handshake(Default::default(), &t_b.info_hash, &t_b.peer_id);
                    enc.apply(&mut bt);
                    s_b.write_all(&bt).await?;
                }
                Ok::<_, HandshakeError>(())
            }
        );
        if want_ok {
            ra?;
        } else {
            assert!(matches!(
                ra,
                Err(HandshakeError::Codec(CodecError::TooLarge { max: 512 }))
            ));
        }
    }

    let mut pool = DhPool::default();
    let sample = DhKeyPair::generate(&mut rng_a)?;
    pool.maybe_recycle_dh(sample.clone(), true);
    assert!(pool.is_empty());
    for _ in 0..40 {
        pool.maybe_recycle_dh(sample.clone(), false);
    }
    assert_eq!(pool.len(), DH_POOL_MAX_SIZE);
    Ok(())
}

#[test]
fn utp_failed_timeout_only_and_reconnect_plans() -> TestResult {
    let p = peer(51417)?;
    let t = torrent(40, 0x66, b"-TR4140-aaaaaaaaaaaa", false);
    let mut m = MockMediator::with_torrent(t, true, false);
    let utp_out = attempt(
        p,
        TransportKind::Utp,
        PeerDirection::Outbound,
        Some(t.info_hash),
    );
    let reset = HandshakeError::Io(io::Error::from(io::ErrorKind::ConnectionReset));
    let refused = HandshakeError::Io(io::Error::from(io::ErrorKind::ConnectionRefused));
    let timed = HandshakeError::Io(io::Error::from(io::ErrorKind::TimedOut));
    assert_eq!(
        plan_reconnect(
            utp_out,
            EncryptionMode::EncryptionPreferred,
            false,
            &reset,
            &mut m
        ),
        Some(RetryPlan::RetryMse {
            transport: TransportKind::Tcp
        })
    );
    assert_eq!(
        plan_reconnect(
            utp_out,
            EncryptionMode::EncryptionPreferred,
            false,
            &refused,
            &mut m
        ),
        Some(RetryPlan::RetryMse {
            transport: TransportKind::Tcp
        })
    );
    assert!(m.utp_failed.is_empty());
    assert_eq!(
        plan_reconnect(
            utp_out,
            EncryptionMode::ClearPreferred,
            true,
            &timed,
            &mut m
        ),
        Some(RetryPlan::RetryPlain {
            transport: TransportKind::Tcp
        })
    );
    assert_eq!(m.utp_failed, vec![(t.info_hash, p)]);
    utp_out.report_failure(&mut m, &HandshakeError::Timeout);
    assert_eq!(m.utp_failed.len(), 2);
    let tcp_out = attempt(
        p,
        TransportKind::Tcp,
        PeerDirection::Outbound,
        Some(t.info_hash),
    );
    let eof = HandshakeError::Io(io::Error::from(io::ErrorKind::UnexpectedEof));
    let codec = HandshakeError::Codec(CodecError::Invalid("bad mse".into()));
    let io_other = HandshakeError::Io(io::Error::other("other"));
    for err in [&eof, &codec, &io_other] {
        assert!(!is_connect_level_error(err));
        assert_eq!(
            plan_reconnect(
                tcp_out,
                EncryptionMode::EncryptionPreferred,
                false,
                err,
                &mut m
            ),
            Some(RetryPlan::RetryPlain {
                transport: TransportKind::Tcp
            })
        );
    }

    let connect_kinds = [
        io::ErrorKind::ConnectionRefused,
        io::ErrorKind::ConnectionReset,
        io::ErrorKind::ConnectionAborted,
        io::ErrorKind::NotConnected,
        io::ErrorKind::AddrNotAvailable,
        io::ErrorKind::NetworkUnreachable,
        io::ErrorKind::HostUnreachable,
        io::ErrorKind::TimedOut,
    ];
    for kind in connect_kinds {
        let err = HandshakeError::Io(io::Error::from(kind));
        assert!(
            is_connect_level_error(&err),
            "expected connect-level: {kind:?}"
        );
        assert_eq!(
            plan_reconnect(
                tcp_out,
                EncryptionMode::EncryptionPreferred,
                false,
                &err,
                &mut m
            ),
            None,
            "expected no plain retry on {kind:?}"
        );
    }
    assert!(is_connect_level_error(&HandshakeError::Timeout));
    assert_eq!(
        plan_reconnect(
            tcp_out,
            EncryptionMode::EncryptionPreferred,
            false,
            &HandshakeError::Timeout,
            &mut m
        ),
        None
    );

    assert_eq!(
        plan_reconnect(
            tcp_out,
            EncryptionMode::EncryptionPreferred,
            true,
            &eof,
            &mut m
        ),
        None
    );
    assert_eq!(
        plan_reconnect(tcp_out, EncryptionMode::ClearPreferred, true, &eof, &mut m),
        None
    );
    assert_eq!(
        plan_reconnect(tcp_out, EncryptionMode::ClearPreferred, false, &eof, &mut m),
        None
    );
    assert_eq!(
        plan_reconnect(
            tcp_out,
            EncryptionMode::EncryptionRequired,
            false,
            &eof,
            &mut m
        ),
        None
    );
    assert_eq!(
        plan_reconnect(
            tcp_out,
            EncryptionMode::EncryptionRequired,
            true,
            &eof,
            &mut m
        ),
        None
    );
    Ok(())
}

#[test]
fn mse_crypto_cache_ttl_expiration_and_capacity() {
    let mut cache = MseCryptoCache::default();
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 6881);
    assert_eq!(cache.prefers_plain(addr, 1_000), None);
    assert!(cache.is_empty());

    cache.record_outcome(addr, true, 1_000);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.prefers_plain(addr, 1_000), Some(true));
    assert_eq!(
        cache.prefers_plain(addr, 1_000 + MSE_CRYPTO_TTL_SEC - 1),
        Some(true)
    );
    assert_eq!(cache.prefers_plain(addr, 1_000 + MSE_CRYPTO_TTL_SEC), None);

    // Overwriting refreshes TTL and flips preference.
    cache.record_outcome(addr, false, 2_000);
    assert_eq!(
        cache.prefers_plain(addr, 1_000 + MSE_CRYPTO_TTL_SEC),
        Some(false)
    );
    cache.clear_expired(2_000 + MSE_CRYPTO_TTL_SEC - 1);
    assert_eq!(cache.len(), 1);
    cache.clear_expired(2_000 + MSE_CRYPTO_TTL_SEC);
    assert!(cache.is_empty());

    for i in 0..MSE_CRYPTO_CACHE_CAP {
        let port = u16::try_from(10_000 + (i % 50_000)).unwrap_or(10_000);
        let oct2 = u8::try_from((i >> 8) & 0xff).unwrap_or(0);
        let oct3 = u8::try_from(i & 0xff).unwrap_or(0);
        let a = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, oct2, oct3, 1)), port);
        cache.record_outcome(a, i % 2 == 0, 5_000 + i as i64);
    }
    assert_eq!(cache.len(), MSE_CRYPTO_CACHE_CAP);
    let extra = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 250, 250, 2)), 51413);
    cache.record_outcome(extra, true, 5_000 + MSE_CRYPTO_CACHE_CAP as i64);
    assert_eq!(cache.len(), MSE_CRYPTO_CACHE_CAP);
    assert_eq!(
        cache.prefers_plain(extra, 5_000 + MSE_CRYPTO_CACHE_CAP as i64),
        Some(true)
    );
}
