//! Torrent-side BEP 9 download and durable metainfo installation.

use std::io::ErrorKind;
use std::net::IpAddr;

use tr_codec::metainfo::magnet::{MetadataDownload, is_valid_metadata_size};
use tr_codec::metainfo::{MagnetMetainfo, TorrentMetainfo, parse_torrent};
use tr_codec::wire::MAX_METADATA_SIZE;

pub use tr_codec::metainfo::magnet::get_metadata_piece;

use super::state::TorrentEntry;
use crate::disk::{ConfinedDir, lock::write_state_atomic};
use crate::error::{EngineError, TorrentError};

#[derive(Debug)]
pub struct MagnetDownload {
    magnet: MagnetMetainfo,
    size: usize,
    download: Option<MetadataDownload>,
    armed: bool,
    finished: bool,
    last_progress_ms: u64,
    contributors: Vec<(u64, IpAddr)>,
}

impl MagnetDownload {
    pub fn new(magnet: MagnetMetainfo, metadata_size: usize) -> Result<Self, TorrentError> {
        Self::new_at(magnet, metadata_size, 0)
    }

    pub fn new_at(
        magnet: MagnetMetainfo,
        metadata_size: usize,
        now_ms: u64,
    ) -> Result<Self, TorrentError> {
        if !is_valid_metadata_size(metadata_size) {
            return Err(TorrentError::InvalidMetadata(format!(
                "metadata size {metadata_size} is outside 1..={MAX_METADATA_SIZE}"
            )));
        }
        if magnet.info_hash.is_none() {
            return Err(TorrentError::InvalidMetadata(
                "magnet is missing its v1 info hash".into(),
            ));
        }
        Ok(Self {
            magnet,
            size: metadata_size,
            download: None,
            armed: true,
            finished: false,
            last_progress_ms: now_ms,
            contributors: Vec::new(),
        })
    }

    fn ensure(&mut self) -> Result<&mut MetadataDownload, TorrentError> {
        if !self.armed {
            return Err(inactive());
        }
        if self.download.is_none() {
            self.download = Some(MetadataDownload::new(self.size).map_err(invalid)?);
        }
        self.download.as_mut().ok_or_else(inactive)
    }

    pub fn next_request(&mut self, now_unix: i64) -> Option<usize> {
        self.ensure().ok()?.next_request(now_unix)
    }

    pub fn accept_piece(&mut self, piece: usize, bytes: &[u8]) -> Result<bool, TorrentError> {
        let download = self.ensure()?;
        download.set_metadata_piece(piece, bytes).map_err(invalid)
    }

    pub fn accept_piece_at(
        &mut self,
        piece: usize,
        bytes: &[u8],
        now_ms: u64,
    ) -> Result<bool, TorrentError> {
        let before = self.percent();
        let done = self.accept_piece(piece, bytes)?;
        if self.percent() > before {
            self.last_progress_ms = now_ms;
        }
        Ok(done)
    }

    pub fn is_stalled(&self, now_ms: u64, timeout_ms: u64) -> bool {
        !self.finished
            && !self
                .download
                .as_ref()
                .is_some_and(MetadataDownload::is_complete)
            && now_ms.saturating_sub(self.last_progress_ms) >= timeout_ms
    }

    pub fn note_contributor(&mut self, peer: u64, ip: IpAddr) {
        if !self.contributors.iter().any(|&(p, _)| p == peer) {
            self.contributors.push((peer, ip));
        }
    }

    pub fn contributors(&self) -> &[(u64, IpAddr)] {
        &self.contributors
    }
    /// Estimated heap bytes held by an in-progress metadata download.
    pub fn memory_bytes(&self) -> u64 {
        let buf = if self.download.is_some() {
            self.size
        } else {
            0
        };
        let contrib = self
            .contributors
            .capacity()
            .saturating_mul(std::mem::size_of::<(u64, IpAddr)>());
        u64::try_from(buf.saturating_add(contrib)).unwrap_or(u64::MAX)
    }

    pub fn percent(&self) -> f64 {
        if self.finished {
            1.0
        } else {
            self.download
                .as_ref()
                .map_or(0.0, MetadataDownload::percent)
        }
    }

    pub fn reset(&mut self) -> Result<(), TorrentError> {
        if !is_valid_metadata_size(self.size) {
            return Err(TorrentError::InvalidMetadata(format!(
                "metadata size {} is outside 1..={MAX_METADATA_SIZE}",
                self.size
            )));
        }
        (self.download, self.armed, self.finished) = (None, true, false);
        self.contributors.clear();
        Ok(())
    }

    pub fn abort(&mut self) {
        self.download = None;
        self.armed = false;
        self.finished = false;
        self.contributors.clear();
    }

    pub fn finish(
        &mut self,
        entry: &mut TorrentEntry,
        dir: &ConfinedDir,
    ) -> Result<(), TorrentError> {
        let hash = entry.torrent.info_hash;
        if self.finished && entry.torrent.has_metadata() && Some(hash) == self.magnet.info_hash {
            return Ok(());
        }
        if entry.torrent.has_metadata() || Some(hash) != self.magnet.info_hash {
            return Err(TorrentError::InvalidState(
                "magnet does not match the pending torrent".into(),
            ));
        }
        self.ensure()?;
        let download = self.download.as_ref().ok_or_else(inactive)?;
        if !download.is_complete() {
            return Err(TorrentError::InvalidMetadata(
                "metadata download incomplete".into(),
            ));
        }

        let (bytes, metainfo) = match finalize(download, &self.magnet) {
            Ok(file) => file,
            Err(error) => {
                (self.download, self.armed, self.finished) = (None, true, false);
                return Err(error);
            }
        };
        let hex = hash.to_hex();
        write_state_atomic(dir, &format!("{hex}.torrent"), &bytes, false)?;
        match dir.unlink(format!("{hex}.magnet")) {
            Ok(()) => dir.sync_dir()?,
            Err(EngineError::Io(error)) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let name = metainfo.name.clone();
        entry.torrent.apply_metainfo(metainfo)?;
        entry.resume.name = Some(name);
        entry.flags.mark_dirty(&mut entry.torrent);
        self.download = None;
        self.armed = false;
        self.finished = true;
        self.contributors.clear();
        Ok(())
    }
}

pub fn metadata_piece<'a>(
    torrent_bytes: &'a [u8],
    metainfo: &TorrentMetainfo,
    piece: usize,
) -> Option<&'a [u8]> {
    get_metadata_piece(torrent_bytes, metainfo, piece)
}

fn finalize(
    download: &MetadataDownload,
    magnet: &MagnetMetainfo,
) -> Result<(Vec<u8>, TorrentMetainfo), TorrentError> {
    let hash = magnet.info_hash.ok_or_else(inactive)?;
    if tr_codec::crypto::sha1_digest(download.metadata()) != *hash.as_bytes() {
        return Err(TorrentError::MetadataHashMismatch);
    }
    let (mut torrent, mut parsed) = download.finalize_torrent(&hash, magnet).map_err(invalid)?;
    let start = parsed.info_dict_offset;
    let end = start
        .checked_add(parsed.info_dict_size)
        .ok_or_else(bad_span)?;
    let raw = torrent.get(start..end).ok_or_else(bad_span)?;
    if raw != download.metadata() {
        torrent.splice(start..end, download.metadata().iter().copied());
        parsed = parse_torrent(&torrent).map_err(invalid)?;
    }
    if parsed.info_hash != Some(hash) {
        return Err(TorrentError::InvalidMetadata(
            "installed info hash mismatch".into(),
        ));
    }
    Ok((torrent, parsed))
}

fn invalid(error: tr_codec::CodecError) -> TorrentError {
    TorrentError::InvalidMetadata(error.to_string())
}

fn bad_span() -> TorrentError {
    TorrentError::InvalidMetadata("invalid info dictionary span".into())
}

fn inactive() -> TorrentError {
    TorrentError::InvalidState("metadata download is inactive".into())
}

#[cfg(test)]
mod tests {
    use tr_codec::InfoHash;

    use super::*;

    #[test]
    fn lazy_alloc_and_bad_size_recovery() -> Result<(), TorrentError> {
        let hash = InfoHash::from_bytes([3; 20]);
        let magnet = MagnetMetainfo {
            info_hash: Some(hash),
            ..MagnetMetainfo::default()
        };
        let mut dl = MagnetDownload::new(magnet, MAX_METADATA_SIZE)?;
        assert!(dl.download.is_none());
        assert_eq!(dl.next_request(10), Some(0));
        assert!(dl.download.is_some());
        dl.reset()?;
        assert!(dl.download.is_none() && dl.percent() == 0.0);
        assert_eq!(dl.next_request(20), Some(0));
        dl.size = 0;
        assert!(dl.reset().is_err());
        Ok(())
    }

    #[test]
    fn stall_timer_advances_only_on_new_pieces() -> Result<(), TorrentError> {
        let magnet = MagnetMetainfo {
            info_hash: Some(InfoHash::from_bytes([4; 20])),
            ..MagnetMetainfo::default()
        };
        let mut dl = MagnetDownload::new_at(magnet, 32_768, 100_000)?;
        assert!(!dl.is_stalled(129_999, 30_000));
        assert!(dl.is_stalled(130_000, 30_000));
        assert!(!dl.accept_piece_at(0, &[1; 16_384], 120_000)?);
        assert!(!dl.is_stalled(149_999, 30_000));
        assert!(!dl.accept_piece_at(0, &[1; 16_384], 145_000)?);
        assert!(dl.is_stalled(150_000, 30_000));
        assert!(dl.accept_piece_at(1, &[2; 16_384], 150_000)?);
        assert!(!dl.is_stalled(500_000, 30_000));
        Ok(())
    }
}
