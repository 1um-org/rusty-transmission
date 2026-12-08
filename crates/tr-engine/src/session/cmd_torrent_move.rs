#![forbid(unsafe_code)]

use std::io;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use tr_codec::json::Value;

use crate::disk::cache::layout_paths_with_pads;
use crate::disk::prealloc::Preallocation;
use crate::disk::relocate::{RelocateError, RelocateOutcome};
use crate::disk::{MoveJournal, MovePhase};
use crate::error::EngineError;
use crate::session::on_io::{DiskAction, DiskCompletion, MoveCompletion, on_disk_complete};
use crate::session::settings;
use crate::torrent::state::{VerifyState, is_done};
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

pub(in crate::session) type MoveResult = Result<
    (
        RelocateOutcome,
        Vec<(usize, crate::torrent::state::FileStamp)>,
    ),
    RelocateError,
>;

impl TorrentCommands<'_> {
    pub(in crate::session) fn prepare_move(
        &mut self,
        args: &Value,
    ) -> Result<MovePlan, EngineError> {
        self.prepare_move_from(args, None)
    }

    pub(in crate::session) fn prepare_move_from(
        &mut self,
        args: &Value,
        source_override: Option<PathBuf>,
    ) -> Result<MovePlan, EngineError> {
        let target = location(args)?;
        let now = self.seams.clock.now_unix();
        let ids = select_ids(self.state, &parse_ids(args.get("ids")), now);
        self.ensure_not_busy(&ids)?;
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
            let base = |p: &Option<String>| p.as_ref().filter(|s| !s.is_empty()).map(PathBuf::from);
            let (download, incomplete, done, source_root) = match source_override.as_ref() {
                Some(src) => (None, Some(src.clone()), false, src.clone()),
                None => {
                    let dl = base(&entry.resume.download_dir);
                    let inc = base(&entry.resume.incomplete_dir);
                    let done = is_done(entry);
                    let src = match done {
                        true => dl.clone().or_else(|| inc.clone()),
                        false => inc.clone().or_else(|| dl.clone()),
                    }
                    .unwrap_or_else(|| target.into());
                    (dl, inc, done, src)
                }
            };
            let paths = entry.torrent.metainfo.as_ref().map_or_else(Vec::new, |m| {
                layout_paths_with_pads(&m.files, |i, f| {
                    PathBuf::from(file_subpath(entry, i).unwrap_or(&f.path))
                })
            });
            let ticket = MoveTicket {
                id,
                previous: entry.torrent.state.clone(),
                blocks: Vec::new(),
                journal: MoveJournal {
                    info_hash: entry.torrent.info_hash,
                    source_root,
                    destination_root: target.to_owned(),
                    files: Vec::new(),
                    phase: MovePhase::Copying,
                },
            };
            work.push(MoveWork {
                download,
                incomplete,
                is_done: done,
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
        let lifecycle = &mut self.state.torrents;
        for ticket in tickets {
            let Some(entry) = lifecycle.torrents.get_mut(&ticket.id) else {
                continue;
            };
            if !matches!(&entry.torrent.state, TorrentState::Relocating(a) if a == &ticket.journal)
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
        faults: &mut u64,
    ) -> Result<TorrentReply, EngineError> {
        let now = self.seams.clock.now_unix();
        let outcomes = match results {
            Ok(outcomes) => outcomes,
            Err(error) => {
                if matches!(error, EngineError::Io(_)) {
                    *faults = faults.saturating_add(1);
                }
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
            let (result, stamps) = match result {
                Ok((outcome, stamps)) => {
                    for (_, block) in ticket.blocks {
                        self.state.blocks.reclaim(block);
                    }
                    (Ok(outcome), stamps)
                }
                Err(error) => {
                    self.state.cache.restore_torrent_blocks(
                        ticket.id.0,
                        ticket.blocks,
                        &mut self.state.blocks,
                    );
                    (Err(error), Vec::new())
                }
            };
            let was_verifying = ticket.previous == TorrentState::Verifying;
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
                Ok(DiskAction::Relocated(_)) => {
                    if let Some(entry) = self.state.torrents.torrents.get_mut(&ticket.id)
                        && !stamps.is_empty()
                    {
                        crate::torrent::state::apply_file_stamps(entry, &stamps);
                    }
                    if was_verifying
                        && let Err(error) = self.state.torrents.request_verify(ticket.id, now)
                    {
                        log::warn!("resume verify after relocation: {error}");
                    }
                    changed.push(ticket.id);
                }
                Ok(_) => {}
                Err(error) => {
                    *faults = faults.saturating_add(1);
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
        let errno = if let EngineError::Io(e) = &source {
            e.raw_os_error()
        } else {
            None
        };
        RelocateError {
            src: self.journal.source_root.clone(),
            dst: self.journal.destination_root.clone(),
            errno,
            source,
        }
    }
}
