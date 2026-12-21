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
    InvalidResponse,
    PrivacyBlocked,
    TrackerRejected,
    RequestFailed,
}

fn is_leading_http_code(lower: &str, digit: u8) -> bool {
    let b = lower.as_bytes();
    b.len() >= 3
        && b.first() == Some(&digit)
        && b.get(1).is_some_and(u8::is_ascii_digit)
        && b.get(2).is_some_and(u8::is_ascii_digit)
        && b.get(3).is_none_or(|c| matches!(*c, b' ' | b':' | b')'))
}

fn has_http_code(lower: &str, digit: u8) -> bool {
    lower.split_whitespace().any(|tok| {
        let trimmed = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let b = trimmed.as_bytes();
        b.len() == 3
            && b.first() == Some(&digit)
            && b.get(1).is_some_and(u8::is_ascii_digit)
            && b.get(2).is_some_and(u8::is_ascii_digit)
    })
}

impl TrackerErrorKind {
    pub(in crate::session) fn classify(message: Option<&str>) -> Self {
        let Some(message) = message else {
            return Self::RequestFailed;
        };
        let lower = message.to_ascii_lowercase();
        let any = |xs: &[&str]| xs.iter().any(|s| lower.contains(s));
        if any(&["unregistered torrent", "torrent not registered"]) {
            Self::UnregisteredTorrent
        } else if (lower.contains("scrape") && lower.contains("too long"))
            || any(&["uri too long", "get string too long", "414"])
        {
            Self::ScrapeTooLong
        } else if lower == "400" || lower.starts_with("400 ") || lower.contains("bad request") {
            Self::BadRequest
        } else if lower.contains("http_4xx") || is_leading_http_code(&lower, b'4') {
            Self::Http4xx
        } else if lower.contains("http_5xx") || is_leading_http_code(&lower, b'5') {
            Self::Http5xx
        } else if lower.contains("http_other") {
            Self::InvalidResponse
        } else if any(&["timed out", "timeout", "deadline has elapsed"]) {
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
        } else if has_http_code(&lower, b'4') {
            Self::Http4xx
        } else if has_http_code(&lower, b'5') {
            Self::Http5xx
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
            Self::UnregisteredTorrent
            | Self::PrivacyBlocked
            | Self::TrackerRejected
            | Self::RequestFailed => TrackerOutcomeReason::Reject,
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
        let cases = [
            (
                Some("Unregistered torrent"),
                E::UnregisteredTorrent,
                R::Reject,
            ),
            (
                Some("414 URI Too Long (http_4xx)"),
                E::ScrapeTooLong,
                R::Http4xx,
            ),
            (Some("operation timed out"), E::TimedOut, R::Timeout),
            (Some("deadline has elapsed"), E::TimedOut, R::Timeout),
            (
                Some("400 Bad Request (http_4xx)"),
                E::BadRequest,
                R::Http4xx,
            ),
            (
                Some("408 Request Timeout (http_4xx)"),
                E::Http4xx,
                R::Http4xx,
            ),
            (Some("418 I'm a teapot (http_4xx)"), E::Http4xx, R::Http4xx),
            (
                Some("503 Service Unavailable (http_5xx)"),
                E::Http5xx,
                R::Http5xx,
            ),
            (
                Some("504 Gateway Timeout (http_5xx)"),
                E::Http5xx,
                R::Http5xx,
            ),
            (
                Some("204 No Content (http_other)"),
                E::InvalidResponse,
                R::Malformed,
            ),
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
            (Some("connection refused"), E::ConnectionFailed, R::Tcp),
            (
                Some("invalid bencode decode"),
                E::InvalidResponse,
                R::Malformed,
            ),
            (
                Some("blocked by SSRF privacy policy"),
                E::PrivacyBlocked,
                R::Reject,
            ),
            (Some("opaque error"), E::RequestFailed, R::Reject),
            (None, E::RequestFailed, R::Reject),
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
}
