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
        let mut packet = Some(first);
        for _ in 0..64 {
            if self.work.closing {
                break;
            }
            let current = match packet.take() {
                Some(packet) => packet,
                None => match self.network.udp.packets.try_recv() {
                    Ok(packet) => packet,
                    Err(_) => break,
                },
            };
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
