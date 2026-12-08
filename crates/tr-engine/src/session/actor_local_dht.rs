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
    use std::{io, net::SocketAddr, path::PathBuf, time::Duration};

    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
    use tr_codec::{InfoHash, Port, json::Value, wire::BT_PROTOCOL_HEADER};

    use super::{DHT_TORRENT_INTERVAL_SECS, dht_cooldown_allows};
    use crate::discovery::dht::{DhtConfig, DhtHandle};
    use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
    use crate::error::EngineError;
    use crate::net::{bind::BindAddresses, proxy::ProxyConfig};
    use crate::peer::{PeerAddr, TransportKind, handshake::mse::RetryPlan};
    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use crate::session::actor::{actor_dial::DialDone, actor_work::Completion};
    use crate::session::listeners::dht_event_channel;
    use crate::torrent::lifecycle::AddTorrentParams;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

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
    async fn announce_dht_page_enforces_cooldown_and_skips_private() -> TestResult {
        let clock = ManualClock::new(1_000_000);
        let (mut actor, tmp) = make_actor(&clock, "dht-cd")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let binds = BindAddresses::parse("127.0.0.1", "", PrivacyProfile::UpstreamCompat)?;
        let toggles = DiscoveryToggles {
            dht: true,
            lpd: false,
            portmap: false,
            cookies: false,
        };
        let policy = DiscoveryPolicy::new(PrivacyProfile::UpstreamCompat, binds, toggles);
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
        let tor = &mut actor.inbox.state.torrents;
        for (h, m) in [(pub_h, pub_m), (priv_h, priv_m)] {
            let id = tor.add(AddTorrentParams {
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
            tor.start(id, true, Some(false), 1_000, true)?;
        }

        for (step, want) in [(0, 1_000), (1_499, 1_000), (1, 2_500)] {
            if step > 0 {
                clock.advance(Duration::from_secs(step));
            }
            actor.announce_dht();
            actor.announce_dht_page();
            assert_eq!(
                actor.network.local.dht_due.get(&pub_h),
                Some(&(want + DHT_TORRENT_INTERVAL_SECS))
            );
            assert!(!actor.network.local.dht_due.contains_key(&priv_h));
        }

        actor.network.discovery.dht = None;
        tokio::join!(actor.network.tasks.shutdown(), actor.work.tasks.shutdown());
        Ok(())
    }

    async fn drive_paused<T>(
        fut: impl std::future::Future<Output = io::Result<T>>,
    ) -> io::Result<T> {
        tokio::pin!(fut);
        let limit = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            tokio::select! {
                biased;
                out = &mut fut => return out,
                () = tokio::task::yield_now() => {
                    if std::time::Instant::now() >= limit {
                        return Err(io::Error::new(io::ErrorKind::TimedOut, "setup"));
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
        }
    }

    async fn accept_connect(ln: &TcpListener) -> io::Result<TcpStream> {
        let (mut s, mut req) = (ln.accept().await?.0, Vec::new());
        while !req.ends_with(b"\r\n\r\n") && req.len() < 4096 {
            req.push(s.read_u8().await?);
        }
        Ok(s)
    }

    async fn finish_proxy(mut s: TcpStream) -> io::Result<TcpStream> {
        s.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await?;
        let mut head = [0u8; 20];
        s.read_exact(&mut head).await?;
        assert!(head != BT_PROTOCOL_HEADER);
        Ok(s)
    }

    #[tokio::test(flavor = "current_thread", start_paused = true)]
    async fn proxy_handshake_timeout_preserves_retry_plan_but_tunnel_timeout_does_not() -> TestResult
    {
        let (mut actor, tmp) = make_actor(&ManualClock::new(200_000), "proxy-to")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (_tid, pid, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://127.0.0.1:{}", ln.local_addr()?.port());
        actor.network.dial.proxy = Some(ProxyConfig::parse(&url)?);
        let hash = InfoHash::from_bytes([0x55; 20]);
        let peer = PeerAddr::new(SocketAddr::from(([127, 0, 0, 1], 51413)))?;
        let plain = RetryPlan::RetryPlain {
            transport: TransportKind::Tcp,
        };
        let is_to = |d: &DialDone| matches!(&d.result, Err(EngineError::Io(e)) if e.kind() == io::ErrorKind::TimedOut);
        for (enc, ok, delay, min_secs, want) in [
            ("preferred", true, Duration::from_secs(25), 55, Some(plain)),
            ("required", true, Duration::ZERO, 30, None),
            ("preferred", false, Duration::ZERO, 30, None),
        ] {
            let raw = &mut actor.inbox.config.raw_settings;
            raw.as_object_mut()
                .ok_or("obj")?
                .insert("encryption".into(), Value::from(enc));
            let t0 = tokio::time::Instant::now();
            assert!(actor.dial_tcp(peer, hash)?);
            let s = drive_paused(accept_connect(&ln)).await?;
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let _held = if ok {
                drive_paused(finish_proxy(s)).await?
            } else {
                s
            };
            let ev = actor.work.completed.recv().await;
            actor.work.pending = actor.work.pending.saturating_sub(1);
            let Some(Completion::Dial(done)) = ev else {
                return Err("expected Dial".into());
            };
            assert!(
                t0.elapsed() >= Duration::from_secs(min_secs)
                    && is_to(&done)
                    && done.retry.map(|r| r.plan) == want,
                "{enc}/{ok}/{:?}",
                t0.elapsed()
            );
            actor.network.dial.in_flight_proxy.remove(&done.target);
        }
        actor.disconnect(pid);
        tokio::join!(
            actor.work.tasks.shutdown(),
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown()
        );
        Ok(())
    }
}
