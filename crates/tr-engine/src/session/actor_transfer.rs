//! Disk payload preparation and upload completion.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use bytes::Bytes;

use crate::disk::DiskJobKind;
use crate::disk::cache::{BlockStorage, TorrentDiskIo, TorrentFileLayout};
use crate::disk::open_files::OpenFiles;
use crate::error::EngineError;
use crate::peer::{BlockRequest, PeerConnectionId};
use crate::session::{mediators::WebseedTask, on_peer::PeerControl, scripts, settings};
use crate::torrent::TorrentId;

use super::actor_reload::PieceCheck;
use super::actor_verify::{layout_spec, open_layout};
use super::actor_wire::StagedWrites;
use super::{Completion, SessionActor, accepts_wire};

impl SessionActor {
    pub(super) fn read_upload(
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

    pub(super) fn pump_uploads(&mut self) {
        let mut deferred = Vec::new();
        while !self.work.closing && self.work.pending + 8 < super::WORK_CAPACITY {
            let Some((peer, torrent, request)) = self.work.upload_queue.pop_front() else {
                break;
            };
            if self.network.book.peer_upload_backlog(peer) >= 1024 * 1024 {
                deferred.push((peer, torrent, request));
                continue;
            }
            let Some(entry) = self.inbox.state.torrents.torrents.get(&torrent) else {
                continue;
            };
            let ok = self.network.peers_by_id.get(&peer) == Some(&torrent)
                && self
                    .network
                    .book
                    .get(peer)
                    .is_some_and(|a| a.uploads.contains(&request));
            let Ok(spec) = (if ok { layout_spec(entry) } else { continue }) else {
                continue;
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
                self.work.upload_queue.push_front((peer, torrent, request));
                break;
            }
        }
        self.work.upload_queue.extend(deferred);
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
        let torrents = &self.inbox.state.torrents.torrents;
        if !torrents.get(id).is_some_and(accepts_wire) {
            return self.disconnect(peer);
        }
        let Ok(bytes) = result else {
            return self.disconnect(peer);
        };
        let (options, now) = (self.wire_options(), self.now_utp());
        let state = &mut self.inbox.state;
        let mut control = PeerControl {
            manager: &mut self.network.manager,
            bandwidth: &mut state.bandwidth,
            pool: &mut state.blocks,
        };
        let queued =
            self.network
                .book
                .queue_upload(&mut control, peer, request, &bytes, options, now);
        if queued.is_err() {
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
        if ids.iter().any(|tid| self.work.torrent_jobs.contains(tid)) {
            for (tid, block, data) in writes.0 {
                state
                    .cache
                    .restore_torrent_blocks(tid.0, vec![(block, data)], &mut state.blocks);
            }
            let queue = self.work.pending_pieces.entry(id).or_default();
            for piece in pieces {
                if !queue.contains(&piece) {
                    queue.push(piece);
                }
            }
            return Ok(());
        }
        let layouts: BTreeMap<_, _> = ids
            .iter()
            .filter_map(|&id| {
                state
                    .torrents
                    .torrents
                    .get(&id)
                    .map(|e| Ok((id, layout_spec(e)?)))
            })
            .collect::<Result<_, EngineError>>()?;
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
                    .map(|(b, d)| (id, b, d)),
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
                        .map(|(id, spec)| open_layout(spec, profile).map(|l| (id, l)))
                        .collect::<Result<_, _>>()?;
                    let mut files = OpenFiles::new();
                    let mut store = TorrentDiskIo {
                        open_files: &mut files,
                        resolve: |id| {
                            layouts.get(&TorrentId(id)).map(|l| TorrentFileLayout {
                                root: &l.root,
                                file_pieces: &l.file_pieces,
                                paths: &l.paths,
                                preallocation: l.preallocation,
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
            let (result, writes) = tx
                .await
                .unwrap_or_else(|e| (Err(io::Error::other(e).into()), StagedWrites::default()));
            Completion::WireDisk(Box::new(WireDiskDone {
                ids,
                writes,
                result,
            }))
        })
    }

    pub(super) fn finish_wire_disk(&mut self, done: WireDiskDone) {
        let ids = done.ids;
        for &id in &ids {
            self.work.torrent_jobs.remove(&id);
        }
        let state = &mut self.inbox.state;
        match done.result {
            Ok(pieces) => {
                for (_, _, d) in done.writes.0 {
                    state.blocks.reclaim(d);
                }
                pieces.into_iter().for_each(|p| self.commit_piece(p));
            }
            Err(error) => {
                for (id, b, d) in done.writes.0 {
                    state
                        .cache
                        .restore_torrent_blocks(id.0, vec![(b, d)], &mut state.blocks);
                }
                log::warn!("Peer disk write failed: {error}");
            }
        }
        if !self.work.closing {
            for id in ids {
                if let Some(p) = self.work.pending_pieces.remove(&id) {
                    let _ = self.stage_pieces(id, p, StagedWrites::default());
                }
            }
        }
    }

    pub(super) fn finish_webseed(
        &mut self,
        task: WebseedTask,
        result: Result<Vec<u8>, EngineError>,
    ) {
        let t = (self.wire_options(), self.inbox.seams.clock.now_millis());
        let has = self.network.layouts.contains_key(&task.torrent);
        let net = (&mut self.network.manager, &mut self.inbox.state, has);
        let applied = scripts::apply_webseed_blocks(
            task,
            result,
            &mut self.work.webseeds,
            &mut self.network.book,
            net,
            t,
        );
        if let Some((id, p, w)) = applied {
            let _ = self.stage_pieces(id, p, StagedWrites(w));
            self.touch_view();
        }
    }
}
