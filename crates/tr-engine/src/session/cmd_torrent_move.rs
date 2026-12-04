#![forbid(unsafe_code)]

use std::io;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use tr_codec::geometry::BlockInfo;
use tr_codec::json::Value;

use crate::disk::cache::BlockStorage;
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{RelocateError, RelocateOutcome};
use crate::disk::{MoveJournal, MovePhase};
use crate::error::EngineError;
use crate::session::on_io::{DiskAction, DiskCompletion, MoveCompletion, on_disk_complete};
use crate::session::settings;
use crate::torrent::state::VerifyState;
use crate::torrent::storage_loc::file_subpath;
use crate::torrent::{TorrentId, TorrentState};

use super::{TorrentCommands, TorrentReply, command_error, invalid, parse_ids, select_ids};

#[path = "cmd_torrent_move_job.rs"]
mod move_job;

pub(in crate::session) use move_job::{CompleteMove, DiskWorker, WireDiskItem, WireDiskJob};
use move_job::{MoveJob, MoveWork};

pub(in crate::session) struct MovePlan {
    pub job: MoveJob,
    pub tickets: Vec<MoveTicket>,
}

#[derive(Clone)]
pub(in crate::session) struct MoveTicket {
    pub(in crate::session) id: TorrentId,
    journal: MoveJournal,
    previous: TorrentState,
    blocks: Vec<(u32, Bytes)>,
}

pub(in crate::session) type MoveResult = Result<RelocateOutcome, RelocateError>;

impl TorrentCommands<'_> {
    pub(in crate::session) fn prepare_move(
        &mut self,
        args: &Value,
    ) -> Result<MovePlan, EngineError> {
        let target = location(args)?;
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_idle(&ids)?;
        let mut work = Vec::new();
        let config_dir = self.state.dirs.config.try_clone()?;
        let preallocation = match settings::number(&self.config.raw_settings, "preallocation", 1) {
            1 => Preallocation::Sparse,
            2 => Preallocation::Full,
            _ => Preallocation::None,
        };
        let rename_partial =
            settings::flag(&self.config.raw_settings, "rename_partial_files", true);
        for id in ids {
            let Some(entry) = self.state.torrents.torrents.get(&id) else {
                continue;
            };
            let previous = entry.torrent.state.clone();
            let base = |path: &Option<String>| {
                path.as_ref()
                    .filter(|path| !path.is_empty())
                    .map(PathBuf::from)
            };
            let download = base(&entry.resume.download_dir);
            let incomplete = base(&entry.resume.incomplete_dir);
            let count = entry
                .torrent
                .metainfo
                .as_ref()
                .map_or(0, |meta| meta.files.len());
            let paths = (0..count)
                .filter_map(|index| file_subpath(entry, index).map(PathBuf::from))
                .collect();
            let ticket = MoveTicket {
                id,
                previous,
                blocks: Vec::new(),
                journal: MoveJournal {
                    info_hash: entry.torrent.info_hash,
                    source_root: incomplete
                        .clone()
                        .or_else(|| download.clone())
                        .unwrap_or_else(|| target.into()),
                    destination_root: target.to_owned(),
                    files: Vec::new(),
                    phase: MovePhase::Copying,
                },
            };
            work.push(MoveWork {
                download,
                incomplete,
                paths,
                pieces: entry.torrent.file_pieces.clone(),
                preallocation,
                rename_partial,
                blocks: Vec::new(),
                ticket,
            });
        }
        let mut tickets = Vec::with_capacity(work.len());
        for item in &mut work {
            item.blocks = self.state.cache.take_torrent_blocks(item.ticket.id.0);
            let mut backup = item.ticket.clone();
            backup.blocks.clone_from(&item.blocks);
            tickets.push(backup);
        }
        Ok(MovePlan {
            job: MoveJob {
                config_dir,
                target: target.to_owned(),
                profile: self.config.profile,
                roots: self.config.roots.clone(),
                work,
            },
            tickets,
        })
    }

    pub(in crate::session) fn mark_move_started(&mut self, tickets: &[MoveTicket]) {
        let now = self.seams.clock.now_unix();
        let lifecycle = &mut self.state.torrents;
        for ticket in tickets {
            let verifying = lifecycle.torrents.get(&ticket.id).is_some_and(|entry| {
                entry.torrent.state == TorrentState::Verifying
                    || entry.flags.verify_state != VerifyState::None
            });
            if verifying && let Err(error) = lifecycle.stop(ticket.id, now, false) {
                log::warn!("stop verify for relocation: {error}");
            }
            let Some(entry) = lifecycle.torrents.get_mut(&ticket.id) else {
                continue;
            };
            if verifying {
                entry.torrent.verify_generation = entry.torrent.verify_generation.saturating_add(1);
            }
            self.state.open_files.close_torrent(ticket.id.0);
            entry.torrent.state = TorrentState::Relocating(ticket.journal.clone());
            entry.torrent.mark_changed(now);
        }
    }

    pub(in crate::session) fn cancel_move(&mut self, tickets: Vec<MoveTicket>) {
        for ticket in tickets {
            self.state.cache.restore_torrent_blocks(
                ticket.id.0,
                ticket.blocks,
                &mut self.state.blocks,
            );
        }
    }

    fn restore_previous_move_states(&mut self, tickets: &[MoveTicket], now: i64) {
        for ticket in tickets {
            let lifecycle = &mut self.state.torrents;
            let Some(entry) = lifecycle.torrents.get_mut(&ticket.id) else {
                continue;
            };
            if !matches!(&entry.torrent.state, TorrentState::Relocating(active) if active == &ticket.journal)
            {
                continue;
            }
            if ticket.previous == TorrentState::Verifying {
                entry.torrent.state = TorrentState::Stopped;
                if let Err(error) = lifecycle.request_verify(ticket.id, now) {
                    log::warn!("resume verify after canceled relocation: {error}");
                }
            } else {
                entry.torrent.state = ticket.previous.clone();
            }
        }
    }

    pub(in crate::session) fn finish_move(
        &mut self,
        tickets: Vec<MoveTicket>,
        results: Result<Vec<MoveResult>, EngineError>,
    ) -> Result<TorrentReply, EngineError> {
        let now = self.seams.clock.now_unix();
        let outcomes = match results {
            Ok(outcomes) => outcomes,
            Err(error) => {
                self.restore_previous_move_states(&tickets, now);
                self.cancel_move(tickets);
                return Err(error);
            }
        };
        let mut outcomes = outcomes.into_iter();
        let mut changed = Vec::new();
        let mut first_error = None;
        for ticket in tickets {
            let result = outcomes.next().unwrap_or_else(|| {
                Err(ticket.error(io::Error::other("missing relocation completion").into()))
            });
            if result.is_ok() {
                for (_, block) in ticket.blocks {
                    self.state.blocks.reclaim(block);
                }
            } else {
                self.state.cache.restore_torrent_blocks(
                    ticket.id.0,
                    ticket.blocks,
                    &mut self.state.blocks,
                );
            }
            let completion = MoveCompletion {
                previous: ticket.previous,
                journal: ticket.journal,
                result,
            };
            match on_disk_complete(
                &mut self.state.torrents,
                &mut self.state.open_files,
                ticket.id,
                DiskCompletion::Relocate(Box::new(completion)),
                now,
            ) {
                Ok(DiskAction::Relocated(_)) => changed.push(ticket.id),
                Ok(_) => {}
                Err(error) => {
                    changed.push(ticket.id);
                    first_error.get_or_insert_with(|| command_error(error));
                }
            }
        }
        Ok(TorrentReply::changed(changed).with_error(first_error))
    }
}

pub(super) fn location(args: &Value) -> Result<&Path, EngineError> {
    args.get("location")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())
        .map(Path::new)
        .ok_or_else(|| invalid("missing location"))
}

impl MoveTicket {
    fn error(&self, source: EngineError) -> RelocateError {
        let errno = match &source {
            EngineError::Io(error) => error.raw_os_error(),
            _ => None,
        };
        RelocateError {
            src: self.journal.source_root.clone(),
            dst: self.journal.destination_root.clone(),
            errno,
            source,
        }
    }
}

pub(super) fn write_coalesced(
    id: u64,
    writes: &[(u32, Bytes)],
    buf: &mut Vec<u8>,
    store: &mut dyn BlockStorage,
) -> Result<(), EngineError> {
    const BLOCK_BYTES: u64 = BlockInfo::BLOCK_SIZE as u64;
    let mut idx = 0;
    while let Some((first_blk, first_data)) = writes.get(idx) {
        buf.clear();
        let (mut next, mut single, mut end) =
            (first_blk.saturating_add(1), Some(first_data), idx + 1);
        if first_data.len() == BLOCK_BYTES as usize {
            while let Some((b, d)) = writes.get(end) {
                let cur = single.map_or(buf.len(), Bytes::len);
                if *b != next || cur + d.len() > 256 * 1024 {
                    break;
                }
                if let Some(first) = single.take() {
                    buf.extend_from_slice(first);
                }
                buf.extend_from_slice(d);
                next = b.saturating_add(1);
                end += 1;
                if d.len() != BLOCK_BYTES as usize {
                    break;
                }
            }
        }
        let slice = single.map_or(buf.as_slice(), |b| b.as_ref());
        store.write_torrent_bytes(id, u64::from(*first_blk) * BLOCK_BYTES, slice)?;
        idx = end;
    }
    Ok(())
}
