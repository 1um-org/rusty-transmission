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
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};

    use tokio::sync::{mpsc, watch};
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcReply, KrpcWant};
    use tr_codec::{InfoHash, Port};

    use super::{DhtControl, DhtHandle, DhtTelemetryDetail};
    use crate::discovery::dht_krpc::Krpc;
    use crate::discovery::dht_search::{MAX_PENDING, QueryKind, Request};
    use crate::discovery::dht_table::Routing;
    use crate::net::udp_mux::{UdpOutPacket, UdpTx};

    type TestResult = Result<(), Box<dyn std::error::Error>>;
    const NOW: i64 = 2_800_000;

    fn id(n: u8) -> [u8; 20] {
        [n; 20]
    }
    fn addr(port: u16) -> SocketAddr {
        (Ipv4Addr::LOCALHOST, port).into()
    }

    fn rig() -> (Krpc, Routing, mpsc::Receiver<UdpOutPacket>) {
        let ((udp, udp_rx), (peers, _)) = (UdpTx::channel(), mpsc::channel(2));
        let want = KrpcWant {
            v4: true,
            v6: false,
        };
        (
            Krpc::new(id(1), udp, peers, want, [8; 32], NOW),
            Routing::new(id(1), 128),
            udp_rx,
        )
    }

    fn reply(tid: Vec<u8>, from: u8) -> KrpcMessage {
        KrpcMessage {
            tid,
            body: KrpcBody::Reply(KrpcReply {
                id: id(from),
                ..Default::default()
            }),
        }
    }

    #[test]
    fn krpc_counts_sent_ok_timeout_error_and_kinds() -> TestResult {
        let (mut krpc, mut routing, mut udp_rx) = rig();
        krpc.probe(addr(6001), NOW);
        krpc.probe(addr(6002), NOW);
        krpc.refresh(addr(6003), NOW);
        let s1 = udp_rx.try_recv()?;
        let t1 = KrpcMessage::decode(&s1.payload)?.tid;
        assert_eq!(t1.len(), 8);
        krpc.packet(s1.destination, reply(t1, 2), &mut routing, NOW);
        let s2 = udp_rx.try_recv()?;
        let t2 = KrpcMessage::decode(&s2.payload)?.tid;
        let err = KrpcMessage {
            tid: t2,
            body: KrpcBody::Error(201, "err".into()),
        };
        krpc.packet(s2.destination, err, &mut routing, NOW);
        krpc.tick(NOW + 1000, &mut routing);
        let (s, d) = (krpc.snapshot(&routing), krpc.detail_snapshot(true));
        assert!(s.queries_sent >= 3 && s.queries_ok == 1 && s.queries_timeout >= 1);
        assert_eq!((s.nodes_now, d.krpc_errors), (1, 1));
        assert!(d.queries_by_kind[0] >= 2 && d.queries_by_kind[1] >= 1);
        Ok(())
    }

    #[test]
    fn lookup_traffic_is_counted_once_per_datagram() -> TestResult {
        let (mut krpc, mut routing, mut udp_rx) = rig();
        routing.heard(id(9), addr(7001), NOW, true);
        routing.heard(id(10), addr(7002), NOW, true);
        krpc.start_lookup(
            InfoHash::from_bytes(id(6)),
            Port::new(51413)?,
            &routing,
            NOW,
        );
        let mut datagrams = 0u64;
        while udp_rx.try_recv().is_ok() {
            datagrams += 1;
        }
        assert!(datagrams >= 1 && krpc.snapshot(&routing).queries_sent == datagrams);
        assert_eq!(krpc.detail_snapshot(true).queries_by_kind[2], datagrams);
        Ok(())
    }

    #[test]
    fn duplicate_budget_and_capacity_rejections_are_not_sent() {
        let (mut krpc, routing, _udp_rx) = rig();
        krpc.probe(addr(6001), NOW);
        krpc.probe(addr(6001), NOW);
        krpc.probe(addr(6001), NOW + 30);
        assert_eq!(krpc.snapshot(&routing).queries_sent, 1);
        for port in 2000..2200 {
            krpc.probe(addr(port), NOW);
        }
        assert_eq!(krpc.snapshot(&routing).queries_sent, 80);
        for port in 3000..5000 {
            krpc.queries
                .request(addr(port), Request::Probe(QueryKind::Maint), None, NOW);
        }
        assert_eq!(krpc.snapshot(&routing).queries_sent, MAX_PENDING as u64);
        let d = krpc.detail_snapshot(true);
        assert_eq!(d.outbound_queries, MAX_PENDING as u64);
        assert!(d.outbound_rate_limit_drops > 0);
        assert_eq!((d.inbound_queries, d.inbound_rate_limit_drops), (0, 0));
    }

    #[test]
    fn outbound_send_backpressure_increments_outbound_rate_limit_drops() {
        let (mut krpc, routing, udp_rx) = rig();
        drop(udp_rx);
        krpc.probe(addr(6001), NOW);
        let s = krpc.snapshot(&routing);
        let d = krpc.detail_snapshot(true);
        assert_eq!(s.queries_sent, 0);
        assert_eq!(
            (
                d.outbound_queries,
                d.send_drops,
                d.outbound_rate_limit_drops
            ),
            (0, 1, 1)
        );
    }

    #[test]
    fn late_reply_after_expiry_is_timeout_not_ok() -> TestResult {
        let (mut krpc, mut routing, mut udp_rx) = rig();
        krpc.probe(addr(6001), NOW);
        let sent = udp_rx.try_recv()?;
        let tid = KrpcMessage::decode(&sent.payload)?.tid;
        krpc.packet(sent.destination, reply(tid, 2), &mut routing, NOW + 60);
        let s = krpc.snapshot(&routing);
        assert_eq!((s.queries_ok, s.queries_timeout), (0, 1));
        krpc.tick(NOW + 120, &mut routing);
        assert_eq!(krpc.snapshot(&routing).queries_timeout, 1);
        Ok(())
    }

    #[tokio::test]
    async fn handle_snapshot_is_cumulative_without_polling() {
        let ((tx, _rx), (tel_tx, tel_rx)) = (mpsc::channel(1), watch::channel(Default::default()));
        let (_dtx, drx) = watch::channel(DhtTelemetryDetail::default());
        let (ctx, _crx) = watch::channel(DhtControl::with_active(true));
        let (handle, (mut krpc, routing, _udp_rx)) = (DhtHandle(tx, tel_rx, drx, ctx), rig());
        for round in 1..=3u16 {
            krpc.probe(addr(6000 + round), NOW);
            tel_tx.send_replace(krpc.snapshot(&routing));
        }
        assert_eq!(handle.telemetry_snapshot().queries_sent, 3);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn close_telemetry_drains_queued_commands_and_exits_real_dht_task() -> TestResult {
        use crate::discovery::{DiscoveryPolicy, DiscoveryToggles, dht::DhtConfig};
        use crate::disk::ConfinedDir;
        use crate::net::bind::BindAddresses;
        use crate::seams::{
            ClockMode, DnsHandle, EngineSeams, ManualClock, PrivacyProfile, RngMode,
        };
        use crate::spawner::ReactorTasks;
        let path = crate::seams::temp_root::unique_temp_root("tr-dht-tel");
        let _ = std::fs::create_dir(&path);
        let prof = PrivacyProfile::UpstreamCompat;
        let pol = DiscoveryPolicy::new(
            prof,
            BindAddresses::parse("127.0.0.1", "", prof)?,
            DiscoveryToggles::default(),
        );
        let cfg = DhtConfig {
            bootstrap_file: Default::default(),
            bootstrap_host: String::new(),
            max_nodes: 128,
            state_dir: ConfinedDir::open_root(&path, prof)?,
            v4_enabled: true,
            v6_enabled: false,
        };
        let ((udp, _u), (peers, _p)) = (UdpTx::channel(), mpsc::channel(2));
        let seams = EngineSeams {
            clock: ClockMode::Manual(ManualClock::new(NOW * 1000)),
            rng: RngMode::Seeded(7),
            ..Default::default()
        };
        let mut tasks = ReactorTasks::default();
        let h = DhtHandle::start_with_dns(
            cfg,
            &seams,
            pol,
            udp,
            peers,
            &mut tasks,
            DnsHandle::new(1, 4),
            true,
        )?;
        for port in 7001..=7005 {
            h.add_node(addr(port));
        }
        let mut rx = h.close_telemetry();
        DhtHandle::wait_telemetry_exit(&mut rx).await;
        let _ = std::fs::remove_dir(&path);
        assert!(rx.borrow().queries_sent == 5 && tasks.try_join_next().is_some());
        Ok(())
    }
}
