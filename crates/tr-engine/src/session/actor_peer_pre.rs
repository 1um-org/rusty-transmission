//! Marks transport-dial failures so they are not counted as MSE/handshake failures.

use std::{error::Error, fmt, io};

use crate::error::EngineError;

#[derive(Debug)]
struct PreHandshake(String);

impl fmt::Display for PreHandshake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for PreHandshake {}

/// Tags a TCP/uTP/proxy connect error; the I/O kind (e.g. `TimedOut`) is preserved.
pub(in crate::session::actor) fn pre_handshake(error: EngineError) -> EngineError {
    let kind = match &error {
        EngineError::Io(e) => e.kind(),
        _ => io::ErrorKind::Other,
    };
    EngineError::Io(io::Error::new(kind, PreHandshake(error.to_string())))
}

pub(in crate::session::actor) fn is_pre_handshake(error: &EngineError) -> bool {
    matches!(error, EngineError::Io(e) if e.get_ref().is_some_and(|inner| inner.is::<PreHandshake>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dial_errors_are_tagged_and_handshake_errors_are_not() {
        let timeout = EngineError::from(io::Error::new(io::ErrorKind::TimedOut, "slow"));
        let tagged = pre_handshake(timeout);
        assert!(is_pre_handshake(&tagged));
        assert!(matches!(&tagged, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut));
        let proxy = pre_handshake(EngineError::ProxyRejected("no".into()));
        assert!(is_pre_handshake(&proxy) && proxy.to_string().contains("no"));
        let eof = EngineError::from(io::Error::from(io::ErrorKind::UnexpectedEof));
        assert!(!is_pre_handshake(&eof));
        assert!(!is_pre_handshake(&EngineError::ConfigCorrupt));
    }
}
