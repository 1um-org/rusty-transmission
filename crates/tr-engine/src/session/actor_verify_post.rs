//! Upload completion and post-verify file naming.

use std::path::Path;

use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::EngineError;
use crate::seams::PrivacyProfile;
use crate::torrent::TorrentId;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{file_subpath, file_wanted, is_pad_file, refresh_current_dir};
use nix::fcntl::OFlag;

use super::{SessionActor, VerifySlot};

#[path = "actor_upload_done.rs"]
mod actor_upload_done;
#[path = "actor_verify_refresh.rs"]
mod refresh;

impl SessionActor {
    /// Leech unless a completion date already exists, so verify never rewrites it.
    pub(in crate::session) fn previous_completeness(&self, id: TorrentId) -> Completeness {
        match self.inbox.state.torrents.torrents.get(&id) {
            Some(e) if e.resume.done_date.is_some() => completeness(e),
            _ => Completeness::Leech,
        }
    }

    /// Completion found by verify: sets `done_date` without announcing or running the done hook.
    pub(in crate::session) fn recheck_after_verify(&mut self, id: TorrentId, now: i64) {
        use crate::torrent::completion::{CompletionAction, CompletionCheck, recheck_completeness};
        let previous = self.previous_completeness(id);
        let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) else {
            return;
        };
        let dir = entry.resume.download_dir.clone().unwrap_or_default();
        let check = CompletionCheck {
            previous,
            verify_when_complete: false,
            just_verified: true,
            downloaded_this_session: 0,
            current_dir: Path::new(&dir),
            now,
        };
        if recheck_completeness(entry, check)
            .iter()
            .any(|a| matches!(a, CompletionAction::CloseFiles))
        {
            self.work.close_torrent_files(id);
        }
        self.touch_view();
    }

    /// Drops a paused verify slot for `id`, freeing its open FDs and buffer.
    pub(in crate::session) fn cancel_paused_verify(&mut self, id: TorrentId) {
        if matches!(self.work.verifying, VerifySlot::Paused(pid, ..) if pid == id) {
            self.release_paused_verify();
            self.work.pending_verify_moves.remove(&id);
        }
    }

    /// On completion, creates wanted zero-byte files that never received a write.
    pub(in crate::session) fn create_empty_files_on_done(&mut self, id: TorrentId) {
        let profile = self.inbox.config.profile;
        let Some(entry) = self.inbox.state.torrents.torrents.get(&id) else {
            return;
        };
        let (Ok(Some(base)), Some(map)) = (
            refresh_current_dir(entry, profile),
            entry.torrent.file_pieces.as_ref(),
        ) else {
            return;
        };
        let Ok(root) = ConfinedDir::open_root(&base, profile) else {
            return;
        };
        let empty = |f| map.byte_span_for_file(f).is_some_and(|s| s.begin == s.end);
        let subs = (0..map.file_count())
            .filter(|&f| !is_pad_file(&entry.torrent, f) && file_wanted(entry, f) && empty(f))
            .filter_map(|f| file_subpath(entry, f).map(Path::new));
        if let Err(e) = create_empty_files(&root, profile, subs) {
            log::warn!("Creating empty files failed for torrent {}: {e}", id.0);
        }
    }
}

pub(in crate::session) fn verified_completeness(entry: &TorrentEntry) -> Completeness {
    let t = &entry.torrent;
    let Some(map) = &t.file_pieces else {
        return Completeness::Leech;
    };
    if t.blocks.piece_count() == 0 || t.checked_pieces.has_all() {
        return Completeness::Seed;
    }
    let leech = (0..map.file_count())
        .filter(|&f| file_wanted(entry, f))
        .any(|f| {
            map.byte_span_for_file(f).is_some_and(|s| s.begin < s.end)
                && map
                    .piece_span_for_file(f)
                    .is_some_and(|s| !(s.begin..s.end).all(|p| t.checked_pieces.test(p as usize)))
        });
    if leech {
        Completeness::Leech
    } else {
        Completeness::PartialSeed
    }
}

pub(in crate::session) fn will_be_complete(entry: &TorrentEntry, pieces: &[u32]) -> bool {
    let Some(map) = entry.torrent.file_pieces.as_ref() else {
        return false;
    };
    let (t, count) = (&entry.torrent, entry.torrent.blocks.piece_count() as usize);
    if (entry.resume.dnd.is_empty()
        && pieces.len() < count.saturating_sub(t.checked_pieces.count()))
        || (!entry.resume.dnd.is_empty() && completeness(entry) == Completeness::Leech)
    {
        return false;
    }
    (0..map.file_count())
        .filter(|&f| {
            file_wanted(entry, f) && map.byte_span_for_file(f).is_some_and(|s| s.begin < s.end)
        })
        .all(|f| {
            map.piece_span_for_file(f).is_none_or(|s| {
                (s.begin..s.end).all(|p| t.checked_pieces.test(p as usize) || pieces.contains(&p))
            })
        })
}

/// Creates the given zero-byte files (and their parent dirs) under `root`.
pub(super) fn create_empty_files<'a>(
    root: &ConfinedDir,
    profile: PrivacyProfile,
    subs: impl Iterator<Item = &'a Path>,
) -> Result<(), EngineError> {
    let opts = FileOpenOptions::new(OFlag::O_WRONLY | OFlag::O_CREAT, 0o644);
    for sub in subs {
        if let Some(parent) = sub.parent().filter(|p| !p.as_os_str().is_empty()) {
            root.create_subdir_all(parent, profile)?;
        }
        root.open_file(sub, opts, profile)?;
    }
    Ok(())
}

#[cfg(test)]
pub(in crate::session::actor) mod memleak_tests {
    use super::*;
    use crate::seams::{ClockMode, EngineSeams, EnvMode, ManualClock, RngMode, StorageRoots};
    use crate::session::{EngineConfig, EngineInbox, init::StartupState};
    use crate::{disk::lock::acquire_config_lock, log::LogRing};
    use std::path::PathBuf;
    use tokio::sync::{broadcast, mpsc, oneshot, watch};

    pub(in crate::session::actor) struct Tmp(pub(in crate::session::actor) PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    pub(in crate::session::actor) fn make_actor(
        clock: &ManualClock,
        tag: &str,
    ) -> Result<(SessionActor, Tmp), Box<dyn std::error::Error>> {
        let root = crate::seams::temp_root::unique_temp_root(&format!("tr-ml-{tag}"));
        let actor = boot_at(&root, clock, 7)?;
        Ok((actor, Tmp(root)))
    }

    /// Boots an actor on `root`, so a test can restart on the same config folder.
    pub(in crate::session::actor) fn boot_at(
        root: &std::path::Path,
        clock: &ManualClock,
        seed: u64,
    ) -> Result<SessionActor, Box<dyn std::error::Error>> {
        let (cfg_dir, dl_dir) = (root.join("config"), root.join("downloads"));
        std::fs::create_dir_all(&cfg_dir)?;
        std::fs::create_dir_all(&dl_dir)?;
        let env = EnvMode::Fixed(Default::default());
        let roots = StorageRoots::new(&dl_dir, None, None, &env)?.with_config_dir(&cfg_dir)?;
        let raw = tr_codec::json::parse(br#"{"bind_address_ipv4":"127.0.0.1","bind_address_ipv6":"","dht_enabled":false,"lpd_enabled":false,"port_forwarding_enabled":false}"#)?;
        let config = EngineConfig {
            raw_settings: raw,
            config_dir: cfg_dir.clone(),
            profile: PrivacyProfile::UpstreamCompat,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let seams = EngineSeams {
            clock: ClockMode::Manual(clock.clone()),
            rng: RngMode::Seeded(seed),
            env,
            ..EngineSeams::default()
        };
        let state = StartupState::load(&config, &seams)?;
        let inbox = EngineInbox {
            config,
            state,
            restored: Default::default(),
            seams,
            commands: mpsc::channel(4).1,
            events: broadcast::channel(4).0,
            failure: watch::channel(None).0,
            close: oneshot::channel().1,
        };
        let actor = SessionActor::new(inbox, LogRing::default(), acquire_config_lock(&cfg_dir)?)?;
        Ok(actor)
    }

    pub(in crate::session::actor) type SeedPeer = (
        TorrentId,
        crate::peer::PeerConnectionId,
        tokio::net::TcpStream,
    );

    pub(in crate::session::actor) async fn attach_fext_seed_peer(
        actor: &mut SessionActor,
        dl_dir: String,
    ) -> Result<SeedPeer, Box<dyn std::error::Error>> {
        use crate::net::FamilyPolicy;
        use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
        use crate::peer::{PeerAddr, PeerDirection, TransportKind, io::PeerTransport};
        use crate::session::on_peer::PeerControl;
        use crate::torrent::lifecycle::AddTorrentParams;
        use tokio::net::{TcpListener, TcpStream};
        use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};
        use tr_codec::{InfoHash, PeerId, wire::handshake_frame::BtHandshakeFlags};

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
        let tid = actor.inbox.state.torrents.add(AddTorrentParams {
            info_hash: hash,
            metainfo: Some(meta),
            resume_bytes: None,
            is_new_torrent: false,
            ctor_paused: Some(false),
            download_dir: dl_dir,
            incomplete_dir: None,
            now_unix: 100,
            has_local_data_override: Some(true),
        })?;
        if let Some(e) = actor.inbox.state.torrents.torrents.get_mut(&tid) {
            e.torrent.checked_pieces.set_has_all();
            e.torrent.completed_blocks.set_has_all();
        }
        let ln = TcpListener::bind("127.0.0.1:0").await?;
        let addr = ln.local_addr()?;
        let (cli, (srv, _)) = tokio::try_join!(TcpStream::connect(addr), ln.accept())?;
        let peer_addr = PeerAddr::new(addr)?;
        let tp = PeerTransport::tcp(cli, peer_addr, FamilyPolicy::V4Only)?;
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
        let (st, net) = (&mut actor.inbox.state, &mut actor.network);
        let entry = st.torrents.torrents.get(&tid).ok_or("missing torrent")?;
        let mut ctrl = PeerControl {
            manager: &mut net.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        let tasks = (&mut net.tasks, net.peer_tx.clone());
        let pid = net
            .book
            .attach(&mut ctrl, entry, hs, tp, &st.blocklist, tasks)?;
        net.peers_by_id.insert(pid, tid);
        Ok((tid, pid, srv))
    }
}
