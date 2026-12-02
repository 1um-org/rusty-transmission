//! Establish outbound peer links and prime the peer-wire session.

use std::collections::BTreeMap;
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
use crate::peer::utp::UtpConnectionId;
use crate::peer::wire::WireOptions;
use crate::peer::{PeerAddr, PeerConnectionId, TransportKind};
use crate::session::listeners::HANDSHAKE_TIMEOUT;
use crate::session::on_peer::PeerControl;
use crate::spawner::DnsProcPool;
use crate::torrent::TorrentId;

use super::actor_network::HandshakeReady;
use super::{Completion, SessionActor, accepts_wire};

pub(super) struct DialState {
    proxy: Option<ProxyConfig>,
    pub(super) waiting: BTreeMap<UtpConnectionId, (InfoHash, PeerAddr)>,
    pub(super) cursor: BTreeMap<PeerConnectionId, u32>,
}

impl DialState {
    pub(super) fn new(
        config: &crate::session::EngineConfig,
        env: &crate::seams::EnvMode,
    ) -> Result<Self, EngineError> {
        let url = config
            .raw_settings
            .get("proxy_url")
            .and_then(tr_codec::json::Value::as_str);
        let proxy = ProxyConfig::from_settings(url, env)?;
        Ok(Self {
            proxy,
            waiting: BTreeMap::new(),
            cursor: BTreeMap::new(),
        })
    }
}

pub(super) struct DialDone {
    pool: DnsProcPool,
    result: Result<HandshakeReady, EngineError>,
}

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
        for (id, peer, _) in pick {
            let torrents = &self.inbox.state.torrents.torrents;
            let Some(entry) = torrents.get(&id).filter(|e| accepts_wire(e)) else {
                continue;
            };
            let hash = entry.torrent.info_hash;
            let try_utp = utp_ok && self.network.dial.proxy.is_none();
            if utp_first
                && try_utp
                && let Ok(conn) = self.network.utp.connect(peer.socket_addr(), self.now_utp())
            {
                self.network.dial.waiting.insert(conn, (hash, peer));
                continue;
            }
            if tcp_ok {
                if let Err(error) = self.dial_tcp(peer, hash) {
                    log::debug!("Peer dial admission failed: {error}");
                }
            } else if try_utp
                && let Ok(conn) = self.network.utp.connect(peer.socket_addr(), self.now_utp())
            {
                self.network.dial.waiting.insert(conn, (hash, peer));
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
                let tls = (proxy.scheme() == ProxyScheme::Https)
                    .then(|| SharedTlsConfig::from_env(&env))
                    .transpose()?;
                let addr = attempt.peer.socket_addr();
                let transport = PeerTransport::dial_tcp(
                    &mut pool,
                    &addr.ip().to_string(),
                    addr.port(),
                    family,
                    Some(&proxy),
                    tls.as_ref(),
                    Some(binds),
                )
                .await?;
                context.run(transport, attempt, None).await
            };
            let result = tokio::select! {
                biased;
                _ = aborted => Err(crate::session::EngineHandleError::Closed.into()),
                result = timeout_at(deadline, operation) => {
                    result.unwrap_or_else(|error| Err(io::Error::other(error).into()))
                }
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
            let span = data.blocks.block_span_for_piece(piece);
            let (begin, end) = (span.begin as usize, span.end as usize);
            let has_data = data.completed_blocks.count_range(begin, end) == end - begin;
            present.set(
                piece as usize,
                has_data && data.checked_pieces.test(piece as usize),
            );
        }
        let interested = present.percent() < 1.0;
        let bitfield = present.raw();
        let metadata_size = entry
            .torrent
            .metainfo
            .as_ref()
            .filter(|meta| {
                !meta.is_private
                    && meta.info_dict_size > 0
                    && meta.info_dict_size <= tr_codec::wire::MAX_METADATA_SIZE
            })
            .map(|meta| meta.info_dict_size);
        let (options, now) = (self.wire_options(), self.now_utp());
        let state = &mut self.inbox.state;
        let network = &mut self.network;
        let mut control = PeerControl {
            manager: &mut network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        if !bitfield.is_empty() {
            let _ = network
                .book
                .queue(&mut control, id, BtMsg::Bitfield(&bitfield), options, now);
        }
        if interested {
            let _ = network
                .book
                .queue(&mut control, id, BtMsg::Interested, options, now);
        }
        let handshake = LtepHandshake {
            listen_port: network.port.map(|port| port.get()),
            client_version: Some(crate::seams::VERSION.into()),
            metadata_size,
            extensions: LtepExtIds {
                ut_pex: Some(1),
                ut_metadata: Some(2),
                ut_holepunch: None,
            },
            ..LtepHandshake::default()
        };
        if let Some(active) = network.book.get(id)
            && let Ok(Some(frame)) = active.wire.extension_handshake(&handshake, options)
        {
            let _ = network
                .book
                .queue_extension(&mut control, id, &frame, options, now);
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
        let Some(entry) = state
            .torrents
            .torrents
            .get(&torrent)
            .filter(|entry| accepts_wire(entry))
        else {
            return;
        };
        let network = &mut self.network;
        let Some(active) = network.book.get(peer) else {
            return;
        };
        if !entry.torrent.has_metadata()
            || active.wire.remote_choking
            || !network.layouts.contains_key(&torrent)
        {
            return;
        }
        let count = entry.torrent.blocks.block_count();
        if count == 0 {
            return;
        }
        let cursor = network.dial.cursor.entry(peer).or_default();
        let take = active
            .wire
            .remote_request_limit
            .min(32)
            .saturating_sub(active.pieces.pending());
        let requests: Vec<_> = (0..count.min(1024))
            .map(|n| cursor.wrapping_add(n) % count)
            .filter(|&b| !entry.torrent.completed_blocks.test(b as usize))
            .flat_map(|b| active.pieces.requests_for_block(b))
            .filter(|request| {
                !active.pieces.is_pending(request)
                    && active.inbound.availability().test(request.piece as usize)
            })
            .take(take)
            .collect();
        *cursor = cursor
            .saturating_add(1024)
            .checked_rem(count)
            .unwrap_or_default();
        let mut control = PeerControl {
            manager: &mut network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        for request in requests {
            let _ = network
                .book
                .request_download(&mut control, peer, request, options, now);
        }
        self.prune_utp_orphans();
    }
}
