use tr_codec::InfoHash;
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

use super::*;
use crate::torrent::Torrent;

fn dnd_entry() -> Result<TorrentEntry, Box<dyn std::error::Error>> {
    let (ps, count) = (16_384u32, 610u32);
    let file = |i, len, begin_piece, end_piece| TorrentFile {
        path: format!("f{i}"),
        length: len,
        begin_piece,
        end_piece,
        is_pad: false,
    };
    let meta = TorrentMetainfo {
        info_hash: Some(InfoHash::from_bytes([1; 20])),
        name: "dnd-endgame".into(),
        piece_size: ps,
        piece_count: count,
        pieces: vec![[1; 20]; count as usize],
        total_size: u64::from(count) * u64::from(ps),
        files: vec![
            file(0, 600 * u64::from(ps), 0, 600),
            file(1, 10 * u64::from(ps), 600, 610),
        ],
        ..TorrentMetainfo::default()
    };
    Ok(TorrentEntry::new(
        Torrent::from_metainfo(TorrentId(1), meta)?,
        String::new(),
        None,
        0,
    ))
}

#[test]
fn allow_dup_gates_on_dnd_endgame_and_full_pipeline() -> Result<(), Box<dyn std::error::Error>> {
    let (mut entry, mut plans) = (dnd_entry()?, std::collections::BTreeMap::new());
    assert!(!with_plan(&mut plans, TorrentId(1), &entry, |p| {
        is_endgame(&entry, &p.wanted, p.wanted_blocks)
    }));
    entry.resume.dnd = vec![true, false];
    entry.flags.bump_dnd();
    assert!(with_plan(&mut plans, TorrentId(1), &entry, |p| {
        is_endgame(&entry, &p.wanted, p.wanted_blocks)
    }));

    let blocks = entry.torrent.blocks;
    let mut avail = Bitfield::new(blocks.piece_count() as usize);
    avail.set_has_all();
    let (completed, own, cands) = (
        &entry.torrent.completed_blocks,
        PieceIo::new(blocks),
        [600, 601, 602, 603],
    );
    let src = PickSource {
        blocks,
        completed,
        avail: &avail,
        own_pieces: &own,
    };
    let (_, reqs) = pick_requests(&cands, 4, false, &src, |_| true);
    assert!(reqs.is_empty());

    let (_, full) = pick_requests(&cands, 2, true, &src, |r| r.piece >= 602);
    assert_eq!(
        full.iter().map(|r| r.piece).collect::<Vec<_>>(),
        vec![600, 601]
    );

    let (_, dup) = pick_requests(&cands, 4, true, &src, |r| r.piece >= 602);
    assert_eq!(
        dup.iter().map(|r| r.piece).collect::<Vec<_>>(),
        vec![600, 601, 602, 603]
    );
    Ok(())
}

#[test]
fn completed_unchecked_pieces_are_skipped_by_select_uniform()
-> Result<(), Box<dyn std::error::Error>> {
    let blocks = BlockInfo::new(16 * 32_768, 32_768)?;
    let (mut avail, mut wanted) = (Bitfield::new(16), Bitfield::new(16));
    avail.set_has_all();
    wanted.set_has_all();
    let checked = Bitfield::new(16);
    let mut completed = Bitfield::new(blocks.block_count() as usize);
    // Pieces 0..4 have all blocks downloaded (awaiting disk hash check), checked still 0.
    for b in 0..8 {
        completed.set(b, true);
    }
    let tiers = vec![1u8; 16];
    let partial = std::collections::BTreeSet::new();
    let ctx = SelectCtx {
        blocks,
        avail: &avail,
        wanted: &wanted,
        tiers: &tiers,
        checked: &checked,
        completed: &completed,
        partial: Some(&partial),
        uniform_tier: true,
        uniform_rarity: true,
        start: 0,
        sequential_from: None,
        limit: 4,
    };
    let picked = select_pieces(&ctx, |_| 2);
    assert_eq!(picked, vec![4, 5, 6, 7]);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn tick_peers_and_keepalive_refill_idle_unchoked_peer()
-> Result<(), Box<dyn std::error::Error>> {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    use tokio::net::{TcpListener, TcpStream};
    use tokio::sync::{broadcast, mpsc, oneshot, watch};
    use tr_codec::PeerId;
    use tr_codec::wire::{bt_msg::BtMsg, handshake_frame::BtHandshakeFlags};

    use crate::disk::lock::acquire_config_lock;
    use crate::log::LogRing;
    use crate::net::FamilyPolicy;
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::io::PeerTransport;
    use crate::peer::wire::piece_io::REQUEST_TIMEOUT;
    use crate::peer::{PeerAddr, PeerDirection, PeerIoEvent, TransportKind};
    use crate::seams::{
        ClockMode, EngineSeams, EnvMode, HookMode, HookRecorder, ManualClock, PrivacyProfile,
        RngMode, StorageRoots,
    };
    use crate::session::{EngineConfig, EngineInbox, init::StartupState};
    use crate::torrent::lifecycle::AddTorrentParams;

    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-refill-stall-{}-{nanos}", std::process::id()));
    let (cfg_dir, dl_dir) = (root.join("config"), root.join("downloads"));
    std::fs::create_dir_all(&cfg_dir)?;
    std::fs::create_dir_all(&dl_dir)?;
    let _cleanup = Cleanup(root);

    let env = EnvMode::Fixed(BTreeMap::new());
    let dl_str = dl_dir.to_string_lossy().into_owned();
    let raw = Value::Object(
        [
            ("download_dir", Value::from(dl_str.as_str())),
            ("bind_address_ipv4", Value::from("127.0.0.1")),
            ("bind_address_ipv6", Value::from("")),
            ("peer_port", Value::from(0u32)),
            ("utp_enabled", Value::from(false)),
            ("dht_enabled", Value::from(false)),
            ("lpd_enabled", Value::from(false)),
            ("port_forwarding_enabled", Value::from(false)),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .collect(),
    );
    let config = EngineConfig {
        raw_settings: raw,
        config_dir: cfg_dir.clone(),
        roots: StorageRoots::new(&dl_dir, None, None, &env)?.with_config_dir(&cfg_dir)?,
        profile: PrivacyProfile::UpstreamCompat,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    };
    let seams = EngineSeams {
        clock: ClockMode::Manual(ManualClock::new(1_000)),
        rng: RngMode::Seeded(7),
        env,
        hooks: HookMode::DryRun(HookRecorder::default()),
        ..EngineSeams::default()
    };
    let (lock, state) = (
        acquire_config_lock(&cfg_dir)?,
        StartupState::load(&config, &seams)?,
    );
    let inbox = EngineInbox {
        config,
        seams,
        state,
        restored: BTreeSet::new(),
        commands: mpsc::channel(8).1,
        events: broadcast::channel(8).0,
        close: oneshot::channel().1,
        failure: watch::channel(None).0,
    };
    let mut actor = SessionActor::new(inbox, LogRing::default(), lock)?;

    let hash = InfoHash::from_bytes([9; 20]);
    let meta = TorrentMetainfo {
        info_hash: Some(hash),
        name: "stall.bin".into(),
        piece_size: 32_768,
        piece_count: 4,
        pieces: vec![[9; 20]; 4],
        total_size: 4 * 32_768,
        files: vec![TorrentFile {
            path: "stall.bin".into(),
            length: 4 * 32_768,
            begin_piece: 0,
            end_piece: 4,
            is_pad: false,
        }],
        ..TorrentMetainfo::default()
    };
    let tid = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: Some(meta),
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: dl_str,
        incomplete_dir: None,
        now_unix: 1_000,
        has_local_data_override: Some(false),
    })?;
    actor.prepare_layout(tid);
    let done = actor.work.completed.recv().await.ok_or("layout missing")?;
    actor.on_completion(done).await;

    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let remote = listener.local_addr()?;
    let (client, (_server, _)) = tokio::try_join!(TcpStream::connect(remote), listener.accept())?;
    let peer_addr = PeerAddr::new(remote)?;
    let transport = PeerTransport::tcp(client, peer_addr, FamilyPolicy::V4Only)?;
    let hs = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: tid,
            info_hash: hash,
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer: peer_addr,
        peer_id: PeerId([2; 20]),
        flags: BtHandshakeFlags {
            fext: true,
            ..Default::default()
        },
        transport: TransportKind::Tcp,
        direction: PeerDirection::Outbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: bytes::Bytes::new(),
    };
    let pid = {
        let st = &mut actor.inbox.state;
        let entry = st.torrents.torrents.get(&tid).ok_or("missing torrent")?;
        let mut ctrl = PeerControl {
            manager: &mut actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        let tasks = (&mut actor.network.tasks, actor.network.peer_tx.clone());
        actor
            .network
            .book
            .attach(&mut ctrl, entry, hs, transport, &st.blocklist, tasks)?
    };
    actor.network.peers_by_id.insert(pid, tid);
    let mut init_frames = Vec::new();
    tr_codec::wire::bt_msg::encode(&BtMsg::FextHaveAll, &mut init_frames)?;
    tr_codec::wire::bt_msg::encode(&BtMsg::Unchoke, &mut init_frames)?;
    actor.on_peer_batch(PeerIoEvent::Read {
        peer: pid,
        bytes: bytes::Bytes::from(init_frames),
    })?;
    let pend = |a: &SessionActor| a.network.book.get(pid).map_or(0, |p| p.pieces.pending());
    assert!(pend(&actor) > 0);
    let opts = actor.wire_options();
    actor.tick_peers(opts, 100);
    // Advance past REQUEST_TIMEOUT: tick expires stale requests and MUST immediately refill.
    actor.tick_peers(opts, 100 + REQUEST_TIMEOUT.as_millis() as u64 + 10);
    assert!(pend(&actor) > 0, "expired peer must refill, not stall at 0");
    actor.disconnect(pid);
    actor.network.tasks.shutdown().await;
    Ok(())
}
