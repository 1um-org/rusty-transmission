//! Webseed scheduling over a bounded candidate set, at piece granularity.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Unbounded};
use std::time::Instant as StdInstant;

use crate::bandwidth::WebseedReservation;
use crate::peer::BlockRequest;
use crate::peer::webseed::Webseed;
use crate::session::mediators::WebseedTask;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::state::TorrentEntry;
use crate::torrent::{TorrentId, TorrentState};

#[path = "timers_webseed_reservation.rs"]
mod reservation;

const SCAN_PER_CALL: usize = 64;
const PIECES_PER_CALL: u32 = 512;
const BLOCKS_PER_TASK: usize = 32;

fn eligible(e: &TorrentEntry) -> bool {
    e.torrent.state == TorrentState::Running
        && !e.flags.is_deleting
        && e.torrent.has_metadata()
        && completeness(e) == Completeness::Leech
        && !e.torrent.completed_blocks.has_all()
        && e.torrent
            .metainfo
            .as_ref()
            .is_some_and(|m| !m.webseeds.is_empty())
}

type WebseedEntry = (Vec<String>, Vec<(String, Webseed)>, usize);

#[derive(Default)]
pub struct WebseedState {
    entries: BTreeMap<TorrentId, WebseedEntry>,
    in_flight: BTreeSet<(TorrentId, u32)>,
    active: BTreeMap<TorrentId, u16>,
    piece_cursor: BTreeMap<TorrentId, u32>,
    scan_cursor: Option<TorrentId>,
    rr_cursor: Option<TorrentId>,
    pending: Vec<PendingTask>,
}

struct PendingTask {
    torrent: TorrentId,
    ticket: crate::peer::webseed::WebseedTicket,
    url_idx: usize,
    blocks: Vec<u32>,
    reservation: Option<WebseedReservation>,
}

impl WebseedState {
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
        self.entries.retain(|id, _| candidates.contains(id));
        self.piece_cursor.retain(|id, _| candidates.contains(id));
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

    pub fn next_task(
        &mut self,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        candidates: &BTreeSet<TorrentId>,
        ready: impl Fn(TorrentId) -> bool,
        now: StdInstant,
    ) -> Option<WebseedTask> {
        let ids: Vec<TorrentId> = match self.rr_cursor {
            Some(c) => candidates
                .range((Excluded(c), Unbounded))
                .chain(candidates.range(..=c))
                .copied()
                .collect(),
            None => candidates.iter().copied().collect(),
        };
        for id in ids {
            if !ready(id) {
                continue;
            }
            if let Some(task) = self.task_for(torrents, id, now) {
                self.rr_cursor = Some(id);
                return Some(task);
            }
        }
        None
    }

    fn task_for(
        &mut self,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        id: TorrentId,
        now: StdInstant,
    ) -> Option<WebseedTask> {
        let entry = torrents.get(&id).filter(|e| eligible(e))?;
        let meta = entry.torrent.metainfo.as_ref()?;
        let layout = entry.torrent.file_pieces.as_ref()?;
        let state = self.entries.entry(id).or_default();
        if state.0 != meta.webseeds {
            state.0.clone_from(&meta.webseeds);
            state.1 = meta
                .webseeds
                .iter()
                .filter_map(|u| {
                    Webseed::from_url(u.clone())
                        .ok()
                        .map(|seed| (u.clone(), seed))
                })
                .collect();
            state.2 = 0;
        }
        let seed_start = state.2.checked_rem(state.1.len())?;
        let (url_idx, ticket, url) = (0..state.1.len()).find_map(|off| {
            let idx = (seed_start + off) % state.1.len();
            let (url, seed) = state.1.get_mut(idx)?;
            let ticket = seed.try_start(now)?;
            Some((idx, ticket, url.clone()))
        })?;
        state.2 = url_idx.wrapping_add(1);
        let geometry = entry.torrent.blocks;
        let pieces = geometry.piece_count();
        let first = self.piece_cursor.get(&id).copied().unwrap_or(0);
        let mut blocks: Vec<(u32, BlockRequest)> = Vec::new();
        let mut next = first;
        for step in 0..pieces.min(PIECES_PER_CALL) {
            let piece = first.wrapping_add(step).checked_rem(pieces).unwrap_or(0);
            next = piece.wrapping_add(1);
            let span = layout.file_span_for_piece(piece);
            let wanted = entry.resume.dnd.is_empty()
                || (span.begin..span.end)
                    .any(|f| !entry.resume.dnd.get(f).copied().unwrap_or(false));
            if !wanted {
                continue;
            }
            let range = geometry.block_span_for_piece(piece);
            for b in range.begin..range.end {
                let (loc, len) = (geometry.block_loc(b), geometry.block_size_at(b));
                if entry.torrent.completed_blocks.test(b as usize)
                    || self.in_flight.contains(&(id, b))
                    || u64::from(loc.piece_offset) + u64::from(len)
                        > u64::from(geometry.piece_size_at(loc.piece))
                {
                    continue;
                }
                let (piece, offset, length) = (loc.piece, loc.piece_offset, len);
                blocks.push((
                    b,
                    BlockRequest {
                        piece,
                        offset,
                        length,
                    },
                ));
            }
            if blocks.len() >= BLOCKS_PER_TASK {
                break;
            }
        }
        self.piece_cursor
            .insert(id, next.checked_rem(pieces).unwrap_or(0));
        if blocks.is_empty() {
            if let Some(seed) = self.entries.get_mut(&id).and_then(|s| s.1.get_mut(url_idx)) {
                seed.1.cancel(ticket);
            }
            return None;
        }
        for &(b, _) in &blocks {
            self.in_flight.insert((id, b));
        }
        self.pending.push(PendingTask {
            torrent: id,
            ticket,
            url_idx,
            blocks: blocks.iter().map(|(b, _)| *b).collect(),
            reservation: None,
        });
        *self.active.entry(id).or_default() += 1;
        Some(WebseedTask {
            torrent: id,
            url_idx,
            url,
            ticket,
            geometry,
            layout: layout.clone(),
            files: meta.files.clone(),
            blocks,
            transferred: 0,
        })
    }
}
