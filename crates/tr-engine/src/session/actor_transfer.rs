//! Disk payload preparation and upload completion.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use bytes::Bytes;

use crate::disk::DiskJobKind;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::on_io::{on_piece_failed, run_done_hook};
use crate::session::on_peer::PeerControl;
use crate::session::settings;
use crate::torrent::TorrentId;
use crate::torrent::state::is_complete;
use crate::torrent::verify::apply_piece_result;

use super::actor_peer::torrent_changed;
use super::actor_verify::{PieceCheck, layout_spec, open_layout};
use super::actor_wire::StagedWrites;
use super::{Completion, SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn read_upload(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        request: BlockRequest,
    ) {
        let state = &self.inbox.state;
        let Some(entry) = state.torrents.torrents.get(&torrent) else {
            return;
        };
        let Ok(spec) = layout_spec(entry) else {
            return;
        };
        let profile = self.inbox.config.profile;
        let offset = entry
            .torrent
            .blocks
            .byte_span_for_piece(request.piece)
            .begin
            + u64::from(request.offset);
        let submitted = self.work.disk(
            DiskJobKind::Read,
            move || -> Result<Bytes, EngineError> {
                let layout = open_layout(spec, profile)?;
                let mut files = OpenFiles::new();
                let mut store = TorrentDiskIo {
                    open_files: &mut files,
                    resolve: |_| {
                        Some(TorrentFileLayout {
                            root: &layout.root,
                            file_pieces: &layout.file_pieces,
                            paths: &layout.paths,
                            preallocation: layout.preallocation,
                            profile,
                        })
                    },
                };
                let mut buf = vec![0; request.length as usize];
                store.read_torrent_bytes(torrent.0, offset, &mut buf)?;
                Ok(Bytes::from(buf))
            },
            move |result| {
                Completion::Upload(peer, request, result.and_then(std::convert::identity))
            },
        );
        if submitted.is_err() {
            self.disconnect(peer);
        }
    }

    pub(super) fn finish_upload(
        &mut self,
        peer: PeerConnectionId,
        request: BlockRequest,
        result: Result<Bytes, EngineError>,
    ) {
        let Some(id) = self.network.peers_by_id.get(&peer) else {
            return;
        };
        if !self
            .inbox
            .state
            .torrents
            .torrents
            .get(id)
            .is_some_and(accepts_wire)
        {
            self.disconnect(peer);
            return;
        }
        let Ok(bytes) = result else {
            self.disconnect(peer);
            return;
        };
        let options = self.wire_options();
        let now = self.now_utp();
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        if self
            .network
            .book
            .queue_upload(&mut control, peer, request, &bytes, options, now)
            .is_err()
        {
            self.disconnect(peer);
        }
        self.prune_utp_orphans();
    }
}

pub(super) const BLOCK_BYTES: u64 = tr_codec::geometry::BlockInfo::BLOCK_SIZE as u64;

pub(super) struct WireDiskDone {
    ids: BTreeSet<TorrentId>,
    writes: StagedWrites,
    result: Result<Vec<super::actor_verify::CheckedPiece>, EngineError>,
}

impl SessionActor {
    pub(super) fn stage_pieces(
        &mut self,
        id: TorrentId,
        pieces: Vec<u32>,
        mut writes: StagedWrites,
    ) -> Result<(), EngineError> {
        if pieces.is_empty() && writes.0.is_empty() {
            return Ok(());
        }
        let state = &mut self.inbox.state;
        let copied: usize = writes.0.iter().map(|(_, _, data)| data.len()).sum();
        if copied != 0 {
            state.blocks.reserve_bytes(copied)?;
        }
        let ids: BTreeSet<_> = writes.0.iter().map(|&(id, _, _)| id).chain([id]).collect();
        let mut layouts = BTreeMap::new();
        for &id in &ids {
            if let Some(entry) = state.torrents.torrents.get(&id) {
                layouts.insert(id, layout_spec(entry)?);
            }
        }
        let raw = &self.inbox.config.raw_settings;
        let mut check = None;
        if !pieces.is_empty()
            && let Some(entry) = state.torrents.torrents.get(&id)
        {
            check = Some(PieceCheck::new(
                entry,
                pieces,
                settings::flag(raw, "rename_partial_files", true),
            )?);
            writes.0.extend(
                state
                    .cache
                    .take_torrent_blocks(id.0)
                    .into_iter()
                    .map(|(block, data)| (id, block, data)),
            );
        }
        let profile = self.inbox.config.profile;
        let tx = self
            .work
            .disk
            .try_submit(DiskJobKind::DurableWrite, move || {
                let result = (|| {
                    let layouts: BTreeMap<_, _> = layouts
                        .into_iter()
                        .map(|(id, spec)| open_layout(spec, profile).map(|layout| (id, layout)))
                        .collect::<Result<_, _>>()?;
                    let mut files = OpenFiles::new();
                    let mut store = TorrentDiskIo {
                        open_files: &mut files,
                        resolve: |id| {
                            layouts.get(&TorrentId(id)).map(|layout| TorrentFileLayout {
                                root: &layout.root,
                                file_pieces: &layout.file_pieces,
                                paths: &layout.paths,
                                preallocation: layout.preallocation,
                                profile,
                            })
                        },
                    };
                    for (id, block, data) in &writes.0 {
                        store.write_torrent_bytes(id.0, u64::from(*block) * BLOCK_BYTES, data)?;
                    }
                    let Some(check) = check else {
                        return Ok(Vec::new());
                    };
                    let layout = layouts
                        .get(&id)
                        .ok_or_else(|| io::Error::other("torrent layout missing"))?;
                    check.run(id, layout, profile, &mut store)
                })();
                (result, writes)
            })
            .map_err(super::busy)?;
        self.work.torrent_jobs.extend(&ids);
        self.work.spawn(async move {
            let (result, writes) = tx.await.unwrap_or_else(|error| {
                (Err(io::Error::other(error).into()), StagedWrites::default())
            });
            Completion::WireDisk(Box::new(WireDiskDone {
                ids,
                writes,
                result,
            }))
        })
    }

    pub(super) fn finish_wire_disk(&mut self, done: WireDiskDone) {
        for id in done.ids {
            self.work.torrent_jobs.remove(&id);
        }
        let state = &mut self.inbox.state;
        match done.result {
            Ok(pieces) => {
                for (_, _, data) in done.writes.0 {
                    state.blocks.reclaim(data);
                }
                for piece in pieces {
                    self.commit_piece(piece);
                }
            }
            Err(error) => {
                for (id, block, data) in done.writes.0 {
                    state.cache.restore_torrent_blocks(
                        id.0,
                        vec![(block, data)],
                        &mut state.blocks,
                    );
                }
                log::warn!("Peer disk write failed: {error}");
            }
        }
    }

    fn commit_piece(&mut self, checked: super::actor_verify::CheckedPiece) {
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
