//! Paginated DHT announces: at most `DHT_PAGE` torrents per maintenance tick.

use std::ops::Bound::{Excluded, Unbounded};

use super::SessionActor;
use crate::session::on_peer::on_peer_wire::on_peer_wire_pex::{
    DHT_TORRENT_INTERVAL_SECS, dht_cooldown_allows,
};

#[path = "actor_dht_state.rs"]
mod actor_dht_state;

const DHT_PAGE: usize = 32;

impl SessionActor {
    pub(in crate::session) fn announce_dht(&mut self) {
        self.refresh_global_ip();
        self.reconcile_dht();
        if self.network.dht_runtime.effective_running {
            self.network.dht_cursor = None;
            self.network.local.dht_sweeping = true;
        }
    }

    pub(in crate::session) fn announce_dht_page(&mut self) {
        self.reconcile_dht();
        if !self.network.local.dht_sweeping || !self.network.dht_runtime.effective_running {
            return;
        }
        let (Some(dht), Some(port)) = (&self.network.discovery.dht, self.network.port) else {
            self.network.local.dht_sweeping = false;
            return;
        };
        let now = self.inbox.seams.clock.now_unix();
        let lower = self.network.dht_cursor.map_or(Unbounded, Excluded);
        let (mut last, mut seen, mut announced, mut active) = (None, 0, Vec::new(), Vec::new());
        for (&id, entry) in self
            .inbox
            .state
            .torrents
            .torrents
            .range((lower, Unbounded))
            .take(DHT_PAGE)
        {
            (last, seen) = (Some(id), seen + 1);
            if !self.is_torrent_dht_eligible(entry) {
                continue;
            }
            let hash = entry.torrent.info_hash;
            active.push((hash, id));
            if dht_cooldown_allows(self.network.local.dht_due.get(&hash).copied(), now) {
                dht.announce_torrent(hash, port, false);
                announced.push(hash);
            }
        }
        for (hash, id) in active {
            self.network.dht_runtime.active_torrents.insert(hash, id);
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
    use std::{io, net::SocketAddr, time::Duration};

    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::metainfo::MagnetMetainfo;
    use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcReply};
    use tr_codec::{InfoHash, Port, json::Value, wire::BT_PROTOCOL_HEADER};

    use crate::error::EngineError;
    use crate::net::{proxy::ProxyConfig, udp_mux::UdpTx};
    use crate::peer::{PeerAddr, TransportKind, handshake::mse::RetryPlan};
    use crate::seams::{ManualClock, PrivacyProfile};
    use crate::session::actor::actor_metadata::{
        MetadataDiskDone, MetadataInstallDone, MetadataKey, MetadataResult,
    };
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use crate::session::actor::{actor_dial::DialDone, actor_work::Completion};
    use crate::session::listeners::dht_event_channel;
    use crate::session::on_peer::on_peer_wire::on_peer_wire_pex::dht_test_support::{
        add_params, sample_meta, start_test_dht,
    };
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
    async fn proxy_handshake_timeout_preserves_retry_plan_but_tunnel_timeout_does_not() -> TestResult
    {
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
            PeerAddr::new(SocketAddr::from(([127, 0, 0, 1], 51413)))?,
        );
        let plain = RetryPlan::RetryPlain {
            transport: TransportKind::Tcp,
        };
        let is_to = |d: &DialDone| matches!(&d.result, Err(EngineError::Io(e)) if e.kind() == io::ErrorKind::TimedOut);
        for (enc, ok, delay, min_s, want) in [
            ("preferred", true, Duration::from_secs(25), 55, Some(plain)),
            ("required", true, Duration::ZERO, 30, None),
            ("preferred", false, Duration::ZERO, 30, None),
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
                t0.elapsed() >= Duration::from_secs(min_s)
                    && is_to(&done)
                    && done.retry.map(|r| r.plan) == want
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
        let (policy, dht) = start_test_dht(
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
            .add(add_params(hash, None, &dl, 1000))?;
        let entry = a.inbox.state.torrents.torrents.get(&id).ok_or("tor")?;
        let generation = entry.torrent.verify_generation;
        (a.announce_dht(), a.announce_dht_page());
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
            metainfo: Ok(sample_meta(7, true)),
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
        (a.network.discovery.dht = None, drop(dht));
        tokio::join!(
            a.network.tasks.shutdown(),
            a.network.sockets.shutdown(),
            a.work.tasks.shutdown()
        );
        Ok(())
    }
}
