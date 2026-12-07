//! Monotonic seed-limit enforcement (ratio / idle) in bounded maintenance slices.

use std::ops::Bound::{Excluded, Unbounded};

use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
use tr_codec::url::Url;

use super::SessionActor;
use crate::discovery::announcer::{AnnounceEvent, TrackerRunState};
use crate::session::cmd_torrent::cmd_torrent_storage::{
    allow_manual_ratio_restart, seed_limit_args,
};
use crate::session::scripts::{self, ScriptEvent};
use crate::torrent::state::{TorrentEntry, has_total_bytes, is_done};
use crate::torrent::{TorrentId, TorrentState};

const SEED_SCAN_PER_CALL: usize = 256;

impl SessionActor {
    /// Stops at most one slice of seeding torrents that reached their ratio or idle limit.
    pub(in crate::session) fn enforce_seed_limits(&mut self, now_unix: i64) {
        self.announce_dht_page();
        let (defaults, ratio, idle) = seed_limit_args(&self.inbox.config.raw_settings);
        let lower = self.network.local.seed_cursor.map_or(Unbounded, Excluded);
        let slice: Vec<TorrentId> = self
            .inbox
            .state
            .torrents
            .torrents
            .range((lower, Unbounded))
            .take(SEED_SCAN_PER_CALL)
            .map(|(&id, _)| id)
            .collect();
        self.network.local.seed_cursor = (slice.len() == SEED_SCAN_PER_CALL)
            .then(|| slice.last().copied())
            .flatten();
        let mono = self.now_utp();
        for id in slice {
            let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
                continue;
            };
            if !is_done(entry) {
                continue;
            }
            let size = if entry.resume.dnd.iter().any(|&d| d) {
                has_total_bytes(&entry.torrent)
            } else {
                entry.torrent.blocks.total_size()
            };
            let state = entry.seed_limit_state(false, true, size, now_unix, Some(mono));
            if entry.torrent.state != TorrentState::Running {
                let reached = entry.limits(defaults).seed_ratio_progress(ratio, state);
                // Runtime-only marker, re-derived after a restart (stopped at/over the limit).
                entry.flags.finished_by_limit |= reached.is_some_and(|p| p.left == 0);
                continue;
            }
            if entry.flags.finished_by_limit
                && allow_manual_ratio_restart(entry, defaults, ratio, state)
            {
                continue;
            }
            if entry
                .limits(defaults)
                .stop_seed_reason(ratio, idle, state)
                .is_none()
            {
                continue;
            }
            let hash = entry.torrent.info_hash;
            if self.inbox.state.torrents.stop(id, now_unix, true).is_err() {
                continue;
            }
            if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                entry.flags.finished_by_limit = true;
                entry.torrent.mark_changed(now_unix);
            }
            if let Some(entry) = self.inbox.state.torrents.torrents.get(&id)
                && let Some(dns) = &mut self.work.dns
            {
                let (cfg, seams) = (&self.inbox.config, &self.inbox.seams);
                let r = &entry.resume;
                let dir = r.incomplete_dir.as_deref().filter(|d| !d.is_empty());
                let dir = dir.or(r.download_dir.as_deref().filter(|d| !d.is_empty()));
                let dir = dir.map_or(cfg.config_dir.as_path(), std::path::Path::new);
                let ev = ScriptEvent::DoneSeeding;
                if let Err(e) = scripts::submit_hook(dns, cfg, seams, ev, entry, dir) {
                    log::warn!("done-seeding hook: {e}");
                }
            }
            self.network
                .discovery
                .announcer
                .queue_event(hash, AnnounceEvent::Stopped, now_unix);
            self.touch_view();
        }
    }

    /// Dynamically overlays `default_trackers` onto public torrents with metadata.
    pub(in crate::session) fn sync_default_trackers(&mut self, now_unix: i64) {
        let raw = &self.inbox.config.raw_settings;
        let state = &self.inbox.state;
        let ann = &mut self.network.discovery.announcer;
        for entry in state.torrents.torrents.values() {
            if entry.flags.is_deleting {
                continue;
            }
            let hash = entry.torrent.info_hash;
            let desired = effective_trackers(entry, state.magnets.get(&hash), raw);
            let mut valid: Vec<(usize, &str)> = desired
                .entries()
                .iter()
                .filter(|e| Url::parse_tracker(&e.announce).is_ok())
                .map(|e| (e.tier as usize, e.announce.as_str()))
                .collect();
            let stats = ann.tracker_stats(hash);
            let mut current: Vec<(usize, &str)> = stats
                .iter()
                .map(|s| (s.tier, s.announce_url.as_str()))
                .collect();
            valid.sort_unstable();
            current.sort_unstable();
            if valid == current {
                continue;
            }
            let active_entry = entry.torrent.state == TorrentState::Running;
            if !active_entry
                && stats
                    .iter()
                    .any(|s| matches!(s.state, TrackerRunState::Active | TrackerRunState::Queued))
            {
                continue;
            }
            let running = ann.is_running(hash) || active_entry;
            ann.register(hash, &desired, now_unix);
            if running {
                ann.queue_event(hash, AnnounceEvent::Started, now_unix);
            }
        }
    }
}

/// Effective tracker list for `entry`: torrent trackers plus `default_trackers` ONLY when
/// metadata is present and `is_private == false` (never for magnets or private torrents).
pub(in crate::session) fn effective_trackers(
    entry: &TorrentEntry,
    magnet: Option<&MagnetMetainfo>,
    raw: &Value,
) -> AnnounceList {
    let mut list = entry
        .torrent
        .metainfo
        .as_ref()
        .map(|m| &m.announce_list)
        .or_else(|| magnet.map(|m| &m.announce_list))
        .cloned()
        .unwrap_or_default();
    if entry
        .torrent
        .metainfo
        .as_ref()
        .is_some_and(|m| !m.is_private)
    {
        crate::session::settings::merge_default_trackers(raw, &mut list, false);
    }
    list
}

#[cfg(test)]
mod review_fix_tests {
    use std::{io, net::SocketAddr};
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::TcpListener;
    use tr_codec::{InfoHash, Port, json::Value, wire::BT_PROTOCOL_HEADER};

    use crate::net::proxy::ProxyConfig;
    use crate::peer::{PeerAddr, TransportKind, handshake::mse::RetryPlan};
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use crate::session::actor::{SessionActor, actor_dial::DialDone, actor_work::Completion};
    use crate::session::listeners::HandshakeRetry;

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

    async fn step_proxy(ln: &TcpListener, a: &mut SessionActor) -> Res<([u8; 20], DialDone)> {
        let accept = async {
            let (mut s, mut req, mut head) = (ln.accept().await?.0, Vec::new(), [0u8; 20]);
            while !req.ends_with(b"\r\n\r\n") && req.len() < 4096 {
                req.push(s.read_u8().await?);
            }
            s.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await?;
            s.read_exact(&mut head).await?;
            Ok::<[u8; 20], io::Error>(head)
        };
        let (hdr, ev) = tokio::join!(accept, a.work.completed.recv());
        a.work.pending = a.work.pending.saturating_sub(1);
        match ev {
            Some(Completion::Dial(done)) => Ok((hdr?, *done)),
            _ => Err("expected Dial".into()),
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn proxy_dial_preserves_retry_plain_and_honors_encryption_required() -> Res {
        let clock = ManualClock::new(200_000);
        let (mut actor, tmp) = make_actor(&clock, "proxy-retry")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (_tid, pid, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://127.0.0.1:{}", ln.local_addr()?.port());
        actor.network.dial.proxy = Some(ProxyConfig::parse(&url)?);
        let (hash, transport) = (InfoHash::from_bytes([0x55; 20]), TransportKind::Tcp);
        let peer = PeerAddr::new(SocketAddr::from(([127, 0, 0, 1], 51413)))?;
        let (target, plain) = (
            (hash, peer.socket_addr()),
            RetryPlan::RetryPlain { transport },
        );
        assert!(actor.dial_tcp(peer, hash)?);
        let (h1, d1) = step_proxy(&ln, &mut actor).await?;
        assert!(h1 != BT_PROTOCOL_HEADER && d1.retry.map(|r| r.plan) == Some(plain));
        actor.finish_dial(d1);
        assert!(actor.network.dial.in_flight_proxy.contains(&target));
        let (h2, d2) = step_proxy(&ln, &mut actor).await?;
        assert!(h2 == BT_PROTOCOL_HEADER && d2.retry.is_none());
        actor.finish_dial(d2);
        let raw = &mut actor.inbox.config.raw_settings;
        raw.as_object_mut()
            .ok_or("obj")?
            .insert("encryption".into(), Value::from("required"));
        let retry = Some(HandshakeRetry {
            hash,
            peer,
            plan: plain,
            utp: None,
        });
        actor.finish_dial(DialDone {
            target,
            result: Err(io::Error::other("drop").into()),
            retry,
        });
        assert!(!actor.network.dial.in_flight_proxy.contains(&target));
        assert!(!actor.dial_tcp_with_plain(peer, hash, Some(true))?);
        actor.disconnect(pid);
        tokio::join!(
            actor.work.tasks.shutdown(),
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown()
        );
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn rollback_failure_schedules_rebind_retry_and_recovers_when_port_freed() -> Res {
        let (mut actor, _tmp) = make_actor(&ManualClock::new(200_000_000), "rebind-retry")?;
        let blocker = loop {
            let l = TcpListener::bind("127.0.0.1:0").await?;
            if std::net::UdpSocket::bind(("127.0.0.1", l.local_addr()?.port())).is_ok() {
                break l;
            }
        };
        let port = blocker.local_addr()?.port();
        let expected = Port::new(port)?;
        let pairs = [
            ("bind_address_ipv4", Value::from("127.0.0.1")),
            ("bind_address_ipv6", Value::from("")),
            ("peer_port", Value::from(u64::from(port))),
            ("dht_enabled", Value::from(false)),
            ("lpd_enabled", Value::from(false)),
            ("port_forwarding_enabled", Value::from(false)),
        ];
        actor.inbox.config.raw_settings =
            Value::Object(pairs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect());
        actor.network.port = None;
        actor.rollback_network(Some(expected)).await;
        assert!(actor.network.port.is_none() && actor.network.local.rebind_retry.is_some());
        actor.maybe_retry_rebind().await;
        assert!(actor.network.port.is_none());
        drop(blocker);
        if let Some((_, at)) = &mut actor.network.local.rebind_retry {
            *at = tokio::time::Instant::now();
        }
        actor.maybe_retry_rebind().await;
        assert_eq!(
            (
                actor.network.port,
                actor.network.local.rebind_retry.is_none()
            ),
            (Some(expected), true)
        );
        let _c = tokio::net::TcpStream::connect(("127.0.0.1", port)).await?;
        assert!(actor.network.tcp.recv().await.is_some());
        tokio::join!(
            actor.network.sockets.shutdown(),
            actor.network.tasks.shutdown()
        );
        Ok(())
    }
}
