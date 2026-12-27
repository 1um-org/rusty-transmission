//! Per-category HTTP quotas.

use super::{MAX_TOTAL, Operation};
use crate::session::actor::actor_network::HttpInFlight;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::session::actor::actor_fetch) enum Category {
    Tracker,
    Webseed,
    Metainfo,
    Other,
}

impl Operation {
    pub(in crate::session::actor::actor_fetch) fn category(&self) -> Category {
        match self {
            Self::Tracker(_) => Category::Tracker,
            Self::Webseed(_) => Category::Webseed,
            Self::Metainfo(..) => Category::Metainfo,
            Self::GlobalIp(..) | Self::Port(..) | Self::Blocklist(_) => Category::Other,
        }
    }
}

impl HttpInFlight {
    fn slot(&mut self, category: Category) -> (&mut usize, usize) {
        match category {
            Category::Tracker => (&mut self.tracker, 64),
            Category::Webseed => (&mut self.webseed, 8),
            Category::Metainfo => (&mut self.metainfo, 4),
            Category::Other => (&mut self.other, 4),
        }
    }

    pub(super) fn has_room(&mut self, category: Category) -> bool {
        let total = self.total < MAX_TOTAL;
        let (count, cap) = self.slot(category);
        total && *count < cap
    }

    pub(super) fn enter(&mut self, category: Category) {
        self.total += 1;
        *self.slot(category).0 += 1;
    }

    pub(super) fn leave(&mut self, category: Category) {
        self.total = self.total.saturating_sub(1);
        let count = self.slot(category).0;
        *count = count.saturating_sub(1);
    }
}
