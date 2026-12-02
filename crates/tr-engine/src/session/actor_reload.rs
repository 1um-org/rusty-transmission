#![forbid(unsafe_code)]

//! Apply reload settings and read local blocklists through the disk pool.

use std::io;

use tr_codec::json::Value;

use crate::bandwidth::GroupUpdate;
use crate::discovery::blocklist::Blocklist;
use crate::disk::DiskJobKind;
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::session::init::load_blocklist;
use crate::session::on_io::{on_piece_failed, run_done_hook};
use crate::session::on_peer::PeerControl;
use crate::session::shutdown::CacheLayout;
use crate::session::{EngineConfig, EngineEvent, Reply, settings};
use crate::torrent::TorrentId;
use crate::torrent::state::{TorrentEntry, is_complete};
use crate::torrent::verify::apply_piece_result;

use super::actor_commands::{object, respond};
use super::actor_peer::torrent_changed;
use super::actor_verify::CheckedPiece;
use super::{Completion, SessionActor, accepts_wire, busy};

pub(super) enum BlocklistReply {
    Update(Reply<Value>),
    Reload(Reply<()>),
}

impl SessionActor {
    pub(super) fn reload(&mut self, mut config: EngineConfig, reply: Reply<()>) {
        let prior = &self.inbox.config;
        if config.config_dir != prior.config_dir
            || config.profile != prior.profile
            || config.roots.roots() != prior.roots.roots()
        {
            return respond(
                reply,
                Err(EngineError::PrivacyBlocked(
                    "startup configuration differs".into(),
                )),
            );
        }
        if let Err(error) = settings::normalize(&mut config.raw_settings) {
            return respond(reply, Err(error));
        }
        if self.work.reloading_blocklist || self.work.blocklist_updates != 0 {
            return respond(reply, Err(busy("blocklist work is pending")));
        }
        let dir = match self
            .work
            .reserve()
            .and_then(|()| self.inbox.state.dirs.blocklists.try_clone())
        {
            Ok(dir) => dir,
            Err(error) => return respond(reply, Err(error)),
        };
        let change = settings::SettingsChange {
            rebind: config.raw_settings.get("peer_port") != prior.raw_settings.get("peer_port"),
            raw: config.raw_settings.clone(),
        };
        if let Err(error) = self.apply_settings(change) {
            return respond(reply, Err(error));
        }
        self.inbox.config = config.clone();
        let work = match self
            .work
            .disk
            .try_submit(DiskJobKind::Read, move || load_blocklist(&dir, &config))
        {
            Ok(work) => work,
            Err(error) => return respond(reply, Err(busy(error))),
        };
        if let Err(error) = self.work.spawn(async move {
            Completion::Blocklist(
                BlocklistReply::Reload(reply),
                work.await
                    .map_err(io::Error::other)
                    .map_err(EngineError::from)
                    .and_then(std::convert::identity),
            )
        }) {
            log::warn!("Blocklist reload could not start: {error}");
        } else {
            self.work.reloading_blocklist = true;
        }
    }

    pub(super) fn finish_blocklist(
        &mut self,
        reply: BlocklistReply,
        result: Result<Blocklist, EngineError>,
    ) {
        match &reply {
            BlocklistReply::Update(_) => {
                self.work.blocklist_updates = self.work.blocklist_updates.saturating_sub(1);
            }
            BlocklistReply::Reload(_) => self.work.reloading_blocklist = false,
        }
        let result = result.map(|mut blocklist| {
            blocklist.set_enabled(self.inbox.state.blocklist.is_enabled());
            let blocked = self.network.manager.prune_blocked(&blocklist);
            for peer in blocked {
                self.disconnect(peer);
            }
            let count = blocklist.ranges().len();
            self.inbox.state.blocklist = blocklist;
            self.publish(EngineEvent::SessionChanged);
            count
        });
        match reply {
            BlocklistReply::Update(reply) => respond(
                reply,
                result.map(|count| object([("blocklist_size", count.into())])),
            ),
            BlocklistReply::Reload(reply) => respond(reply, result.map(|_| ())),
        }
    }

    pub(super) fn group_set(&mut self, args: &Value) -> Result<Value, EngineError> {
        let name = args.get("name").and_then(Value::as_str).unwrap_or_default();
        let update = GroupUpdate {
            download_limit: args.get("speed_limit_down").and_then(Value::as_i64),
            upload_limit: args.get("speed_limit_up").and_then(Value::as_i64),
            download_limited: args
                .get("speed_limit_down_enabled")
                .and_then(Value::as_bool),
            upload_limited: args.get("speed_limit_up_enabled").and_then(Value::as_bool),
            honors_session_limits: args.get("honors_session_limits").and_then(Value::as_bool),
        };
        self.inbox
            .state
            .bandwidth
            .update_group(name, update)
            .map_err(io::Error::other)?;
        self.publish(EngineEvent::SessionChanged);
        Ok(object([]))
    }

    pub(super) fn activate_restored(&mut self, paused: bool) -> Result<usize, EngineError> {
        let ids = std::mem::take(&mut self.inbox.restored);
        let now = self.inbox.seams.clock.now_unix();
        for &id in &ids {
            if paused {
                self.inbox
                    .state
                    .torrents
                    .stop(id, now, true)
                    .map_err(io::Error::other)?;
            }
            self.prepare_layout(id);
        }
        if !ids.is_empty() {
            self.register_torrents();
            self.touch_view();
        }
        Ok(ids.len())
    }

    pub(super) fn commit_piece(&mut self, checked: super::actor_verify::CheckedPiece) {
        let now = self.inbox.seams.clock.now_unix();
        let options = self.wire_options();
        let ms = self.now_utp();
        let state = &mut self.inbox.state;
        let Some(entry) = state
            .torrents
            .torrents
            .get_mut(&checked.id)
            .filter(|entry| accepts_wire(entry))
        else {
            return;
        };
        if !checked.passed {
            let _ = on_piece_failed(entry, checked.piece, now);
            return;
        }
        apply_piece_result(&mut entry.torrent, checked.piece, true);
        for file in checked.files {
            entry
                .resume
                .mtimes
                .resize(entry.resume.mtimes.len().max(file + 1), 0);
            if let Some(mtime) = entry.resume.mtimes.get_mut(file) {
                *mtime = now;
            }
        }
        entry.flags.mark_dirty(&mut entry.torrent);
        entry.torrent.mark_changed(now);
        if is_complete(&entry.torrent)
            && entry.resume.done_date.is_none()
            && let Some(dns) = self.work.dns.as_mut()
            && let Some(dir) = entry.resume.download_dir.as_deref()
        {
            entry.resume.done_date = Some(now);
            let _ = run_done_hook(
                dns,
                &self.inbox.config,
                &self.inbox.seams,
                entry,
                std::path::Path::new(dir),
            );
        }
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let _ =
            self.network
                .book
                .broadcast_have(&mut control, checked.id, checked.piece, options, ms);
        self.prune_utp_orphans();
        self.publish(torrent_changed(checked.id));
    }
}

pub(super) struct PieceCheck {
    entry: TorrentEntry,
    pieces: Vec<u32>,
    rename: bool,
}

impl PieceCheck {
    pub(super) fn new(
        entry: &TorrentEntry,
        pieces: Vec<u32>,
        rename: bool,
    ) -> Result<Self, EngineError> {
        let meta = entry
            .torrent
            .metainfo
            .clone()
            .ok_or_else(|| io::Error::other("missing metadata"))?;
        let mut snapshot = crate::torrent::Torrent::from_metainfo(entry.torrent.id, meta)
            .map_err(io::Error::other)?;
        snapshot.completed_blocks = entry.torrent.completed_blocks.clone();
        snapshot.checked_pieces = entry.torrent.checked_pieces.clone();
        let mut copy = TorrentEntry::new(snapshot, String::new(), None, 0);
        copy.resume.name.clone_from(&entry.resume.name);
        copy.resume.filenames.clone_from(&entry.resume.filenames);
        copy.resume.dnd.clone_from(&entry.resume.dnd);
        Ok(Self {
            entry: copy,
            pieces,
            rename,
        })
    }

    pub(super) fn run(
        mut self,
        id: TorrentId,
        layout: &CacheLayout,
        profile: crate::seams::PrivacyProfile,
        store: &mut dyn crate::disk::cache::BlockStorage,
    ) -> Result<Vec<CheckedPiece>, EngineError> {
        use crate::disk::cache::{BlockCache, BlockPool};
        use crate::peer::wire::piece_io::PieceStorage;
        use crate::session::on_io::{check_piece, on_piece_completed};
        use crate::torrent::completion::CompletionIo;
        let mut cache = BlockCache::new(0);
        let mut pool = BlockPool::new();
        let mut results = Vec::new();
        for piece in self.pieces {
            let mut storage = PieceStorage {
                torrent: id,
                cache: &mut cache,
                pool: &mut pool,
                files: store,
            };
            let passed = check_piece(&self.entry, piece, &mut storage).map_err(io::Error::other)?;
            if !passed {
                on_piece_failed(&mut self.entry, piece, 0).map_err(io::Error::other)?;
            }
            results.push(CheckedPiece {
                id,
                piece,
                passed,
                files: Vec::new(),
            });
        }
        store.close_torrent_files(id.0);
        let mut files = OpenFiles::new();
        for check in results.iter_mut().filter(|check| check.passed) {
            let io = CompletionIo {
                root: &layout.root,
                profile,
                rename_partial_files: self.rename,
                now: 0,
            };
            check.files =
                on_piece_completed(&mut self.entry, check.piece, &mut files, io, || Ok(()))
                    .map_err(std::io::Error::other)?
                    .completed_files;
        }
        Ok(results)
    }
}
