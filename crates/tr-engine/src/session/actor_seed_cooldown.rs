#![forbid(unsafe_code)]

//! Outbound dial candidate filtering, failure backoff, and seed-cooldown hooks.

use std::net::SocketAddr;

use tr_codec::InfoHash;

use crate::peer::PeerAddr;
use crate::session::actor::SessionActor;
use crate::torrent::TorrentId;

impl SessionActor {
    pub(in crate::session::actor) fn record_dial_err(
        &mut self,
        hash: InfoHash,
        addr: SocketAddr,
        timed_out: bool,
    ) {
        if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash) {
            if timed_out {
                let now = self.inbox.seams.clock.now_unix();
                self.network.manager.record_dial_timeout(id, addr, now);
            } else {
                self.network.manager.record_dial_failure(id, addr);
            }
        }
    }

    pub(in crate::session::actor) fn drain_failed_dials(&mut self) {
        for ((hash, addr), timed_out) in self.network.handshakes.take_failed() {
            self.record_dial_err(hash, addr, timed_out);
        }
    }

    pub(super) fn next_dial_candidates(&mut self, now: i64) -> Vec<(TorrentId, PeerAddr)> {
        let st = &self.inbox.state;
        let (torrents, hs, dial) = (
            &st.torrents.torrents,
            &self.network.handshakes,
            &self.network.dial,
        );
        let pick = self.network.manager.next_dial_candidates_excluding(
            now,
            8,
            5,
            &st.blocklist,
            |id, addr| {
                torrents.get(&id).is_some_and(|e| {
                    let key = (e.torrent.info_hash, addr);
                    hs.has_outbound(&key)
                        || dial.in_flight_proxy.contains(&key)
                        || dial
                            .waiting
                            .values()
                            .any(|(h, p, _)| *h == key.0 && p.socket_addr() == addr)
                })
            },
        );
        let unix = (self.now_utp() / 1000) as i64;
        pick.into_iter()
            .filter(|(_, peer, _)| {
                !self
                    .network
                    .strikes
                    .is_banned(peer.socket_addr().ip(), unix)
            })
            .map(|(id, peer, _)| (id, peer))
            .collect()
    }
}

#[cfg(test)]
mod retry_enc_tests {
    use std::io;
    use std::time::Duration;

    use tokio::io::AsyncReadExt as _;
    use tokio::net::TcpListener;
    use tr_codec::{InfoHash, json::Value, wire::BT_PROTOCOL_HEADER};

    use crate::peer::PeerAddr;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };

    #[tokio::test(flavor = "current_thread")]
    async fn queued_retry_plain_is_dropped_under_encryption_required()
    -> Result<(), Box<dyn std::error::Error>> {
        let clock = ManualClock::new(200_000);
        let (mut actor, tmp) = make_actor(&clock, "retry-enc")?;
        let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
        let (_tid, pid, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let (target, hash) = (ln.local_addr()?, InfoHash::from_bytes([0x55; 20]));
        let peer = PeerAddr::new(target)?;
        assert!(actor.dial_tcp(peer, hash)?);
        let accept = async {
            let (mut s, mut head) = (ln.accept().await?.0, [0u8; 20]);
            s.read_exact(&mut head).await?;
            Ok::<[u8; 20], io::Error>(head)
        };
        let (hdr, done) = tokio::join!(accept, actor.network.handshakes.join_next());
        assert!(hdr? != BT_PROTOCOL_HEADER && done.is_some());
        let raw = &mut actor.inbox.config.raw_settings;
        raw.as_object_mut()
            .ok_or("obj")?
            .insert("encryption".into(), Value::from("required"));
        actor.drain_handshake_retries();
        assert!(!actor.network.handshakes.has_outbound(&(hash, target)));
        let wait = tokio::time::timeout(Duration::from_millis(50), ln.accept());
        assert!(wait.await.is_err() && !actor.dial_tcp_with_plain(peer, hash, Some(true))?);
        actor.disconnect(pid);
        actor.work.tasks.shutdown().await;
        actor.network.sockets.shutdown().await;
        actor.network.tasks.shutdown().await;
        Ok(())
    }
}
