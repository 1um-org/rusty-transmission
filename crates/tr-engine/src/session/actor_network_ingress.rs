//! UDP and DHT ingress handlers for the session reactor.

use crate::discovery::DhtEvent;
use crate::error::EngineError;
use crate::session::actor::{SessionActor, accepts_wire};

impl SessionActor {
    pub(in crate::session::actor) fn on_udp(
        &mut self,
        packet: crate::session::listeners::UdpIngress,
    ) -> Result<(), EngineError> {
        self.on_udp_batch(packet)
    }

    fn on_udp_batch(
        &mut self,
        first: crate::session::listeners::UdpIngress,
    ) -> Result<(), EngineError> {
        use crate::peer::utp::UtpMux as _;

        let now = self.now_utp();
        let closing = &self.work.closing;
        let packets = &mut self.network.udp.packets;
        let batch = take_udp_batch(first, || *closing, || packets.try_recv().ok());
        for current in batch {
            let state = &self.inbox.state;
            let net = &mut self.network;
            if let Some(outcome) = net.discovery.udp_packet(
                current,
                &net.udp.tx,
                &mut net.utp,
                &state.blocklist,
                std::time::Instant::now(),
                now,
            ) {
                self.tracker_udp_result(outcome);
            }
        }
        let events = self.network.utp.drain_events();
        self.on_utp_events(events)
    }
}

fn take_udp_batch<T>(
    first: T,
    mut closing: impl FnMut() -> bool,
    mut try_recv: impl FnMut() -> Option<T>,
) -> Vec<T> {
    let mut batch = Vec::with_capacity(64);
    batch.push(first);
    while batch.len() < 64 {
        if closing() {
            break;
        }
        let Some(packet) = try_recv() else { break };
        batch.push(packet);
    }
    batch
}

#[cfg(test)]
mod tests {
    use super::take_udp_batch;

    #[test]
    fn batch_is_fifo_bounded_and_stops_before_consuming_after_close() {
        let (sender, receiver) = std::sync::mpsc::channel();
        for packet in 1..=70 {
            assert!(sender.send(packet).is_ok());
        }
        let batch = take_udp_batch(0, || false, || receiver.try_recv().ok());
        assert_eq!(batch, (0..64).collect::<Vec<_>>());
        assert_eq!(receiver.try_recv().ok(), Some(64));

        let (sender, receiver) = std::sync::mpsc::channel();
        assert!(sender.send(8).is_ok());
        assert!(sender.send(9).is_ok());
        let mut checks = 0;
        let batch = take_udp_batch(
            7,
            || {
                checks += 1;
                checks > 1
            },
            || receiver.try_recv().ok(),
        );
        assert_eq!(batch, [7, 8]);
        assert_eq!(receiver.try_recv().ok(), Some(9));

        let (sender, receiver) = std::sync::mpsc::channel();
        assert!(sender.send(11).is_ok());
        let batch = take_udp_batch(10, || true, || receiver.try_recv().ok());
        assert_eq!(batch, [10]);
        assert_eq!(receiver.try_recv().ok(), Some(11));
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn on_dht(&mut self, event: DhtEvent) -> Result<(), EngineError> {
        let state = &self.inbox.state;
        let public = |hash| {
            state
                .torrents
                .id_by_hash(&hash)
                .and_then(|id| state.torrents.torrents.get(&id))
                .is_some_and(|entry| {
                    accepts_wire(entry)
                        && !entry
                            .torrent
                            .metainfo
                            .as_ref()
                            .is_some_and(|meta| meta.is_private)
                })
        };
        if let Some(event) = self
            .network
            .discovery
            .dht_peers(event, public, &state.blocklist)
            && let Some(id) = state.torrents.id_by_hash(&event.info_hash)
        {
            for peer in event.peers {
                let _ = self.network.manager.add_candidate(
                    id,
                    peer,
                    crate::peer::PeerSource::Dht,
                    &state.blocklist,
                );
            }
        }
        Ok(())
    }
}
