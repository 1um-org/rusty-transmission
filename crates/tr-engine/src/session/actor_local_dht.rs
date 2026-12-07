//! Paginated DHT announces: at most `DHT_PAGE` torrents per maintenance tick.

use std::ops::Bound::{Excluded, Unbounded};

use super::SessionActor;

const DHT_PAGE: usize = 32;
/// Minimum seconds between DHT announces for the same torrent (25 minutes).
const DHT_TORRENT_INTERVAL_SECS: i64 = 25 * 60;

fn dht_cooldown_allows(due: Option<i64>, now: i64) -> bool {
    due.is_none_or(|d| now >= d || d > now.saturating_add(DHT_TORRENT_INTERVAL_SECS))
}

impl SessionActor {
    /// Starts a new announce sweep; pages are drained by `announce_dht_page`.
    pub(in crate::session) fn announce_dht(&mut self) {
        self.refresh_global_ip();
        let live = &self.inbox.state.torrents;
        self.network
            .local
            .dht_due
            .retain(|h, _| live.id_by_hash(h).is_some());
        self.network.dht_cursor = None;
        self.network.local.dht_sweeping = true;
    }

    pub(in crate::session) fn announce_dht_page(&mut self) {
        if !self.network.local.dht_sweeping {
            return;
        }
        let (Some(dht), Some(port)) = (&self.network.discovery.dht, self.network.port) else {
            self.network.local.dht_sweeping = false;
            return;
        };
        let now = self.inbox.seams.clock.now_unix();
        let lower = self.network.dht_cursor.map_or(Unbounded, Excluded);
        let mut last = None;
        let mut seen = 0;
        let mut announced = Vec::new();
        for (&id, entry) in self
            .inbox
            .state
            .torrents
            .torrents
            .range((lower, Unbounded))
            .take(DHT_PAGE)
        {
            (last, seen) = (Some(id), seen + 1);
            if !self.accepts_handshake(entry) {
                continue;
            }
            let private = entry
                .torrent
                .metainfo
                .as_ref()
                .is_some_and(|meta| meta.is_private);
            if private {
                continue;
            }
            let hash = entry.torrent.info_hash;
            if !dht_cooldown_allows(self.network.local.dht_due.get(&hash).copied(), now) {
                continue;
            }
            dht.announce_torrent(hash, port, false);
            announced.push(hash);
        }
        let next_due = now.saturating_add(DHT_TORRENT_INTERVAL_SECS);
        for hash in announced {
            self.network.local.dht_due.insert(hash, next_due);
        }
        self.network.dht_cursor = last;
        self.network.local.dht_sweeping = seen == DHT_PAGE;
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
    use tr_codec::{InfoHash, Port};

    use super::{DHT_TORRENT_INTERVAL_SECS, dht_cooldown_allows};
    use crate::discovery::dht::{DhtConfig, DhtHandle};
    use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
    use crate::net::bind::BindAddresses;
    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
    use crate::session::listeners::dht_event_channel;
    use crate::torrent::lifecycle::AddTorrentParams;

    fn sample_meta(tag: u8, is_private: bool) -> TorrentMetainfo {
        TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([tag; 20])),
            name: format!("dht-{tag}"),
            piece_size: 16_384,
            piece_count: 1,
            pieces: vec![[tag; 20]],
            total_size: 16_384,
            files: vec![TorrentFile {
                path: "f0".into(),
                length: 16_384,
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            }],
            is_private,
            ..TorrentMetainfo::default()
        }
    }

    #[test]
    fn dht_cooldown_enforces_twenty_five_minutes_and_handles_clock_step_back() {
        assert!(dht_cooldown_allows(None, 1_000));
        let due = Some(1_000 + DHT_TORRENT_INTERVAL_SECS);
        assert!(!dht_cooldown_allows(due, 1_000));
        assert!(!dht_cooldown_allows(due, 2_499));
        assert!(dht_cooldown_allows(due, 2_500));
        // Backwards clock jump past the interval must not freeze announcements.
        assert!(dht_cooldown_allows(Some(10_000), 1_000));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn announce_dht_page_enforces_cooldown_and_skips_private()
    -> Result<(), Box<dyn std::error::Error>> {
        let clock = ManualClock::new(1_000_000);
        let (mut actor, tmp) = make_actor(&clock, "dht-cd")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let binds = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::UpstreamCompat)?;
        let policy = DiscoveryPolicy::new(
            PrivacyProfile::UpstreamCompat,
            binds,
            DiscoveryToggles {
                dht: true,
                lpd: false,
                portmap: false,
                cookies: false,
            },
        );
        let (dht_tx, dht_rx) = dht_event_channel();
        let udp_tx = actor.network.udp.tx.clone();
        let dns = actor.work.dns.as_mut().ok_or("dns")?;
        let dht = DhtHandle::start(
            DhtConfig {
                bootstrap_file: PathBuf::new(),
                bootstrap_host: String::new(),
                max_nodes: 8,
                state_dir: actor.inbox.state.dirs.config.try_clone()?,
                v4_enabled: true,
                v6_enabled: false,
            },
            &actor.inbox.seams,
            policy,
            udp_tx,
            dht_tx,
            &mut actor.network.tasks,
            dns,
        )?;
        actor.network.discovery.dht = Some(dht);
        actor.network.dht = dht_rx;
        actor.network.port = Some(Port::new(51413)?);

        let (pub_m, priv_m) = (sample_meta(1, false), sample_meta(2, true));
        let (pub_h, priv_h) = (pub_m.info_hash.ok_or("h1")?, priv_m.info_hash.ok_or("h2")?);
        for (h, m) in [(pub_h, pub_m), (priv_h, priv_m)] {
            let id = actor.inbox.state.torrents.add(AddTorrentParams {
                info_hash: h,
                metainfo: Some(m),
                resume_bytes: None,
                is_new_torrent: false,
                ctor_paused: Some(true),
                download_dir: dl.clone(),
                incomplete_dir: None,
                now_unix: 1_000,
                has_local_data_override: Some(false),
            })?;
            actor
                .inbox
                .state
                .torrents
                .start(id, true, Some(false), 1_000, true)?;
        }

        actor.announce_dht();
        actor.announce_dht_page();
        assert_eq!(
            actor.network.local.dht_due.get(&pub_h),
            Some(&(1_000 + DHT_TORRENT_INTERVAL_SECS))
        );
        assert!(!actor.network.local.dht_due.contains_key(&priv_h));

        clock.advance(Duration::from_secs(1_499));
        actor.announce_dht();
        actor.announce_dht_page();
        assert_eq!(
            actor.network.local.dht_due.get(&pub_h),
            Some(&(1_000 + DHT_TORRENT_INTERVAL_SECS))
        );

        clock.advance(Duration::from_secs(1));
        actor.announce_dht();
        actor.announce_dht_page();
        assert_eq!(
            actor.network.local.dht_due.get(&pub_h),
            Some(&(2_500 + DHT_TORRENT_INTERVAL_SECS))
        );

        actor.network.discovery.dht = None;
        actor.network.tasks.shutdown().await;
        actor.work.tasks.shutdown().await;
        Ok(())
    }
}
