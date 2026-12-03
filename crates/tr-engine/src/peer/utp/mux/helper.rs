//! Mux-local helpers: unsolicited-reset limiter and endpoint validation.

use std::net::SocketAddr;

const RESET_WINDOW_MS: u64 = 1_000;
const RESET_BURST: u32 = 64;

/// Caps unsolicited `Reset` replies so spoofed floods cannot turn us into an amplifier.
#[derive(Default)]
pub(super) struct ResetLimiter {
    window_start: u64,
    sent: u32,
}

impl ResetLimiter {
    pub(super) fn allow(&mut self, now: u64) -> bool {
        if now.saturating_sub(self.window_start) >= RESET_WINDOW_MS {
            self.window_start = now;
            self.sent = 0;
        }
        if self.sent >= RESET_BURST {
            return false;
        }
        self.sent += 1;
        true
    }
}

pub(super) fn endpoint_valid(remote: SocketAddr) -> bool {
    remote.port() != 0
        && !remote.ip().is_unspecified()
        && !remote.ip().is_multicast()
        && !matches!(remote, SocketAddr::V6(addr) if addr.ip().to_ipv4_mapped().is_some())
        && !matches!(remote, SocketAddr::V4(addr) if addr.ip().is_broadcast())
}
