//! MSE/PE 768-bit Oakley Diffie-Hellman + RC4 obfuscated handshake.

#[path = "mse_io.rs"]
mod mse_io;

use std::{collections::HashMap, fmt, io, net::SocketAddr};

use tokio::io::{AsyncRead, AsyncWrite};
use tr_codec::crypto::dh768::Dh768;
use tr_codec::wire::CRYPTO_PROVIDE_PLAINTEXT;
use tr_codec::wire::handshake_frame::{
    EncryptionMode, MSE_VC, crypto_provide, crypto_select, encode_mse_step3_payload,
    encode_mse_step4_payload, recover_req2_hash, req1_hash, req3_xor_hash, validate_crypto_select,
    validate_ia_len, validate_pad_len,
};
use tr_codec::{CodecError, InfoHash};

mod index;
pub use index::Req2Index;
pub use mse_io::{MseCounts, MseIo};

use super::bt::{BtHandshakeMachine, build_bt_frame};
use super::{HandshakeAttempt, HandshakeError, HandshakeMediator, HandshakeOutcome};
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::seams::RngMode;

pub const DH_KEY_LEN: usize = 96;
pub const DH_PRIV_LEN: usize = 20;
pub const DH_POOL_MAX_SIZE: usize = 32;
pub const MSE_CRYPTO_CACHE_CAP: usize = 4096;
pub const MSE_CRYPTO_TTL_SEC: i64 = 2 * 3600;

#[derive(Debug, Clone, Copy)]
struct CryptoCacheEntry {
    plain: bool,
    expires_at: i64,
}

/// Per-address crypto preference cache (`cap = 4096`, `TTL = 2h`).
#[derive(Debug, Default)]
pub struct MseCryptoCache {
    entries: HashMap<SocketAddr, CryptoCacheEntry>,
}

impl MseCryptoCache {
    pub fn record_outcome(&mut self, addr: SocketAddr, plain: bool, now_sec: i64) {
        if self.entries.len() >= MSE_CRYPTO_CACHE_CAP && !self.entries.contains_key(&addr) {
            self.clear_expired(now_sec);
            if self.entries.len() >= MSE_CRYPTO_CACHE_CAP
                && let Some(oldest) = self
                    .entries
                    .iter()
                    .min_by_key(|(_, entry)| entry.expires_at)
                    .map(|(k, _)| *k)
            {
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert(
            addr,
            CryptoCacheEntry {
                plain,
                expires_at: now_sec.saturating_add(MSE_CRYPTO_TTL_SEC),
            },
        );
    }

    pub fn prefers_plain(&self, addr: SocketAddr, now_sec: i64) -> Option<bool> {
        self.entries
            .get(&addr)
            .filter(|entry| now_sec < entry.expires_at)
            .map(|entry| entry.plain)
    }

    pub fn clear_expired(&mut self, now_sec: i64) {
        self.entries.retain(|_, entry| now_sec < entry.expires_at);
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Clone)]
pub struct DhKeyPair {
    pub dh: Dh768,
    pub public_key: [u8; DH_KEY_LEN],
}

impl DhKeyPair {
    pub fn generate(rng: &mut RngMode) -> io::Result<Self> {
        let mut priv_key = [0u8; DH_PRIV_LEN];
        rng.fill_bytes(&mut priv_key)?;
        let dh = Dh768::from_private(priv_key);
        Ok(Self {
            public_key: dh.public_key(),
            dh,
        })
    }
}

/// Session-owned DH keypair pool (`DhPoolMaxSize = 32`).
#[derive(Default)]
pub struct DhPool(Vec<DhKeyPair>);

impl fmt::Debug for DhPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DhPool")
            .field("len", &self.0.len())
            .finish()
    }
}

/// Side-channel result returning uTP failure state and unconsumed DH keys to the session actor.
pub struct HandshakeFeedback {
    pub utp_failed: bool,
    pub target: Option<(InfoHash, PeerAddr)>,
    pub outbound_ok: Option<TransportKind>,
    pub unconsumed_dh: Option<DhKeyPair>,
}

impl DhPool {
    pub fn pop_cached(&mut self) -> Option<DhKeyPair> {
        self.0.pop()
    }

    pub fn take(&mut self, rng: &mut RngMode) -> io::Result<DhKeyPair> {
        self.0.pop().map_or_else(|| DhKeyPair::generate(rng), Ok)
    }

    pub fn maybe_recycle_dh(&mut self, pair: DhKeyPair, have_read_anything_from_peer: bool) {
        if !have_read_anything_from_peer && self.0.len() < DH_POOL_MAX_SIZE {
            self.0.push(pair);
        }
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

struct DhGuard<'a>(&'a mut DhPool, Option<DhKeyPair>, bool);
impl Drop for DhGuard<'_> {
    fn drop(&mut self) {
        if let Some(pair) = self.1.take() {
            self.0.maybe_recycle_dh(pair, self.2);
        }
    }
}

async fn run_initiator<S: AsyncRead + AsyncWrite + Unpin>(
    mut io: MseIo<'_, S>,
    attempt: HandshakeAttempt,
    mode: EncryptionMode,
    mediator: &impl HandshakeMediator,
    dh: &DhKeyPair,
    rng: &mut RngMode,
) -> Result<HandshakeOutcome, HandshakeError> {
    let hash = attempt
        .expected_hash
        .ok_or(HandshakeError::UnknownTorrent)?;
    let torrent = mediator
        .lookup(&hash)
        .ok_or(HandshakeError::UnknownTorrent)?;
    io.send_pub_and_pad(&dh.public_key, rng).await?;
    let Some((peer_pub, mut pad_b)) = io.read_pub_and_pad(mode).await? else {
        return io
            .finish_bt(mediator, BtHandshakeMachine::new(attempt, Vec::new()))
            .await;
    };
    let secret = dh.dh.shared_secret(&peer_pub)?;
    io.set_ciphers(&secret, &torrent.info_hash, false)?;
    let mut vc = MSE_VC;
    io.apply_read(&mut vc);

    let provide = crypto_provide(mode);
    let mut enc = Vec::new();
    encode_mse_step3_payload(
        provide,
        &[],
        &build_bt_frame(mediator, torrent, attempt.peer),
        &mut enc,
    )?;
    io.apply_write(&mut enc);
    let mut step3 = [
        req1_hash(&secret),
        req3_xor_hash(&secret, &torrent.info_hash),
    ]
    .concat();
    step3.extend_from_slice(&enc);
    io.send_raw(&step3).await?;

    io.scan_resync(&mut pad_b, &vc).await?;
    let [b0, b1, b2, b3, b4, b5] = io.recv_array::<6>(true).await?;
    let sel = validate_crypto_select(provide, u32::from_be_bytes([b0, b1, b2, b3]))?;
    let pad_d = usize::from(u16::from_be_bytes([b4, b5]));
    validate_pad_len(pad_d)?;
    let _ = io.recv_bytes(pad_d, true).await?;
    if sel == CRYPTO_PROVIDE_PLAINTEXT {
        io.disable_ciphers();
    }
    let bt = BtHandshakeMachine::for_known_torrent(attempt, torrent, Vec::new(), true);
    io.finish_bt(mediator, bt).await
}

async fn run_responder<S: AsyncRead + AsyncWrite + Unpin>(
    mut io: MseIo<'_, S>,
    attempt: HandshakeAttempt,
    mode: EncryptionMode,
    mediator: &impl HandshakeMediator,
    dh: &DhKeyPair,
    rng: &mut RngMode,
) -> Result<HandshakeOutcome, HandshakeError> {
    let Some((peer_pub, mut pad_a)) = io.read_pub_and_pad(mode).await? else {
        return io
            .finish_bt(mediator, BtHandshakeMachine::new(attempt, Vec::new()))
            .await;
    };
    let secret = dh.dh.shared_secret(&peer_pub)?;
    io.send_pub_and_pad(&dh.public_key, rng).await?;
    io.scan_resync(&mut pad_a, &req1_hash(&secret)).await?;
    let obf = recover_req2_hash(&io.recv_array::<20>(false).await?, &secret);
    let torrent = mediator
        .lookup_obfuscated(&obf)
        .ok_or(HandshakeError::UnknownTorrent)?;
    io.set_ciphers(&secret, &torrent.info_hash, true)?;

    let hdr = io.recv_array::<14>(true).await?;
    if hdr.get(..8) != Some(MSE_VC.as_slice()) {
        return Err(CodecError::Invalid("invalid MSE VC".into()).into());
    }
    let [_, _, _, _, _, _, _, _, p0, p1, p2, p3, l0, l1] = hdr;
    let sel = crypto_select(mode, u32::from_be_bytes([p0, p1, p2, p3]))?;
    let pad_c = usize::from(u16::from_be_bytes([l0, l1]));
    validate_pad_len(pad_c)?;
    let _ = io.recv_bytes(pad_c, true).await?;
    let [i0, i1] = io.recv_array::<2>(true).await?;
    let ia_len = usize::from(u16::from_be_bytes([i0, i1]));
    validate_ia_len(ia_len)?;

    let mut step4 = Vec::new();
    encode_mse_step4_payload(sel, &[], &mut step4)?;
    io.apply_write(&mut step4);
    io.send_raw(&step4).await?;
    let ia = io.recv_bytes(ia_len, true).await?;
    if sel == CRYPTO_PROVIDE_PLAINTEXT {
        io.disable_ciphers();
    }
    let bt = BtHandshakeMachine::for_known_torrent(attempt, torrent, ia, false);
    io.finish_bt(mediator, bt).await
}

pub async fn drive_mse_handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    attempt: HandshakeAttempt,
    mode: EncryptionMode,
    mediator: &impl HandshakeMediator,
    dh_pool: &mut DhPool,
    rng: &mut RngMode,
    force_plain: bool,
) -> Result<HandshakeOutcome, HandshakeError> {
    let plain = attempt.direction == PeerDirection::Outbound
        && (force_plain || mode == EncryptionMode::ClearPreferred);
    drive_mse_with_plain(stream, attempt, mode, mediator, dh_pool, rng, plain).await
}

pub async fn drive_mse_with_plain<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    attempt: HandshakeAttempt,
    mode: EncryptionMode,
    mediator: &impl HandshakeMediator,
    dh_pool: &mut DhPool,
    rng: &mut RngMode,
    plain: bool,
) -> Result<HandshakeOutcome, HandshakeError> {
    let plain = attempt.direction == PeerDirection::Outbound
        && plain
        && mode != EncryptionMode::EncryptionRequired;
    let pair = (!plain).then(|| dh_pool.take(rng)).transpose()?;
    let mut guard = DhGuard(dh_pool, pair, false);
    let dh = guard.1.clone();
    let io = MseIo::new(stream, Vec::new(), &mut guard.2);
    let res = if plain {
        io.finish_bt(mediator, BtHandshakeMachine::new(attempt, Vec::new()))
            .await
    } else if let Some(dh) = dh {
        match attempt.direction {
            PeerDirection::Outbound => run_initiator(io, attempt, mode, mediator, &dh, rng).await,
            PeerDirection::Inbound => run_responder(io, attempt, mode, mediator, &dh, rng).await,
        }
    } else {
        Err(CodecError::Invalid("missing dh".into()).into())
    };
    if res.is_ok() {
        guard.1 = None;
    }
    res
}

pub fn is_timeout_error(err: &HandshakeError) -> bool {
    matches!(err, HandshakeError::Timeout)
        || matches!(err, HandshakeError::Io(e) if e.kind() == io::ErrorKind::TimedOut)
}

fn is_connect_level_io_kind(kind: io::ErrorKind) -> bool {
    matches!(
        kind,
        io::ErrorKind::ConnectionRefused
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::NotConnected
            | io::ErrorKind::AddrNotAvailable
            | io::ErrorKind::NetworkUnreachable
            | io::ErrorKind::HostUnreachable
            | io::ErrorKind::TimedOut
    )
}

/// Returns `true` for transport/connect-level failures where plaintext retry on TCP is futile.
pub fn is_connect_level_error(err: &HandshakeError) -> bool {
    match err {
        HandshakeError::Timeout => true,
        HandshakeError::Io(e) => is_connect_level_io_kind(e.kind()),
        HandshakeError::Capacity
        | HandshakeError::UnknownTorrent
        | HandshakeError::WrongTorrent
        | HandshakeError::SelfConnection
        | HandshakeError::Codec(_) => false,
    }
}

/// `EngineError` counterpart to [`is_connect_level_error`].
pub fn is_connect_level_engine_error(err: &crate::error::EngineError) -> bool {
    let crate::error::EngineError::Io(e) = err else {
        return false;
    };
    if is_connect_level_io_kind(e.kind()) {
        return true;
    }
    let mut cur: Option<&(dyn std::error::Error + 'static)> =
        e.get_ref().map(|r| r as &(dyn std::error::Error + 'static));
    while let Some(src) = cur {
        if let Some(hs) = src.downcast_ref::<HandshakeError>() {
            return is_connect_level_error(hs);
        }
        if let Some(ioe) = src.downcast_ref::<io::Error>() {
            return is_connect_level_io_kind(ioe.kind());
        }
        cur = src.source();
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryPlan {
    RetryMse { transport: TransportKind },
    RetryPlain { transport: TransportKind },
}

pub fn plan_reconnect(
    attempt: HandshakeAttempt,
    mode: EncryptionMode,
    was_plain: bool,
    err: &HandshakeError,
    mediator: &mut impl HandshakeMediator,
) -> Option<RetryPlan> {
    use HandshakeError::*;
    if attempt.direction != PeerDirection::Outbound
        || matches!(
            err,
            WrongTorrent | SelfConnection | UnknownTorrent | Capacity
        )
    {
        return None;
    }
    if attempt.transport == TransportKind::Utp {
        if is_timeout_error(err)
            && let Some(hash) = attempt.expected_hash
        {
            mediator.set_utp_failed(hash, attempt.peer);
        }
        return Some(if mode == EncryptionMode::ClearPreferred {
            RetryPlan::RetryPlain {
                transport: TransportKind::Tcp,
            }
        } else {
            RetryPlan::RetryMse {
                transport: TransportKind::Tcp,
            }
        });
    }
    (!was_plain && mode == EncryptionMode::EncryptionPreferred && !is_connect_level_error(err))
        .then_some(RetryPlan::RetryPlain {
            transport: TransportKind::Tcp,
        })
}
