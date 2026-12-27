//! Block pool throttle intervals.

use tokio::time::Instant;

use super::sync::add1;
use super::{SessionActor, us_since};

impl SessionActor {
    /// Records wire-pool throttle edges exactly: a trip on entry, elapsed ms on exit.
    #[inline(never)]
    pub(in crate::session::actor) fn set_pool_throttled(&mut self, throttled: bool) {
        if self.work.pool_throttled == throttled {
            return;
        }
        self.work.pool_throttled = throttled;
        if throttled {
            self.tel_aux.throttle_since = Some(Instant::now());
            add1(&mut self.tel().disk_pool_throttled_trips, 1);
        } else if let Some(since) = self.tel_aux.throttle_since.take() {
            let us = us_since(since);
            self.add_throttled(us);
        }
    }

    /// Microseconds keep short trips; the millisecond counter is derived from them.
    pub(super) fn add_throttled(&mut self, us: u64) {
        let t = self.tel();
        add1(&mut t.disk_pool_throttled_us, us);
        t.disk_pool_throttled_ms = t.disk_pool_throttled_us / 1000;
    }
}
