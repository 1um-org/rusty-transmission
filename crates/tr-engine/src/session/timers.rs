//! Coalesced deadlines for the single-owner session reactor.

use std::io;
use std::time::{Duration, Instant as StdInstant};

use tokio::time::Instant;

use crate::error::EngineError;
use crate::peer::mgr::PeerManager;
use crate::peer::utp::{Mux, UtpEvent, UtpMux};
use crate::peer::wire::WireOptions;
use crate::session::init::StartupState;
use crate::session::on_io::on_block_received;
use crate::session::on_peer::{PeerBook, PeerControl};
use crate::torrent::{TorrentId, TorrentState};

use super::mediators::{WebseedTask, decode_webseed_batch};

pub const MAINTENANCE_INTERVAL: Duration = Duration::from_millis(500);
pub const PEER_TICK_INTERVAL: Duration = Duration::from_secs(1);
pub const RECHOKE_INTERVAL: Duration = Duration::from_secs(10);
pub const PEER_INFO_INTERVAL: Duration = Duration::from_secs(60);
pub const SAVE_INTERVAL: Duration = Duration::from_secs(360);

#[derive(Default)]
pub struct TimerPulse {
    pub utp_events: Vec<UtpEvent>,
    pub maintenance: bool,
    pub peer_tick: bool,
    pub rechoke: bool,
    pub peer_info: bool,
    pub save: bool,
}

pub struct SessionTimers {
    utp: Instant,
    maintenance: Instant,
    peer_tick: Instant,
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
            peer_tick: now + PEER_TICK_INTERVAL,
            rechoke: now + RECHOKE_INTERVAL,
            peer_info: now + PEER_INFO_INTERVAL,
            save: now + SAVE_INTERVAL,
            origin: now,
        })
    }

    pub fn deadline(&self) -> Instant {
        self.utp
            .min(self.maintenance)
            .min(self.peer_tick)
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
            peer_tick: due(&mut self.peer_tick, now, PEER_TICK_INTERVAL),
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
    let next = *deadline + interval;
    *deadline = if next > now + interval / 4 {
        next
    } else {
        now + interval
    };
    true
}

#[path = "timers_webseed.rs"]
mod webseed;
pub use webseed::WebseedState;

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
