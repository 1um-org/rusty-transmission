//! Torrent-side BEP 9 download and durable metainfo installation.

use std::io::ErrorKind;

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
}

impl MagnetDownload {
    pub fn new(magnet: MagnetMetainfo, metadata_size: usize) -> Result<Self, TorrentError> {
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
        // The metadata buffer is allocated on first use, not on a peer's size claim.
        Ok(Self {
            magnet,
            size: metadata_size,
            download: None,
            armed: true,
            finished: false,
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

    /// Re-arms with a different peer-announced size (e.g. after a bad-size hash failure).
    pub fn restart(&mut self, metadata_size: usize) -> Result<(), TorrentError> {
        if !is_valid_metadata_size(metadata_size) {
            return Err(TorrentError::InvalidMetadata(format!(
                "metadata size {metadata_size} is outside 1..={MAX_METADATA_SIZE}"
            )));
        }
        (self.size, self.download, self.armed, self.finished) = (metadata_size, None, true, false);
        Ok(())
    }

    /// Uses the codec's upstream three-second repeat window.
    pub fn next_request(&mut self, now_unix: i64) -> Option<usize> {
        self.ensure().ok()?.next_request(now_unix)
    }

    pub fn accept_piece(&mut self, piece: usize, bytes: &[u8]) -> Result<bool, TorrentError> {
        let download = self.ensure()?;
        download.set_metadata_piece(piece, bytes).map_err(invalid)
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
        self.restart(self.size)
    }

    pub fn abort(&mut self) {
        self.download = None;
        self.armed = false;
        self.finished = false;
    }

    /// Installs metadata only after the new torrent file has been published.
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
                self.reset()?;
                return Err(error);
            }
        };
        let hex = hash.to_hex();
        write_state_atomic(dir, &format!("{hex}.torrent"), &bytes, false)?;
        match dir.unlink(format!("{hex}.magnet")) {
            Ok(()) => {}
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
        Ok(())
    }
}

/// Slices a single BEP 9 metadata piece from persisted `.torrent` bytes.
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
    let (mut torrent, mut parsed) = download.finalize_torrent(&hash, magnet).map_err(invalid)?;
    // The info hash covers the peer's exact bytes, including dictionary key order.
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
        dl.restart(100)?;
        assert!(dl.download.is_none() && dl.percent() == 0.0);
        assert_eq!(dl.next_request(20), Some(0));
        assert!(dl.restart(0).is_err());
        Ok(())
    }
}
