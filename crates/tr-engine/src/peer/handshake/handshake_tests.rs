#[path = "handshake_bounds_tests.rs"]
mod bounds_tests;
#[path = "handshake_mse_tests.rs"]
mod mse_tests;

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, duplex};
use tr_codec::crypto::Rc4;
use tr_codec::crypto::dh768::session_keys;
use tr_codec::wire::handshake_frame::{EncryptionMode, encode_bt_handshake, req1_hash};
use tr_codec::{InfoHash, PeerId};

use super::bt::{HandshakeClock, drive_bt_handshake};
use super::mse::{DhPool, drive_mse_handshake};
use super::{
    HandshakeAttempt, HandshakeError, HandshakeMediator, HandshakeOutcome, HandshakeSlots,
    HandshakeTorrent, MAX_PENDING_HANDSHAKES, advertised_flags,
};
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::seams::{ClockMode, ManualClock, RngMode};
use crate::torrent::TorrentId;

pub(super) type TestResult = Result<(), HandshakeError>;

pub(super) fn peer(port: u16) -> Result<PeerAddr, HandshakeError> {
    PeerAddr::new(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port))
        .map_err(|e| io::Error::other(e.to_string()).into())
}

pub(super) fn torrent(id: u64, byte: u8, pid: &[u8; 20], private: bool) -> HandshakeTorrent {
    HandshakeTorrent {
        torrent: TorrentId(id),
        info_hash: InfoHash::from_bytes([byte; 20]),
        peer_id: PeerId::from_bytes(*pid),
        private,
    }
}

pub(super) fn attempt(
    peer: PeerAddr,
    transport: TransportKind,
    direction: PeerDirection,
    expected_hash: Option<InfoHash>,
) -> HandshakeAttempt {
    HandshakeAttempt {
        peer,
        transport,
        direction,
        expected_hash,
    }
}

pub(super) async fn mse_owned<S: AsyncRead + AsyncWrite + Unpin>(
    mut stream: S,
    attempt: HandshakeAttempt,
    mode: EncryptionMode,
    mediator: &impl HandshakeMediator,
    pool: &mut DhPool,
    rng: &mut RngMode,
) -> Result<HandshakeOutcome, HandshakeError> {
    drive_mse_handshake(&mut stream, attempt, mode, mediator, pool, rng, false).await
}

pub(super) async fn scan_until<S: AsyncRead + Unpin>(
    stream: &mut S,
    needle: &[u8],
) -> Result<(), HandshakeError> {
    let mut win = Vec::new();
    while !win.windows(needle.len()).any(|w| w == needle) {
        let mut b = 0u8;
        stream.read_exact(std::slice::from_mut(&mut b)).await?;
        win.push(b);
    }
    Ok(())
}

pub(super) fn rc4_pair(secret: &[u8; 96], ih: &InfoHash) -> Result<(Rc4, Rc4), HandshakeError> {
    let (ka, kb) = session_keys(secret, ih);
    Ok((Rc4::new_mse(&ka)?, Rc4::new_mse(&kb)?))
}

pub(super) fn req1_secret(
    dh: &super::mse::DhKeyPair,
    peer_pub: &[u8; 96],
) -> Result<([u8; 96], [u8; 20]), HandshakeError> {
    let secret = dh.dh.shared_secret(peer_pub)?;
    Ok((secret, req1_hash(&secret)))
}

#[derive(Default)]
pub(super) struct MockMediator {
    pub(super) by_hash: BTreeMap<InfoHash, HandshakeTorrent>,
    pub(super) by_obf: BTreeMap<[u8; 20], HandshakeTorrent>,
    pub(super) dht_allowed: bool,
    pub(super) utp_failed: Vec<(InfoHash, PeerAddr)>,
}

impl MockMediator {
    pub(super) fn with_torrent(t: HandshakeTorrent, running: bool, dht_allowed: bool) -> Self {
        let mut m = Self {
            dht_allowed,
            ..Self::default()
        };
        m.by_hash.insert(t.info_hash, t);
        if running {
            m.by_obf.insert(t.obfuscated_hash(), t);
        }
        m
    }
}

impl HandshakeMediator for MockMediator {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        self.by_hash.get(hash).copied()
    }
    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        self.by_obf.get(hash).copied()
    }
    fn allows_dht(&self, _torrent: TorrentId, _peer: PeerAddr) -> bool {
        self.dht_allowed
    }
    fn set_utp_failed(&mut self, hash: InfoHash, peer: PeerAddr) {
        self.utp_failed.push((hash, peer));
    }
}

#[tokio::test]
async fn plaintext_bt_flags_dht_validation_and_trailing_bytes() -> TestResult {
    let p = peer(51413)?;
    let t_pub = torrent(1, 0x11, b"-TR4140-aaaaaaaaaaaa", false);
    let t_rem = torrent(1, 0x11, b"-TR4140-bbbbbbbbbbbb", false);
    let t_priv = torrent(2, 0x22, b"-TR4140-cccccccccccc", true);

    assert!(advertised_flags(&MockMediator::with_torrent(t_pub, true, true), t_pub, p).dht);
    assert!(!advertised_flags(&MockMediator::with_torrent(t_pub, true, false), t_pub, p).dht);
    assert!(!advertised_flags(&MockMediator::with_torrent(t_priv, true, true), t_priv, p).dht);

    let m_out = MockMediator::with_torrent(t_pub, true, true);
    let m_in = MockMediator::with_torrent(t_rem, true, false);
    let (mut a, mut b) = duplex(1024);
    let out_att = attempt(
        p,
        TransportKind::Tcp,
        PeerDirection::Outbound,
        Some(t_pub.info_hash),
    );
    let in_att = attempt(p, TransportKind::Tcp, PeerDirection::Inbound, None);

    let (r_out, r_in) = tokio::join!(
        drive_bt_handshake(&mut a, out_att, &m_out),
        drive_bt_handshake(&mut b, in_att, &m_in),
    );
    let (out_res, in_res) = (r_out?, r_in?);
    assert!(out_res.flags.ltep && out_res.flags.fext && !out_res.flags.dht);
    assert!(in_res.flags.ltep && in_res.flags.fext && in_res.flags.dht);
    assert_eq!(out_res.peer_id, t_rem.peer_id);

    let (mut s1, mut s2) = duplex(256);
    let mut frame =
        encode_bt_handshake(Default::default(), &t_pub.info_hash, &t_rem.peer_id).to_vec();
    frame.extend_from_slice(b"extra-msg");
    s2.write_all(&frame).await?;
    assert_eq!(
        drive_bt_handshake(&mut s1, out_att, &m_out)
            .await?
            .buffered
            .as_ref(),
        b"extra-msg"
    );

    let (mut s1, mut s2) = duplex(256);
    s2.write_all(&encode_bt_handshake(
        Default::default(),
        &t_priv.info_hash,
        &t_rem.peer_id,
    ))
    .await?;
    assert!(matches!(
        drive_bt_handshake(&mut s1, out_att, &m_out).await,
        Err(HandshakeError::WrongTorrent)
    ));

    let (mut s1, mut s2) = duplex(256);
    s2.write_all(&encode_bt_handshake(
        Default::default(),
        &t_pub.info_hash,
        &t_pub.peer_id,
    ))
    .await?;
    assert!(matches!(
        drive_bt_handshake(&mut s1, out_att, &m_out).await,
        Err(HandshakeError::SelfConnection)
    ));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn pending_64_cap_and_30s_manual_clock_timeout() -> TestResult {
    let p = peer(51418)?;
    let t = torrent(50, 0x77, b"-TR4140-aaaaaaaaaaaa", false);
    let att = attempt(
        p,
        TransportKind::Utp,
        PeerDirection::Outbound,
        Some(t.info_hash),
    );
    let manual = ManualClock::new(1_000);
    let clock = HandshakeClock::new(ClockMode::Manual(manual.clone()));
    let mut slots = HandshakeSlots::default();
    for _ in 0..MAX_PENDING_HANDSHAKES {
        slots.begin(att, clock.now())?;
    }
    assert_eq!(slots.len(), 64);
    assert!(matches!(
        slots.begin(att, clock.now()),
        Err(HandshakeError::Capacity)
    ));

    manual.advance(Duration::from_millis(29_999));
    assert!(slots.expire(clock.now()).is_empty());
    manual.advance(Duration::from_millis(1));
    assert_eq!(slots.expire(clock.now()).len(), 64);
    assert!(slots.is_empty());

    let pending = slots.begin(att, clock.now())?;
    let mut m = MockMediator::with_torrent(t, true, false);
    let (mut s_a, _s_b) = duplex(128);
    let (mut pool, mut rng) = (DhPool::default(), RngMode::Seeded(55));
    let res = pending
        .run(drive_mse_handshake(
            &mut s_a,
            att,
            EncryptionMode::EncryptionRequired,
            &m,
            &mut pool,
            &mut rng,
            false,
        ))
        .await;
    assert!(matches!(res, Err(HandshakeError::Timeout)));
    assert_eq!(pool.len(), 1);
    if let Err(err) = res {
        att.report_failure(&mut m, &err);
    }
    assert_eq!(m.utp_failed, vec![(t.info_hash, p)]);
    Ok(())
}
