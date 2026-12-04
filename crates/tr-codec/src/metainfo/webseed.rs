use std::collections::HashSet;

use super::TorrentMetainfo;

pub(crate) const MAX_WEBSEEDS: usize = 256;

/// Parse-state set giving O(1) webseed dedupe.
#[derive(Default)]
pub(crate) struct WebseedSet {
    seen: HashSet<String>,
}

impl WebseedSet {
    pub(crate) fn add(&mut self, tm: &mut TorrentMetainfo, url: &str) -> bool {
        if tm.webseeds.len() >= MAX_WEBSEEDS
            || !crate::url::is_valid(url)
            || !self.seen.insert(url.to_owned())
        {
            return false;
        }
        tm.webseeds.push(url.to_owned());
        true
    }
}
