//! Live-allocation estimates for a torrent.

use super::state::{FileStamp, TorrentEntry};
use super::{Torrent, TorrentState};

impl Torrent {
    /// Returns `(metainfo_bytes, buffer_bytes)` estimating live allocations for this torrent.
    pub fn memory_gauges(&self) -> (u64, u64) {
        let metainfo_bytes = self.metainfo.as_ref().map_or(0, |m| {
            let pieces = m.pieces.len().saturating_mul(20);
            let strings = m.name.len() + m.comment.len() + m.creator.len() + m.source.len();
            let files: usize = m
                .files
                .iter()
                .map(|f| std::mem::size_of::<tr_codec::metainfo::TorrentFile>() + f.path.len())
                .sum();
            let trackers: usize = m
                .announce_list
                .entries()
                .iter()
                .map(|a| {
                    std::mem::size_of::<tr_codec::metainfo::AnnounceEntry>()
                        + a.announce.len()
                        + a.scrape.as_ref().map_or(0, String::len)
                })
                .sum();
            let webseeds: usize = m
                .webseeds
                .iter()
                .map(|w| std::mem::size_of::<String>() + w.len())
                .sum();
            let file_map = self.file_pieces.as_ref().map_or(0, |fp| {
                fp.file_count().saturating_mul(
                    std::mem::size_of::<tr_codec::geometry::Span<u64>>()
                        + std::mem::size_of::<tr_codec::geometry::Span<u32>>(),
                )
            });
            u64::try_from(
                pieces
                    .saturating_add(strings)
                    .saturating_add(files)
                    .saturating_add(trackers)
                    .saturating_add(webseeds)
                    .saturating_add(file_map),
            )
            .unwrap_or(u64::MAX)
        });
        let bitsets = self
            .completed_blocks
            .raw_slice()
            .map_or(0, <[u8]>::len)
            .saturating_add(self.checked_pieces.raw_slice().map_or(0, <[u8]>::len));
        let relocate = match &self.state {
            TorrentState::Relocating(j) => {
                let files_mem: usize = j
                    .files
                    .iter()
                    .map(|f| {
                        std::mem::size_of::<crate::disk::MoveFileEntry>()
                            + f.source.as_os_str().len()
                            + f.destination.as_os_str().len()
                    })
                    .sum();
                j.source_root
                    .as_os_str()
                    .len()
                    .saturating_add(j.destination_root.as_os_str().len())
                    .saturating_add(files_mem)
            }
            _ => 0,
        };
        let buffer_bytes = u64::try_from(bitsets.saturating_add(relocate)).unwrap_or(u64::MAX);
        (metainfo_bytes, buffer_bytes)
    }
}

impl TorrentEntry {
    /// Estimated heap bytes held by per-torrent resume state and cached file stamps.
    pub fn resume_memory_bytes(&self) -> u64 {
        let r = &self.resume;
        let strings = r.download_dir.as_ref().map_or(0, String::len)
            + r.incomplete_dir.as_ref().map_or(0, String::len)
            + r.name.as_ref().map_or(0, String::len)
            + r.group.as_ref().map_or(0, String::len)
            + r.labels
                .iter()
                .map(|s| std::mem::size_of::<String>() + s.len())
                .sum::<usize>()
            + r.filenames
                .iter()
                .map(|s| std::mem::size_of::<String>() + s.len())
                .sum::<usize>();
        let vecs = r
            .mtimes
            .capacity()
            .saturating_mul(std::mem::size_of::<i64>())
            .saturating_add(r.dnd.capacity().saturating_mul(std::mem::size_of::<bool>()))
            .saturating_add(
                r.file_priorities
                    .capacity()
                    .saturating_mul(std::mem::size_of::<i8>()),
            )
            .saturating_add(
                r.peers_v4
                    .capacity()
                    .saturating_mul(std::mem::size_of::<tr_codec::resume::ResumePeer4>()),
            )
            .saturating_add(
                r.peers_v6
                    .capacity()
                    .saturating_mul(std::mem::size_of::<tr_codec::resume::ResumePeer6>()),
            )
            .saturating_add(
                self.file_stamps
                    .capacity()
                    .saturating_mul(std::mem::size_of::<Option<FileStamp>>()),
            );
        let bitsets = r
            .pieces
            .as_ref()
            .and_then(tr_codec::bitfield::Bitfield::raw_slice)
            .map_or(0, <[u8]>::len)
            .saturating_add(
                r.blocks
                    .as_ref()
                    .and_then(tr_codec::bitfield::Bitfield::raw_slice)
                    .map_or(0, <[u8]>::len),
            );
        u64::try_from(strings.saturating_add(vecs).saturating_add(bitsets)).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::TorrentError;
    use crate::torrent::TorrentId;
    use tr_codec::InfoHash;
    use tr_codec::metainfo::TorrentMetainfo;
    use tr_codec::metainfo::{AnnounceList, TorrentFile};

    #[test]
    fn memory_gauges_reflect_metainfo_and_bitfield_allocations() -> Result<(), TorrentError> {
        let hash = InfoHash::from_bytes([0x11; 20]);
        let mut torrent = Torrent::from_magnet(TorrentId(1), hash);
        assert_eq!(torrent.memory_gauges(), (0, 0));

        let meta = TorrentMetainfo {
            info_hash: Some(hash),
            name: "sample".into(),
            piece_size: 32_768,
            piece_count: 16,
            pieces: vec![[0x22; 20]; 16],
            total_size: 16 * 32_768,
            files: vec![TorrentFile {
                path: "dir/file.bin".into(),
                length: 16 * 32_768,
                begin_piece: 0,
                end_piece: 16,
                is_pad: false,
            }],
            announce_list: AnnounceList::from_tiers(&[vec![
                "https://tracker.example/announce".into(),
            ]]),
            webseeds: vec!["https://seed.example/file.bin".into()],
            ..TorrentMetainfo::default()
        };
        torrent.apply_metainfo(meta)?;
        let (meta_bytes, buf_bytes) = torrent.memory_gauges();
        assert!(meta_bytes > 16 * 20);
        assert_eq!(buf_bytes, 0);

        // Partial bitfields allocate their backing byte slices.
        torrent.completed_blocks.set(0, true);
        torrent.checked_pieces.set(0, true);
        let (_, partial_buf) = torrent.memory_gauges();
        assert_eq!(
            partial_buf,
            u64::try_from(32usize.div_ceil(8) + 16usize.div_ceil(8)).unwrap_or(0)
        );

        // Converting to has-all frees bitfield buffers.
        torrent.completed_blocks.set_has_all();
        torrent.checked_pieces.set_has_all();
        assert_eq!(torrent.memory_gauges().1, 0);
        Ok(())
    }
}
