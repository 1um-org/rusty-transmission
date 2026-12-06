#![forbid(unsafe_code)]

use tr_codec::json::Value;
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo, TorrentMetainfo, parse_torrent};

use crate::disk::{ConfinedDir, DiskJobKind};
use crate::error::EngineError;
use crate::session::settings;
use crate::spawner::DiskPool;

use super::cmd_torrent_add::PreparedAdd;
use super::invalid;

/// Parse metainfo; v2-only torrents (no v1 pieces) degrade to a magnet link.
pub(super) fn split_v1(
    magnet: Option<MagnetMetainfo>,
    bytes: &[u8],
) -> Result<(Option<TorrentMetainfo>, Option<MagnetMetainfo>), EngineError> {
    if magnet.is_some() {
        return Ok((None, magnet));
    }
    let meta = parse_torrent(bytes)?;
    if meta.has_v1_metadata() {
        return Ok((Some(meta), None));
    }
    let magnet = MagnetMetainfo {
        info_hash: meta.info_hash,
        info_hash_v2: meta.info_hash_v2,
        name: meta.name,
        announce_list: meta.announce_list,
        webseeds: meta.webseeds,
    };
    Ok((None, Some(magnet)))
}

pub(super) fn opt_priority(args: &Value) -> Result<Option<i8>, EngineError> {
    args.get("bandwidth_priority")
        .map(|value| {
            value
                .as_i64()
                .and_then(|v| i8::try_from(v).ok())
                .filter(|v| (-1..=1).contains(v))
                .ok_or_else(|| invalid("invalid bandwidth_priority"))
        })
        .transpose()
}

pub(super) fn opt_flag(args: &Value, raw: &Value, key: &str) -> Option<bool> {
    args.get(key)
        .and_then(Value::as_bool)
        .or_else(|| raw.get(key).and_then(Value::as_bool))
}

pub(super) fn merge_trackers(
    raw: &Value,
    meta: Option<&mut TorrentMetainfo>,
    magnet: Option<&mut MagnetMetainfo>,
) -> AnnounceList {
    if let Some(meta) = meta {
        settings::merge_default_trackers(raw, &mut meta.announce_list, meta.is_private);
        meta.announce_list.clone()
    } else if let Some(magnet) = magnet {
        settings::merge_default_trackers(raw, &mut magnet.announce_list, false);
        magnet.announce_list.clone()
    } else {
        AnnounceList::default()
    }
}

impl PreparedAdd {
    pub(super) fn stored_name(&self) -> String {
        let ext = if self.magnet.is_some() {
            "magnet"
        } else {
            "torrent"
        };
        format!("{}.{ext}", self.hash.to_hex())
    }

    pub(in crate::session) fn rollback_target(&self) -> Option<(ConfinedDir, String)> {
        Some((self.dir.try_clone().ok()?, self.stored_name()))
    }

    pub(in crate::session) fn rollback_unlink(
        disk: &mut DiskPool,
        target: Option<(ConfinedDir, String)>,
    ) {
        if let Some((dir, name)) = target {
            let _ = disk.try_submit(DiskJobKind::DurableWrite, move || {
                let _ = dir.unlink(&name);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seams::PrivacyProfile;
    use tr_codec::metainfo::{MakemetaInput, makemeta};

    #[test]
    fn write_state_nosync_persists_valid_torrent_and_reloads()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-add-persist-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&root)?;
        let res = (|| -> Result<(), Box<dyn std::error::Error>> {
            let dir = ConfinedDir::open_root(&root, PrivacyProfile::UpstreamCompat)?;
            let bytes = makemeta(&MakemetaInput {
                name: "sample",
                files: &[("sample", 16_384)],
                piece_size: 16_384,
                piece_hashes: &[[7u8; 20]],
                ..MakemetaInput::default()
            })?;
            let meta = parse_torrent(&bytes)?;
            let hash = meta.info_hash.ok_or("missing hash")?;
            let name = format!("{}.torrent", hash.to_hex());
            crate::disk::lock::write_state_nosync(&dir, &name, &bytes)?;
            let missing = "0000000000000000000000000000000000000000.torrent".to_owned();
            let report = crate::disk::lock::sync_files_and_dir(&dir, &[name.clone(), missing]);
            assert!(report.error.is_none() && report.failed.is_empty() && !report.dir_failed);
            let reread = std::fs::read(root.join(&name))?;
            assert_eq!(reread, bytes);
            assert_eq!(parse_torrent(&reread)?.info_hash, Some(hash));
            assert!(!root.join(format!("{name}.tmp")).exists());
            let bad = crate::disk::lock::sync_files_and_dir(&dir, &["../escape".into()]);
            assert_eq!(bad.failed, vec!["../escape".to_owned()]);
            assert!(!bad.dir_failed && bad.error.is_some());
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&root);
        res
    }

    #[test]
    fn sync_files_and_dir_partial_failure_does_not_block_valid_files_or_dir_sync()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-sync-partial-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&root)?;
        let res = (|| -> Result<(), Box<dyn std::error::Error>> {
            let dir = ConfinedDir::open_root(&root, PrivacyProfile::UpstreamCompat)?;
            let (good_a, good_b) = ("aaaa.torrent".to_owned(), "bbbb.torrent".to_owned());
            let (bad_link, missing) = ("link.torrent".to_owned(), "gone.torrent".to_owned());
            let escape = "../escape.torrent".to_owned();
            crate::disk::lock::write_state_nosync(&dir, &good_a, b"a")?;
            crate::disk::lock::write_state_nosync(&dir, &good_b, b"b")?;
            std::os::unix::fs::symlink(&good_a, root.join(&bad_link))?;

            let batch = [
                bad_link.clone(),
                good_a.clone(),
                escape.clone(),
                good_b.clone(),
                missing.clone(),
            ];
            let report = crate::disk::lock::sync_files_and_dir(&dir, &batch);
            assert_eq!(report.failed, vec![bad_link.clone(), escape]);
            assert!(!report.dir_failed);
            assert!(report.error.is_some());

            // Required single-file sync rejects missing files and symlinks, succeeds on regular files.
            assert!(crate::disk::lock::sync_file_and_dir(&dir, &good_a).is_ok());
            assert!(crate::disk::lock::sync_file_and_dir(&dir, &missing).is_err());
            assert!(crate::disk::lock::sync_file_and_dir(&dir, &bad_link).is_err());
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&root);
        res
    }
}
