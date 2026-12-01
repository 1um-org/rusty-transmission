//! Plaintext BitTorrent 68-byte handshake state machine and async driver.

use std::io;
use std::time::{Duration, Instant};

use bytes::Bytes;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tr_codec::wire::handshake_frame::{
    BtHandshakeFlags, decode_bt_handshake, decode_bt_handshake_prefix, encode_bt_handshake,
};
use tr_codec::wire::{BT_HANDSHAKE_LEN, BT_INCOMING_HANDSHAKE_LEN};

use crate::peer::{PeerAddr, PeerDirection};
use crate::seams::ClockMode;

use super::{
    HandshakeAttempt, HandshakeCrypto, HandshakeError, HandshakeMediator, HandshakeOutcome,
    HandshakeTorrent, PendingHandshake, advertised_flags,
};

pub enum BtStep {
    NeedMore,
    Send([u8; BT_HANDSHAKE_LEN]),
    Done(HandshakeOutcome),
}

/// Single-owner 68-byte BitTorrent handshake state machine.
pub struct BtHandshakeMachine {
    attempt: HandshakeAttempt,
    torrent: Option<HandshakeTorrent>,
    our_sent: bool,
    peer_flags: Option<BtHandshakeFlags>,
    rx: Vec<u8>,
}

impl BtHandshakeMachine {
    pub fn new(attempt: HandshakeAttempt, initial_rx: Vec<u8>) -> Self {
        Self {
            attempt,
            torrent: None,
            our_sent: false,
            peer_flags: None,
            rx: initial_rx,
        }
    }

    pub fn for_known_torrent(
        attempt: HandshakeAttempt,
        torrent: HandshakeTorrent,
        initial_rx: Vec<u8>,
        our_sent: bool,
    ) -> Self {
        Self {
            attempt,
            torrent: Some(torrent),
            our_sent,
            peer_flags: None,
            rx: initial_rx,
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.rx.extend_from_slice(bytes);
    }

    pub fn poll(&mut self, mediator: &impl HandshakeMediator) -> Result<BtStep, HandshakeError> {
        if self.torrent.is_none() && self.attempt.direction == PeerDirection::Outbound {
            let expected = self
                .attempt
                .expected_hash
                .ok_or(HandshakeError::UnknownTorrent)?;
            let torrent = mediator
                .lookup(&expected)
                .ok_or(HandshakeError::UnknownTorrent)?;
            self.torrent = Some(torrent);
        }

        if let Some(torrent) = self.torrent
            && !self.our_sent
        {
            self.our_sent = true;
            return Ok(BtStep::Send(build_bt_frame(
                mediator,
                torrent,
                self.attempt.peer,
            )));
        }

        if self.peer_flags.is_none() {
            if self.rx.len() < BT_INCOMING_HANDSHAKE_LEN {
                return Ok(BtStep::NeedMore);
            }
            let (flags, info_hash) = decode_bt_handshake_prefix(&self.rx)?;
            if let Some(torrent) = self.torrent {
                if info_hash != torrent.info_hash {
                    return Err(HandshakeError::WrongTorrent);
                }
            } else {
                let torrent = mediator
                    .lookup(&info_hash)
                    .ok_or(HandshakeError::UnknownTorrent)?;
                self.torrent = Some(torrent);
            }
            self.peer_flags = Some(flags);
            if let Some(torrent) = self.torrent
                && !self.our_sent
            {
                self.our_sent = true;
                return Ok(BtStep::Send(build_bt_frame(
                    mediator,
                    torrent,
                    self.attempt.peer,
                )));
            }
        }

        if self.rx.len() < BT_HANDSHAKE_LEN {
            return Ok(BtStep::NeedMore);
        }
        let parsed = decode_bt_handshake(&self.rx)?;
        let torrent = self.torrent.ok_or(HandshakeError::UnknownTorrent)?;
        if parsed.info_hash != torrent.info_hash {
            return Err(HandshakeError::WrongTorrent);
        }
        if parsed.peer_id == torrent.peer_id {
            return Err(HandshakeError::SelfConnection);
        }
        let buffered = Bytes::from(self.rx.split_off(BT_HANDSHAKE_LEN));
        Ok(BtStep::Done(HandshakeOutcome {
            torrent,
            peer: self.attempt.peer,
            peer_id: parsed.peer_id,
            flags: parsed.flags,
            transport: self.attempt.transport,
            direction: self.attempt.direction,
            crypto: HandshakeCrypto::Plaintext,
            buffered,
        }))
    }
}

pub fn build_bt_frame(
    mediator: &impl HandshakeMediator,
    torrent: HandshakeTorrent,
    peer: PeerAddr,
) -> [u8; BT_HANDSHAKE_LEN] {
    let flags = advertised_flags(mediator, torrent, peer);
    encode_bt_handshake(flags, &torrent.info_hash, &torrent.peer_id)
}

pub async fn drive_bt_handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    attempt: HandshakeAttempt,
    mediator: &impl HandshakeMediator,
) -> Result<HandshakeOutcome, HandshakeError> {
    let mut machine = BtHandshakeMachine::new(attempt, Vec::new());
    let mut buf = [0u8; 256];
    loop {
        match machine.poll(mediator)? {
            BtStep::Send(frame) => {
                stream.write_all(&frame).await?;
                stream.flush().await?;
            }
            BtStep::NeedMore => {
                let n = stream.read(&mut buf).await?;
                if n == 0 {
                    return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
                }
                if let Some(chunk) = buf.get(..n) {
                    machine.feed(chunk);
                }
            }
            BtStep::Done(outcome) => return Ok(outcome),
        }
    }
}

pub async fn run_bt_handshake<S: AsyncRead + AsyncWrite + Unpin>(
    pending: PendingHandshake,
    stream: &mut S,
    mediator: &impl HandshakeMediator,
) -> Result<HandshakeOutcome, HandshakeError> {
    pending
        .run(drive_bt_handshake(stream, pending.attempt, mediator))
        .await
}

/// Bridges `ClockMode` (`System` or `ManualClock`) into monotonic `Instant` values for `HandshakeSlots`.
#[derive(Clone, Debug)]
pub struct HandshakeClock {
    origin: Instant,
    start_millis: i64,
    mode: ClockMode,
}

impl HandshakeClock {
    pub fn new(mode: ClockMode) -> Self {
        Self {
            origin: Instant::now(),
            start_millis: mode.now_millis(),
            mode,
        }
    }

    pub fn now(&self) -> Instant {
        let elapsed = self.mode.now_millis().saturating_sub(self.start_millis);
        let millis = u64::try_from(elapsed).unwrap_or(0);
        self.origin
            .checked_add(Duration::from_millis(millis))
            .unwrap_or(self.origin)
    }
}
