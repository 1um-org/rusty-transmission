//! Upload completion and post-verify file naming.

use std::path::Path;

use bytes::Bytes;

use crate::disk::{ConfinedDir, FileOpenOptions};
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::seams::PrivacyProfile;
use crate::session::io_faults::{IoFault, record_io_fault};
use crate::session::on_peer::PeerControl;
use crate::torrent::TorrentId;
use crate::torrent::completion::{Completeness, completeness};
use crate::torrent::state::TorrentEntry;
use crate::torrent::storage_loc::{file_subpath, file_wanted, refresh_current_dir};
use nix::fcntl::OFlag;

use super::{SessionActor, VerifySlot, accepts_wire};

#[path = "actor_verify_refresh.rs"]
mod refresh;

impl SessionActor {
    pub(in crate::session) fn read_upload(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        request: BlockRequest,
    ) {
        if self.work.upload_queue.len() >= 4096 {
            return self.disconnect(peer);
        }
        self.work.upload_queue.push_back((peer, torrent, request));
        self.pump_uploads();
    }

    pub(in crate::session) fn finish_upload(
        &mut self,
        peer: PeerConnectionId,
        req: BlockRequest,
        res: Result<Bytes, EngineError>,
    ) {
        self.work
            .sub_upload_inflight(peer, 13 + req.length as usize);
        let Some(&id) = self.network.peers_by_id.get(&peer) else {
            return;
        };
        if !self
            .inbox
            .state
            .torrents
            .torrents
            .get(&id)
            .is_some_and(accepts_wire)
        {
            return self.disconnect(peer);
        }
        let bytes = match res {
            Ok(bytes) => bytes,
            Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
                // The layout moved or is being relocated: drop this request, refresh the layout.
                self.invalidate_layout(id);
                return self.pump_uploads();
            }
            Err(error) => {
                let now = self.inbox.seams.clock.now_unix();
                if let Some(entry) = self.inbox.state.torrents.torrents.get_mut(&id) {
                    record_io_fault(entry, IoFault::Read, &error.to_string(), now);
                }
                self.work.close_torrent_files(id);
                self.touch_view();
                return self.disconnect(peer);
            }
        };
        let (o, now, state) = (self.wire_options(), self.now_utp(), &mut self.inbox.state);
        let (mgr, bw, pool) = (
            &mut self.network.manager,
            &mut state.bandwidth,
            &mut state.blocks,
        );
        let mut c = PeerControl {
            manager: mgr,
            bandwidth: bw,
            pool,
        };
        let book = &mut self.network.book;
        let queued = book.queue_upload(&mut c, peer, req, bytes, o, now);
        // Drop peer if request is still held (neither sent nor released) so upload slot cannot leak.
        let (held, gone) = (
            book.get(peer).is_some_and(|a| a.uploads.contains(&req)),
            book.get(peer).is_none(),
        );
        if queued.is_ok() {
            let mono = self.now_utp();
            if let Some(e) = self.inbox.state.torrents.torrents.get_mut(&id) {
                e.flags.touch_activity_mono(mono);
            }
        }
        if queued.is_err() || gone {
            self.disconnect(peer);
        } else if held && self.work.upload_queue.len() < 4096 {
            self.work.upload_queue.push_front((peer, id, req));
        } else if held {
            self.disconnect(peer);
        }
        self.prune_utp_orphans();
    }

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
            self.work.verifying = VerifySlot::Idle;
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
        let subs = (0..map.file_count())
            .filter(|&f| {
                file_wanted(entry, f) && map.byte_span_for_file(f).is_some_and(|s| s.begin == s.end)
            })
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
        let ns = std::time::UNIX_EPOCH.elapsed()?.as_nanos();
        let base = std::env::temp_dir().canonicalize()?;
        let root = base.join(format!("tr-ml-{tag}-{}-{ns}", std::process::id()));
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
            rng: RngMode::Seeded(7),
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
        Ok((actor, Tmp(root)))
    }
}
