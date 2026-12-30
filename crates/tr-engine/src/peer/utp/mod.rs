//! Channels and ownership boundaries for the session's uTP multiplexer.

pub mod congestion;
mod conn;
pub mod mux;
pub mod pkt;
mod reorder;
mod send_queue;

#[cfg(test)]
pub(crate) mod utp_telemetry_tests;
#[cfg(test)]
mod utp_tests;

pub use mux::Mux;

/// Single-threaded transport counters; the integrator folds them into telemetry.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct UtpTelemetry {
    pub rto: u64,
    pub rto_events: u64,
    pub fast_resend: u64,
    pub mtu_probes: u64,
    pub mtu_probe_failures: u64,
    pub sack: u64,
    pub burst_cap_hits: u64,
    pub rx_drops: u64,
    pub rx_drops_by_reason: [u64; 3],
    /// Routed connections closed for a bad extension chain.
    pub malformed_closes: u64,
    pub inflight_bytes_now: u64,
    pub inflight_bytes_peak: u64,
}

impl UtpTelemetry {
    pub fn merge(&mut self, o: &Self) {
        let pairs = [
            (&mut self.rto, o.rto),
            (&mut self.rto_events, o.rto_events),
            (&mut self.fast_resend, o.fast_resend),
            (&mut self.mtu_probes, o.mtu_probes),
            (&mut self.mtu_probe_failures, o.mtu_probe_failures),
            (&mut self.sack, o.sack),
            (&mut self.burst_cap_hits, o.burst_cap_hits),
            (&mut self.rx_drops, o.rx_drops),
            (&mut self.malformed_closes, o.malformed_closes),
        ];
        for (dst, n) in pairs {
            *dst = dst.saturating_add(n);
        }
        for (dst, n) in self.rx_drops_by_reason.iter_mut().zip(o.rx_drops_by_reason) {
            *dst = dst.saturating_add(n);
        }
        self.inflight_bytes_now = o.inflight_bytes_now;
        self.inflight_bytes_peak = self.inflight_bytes_peak.max(o.inflight_bytes_peak);
    }
}

use std::io;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use bytes::Bytes;
use tokio::sync::mpsc;

use crate::seams::RngMode;

pub const UTP_IN_FLIGHT_LIMIT: usize = 12 * 1024 * 1024;
pub const MAX_UTP_CONNECTIONS: usize = 3000;
pub const UTP_INTERVAL: Duration = Duration::from_millis(50);
pub const UTP_MIN_TICK: Duration = Duration::from_millis(25);
pub const UTP_MAX_TICK: Duration = Duration::from_millis(75);
pub const UTP_COMMAND_CAPACITY: usize = 256;
pub const UTP_STREAM_CAPACITY: usize = 32;

/// Assigned by the mux. Independent of the remote peer's 16-bit wire connection ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtpConnectionId(pub u64);

#[derive(Debug)]
pub enum UtpStreamCmd {
    Write(Bytes),
    ReadDrained,
    Close,
}

#[derive(Debug)]
pub struct UtpCommand {
    pub conn_id: UtpConnectionId,
    pub command: UtpStreamCmd,
}

pub type UtpCommandTx = mpsc::Sender<UtpCommand>;
pub type UtpCommandRx = mpsc::Receiver<UtpCommand>;
pub type UtpStreamFeed = mpsc::Sender<Bytes>;

pub fn command_channel() -> (UtpCommandTx, UtpCommandRx) {
    mpsc::channel(UTP_COMMAND_CAPACITY)
}

/// Peer I/O owns this stream half. The mux owns the receive-data sender.
#[derive(Debug)]
pub struct UtpStream {
    conn_id: UtpConnectionId,
    rx: mpsc::Receiver<Bytes>,
    cmd_tx: UtpCommandTx,
}

impl UtpStream {
    pub fn channel(conn_id: UtpConnectionId, cmd_tx: UtpCommandTx) -> (Self, UtpStreamFeed) {
        let (tx, rx) = mpsc::channel(UTP_STREAM_CAPACITY);
        (
            Self {
                conn_id,
                rx,
                cmd_tx,
            },
            tx,
        )
    }

    pub const fn id(&self) -> UtpConnectionId {
        self.conn_id
    }

    pub async fn recv(&mut self) -> Option<Bytes> {
        self.rx.recv().await
    }

    pub fn try_recv(&mut self) -> Result<Bytes, mpsc::error::TryRecvError> {
        self.rx.try_recv()
    }

    pub fn rx_len(&self) -> usize {
        self.rx.len()
    }

    pub fn try_write(&self, bytes: Bytes) -> Result<(), mpsc::error::TrySendError<UtpCommand>> {
        self.send(UtpStreamCmd::Write(bytes))
    }

    /// Acknowledge chunks after their rate-limited delivery. Retry a full command queue.
    pub fn read_drained(&self) -> Result<(), mpsc::error::TrySendError<UtpCommand>> {
        self.send(UtpStreamCmd::ReadDrained)
    }

    pub fn close(&self) -> Result<(), mpsc::error::TrySendError<UtpCommand>> {
        self.send(UtpStreamCmd::Close)
    }

    fn send(&self, command: UtpStreamCmd) -> Result<(), mpsc::error::TrySendError<UtpCommand>> {
        self.cmd_tx.try_send(UtpCommand {
            conn_id: self.conn_id,
            command,
        })
    }
}

#[derive(Debug)]
pub enum UtpEvent {
    Connected {
        stream: UtpStream,
        remote: SocketAddr,
        incoming: bool,
    },
    Reset(UtpConnectionId),
    TimedOut(UtpConnectionId),
    Closed(UtpConnectionId),
}

/// Implemented by the protocol mux. All methods run synchronously on the session actor.
pub trait UtpMux {
    fn tick(&mut self, now_ms: u64);
    fn drain_events(&mut self) -> Vec<UtpEvent>;
    fn utp_read_drained(&mut self, conn_id: UtpConnectionId);

    fn next_tick_delay(rng: &mut RngMode) -> io::Result<Duration>
    where
        Self: Sized,
    {
        next_tick_delay(rng)
    }
}

const RNG_WARN_INTERVAL: Duration = Duration::from_secs(60);

pub(crate) fn should_warn_rng(now: Instant, last: &mut Option<Instant>) -> bool {
    if last.is_some_and(|prev| now.saturating_duration_since(prev) < RNG_WARN_INTERVAL) {
        return false;
    }
    *last = Some(now);
    true
}

/// Draw a fresh delay for each single-shot tick.
pub fn next_tick_delay(rng: &mut RngMode) -> io::Result<Duration> {
    Ok(jittered_tick_delay(
        rng.next_u64(),
        UTP_MIN_TICK,
        51,
        UTP_INTERVAL,
    ))
}

pub(crate) fn jittered_tick_delay(
    draw: io::Result<u64>,
    base: Duration,
    span: u64,
    fallback: Duration,
) -> Duration {
    let mut once = None;
    jittered_tick_delay_limited(draw, base, span, fallback, &mut once)
}

pub(crate) fn jittered_tick_delay_limited(
    draw: io::Result<u64>,
    base: Duration,
    span: u64,
    fallback: Duration,
    last_warn: &mut Option<Instant>,
) -> Duration {
    match draw {
        Ok(value) => base + Duration::from_millis(value % span.max(1)),
        Err(error) => {
            if should_warn_rng(Instant::now(), last_warn) {
                log::warn!("uTP tick RNG failed; falling back to default delay: {error}");
            }
            fallback
        }
    }
}

#[cfg(test)]
#[test]
fn rng_fallback_warning_is_rate_limited_to_60s_window() {
    let t0 = Instant::now();
    let mut last = None;
    assert!(should_warn_rng(t0, &mut last));
    assert!(!should_warn_rng(t0, &mut last));
    assert!(!should_warn_rng(t0 + Duration::from_secs(1), &mut last));
    assert!(!should_warn_rng(t0 + Duration::from_secs(59), &mut last));
    assert!(should_warn_rng(t0 + Duration::from_secs(60), &mut last));
    assert!(!should_warn_rng(t0 + Duration::from_secs(60), &mut last));
    assert!(!should_warn_rng(t0 + Duration::from_secs(119), &mut last));
    assert!(should_warn_rng(t0 + Duration::from_secs(120), &mut last));
}
