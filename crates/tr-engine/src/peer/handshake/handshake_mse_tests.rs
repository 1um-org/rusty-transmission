use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tr_codec::CodecError;
use tr_codec::wire::handshake_frame::{
    EncryptionMode, MSE_VC, encode_bt_handshake, encode_mse_step3_payload,
    encode_mse_step4_payload, req3_xor_hash,
};
use tr_codec::wire::{BT_HANDSHAKE_LEN, CRYPTO_PROVIDE_PLAINTEXT, CRYPTO_PROVIDE_RC4};

use super::{
    MockMediator, TestResult, attempt, mse_owned, peer, rc4_pair, req1_secret, scan_until, torrent,
};
use crate::peer::handshake::mse::{DhKeyPair, DhPool};
use crate::peer::handshake::{HandshakeCrypto, HandshakeError};
use crate::peer::{PeerDirection, TransportKind};
use crate::seams::RngMode;

#[tokio::test]
async fn mse_four_step_rc4_and_key_directionality() -> TestResult {
    let p = peer(51414)?;
    let t_a = torrent(10, 0x33, b"-TR4140-initiator111", false);
    let t_b = torrent(10, 0x33, b"-TR4140-responder222", false);
    let (m_a, m_b) = (
        MockMediator::with_torrent(t_a, true, true),
        MockMediator::with_torrent(t_b, true, false),
    );
    let (s_a, s_b) = duplex(4096);
    let (mut pool_a, mut pool_b) = (DhPool::default(), DhPool::default());
    let (mut rng_a, mut rng_b) = (RngMode::Seeded(7), RngMode::Seeded(99));
    let att_a = attempt(
        p,
        TransportKind::Tcp,
        PeerDirection::Outbound,
        Some(t_a.info_hash),
    );
    let att_b = attempt(p, TransportKind::Tcp, PeerDirection::Inbound, None);
    let mode = EncryptionMode::EncryptionRequired;

    let (res_a, res_b) = tokio::join!(
        mse_owned(s_a, att_a, mode, &m_a, &mut pool_a, &mut rng_a),
        mse_owned(s_b, att_b, mode, &m_b, &mut pool_b, &mut rng_b),
    );
    let (oa, ob) = (res_a?, res_b?);
    assert_eq!((oa.peer_id, ob.peer_id), (t_b.peer_id, t_a.peer_id));
    assert!(oa.flags.ltep && oa.flags.fext && !oa.flags.dht && ob.flags.dht);

    let (HandshakeCrypto::Rc4(mut ca), HandshakeCrypto::Rc4(mut cb)) = (oa.crypto, ob.crypto)
    else {
        return Err(CodecError::Invalid("expected RC4 ciphers".into()).into());
    };
    let mut msg = *b"hello-mse-wire";
    ca.write.apply(&mut msg);
    assert_ne!(&msg, b"hello-mse-wire");
    cb.read.apply(&mut msg);
    assert_eq!(&msg, b"hello-mse-wire");

    let mut reply = *b"reply-from-b!!";
    cb.write.apply(&mut reply);
    ca.read.apply(&mut reply);
    assert_eq!(&reply, b"reply-from-b!!");

    let m_stopped = MockMediator::with_torrent(t_b, false, false);
    let (s_a, s_b) = duplex(4096);
    let (_, res_stopped) = tokio::join!(
        mse_owned(s_a, att_a, mode, &m_a, &mut pool_a, &mut rng_a),
        mse_owned(s_b, att_b, mode, &m_stopped, &mut pool_b, &mut rng_b),
    );
    assert!(matches!(res_stopped, Err(HandshakeError::UnknownTorrent)));
    Ok(())
}

#[tokio::test]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test covers plaintext and encrypted handshake modes"
)]
async fn encryption_modes_plaintext_ia_and_autodetect() -> TestResult {
    let p = peer(51415)?;
    let t_a = torrent(20, 0x44, b"-TR4140-aaaaaaaaaaaa", false);
    let t_b = torrent(20, 0x44, b"-TR4140-bbbbbbbbbbbb", false);
    let (m_a, m_b) = (
        MockMediator::with_torrent(t_a, true, false),
        MockMediator::with_torrent(t_b, true, false),
    );
    let (mut pool_a, mut pool_b) = (DhPool::default(), DhPool::default());
    let (mut rng_a, mut rng_b) = (RngMode::Seeded(1), RngMode::Seeded(2));
    let out_att = attempt(
        p,
        TransportKind::Tcp,
        PeerDirection::Outbound,
        Some(t_a.info_hash),
    );
    let in_att = attempt(p, TransportKind::Tcp, PeerDirection::Inbound, None);

    // 1. ClearPreferred outbound -> EncryptionPreferred inbound plain auto-detect
    let (s_a, s_b) = duplex(4096);
    let (ra, rb) = tokio::join!(
        mse_owned(
            s_a,
            out_att,
            EncryptionMode::ClearPreferred,
            &m_a,
            &mut pool_a,
            &mut rng_a
        ),
        mse_owned(
            s_b,
            in_att,
            EncryptionMode::EncryptionPreferred,
            &m_b,
            &mut pool_b,
            &mut rng_b
        ),
    );
    assert!(matches!(ra?.crypto, HandshakeCrypto::Plaintext));
    assert!(matches!(rb?.crypto, HandshakeCrypto::Plaintext));

    // 2. EncryptionPreferred outbound auto-detects plain BT in read_yb
    let (s_a, mut s_b) = duplex(4096);
    let (ra, rb) = tokio::join!(
        mse_owned(
            s_a,
            out_att,
            EncryptionMode::EncryptionPreferred,
            &m_a,
            &mut pool_a,
            &mut rng_a
        ),
        async {
            let mut ya = [0u8; 96];
            s_b.read_exact(&mut ya).await?;
            s_b.write_all(&encode_bt_handshake(
                Default::default(),
                &t_b.info_hash,
                &t_b.peer_id,
            ))
            .await?;
            let mut peer_bt = [0u8; BT_HANDSHAKE_LEN];
            s_b.read_exact(&mut peer_bt).await?;
            Ok::<_, HandshakeError>(peer_bt)
        }
    );
    assert!(matches!(ra?.crypto, HandshakeCrypto::Plaintext));
    assert_eq!(rb?.len(), BT_HANDSHAKE_LEN);

    // 3. EncryptionRequired rejects plain BT inbound (read_ya) & outbound (read_yb)
    let (mut s_a, s_b) = duplex(512);
    s_a.write_all(&encode_bt_handshake(
        Default::default(),
        &t_a.info_hash,
        &t_a.peer_id,
    ))
    .await?;
    assert!(
        mse_owned(
            s_b,
            in_att,
            EncryptionMode::EncryptionRequired,
            &m_b,
            &mut pool_b,
            &mut rng_b
        )
        .await
        .is_err()
    );

    let (s_a, mut s_b) = duplex(512);
    let (ra, _) = tokio::join!(
        mse_owned(
            s_a,
            out_att,
            EncryptionMode::EncryptionRequired,
            &m_a,
            &mut pool_a,
            &mut rng_a
        ),
        async {
            let mut buf = [0u8; 96];
            let _ = s_b.read_exact(&mut buf).await;
            let _ = s_b
                .write_all(&encode_bt_handshake(
                    Default::default(),
                    &t_b.info_hash,
                    &t_b.peer_id,
                ))
                .await;
        }
    );
    assert!(ra.is_err());

    // 4. Plaintext IA transition + trailing bytes after IA
    let (mut s_a, s_b) = duplex(4096);
    let dh_a = DhKeyPair::generate(&mut rng_a)?;
    let (ra, rb) = tokio::join!(
        async {
            s_a.write_all(&dh_a.public_key).await?;
            s_a.flush().await?;
            let mut yb = [0u8; 96];
            s_a.read_exact(&mut yb).await?;
            let (secret, r1) = req1_secret(&dh_a, &yb)?;
            let (mut enc, mut dec) = rc4_pair(&secret, &t_a.info_hash)?;
            let mut vc = MSE_VC;
            dec.apply(&mut vc);
            s_a.write_all(&r1).await?;
            s_a.write_all(&req3_xor_hash(&secret, &t_a.info_hash))
                .await?;
            let mut p3 = Vec::new();
            let bt = encode_bt_handshake(Default::default(), &t_a.info_hash, &t_a.peer_id);
            encode_mse_step3_payload(
                CRYPTO_PROVIDE_PLAINTEXT | CRYPTO_PROVIDE_RC4,
                &[],
                &bt,
                &mut p3,
            )?;
            enc.apply(&mut p3);
            s_a.write_all(&p3).await?;
            s_a.write_all(b"plain-after-ia").await?;
            s_a.flush().await?;
            scan_until(&mut s_a, &vc).await?;
            let mut s4_tail = [0u8; 6];
            s_a.read_exact(&mut s4_tail).await?;
            dec.apply(&mut s4_tail);
            let mut peer_bt = [0u8; BT_HANDSHAKE_LEN];
            s_a.read_exact(&mut peer_bt).await?;
            Ok::<_, HandshakeError>(peer_bt)
        },
        mse_owned(
            s_b,
            in_att,
            EncryptionMode::ClearPreferred,
            &m_b,
            &mut pool_b,
            &mut rng_b
        ),
    );
    let _ = ra?;
    let rb = rb?;
    assert!(matches!(rb.crypto, HandshakeCrypto::Plaintext));
    assert_eq!(rb.buffered.as_ref(), b"plain-after-ia");

    // 5. EncryptionPreferred initiator rejects unoffered CRYPTO_PROVIDE_PLAINTEXT (0x01)
    let (s_a, mut s_b) = duplex(4096);
    let dh_b = DhKeyPair::generate(&mut rng_b)?;
    let (ra, _) = tokio::join!(
        mse_owned(
            s_a,
            out_att,
            EncryptionMode::EncryptionPreferred,
            &m_a,
            &mut pool_a,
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
            let mut s4 = Vec::new();
            encode_mse_step4_payload(CRYPTO_PROVIDE_PLAINTEXT, &[], &mut s4)?;
            enc.apply(&mut s4);
            s_b.write_all(&s4).await?;
            Ok::<_, HandshakeError>(())
        }
    );
    assert!(ra.is_err());
    Ok(())
}
