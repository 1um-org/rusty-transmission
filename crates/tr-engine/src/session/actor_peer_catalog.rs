#![forbid(unsafe_code)]

//! Handshake catalog, driver, and bounded outbound reconnect retries.

use std::io;

use tr_codec::{InfoHash, json::Value};

use crate::discovery::DiscoveryPolicy;
use crate::error::EngineError;
use crate::peer::handshake::mse::{
    DhPool, Req2Index, RetryPlan, drive_mse_with_plain, is_timeout_error, plan_reconnect,
};
use crate::peer::handshake::{
    EncryptionMode, HandshakeAttempt, HandshakeError, HandshakeMediator, HandshakeTorrent,
};
use crate::peer::{PeerAddr, PeerDirection, io::PeerTransport, utp::UtpConnectionId};
use crate::seams::RngMode;
use crate::session::actor::{
    SessionActor, accepts_wire, actor_network::HandshakeReady, close_conn,
};
use crate::session::{EngineEvent, listeners::HandshakeRetry, on_io::transport_prefs};
use crate::torrent::TorrentId;

pub(super) struct TorrentCatalog {
    pub(super) policy: DiscoveryPolicy,
    pub(super) torrents: Vec<HandshakeTorrent>,
    pub(super) index: Req2Index,
}

impl HandshakeMediator for TorrentCatalog {
    fn lookup(&self, hash: &InfoHash) -> Option<HandshakeTorrent> {
        self.torrents.iter().copied().find(|e| &e.info_hash == hash)
    }

    fn lookup_obfuscated(&self, hash: &[u8; 20]) -> Option<HandshakeTorrent> {
        self.lookup(&self.index.lookup(hash)?)
    }

    fn allows_dht(&self, torrent: TorrentId, peer: PeerAddr) -> bool {
        self.torrents
            .iter()
            .find(|e| e.torrent == torrent)
            .is_some_and(|e| self.policy.allows_dht(e.private, peer.family()))
    }

    fn set_utp_failed(&mut self, _hash: InfoHash, _peer: PeerAddr) {}
}

pub(in crate::session::actor) fn torrent_changed(id: TorrentId) -> EngineEvent {
    EngineEvent::TorrentChanged(u32::try_from(id.0).unwrap_or(u32::MAX))
}

pub(in crate::session::actor) struct HandshakeContext {
    pub(super) catalog: TorrentCatalog,
    pub(in crate::session::actor) mode: EncryptionMode,
    pub(super) rng: RngMode,
}

impl HandshakeContext {
    pub(in crate::session::actor) async fn run_planned(
        mut self,
        mut transport: PeerTransport,
        attempt: HandshakeAttempt,
        utp: Option<UtpConnectionId>,
        plain_override: Option<bool>,
        deadline: tokio::time::Instant,
    ) -> Result<HandshakeReady, (EngineError, Option<HandshakeRetry>)> {
        let was_plain = self.mode != EncryptionMode::EncryptionRequired
            && plain_override.unwrap_or(
                attempt.direction == PeerDirection::Outbound
                    && self.mode == EncryptionMode::ClearPreferred,
            );
        let mut dh = DhPool::default();
        let fut = drive_mse_with_plain(
            &mut transport,
            attempt,
            self.mode,
            &self.catalog,
            &mut dh,
            &mut self.rng,
            was_plain,
        );
        let res = tokio::time::timeout_at(deadline, fut)
            .await
            .unwrap_or(Err(HandshakeError::Timeout));
        match res {
            Ok(outcome) => Ok(HandshakeReady {
                outcome,
                transport,
                utp,
            }),
            Err(err) => {
                let retry = plain_override
                    .is_none()
                    .then(|| plan_reconnect(attempt, self.mode, was_plain, &err, &mut self.catalog))
                    .flatten()
                    .and_then(|plan| {
                        attempt.expected_hash.map(|hash| HandshakeRetry {
                            hash,
                            peer: attempt.peer,
                            plan,
                            utp,
                        })
                    });
                let kind = if is_timeout_error(&err) {
                    io::ErrorKind::TimedOut
                } else {
                    io::ErrorKind::Other
                };
                Err((io::Error::new(kind, err).into(), retry))
            }
        }
    }
}

impl SessionActor {
    pub(in crate::session::actor) fn encryption_mode(&self) -> EncryptionMode {
        let raw = &self.inbox.config.raw_settings;
        match raw.get("encryption").and_then(Value::as_str) {
            Some("required") => EncryptionMode::EncryptionRequired,
            Some("allowed") => EncryptionMode::ClearPreferred,
            _ => EncryptionMode::EncryptionPreferred,
        }
    }

    pub(in crate::session::actor) fn handshake_context(
        &mut self,
    ) -> Result<HandshakeContext, EngineError> {
        let mode = self.encryption_mode();
        let all = &self.inbox.state.torrents.torrents;
        let torrents = all
            .values()
            .filter(|e| self.accepts_handshake(e))
            .map(|e| HandshakeTorrent {
                torrent: e.torrent.id,
                info_hash: e.torrent.info_hash,
                peer_id: self.network.peer_id,
                private: e.torrent.metainfo.as_ref().is_some_and(|m| m.is_private),
            })
            .collect();
        let catalog = TorrentCatalog {
            policy: self.network.discovery.policy,
            torrents,
            index: self.network.mse_index.clone(),
        };
        let rng = match &mut self.inbox.seams.rng {
            RngMode::Os => RngMode::Os,
            seeded => RngMode::Seeded(seeded.next_u64()?),
        };
        Ok(HandshakeContext { catalog, mode, rng })
    }

    pub(in crate::session::actor) fn drain_handshake_retries(&mut self) {
        let now = self.now_utp();
        for id in self.network.handshakes.take_closed_utp() {
            self.network.dial.waiting.remove(&id);
            close_conn(&mut self.network.utp, id, now);
        }
        let (_, tcp_ok, _) = transport_prefs(&self.inbox.config.raw_settings);
        let (mode, mono_secs) = (self.encryption_mode(), (now / 1000) as i64);
        for retry in self.network.handshakes.take_retries() {
            let from = retry.utp.map_or(crate::peer::TransportKind::Tcp, |_| {
                crate::peer::TransportKind::Utp
            });
            self.tel_aux.mse_counts.record_retry(from, Some(retry.plan));
            if let Some(id) = retry.utp {
                self.network.dial.waiting.remove(&id);
                close_conn(&mut self.network.utp, id, now);
            }
            let (addr, tor) = (retry.peer.socket_addr(), &self.inbox.state.torrents);
            let ok_tor = tor
                .id_by_hash(&retry.hash)
                .and_then(|id| tor.torrents.get(&id))
                .is_some_and(accepts_wire);
            let plain = matches!(retry.plan, RetryPlan::RetryPlain { .. });
            let blocked = self.is_ip_blocked(addr.ip());
            let can = !self.work.closing
                && tcp_ok
                && ok_tor
                && !blocked
                && !(plain && mode == EncryptionMode::EncryptionRequired)
                && !self.network.strikes.is_banned(addr.ip(), mono_secs);
            if !(can
                && self
                    .dial_tcp_with_plain(retry.peer, retry.hash, Some(plain))
                    .unwrap_or(false))
                && !self.work.closing
            {
                self.record_dial_err(retry.hash, addr, false);
            }
        }
    }
}

#[cfg(test)]
mod retry_tests {
    use super::*;
    use crate::discovery::DiscoveryToggles;
    use crate::net::{FamilyPolicy, bind::BindAddresses};
    use crate::peer::{TransportKind, handshake::HandshakeCrypto};
    use crate::seams::PrivacyProfile;
    use tokio::io::AsyncReadExt as _;
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::PeerId;

    type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

    fn ctx(mode: EncryptionMode, seed: u64, peer_byte: u8) -> Res<(HandshakeContext, InfoHash)> {
        let (hash, prof) = (InfoHash([0x42; 20]), PrivacyProfile::UpstreamCompat);
        let mut index = Req2Index::default();
        index.insert_for(1, hash);
        let binds = BindAddresses::parse("127.0.0.1", "", prof)?;
        let policy = DiscoveryPolicy::new(prof, binds, DiscoveryToggles::defaults_for(prof));
        let torrents = vec![HandshakeTorrent {
            torrent: TorrentId(1),
            info_hash: hash,
            peer_id: PeerId::from_bytes([peer_byte; 20]),
            private: false,
        }];
        let catalog = TorrentCatalog {
            policy,
            torrents,
            index,
        };
        let rng = RngMode::Seeded(seed);
        Ok((HandshakeContext { catalog, mode, rng }, hash))
    }

    async fn tcp_pair() -> Res<(PeerTransport, TcpStream, PeerAddr)> {
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let addr = ln.local_addr()?;
        let (client, (server, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
        let peer = PeerAddr::new(addr)?;
        let tp = PeerTransport::tcp(client, peer, FamilyPolicy::V4Only)?;
        Ok((tp, server, peer))
    }

    fn att(peer: PeerAddr, expected_hash: Option<InfoHash>) -> HandshakeAttempt {
        let direction = expected_hash.map_or(PeerDirection::Inbound, |_| PeerDirection::Outbound);
        HandshakeAttempt {
            peer,
            transport: TransportKind::Tcp,
            direction,
            expected_hash,
        }
    }

    async fn run_drop(mode: EncryptionMode, plain_ov: Option<bool>) -> Res<Option<RetryPlan>> {
        let (tp, mut srv, peer) = tcp_pair().await?;
        let (c, hash) = ctx(mode, 1, 1)?;
        let due = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
        let req = c.run_planned(tp, att(peer, Some(hash)), None, plain_ov, due);
        let (res, _) = tokio::join!(req, async {
            let _ = srv.read_exact(&mut [0u8; 20]).await;
            drop(srv);
        });
        Ok(res.err().and_then(|(_, r)| r).map(|r| r.plan))
    }

    type Planned = Result<HandshakeReady, (EngineError, Option<HandshakeRetry>)>;
    type Pair = (EncryptionMode, Option<bool>, EncryptionMode);

    async fn pair_run((out_m, ov, in_m): Pair) -> Res<(Planned, Planned)> {
        let (tp, srv, peer) = tcp_pair().await?;
        let srv_peer = PeerAddr::new(srv.peer_addr()?)?;
        let srv_tp = PeerTransport::tcp(srv, srv_peer, FamilyPolicy::V4Only)?;
        let ((c_out, hash), (c_in, _)) = (ctx(out_m, 4, 1)?, ctx(in_m, 5, 2)?);
        let due = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
        Ok(tokio::join!(
            c_out.run_planned(tp, att(peer, Some(hash)), None, ov, due),
            c_in.run_planned(srv_tp, att(srv_peer, None), None, None, due),
        ))
    }

    #[tokio::test(flavor = "current_thread")]
    async fn plan_reconnect_retries_only_preferred_mse_to_plain() -> Res {
        use EncryptionMode::{ClearPreferred, EncryptionPreferred, EncryptionRequired};
        let plain = Some(RetryPlan::RetryPlain {
            transport: TransportKind::Tcp,
        });
        for (mode, ov, want) in [
            (EncryptionPreferred, None, plain),
            (EncryptionPreferred, Some(true), None),
            (EncryptionRequired, None, None),
            (EncryptionRequired, Some(true), None),
            (ClearPreferred, None, None),
            (ClearPreferred, Some(false), None),
        ] {
            assert_eq!(run_drop(mode, ov).await?, want);
        }
        let (r_out, r_in) = pair_run((ClearPreferred, None, EncryptionRequired)).await?;
        assert!(matches!(r_out, Err((_, None))) && r_in.is_err());
        let (r_out, r_in) = pair_run((EncryptionPreferred, Some(true), ClearPreferred)).await?;
        let (out, inc) = (r_out.map_err(|(e, _)| e)?, r_in.map_err(|(e, _)| e)?);
        assert!(matches!(out.outcome.crypto, HandshakeCrypto::Plaintext));
        assert!(matches!(inc.outcome.crypto, HandshakeCrypto::Plaintext));
        Ok(())
    }
}
