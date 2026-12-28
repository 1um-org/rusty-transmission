//! Serve BEP 9 metadata from a small cache of info dictionaries, behind in-flight and rate limits.

use std::collections::{BTreeMap, VecDeque};

use bytes::Bytes;
use tr_codec::InfoHash;
use tr_codec::wire::ltep::UtMetadata;
use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};

use crate::disk::DiskJobKind;
use crate::error::EngineError;
use crate::peer::PeerConnectionId;
use crate::peer::wire::WireOptions;
use crate::session::actor::{Completion, SessionActor, accepts_wire};
use crate::session::on_io::{MetadataServeDone, can_serve_metadata, read_info_dict};
use crate::torrent::{TorrentId, state::Privacy};

use crate::session::actor::actor_metadata::MetadataDiskDone;

const CACHE_ENTRIES: usize = 8;
const CACHE_BYTES: usize = 8 << 20;
/// Info dictionaries being read at once, and requests waiting for them (all peers, one peer).
const MAX_LOADS: usize = 2;
const MAX_WAITERS: usize = 64;
const MAX_PEER_WAITERS: usize = 8;
/// `(requests per second, burst)`; a request is 16 KiB of output.
const PEER_RATE: (u64, u64) = (32, 64);
const GLOBAL_RATE: (u64, u64) = (128, 256);
const MAX_BUCKETS: usize = 1024;

/// Token bucket in thousandths of a request.
#[derive(Clone, Copy, Default)]
struct Bucket {
    spent_milli: u64,
    at_ms: u64,
}

impl Bucket {
    fn take(mut self, now_ms: u64, (rate, burst): (u64, u64)) -> Option<Self> {
        let refill = now_ms.saturating_sub(self.at_ms).saturating_mul(rate);
        self.at_ms = now_ms;
        self.spent_milli = self.spent_milli.saturating_sub(refill) + 1000;
        (self.spent_milli <= burst * 1000).then_some(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Waiter {
    peer: PeerConnectionId,
    torrent: TorrentId,
    piece: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum Wait {
    /// First request for this torrent: the caller must start the read.
    Load,
    Queued,
    Full,
}

#[derive(Default)]
pub(in crate::session::actor) struct MetadataServe {
    /// Least recently used first.
    cache: VecDeque<(InfoHash, Bytes)>,
    loading: BTreeMap<InfoHash, Vec<Waiter>>,
    peers: BTreeMap<PeerConnectionId, Bucket>,
    global: Bucket,
}

impl MetadataServe {
    fn admit(&mut self, peer: PeerConnectionId, now_ms: u64) -> bool {
        let own = self.peers.get(&peer).copied();
        if own.is_none() && self.peers.len() >= MAX_BUCKETS {
            return false;
        }
        let Some(own) = own.unwrap_or_default().take(now_ms, PEER_RATE) else {
            return false;
        };
        let Some(global) = self.global.take(now_ms, GLOBAL_RATE) else {
            return false;
        };
        self.peers.insert(peer, own);
        self.global = global;
        true
    }

    pub(in crate::session::actor) fn forget_peer(&mut self, peer: PeerConnectionId) {
        self.peers.remove(&peer);
    }

    fn get(&mut self, hash: InfoHash) -> Option<Bytes> {
        let at = self.cache.iter().position(|(h, _)| *h == hash)?;
        let hit = self.cache.remove(at)?;
        let bytes = hit.1.clone();
        self.cache.push_back(hit);
        Some(bytes)
    }

    fn insert(&mut self, hash: InfoHash, bytes: Bytes) {
        self.cache.retain(|(h, _)| *h != hash);
        self.cache.push_back((hash, bytes));
        // The newest entry stays even when it alone exceeds the byte cap.
        while self.cache.len() > 1
            && (self.cache.len() > CACHE_ENTRIES
                || self.cache.iter().map(|(_, b)| b.len()).sum::<usize>() > CACHE_BYTES)
        {
            self.cache.pop_front();
        }
    }

    fn wait(&mut self, hash: InfoHash, waiter: Waiter) -> Wait {
        let all = self.loading.values().flatten();
        let (total, own) = all.fold((0, 0), |(t, o), w| {
            (t + 1, o + usize::from(w.peer == waiter.peer))
        });
        if total >= MAX_WAITERS || own >= MAX_PEER_WAITERS {
            return Wait::Full;
        }
        if let Some(queue) = self.loading.get_mut(&hash) {
            queue.push(waiter);
            Wait::Queued
        } else if self.loading.len() < MAX_LOADS {
            self.loading.insert(hash, vec![waiter]);
            Wait::Load
        } else {
            Wait::Full
        }
    }

    fn finish(&mut self, hash: InfoHash) -> Vec<Waiter> {
        self.loading.remove(&hash).unwrap_or_default()
    }
}

fn piece_of(info: &Bytes, piece: u32) -> Option<Bytes> {
    let start = (piece as usize).checked_mul(METADATA_PIECE_SIZE)?;
    (start < info.len()).then(|| {
        let end = info.len().min(start + METADATA_PIECE_SIZE);
        info.slice(start..end)
    })
}

impl SessionActor {
    pub(in crate::session::actor) fn serve_metadata(
        &mut self,
        peer: PeerConnectionId,
        torrent: TorrentId,
        piece: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let torrents = &self.inbox.state.torrents.torrents;
        let Some(entry) = torrents.get(&torrent).filter(|e| accepts_wire(e)) else {
            return Ok(());
        };
        let hash = entry.torrent.info_hash;
        let info = (entry.privacy() == Privacy::Public)
            .then_some(entry.torrent.metainfo.as_ref())
            .flatten()
            .filter(|m| {
                (1..=MAX_METADATA_SIZE).contains(&m.info_dict_size)
                    && (piece as usize) <= (m.info_dict_size - 1) / METADATA_PIECE_SIZE
            });
        let span = info.map(|m| (m.info_dict_offset, m.info_dict_size));
        let serve = &mut self.peer_work.serve;
        let Some((offset, len)) = span.filter(|_| serve.admit(peer, now)) else {
            return self.reject_metadata(peer, piece, options, now);
        };
        if let Some(cached) = serve.get(hash) {
            return self.send_metadata_piece(peer, &cached, piece, options, now);
        }
        let waiter = Waiter {
            peer,
            torrent,
            piece,
        };
        match serve.wait(hash, waiter) {
            Wait::Queued => Ok(()),
            Wait::Full => self.reject_metadata(peer, piece, options, now),
            Wait::Load => {
                let dir = self.inbox.state.dirs.torrents.try_clone();
                let profile = self.inbox.config.profile;
                let sent = dir.is_ok_and(|dir| {
                    let read = move || read_info_dict(&dir, hash, offset, len, profile);
                    let done = move |res: Result<Result<_, EngineError>, EngineError>| {
                        let bytes = res.and_then(std::convert::identity);
                        let done = MetadataServeDone { hash, bytes };
                        Completion::Metadata(Box::new(MetadataDiskDone::Serve(done)))
                    };
                    self.work.disk(DiskJobKind::Metadata, read, done).is_ok()
                });
                if !sent {
                    self.peer_work.serve.finish(hash);
                    self.reject_metadata(peer, piece, options, now)?;
                }
                Ok(())
            }
        }
    }

    pub(in crate::session::actor) fn finish_serve_metadata(&mut self, done: MetadataServeDone) {
        let info = done
            .bytes
            .inspect_err(|error| log::debug!("Metadata serve read failed: {error}"))
            .ok()
            .flatten();
        if let Some(info) = &info {
            self.peer_work.serve.insert(done.hash, info.clone());
        }
        let (options, now) = (self.wire_options(), self.now_utp());
        for w in self.peer_work.serve.finish(done.hash) {
            let torrents = &self.inbox.state.torrents.torrents;
            if self.network.peers_by_id.get(&w.peer) != Some(&w.torrent)
                || !torrents.get(&w.torrent).is_some_and(can_serve_metadata)
            {
                continue;
            }
            let _ = match &info {
                Some(info) => self.send_metadata_piece(w.peer, info, w.piece, options, now),
                None => self.reject_metadata(w.peer, w.piece, options, now),
            };
        }
    }

    fn send_metadata_piece(
        &mut self,
        peer: PeerConnectionId,
        info: &Bytes,
        piece: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let (Some(data), Ok(total_size)) = (piece_of(info, piece), u32::try_from(info.len()))
        else {
            return self.reject_metadata(peer, piece, options, now);
        };
        let swarm = &mut self.telemetry.swarm;
        swarm.metadata_serves = swarm.metadata_serves.saturating_add(1);
        swarm.metadata_serve_bytes = swarm.metadata_serve_bytes.saturating_add(data.len() as u64);
        let msg = UtMetadata::Data {
            piece,
            total_size: total_size as usize,
            data: &data,
        };
        self.send_metadata_msg(peer, msg, options, now)
    }

    fn reject_metadata(
        &mut self,
        peer: PeerConnectionId,
        piece: u32,
        options: WireOptions,
        now: u64,
    ) -> Result<(), EngineError> {
        let swarm = &mut self.telemetry.swarm;
        swarm.metadata_rejects = swarm.metadata_rejects.saturating_add(1);
        self.send_metadata_msg(peer, UtMetadata::Reject { piece }, options, now)
    }
}

#[cfg(test)]
#[path = "actor_verify_serve_tests.rs"]
mod tests;
