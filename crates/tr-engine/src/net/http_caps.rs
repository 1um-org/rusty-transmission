//! Per-kind HTTP response size caps.

use tr_codec::{BoundedBody, CodecError};

/// What a response is for; each kind has its own body cap.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ResponseKind {
    /// Coalesced piece blocks (up to 1 MiB) plus framing.
    Webseed,
    /// Tracker announce and scrape replies.
    Announce,
    /// Blocklist downloads.
    Blocklist,
    /// Anything else, as before.
    #[default]
    General,
}

impl ResponseKind {
    pub const fn cap(self) -> usize {
        match self {
            Self::Webseed => 1024 * 1024,
            Self::Announce => 4 * 1024 * 1024,
            Self::Blocklist => BoundedBody::MAX_BLOCKLIST_BODY,
            Self::General => BoundedBody::MAX_HTTP_BODY,
        }
    }

    pub(super) fn body(self, data: Vec<u8>) -> Result<BoundedBody, CodecError> {
        BoundedBody::new(data, self.cap())
    }
}

#[cfg(test)]
mod tests {
    use super::ResponseKind;
    use crate::net::http_body::append_capped;

    #[test]
    fn caps_per_kind() {
        assert_eq!(ResponseKind::Webseed.cap(), 1 << 20);
        assert_eq!(ResponseKind::Announce.cap(), 4 << 20);
        assert_eq!(ResponseKind::Blocklist.cap(), 256 << 20);
        assert_eq!(ResponseKind::default().cap(), 64 << 20);
    }

    #[test]
    fn append_respects_cap() {
        let mut data = Vec::new();
        let cap = ResponseKind::Webseed.cap();
        assert!(append_capped(&mut data, &vec![0; cap], cap).is_ok());
        assert!(append_capped(&mut data, b"x", cap).is_err());
        assert!(ResponseKind::Webseed.body(vec![0; cap + 1]).is_err());
    }
}
