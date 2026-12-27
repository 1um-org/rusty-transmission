#![forbid(unsafe_code)]

//! DHT eligibility, cancellation, idle suspension, tracker-first magnets, and telemetry folding.

use tr_codec::InfoHash;

use crate::discovery::dht::DhtTelemetryDetail;
use crate::session::actor::{SessionActor, close_conn};
use crate::session::on_peer::PeerBook;
use crate::session::settings;
use crate::torrent::{TorrentId, state::TorrentEntry};

impl SessionActor {
    pub(in crate::session) fn is_torrent_dht_eligible(&self, entry: &TorrentEntry) -> bool {
        if !self.accepts_handshake(entry) {
            return false;
        }
        if let Some(meta) = entry.torrent.metainfo.as_ref() {
            return !meta.is_private;
        }
        if !PeerBook::tracker_first_enabled(&self.inbox.config.raw_settings, &self.inbox.seams.env)
        {
            return true;
        }
        let hash = entry.torrent.info_hash;
        let mag_trk = self
            .inbox
            .state
            .magnets
            .get(&hash)
            .is_some_and(|m| !m.announce_list.is_empty());
        !(mag_trk
            || !self
                .network
                .discovery
                .announcer
                .tracker_stats(hash)
                .is_empty())
    }

    pub(in crate::session) fn cancel_dht_hash(&mut self, hash: InfoHash) {
        self.network.dht_runtime.active_torrents.remove(&hash);
        self.network.local.dht_due.remove(&hash);
        if let Some(dht) = &self.network.discovery.dht {
            dht.cancel(hash);
        }
    }

    pub(in crate::session) fn on_private_metadata_installed(
        &mut self,
        id: TorrentId,
        hash: InfoHash,
    ) {
        self.network.book.clear_torrent_pex(id);
        self.network
            .dial
            .in_flight_proxy
            .retain(|&(h, _)| h != hash);
        let now_utp = self.now_utp();
        let waiting = &self.network.dial.waiting;
        let utp_drop: Vec<_> = waiting
            .iter()
            .filter_map(|(&u, &(h, ..))| (h == hash).then_some(u))
            .collect();
        for uid in utp_drop {
            self.network.dial.waiting.remove(&uid);
            close_conn(&mut self.network.utp, uid, now_utp);
        }
        for retry in self.network.handshakes.take_retries() {
            if retry.hash == hash {
                if let Some(uid) = retry.utp {
                    self.network.dial.waiting.remove(&uid);
                    close_conn(&mut self.network.utp, uid, now_utp);
                }
            } else {
                self.network.handshakes.push_retry(retry);
            }
        }
        self.network.local.remove_lpd_due(&hash);
        self.cancel_dht_hash(hash);
        self.reconcile_dht();
    }

    pub(in crate::session) fn fold_dht_detail(
        &mut self,
        snap: Option<DhtTelemetryDetail>,
        closing: bool,
    ) {
        let running = self.network.dht_runtime.effective_running;
        let seen = &mut self.network.dht_runtime.detail_seen;
        PeerBook::apply_dht_detail(&mut self.telemetry.discovery, seen, snap, running, closing);
    }

    pub(in crate::session) fn reconcile_dht(&mut self) {
        let map = &self.inbox.state.torrents;
        let stale: Vec<_> =
            self.network
                .dht_runtime
                .active_torrents
                .iter()
                .filter_map(|(&h, &tid)| {
                    let ok = map.torrents.get(&tid).is_some_and(|e| {
                        e.torrent.info_hash == h && self.is_torrent_dht_eligible(e)
                    });
                    (!ok).then_some(h)
                })
                .collect();
        for hash in stale {
            self.cancel_dht_hash(hash);
        }
        let map = &self.inbox.state.torrents;
        let due_drop: Vec<_> = self
            .network
            .local
            .dht_due
            .keys()
            .copied()
            .filter(|h| {
                !map.id_by_hash(h)
                    .and_then(|id| map.torrents.get(&id))
                    .is_some_and(|e| self.is_torrent_dht_eligible(e))
            })
            .collect();
        for hash in due_drop {
            self.network.local.dht_due.remove(&hash);
        }
        let now = self.inbox.seams.clock.now_unix();
        let (mut any_eligible, mut needs_sweep) = (false, false);
        for e in self.inbox.state.torrents.torrents.values() {
            if self.is_torrent_dht_eligible(e) {
                any_eligible = true;
                let h = e.torrent.info_hash;
                let due = self.network.local.dht_due.get(&h).copied();
                if !self.network.dht_runtime.active_torrents.contains_key(&h)
                    && PeerBook::dht_cooldown_allows(due, now)
                {
                    needs_sweep = true;
                }
            }
        }
        let raw = &self.inbox.config.raw_settings;
        let configured = self.network.discovery.dht.is_some()
            && self.network.port.is_some()
            && (self.network.discovery.policy.enabled().dht
                || settings::flag(raw, "dht_enabled", true));
        let want = configured && any_eligible;
        self.network.dht_runtime.effective_running = want;
        if let Some(dht) = &self.network.discovery.dht {
            dht.set_active(want);
            let rx = dht.detail_receiver();
            if !self
                .network
                .dht_runtime
                .seen_rx
                .as_ref()
                .is_some_and(|p| p.same_channel(rx))
            {
                self.network.dht_runtime.seen_rx = Some(rx.clone());
                self.network.dht_runtime.detail_seen = DhtTelemetryDetail::default();
            }
            self.fold_dht_detail(Some(dht.telemetry_detail()), false);
        } else {
            self.network.dht_runtime.seen_rx = None;
            self.fold_dht_detail(None, true);
        }
        if !want {
            (self.network.local.dht_sweeping, self.network.dht_cursor) = (false, None);
        } else if needs_sweep && !self.network.local.dht_sweeping {
            (self.network.dht_cursor, self.network.local.dht_sweeping) = (None, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
    use tr_codec::{InfoHash, Port, json::Value};

    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::listeners::dht_event_channel;
    use crate::session::on_peer::PeerBook;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[tokio::test(flavor = "current_thread")]
    async fn announce_dht_page_cooldown_idle_suspend_cancel_and_tracker_first() -> TestResult {
        let clock = ManualClock::new(1_000_000);
        let (mut a, tmp) = make_actor(&clock, "dht-cd")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let ((tx, rx), udp, dns) = (
            dht_event_channel(),
            a.network.udp.tx.clone(),
            a.network.dns.clone(),
        );
        let (dir, seams, tasks) = (
            &a.inbox.state.dirs.config,
            &a.inbox.seams,
            &mut a.network.tasks,
        );
        let prof = PrivacyProfile::UpstreamCompat;
        let (pol, dht) =
            PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
        (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht.clone()));
        (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
        a.announce_dht_page();
        assert!(!a.telemetry.discovery.dht_effective_running && !dht.is_active());

        let (pub_m, priv_m) = (
            PeerBook::sample_meta(1, false),
            PeerBook::sample_meta(2, true),
        );
        let (pub_h, priv_h) = (pub_m.info_hash.ok_or("h1")?, priv_m.info_hash.ok_or("h2")?);
        let _ =
            a.inbox
                .state
                .torrents
                .add(PeerBook::add_params(priv_h, Some(priv_m), &dl, 1_000))?;
        a.announce_dht_page();
        assert!(!a.telemetry.discovery.dht_effective_running);

        let pub_id =
            a.inbox
                .state
                .torrents
                .add(PeerBook::add_params(pub_h, Some(pub_m), &dl, 1_000))?;
        for (step, want) in [(0, 1_000), (1_499, 1_000), (1, 2_500)] {
            if step > 0 {
                clock.advance(Duration::from_secs(step));
            }
            a.announce_dht();
            a.announce_dht_page();
            assert!(a.telemetry.discovery.dht_effective_running && dht.is_active());
            let want_due = want + PeerBook::DHT_TORRENT_INTERVAL_SECS;
            assert_eq!(a.network.local.dht_due.get(&pub_h), Some(&want_due));
            assert!(!a.network.local.dht_due.contains_key(&priv_h));
        }
        a.inbox.state.torrents.stop(pub_id, 2_500, true)?;
        a.announce_dht_page();
        assert!(!a.telemetry.discovery.dht_effective_running);
        assert!(!a.network.local.dht_due.contains_key(&pub_h));
        let _ = a.inbox.state.torrents.remove(pub_id, false, 2_500);
        let readd = PeerBook::add_params(pub_h, Some(PeerBook::sample_meta(1, true)), &dl, 2_500);
        let _ = a.inbox.state.torrents.add(readd)?;
        a.announce_dht_page();
        assert!(!a.telemetry.discovery.dht_effective_running);

        let cfg_obj = a.inbox.config.raw_settings.as_object_mut().ok_or("obj")?;
        cfg_obj.insert("tracker_first_magnets".into(), Value::from(true));
        let (m_trk, m_bare) = (InfoHash::from_bytes([3; 20]), InfoHash::from_bytes([4; 20]));
        let mut al = AnnounceList::new();
        al.add("http://tracker.example:80/announce", 0);
        let mag_t = MagnetMetainfo {
            info_hash: Some(m_trk),
            announce_list: al,
            ..Default::default()
        };
        let mag_b = MagnetMetainfo {
            info_hash: Some(m_bare),
            ..Default::default()
        };
        a.inbox.state.magnets.insert(m_trk, mag_t);
        a.inbox.state.magnets.insert(m_bare, mag_b);
        for h in [m_trk, m_bare] {
            let _ = a
                .inbox
                .state
                .torrents
                .add(PeerBook::add_params(h, None, &dl, 2_500))?;
        }
        a.announce_dht_page();
        assert!(a.telemetry.discovery.dht_effective_running);
        let due = &a.network.local.dht_due;
        assert!(!due.contains_key(&m_trk) && due.contains_key(&m_bare));
        a.network.discovery.dht = None;
        tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dht_sweep_reaches_torrents_past_one_announce_interval() -> TestResult {
        const TORRENTS: u32 = 4_200;
        let clock = ManualClock::new(1_000_000);
        let (mut a, tmp) = make_actor(&clock, "dht-sweep")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let ((tx, rx), udp, dns) = (
            dht_event_channel(),
            a.network.udp.tx.clone(),
            a.network.dns.clone(),
        );
        let (dir, seams, tasks) = (
            &a.inbox.state.dirs.config,
            &a.inbox.seams,
            &mut a.network.tasks,
        );
        let prof = PrivacyProfile::UpstreamCompat;
        let (pol, dht) =
            PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
        (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht));
        (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
        let hashes: Vec<_> = (0..TORRENTS)
            .map(|i| {
                let mut bytes = [9; 20];
                bytes[..4].copy_from_slice(&i.to_be_bytes());
                InfoHash::from_bytes(bytes)
            })
            .collect();
        for &h in &hashes {
            let params = PeerBook::add_params(h, None, &dl, 1_000);
            let _ = a.inbox.state.torrents.add(params)?;
        }
        // Production cadence: a page every 500 ms, `announce_dht` every 60 s.
        for tick in 0..300 {
            if tick % 120 == 0 {
                a.announce_dht();
            }
            a.announce_dht_page();
        }
        let missed = hashes
            .iter()
            .filter(|h| !a.network.local.dht_due.contains_key(*h))
            .count();
        assert_eq!(missed, 0, "torrents never announced");
        a.network.discovery.dht = None;
        tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
        Ok(())
    }
}
