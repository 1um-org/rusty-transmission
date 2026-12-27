//! Hash outcomes and bounded refresh of the candidate set.

use super::*;
use crate::session::timers::PieceSource;

impl WebseedState {
    pub(in crate::session) fn piece_checked(
        &mut self,
        torrent: &Torrent,
        source: Option<PieceSource>,
        passed: bool,
    ) {
        let mut record_hash = false;
        if let Some(PieceSource::Webseed { generation, index }) = source
            && let Some(entry) = self.entries.get_mut(&torrent.id)
            && entry.generation == generation
            && (torrent.metainfo.as_ref()).is_some_and(|m| m.webseeds == entry.urls)
            && let Some((_, seed)) = entry.seeds.get_mut(index)
        {
            record_hash = !passed;
            seed.piece_checked(passed, StdInstant::now());
        }
        if record_hash {
            self.record_error(WebseedErrorReason::Hash);
        }
    }

    pub fn sending_to(&self, id: TorrentId) -> u16 {
        self.active.get(&id).copied().unwrap_or(0).min(1)
    }

    /// Bounded incremental refresh of the candidate set: at most `SCAN_PER_CALL` torrents.
    pub fn refresh(
        &mut self,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        candidates: &mut BTreeSet<TorrentId>,
    ) {
        candidates.retain(|id| torrents.contains_key(id));
        let used = |id: &TorrentId| candidates.contains(id) || self.active.contains_key(id);
        // The last pieces may still fail their hash, which must find the seed to pause it.
        let open = |t: &Torrent| t.state == TorrentState::Running && !t.checked_pieces.has_all();
        self.entries
            .retain(|id, _| used(id) || torrents.get(id).is_some_and(|e| open(&e.torrent)));
        self.piece_cursor.retain(|id, _| used(id));
        let lower = self.scan_cursor.map_or(Unbounded, Excluded);
        let (mut last, mut seen) = (None, 0);
        for (&id, entry) in torrents.range((lower, Unbounded)).take(SCAN_PER_CALL) {
            if eligible(entry) {
                candidates.insert(id);
            } else {
                candidates.remove(&id);
            }
            (last, seen) = (Some(id), seen + 1);
        }
        self.scan_cursor = if seen < SCAN_PER_CALL { None } else { last };
    }
}
