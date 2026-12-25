//! Structured tracker failure classification and bounded telemetry reason mapping.

use crate::discovery::telemetry::TrackerOutcomeReason;

/// Structured tracker failure classification (`C11-37`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::session) enum TrackerErrorKind {
    UnregisteredTorrent,
    ScrapeTooLong,
    TimedOut,
    BadRequest,
    Http4xx,
    Http5xx,
    DnsFailed,
    TlsFailed,
    ConnectionFailed,
    UdpSend,
    InvalidResponse,
    PrivacyBlocked,
    TrackerRejected,
    RequestFailed,
}

impl TrackerErrorKind {
    pub(super) fn http(
        error: &crate::error::EngineError,
        status: Option<http::StatusCode>,
    ) -> Self {
        use crate::error::EngineError as Error;
        use http::StatusCode as Code;
        use std::io::ErrorKind as Io;
        if let Some(code) = status {
            return match code {
                Code::BAD_REQUEST => Self::BadRequest,
                Code::URI_TOO_LONG => Self::ScrapeTooLong,
                _ if code.is_client_error() => Self::Http4xx,
                _ if code.is_server_error() => Self::Http5xx,
                _ => Self::InvalidResponse,
            };
        }
        match error {
            Error::PrivacyBlocked(_) => Self::PrivacyBlocked,
            Error::TlsCpuFloor => Self::TlsFailed,
            Error::InvalidUrl(_) => Self::RequestFailed,
            Error::Codec(_) => Self::InvalidResponse,
            Error::ProxyRejected(_) => Self::ConnectionFailed,
            Error::Io(io)
                if io
                    .get_ref()
                    .is_some_and(|e| e.is::<crate::net::dns::LookupError>()) =>
            {
                Self::DnsFailed
            }
            Error::Io(io) if io.kind() == Io::WouldBlock => Self::RequestFailed,
            Error::Io(io) if io.kind() == Io::TimedOut => Self::TimedOut,
            Error::Io(io) if io.kind() == Io::AddrNotAvailable => Self::ConnectionFailed,
            _ => Self::classify(Some(&error.to_string())),
        }
    }

    pub(in crate::session) fn classify(message: Option<&str>) -> Self {
        let Some(message) = message else {
            return Self::RequestFailed;
        };
        let lower = message.to_ascii_lowercase();
        let any = |xs: &[&str]| xs.iter().any(|s| lower.contains(s));
        // Only a decoded tracker response can reject a torrent or change scrape limits.
        // A transport diagnostic (e.g. a host, port or OS error) carries no HTTP status.
        if any(&["timed out", "timeout", "deadline has elapsed"]) {
            Self::TimedOut
        } else if any(&["privacy", "ssrf", "blocked"]) {
            Self::PrivacyBlocked
        } else if any(&["tls", "ssl", "certificate", "ca bundle", "handshake"]) {
            Self::TlsFailed
        } else if any(&[
            "dns",
            "resolve",
            "lookup address",
            "nodename",
            "name or service",
        ]) {
            Self::DnsFailed
        } else if any(&[
            "connection",
            "refused",
            "unreachable",
            "reset",
            "broken pipe",
            "proxy rejected",
            "no http address",
        ]) {
            Self::ConnectionFailed
        } else if any(&[
            "invalid",
            "parse",
            "decode",
            "malformed",
            "unexpected eof",
            "incomplete message",
            "exceeds",
            "unsupported http",
        ]) {
            Self::InvalidResponse
        } else {
            Self::RequestFailed
        }
    }

    /// Classifies a protocol-level rejection returned by the tracker itself (HTTP 200 or UDP err).
    pub(in crate::session) fn classify_tracker_failure(message: Option<&str>) -> Self {
        let Some(message) = message else {
            return Self::TrackerRejected;
        };
        let lower = message.to_ascii_lowercase();
        if lower.contains("unregistered torrent") || lower.contains("torrent not registered") {
            Self::UnregisteredTorrent
        } else if (lower.contains("scrape") && lower.contains("too long"))
            || lower.contains("uri too long")
            || lower.contains("get string too long")
        {
            Self::ScrapeTooLong
        } else if lower.contains("bad request") {
            Self::BadRequest
        } else {
            Self::TrackerRejected
        }
    }

    pub(in crate::session) const fn outcome_reason(self) -> TrackerOutcomeReason {
        match self {
            Self::DnsFailed => TrackerOutcomeReason::Dns,
            Self::ConnectionFailed => TrackerOutcomeReason::Tcp,
            Self::TlsFailed => TrackerOutcomeReason::Tls,
            Self::TimedOut => TrackerOutcomeReason::Timeout,
            Self::BadRequest | Self::ScrapeTooLong | Self::Http4xx => TrackerOutcomeReason::Http4xx,
            Self::Http5xx => TrackerOutcomeReason::Http5xx,
            Self::InvalidResponse => TrackerOutcomeReason::Malformed,
            Self::UnregisteredTorrent | Self::TrackerRejected => TrackerOutcomeReason::Reject,
            Self::PrivacyBlocked => TrackerOutcomeReason::Privacy,
            Self::RequestFailed => TrackerOutcomeReason::Local,
            Self::UdpSend => TrackerOutcomeReason::UdpSend,
        }
    }

    pub(in crate::session) const fn as_str(self) -> &'static str {
        match self {
            Self::UnregisteredTorrent => "unregistered torrent",
            Self::ScrapeTooLong => "scrape too long",
            Self::TimedOut => "tracker request timed out",
            Self::BadRequest => "bad request",
            Self::Http4xx => "tracker returned HTTP 4xx error",
            Self::Http5xx => "tracker returned HTTP 5xx error",
            Self::DnsFailed => "could not resolve tracker host",
            Self::TlsFailed => "tracker TLS handshake failed",
            Self::ConnectionFailed => "could not connect to tracker",
            Self::UdpSend => "could not send tracker datagram",
            Self::InvalidResponse => "invalid tracker response",
            Self::PrivacyBlocked => "tracker blocked by privacy policy",
            Self::TrackerRejected => "tracker rejected request",
            Self::RequestFailed => "tracker request failed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TrackerErrorKind as E;
    use crate::discovery::telemetry::TrackerOutcomeReason as R;

    #[test]
    fn tracker_error_kind_classifies_all_failure_categories() {
        use http::StatusCode as Code;
        let opaque = std::io::Error::other("DNS timeout 414").into();
        for (status, expected, reason) in [
            (Code::BAD_REQUEST, E::BadRequest, R::Http4xx),
            (Code::URI_TOO_LONG, E::ScrapeTooLong, R::Http4xx),
            (Code::REQUEST_TIMEOUT, E::Http4xx, R::Http4xx),
            (Code::IM_A_TEAPOT, E::Http4xx, R::Http4xx),
            (Code::SERVICE_UNAVAILABLE, E::Http5xx, R::Http5xx),
            (Code::GATEWAY_TIMEOUT, E::Http5xx, R::Http5xx),
            (Code::NO_CONTENT, E::InvalidResponse, R::Malformed),
        ] {
            let got = E::http(&opaque, Some(status));
            assert_eq!((got, got.outcome_reason()), (expected, reason), "{status}");
        }
        let cases = [
            (Some("unregistered torrent"), E::RequestFailed, R::Local),
            (Some("port 414"), E::RequestFailed, R::Local),
            (Some("operation timed out"), E::TimedOut, R::Timeout),
            (Some("deadline has elapsed"), E::TimedOut, R::Timeout),
            (
                Some("TLS handshake failed: unknown issuer"),
                E::TlsFailed,
                R::Tls,
            ),
            (
                Some("DNS lookup failed: nodename not known"),
                E::DnsFailed,
                R::Dns,
            ),
            (Some("DNS lookup failed: 41401"), E::DnsFailed, R::Dns),
            (Some("connection refused"), E::ConnectionFailed, R::Tcp),
            (
                Some("invalid bencode decode"),
                E::InvalidResponse,
                R::Malformed,
            ),
            (
                Some("blocked by SSRF privacy policy"),
                E::PrivacyBlocked,
                R::Privacy,
            ),
            (Some("opaque error"), E::RequestFailed, R::Local),
            (None, E::RequestFailed, R::Local),
        ];
        for (input, expected, reason) in cases {
            let got = E::classify(input);
            assert_eq!((got, got.outcome_reason()), (expected, reason), "{input:?}");
        }
        assert_eq!(
            E::classify_tracker_failure(Some("Invalid passkey")),
            E::TrackerRejected
        );
        assert_eq!(
            E::classify_tracker_failure(Some("Unregistered torrent")),
            E::UnregisteredTorrent
        );
    }

    #[tokio::test]
    async fn disabled_family_answer_is_cached_and_is_a_connection_failure() {
        use crate::net::{dns, telemetry::NetCounters};
        let handle = crate::seams::DnsHandle::new(1, 2);
        let (host, mut net) = ("2001:db8::1", NetCounters::default());
        for expected in [(0, 1, 0), (1, 1, 0)] {
            let got = dns::resolve_counted(&handle, host, 6969, false, &mut net).await;
            assert_eq!((net.dns_hits, net.dns_misses, net.dns_err), expected);
            let kind = got.err().map(|error| E::http(&error, None));
            assert_eq!(kind, Some(E::ConnectionFailed));
        }
        assert!(handle.cached(host, 6969).is_some());
        let mut pool = crate::spawner::DnsProcPool::new(1);
        let got = dns::resolve_counting(&mut pool, host, 6969, false, &mut net).await;
        assert!(got.is_err());
        assert_eq!((net.dns_misses, net.dns_err), (2, 0));
    }
}
