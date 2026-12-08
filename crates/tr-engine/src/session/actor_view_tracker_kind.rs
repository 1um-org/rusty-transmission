//! Structured tracker failure classification.

/// Structured tracker failure classification (`C11-37`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::session) enum TrackerErrorKind {
    UnregisteredTorrent,
    ScrapeTooLong,
    TimedOut,
    BadRequest,
    HttpError,
    ConnectionFailed,
    InvalidResponse,
    PrivacyBlocked,
    RequestFailed,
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
        } else if any(&["timed out", "timeout"]) {
            Self::TimedOut
        } else if lower == "400" || any(&["bad request", "400 "]) {
            Self::BadRequest
        } else if any(&["privacy", "ssrf", "blocked"]) {
            Self::PrivacyBlocked
        } else if any(&["connection", "refused", "unreachable", "dns", "resolve"]) {
            Self::ConnectionFailed
        } else if any(&["invalid", "parse", "decode"]) {
            Self::InvalidResponse
        } else if any(&["403", "404", "429", "500", "502", "503", "504"]) {
            Self::HttpError
        } else {
            Self::RequestFailed
        }
    }

    pub(in crate::session) const fn as_str(self) -> &'static str {
        match self {
            Self::UnregisteredTorrent => "unregistered torrent",
            Self::ScrapeTooLong => "scrape too long",
            Self::TimedOut => "tracker request timed out",
            Self::BadRequest => "bad request",
            Self::HttpError => "tracker returned HTTP error",
            Self::ConnectionFailed => "could not connect to tracker",
            Self::InvalidResponse => "invalid tracker response",
            Self::PrivacyBlocked => "tracker blocked by privacy policy",
            Self::RequestFailed => "tracker request failed",
        }
    }
}
