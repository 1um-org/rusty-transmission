//! Pulls DHT counters out of the actor task without sharing state.

use super::dht::{DhtCmd, DhtHandle};
use crate::stats::telemetry::Telemetry;
use tokio::sync::oneshot;

impl DhtHandle {
    /// Adds the actor's counter deltas into `out`. Returns `false` once the actor has stopped.
    pub async fn drain_telemetry(&self, out: &mut Telemetry) -> bool {
        let (tx, rx) = oneshot::channel();
        if self.0.send(DhtCmd::Telemetry(tx)).await.is_err() {
            return false;
        }
        let Ok(mut counters) = rx.await else {
            return false;
        };
        counters.drain_telemetry(out);
        true
    }
}

#[cfg(test)]
impl DhtHandle {
    pub(super) async fn dns_lookups(&self) -> u64 {
        let (tx, rx) = oneshot::channel();
        let _ = self.0.send(DhtCmd::DnsLookups(tx)).await;
        rx.await.unwrap_or_default()
    }

    pub(super) async fn set_bootstrap_host(&self, host: String) {
        let _ = self.0.send(DhtCmd::SetBootstrapHost(host)).await;
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};

    use tokio::sync::mpsc;
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcReply, KrpcWant};

    use crate::discovery::dht_krpc::Krpc;
    use crate::discovery::dht_table::Routing;
    use crate::net::udp_mux::UdpTx;
    use crate::stats::telemetry::Telemetry;

    type TestResult = Result<(), Box<dyn std::error::Error>>;
    const NOW: i64 = 2_800_000;

    fn id(n: u8) -> [u8; 20] {
        [n; 20]
    }

    #[test]
    fn krpc_counts_sent_ok_timeout_and_nodes() -> TestResult {
        let (udp, mut udp_rx) = UdpTx::channel();
        let (peers, _events) = mpsc::channel(2);
        let want = KrpcWant {
            v4: true,
            v6: false,
        };
        let mut krpc = Krpc::new(id(1), udp, peers, want, [8; 32], NOW);
        let mut routing = Routing::new(id(1), 128);
        let (a, b): (SocketAddr, SocketAddr) = (
            (Ipv4Addr::LOCALHOST, 6001).into(),
            (Ipv4Addr::LOCALHOST, 6002).into(),
        );
        krpc.probe(a, NOW);
        krpc.probe(b, NOW);
        let sent = udp_rx.try_recv()?;
        let tid = KrpcMessage::decode(&sent.payload)?.tid;
        let body = KrpcBody::Reply(KrpcReply {
            id: id(2),
            ..KrpcReply::default()
        });
        krpc.packet(
            sent.destination,
            KrpcMessage { tid, body },
            &mut routing,
            NOW,
        );
        krpc.tick(NOW + 1000, &mut routing);
        let mut t = Telemetry::default();
        krpc.take_counters(&routing).drain_telemetry(&mut t);
        let d = &t.discovery;
        assert!(d.dht_queries_sent >= 2, "sent={}", d.dht_queries_sent);
        assert_eq!(d.dht_queries_ok, 1);
        assert!(d.dht_queries_timeout >= 1);
        assert_eq!(d.dht_nodes_now, 1);
        Ok(())
    }
}
