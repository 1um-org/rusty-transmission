use bytes::Bytes;
use tr_codec::PeerId;
use tr_codec::metainfo::parse_torrent;
use tr_engine::PrivacyProfile;
use tr_engine::bandwidth::BandwidthTree;
use tr_engine::discovery::blocklist::Blocklist;
use tr_engine::disk::ConfinedDir;
use tr_engine::disk::cache::BlockPool;
use tr_engine::net::FamilyPolicy;
use tr_engine::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use tr_engine::peer::io::PeerTransport;
use tr_engine::peer::mgr::PeerManager;
use tr_engine::peer::wire::{WireEvent, WireOptions};
use tr_engine::peer::{
    BlockRequest, PeerAddr, PeerConnectionId, PeerDirection, TransportKind, peer_io_event_channel,
};
use tr_engine::session::on_peer::{PeerAction, PeerBook, PeerControl, WireInput};
use tr_engine::spawner::ReactorTasks;
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::{Torrent, TorrentId, TorrentState};

use super::TestResult;
use super::magnet::TempDir;
use super::utp_pair::{Node, connect};

const BLOCK: u32 = 16_384;
const PIECE: u32 = 1_048_576;
const OPTS: WireOptions = WireOptions {
    dht_enabled: false,
    pex_enabled: false,
};

fn entry() -> TestResult<TorrentEntry> {
    let mut file =
        b"d4:infod6:lengthi1048576e4:name1:a12:piece lengthi1048576e6:pieces20:".to_vec();
    file.extend_from_slice(&[7; 20]);
    file.extend_from_slice(b"ee");
    let metainfo = parse_torrent(&file)?;
    let mut torrent = Torrent::from_metainfo(TorrentId(1), metainfo)?;
    torrent.state = TorrentState::Running;
    torrent.completed_blocks.set_has_all();
    torrent.checked_pieces.set_has_all();
    Ok(TorrentEntry::new(torrent, String::new(), None, 0))
}

fn request(block: u32) -> BlockRequest {
    BlockRequest {
        piece: 0,
        offset: block * BLOCK,
        length: BLOCK,
    }
}

struct Rig {
    book: PeerBook,
    manager: PeerManager,
    bandwidth: BandwidthTree,
    pool: BlockPool,
    entry: TorrentEntry,
    dir: ConfinedDir,
    blocklist: Blocklist,
    tasks: ReactorTasks<()>,
    id: PeerConnectionId,
    _tmp: TempDir,
    _nodes: (Node, Node),
}

impl Rig {
    fn new() -> TestResult<Self> {
        let (mut client, mut server) = (
            Node::new(51, "127.0.0.1:7201")?,
            Node::new(52, "127.0.0.1:7202")?,
        );
        let (stream, _remote) = connect(&mut client, &mut server)?;
        let entry = entry()?;
        let torrent = &entry.torrent;
        let peer = PeerAddr::new(server.addr)?;
        let outcome = HandshakeOutcome {
            torrent: HandshakeTorrent {
                torrent: torrent.id,
                info_hash: torrent.info_hash,
                peer_id: PeerId::from_bytes([1; 20]),
                private: false,
            },
            peer,
            peer_id: PeerId::from_bytes([2; 20]),
            flags: Default::default(),
            transport: TransportKind::Utp,
            direction: PeerDirection::Outbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Bytes::new(),
        };
        let tmp = TempDir::new()?;
        let dir = ConfinedDir::open_root(&tmp.0, PrivacyProfile::UpstreamCompat)?;
        let mut rig = Self {
            book: PeerBook::default(),
            manager: PeerManager::new(50, FamilyPolicy::V4Only),
            bandwidth: BandwidthTree::default(),
            pool: BlockPool::new(),
            entry,
            dir,
            blocklist: Blocklist::default(),
            tasks: ReactorTasks::default(),
            id: PeerConnectionId(0),
            _tmp: tmp,
            _nodes: (client, server),
        };
        let transport = PeerTransport::utp(stream, peer, FamilyPolicy::V4Only)?;
        let (events, _rx) = peer_io_event_channel();
        let mut control = PeerControl {
            manager: &mut rig.manager,
            bandwidth: &mut rig.bandwidth,
            pool: &mut rig.pool,
        };
        rig.id = rig.book.attach(
            &mut control,
            &rig.entry,
            outcome,
            transport,
            &rig.blocklist,
            (&mut rig.tasks, events),
        )?;
        Ok(rig)
    }

    fn event(&mut self, event: WireEvent) -> TestResult<PeerAction> {
        let mut control = PeerControl {
            manager: &mut self.manager,
            bandwidth: &mut self.bandwidth,
            pool: &mut self.pool,
        };
        let input = WireInput {
            entry: &mut self.entry,
            storage: None,
            metadata: None,
            blocklist: &self.blocklist,
            torrent_dir: &self.dir,
            now_unix: 0,
        };
        Ok(self
            .book
            .apply_wire(&mut control, self.id, event, input, OPTS, 10)?)
    }

    fn choke(&mut self, choke: bool) {
        let mut control = PeerControl {
            manager: &mut self.manager,
            bandwidth: &mut self.bandwidth,
            pool: &mut self.pool,
        };
        self.book.set_choke(&mut control, self.id, choke, OPTS, 11);
    }

    /// True when the upload for `req` is still tracked (and so would be served).
    fn serves(&mut self, req: BlockRequest) -> TestResult<bool> {
        let mut control = PeerControl {
            manager: &mut self.manager,
            bandwidth: &mut self.bandwidth,
            pool: &mut self.pool,
        };
        let bytes = Bytes::from(vec![3; req.length as usize]);
        Ok(self
            .book
            .queue_upload(&mut control, self.id, req, &bytes, OPTS, 12)?)
    }
}

#[tokio::test(flavor = "current_thread")]
async fn request_then_cancel_leaves_no_zombie_upload() -> TestResult {
    let mut rig = Rig::new()?;
    rig.choke(false);
    let wire = &rig.book.get(rig.id).ok_or("missing peer")?.wire;
    assert!(!wire.local_choking);
    for block in 0..8 {
        let action = rig.event(WireEvent::Request(request(block)))?;
        assert!(matches!(action, PeerAction::RequestUpload(r) if r == request(block)));
        // A repeated request is a duplicate, not a second upload.
        let again = rig.event(WireEvent::Request(request(block)))?;
        assert!(matches!(again, PeerAction::Ignored));
    }
    for block in 0..8 {
        rig.event(WireEvent::Cancel(request(block)))?;
        assert!(
            !rig.serves(request(block))?,
            "block {block} survived Cancel"
        );
    }
    assert_eq!(rig.book.peer_upload_backlog(rig.id), 0);
    // Cancelling again or cancelling unknown blocks is harmless.
    rig.event(WireEvent::Cancel(request(0)))?;
    rig.event(WireEvent::Cancel(request(60)))?;
    // The same block can be requested and served afterwards: nothing was left behind.
    let action = rig.event(WireEvent::Request(request(0)))?;
    assert!(matches!(action, PeerAction::RequestUpload(_)));
    assert!(rig.serves(request(0))?);
    assert!(rig.book.peer_upload_backlog(rig.id) > 0);
    rig.tasks.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn choking_clears_pending_uploads_and_blocks_new_requests() -> TestResult {
    let mut rig = Rig::new()?;
    rig.choke(false);
    for block in 0..32 {
        let action = rig.event(WireEvent::Request(request(block)))?;
        assert!(matches!(action, PeerAction::RequestUpload(_)));
    }
    assert_eq!(PIECE / BLOCK, 64);
    rig.choke(true);
    assert!(
        rig.book
            .get(rig.id)
            .ok_or("missing peer")?
            .wire
            .local_choking
    );
    for block in 0..32 {
        assert!(!rig.serves(request(block))?, "block {block} survived Choke");
    }
    assert_eq!(rig.book.peer_upload_backlog(rig.id), 0);
    // While choked, new requests are refused rather than queued.
    let action = rig.event(WireEvent::Request(request(40)))?;
    assert!(matches!(action, PeerAction::Ignored));
    assert!(!rig.serves(request(40))?);
    // Unchoking starts from an empty slate.
    rig.choke(false);
    let action = rig.event(WireEvent::Request(request(0)))?;
    assert!(matches!(action, PeerAction::RequestUpload(_)));
    rig.tasks.shutdown().await;
    Ok(())
}
