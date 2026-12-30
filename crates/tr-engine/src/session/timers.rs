//! Coalesced deadlines for the single-owner session reactor.

use std::io;
use std::time::Duration;

use tokio::time::Instant;

use crate::error::EngineError;
use crate::peer::utp::{Mux, UtpEvent, UtpMux};
use crate::session::init::StartupState;
use crate::torrent::TorrentState;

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
    utp: Option<Instant>,
    maintenance: Instant,
    peer_tick: Instant,
    rechoke: Instant,
    peer_info: Instant,
    save: Instant,
    origin: Instant,
}

impl SessionTimers {
    pub fn new(now: Instant, mux: &mut Mux) -> io::Result<Self> {
        let utp = (mux.connection_count() > 0)
            .then(|| mux.tick_delay().map(|d| now + d))
            .transpose()?;
        Ok(Self {
            utp,
            maintenance: now + MAINTENANCE_INTERVAL,
            peer_tick: now + PEER_TICK_INTERVAL,
            rechoke: now + RECHOKE_INTERVAL,
            peer_info: now + PEER_INFO_INTERVAL,
            save: now + SAVE_INTERVAL,
            origin: now,
        })
    }

    pub fn deadline(&self) -> Instant {
        let t = self
            .maintenance
            .min(self.peer_tick)
            .min(self.rechoke)
            .min(self.peer_info)
            .min(self.save);
        self.utp.map_or(t, |u| u.min(t))
    }

    /// Pulls the next periodic save to at most one second from `now`; never moves it later.
    pub fn save_soon(&mut self, now: Instant) {
        self.save = self.save.min(now + Duration::from_secs(1));
    }

    pub fn has_utp(&self) -> bool {
        self.utp.is_some()
    }

    pub fn sync_utp(&mut self, now: Instant, mux: &mut Mux) -> io::Result<()> {
        if mux.connection_count() == 0 {
            self.utp = None;
        } else if self.utp.is_none() {
            self.utp = Some(now + mux.tick_delay()?);
        }
        Ok(())
    }

    pub fn utp_millis(&self, now: Instant) -> u64 {
        u64::try_from(now.saturating_duration_since(self.origin).as_millis()).unwrap_or(u64::MAX)
    }

    pub fn origin(&self) -> Instant {
        self.origin
    }

    /// Keeps the clock origin and the next save of the timers a rebind replaces.
    pub fn continue_from(&mut self, old: &Self) {
        (self.origin, self.save) = (old.origin, old.save);
    }

    /// Advance all due timers once, even when the reactor has missed several intervals.
    pub fn advance(&mut self, now: Instant, mux: &mut Mux) -> io::Result<TimerPulse> {
        let utp_events = if self.utp.is_some_and(|u| u <= now) {
            mux.tick(self.utp_millis(now));
            let events = mux.drain_events();
            self.utp = (mux.connection_count() > 0)
                .then(|| mux.tick_delay().map(|d| now + d))
                .transpose()?;
            events
        } else {
            self.sync_utp(now, mux)?;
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

/// Single-peer or socket errors are logged; they never tear down the reactor.
pub(crate) fn survive(what: &str, result: Result<(), EngineError>) -> Result<(), EngineError> {
    if let Err(error) = result {
        log::warn!("Dropping failed {what} event: {error}");
    }
    Ok(())
}

pub(crate) fn accepts_wire(entry: &crate::torrent::state::TorrentEntry) -> bool {
    entry.torrent.state == TorrentState::Running && !entry.flags.is_deleting
}

/// Per-peer `(read, write)` ceilings from one allocation pass, or `None` when unlimited.
pub(crate) fn collect_grants(
    state: &mut StartupState,
    rng: &mut crate::seams::RngMode,
) -> Option<std::collections::BTreeMap<u64, (u64, u64)>> {
    state
        .bandwidth
        .has_any_active_limit()
        .then(|| collect_grants_tree(&mut state.bandwidth, rng))
}

fn collect_grants_tree(
    bandwidth: &mut crate::bandwidth::BandwidthTree,
    rng: &mut crate::seams::RngMode,
) -> std::collections::BTreeMap<u64, (u64, u64)> {
    use crate::bandwidth::{BANDWIDTH_PERIOD_MS, Direction};
    let mut out = std::collections::BTreeMap::<u64, (u64, u64)>::new();
    for dir in [Direction::Download, Direction::Upload] {
        for grant in bandwidth.grant_pulse(dir, BANDWIDTH_PERIOD_MS, rng) {
            let slot = out.entry(grant.peer.0).or_default();
            match dir {
                Direction::Download => slot.0 = grant.bytes,
                Direction::Upload => slot.1 = grant.bytes,
            }
        }
    }
    out
}

/// Re-apply effective session limits after the alt-speed scheduler flips.
pub(crate) fn apply_alt_speed_schedule(inbox: &mut crate::session::EngineInbox) {
    use crate::bandwidth::{Direction, Limits};
    let (config, state) = (&mut inbox.config, &mut inbox.state);
    if state
        .alt_speeds
        .check_scheduler(&inbox.seams.clock)
        .is_none()
    {
        return;
    }
    let ordinary = crate::session::settings::speed_limits(&config.raw_settings);
    state.bandwidth.session = Limits {
        download: state.alt_speeds.active_limit(Direction::Download, ordinary),
        upload: state.alt_speeds.active_limit(Direction::Upload, ordinary),
    };
    crate::session::settings::sync_alt_speeds(config, state);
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

/// Polls `fut` to completion, accumulating only active `Future::poll` wall microseconds.
pub(in crate::session) async fn poll_timed<T>(
    fut: impl std::future::Future<Output = T>,
) -> (T, u64) {
    let mut fut = std::pin::pin!(fut);
    let mut busy_us = 0u64;
    let out = std::future::poll_fn(|cx| {
        let s = Instant::now();
        let r = fut.as_mut().poll(cx);
        let us = u64::try_from(s.elapsed().as_micros()).unwrap_or(u64::MAX);
        busy_us = busy_us.saturating_add(us);
        r
    })
    .await;
    (out, busy_us)
}

#[path = "timers_webseed.rs"]
mod webseed;
#[path = "timers_webseed_apply.rs"]
mod webseed_apply;
pub use webseed::WebseedState;
#[cfg(test)]
pub(super) use webseed_apply::block_hashes;
pub(super) use webseed_apply::{
    PieceBlame, PieceSource, apply_webseed_blocks, block_hashes_counted, corrupt_source,
    record_block, sole,
};

#[cfg(test)]
mod tests {
    use super::collect_grants_tree;
    use crate::bandwidth::{BandwidthTree, Limits, PeerKey, TorrentBandwidth, TorrentKey};
    use crate::seams::RngMode;

    #[test]
    fn collect_grants_splits_session_cap_across_two_peers() {
        let mut bandwidth = BandwidthTree::default();
        bandwidth.session = Limits {
            download: Some(1_000_000),
            upload: Some(500_000),
        };
        bandwidth.put_torrent(TorrentKey(1), TorrentBandwidth::default());
        assert!(bandwidth.set_peer_torrent(PeerKey(1), TorrentKey(1)));
        assert!(bandwidth.set_peer_torrent(PeerKey(2), TorrentKey(1)));
        let grants = collect_grants_tree(&mut bandwidth, &mut RngMode::Seeded(7));
        let down: u64 = grants.values().map(|(r, _)| *r).sum();
        let up: u64 = grants.values().map(|(_, w)| *w).sum();
        assert_eq!(down, 500_000);
        assert_eq!(up, 250_000);
        assert!(grants.values().all(|&(r, w)| r == 250_000 && w == 125_000));
    }

    #[test]
    fn continue_from_keeps_origin_and_pending_save() {
        use crate::net::{FamilyPolicy::V4Only, udp_mux::UdpTx};
        use std::time::Duration;
        let (mut mux, _cmd) = super::Mux::new(UdpTx::channel().0, V4Only, RngMode::Seeded(1));
        let t0 = tokio::time::Instant::from_std(std::time::Instant::now());
        let timers = super::SessionTimers::new(t0, &mut mux);
        assert!(timers.is_ok());
        if let Ok(mut timers) = timers {
            assert_eq!(timers.origin(), t0);
            timers.save_soon(t0);
            timers.save_soon(t0 + Duration::from_secs(9));
            assert_eq!(timers.save, t0 + Duration::from_secs(1));
            let later = t0 + Duration::from_secs(2);
            let next = super::SessionTimers::new(later, &mut mux);
            assert!(next.is_ok());
            if let Ok(mut next) = next {
                next.continue_from(&timers);
                assert_eq!((next.origin(), next.save), (t0, timers.save));
                assert_eq!(next.utp_millis(later), 2_000);
            }
        }
    }
}
