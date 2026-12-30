//! UDP and DHT ingress handlers for the session reactor.

use crate::discovery::DhtEvent;
use crate::error::EngineError;
use crate::session::actor::{SessionActor, accepts_wire};
use crate::torrent::state::Privacy;

impl SessionActor {
    #[cfg(test)]
    pub(in crate::session::actor) fn on_udp(
        &mut self,
        packet: crate::session::listeners::UdpIngress,
    ) -> Result<(), EngineError> {
        self.on_udp_counted(packet).map(|_| ())
    }

    pub(in crate::session::actor) fn on_udp_counted(
        &mut self,
        packet: crate::session::listeners::UdpIngress,
    ) -> Result<bool, EngineError> {
        self.on_udp_batch(packet)
    }

    fn on_udp_batch(
        &mut self,
        first: crate::session::listeners::UdpIngress,
    ) -> Result<bool, EngineError> {
        use crate::peer::utp::UtpMux as _;
        use crate::session::listeners::UdpIngress;

        let now = self.now_utp();
        let closing = &self.work.closing;
        let packets = &mut self.network.udp.packets;
        let batch = take_udp_batch(first, || *closing, || packets.try_recv().ok());
        let mut had_datagram = false;
        for current in batch {
            had_datagram |= matches!(current, UdpIngress::Datagram { .. });
            let net = &mut self.network;
            if let Some(outcome) = net.discovery.udp_packet(
                current,
                &net.udp.tx,
                &mut net.utp,
                &mut self.inbox.state.blocklist,
                std::time::Instant::now(),
                now,
            ) {
                self.tracker_udp_result(outcome);
            }
        }
        if had_datagram {
            self.network.utp.issue_deferred_acks();
        }
        let events = self.network.utp.drain_events();
        let did_work = had_datagram || !events.is_empty();
        self.on_utp_events(events)?;
        Ok(did_work)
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

impl SessionActor {
    pub(in crate::session::actor) fn on_dht_counted(
        &mut self,
        event: DhtEvent,
    ) -> Result<bool, EngineError> {
        let state = &mut self.inbox.state;
        let (torrents, blocklist) = (&state.torrents, &mut state.blocklist);
        let public = |hash| {
            torrents
                .id_by_hash(&hash)
                .and_then(|id| torrents.torrents.get(&id))
                .is_some_and(|entry| accepts_wire(entry) && entry.privacy() != Privacy::Private)
        };
        if let Some(event) = self
            .network
            .discovery
            .dht_peers(event, public, &mut *blocklist)
            && let Some(id) = torrents.id_by_hash(&event.info_hash)
        {
            for peer in event.peers {
                let _ = self.network.manager.add_candidate(
                    id,
                    peer,
                    crate::peer::PeerSource::Dht,
                    blocklist,
                );
            }
            return Ok(true);
        }
        Ok(false)
    }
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

    #[tokio::test(flavor = "current_thread")]
    async fn tls_error_backs_off_webseed_breaks_pump_and_tracks_blocklist_metrics()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::path::PathBuf;
        use tr_codec::InfoHash;
        use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

        use crate::bandwidth::{BandwidthScope, Direction, TorrentBandwidth, TorrentKey};
        use crate::seams::{EnvMode, ManualClock};
        use crate::session::actor::actor_fetch::Operation;
        use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
        use crate::session::{EngineHandleError, actor::SessionActor, on_io::ReadyLayout};
        use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};

        fn add_ws(
            a: &mut SessionActor,
            id: TorrentId,
            url: &str,
        ) -> Result<(), Box<dyn std::error::Error>> {
            let file = TorrentFile {
                path: "f".into(),
                length: 16_384,
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            };
            let h = [id.0 as u8; 20];
            let meta = TorrentMetainfo {
                info_hash: Some(InfoHash::from_bytes(h)),
                name: "ws".into(),
                piece_size: 16_384,
                piece_count: 1,
                pieces: vec![h],
                total_size: 16_384,
                files: vec![file],
                webseeds: vec![url.into()],
                ..Default::default()
            };
            let mut t = Torrent::from_metainfo(id, meta)?;
            t.state = TorrentState::Running;
            let fp = t.file_pieces.clone().ok_or("missing layout")?;
            a.inbox
                .state
                .torrents
                .torrents
                .insert(id, TorrentEntry::new(t, String::new(), None, 0));
            a.inbox
                .state
                .bandwidth
                .put_torrent(TorrentKey(id.0), TorrentBandwidth::default());
            a.network.active_webseeds.insert(id);
            a.network.layouts.insert(
                id,
                ReadyLayout {
                    root_path: PathBuf::new(),
                    file_pieces: fp,
                    paths: vec![PathBuf::from("f")],
                    preallocation: Default::default(),
                    any_found: false,
                    stamps: vec![None],
                },
            );
            Ok(())
        }

        let clock = ManualClock::new(1_700_000_000_000);
        let (mut actor, _tmp) = make_actor(&clock, "t04_tls")?;
        actor.inbox.seams.env =
            EnvMode::Fixed([("SSL_CERT_FILE".into(), "/nonexistent/ca.pem".into())].into());
        add_ws(&mut actor, TorrentId(1), "https://127.0.0.1:44443/f")?;
        actor.pump_http();
        assert_eq!(
            (actor.network.http_in_flight.total, actor.work.pending),
            (1, 1)
        );
        let done = actor.work.completed.recv().await.ok_or("http done")?;
        actor.work.pending = actor.work.pending.saturating_sub(1);
        actor.on_completion(done).await;
        assert_eq!(
            (actor.network.http_in_flight.total, actor.work.pending),
            (0, 0)
        );
        assert!(actor.next_webseed_work().is_none());
        if let Some(map) = actor.inbox.config.raw_settings.as_object_mut() {
            map.insert("blocklist_url".into(), "https://127.0.0.1:1/bl.txt".into());
        }
        actor.work.blocklist_updates = 1;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.update_blocklist(tx);
        let err = rx.await?.err().ok_or("expected busy")?;
        assert_eq!(
            EngineHandleError::from_engine_error(&err),
            Some(EngineHandleError::Busy)
        );
        actor.work.blocklist_updates = 0;
        let (tx, rx) = tokio::sync::oneshot::channel();
        actor.update_blocklist(tx);
        assert!(rx.await?.is_err() && actor.work.blocklist_updates == 0);
        add_ws(&mut actor, TorrentId(2), "http://127.0.0.1:1/f")?;
        let work = actor.next_webseed_work().ok_or("missing webseed work")?;
        let Operation::Webseed(mut task) = work.operation else {
            return Err("expected webseed op".into());
        };
        task.transferred = 16_384;
        let mut batch = Vec::with_capacity(8 + 16_384);
        batch.extend_from_slice(&0u32.to_le_bytes());
        batch.extend_from_slice(&16_384u32.to_le_bytes());
        batch.extend(std::iter::repeat_n(0xABu8, 16_384));
        actor.apply_http_result(Operation::Webseed(task), Ok(batch));
        let e = actor
            .inbox
            .state
            .torrents
            .torrents
            .get(&TorrentId(2))
            .ok_or("missing")?;
        assert_eq!(
            (e.resume.activity_date, e.torrent.date_changed()),
            (Some(1_700_000_000), 1_700_000_000)
        );
        assert!(e.flags.last_active_mono_ms.is_some());
        let ms = i64::try_from(actor.now_utp()).unwrap_or(i64::MAX);
        for sc in [
            BandwidthScope::Torrent(TorrentKey(2)),
            BandwidthScope::Session,
        ] {
            assert_eq!(
                actor
                    .inbox
                    .state
                    .bandwidth
                    .rates(sc, Direction::Download, ms)
                    .map(|x| x.piece_bytes_per_second),
                Some(8_192)
            );
        }
        Ok(())
    }
}
