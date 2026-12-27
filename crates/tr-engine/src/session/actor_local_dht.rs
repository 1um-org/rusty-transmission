//! Paginated DHT announces: at most `DHT_PAGE` torrents per maintenance tick.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Excluded, Included, Unbounded};

use tokio::sync::oneshot::{self, error::TryRecvError};
use tr_codec::InfoHash;

use super::SessionActor;
use crate::session::on_peer::PeerBook;

#[path = "actor_dht_state.rs"]
mod actor_dht_state;

const DHT_PAGE: usize = 32;
const DHT_RETRY_MIN_SECS: i64 = 5;
const DHT_RETRY_MAX_SECS: i64 = 5 * 60;

/// Announces the DHT has not admitted yet. `dht_due` holds the retry time.
#[derive(Default)]
pub(in crate::session) struct DhtAdmission {
    pending: Vec<(InfoHash, oneshot::Receiver<bool>)>,
    /// Oldest retry time first, so refused torrents take turns.
    retry: BTreeSet<(i64, InfoHash)>,
    failures: BTreeMap<InfoHash, u32>,
}

impl DhtAdmission {
    fn refuse(&mut self, hash: InfoHash, now: i64, due: &mut BTreeMap<InfoHash, i64>) {
        let failures = self.failures.entry(hash).or_default();
        let delay = (DHT_RETRY_MIN_SECS << (*failures).min(6)).min(DHT_RETRY_MAX_SECS);
        *failures = failures.saturating_add(1);
        let at = now.saturating_add(delay);
        due.insert(hash, at);
        self.retry.insert((at, hash));
    }

    fn collect(&mut self, now: i64, due: &mut BTreeMap<InfoHash, i64>) {
        for (hash, mut reply) in std::mem::take(&mut self.pending) {
            let admitted = match reply.try_recv() {
                Err(TryRecvError::Empty) => {
                    self.pending.push((hash, reply));
                    continue;
                }
                result => result.unwrap_or(false),
            };
            // No `dht_due` entry means the torrent was cancelled meanwhile.
            if admitted || !due.contains_key(&hash) {
                self.failures.remove(&hash);
            } else {
                self.refuse(hash, now, due);
            }
        }
    }

    /// Up to `limit` refused hashes whose retry time has come.
    fn take_ready(
        &mut self,
        limit: usize,
        now: i64,
        due: &BTreeMap<InfoHash, i64>,
    ) -> Vec<InfoHash> {
        let mut ready = Vec::new();
        while ready.len() < limit
            && let Some(&(at, hash)) = self.retry.first()
            && at <= now
        {
            self.retry.pop_first();
            if due.get(&hash) == Some(&at) {
                ready.push(hash);
            } else {
                self.failures.remove(&hash);
            }
        }
        ready
    }
}

impl SessionActor {
    pub(in crate::session) fn announce_dht(&mut self) {
        self.refresh_global_ip();
        self.reconcile_dht();
        // A running sweep keeps its cursor: restarting here would starve the tail of large sets.
        if self.network.dht_runtime.effective_running && !self.network.local.dht_sweeping {
            self.start_dht_sweep();
        }
    }

    /// A sweep ends at the newest torrent present now, so later additions cannot extend it.
    fn start_dht_sweep(&mut self) {
        let last = self.inbox.state.torrents.torrents.last_key_value();
        self.network.dht_end = last.map(|(&id, _)| id);
        self.network.dht_cursor = None;
        self.network.local.dht_sweeping = self.network.dht_end.is_some();
    }

    pub(in crate::session) fn announce_dht_page(&mut self) {
        self.reconcile_dht();
        let now = self.inbox.seams.clock.now_unix();
        let local = &mut self.network.local;
        local.dht_admit.collect(now, &mut local.dht_due);
        if !self.network.dht_runtime.effective_running {
            return;
        }
        let (Some(dht), Some(port)) = (self.network.discovery.dht.clone(), self.network.port)
        else {
            self.network.local.dht_sweeping = false;
            return;
        };
        let local = &mut self.network.local;
        let end = self.network.dht_end.filter(|_| local.dht_sweeping);
        // One page of attempts per tick. A running sweep keeps half from the retries.
        let share = if end.is_some() {
            DHT_PAGE / 2
        } else {
            DHT_PAGE
        };
        let mut hashes = local.dht_admit.take_ready(share, now, &local.dht_due);
        if let Some(end) = end {
            let lower = self.network.dht_cursor.map_or(Unbounded, Excluded);
            let (mut last, mut seen, mut active) = (self.network.dht_cursor, 0, Vec::new());
            let mut full = false;
            for (&id, entry) in self
                .inbox
                .state
                .torrents
                .torrents
                .range((lower, Included(end)))
                .take(DHT_PAGE)
            {
                if self.is_torrent_dht_eligible(entry) {
                    let hash = entry.torrent.info_hash;
                    let local = &self.network.local;
                    let due = local.dht_due.get(&hash).copied();
                    let waiting = due.is_some_and(|at| local.dht_admit.retry.contains(&(at, hash)));
                    // A retry taken above still has its old due time: never send it twice.
                    if !waiting
                        && PeerBook::dht_cooldown_allows(due, now)
                        && !hashes.contains(&hash)
                    {
                        // Out of budget: the next tick resumes at this torrent.
                        full = hashes.len() == DHT_PAGE;
                        if full {
                            break;
                        }
                        hashes.push(hash);
                    }
                    active.push((hash, id));
                }
                (last, seen) = (Some(id), seen + 1);
            }
            for (hash, id) in active {
                self.network.dht_runtime.active_torrents.insert(hash, id);
            }
            self.network.dht_cursor = last;
            self.network.local.dht_sweeping = full || (seen == DHT_PAGE && last < Some(end));
        }
        // Retries take whatever the sweep left unused.
        let local = &mut self.network.local;
        let spare = DHT_PAGE - hashes.len();
        hashes.extend(local.dht_admit.take_ready(spare, now, &local.dht_due));
        let next_due = now.saturating_add(PeerBook::DHT_TORRENT_INTERVAL_SECS);
        let local = &mut self.network.local;
        for hash in hashes {
            local.dht_due.insert(hash, next_due);
            match dht.announce_torrent(hash, port, false) {
                Some(reply) => local.dht_admit.pending.push((hash, reply)),
                None => local.dht_admit.refuse(hash, now, &mut local.dht_due),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{io, net::SocketAddr, time::Duration};

    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::metainfo::MagnetMetainfo;
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcReply};
    use tr_codec::{InfoHash, Port, json::Value, wire::BT_PROTOCOL_HEADER};

    use crate::discovery::dht::DHT_COMMAND_CAPACITY;
    use crate::error::EngineError;
    use crate::net::{proxy::ProxyConfig, udp_mux::UdpTx};
    use crate::peer::PeerAddr;
    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_metadata::{
        MetadataDiskDone, MetadataInstallDone, MetadataKey, MetadataResult,
    };
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use crate::session::actor::{actor_dial::DialDone, actor_work::Completion};
    use crate::session::listeners::dht_event_channel;
    use crate::session::on_peer::PeerBook;
    use crate::torrent::magnet_dl::MagnetDownload;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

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
    async fn proxy_handshake_and_tunnel_timeouts_plan_no_plaintext_retry() -> TestResult {
        let (mut a, tmp) = make_actor(&ManualClock::new(200_000), "proxy-to")?;
        let (_tid, pid, _srv) = attach_fext_seed_peer(
            &mut a,
            tmp.0.join("downloads").to_string_lossy().into_owned(),
        )
        .await?;
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        a.network.dial.proxy = Some(ProxyConfig::parse(&format!(
            "http://127.0.0.1:{}",
            ln.local_addr()?.port()
        ))?);
        let (hash, peer) = (
            InfoHash::from_bytes([0x55; 20]),
            PeerAddr::new(SocketAddr::from(([127, 0, 0, 2], 51413)))?,
        );
        let is_to = |d: &DialDone| matches!(&d.result, Err(EngineError::Io(e)) if e.kind() == io::ErrorKind::TimedOut);
        for (enc, ok, delay, min_s) in [
            ("preferred", true, Duration::from_secs(25), 55),
            ("required", true, Duration::ZERO, 30),
            ("preferred", false, Duration::ZERO, 30),
        ] {
            a.inbox
                .config
                .raw_settings
                .as_object_mut()
                .ok_or("obj")?
                .insert("encryption".into(), Value::from(enc));
            let t0 = tokio::time::Instant::now();
            assert!(a.dial_tcp(peer, hash)?);
            let s = drive_paused(accept_connect(&ln)).await?;
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let _held = if ok {
                drive_paused(finish_proxy(s)).await?
            } else {
                s
            };
            let ev = a.work.completed.recv().await;
            a.work.pending = a.work.pending.saturating_sub(1);
            let Some(Completion::Dial(done)) = ev else {
                return Err("expected Dial".into());
            };
            assert!(
                t0.elapsed() >= Duration::from_secs(min_s) && is_to(&done) && done.retry.is_none()
            );
            a.network.dial.in_flight_proxy.remove(&done.target);
        }
        a.disconnect(pid);
        tokio::join!(
            a.work.tasks.shutdown(),
            a.network.sockets.shutdown(),
            a.network.tasks.shutdown()
        );
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dht_retry_due_on_the_sweep_page_is_sent_once() -> TestResult {
        const NOW: i64 = 1_000;
        let (mut a, tmp) = make_actor(&ManualClock::new(1_000_000), "dht-overlap")?;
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
        let port = Port::new(51413)?;
        (a.network.dht, a.network.port) = (rx, Some(port));
        let hash = InfoHash::from_bytes([7; 20]);
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let params = PeerBook::add_params(hash, None, &dl, 1_000);
        let _ = a.inbox.state.torrents.add(params)?;
        let local = &mut a.network.local;
        local.dht_admit.refuse(hash, NOW - 60, &mut local.dht_due);
        a.announce_dht();
        // Nothing yields, so the DHT task drains nothing: leave exactly one free slot.
        for _ in 1..DHT_COMMAND_CAPACITY {
            assert!(
                dht.announce_torrent(InfoHash::from_bytes([1; 20]), port, false)
                    .is_some()
            );
        }
        a.announce_dht_page();
        let local = &a.network.local;
        assert_eq!(local.dht_admit.pending.len(), 1);
        assert!(local.dht_admit.retry.is_empty());
        let cooled = NOW + PeerBook::DHT_TORRENT_INTERVAL_SECS;
        assert_eq!(local.dht_due.get(&hash), Some(&cooled));
        a.network.discovery.dht = None;
        tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
        Ok(())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn review_metadata_transition() -> TestResult {
        let clock = ManualClock::new(1_000_000);
        let (mut a, tmp) = make_actor(&clock, "late-metadata")?;
        let prof = PrivacyProfile::VpnNetns;
        a.inbox.config.profile = prof;
        let ((udp, mut queue), (peers, events), dns) =
            (UdpTx::channel(), dht_event_channel(), a.network.dns.clone());
        let (dir, seams, tasks) = (
            &a.inbox.state.dirs.config,
            &a.inbox.seams,
            &mut a.network.tasks,
        );
        let (policy, dht) = PeerBook::start_test_dht(
            prof, "0.0.0.0", 300, dir, seams, udp, peers, tasks, dns, true,
        )?;
        (a.network.discovery.policy, a.network.discovery.dht) = (policy, Some(dht.clone()));
        (a.network.dht, a.network.port) = (events, Some(Port::new(51413)?));
        let (remote, wait) = ("127.0.0.1:7001".parse()?, Duration::from_secs(1));
        let reply = |tid, token| KrpcMessage {
            tid,
            body: KrpcBody::Reply(KrpcReply {
                id: [42; 20],
                token,
                ..Default::default()
            }),
        };
        dht.add_node(remote);
        for _ in 0..2 {
            let p = tokio::time::timeout(wait, queue.recv())
                .await?
                .ok_or("boot")?;
            let msg = reply(KrpcMessage::decode(&p.payload)?.tid, None).encode()?;
            dht.handle_packet(remote, msg);
        }
        let hash = InfoHash::from_bytes([7; 20]);
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let id = a
            .inbox
            .state
            .torrents
            .add(PeerBook::add_params(hash, None, &dl, 1000))?;
        let entry = a.inbox.state.torrents.torrents.get(&id).ok_or("tor")?;
        let generation = entry.torrent.verify_generation;
        a.announce_dht();
        a.announce_dht_page();
        assert!(a.telemetry.discovery.dht_effective_running);
        let pkt = tokio::time::timeout(wait, queue.recv()).await?.ok_or("q")?;
        let q = KrpcMessage::decode(&pkt.payload)?;
        assert!(
            matches!(q.body, KrpcBody::Query(KrpcQuery::GetPeers { info_hash, .. }) if info_hash == hash)
        );
        let mag = MagnetMetainfo {
            info_hash: Some(hash),
            ..Default::default()
        };
        let res = MetadataResult {
            download: MagnetDownload::new(mag, 1024)?,
            metainfo: Ok(PeerBook::sample_meta(7, true)),
        };
        let key = MetadataKey {
            peer: None,
            torrent: id,
            hash,
            generation,
            size: 1024,
        };
        let done = MetadataInstallDone {
            key,
            result: Ok(res),
        };
        a.finish_metadata(MetadataDiskDone::Install(Box::new(done)));
        assert!(!a.telemetry.discovery.dht_effective_running && queue.is_empty());
        clock.advance(Duration::from_secs(1));
        dht.handle_packet(remote, reply(q.tid, Some(vec![1, 2, 3])).encode()?);
        assert!(
            tokio::time::timeout(Duration::from_millis(80), queue.recv())
                .await
                .is_err()
        );
        a.network.discovery.dht = None;
        drop(dht);
        tokio::join!(
            a.network.tasks.shutdown(),
            a.network.sockets.shutdown(),
            a.work.tasks.shutdown()
        );
        Ok(())
    }
}
