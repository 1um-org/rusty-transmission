use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::InfoHash;
use tr_codec::crypto::sha1_digest;
use tr_codec::metainfo::{MagnetMetainfo, MetadataDownload};
use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};
use tr_engine::PrivacyProfile;
use tr_engine::disk::ConfinedDir;
use tr_engine::torrent::magnet_dl::MagnetDownload;
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::{Torrent, TorrentId};

use super::TestResult;

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        for seq in 0..1024u32 {
            let path = std::env::temp_dir()
                .join(format!("tr-hardening-{}-{nanos}-{seq}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path.canonicalize()?)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(std::io::ErrorKind::AlreadyExists.into())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn magnet(hash: InfoHash) -> MagnetMetainfo {
    MagnetMetainfo {
        info_hash: Some(hash),
        ..MagnetMetainfo::default()
    }
}

/// A minimal single-file info dictionary; `name_len` varies its encoded size.
fn info_dict(name_len: usize) -> Vec<u8> {
    let mut info = format!("d6:lengthi1e4:name{name_len}:").into_bytes();
    info.extend(std::iter::repeat_n(b'a', name_len));
    info.extend_from_slice(b"12:piece lengthi16384e6:pieces20:");
    info.extend_from_slice(&[9; 20]);
    info.push(b'e');
    info
}

#[test]
fn claimed_max_size_does_not_allocate_eagerly() -> TestResult {
    let hash = InfoHash::from_bytes([3; 20]);
    // Peers may claim 32 MiB; 64 concurrent claims would be 2 GiB if allocated up front.
    let mut downloads = Vec::new();
    for _ in 0..64 {
        downloads.push(MagnetDownload::new(magnet(hash), MAX_METADATA_SIZE)?);
    }
    for dl in &downloads {
        assert!(dl.percent() == 0.0);
    }
    let first = downloads.first_mut().ok_or("no downloads")?;
    assert_eq!(first.next_request(100), Some(0));
    assert!(MagnetDownload::new(magnet(hash), MAX_METADATA_SIZE + 1).is_err());
    assert!(MagnetDownload::new(magnet(hash), 0).is_err());
    assert!(MagnetDownload::new(MagnetMetainfo::default(), 1).is_err());
    Ok(())
}

#[test]
fn hash_mismatch_resets_size_so_valid_metadata_of_another_size_succeeds() -> TestResult {
    let valid = info_dict(40);
    assert!(valid.len() < METADATA_PIECE_SIZE);
    let hash = InfoHash::from_bytes(sha1_digest(&valid));
    let tmp = TempDir::new()?;
    let dir = ConfinedDir::open_root(&tmp.0, PrivacyProfile::UpstreamCompat)?;
    let tor = Torrent::from_magnet(TorrentId(7), hash);
    let mut entry = TorrentEntry::new(tor, String::new(), None, 0);

    // A hostile peer claims a bogus size and feeds data that cannot hash to `hash`.
    let bogus = METADATA_PIECE_SIZE + 100;
    let mut dl = MagnetDownload::new(magnet(hash), bogus)?;
    assert!(!dl.accept_piece(0, &vec![0xAA; METADATA_PIECE_SIZE])?);
    assert!(dl.accept_piece(1, &[0xBB; 100])?);
    assert!(dl.finish(&mut entry, &dir).is_err());
    assert!(!entry.torrent.has_metadata());

    // Failed finish resets the download state; another peer's honest size succeeds.
    assert_eq!(dl.percent(), 0.0);
    dl.reset()?;
    assert_eq!(dl.next_request(1_000), Some(0));
    let mut dl = MagnetDownload::new(magnet(hash), valid.len())?;
    assert_eq!(dl.next_request(1_000), Some(0));
    assert!(dl.accept_piece(0, &valid)?);
    dl.finish(&mut entry, &dir)?;
    assert!(entry.torrent.has_metadata());
    assert!((dl.percent() - 1.0).abs() < f64::EPSILON);
    let file = tmp.0.join(format!("{}.torrent", hash.to_hex()));
    assert!(fs::metadata(file)?.len() > 0);
    // An invalid size is refused, and resetting `dl` does not affect the installed torrent.
    assert!(MagnetDownload::new(magnet(hash), 0).is_err());
    dl.reset()?;
    assert_eq!(dl.percent(), 0.0);
    assert_eq!(dl.next_request(1_000), Some(0));
    assert!(dl.finish(&mut entry, &dir).is_err());
    assert!(entry.torrent.has_metadata());
    Ok(())
}

#[test]
fn metadata_download_grows_lazily_in_piece_sized_chunks() -> TestResult {
    let mut dl = MetadataDownload::new(MAX_METADATA_SIZE)?;
    assert!(dl.metadata().is_empty());
    let last = dl.piece_count() - 1;
    let last_len = dl.piece_length(last).ok_or("no last piece")?;
    assert!(!dl.set_metadata_piece(last, &vec![1; last_len])?);
    assert!(dl.metadata().is_empty());
    assert!(dl.percent() > 0.0 && dl.percent() < 1.0);
    for piece in 0..last {
        let len = dl.piece_length(piece).ok_or("no piece")?;
        assert_eq!(len, METADATA_PIECE_SIZE);
        let done = dl.set_metadata_piece(piece, &vec![2; len])?;
        assert_eq!(done, piece + 1 == last);
        if !done {
            assert!(dl.metadata().is_empty());
        }
    }
    assert!(dl.is_complete());
    assert_eq!(dl.metadata().len(), MAX_METADATA_SIZE);
    Ok(())
}
