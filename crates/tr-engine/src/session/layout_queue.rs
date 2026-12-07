//! Bounded FIFO of torrents waiting for disk layout preparation.

use std::collections::{BTreeSet, VecDeque};

use crate::torrent::TorrentId;

pub(super) struct LayoutQueue {
    pending: VecDeque<TorrentId>,
    in_flight: BTreeSet<TorrentId>,
    max_in_flight: usize,
}

impl LayoutQueue {
    pub(super) fn new(max_in_flight: usize) -> Self {
        Self {
            pending: VecDeque::new(),
            in_flight: BTreeSet::new(),
            max_in_flight: max_in_flight.max(1),
        }
    }

    /// Queues `id` unless it is already pending or in flight.
    pub(super) fn enqueue(&mut self, id: TorrentId) -> bool {
        if self.in_flight.contains(&id) || self.pending.contains(&id) {
            return false;
        }
        self.pending.push_back(id);
        true
    }

    /// Pops the oldest pending id while capacity remains, marking it in flight.
    pub(super) fn pop_ready(&mut self) -> Option<TorrentId> {
        if self.in_flight.len() >= self.max_in_flight {
            return None;
        }
        let id = self.pending.pop_front()?;
        self.in_flight.insert(id);
        Some(id)
    }

    pub(super) fn complete(&mut self, id: TorrentId) {
        self.in_flight.remove(&id);
    }

    pub(super) fn remove(&mut self, id: TorrentId) {
        self.pending.retain(|&queued| queued != id);
        self.in_flight.remove(&id);
    }

    pub(super) fn is_empty(&self) -> bool {
        self.pending.is_empty() && self.in_flight.is_empty()
    }
}

/// True when `layout` already satisfies `spec`, so non-storage changes need not re-resolve disk.
pub(super) fn layout_matches_spec(
    layout: &crate::session::on_io::ReadyLayout,
    spec: &crate::session::on_io::LayoutSpec,
) -> bool {
    let root_ok = layout.root_path == spec.base
        || spec
            .download_dir
            .as_deref()
            .is_some_and(|dl| layout.root_path == dl);
    root_ok
        && layout.preallocation == spec.preallocation
        && layout.file_pieces.file_count() == spec.pieces.file_count()
        && layout.paths.len() == spec.paths.len()
        && layout
            .paths
            .iter()
            .zip(spec.paths.iter().zip(&spec.missing_part))
            .all(|(actual, (expected, &want_part))| {
                actual == expected
                    || (want_part
                        && *actual == crate::torrent::storage_loc::with_part_suffix(expected))
            })
}

/// Pieces with every block downloaded but still unverified (e.g. flushed at shutdown/crash).
pub(super) fn unchecked_complete_pieces(entry: &crate::torrent::state::TorrentEntry) -> Vec<u32> {
    let t = &entry.torrent;
    if !crate::session::timers::accepts_wire(entry)
        || !t.has_metadata()
        || t.completed_blocks.has_none()
        || t.checked_pieces.has_all()
    {
        return Vec::new();
    }
    let mut out = Vec::new();
    for p in 0..t.blocks.piece_count() {
        if t.checked_pieces.test(p as usize) {
            continue;
        }
        let span = t.blocks.block_span_for_piece(p);
        let (begin, end) = (span.begin as usize, span.end as usize);
        if begin < end
            && t.completed_blocks.test(begin)
            && t.completed_blocks.count_range(begin, end) == end - begin
        {
            out.push(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk::prealloc::Preallocation;
    use crate::session::on_io::{LayoutSpec, ReadyLayout};
    use crate::torrent::{Torrent, TorrentState, state::TorrentEntry};
    use std::path::PathBuf;
    use tr_codec::InfoHash;
    use tr_codec::geometry::FilePieceMap;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    #[test]
    fn layout_matches_spec_and_unchecked_complete_detection()
    -> Result<(), Box<dyn std::error::Error>> {
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([3; 20])),
            name: "f".into(),
            piece_size: 32_768,
            piece_count: 2,
            pieces: vec![[1; 20], [2; 20]],
            total_size: 65_536,
            files: vec![TorrentFile {
                path: "f.bin".into(),
                length: 65_536,
                begin_piece: 0,
                end_piece: 2,
                is_pad: false,
            }],
            ..Default::default()
        };
        let mut entry = TorrentEntry::new(
            Torrent::from_metainfo(TorrentId(1), meta)?,
            "/dl".into(),
            None,
            1,
        );
        let pieces = FilePieceMap::from_file_sizes(&entry.torrent.blocks, &[65_536])?;
        let spec = LayoutSpec {
            base: PathBuf::from("/dl"),
            download_dir: None,
            paths: vec![PathBuf::from("f.bin")],
            pieces: pieces.clone(),
            preallocation: Preallocation::Sparse,
            missing_part: vec![true],
        };
        let mut ready = ReadyLayout {
            root_path: PathBuf::from("/dl"),
            file_pieces: pieces,
            paths: vec![PathBuf::from("f.bin.part")],
            preallocation: Preallocation::Sparse,
            any_found: true,
            stamps: vec![None],
        };
        assert!(layout_matches_spec(&ready, &spec));
        ready.paths = vec![PathBuf::from("renamed.bin.part")];
        assert!(!layout_matches_spec(&ready, &spec));

        entry.torrent.state = TorrentState::Running;
        entry.torrent.completed_blocks.set(0, true);
        entry.torrent.completed_blocks.set(1, true);
        entry.torrent.completed_blocks.set(2, true);
        assert_eq!(unchecked_complete_pieces(&entry), vec![0]);
        entry.torrent.checked_pieces.set(0, true);
        assert!(unchecked_complete_pieces(&entry).is_empty());
        Ok(())
    }
}
