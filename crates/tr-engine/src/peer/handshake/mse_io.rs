use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tr_codec::crypto::Rc4;
use tr_codec::crypto::dh768::session_keys;
use tr_codec::wire::handshake_frame::EncryptionMode;
use tr_codec::wire::{BT_PROTOCOL_HEADER, MSE_MAX_PAD_LEN};
use tr_codec::{CodecError, InfoHash};

use super::DH_KEY_LEN;
use crate::peer::TransportKind;
use crate::peer::handshake::bt::{BtHandshakeMachine, BtStep};
use crate::peer::handshake::mse::RetryPlan;
use crate::peer::handshake::{
    HandshakeCiphers, HandshakeCrypto, HandshakeError, HandshakeMediator, HandshakeOutcome,
};
use crate::seams::RngMode;
use crate::stats::telemetry::Telemetry;

/// Buffered reader/writer enforcing MSE padding caps (`usize <= 512` before any `u16` narrowing).
pub struct MseIo<'a, S> {
    stream: &'a mut S,
    buf: Vec<u8>,
    have_read: &'a mut bool,
    read: Option<Rc4>,
    write: Option<Rc4>,
}

impl<'a, S: AsyncRead + AsyncWrite + Unpin> MseIo<'a, S> {
    pub fn new(stream: &'a mut S, buf: Vec<u8>, have_read: &'a mut bool) -> Self {
        Self {
            stream,
            buf,
            have_read,
            read: None,
            write: None,
        }
    }

    async fn read_more(&mut self) -> Result<(), HandshakeError> {
        let mut tmp = [0u8; 1024];
        let n = self.stream.read(&mut tmp).await?;
        if n == 0 {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        *self.have_read = true;
        if let Some(chunk) = tmp.get(..n) {
            self.buf.extend_from_slice(chunk);
        }
        Ok(())
    }

    pub(super) async fn send_raw(&mut self, data: &[u8]) -> io::Result<()> {
        self.stream.write_all(data).await?;
        self.stream.flush().await
    }

    pub(super) async fn recv_bytes(
        &mut self,
        len: usize,
        decrypt: bool,
    ) -> Result<Vec<u8>, HandshakeError> {
        while self.buf.len() < len {
            self.read_more().await?;
        }
        let mut out: Vec<u8> = self.buf.drain(..len).collect();
        if decrypt && let Some(rc4) = self.read.as_mut() {
            rc4.apply(&mut out);
        }
        Ok(out)
    }

    pub(super) async fn recv_array<const N: usize>(
        &mut self,
        decrypt: bool,
    ) -> Result<[u8; N], HandshakeError> {
        let vec = self.recv_bytes(N, decrypt).await?;
        vec.try_into()
            .map_err(|_| CodecError::Truncated("mse field").into())
    }

    /// Reads 96B DH key + initial padding (`usize <= 512`), or detects plain 20B BT header.
    pub async fn read_pub_and_pad(
        &mut self,
        mode: EncryptionMode,
    ) -> Result<Option<([u8; DH_KEY_LEN], usize)>, HandshakeError> {
        loop {
            if self.buf.len() >= BT_PROTOCOL_HEADER.len()
                && self.buf.get(..BT_PROTOCOL_HEADER.len()) == Some(BT_PROTOCOL_HEADER.as_slice())
            {
                if mode == EncryptionMode::EncryptionRequired {
                    return Err(CodecError::Invalid("plaintext BT rejected".into()).into());
                }
                return Ok(None);
            }
            if self.buf.len() >= DH_KEY_LEN {
                let pub_key = self.recv_array::<DH_KEY_LEN>(false).await?;
                let pad_len = self.buf.len();
                if pad_len > MSE_MAX_PAD_LEN {
                    return Err(CodecError::TooLarge {
                        max: MSE_MAX_PAD_LEN,
                    }
                    .into());
                }
                self.buf.clear();
                return Ok(Some((pub_key, pad_len)));
            }
            self.read_more().await?;
        }
    }

    pub(super) async fn scan_resync(
        &mut self,
        pad: &mut usize,
        needle: &[u8],
    ) -> Result<(), HandshakeError> {
        loop {
            while self.buf.len() >= needle.len() {
                if self.buf.get(..needle.len()) == Some(needle) {
                    self.buf.drain(..needle.len());
                    return Ok(());
                }
                if *pad >= MSE_MAX_PAD_LEN {
                    return Err(CodecError::TooLarge {
                        max: MSE_MAX_PAD_LEN,
                    }
                    .into());
                }
                self.buf.drain(..1);
                *pad += 1;
            }
            self.read_more().await?;
        }
    }

    pub(super) async fn send_pub_and_pad(
        &mut self,
        key: &[u8; DH_KEY_LEN],
        rng: &mut RngMode,
    ) -> io::Result<()> {
        let pad_len = usize::try_from(rng.next_u64()? % 512).unwrap_or(0);
        let mut out = vec![0u8; DH_KEY_LEN + pad_len];
        if let Some(h) = out.get_mut(..DH_KEY_LEN) {
            h.copy_from_slice(key);
        }
        if let Some(p) = out.get_mut(DH_KEY_LEN..) {
            rng.fill_bytes(p)?;
        }
        self.send_raw(&out).await
    }

    pub(super) fn set_ciphers(
        &mut self,
        secret: &[u8; DH_KEY_LEN],
        ih: &InfoHash,
        incoming: bool,
    ) -> Result<(), CodecError> {
        let (ka, kb) = session_keys(secret, ih);
        let (a, b) = (Rc4::new_mse(&ka)?, Rc4::new_mse(&kb)?);
        (self.read, self.write) = if incoming {
            (Some(a), Some(b))
        } else {
            (Some(b), Some(a))
        };
        Ok(())
    }

    pub(super) fn apply_read(&mut self, buf: &mut [u8]) {
        if let Some(rc4) = self.read.as_mut() {
            rc4.apply(buf);
        }
    }

    pub(super) fn apply_write(&mut self, buf: &mut [u8]) {
        if let Some(rc4) = self.write.as_mut() {
            rc4.apply(buf);
        }
    }

    pub(super) fn disable_ciphers(&mut self) {
        (self.read, self.write) = (None, None);
    }

    pub(super) async fn finish_bt(
        mut self,
        mediator: &impl HandshakeMediator,
        mut bt: BtHandshakeMachine,
    ) -> Result<HandshakeOutcome, HandshakeError> {
        loop {
            if !self.buf.is_empty() {
                let chunk = self.recv_bytes(self.buf.len(), true).await?;
                bt.feed(&chunk);
            }
            match bt.poll(mediator)? {
                BtStep::NeedMore => self.read_more().await?,
                BtStep::Send(frame) => {
                    let mut out = frame.to_vec();
                    self.apply_write(&mut out);
                    self.send_raw(&out).await?;
                }
                BtStep::Done(mut outcome) => {
                    outcome.crypto = match (self.read.take(), self.write.take()) {
                        (Some(read), Some(write)) => {
                            HandshakeCrypto::Rc4(Box::new(HandshakeCiphers { read, write }))
                        }
                        _ => HandshakeCrypto::Plaintext,
                    };
                    return Ok(outcome);
                }
            }
        }
    }
}

/// Plain local MSE/fallback counters; the caller owns one and drains it into telemetry.
#[derive(Default)]
pub struct MseCounts {
    plain: u64,
    rc4: u64,
    failed: u64,
    utp_to_tcp: u64,
    mse_to_plain: u64,
}

impl MseCounts {
    pub fn record_crypto(&mut self, crypto: &HandshakeCrypto) {
        let slot = match crypto {
            HandshakeCrypto::Plaintext => &mut self.plain,
            HandshakeCrypto::Rc4(_) => &mut self.rc4,
        };
        *slot = slot.saturating_add(1);
    }

    pub fn record_failure(&mut self) {
        self.failed = self.failed.saturating_add(1);
    }

    /// Counts a planned reconnect by the transport of the attempt that just failed.
    pub fn record_retry(&mut self, failed_on: TransportKind, plan: Option<RetryPlan>) {
        let Some(plan) = plan else { return };
        if failed_on == TransportKind::Utp {
            self.utp_to_tcp = self.utp_to_tcp.saturating_add(1);
        }
        if matches!(plan, RetryPlan::RetryPlain { .. }) {
            self.mse_to_plain = self.mse_to_plain.saturating_add(1);
        }
    }

    pub fn drain_telemetry(&mut self, out: &mut Telemetry) {
        let t = &mut out.transport;
        t.mse_plain = t.mse_plain.saturating_add(self.plain);
        t.mse_rc4 = t.mse_rc4.saturating_add(self.rc4);
        t.mse_failed = t.mse_failed.saturating_add(self.failed);
        t.utp_to_tcp_fallbacks = t.utp_to_tcp_fallbacks.saturating_add(self.utp_to_tcp);
        t.mse_to_plain_fallbacks = t.mse_to_plain_fallbacks.saturating_add(self.mse_to_plain);
        *self = Self::default();
    }
}

#[cfg(test)]
mod counts_tests {
    use super::*;

    #[test]
    fn outcomes_and_fallbacks_accumulate_then_drain() -> Result<(), HandshakeError> {
        let mut c = MseCounts::default();
        c.record_crypto(&HandshakeCrypto::Plaintext);
        let rc4 = Rc4::new_mse(&[7u8; 20])?;
        let rc4b = Rc4::new_mse(&[8u8; 20])?;
        c.record_crypto(&HandshakeCrypto::Rc4(Box::new(HandshakeCiphers {
            read: rc4,
            write: rc4b,
        })));
        c.record_failure();
        let tcp = TransportKind::Tcp;
        let plain = |transport| Some(RetryPlan::RetryPlain { transport });
        c.record_retry(TransportKind::Utp, plain(tcp));
        c.record_retry(tcp, plain(tcp));
        c.record_retry(tcp, Some(RetryPlan::RetryMse { transport: tcp }));
        c.record_retry(tcp, None);
        let mut t = Telemetry::default();
        c.drain_telemetry(&mut t);
        let x = &t.transport;
        assert_eq!((x.mse_plain, x.mse_rc4, x.mse_failed), (1, 1, 1));
        // uTP -> plain TCP counts both fallbacks; plain TCP -> plain TCP counts one more.
        assert_eq!((x.utp_to_tcp_fallbacks, x.mse_to_plain_fallbacks), (1, 2));
        c.drain_telemetry(&mut t);
        assert_eq!(t.transport.mse_rc4, 1);
        c.record_retry(
            TransportKind::Utp,
            Some(RetryPlan::RetryMse { transport: tcp }),
        );
        c.drain_telemetry(&mut t);
        let x = &t.transport;
        assert_eq!((x.utp_to_tcp_fallbacks, x.mse_to_plain_fallbacks), (2, 2));
        Ok(())
    }
}
