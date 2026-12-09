//! Establish outbound peer links and prime the peer-wire session.

use std::io;
use std::net::SocketAddr;

use tokio::time::{Instant, timeout_at};
use tr_codec::InfoHash;

use crate::error::EngineError;
use crate::net::bind::connect_tcp;
use crate::net::proxy::{ProxyConfig, ProxyScheme};
use crate::net::tls::SharedTlsConfig;
use crate::peer::handshake::{EncryptionMode, HandshakeAttempt};
use crate::peer::io::PeerTransport;
use crate::peer::{PeerAddr, TransportKind};
use crate::session::actor::actor_peer::actor_peer_pre::{post_tcp_dial, pre_handshake_tcp_dial};
use crate::session::listeners::HANDSHAKE_TIMEOUT;

#[path = "actor_dial_pieces.rs"]
mod actor_dial_pieces;
#[path = "actor_dial_prime.rs"]
mod actor_dial_prime;
#[path = "actor_dial_refill.rs"]
mod actor_dial_refill;
#[path = "actor_dial_select.rs"]
mod actor_dial_select;
pub(super) use actor_dial_pieces::{WantPlan, clear_partial, note_block, wanted_pieces, with_plan};

pub(super) use super::actor_reload::{DialDone, DialState};
use super::{Completion, SessionActor, accepts_wire};
use crate::spawner::DnsProcPool;

/// Upper bound on uTP dials awaiting handshake, matching the outbound pending budget.
const UTP_WAITING_CAP: usize = 32;

impl SessionActor {
    pub(super) fn record_dial_err(&mut self, hash: InfoHash, addr: SocketAddr, timed_out: bool) {
        if let Some(id) = self.inbox.state.torrents.id_by_hash(&hash) {
            if timed_out {
                let now = self.inbox.seams.clock.now_unix();
                self.network.manager.record_dial_timeout(id, addr, now);
            } else {
                self.network.manager.record_dial_failure(id, addr);
            }
        }
    }

    pub(super) fn drain_failed_dials(&mut self) {
        for ((hash, addr), timed_out) in self.network.handshakes.take_failed() {
            self.record_dial_err(hash, addr, timed_out);
        }
    }

    pub(super) fn dial_peers(&mut self) {
        if self.network.port.is_none() {
            return;
        }
        let now = self.inbox.seams.clock.now_unix();
        self.drain_failed_dials();
        self.drain_handshake_retries();
        if self.network.handshakes.is_full_for(false) {
            return;
        }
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
        let (utp_ok, tcp_ok, utp_first) =
            crate::session::on_io::transport_prefs(&self.inbox.config.raw_settings);
        let try_utp = utp_ok && self.network.dial.proxy.is_none();
        let unix = (self.now_utp() / 1000) as i64;
        for (id, peer, _) in pick {
            if self
                .network
                .strikes
                .is_banned(peer.socket_addr().ip(), unix)
            {
                continue;
            }
            let torrents = &self.inbox.state.torrents.torrents;
            let Some(entry) = torrents.get(&id).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let hash = entry.torrent.info_hash;
            let (now_utp, net) = (self.now_utp(), &mut self.network);
            let mut dial_utp = || {
                if net.dial.waiting.len() >= UTP_WAITING_CAP {
                    return false;
                }
                let Ok(conn) = net.utp.connect(peer.socket_addr(), now_utp) else {
                    return false;
                };
                net.dial.waiting.insert(conn, (hash, peer, false));
                true
            };
            if utp_first && try_utp && dial_utp() {
                continue;
            }
            if !tcp_ok {
                if utp_first || !try_utp || !dial_utp() {
                    self.network
                        .manager
                        .undo_dial_attempt(id, peer.socket_addr(), now);
                }
                continue;
            }
            match self.dial_tcp(peer, hash) {
                Ok(true) => {}
                Ok(false) => self
                    .network
                    .manager
                    .undo_dial_attempt(id, peer.socket_addr(), now),
                Err(error) => log::debug!("Peer dial admission failed: {error}"),
            }
        }
    }

    pub(super) fn dial_tcp(&mut self, peer: PeerAddr, hash: InfoHash) -> Result<bool, EngineError> {
        self.dial_tcp_with_plain(peer, hash, None)
    }

    pub(super) fn dial_tcp_with_plain(
        &mut self,
        peer: PeerAddr,
        hash: InfoHash,
        plain_override: Option<bool>,
    ) -> Result<bool, EngineError> {
        let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        let endpoint = peer.socket_addr();
        let attempt =
            super::actor_settings::handshake_attempt(peer, TransportKind::Tcp, Some(hash));
        if let Some(proxy) = self.network.dial.proxy.clone() {
            return self.dial_proxy(proxy, attempt, deadline, plain_override);
        }
        self.schedule_handshake(attempt, deadline, None, plain_override, async move {
            let stream = connect_tcp(endpoint, Some(binds)).await?;
            PeerTransport::tcp(stream, peer, family)
        })
    }

    fn dial_proxy(
        &mut self,
        proxy: ProxyConfig,
        attempt: HandshakeAttempt,
        deadline: Instant,
        plain_override: Option<bool>,
    ) -> Result<bool, EngineError> {
        let target = (
            attempt.expected_hash.unwrap_or(InfoHash([0; 20])),
            attempt.peer.socket_addr(),
        );
        if self.network.dial.in_flight_proxy.contains(&target) {
            return Ok(false);
        }
        let tls = if proxy.scheme() == ProxyScheme::Https {
            if self.network.tls.is_none() {
                self.network.tls = Some(SharedTlsConfig::from_env(&self.inbox.seams.env)?);
            }
            self.network.tls.clone()
        } else {
            None
        };
        let context = self.handshake_context()?;
        if plain_override == Some(true) && context.mode == EncryptionMode::EncryptionRequired {
            return Ok(false);
        }
        self.work.reserve()?;
        let mut pool = DnsProcPool::new(4);
        let mut aborted = self.network.http_cancel.subscribe();
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        self.network.dial.in_flight_proxy.insert(target);
        if let Err(err) = self.work.spawn(async move {
            let mut proxy_ok = None;
            let operation = async {
                let addr = attempt.peer.socket_addr();
                let host = addr.ip().to_string();
                let dial = PeerTransport::dial_tcp(
                    &mut pool,
                    &host,
                    addr.port(),
                    family,
                    Some(&proxy),
                    tls.as_ref(),
                    Some(binds),
                );
                let dialed = timeout_at(deadline, dial)
                    .await
                    .map_err(|e| (io::Error::new(io::ErrorKind::TimedOut, e).into(), None))
                    .and_then(|r| r.map_err(|err| (err, None)))
                    .map_err(|(err, retry): (EngineError, _)| (pre_handshake_tcp_dial(err), retry));
                proxy_ok = Some(dialed.is_ok());
                let hs_deadline = Instant::now() + HANDSHAKE_TIMEOUT;
                context
                    .run_planned(dialed?, attempt, None, plain_override, hs_deadline)
                    .await
                    .map_err(|(e, retry)| (post_tcp_dial(e), retry))
            };
            let (result, retry) = tokio::select! {
                biased;
                _ = aborted.wait_for(|c| *c) => (Err(crate::session::EngineHandleError::Closed.into()), None),
                res = operation => match res {
                    Ok(ready) => (Ok(ready), None),
                    Err((err, retry)) => (Err(err), retry),
                },
            };
            Completion::Dial(Box::new(DialDone { target, result, retry, proxy_ok }))
        }) {
            self.network.dial.in_flight_proxy.remove(&target);
            return Err(err);
        }
        Ok(true)
    }

    pub(super) fn finish_dial(&mut self, done: DialDone) {
        self.network.dial.in_flight_proxy.remove(&done.target);
        if let Some(ok) = done.proxy_ok {
            self.network.discovery.announcer.net_counters().proxy(ok);
        }
        if !self.work.closing {
            if let Some(retry) = done.retry {
                self.network.handshakes.push_retry(retry);
            } else if let Err(ref err) = done.result {
                let timed_out =
                    matches!(err, EngineError::Io(e) if e.kind() == io::ErrorKind::TimedOut);
                self.record_dial_err(done.target.0, done.target.1, timed_out);
            }
            let _ = self.on_handshake(Ok(done.result));
            self.pump_http();
        }
    }
}

#[cfg(test)]
mod retry_enc_tests {
    use super::*;
    use crate::seams::ManualClock;
    use crate::session::actor::actor_verify::post::memleak_tests::{
        attach_fext_seed_peer, make_actor,
    };
    use std::time::Duration;
    use tokio::io::AsyncReadExt as _;
    use tokio::net::TcpListener;
    use tr_codec::{json::Value, wire::BT_PROTOCOL_HEADER};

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
