//! Coalesced deadlines for the single-owner session reactor.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::time::{Duration, Instant as StdInstant};

use tokio::time::Instant;

use crate::error::EngineError;
use crate::peer::BlockRequest;
use crate::peer::mgr::PeerManager;
use crate::peer::utp::{Mux, UtpEvent, UtpMux};
use crate::peer::webseed::Webseed;
use crate::peer::wire::WireOptions;
use crate::session::init::StartupState;
use crate::session::on_io::on_block_received;
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::torrent::state::TorrentEntry;
use crate::torrent::{TorrentId, TorrentState};

use super::mediators::{WebseedTask, decode_webseed_batch};

pub const MAINTENANCE_INTERVAL: Duration = Duration::from_millis(500);
pub const RECHOKE_INTERVAL: Duration = Duration::from_secs(10);
pub const PEER_INFO_INTERVAL: Duration = Duration::from_secs(60);
pub const SAVE_INTERVAL: Duration = Duration::from_secs(360);

#[derive(Default)]
pub struct TimerPulse {
    pub utp_events: Vec<UtpEvent>,
    pub maintenance: bool,
    pub rechoke: bool,
    pub peer_info: bool,
    pub save: bool,
}

pub struct SessionTimers {
    utp: Instant,
    maintenance: Instant,
    rechoke: Instant,
    peer_info: Instant,
    save: Instant,
    origin: Instant,
}

impl SessionTimers {
    pub fn new(now: Instant, mux: &mut Mux) -> io::Result<Self> {
        Ok(Self {
            utp: now + mux.tick_delay()?,
            maintenance: now + MAINTENANCE_INTERVAL,
            rechoke: now + RECHOKE_INTERVAL,
            peer_info: now + PEER_INFO_INTERVAL,
            save: now + SAVE_INTERVAL,
            origin: now,
        })
    }

    pub fn deadline(&self) -> Instant {
        self.utp
            .min(self.maintenance)
            .min(self.rechoke)
            .min(self.peer_info)
            .min(self.save)
    }

    pub fn utp_millis(&self, now: Instant) -> u64 {
        u64::try_from(now.saturating_duration_since(self.origin).as_millis()).unwrap_or(u64::MAX)
    }

    /// Advance all due timers once, even when the reactor has missed several intervals.
    pub fn advance(&mut self, now: Instant, mux: &mut Mux) -> io::Result<TimerPulse> {
        let utp_events = if self.utp <= now {
            self.utp = now + mux.tick_delay()?;
            mux.tick(self.utp_millis(now));
            mux.drain_events()
        } else {
            Vec::new()
        };
        Ok(TimerPulse {
            utp_events,
            maintenance: due(&mut self.maintenance, now, MAINTENANCE_INTERVAL),
            rechoke: due(&mut self.rechoke, now, RECHOKE_INTERVAL),
            peer_info: due(&mut self.peer_info, now, PEER_INFO_INTERVAL),
            save: due(&mut self.save, now, SAVE_INTERVAL),
        })
    }
}

fn due(deadline: &mut Instant, now: Instant, interval: Duration) -> bool {
    if *deadline > now {
        return false;
    }
    *deadline = now + interval;
    true
}

#[derive(Default)]
pub struct WebseedState {
    entries: BTreeMap<TorrentId, (Vec<String>, Vec<Webseed>, usize)>,
    in_flight: BTreeSet<(TorrentId, u32)>,
    active: Option<TorrentId>,
    rr_cursor: usize,
}

impl WebseedState {
    pub fn sending_to(&self, id: TorrentId) -> u16 {
        u16::from(self.active == Some(id))
    }

    pub fn next_task(
        &mut self,
        torrents: &BTreeMap<TorrentId, TorrentEntry>,
        ready: impl Fn(TorrentId) -> bool,
        now: StdInstant,
    ) -> Option<WebseedTask> {
        self.entries.retain(|id, _| torrents.contains_key(id));
        let ids: Vec<_> = torrents
            .iter()
            .filter(|&(&id, e)| {
                e.torrent.state == TorrentState::Running
                    && !e.flags.is_deleting
                    && e.torrent.has_metadata()
                    && !e.torrent.completed_blocks.has_all()
                    && ready(id)
                    && e.torrent
                        .metainfo
                        .as_ref()
                        .is_some_and(|m| !m.webseeds.is_empty())
            })
            .map(|(&id, _)| id)
            .collect();
        let start = self.rr_cursor.checked_rem(ids.len())?;
        self.rr_cursor = self.rr_cursor.wrapping_add(1);
        for shift in 0..ids.len() {
            let Some(&id) = ids.get((start + shift) % ids.len()) else {
                continue;
            };
            let (Some(entry), Some(meta), Some(layout)) = (
                torrents.get(&id),
                torrents.get(&id).and_then(|e| e.torrent.metainfo.as_ref()),
                torrents
                    .get(&id)
                    .and_then(|e| e.torrent.file_pieces.as_ref()),
            ) else {
                continue;
            };
            let state = self.entries.entry(id).or_default();
            if state.0 != meta.webseeds {
                state.0.clone_from(&meta.webseeds);
                state.1 = meta
                    .webseeds
                    .iter()
                    .filter_map(|u| Webseed::from_url(u.clone()).ok())
                    .collect();
                state.2 = 0;
            }
            let Some(seed_start) = state.2.checked_rem(state.1.len()) else {
                continue;
            };
            let picked = (0..state.1.len()).find_map(|off| {
                let idx = (seed_start + off) % state.1.len();
                let ticket = state.1.get_mut(idx)?.try_start(now)?;
                Some((idx, ticket, meta.webseeds.get(idx).cloned()))
            });
            let Some((url_idx, ticket, Some(url))) = picked else {
                continue;
            };
            state.2 = url_idx.wrapping_add(1);
            let geometry = entry.torrent.blocks;
            let blocks: Vec<_> = (0..geometry.block_count())
                .rev()
                .filter(|&b| {
                    !entry.torrent.completed_blocks.test(b as usize)
                        && !self.in_flight.contains(&(id, b))
                })
                .filter_map(|b| {
                    let loc = geometry.block_loc(b);
                    let len = geometry.block_size_at(b);
                    let span = layout.file_span_for_piece(loc.piece);
                    let wanted = entry.resume.dnd.is_empty()
                        || (span.begin..span.end)
                            .any(|f| !entry.resume.dnd.get(f).copied().unwrap_or(false));
                    (wanted
                        && u64::from(loc.piece_offset) + u64::from(len)
                            <= u64::from(geometry.piece_size_at(loc.piece)))
                    .then_some((
                        b,
                        BlockRequest {
                            piece: loc.piece,
                            offset: loc.piece_offset,
                            length: len,
                        },
                    ))
                })
                .take(8)
                .collect();
            if blocks.is_empty() {
                if let Some(seed) = state.1.get_mut(url_idx) {
                    seed.cancel(ticket);
                }
                continue;
            }
            for &(b, _) in &blocks {
                self.in_flight.insert((id, b));
            }
            self.active = Some(id);
            return Some(WebseedTask {
                torrent: id,
                url_idx,
                url,
                ticket,
                geometry,
                layout: layout.clone(),
                files: meta.files.clone(),
                blocks,
            });
        }
        None
    }

    pub fn finish_task(&mut self, task: &WebseedTask, ok: bool, now: StdInstant) {
        self.active = None;
        for &(b, _) in &task.blocks {
            self.in_flight.remove(&(task.torrent, b));
        }
        if let Some((_, seeds, _)) = self.entries.get_mut(&task.torrent)
            && let Some(seed) = seeds.get_mut(task.url_idx)
        {
            seed.finish(task.ticket, ok, now);
        }
    }
}

pub(crate) fn apply_webseed_blocks(
    task: WebseedTask,
    result: Result<Vec<u8>, EngineError>,
    webseeds: &mut WebseedState,
    book: &mut PeerBook,
    net: (&mut PeerManager, &mut StartupState, bool),
    timing: (WireOptions, i64),
) -> Option<(TorrentId, Vec<u32>)> {
    let (manager, state, has_layout) = net;
    let (options, now_ms) = timing;
    webseeds.finish_task(&task, result.is_ok(), StdInstant::now());
    let blocks = decode_webseed_batch(&result.ok()?).ok()?;
    let entry = state.torrents.torrents.get_mut(&task.torrent)?;
    if entry.torrent.state != TorrentState::Running || entry.flags.is_deleting || !has_layout {
        return None;
    }
    let (mut pieces, mut cancel) = (Vec::new(), Vec::new());
    let before = entry.resume.downloaded.unwrap_or_default();
    for (idx, data) in blocks {
        if entry.torrent.completed_blocks.test(idx as usize) {
            continue;
        }
        if state
            .cache
            .insert_block(&mut state.blocks, task.torrent.0, idx, data)
            .is_err()
        {
            break;
        }
        if let Ok(ready) = on_block_received(entry, idx) {
            pieces.extend(ready);
            cancel.push(idx);
        }
    }
    let delta = entry
        .resume
        .downloaded
        .unwrap_or_default()
        .saturating_sub(before);
    if delta > 0 {
        entry.torrent.mark_changed(now_ms / 1000);
        state.stats.add_downloaded(delta);
    }
    let mut control = PeerControl {
        manager,
        bandwidth: &mut state.bandwidth,
        pool: &mut state.blocks,
    };
    let now_u64 = now_ms.max(0) as u64;
    for idx in cancel {
        let _ = book.cancel_download_block(&mut control, task.torrent, idx, options, now_u64);
    }
    Some((task.torrent, pieces))
}
