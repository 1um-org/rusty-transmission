//! Non-lossy DHT telemetry: the actor publishes cumulative counters over `watch` channels.

use super::dht::DhtHandle;
#[cfg(test)]
use {
    super::dht::{DhtCmd, DhtControl},
    tokio::sync::oneshot,
};

/// Cumulative, monotonic DHT counters; never reset by readers.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct DhtTelemetrySnapshot {
    pub nodes_now: u64,
    pub queries_sent: u64,
    pub queries_ok: u64,
    pub queries_timeout: u64,
    pub rate_limit_drops: u64,
    pub peers_found: u64,
}

/// Extended DHT gauges and per-kind monotonic counters.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct DhtTelemetryDetail {
    pub effective_running: bool,
    pub stored_peers: u64,
    pub queries_by_kind: [u64; 4],
    pub krpc_errors: u64,
    pub send_drops: u64,
    pub inbound_queries: u64,
    pub inbound_rate_limit_drops: u64,
    pub outbound_queries: u64,
    pub outbound_timeouts: u64,
    pub outbound_rate_limit_drops: u64,
}

impl DhtHandle {
    pub fn telemetry_snapshot(&self) -> DhtTelemetrySnapshot {
        *self.1.borrow()
    }
    pub fn telemetry_detail(&self) -> DhtTelemetryDetail {
        *self.2.borrow()
    }
    pub fn detail_receiver(&self) -> &tokio::sync::watch::Receiver<DhtTelemetryDetail> {
        &self.2
    }
    pub fn close_telemetry(self) -> tokio::sync::watch::Receiver<DhtTelemetrySnapshot> {
        drop(self.0);
        self.1
    }
    #[inline(never)]
    pub async fn wait_telemetry_exit(rx: &mut tokio::sync::watch::Receiver<DhtTelemetrySnapshot>) {
        while rx.changed().await.is_ok() {}
    }
}

#[cfg(test)]
impl DhtHandle {
    pub fn from_watch(rx: tokio::sync::watch::Receiver<DhtTelemetrySnapshot>) -> Self {
        let (tx, _cmd_rx) = tokio::sync::mpsc::channel(1);
        let (_dtx, drx) = tokio::sync::watch::channel(DhtTelemetryDetail::default());
        let (ctx, _crx) = tokio::sync::watch::channel(DhtControl::with_active(true));
        Self(tx, rx, drx, ctx)
    }

    pub fn with_test_task(
        tasks: &mut crate::spawner::ReactorTasks<()>,
        snap: DhtTelemetrySnapshot,
        delay: std::time::Duration,
    ) -> Self {
        let (tx, mut cmd_rx) = tokio::sync::mpsc::channel(1);
        let (wtx, rx) = tokio::sync::watch::channel(DhtTelemetrySnapshot::default());
        let (_dtx, drx) = tokio::sync::watch::channel(DhtTelemetryDetail::default());
        let (ctx, _crx) = tokio::sync::watch::channel(DhtControl::with_active(true));
        let _ = tasks.spawn(async move {
            while cmd_rx.recv().await.is_some() {}
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            wtx.send_replace(snap);
        });
        Self(tx, rx, drx, ctx)
    }

    pub(super) async fn dns_lookups(&self) -> u64 {
        let (tx, rx) = oneshot::channel();
        let _ = self.0.send(DhtCmd::DnsLookups(tx)).await;
        rx.await.unwrap_or_default()
    }

    pub(super) async fn settle_dns(&self) -> Result<(), &'static str> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let (tx, rx) = oneshot::channel();
            let _ = self.0.send(DhtCmd::DnsPending(tx)).await;
            match rx.await {
                Ok(0) => return Ok(()),
                _ if std::time::Instant::now() >= deadline => return Err("DNS lookup pending"),
                _ => {}
            }
            tokio::time::advance(std::time::Duration::from_millis(1)).await;
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    pub(super) async fn set_bootstrap_host(&self, host: String) {
        let _ = self.0.send(DhtCmd::SetBootstrapHost(host)).await;
    }
}

#[cfg(test)]
mod tests;
