use super::*;

pub fn is_timeout_error(err: &HandshakeError) -> bool {
    matches!(err, HandshakeError::Timeout)
        || matches!(err, HandshakeError::Io(e) if e.kind() == io::ErrorKind::TimedOut)
}

fn is_connect_level_io_kind(kind: io::ErrorKind) -> bool {
    matches!(
        kind,
        io::ErrorKind::ConnectionRefused
            | io::ErrorKind::NotConnected
            | io::ErrorKind::AddrNotAvailable
            | io::ErrorKind::NetworkUnreachable
            | io::ErrorKind::HostUnreachable
            | io::ErrorKind::TimedOut
    )
}

/// Returns `true` for transport/connect-level failures where plaintext retry on TCP is futile.
///
/// `ConnectionReset`, `ConnectionAborted` and EOF are not listed: after a TCP connect they are
/// how a peer rejects MSE, so `Preferred` mode must still try plaintext.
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
