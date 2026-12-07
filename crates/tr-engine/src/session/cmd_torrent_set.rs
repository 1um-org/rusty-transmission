#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use tr_codec::bitfield::Bitfield;
use tr_codec::json::Value;

use crate::bandwidth::{BandwidthTree, Priority};
use crate::error::EngineError;
use crate::torrent::state::TorrentEntry;

use super::cmd_torrent_add_split::opt_priority;
use super::cmd_torrent_source::{FileOptions, labels, number};
use super::cmd_torrent_storage::{TorrentDiskCommit, TorrentDiskPlan};
use super::cmd_torrent_trackers::{TrackerEdits, TrackerWrite};
use super::{
    EngineConfig, TorrentCommands, TorrentReply, command_error, parse_ids, rpc_id, select_ids,
};

#[path = "cmd_torrent_set_validate.rs"]
mod validate;

use validate::{LimitEdits, check_piece, defaults, file_count, parse_group};

impl TorrentCommands<'_> {
    pub(in crate::session) fn prepare_tracker_set(
        &mut self,
        mut args: Value,
    ) -> Result<TorrentDiskPlan, EngineError> {
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_not_busy(&ids)?;
        let edits = TrackerEdits::parse(&args)?;
        labels(&args)?;
        opt_priority(&args)?;
        number::<u16>(&args, "peer_limit")?;
        number::<usize>(&args, "queue_position")?;
        let sequential_piece = number::<u32>(&args, "sequential_download_from_piece")?;
        let options = LimitEdits::parse(&args)?;
        parse_group(&self.state.bandwidth, &args)?;
        let mut writes = Vec::new();
        for id in &ids {
            let Some(entry) = self.state.torrents.torrents.get(id) else {
                continue;
            };
            check_piece(entry, sequential_piece)?;
            FileOptions::parse(&args, Some(file_count(entry)), false)?;
            if options != LimitEdits::default() {
                let mut limits = entry.limits(defaults(self.config));
                options.apply(&mut limits)?;
            }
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
            drain_pending: false,
            disconnect: false,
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
        let has_limits = options != LimitEdits::default();
        let mut plans = Vec::with_capacity(selected.len());
        for id in selected {
            let Some(entry) = self.state.torrents.torrents.get(&id) else {
                continue;
            };
            check_piece(entry, sequential_piece)?;
            let files = FileOptions::parse(args, Some(file_count(entry)), false)?;
            let limits = has_limits
                .then(|| {
                    let mut limits = entry.limits(defaults(self.config));
                    options.apply(&mut limits)?;
                    Ok::<_, EngineError>(limits)
                })
                .transpose()?;
            plans.push((id, files, limits));
        }
        let has_wanted = args.get("files_wanted").is_some() || args.get("files_unwanted").is_some();
        let mut changed = BTreeSet::new();
        for (id, files, limits) in plans {
            let Some(entry) = self.state.torrents.torrents.get_mut(&id) else {
                continue;
            };
            let dnd_before =
                (has_wanted && entry.torrent.has_metadata()).then(|| entry.resume.dnd.clone());
            files.apply(entry).map_err(command_error)?;
            if let Some(before) = dnd_before
                && !dnd_equal(&before, &entry.resume.dnd)
                && wanted_pieces_mask_for(entry, &before) != wanted_pieces_mask(entry)
            {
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
            if let Some(limits) = limits {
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
    wanted_pieces_mask_for(entry, &entry.resume.dnd)
}

fn wanted_pieces_mask_for(entry: &TorrentEntry, dnd: &[bool]) -> Bitfield {
    let count = entry.torrent.blocks.piece_count() as usize;
    let mut mask = Bitfield::new(count);
    let Some(map) = &entry.torrent.file_pieces else {
        mask.set_has_all();
        return mask;
    };
    for file in 0..map.file_count() {
        let skipped = dnd.get(file).copied().unwrap_or(false);
        if let Some(span) = map.piece_span_for_file(file).filter(|_| !skipped) {
            mask.set_span(span.begin as usize, span.end as usize, true);
        }
    }
    mask
}

fn dnd_equal(a: &[bool], b: &[bool]) -> bool {
    (0..a.len().max(b.len()))
        .all(|i| a.get(i).copied().unwrap_or(false) == b.get(i).copied().unwrap_or(false))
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

#[cfg(test)]
pub(in crate::session::cmd_torrent) fn test_discovery()
-> Result<crate::session::mediators::DiscoveryMediator, EngineError> {
    let p = crate::seams::PrivacyProfile::UpstreamCompat;
    let binds = crate::net::bind::BindAddresses::parse("127.0.0.1", "", p)?;
    let policy = crate::discovery::DiscoveryPolicy::new(
        p,
        binds,
        crate::discovery::DiscoveryToggles::defaults_for(p),
    );
    Ok(crate::session::mediators::DiscoveryMediator {
        policy,
        dht: None,
        lpd: None,
        portmap: None,
        announcer: Default::default(),
        udp_tracker: Default::default(),
        ip_cache: crate::net::ip_cache::IpCache::new(p, binds),
    })
}
