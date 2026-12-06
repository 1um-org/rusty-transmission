#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use tr_codec::bitfield::Bitfield;
use tr_codec::json::Value;

use crate::bandwidth::{BandwidthTree, Priority};
use crate::error::EngineError;
use crate::session::settings;
use crate::torrent::limits::{LimitMode, SessionLimitValues, TorrentLimits};
use crate::torrent::state::TorrentEntry;

use super::cmd_torrent_add_split::opt_priority;
use super::cmd_torrent_source::{FileOptions, labels, number};
use super::cmd_torrent_storage::{TorrentDiskCommit, TorrentDiskPlan};
use super::cmd_torrent_trackers::{TrackerEdits, TrackerWrite};
use super::{
    EngineConfig, TorrentCommands, TorrentReply, command_error, invalid, parse_ids, rpc_id,
    select_ids,
};

impl TorrentCommands<'_> {
    pub(in crate::session) fn prepare_tracker_set(
        &mut self,
        mut args: Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_idle(&ids)?;
        let edits = TrackerEdits::parse(&args)?;
        labels(&args)?;
        opt_priority(&args)?;
        number::<u16>(&args, "peer_limit")?;
        number::<usize>(&args, "queue_position")?;
        let sequential_piece = number::<u32>(&args, "sequential_download_from_piece")?;
        LimitEdits::parse(&args)?;
        parse_group(&self.state.bandwidth, &args)?;
        let mut writes = Vec::new();
        for id in &ids {
            let Some(entry) = self.state.torrents.torrents.get(id) else {
                continue;
            };
            check_piece(entry, sequential_piece)?;
            FileOptions::parse(&args, Some(file_count(entry)), false)?;
            if let Some(write) = TrackerWrite::prepare(
                &edits,
                entry,
                self.state.magnets.get(&entry.torrent.info_hash),
            )? {
                writes.push(write);
            }
        }
        if let Some(map) = args.as_object_mut() {
            map.insert(
                "ids".into(),
                Value::from(ids.iter().copied().filter_map(rpc_id).collect::<Vec<_>>()),
            );
        }
        let dir = self.state.dirs.torrents.try_clone()?;
        let profile = self.config.profile;
        let job = Box::new(move || -> TorrentDiskCommit {
            let changes: Vec<_> = writes
                .into_iter()
                .map(|write| write.persist(&dir, profile))
                .collect();
            Box::new(move |commands| {
                let mut first_error = None;
                for change in changes {
                    match change {
                        Ok(change) => {
                            change.apply(commands);
                        }
                        Err(error) => {
                            first_error.get_or_insert(error);
                        }
                    }
                }
                // Non-tracker fields still apply to every selected torrent; a tracker
                // persistence failure is reported alongside instead of dropping them.
                Ok(commands.set(&args)?.with_error(first_error))
            })
        });
        Ok(TorrentDiskPlan {
            ids,
            job,
            cancel: None,
            stopping: Vec::new(),
        })
    }

    pub(in crate::session) fn set(&mut self, args: &Value) -> Result<TorrentReply, EngineError> {
        let now = self.seams.clock.now_unix();
        let selected = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_not_relocating(&selected)?;
        let labels = labels(args)?;
        let band = opt_priority(args)?;
        let peer_limit = number::<u16>(args, "peer_limit")?;
        let position = number::<usize>(args, "queue_position")?;
        let sequential_piece = number::<u32>(args, "sequential_download_from_piece")?;
        let options = LimitEdits::parse(args)?;
        let group = parse_group(&self.state.bandwidth, args)?;
        let mut changed = BTreeSet::new();
        for id in selected {
            let Some(entry) = self.state.torrents.torrents.get_mut(&id) else {
                continue;
            };
            check_piece(entry, sequential_piece)?;
            let files = FileOptions::parse(args, Some(file_count(entry)), false)?;
            let before = wanted_pieces_mask(entry);
            files.apply(entry).map_err(command_error)?;
            if wanted_pieces_mask(entry) != before {
                // DND changed: persist it. The `TorrentChanged` event emitted below is the hook
                // the H2 Gate uses to run `sync_peer_dnd` (interest/requests follow the mask).
                entry.flags.bump_dnd();
                entry.flags.mark_dirty(&mut entry.torrent);
            }
            let resume = &mut entry.resume;
            if let Some(group) = group {
                resume.group = (!group.is_empty()).then(|| group.to_owned());
            }
            if let Some(labels) = &labels {
                resume.labels.clone_from(labels);
            }
            if band.is_some() {
                resume.bandwidth_priority = band;
            }
            if peer_limit.is_some() {
                resume.max_peers = peer_limit;
            }
            if let Some(sequential) = args.get("sequential_download").and_then(Value::as_bool) {
                resume.sequential_download = Some(sequential);
            }
            if sequential_piece.is_some() {
                resume.sequential_download_from_piece = sequential_piece;
            }
            if options != LimitEdits::default() {
                let mut limits = entry.limits(defaults(self.config));
                options.apply(&mut limits)?;
                entry.update_limits(limits);
            }
            entry.mark_edited(now);
            set_bandwidth(&mut self.state.bandwidth, entry, self.config);
            changed.insert(id);
            if let Some(position) = position {
                changed.extend(self.state.torrents.queue.set_pos(id, position));
            }
        }
        Ok(TorrentReply::changed(changed.into_iter().collect()))
    }
}

/// Pieces that overlap at least one wanted file; every piece is wanted without a file map.
pub(in crate::session) fn wanted_pieces_mask(entry: &TorrentEntry) -> Bitfield {
    let count = entry.torrent.blocks.piece_count() as usize;
    let mut mask = Bitfield::new(count);
    let Some(map) = &entry.torrent.file_pieces else {
        mask.set_has_all();
        return mask;
    };
    for file in 0..map.file_count() {
        let dnd = entry.resume.dnd.get(file).copied().unwrap_or(false);
        if let Some(span) = map.piece_span_for_file(file).filter(|_| !dnd) {
            mask.set_span(span.begin as usize, span.end as usize, true);
        }
    }
    mask
}

fn parse_group<'a>(bw: &BandwidthTree, args: &'a Value) -> Result<Option<&'a str>, EngineError> {
    let Some(raw) = args.get("group").and_then(Value::as_str) else {
        return Ok(None);
    };
    bw.check_group_assignment(raw)
        .map_err(|e| invalid(e.to_string()))?;
    Ok(Some(raw.trim()))
}

fn file_count(entry: &TorrentEntry) -> usize {
    entry.torrent.metainfo.as_ref().map_or(0, |m| m.files.len())
}

fn check_piece(entry: &TorrentEntry, piece: Option<u32>) -> Result<(), EngineError> {
    if piece.is_some_and(|piece| piece >= entry.torrent.blocks.piece_count()) {
        return Err(invalid(
            "sequential download start is outside the torrent piece range",
        ));
    }
    Ok(())
}

pub(in crate::session) fn set_bandwidth(
    tree: &mut BandwidthTree,
    entry: &TorrentEntry,
    config: &EngineConfig,
) {
    let key = entry.torrent.id.into();
    tree.put_torrent(
        key,
        entry
            .limits(defaults(config))
            .bandwidth(entry.resume.group.clone()),
    );
    let priority = match entry.resume.bandwidth_priority {
        Some(-1) => Priority::Low,
        Some(1) => Priority::High,
        _ => Priority::Normal,
    };
    tree.set_torrent_priority(key, priority);
}

fn defaults(config: &EngineConfig) -> SessionLimitValues {
    let raw = &config.raw_settings;
    SessionLimitValues {
        download_bps: settings::number(raw, "speed_limit_down", 100).saturating_mul(1000),
        upload_bps: settings::number(raw, "speed_limit_up", 100).saturating_mul(1000),
        seed_ratio: raw
            .get("ratio_limit")
            .and_then(Value::as_f64)
            .unwrap_or(2.0),
        seed_idle_minutes: u16::try_from(settings::number(raw, "idle_seeding_limit", 30))
            .unwrap_or(u16::MAX),
    }
}

#[derive(Default, PartialEq)]
struct LimitEdits {
    download: Option<u64>,
    upload: Option<u64>,
    download_limited: Option<bool>,
    upload_limited: Option<bool>,
    honors_session: Option<bool>,
    idle: Option<u16>,
    idle_mode: Option<LimitMode>,
    ratio: Option<f64>,
    ratio_mode: Option<LimitMode>,
}

impl LimitEdits {
    fn parse(args: &Value) -> Result<Self, EngineError> {
        let flag = |key| args.get(key).and_then(Value::as_bool);
        let ratio = args.get("seed_ratio_limit").and_then(Value::as_f64);
        if ratio.is_some_and(|value| !value.is_finite() || value < 0.0) {
            return Err(invalid("invalid seed_ratio_limit"));
        }
        Ok(Self {
            download: number::<u64>(args, "download_limit")?,
            upload: number::<u64>(args, "upload_limit")?,
            download_limited: flag("download_limited"),
            upload_limited: flag("upload_limited"),
            honors_session: flag("honors_session_limits"),
            idle: number(args, "seed_idle_limit")?,
            idle_mode: limit_mode(args, "seed_idle_mode")?,
            ratio,
            ratio_mode: limit_mode(args, "seed_ratio_mode")?,
        })
    }

    fn apply(&self, limits: &mut TorrentLimits) -> Result<(), EngineError> {
        for (limit, speed, enabled) in [
            (&mut limits.download, self.download, self.download_limited),
            (&mut limits.upload, self.upload, self.upload_limited),
        ] {
            if let Some(speed) = speed {
                limit.desired_bps = speed.saturating_mul(1000);
            }
            if let Some(enabled) = enabled {
                limit.enabled = enabled;
            }
        }
        if let Some(honors) = self.honors_session {
            limits.set_honors_session_limits(honors);
        }
        if let Some(idle) = self.idle {
            limits.idle_minutes = idle;
        }
        if let Some(mode) = self.idle_mode {
            limits.idle_mode = mode;
        }
        if let Some(ratio) = self.ratio {
            limits.set_seed_ratio(ratio).map_err(command_error)?;
        }
        if let Some(mode) = self.ratio_mode {
            limits.ratio_mode = mode;
        }
        Ok(())
    }
}

fn limit_mode(args: &Value, key: &str) -> Result<Option<LimitMode>, EngineError> {
    number::<u8>(args, key)?
        .map(|mode| match mode {
            0 => Ok(LimitMode::Global),
            1 => Ok(LimitMode::Single),
            2 => Ok(LimitMode::Unlimited),
            _ => Err(invalid(format!("invalid {key}"))),
        })
        .transpose()
}
