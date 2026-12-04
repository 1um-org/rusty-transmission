#![forbid(unsafe_code)]

use std::path::Path;

use crate::disk::{ConfinedDir, lock::write_state_atomic};
use crate::error::{EngineError, TorrentError};
use crate::session::{scripts, settings};
use crate::torrent::TorrentState;
use crate::torrent::lifecycle::AddTorrentParams;
use crate::torrent::state::TorrentEntry;
use tr_codec::json::Value;
use tr_codec::metainfo::{MagnetMetainfo, TorrentMetainfo};
use tr_codec::{CodecError, InfoHash};

use super::cmd_torrent_add_split::split_v1;
use super::cmd_torrent_set::set_bandwidth;
use super::cmd_torrent_source::{AddRequest, AddSource, FileOptions, labels, number, priority};
use super::{
    EngineEvent, MAX_METAINFO_BYTES, TorrentCommands, TorrentReply, command_error, invalid, object,
    rpc_id,
};

pub(in crate::session) enum AddPlan {
    Duplicate(TorrentReply),
    New(Box<PreparedAdd>),
}

pub(in crate::session) struct PreparedAdd {
    dir: ConfinedDir,
    hash: InfoHash,
    metadata: Option<TorrentMetainfo>,
    magnet: Option<MagnetMetainfo>,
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
}

impl PreparedAdd {
    pub(in crate::session) const fn hash(&self) -> InfoHash {
        self.hash
    }

    pub(in crate::session) fn persist(mut self: Box<Self>) -> Result<Box<Self>, EngineError> {
        let (ext, bytes) = if let Some(magnet) = &self.magnet {
            let uri = magnet
                .to_magnet()
                .ok_or_else(|| invalid("missing magnet info hash"))?;
            ("magnet", uri.into_bytes())
        } else {
            ("torrent", std::mem::take(&mut self.bytes))
        };
        let filename = format!("{}.{ext}", self.hash.to_hex());
        write_state_atomic(&self.dir, &filename, &bytes, false)?;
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
        } = request;
        let (bytes, magnet) = match source {
            AddSource::Metainfo(bytes) => (bytes, None),
            AddSource::Path(_) => return Err(invalid("torrent path was not read")),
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
            return Ok(AddPlan::Duplicate(add_reply(
                entry,
                self.state.magnets.get(&hash),
                true,
            )));
        }
        if self.dns.is_none()
            && self.config.allow_scripts
            && settings::flag(
                &self.config.raw_settings,
                "script_torrent_added_enabled",
                false,
            )
            && self
                .config
                .raw_settings
                .get("script_torrent_added_filename")
                .and_then(Value::as_str)
                .is_some_and(|script| !script.is_empty())
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                crate::session::EngineHandleError::Busy,
            )
            .into());
        }
        let file_opts = FileOptions::parse(
            &args,
            metadata.as_ref().map_or(0, |meta| meta.files.len()),
            true,
        )?;
        let labels = labels(&args)?.unwrap_or_default();
        let peer_limit = number::<u16>(&args, "peer_limit")?;
        let sequential_piece = number::<u32>(&args, "sequential_download_from_piece")?;
        let priority = args
            .get("bandwidth_priority")
            .and_then(Value::as_i64)
            .map(priority)
            .transpose()?;
        let paused = args
            .get("paused")
            .and_then(Value::as_bool)
            .unwrap_or(!settings::flag(
                &self.config.raw_settings,
                "start_added_torrents",
                true,
            ));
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
            sequential_download: args.get("sequential_download").and_then(Value::as_bool),
            sequential_piece,
            priority,
            paused,
        })))
    }

    pub(in crate::session) fn commit_add(
        &mut self,
        add: Box<PreparedAdd>,
    ) -> Result<TorrentReply, EngineError> {
        let PreparedAdd {
            hash,
            metadata,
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
        let trackers = metadata
            .as_ref()
            .map(|meta| meta.announce_list.clone())
            .or_else(|| magnet.as_ref().map(|magnet| magnet.announce_list.clone()))
            .unwrap_or_default();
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
        if let Some(dns) = &mut self.dns
            && let Err(error) = scripts::submit_hook(
                dns,
                self.config,
                self.seams,
                scripts::ScriptEvent::Added,
                entry,
                current_dir,
            )
        {
            log::warn!("torrent added hook: {error}");
        }
        let reply = add_reply(entry, magnet.as_ref(), false);
        if let Some(magnet) = magnet {
            self.state.magnets.insert(hash, magnet);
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
        .or_else(|| {
            magnet
                .map(|magnet| magnet.name.clone())
                .filter(|name| !name.is_empty())
        })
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
