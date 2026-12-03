//! Establish outbound peer links and prime the peer-wire session.

use std::io;

use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};
use tr_codec::InfoHash;
use tr_codec::bitfield::Bitfield;
use tr_codec::wire::bt_msg::BtMsg;
use tr_codec::wire::ltep::{LtepExtIds, LtepHandshake};

use crate::error::EngineError;
use crate::net::bind::connect_tcp;
use crate::net::proxy::{ProxyConfig, ProxyScheme};
use crate::net::tls::SharedTlsConfig;
use crate::peer::handshake::HandshakeAttempt;
use crate::peer::io::PeerTransport;
use crate::peer::wire::WireOptions;
use crate::peer::{PeerAddr, PeerConnectionId, TransportKind};
use crate::session::listeners::HANDSHAKE_TIMEOUT;
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;

pub(super) use super::actor_reload::{DialDone, DialState};
use super::{Completion, SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn dial_peers(&mut self) {
        if self.network.port.is_none() || self.network.handshakes.is_full() {
            return;
        }
        let state = &self.inbox.state;
        let now = self.inbox.seams.clock.now_unix();
        let pick = self
            .network
            .manager
            .next_dial_candidates(now, 8, 30, &state.blocklist);
        let (utp_ok, tcp_ok, utp_first) =
            crate::session::on_io::transport_prefs(&self.inbox.config.raw_settings);
        let try_utp = utp_ok && self.network.dial.proxy.is_none();
        for (id, peer, _) in pick {
            let torrents = &self.inbox.state.torrents.torrents;
            let Some(entry) = torrents.get(&id).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let hash = entry.torrent.info_hash;
            let (now_utp, net) = (self.now_utp(), &mut self.network);
            let mut dial_utp = || {
                let Ok(conn) = net.utp.connect(peer.socket_addr(), now_utp) else {
                    return false;
                };
                net.dial.waiting.insert(conn, (hash, peer));
                true
            };
            if (utp_first && try_utp && dial_utp()) || !tcp_ok {
                if !utp_first && !tcp_ok && try_utp {
                    let _ = dial_utp();
                }
                continue;
            }
            if let Err(error) = self.dial_tcp(peer, hash) {
                log::debug!("Peer dial admission failed: {error}");
            }
        }
    }

    pub(super) fn dial_tcp(&mut self, peer: PeerAddr, hash: InfoHash) -> Result<(), EngineError> {
        let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        let endpoint = peer.socket_addr();
        let attempt =
            super::actor_settings::handshake_attempt(peer, TransportKind::Tcp, Some(hash));
        if let Some(proxy) = self.network.dial.proxy.clone() {
            return self.dial_proxy(proxy, attempt, deadline);
        }
        self.schedule_handshake(attempt, deadline, None, async move {
            let stream = connect_tcp(endpoint, Some(binds)).await?;
            PeerTransport::tcp(stream, peer, family)
        })
    }

    fn dial_proxy(
        &mut self,
        proxy: ProxyConfig,
        attempt: HandshakeAttempt,
        deadline: Instant,
    ) -> Result<(), EngineError> {
        if !self.work.http_queue.is_empty() || !self.work.pending_adds.is_empty() {
            return Ok(());
        }
        self.work.reserve()?;
        let context = self.handshake_context()?;
        let Some(mut pool) = self.work.dns.take() else {
            return Ok(());
        };
        let (abort, aborted) = oneshot::channel();
        self.work.http_abort = Some(abort);
        let binds = self.network.discovery.policy.binds();
        let family = binds.family_policy();
        let env = self.inbox.seams.env.clone();
        self.work.spawn(async move {
            let operation = async {
                let tls = (proxy.scheme() == ProxyScheme::Https).then(|| SharedTlsConfig::from_env(&env)).transpose()?;
                let addr = attempt.peer.socket_addr();
                let transport = PeerTransport::dial_tcp(&mut pool, &addr.ip().to_string(), addr.port(), family, Some(&proxy), tls.as_ref(), Some(binds)).await?;
                context.run(transport, attempt, None).await
            };
            let result = tokio::select! {
                biased;
                _ = aborted => Err(crate::session::EngineHandleError::Closed.into()),
                result = timeout_at(deadline, operation) => result.unwrap_or_else(|e| Err(io::Error::other(e).into())),
            };
            Completion::Dial(Box::new(DialDone { pool, result }))
        })
    }

    pub(super) fn finish_dial(&mut self, done: DialDone) {
        self.work.dns = Some(done.pool);
        self.work.http_abort = None;
        if !self.work.closing {
            let _ = self.on_handshake(Ok(done.result));
            self.pump_http();
        }
    }

    pub(super) fn prime_peer(&mut self, id: PeerConnectionId, torrent: TorrentId) {
        let state = &mut self.inbox.state;
        let Some(entry) = state.torrents.torrents.get(&torrent) else {
            return;
        };
        let data = &entry.torrent;
        let mut present = Bitfield::new(data.blocks.piece_count() as usize);
        for piece in 0..data.blocks.piece_count() {
            let s = data.blocks.block_span_for_piece(piece);
            let (b, e) = (s.begin as usize, s.end as usize);
            let ok = data.completed_blocks.count_range(b, e) == e - b
                && data.checked_pieces.test(piece as usize);
            present.set(piece as usize, ok);
        }
        let interested = present.percent() < 1.0;
        let bitfield = present.raw();
        let metadata_size = data
            .metainfo
            .as_ref()
            .filter(|m| {
                !m.is_private && (1..=tr_codec::wire::MAX_METADATA_SIZE).contains(&m.info_dict_size)
            })
            .map(|m| m.info_dict_size);
        let (options, now) = (self.wire_options(), self.now_utp());
        let (state, net) = (&mut self.inbox.state, &mut self.network);
        let mut control = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        if !bitfield.is_empty() {
            let _ = net
                .book
                .queue(&mut control, id, BtMsg::Bitfield(&bitfield), options, now);
        }
        if interested {
            let _ = net
                .book
                .queue(&mut control, id, BtMsg::Interested, options, now);
        }
        let extensions = LtepExtIds {
            ut_pex: Some(1),
            ut_metadata: Some(2),
            ut_holepunch: None,
        };
        let handshake = LtepHandshake {
            listen_port: net.port.map(|p| p.get()),
            client_version: Some(crate::seams::VERSION.into()),
            metadata_size,
            extensions,
            ..LtepHandshake::default()
        };
        if let Some(a) = net.book.get(id)
            && let Ok(Some(f)) = a.wire.extension_handshake(&handshake, options)
        {
            let _ = net.book.queue_extension(&mut control, id, &f, options, now);
        }
        self.prune_utp_orphans();
    }

    pub(super) fn refill_peer(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        options: WireOptions,
        now: u64,
    ) {
        let state = &mut self.inbox.state;
        if state.blocks.used_bytes() >= super::actor_transfer::WIRE_POOL_CEILING {
            self.work.pool_throttled = true;
            return;
        }
        let torrents = &state.torrents.torrents;
        let Some(entry) = torrents.get(&torrent).filter(|e| accepts_wire(e)) else {
            return;
        };
        let network = &mut self.network;
        let Some(active) = network.book.get(peer) else {
            return;
        };
        let target = (1024 / network.peers_by_id.len().max(1)).clamp(6, 16);
        let (count, pend) = (entry.torrent.blocks.block_count(), active.pieces.pending());
        if !entry.torrent.has_metadata()
            || active.wire.remote_choking
            || !network.layouts.contains_key(&torrent)
            || count == 0
            || entry.torrent.completed_blocks.count() >= count as usize
            || active.inbound.availability().has_none()
            || pend > target / 2
        {
            return;
        }
        let take = active
            .wire
            .remote_request_limit
            .min(target)
            .saturating_sub(pend);
        if take == 0 {
            return;
        }
        let bpp = entry.torrent.blocks.block_span_for_piece(0);
        let step = (bpp.end - bpp.begin).max(1);
        let c0 = (peer.0 as u32).wrapping_mul(17).wrapping_mul(step) % count;
        let cursor = network.dial.cursor.entry(peer).or_insert(c0);
        let peer_ids = network.book.torrent_peers(torrent);
        let (mut last_blk, mut requests) = (None, Vec::with_capacity(take));
        for allow_dup in [false, true] {
            for n in 0..count {
                if requests.len() >= take {
                    break;
                }
                let b = cursor.wrapping_add(n) % count;
                if entry.torrent.completed_blocks.test(b as usize) {
                    continue;
                }
                for req in active.pieces.requests_for_block(b) {
                    if requests.len() >= take {
                        break;
                    }
                    let dup = !allow_dup
                        && peer_ids.iter().any(|&id| {
                            id != peer
                                && network
                                    .book
                                    .get(id)
                                    .is_some_and(|p| p.pieces.is_pending(&req))
                        });
                    if !dup
                        && !active.pieces.is_pending(&req)
                        && active.inbound.availability().test(req.piece as usize)
                        && !requests.contains(&req)
                    {
                        requests.push(req);
                        last_blk = Some(b);
                    }
                }
            }
            if !requests.is_empty() {
                break;
            }
        }
        if let Some(b) = last_blk {
            *cursor = (b + 1) % count;
        }
        let mut control = PeerControl {
            manager: &mut network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let _ = network
            .book
            .request_downloads(&mut control, peer, &requests, options, now);
        if !self.network.utp_ids.is_empty() {
            self.prune_utp_orphans();
        }
    }
}
