//! Webseed scheduling over a bounded candidate set, at piece granularity.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Unbounded};
use std::time::Instant as StdInstant;

use crate::bandwidth::WebseedReservation;
use crate::peer::BlockRequest;
use crate::peer::webseed::{Webseed, WebseedErrorReason, WebseedFileSpan};
use crate::session::mediators::WebseedTask;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::state::TorrentEntry;
use crate::torrent::{Torrent, TorrentId, TorrentState};

#[path = "timers_webseed_reservation.rs"]
mod reservation;

const SCAN_PER_CALL: usize = 64;
const PIECES_PER_CALL: u32 = 512;
const BLOCKS_PER_TASK: usize = 32;
const MAX_ACTIVE_TASKS: usize = 8;
const MAX_TORRENT_ACTIVE_TASKS: u16 = 4;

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

#[derive(Default)]
struct WebseedEntry {
    urls: Vec<String>,
    seeds: Vec<(String, Webseed)>,
    next_url: usize,
    generation: u64,
}

#[derive(Default)]
pub struct WebseedState {
    entries: BTreeMap<TorrentId, WebseedEntry>,
    in_flight: BTreeSet<(TorrentId, u32)>,
    active: BTreeMap<TorrentId, u16>,
    piece_cursor: BTreeMap<TorrentId, u32>,
    scan_cursor: Option<TorrentId>,
    rr_cursor: Option<TorrentId>,
    next_task_id: u64,
    pending: Vec<PendingTask>,
    error_deltas: [u64; WebseedErrorReason::COUNT],
}

struct PendingTask {
    task_id: u64,
    torrent: TorrentId,
    ticket: crate::peer::webseed::WebseedTicket,
    url_idx: usize,
    seed_gen: u64,
    blocks: Vec<u32>,
    reservation: Option<WebseedReservation>,
}

impl WebseedState {
    pub fn take_error_deltas(&mut self) -> [u64; 5] {
        std::mem::take(&mut self.error_deltas)
    }

    pub(crate) fn record_error(&mut self, reason: WebseedErrorReason) {
        if let Some(slot) = self.error_deltas.get_mut(reason.index()) {
            *slot = slot.saturating_add(1);
        }
    }

    pub(super) fn task_source(&self, task_id: u64) -> Option<super::PieceSource> {
        let p = self.pending.iter().find(|p| p.task_id == task_id)?;
        let (generation, index) = (p.seed_gen, p.url_idx);
        Some(super::PieceSource::Webseed { generation, index })
    }

    pub(in crate::session) fn piece_checked(
        &mut self,
        torrent: &Torrent,
        source: Option<super::PieceSource>,
        passed: bool,
    ) {
        let mut record_hash = false;
        if let Some(super::PieceSource::Webseed { generation, index }) = source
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

    pub fn next_task(
        &mut self,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        candidates: &BTreeSet<TorrentId>,
        ready: impl Fn(TorrentId) -> bool,
        now: StdInstant,
    ) -> Option<WebseedTask> {
        if self.pending.len() >= MAX_ACTIVE_TASKS {
            return None;
        }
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
        if self.active.get(&id).copied().unwrap_or(0) >= MAX_TORRENT_ACTIVE_TASKS {
            return None;
        }
        let entry = torrents.get(&id).filter(|e| eligible(e))?;
        let meta = entry.torrent.metainfo.as_ref()?;
        let layout = entry.torrent.file_pieces.as_ref()?;
        let state = self.entries.entry(id).or_default();
        if state.urls != meta.webseeds {
            state.urls.clone_from(&meta.webseeds);
            state.seeds = meta
                .webseeds
                .iter()
                .filter_map(|u| {
                    Webseed::from_url(u.clone())
                        .ok()
                        .map(|seed| (u.clone(), seed))
                })
                .collect();
            state.next_url = 0;
            // Task IDs keep increasing even when refresh drops and recreates this entry.
            state.generation = self.next_task_id;
        }
        let seed_gen = state.generation;
        let seed_start = state.next_url.checked_rem(state.seeds.len())?;
        let (url_idx, ticket, url) = (0..state.seeds.len()).find_map(|off| {
            let idx = (seed_start + off) % state.seeds.len();
            let (url, seed) = state.seeds.get_mut(idx)?;
            let ticket = seed.try_start(now)?;
            Some((idx, ticket, url.clone()))
        })?;
        state.next_url = url_idx.wrapping_add(1);
        let geometry = entry.torrent.blocks;
        let pieces = geometry.piece_count();
        let first = self.piece_cursor.get(&id).copied().unwrap_or(0);
        let mut blocks = Vec::with_capacity(BLOCKS_PER_TASK);
        let mut next = first;
        for step in 0..pieces.min(PIECES_PER_CALL) {
            let piece = first.wrapping_add(step).checked_rem(pieces).unwrap_or(0);
            let span = layout.file_span_for_piece(piece);
            let wanted = entry.resume.dnd.is_empty()
                || (span.begin..span.end)
                    .any(|f| !entry.resume.dnd.get(f).copied().unwrap_or(false));
            if !wanted {
                next = piece.wrapping_add(1);
                continue;
            }
            let range = geometry.block_span_for_piece(piece);
            let mut piece_exhausted = true;
            for b in range.begin..range.end {
                let (loc, len) = (geometry.block_loc(b), geometry.block_size_at(b));
                if entry.torrent.completed_blocks.test(b as usize)
                    || self.in_flight.contains(&(id, b))
                    || u64::from(loc.piece_offset) + u64::from(len)
                        > u64::from(geometry.piece_size_at(loc.piece))
                {
                    continue;
                }
                blocks.push((
                    b,
                    BlockRequest {
                        piece: loc.piece,
                        offset: loc.piece_offset,
                        length: len,
                    },
                ));
                if blocks.len() >= BLOCKS_PER_TASK {
                    piece_exhausted = b + 1 >= range.end;
                    break;
                }
            }
            next = if piece_exhausted {
                piece.wrapping_add(1)
            } else {
                piece
            };
            if !piece_exhausted || blocks.len() >= BLOCKS_PER_TASK {
                break;
            }
        }
        self.piece_cursor
            .insert(id, next.checked_rem(pieces).unwrap_or(0));
        if blocks.is_empty() {
            if let Some(seed) = self
                .entries
                .get_mut(&id)
                .and_then(|s| s.seeds.get_mut(url_idx))
            {
                seed.1.cancel(ticket);
            }
            return None;
        }
        for &(b, _) in &blocks {
            self.in_flight.insert((id, b));
        }
        let task_id = self.next_task_id;
        self.next_task_id = self.next_task_id.wrapping_add(1);
        self.pending.push(PendingTask {
            task_id,
            torrent: id,
            ticket,
            url_idx,
            seed_gen,
            blocks: blocks.iter().map(|(b, _)| *b).collect(),
            reservation: None,
        });
        let mut file_indices = Vec::new();
        for &(_, req) in &blocks {
            let mut off = geometry.piece_loc(req.piece, req.offset, 0).byte;
            let end = off.saturating_add(u64::from(req.length));
            while off < end {
                let Some((idx, _)) = layout.file_offset(off) else {
                    break;
                };
                let Some(span) = layout.byte_span_for_file(idx).filter(|s| s.end > off) else {
                    break;
                };
                file_indices.push(idx);
                off = span.end;
            }
        }
        file_indices.sort_unstable();
        file_indices.dedup();
        let file_spans: Vec<WebseedFileSpan> = file_indices
            .into_iter()
            .filter_map(|idx| {
                let file = meta.files.get(idx)?;
                let span = layout
                    .byte_span_for_file(idx)
                    .filter(|s| s.end - s.begin == file.length)?;
                Some(WebseedFileSpan {
                    begin: span.begin,
                    end: span.end,
                    path: file.path.clone(),
                    is_pad: file.is_pad,
                })
            })
            .collect();
        *self.active.entry(id).or_default() += 1;
        Some(WebseedTask {
            task_id,
            torrent: id,
            url_idx,
            url,
            ticket,
            geometry,
            multi_file: meta.files.len() > 1,
            file_spans,
            blocks,
            transferred: 0,
            now_unix: None,
        })
    }
}
