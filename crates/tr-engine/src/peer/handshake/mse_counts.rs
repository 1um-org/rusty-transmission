use super::*;

/// Plain local MSE/fallback counters; the caller owns one and drains it into telemetry.
#[derive(Default)]
pub struct MseCounts {
    plain: u64,
    rc4: u64,
    failed: u64,
    plain_failed: u64,
    mse_failed_by_reason: [u64; 4],
    plain_failed_by_reason: [u64; 4],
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

    pub fn record_handshake_failure(&mut self, was_plain: bool, reason: HandshakeFailReason) {
        let (total, by_reason) = if was_plain {
            (&mut self.plain_failed, &mut self.plain_failed_by_reason)
        } else {
            (&mut self.failed, &mut self.mse_failed_by_reason)
        };
        *total = total.saturating_add(1);
        if let Some(slot) = by_reason.get_mut(reason.index()) {
            *slot = slot.saturating_add(1);
        }
    }

    fn classify_io_kind(kind: io::ErrorKind) -> Option<HandshakeFailReason> {
        match kind {
            io::ErrorKind::TimedOut => Some(HandshakeFailReason::Timeout),
            io::ErrorKind::UnexpectedEof => Some(HandshakeFailReason::Eof),
            io::ErrorKind::InvalidData => Some(HandshakeFailReason::Protocol),
            _ => None,
        }
    }

    pub fn classify_handshake_error(err: &HandshakeError) -> HandshakeFailReason {
        match err {
            HandshakeError::Timeout => HandshakeFailReason::Timeout,
            HandshakeError::Codec(_)
            | HandshakeError::WrongTorrent
            | HandshakeError::SelfConnection
            | HandshakeError::UnknownTorrent => HandshakeFailReason::Protocol,
            HandshakeError::Io(e) => {
                Self::classify_io_kind(e.kind()).unwrap_or(HandshakeFailReason::IoOther)
            }
            HandshakeError::Capacity => HandshakeFailReason::IoOther,
        }
    }

    pub fn classify_error(err: &EngineError) -> HandshakeFailReason {
        match err {
            EngineError::Codec(_) => HandshakeFailReason::Protocol,
            EngineError::Io(e) => {
                if let Some(reason) = Self::classify_io_kind(e.kind()) {
                    return reason;
                }
                let mut cur: Option<&(dyn std::error::Error + 'static)> =
                    e.get_ref().map(|r| r as &(dyn std::error::Error + 'static));
                while let Some(src) = cur {
                    if let Some(hs) = src.downcast_ref::<HandshakeError>() {
                        return Self::classify_handshake_error(hs);
                    }
                    if src.is::<CodecError>() {
                        return HandshakeFailReason::Protocol;
                    }
                    if let Some(ioe) = src.downcast_ref::<io::Error>()
                        && let Some(reason) = Self::classify_io_kind(ioe.kind())
                    {
                        return reason;
                    }
                    cur = src.source();
                }
                HandshakeFailReason::IoOther
            }
            _ => HandshakeFailReason::IoOther,
        }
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
        t.plain_failed = t.plain_failed.saturating_add(self.plain_failed);
        for (dst, src) in t
            .mse_failed_by_reason
            .iter_mut()
            .zip(self.mse_failed_by_reason)
        {
            *dst = dst.saturating_add(src);
        }
        for (dst, src) in t
            .plain_failed_by_reason
            .iter_mut()
            .zip(self.plain_failed_by_reason)
        {
            *dst = dst.saturating_add(src);
        }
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
        c.record_handshake_failure(false, HandshakeFailReason::IoOther);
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
        assert_eq!(x.plain_failed, 0);
        assert_eq!(x.mse_failed_by_reason, [0, 0, 0, 1]);
        assert_eq!(x.plain_failed_by_reason, [0, 0, 0, 0]);
        // uTP -> plain TCP counts both fallbacks; plain TCP -> plain TCP counts one more.
        assert_eq!((x.utp_to_tcp_fallbacks, x.mse_to_plain_fallbacks), (1, 2));
        c.drain_telemetry(&mut t);
        assert_eq!(t.transport.mse_rc4, 1);
        c.record_retry(
            TransportKind::Utp,
            Some(RetryPlan::RetryMse { transport: tcp }),
        );
        c.record_handshake_failure(true, HandshakeFailReason::Eof);
        c.record_handshake_failure(true, HandshakeFailReason::Timeout);
        c.record_handshake_failure(false, HandshakeFailReason::Protocol);
        c.drain_telemetry(&mut t);
        let x = &t.transport;
        assert_eq!((x.utp_to_tcp_fallbacks, x.mse_to_plain_fallbacks), (2, 2));
        assert_eq!((x.mse_failed, x.plain_failed), (2, 2));
        assert_eq!(x.mse_failed_by_reason, [0, 0, 1, 1]);
        assert_eq!(x.plain_failed_by_reason, [1, 1, 0, 0]);
        Ok(())
    }

    #[test]
    fn classify_error_distinguishes_eof_timeout_protocol_and_io_other() {
        let eof = EngineError::from(io::Error::from(io::ErrorKind::UnexpectedEof));
        assert_eq!(MseCounts::classify_error(&eof), HandshakeFailReason::Eof);

        let to = EngineError::from(io::Error::from(io::ErrorKind::TimedOut));
        assert_eq!(MseCounts::classify_error(&to), HandshakeFailReason::Timeout);

        let hs_to = EngineError::Io(io::Error::other(HandshakeError::Timeout));
        assert_eq!(
            MseCounts::classify_error(&hs_to),
            HandshakeFailReason::Timeout
        );

        let codec = EngineError::from(CodecError::Invalid("bad mse".into()));
        assert_eq!(
            MseCounts::classify_error(&codec),
            HandshakeFailReason::Protocol
        );

        let hs_codec = EngineError::Io(io::Error::other(HandshakeError::Codec(
            CodecError::Truncated("x"),
        )));
        assert_eq!(
            MseCounts::classify_error(&hs_codec),
            HandshakeFailReason::Protocol
        );

        let reset = EngineError::from(io::Error::from(io::ErrorKind::ConnectionReset));
        assert_eq!(
            MseCounts::classify_error(&reset),
            HandshakeFailReason::IoOther
        );
    }
}
