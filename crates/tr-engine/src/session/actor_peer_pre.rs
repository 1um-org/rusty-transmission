//! Marks transport-dial failures and post-dial handshake errors for exact telemetry.

use std::future::Future;
use std::{error::Error, fmt, io};

use tokio::time::{Instant, timeout_at};

use super::actor_peer_catalog::HandshakeContext;
use crate::error::EngineError;
use crate::peer::handshake::HandshakeAttempt;
use crate::peer::io::PeerTransport;
use crate::peer::mgr::DialOutcome;
use crate::peer::utp::UtpConnectionId;
use crate::peer::{PeerDirection, TransportKind};
use crate::session::actor::actor_network::HandshakeReady;
use crate::session::listeners::HandshakeRetry;

#[derive(Debug)]
struct PreHandshake {
    msg: String,
    outbound_tcp: bool,
}

impl fmt::Display for PreHandshake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

impl Error for PreHandshake {}

#[derive(Debug)]
struct PostTcpDial(String);

impl fmt::Display for PostTcpDial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for PostTcpDial {}

fn error_kind(error: &EngineError) -> io::ErrorKind {
    match error {
        EngineError::Io(e) => e.kind(),
        _ => io::ErrorKind::Other,
    }
}

/// Tags a transport connect error; the I/O kind (e.g. `TimedOut`) is preserved.
pub(in crate::session::actor) fn pre_handshake(error: EngineError) -> EngineError {
    let kind = error_kind(&error);
    EngineError::Io(io::Error::new(
        kind,
        PreHandshake {
            msg: error.to_string(),
            outbound_tcp: false,
        },
    ))
}

/// Tags an outbound TCP/proxy connect error so dial telemetry counts it without MSE conflation.
pub(in crate::session::actor) fn pre_handshake_tcp_dial(error: EngineError) -> EngineError {
    let kind = error_kind(&error);
    EngineError::Io(io::Error::new(
        kind,
        PreHandshake {
            msg: error.to_string(),
            outbound_tcp: true,
        },
    ))
}

/// Tags a handshake failure that happened after an outbound TCP/proxy dial succeeded.
pub(in crate::session::actor) fn post_tcp_dial(error: EngineError) -> EngineError {
    let kind = error_kind(&error);
    EngineError::Io(io::Error::new(kind, PostTcpDial(error.to_string())))
}

pub(in crate::session::actor) fn is_pre_handshake(error: &EngineError) -> bool {
    matches!(error, EngineError::Io(e) if e.get_ref().is_some_and(|inner| inner.is::<PreHandshake>()))
}

pub(in crate::session::actor) fn tcp_dial_outcome(error: &EngineError) -> Option<DialOutcome> {
    let EngineError::Io(e) = error else {
        return None;
    };
    let inner = e.get_ref()?;
    if let Some(pre) = inner.downcast_ref::<PreHandshake>() {
        return pre
            .outbound_tcp
            .then_some(if e.kind() == io::ErrorKind::TimedOut {
                DialOutcome::Timeout
            } else {
                DialOutcome::Err
            });
    }
    inner.is::<PostTcpDial>().then_some(DialOutcome::Ok)
}

pub(super) async fn drive_scheduled_handshake(
    context: HandshakeContext,
    attempt: HandshakeAttempt,
    utp: Option<UtpConnectionId>,
    plain_override: Option<bool>,
    expires: Instant,
    transport: impl Future<Output = Result<PeerTransport, EngineError>> + Send + 'static,
) -> Result<HandshakeReady, (EngineError, Option<HandshakeRetry>)> {
    let outbound_tcp =
        attempt.direction == PeerDirection::Outbound && attempt.transport == TransportKind::Tcp;
    let transport = timeout_at(expires, transport)
        .await
        .map_err(|e| EngineError::from(io::Error::new(io::ErrorKind::TimedOut, e)))
        .and_then(|r| r)
        .map_err(|e| {
            let err = if outbound_tcp {
                pre_handshake_tcp_dial(e)
            } else {
                pre_handshake(e)
            };
            (err, None)
        })?;
    context
        .run_planned(transport, attempt, utp, plain_override, expires)
        .await
        .map_err(|(e, retry)| (if outbound_tcp { post_tcp_dial(e) } else { e }, retry))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_errors_are_tagged_and_handshake_errors_are_not() {
        let timeout = EngineError::from(io::Error::new(io::ErrorKind::TimedOut, "slow"));
        let tagged = pre_handshake(timeout);
        assert!(is_pre_handshake(&tagged) && tcp_dial_outcome(&tagged).is_none());
        assert!(matches!(&tagged, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut));
        let tcp_to = pre_handshake_tcp_dial(EngineError::from(io::Error::new(
            io::ErrorKind::TimedOut,
            "t",
        )));
        assert!(
            is_pre_handshake(&tcp_to) && tcp_dial_outcome(&tcp_to) == Some(DialOutcome::Timeout)
        );
        let tcp_err = pre_handshake_tcp_dial(EngineError::ProxyRejected("no".into()));
        assert!(
            is_pre_handshake(&tcp_err)
                && tcp_err.to_string().contains("no")
                && tcp_dial_outcome(&tcp_err) == Some(DialOutcome::Err)
        );
        let post = post_tcp_dial(EngineError::from(io::Error::new(
            io::ErrorKind::TimedOut,
            "mse",
        )));
        assert!(!is_pre_handshake(&post) && tcp_dial_outcome(&post) == Some(DialOutcome::Ok));
        assert!(matches!(&post, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut));
        let eof = EngineError::from(io::Error::from(io::ErrorKind::UnexpectedEof));
        assert!(!is_pre_handshake(&eof) && tcp_dial_outcome(&eof).is_none());
        assert!(!is_pre_handshake(&EngineError::ConfigCorrupt));
    }
}
