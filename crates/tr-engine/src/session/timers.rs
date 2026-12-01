//! Coalesced deadlines for the single-owner session reactor.

use std::io;
use std::time::Duration;

use tokio::time::Instant;

use crate::peer::utp::{Mux, UtpEvent, UtpMux};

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
