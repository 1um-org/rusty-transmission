//! Tracker job envelope that tracks when a request really reached the network.

use std::time::Instant;

use crate::discovery::announcer::{DueAnnounce, DueScrape};

/// Network-dispatch stamp: `None` until the HTTP pump or UDP tracker actually sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::session::actor) struct Dispatched(Option<Instant>);

impl Dispatched {
    pub(in crate::session::actor) const fn pending() -> Self {
        Self(None)
    }

    /// Whole milliseconds since dispatch; `None` when the request never left the process.
    pub(in crate::session::actor) fn latency_ms(self) -> Option<u64> {
        let at = self.0?;
        Some(u64::try_from(at.elapsed().as_millis()).unwrap_or(u64::MAX))
    }
}

pub(in crate::session::actor) enum TrackerJob {
    Announce(DueAnnounce, Dispatched),
    Scrape(DueScrape, Dispatched),
}

impl TrackerJob {
    pub(in crate::session::actor) fn url(&self) -> &str {
        match self {
            Self::Announce(announce, _) => &announce.url,
            Self::Scrape(scrape, _) => &scrape.url,
        }
    }

    /// Starts the latency clock; call exactly when the request is handed to the network.
    pub(in crate::session::actor) fn mark_sent(&mut self) {
        let (Self::Announce(_, sent) | Self::Scrape(_, sent)) = self;
        if sent.0.is_none() {
            *sent = Dispatched(Some(Instant::now()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latency_exists_only_after_dispatch() {
        assert_eq!(Dispatched::pending().latency_ms(), None);
        assert!(Dispatched(Some(Instant::now())).latency_ms().is_some());
    }
}
