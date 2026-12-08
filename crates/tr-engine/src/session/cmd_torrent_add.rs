#![forbid(unsafe_code)]

use std::path::Path;

use crate::disk::{
    ConfinedDir,
    lock::{write_state_atomic, write_state_nosync},
};
use crate::error::{EngineError, TorrentError};
use crate::session::{scripts, settings};
use crate::torrent::TorrentState;
use crate::torrent::lifecycle::AddTorrentParams;
use crate::torrent::state::TorrentEntry;
use tr_codec::json::Value;
use tr_codec::metainfo::{MagnetMetainfo, TorrentMetainfo};
use tr_codec::{CodecError, InfoHash};

use super::cmd_torrent_add_split::{merge_trackers, opt_flag, opt_priority, split_v1};
use super::cmd_torrent_set::set_bandwidth;
use super::cmd_torrent_source::{AddRequest, AddSource, FileOptions, labels, number};
use super::{
    EngineEvent, MAX_METAINFO_BYTES, TorrentCommands, TorrentReply, command_error, invalid, object,
    rpc_id,
};

pub(in crate::session) enum AddPlan {
    Duplicate(TorrentReply, String),
    New(Box<PreparedAdd>),
}

pub(in crate::session) struct PreparedAdd {
    pub(super) dir: ConfinedDir,
    pub(super) hash: InfoHash,
    metadata: Option<TorrentMetainfo>,
    pub(super) magnet: Option<MagnetMetainfo>,
    bytes: Vec<u8>,
    download_dir: String,
    incomplete_dir: Option<String>,
    file_opts: FileOptions,
    labels: Vec<String>,
    peer_limit: Option<u16>,
    sequential_download: Option<bool>,
    sequential_piece: Option<u32>,
    priority: Option<i8>,
    paused: bool,
    sync: bool,
    profile: crate::seams::PrivacyProfile,
}

impl PreparedAdd {
    pub(in crate::session) const fn hash(&self) -> InfoHash {
        self.hash
    }

    pub(in crate::session) fn persist(mut self: Box<Self>) -> Result<Box<Self>, EngineError> {
        crate::session::init::open_or_create_root(Path::new(&self.download_dir), self.profile)?;
        if let Some(inc) = &self.incomplete_dir {
            crate::session::init::open_or_create_root(Path::new(inc), self.profile)?;
        }
        let filename = self.stored_name();
        let bytes = if let Some(magnet) = &self.magnet {
            magnet
                .to_magnet()
                .ok_or_else(|| invalid("missing magnet info hash"))?
                .into_bytes()
        } else {
            std::mem::take(&mut self.bytes)
        };
        if self.sync {
            write_state_atomic(&self.dir, &filename, &bytes, false)?;
        } else {
            write_state_nosync(&self.dir, &filename, &bytes)?;
        }
        Ok(self)
    }
}

impl TorrentCommands<'_> {
    pub(in crate::session) fn prepare_loaded_add(
        &mut self,
        request: AddRequest,
    ) -> Result<AddPlan, EngineError> {
        let AddRequest {
            source,
            args,
            download_dir,
            incomplete_dir,
            sync,
        } = request;
        let (bytes, magnet) = match source {
            AddSource::Metainfo(bytes) => (bytes, None),
            AddSource::Magnet(magnet) => (Vec::new(), Some(magnet)),
            AddSource::Url { .. } => return Err(invalid("torrent URL was not fetched")),
        };
        if bytes.len() > MAX_METAINFO_BYTES {
            return Err(CodecError::TooLarge {
                max: MAX_METAINFO_BYTES,
            }
            .into());
        }
        let (metadata, magnet) = split_v1(magnet, &bytes)?;
        let hash = metadata
            .as_ref()
            .and_then(|meta| meta.info_hash)
            .or_else(|| magnet.as_ref().and_then(|magnet| magnet.info_hash))
            .ok_or_else(|| invalid("missing v1 info hash"))?;
        if let Some(id) = self.state.torrents.id_by_hash(&hash)
            && let Some(entry) = self.state.torrents.torrents.get(&id)
        {
            let reply = add_reply(entry, self.state.magnets.get(&hash), true);
            return Ok(AddPlan::Duplicate(reply, entry.store_filename()));
        }
        let raw = &self.config.raw_settings;
        if self.dns.is_none()
            && self.config.allow_scripts
            && settings::flag(raw, "script_torrent_added_enabled", false)
            && raw
                .get("script_torrent_added_filename")
                .and_then(Value::as_str)
                .is_some_and(|script| !script.is_empty())
        {
            let err = crate::session::EngineHandleError::Busy;
            return Err(std::io::Error::new(std::io::ErrorKind::WouldBlock, err).into());
        }
        let file_opts =
            FileOptions::parse(&args, metadata.as_ref().map(|meta| meta.files.len()), true)?;
        let labels = labels(&args)?.unwrap_or_default();
        let peer_limit = number::<u16>(&args, "peer_limit")?;
        let sequential_piece = number::<u32>(&args, "sequential_download_from_piece")?;
        let priority = opt_priority(&args)?;
        let paused = args
            .get("paused")
            .and_then(Value::as_bool)
            .unwrap_or(!settings::flag(raw, "start_added_torrents", true));
        Ok(AddPlan::New(Box::new(PreparedAdd {
            dir: self.state.dirs.torrents.try_clone()?,
            hash,
            metadata,
            magnet,
            bytes,
            download_dir,
            incomplete_dir,
            file_opts,
            labels,
            peer_limit,
            sequential_download: opt_flag(&args, &self.config.raw_settings, "sequential_download"),
            sequential_piece,
            priority,
            paused,
            sync,
            profile: self.config.profile,
        })))
    }

    pub(in crate::session) fn commit_add(
        &mut self,
        add: Box<PreparedAdd>,
    ) -> Result<TorrentReply, EngineError> {
        let pending_sync = (!add.sync).then(|| add.stored_name());
        let PreparedAdd {
            hash,
            mut metadata,
            magnet,
            download_dir,
            incomplete_dir,
            file_opts,
            labels,
            peer_limit,
            sequential_download,
            sequential_piece,
            priority,
            paused,
            ..
        } = *add;
        let trackers = merge_trackers(
            &self.config.raw_settings,
            metadata.as_mut(),
            magnet.as_ref(),
        );
        let now = self.seams.clock.now_unix();
        let id = self
            .state
            .torrents
            .add(AddTorrentParams {
                info_hash: hash,
                metainfo: metadata,
                resume_bytes: None,
                is_new_torrent: true,
                ctor_paused: Some(paused),
                download_dir,
                incomplete_dir,
                now_unix: now,
                has_local_data_override: None,
            })
            .map_err(command_error)?;
        let entry = self
            .state
            .torrents
            .torrents
            .get_mut(&id)
            .ok_or_else(|| command_error(TorrentError::NotFound))?;
        entry.resume.labels = labels;
        entry.resume.max_peers = peer_limit;
        entry.resume.sequential_download = sequential_download;
        let count = entry.torrent.blocks.piece_count();
        if entry.torrent.has_metadata() {
            entry.resume.sequential_download_from_piece = sequential_piece.filter(|p| *p < count);
        } else {
            entry.flags.pending_seq_from = sequential_piece;
        }
        entry.resume.bandwidth_priority = priority;
        if let Some(magnet) = &magnet
            && !magnet.name.is_empty()
        {
            entry.resume.name = Some(magnet.name.clone());
        }
        if let Err(error) = file_opts.apply(entry) {
            let _ = self.state.torrents.remove(id, false, now);
            return Err(command_error(error));
        }
        entry.mark_edited(now);
        set_bandwidth(&mut self.state.bandwidth, entry, self.config);
        self.state.stats.add_file_created();
        self.discovery.announcer.register(hash, &trackers, now);
        if entry.torrent.state == TorrentState::Running {
            self.discovery
                .announcer
                .queue_event(hash, super::AnnounceEvent::Started, now);
        }
        let current_dir = entry
            .resume
            .incomplete_dir
            .as_deref()
            .or(entry.resume.download_dir.as_deref())
            .map_or(self.config.config_dir.as_path(), Path::new);
        if let Some(dns) = &mut self.dns {
            let ev = scripts::ScriptEvent::Added;
            match crate::session::on_io::submit_hook_outcome(
                dns,
                self.config,
                self.seams,
                ev,
                entry,
                current_dir,
            ) {
                Ok(Some(rx)) => self.state.tel.watch_hook(rx),
                Ok(None) => {}
                Err(error) => log::warn!("torrent added hook: {error}"),
            }
        }
        let reply = add_reply(entry, magnet.as_ref(), false);
        if let Some(magnet) = magnet {
            self.state.magnets.insert(hash, magnet);
        }
        if let Some(name) = pending_sync {
            self.state.pending_sync_torrents.insert(name);
        }
        Ok(reply)
    }
}

fn add_reply(
    entry: &TorrentEntry,
    magnet: Option<&MagnetMetainfo>,
    duplicate: bool,
) -> TorrentReply {
    let torrent = &entry.torrent;
    let id = rpc_id(torrent.id);
    let name = entry
        .resume
        .name
        .clone()
        .or_else(|| magnet.map(|m| m.name.clone()).filter(|n| !n.is_empty()))
        .unwrap_or_else(|| torrent.info_hash.to_hex());
    let key = if duplicate {
        "torrent_duplicate"
    } else {
        "torrent_added"
    };
    TorrentReply {
        error: None,
        result: object([(
            key,
            object([
                ("id", id.map_or(Value::Null, Value::from)),
                ("name", Value::from(name)),
                ("hash_string", Value::from(torrent.info_hash.to_hex())),
            ]),
        )]),
        events: id
            .filter(|_| !duplicate)
            .map(EngineEvent::TorrentAdded)
            .into_iter()
            .collect(),
    }
}
