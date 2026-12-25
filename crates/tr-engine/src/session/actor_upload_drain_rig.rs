//! Test rig: a seeding actor with one unchoked in-memory uTP peer.

use std::time::Duration;

use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame};
use tr_codec::{InfoHash, PeerId};

use crate::disk::cache::BLOCK_SIZE;
use crate::net::FamilyPolicy;
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use crate::peer::io::PeerTransport;
use crate::peer::utp::{UtpCommandRx, UtpConnectionId, UtpStream, UtpStreamCmd, UtpStreamFeed};
use crate::peer::wire::{WireEvent, WireOptions};
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::seams::ManualClock;
use crate::session::actor::SessionActor;
use crate::session::actor::actor_verify::post::memleak_tests::{Tmp, make_actor};
use crate::session::on_peer::{PeerControl, WireInput};
use crate::torrent::TorrentId;
use crate::torrent::lifecycle::AddTorrentParams;
use bytes::Bytes;

pub(super) type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) struct Seed {
    pub(super) actor: SessionActor,
    pub(super) tid: TorrentId,
    pub(super) peer: PeerConnectionId,
    /// The peer's uTP command channel: no socket, so the bytes are read from memory.
    sent: UtpCommandRx,
    received: Vec<u8>,
    _feed: UtpStreamFeed,
    pub(super) tmp: Tmp,
}

pub(super) fn req(piece: u32, offset: u32, length: u32) -> BlockRequest {
    BlockRequest {
        piece,
        offset,
        length,
    }
}

pub(super) fn pattern(block: u32) -> Vec<u8> {
    (0..BLOCK_SIZE)
        .map(|i| (i % 251) as u8 ^ block as u8)
        .collect()
}

impl Seed {
    pub(super) async fn new(tag: &str) -> Res<Self> {
        let (mut actor, tmp) = make_actor(&ManualClock::new(200_000), tag)?;
        let hash = InfoHash::from_bytes([0x55; 20]);
        let meta = TorrentMetainfo {
            info_hash: Some(hash),
            name: "u.bin".into(),
            piece_size: 16_384,
            piece_count: 4,
            pieces: vec![[0x55; 20]; 4],
            total_size: 4 * 16_384,
            files: vec![TorrentFile {
                path: "u.bin".into(),
                length: 4 * 16_384,
                begin_piece: 0,
                end_piece: 4,
                is_pad: false,
            }],
            ..TorrentMetainfo::default()
        };
        let st = &mut actor.inbox.state;
        let tid = st.torrents.add(AddTorrentParams {
            info_hash: hash,
            metainfo: Some(meta),
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(false),
            download_dir: tmp.0.join("downloads").to_string_lossy().into_owned(),
            incomplete_dir: None,
            now_unix: 100,
            has_local_data_override: Some(true),
        })?;
        let entry = st.torrents.torrents.get_mut(&tid).ok_or("torrent")?;
        entry.torrent.checked_pieces.set_has_all();
        entry.torrent.completed_blocks.set_has_all();
        let addr = PeerAddr::new(([10, 1, 0, 9], 51_413).into())?;
        let (commands, sent) = tokio::sync::mpsc::channel(256);
        let (stream, feed) = UtpStream::channel(UtpConnectionId(9), commands);
        let handshake = HandshakeOutcome {
            torrent: HandshakeTorrent {
                torrent: tid,
                info_hash: hash,
                peer_id: PeerId([1; 20]),
                private: false,
            },
            peer: addr,
            peer_id: PeerId([9; 20]),
            flags: Default::default(),
            transport: TransportKind::Utp,
            direction: PeerDirection::Inbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Bytes::new(),
        };
        let transport = PeerTransport::utp(stream, addr, FamilyPolicy::V4Only)?;
        let mut ctrl = PeerControl {
            manager: &mut actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        let tasks = (&mut actor.network.tasks, actor.network.peer_tx.clone());
        let book = &mut actor.network.book;
        let peer = book.attach(&mut ctrl, entry, handshake, transport, &st.blocklist, tasks)?;
        actor.network.peers_by_id.insert(peer, tid);
        book.stamp_connected(peer, 1);
        let opts = WireOptions::default();
        book.set_choke(&mut ctrl, peer, false, opts, 1);
        let mut seed = Self {
            actor,
            tid,
            peer,
            sent,
            received: Vec::new(),
            _feed: feed,
            tmp,
        };
        let unchoke = seed.read_frame().await?;
        assert!(matches!(
            decode_frame(&unchoke, Some(4))?,
            Some((BtMsg::Unchoke, _))
        ));
        // Piece bytes leave only under a bandwidth grant.
        seed.actor.pulse_peer_bandwidth();
        Ok(seed)
    }

    pub(super) fn cache(&mut self, block: u32) -> Res {
        let st = &mut self.actor.inbox.state;
        let data = Bytes::from(pattern(block));
        st.cache
            .insert_block(&mut st.blocks, self.tid.0, block, data)?;
        Ok(())
    }

    pub(super) fn request(&mut self, request: BlockRequest) -> Res {
        let st = &mut self.actor.inbox.state;
        let mut ctrl = PeerControl {
            manager: &mut self.actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        let input = WireInput {
            entry: st.torrents.torrents.get_mut(&self.tid).ok_or("torrent")?,
            storage: None,
            blocklist: &st.blocklist,
            torrent_dir: &st.dirs.torrents,
            now_unix: 10,
        };
        let (event, opts) = (WireEvent::Request(request), WireOptions::default());
        let book = &mut self.actor.network.book;
        book.apply_wire(&mut ctrl, self.peer, event, input, opts, 2)?;
        assert!(self.actor.upload_held(self.peer, &request));
        self.actor
            .work
            .push_upload_back((self.peer, self.tid, request));
        Ok(())
    }

    pub(super) async fn read_frame(&mut self) -> Res<Vec<u8>> {
        loop {
            if let Some((_, used)) = decode_frame(&self.received, Some(4))? {
                return Ok(self.received.drain(..used).collect());
            }
            // Written events release the peer's mailbox, as in the running session.
            let next = async {
                tokio::select! {
                    cmd = self.sent.recv() => (cmd, None),
                    event = self.actor.network.peers.recv() => (None, event),
                }
            };
            match tokio::time::timeout(Duration::from_secs(5), next).await? {
                (Some(cmd), _) => {
                    if let UtpStreamCmd::Write(bytes) = cmd.command {
                        self.received.extend_from_slice(&bytes);
                    }
                }
                (None, Some(event)) => self.actor.on_peer_batch(event)?,
                (None, None) => return Err("peer closed".into()),
            }
        }
    }

    pub(super) async fn expect_piece(&mut self, want: BlockRequest, data: &[u8]) -> Res {
        let frame = self.read_frame().await?;
        let header = [
            &[7][..],
            &want.piece.to_be_bytes(),
            &want.offset.to_be_bytes(),
        ]
        .concat();
        assert_eq!(frame.get(4..13), Some(header.as_slice()));
        assert!(frame.get(13..) == Some(data), "piece payload differs");
        Ok(())
    }

    /// Runs disk completions until every queued upload has settled.
    pub(super) async fn settle(&mut self) -> Res {
        let run = async {
            while self.actor.work.upload_active > 0 || !self.actor.work.upload_queue.is_empty() {
                let event = self.actor.work.completed.recv().await.ok_or("closed")?;
                self.actor.work.pending = self.actor.work.pending.saturating_sub(1);
                self.actor.on_completion(event).await;
                self.actor.work.disk.pump();
                self.actor.pump_uploads();
            }
            Ok::<_, Box<dyn std::error::Error>>(())
        };
        tokio::time::timeout(Duration::from_secs(5), run).await?
    }

    /// `(hits, misses, blocks served, upload read bytes)` as reported by telemetry.
    pub(super) fn counters(&mut self) -> (u64, u64, u64, u64) {
        self.actor.drain_subsystems();
        let t = &self.actor.telemetry;
        (
            t.reactor_disk.block_cache_hits,
            t.reactor_disk.block_cache_misses,
            t.swarm.upload_blocks_served,
            t.reactor_disk.upload_read_bytes,
        )
    }

    pub(super) async fn close(mut self) {
        self.actor.work.tasks.shutdown().await;
        self.actor.network.sockets.shutdown().await;
        self.actor.network.tasks.shutdown().await;
        drop(self.tmp);
    }
}
