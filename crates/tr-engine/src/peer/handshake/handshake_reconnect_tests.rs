use super::*;

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test checks timeout and reconnect planning"
)]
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
    let reset = HandshakeError::Io(io::Error::from(io::ErrorKind::ConnectionReset));
    let aborted = HandshakeError::Io(io::Error::from(io::ErrorKind::ConnectionAborted));
    for err in [&eof, &reset, &aborted, &codec, &io_other] {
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
