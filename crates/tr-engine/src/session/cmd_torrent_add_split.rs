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
    magnet: Option<&MagnetMetainfo>,
) -> AnnounceList {
    if let Some(meta) = meta {
        settings::merge_default_trackers(raw, &mut meta.announce_list, meta.is_private);
        meta.announce_list.clone()
    } else if let Some(magnet) = magnet {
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

    #[test]
    fn merge_trackers_skips_default_trackers_for_magnets_and_private_torrents()
    -> Result<(), Box<dyn std::error::Error>> {
        let raw =
            tr_codec::json::parse(br#"{"default_trackers":"https://public.example/announce"}"#)?;
        let mut mag = MagnetMetainfo {
            info_hash: Some(tr_codec::InfoHash::from_bytes([1u8; 20])),
            ..MagnetMetainfo::default()
        };
        mag.announce_list.add("https://orig.example/announce", 0);
        let merged = merge_trackers(&raw, None, Some(&mag));
        assert_eq!(merged.entries().len(), 1);
        assert_eq!(mag.announce_list.entries().len(), 1);

        let mut priv_meta = TorrentMetainfo {
            is_private: true,
            ..TorrentMetainfo::default()
        };
        let priv_merged = merge_trackers(&raw, Some(&mut priv_meta), None);
        assert!(priv_merged.is_empty());

        let mut pub_meta = TorrentMetainfo::default();
        let pub_merged = merge_trackers(&raw, Some(&mut pub_meta), None);
        assert_eq!(pub_merged.entries().len(), 1);
        Ok(())
    }

    #[test]
    fn f09_f10_f13_f02_paused_legacy_journal_and_magnet_boot()
    -> Result<(), Box<dyn std::error::Error>> {
        use std::fs;
        use tr_codec::resume::{ResumeData, encode, legacy_resume_filename};
        use tr_codec::{InfoHash, Style, crypto::sha1_digest};
        let ns = std::time::UNIX_EPOCH.elapsed()?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-boot-misc-{}-{ns}", std::process::id()));
        let (tdir, rdir, dl) = (
            root.join("cfg/torrents"),
            root.join("cfg/resume"),
            root.join("dl"),
        );
        for d in [&tdir, &rdir, &dl] {
            fs::create_dir_all(d)?;
        }
        let mk =
            |name: &str, seed: u8| -> Result<(Vec<u8>, InfoHash), Box<dyn std::error::Error>> {
                let h = [sha1_digest(&vec![seed; 32_768]); 2];
                let b = makemeta(&MakemetaInput {
                    name,
                    files: &[("a.bin", 32_768), ("b.bin", 32_768)],
                    piece_size: 32_768,
                    piece_hashes: &h,
                    ..Default::default()
                })?;
                Ok((b.clone(), parse_torrent(&b)?.info_hash.ok_or("h")?))
            };
        let res = (|| -> Result<(), Box<dyn std::error::Error>> {
            let ((b1, h1), (b2, h2)) = (mk(&"x".repeat(240), 1)?, mk("clean", 2)?);
            let (h1_hex, h2_hex) = (h1.to_hex(), h2.to_hex());
            fs::write(tdir.join(format!("{h1_hex}.torrent")), &b1)?;
            let m1 = format!("magnet:?xt=urn:btih:{h1_hex}");
            fs::write(tdir.join(format!("{h1_hex}.magnet")), m1)?;
            let leg_t = format!("clean.{}.torrent", h2_hex.get(..16).unwrap_or(&h2_hex));
            let leg_r = legacy_resume_filename("clean", &h2);
            fs::write(tdir.join(&leg_t), &b2)?;
            fs::write(
                rdir.join(&leg_r),
                encode(&ResumeData::default(), Style::Tr5),
            )?;
            let mh = InfoHash::from_bytes([0x55; 20]);
            let mhex = mh.to_hex();
            let muri = format!("magnet:?xt=urn:btih:{mhex}&tr=https://orig.example/a");
            fs::write(tdir.join(format!("{mhex}.magnet")), muri)?;
            fs::create_dir(root.join(format!("cfg/{h2_hex}.move.pending")))?;
            let env = crate::seams::EnvMode::Fixed(Default::default());
            let dl_s = dl.to_string_lossy();
            let raw = format!(
                r#"{{"download_dir":{dl_s:?},"default_trackers":"https://def.example/a"}}"#
            );
            let cfg_dir = root.join("cfg");
            let roots = crate::seams::StorageRoots::new(&root, None, None, &env)?
                .with_config_dir(&cfg_dir)?;
            let cfg = crate::session::EngineConfig {
                raw_settings: tr_codec::json::parse(raw.as_bytes())?,
                config_dir: cfg_dir,
                profile: PrivacyProfile::UpstreamCompat,
                roots,
                allow_scripts: false,
                hook_root: None,
                allow_private_fetch: false,
                allow_any_fetch_target: false,
                allowed_redirect_origins: Vec::new(),
            };
            let seams = crate::seams::EngineSeams::default();
            let mut st = crate::session::init::StartupState::load(&cfg, &seams)?;
            assert_eq!(st.load_torrents(&cfg, &seams, true)?, 3);
            let id1 = st.torrents.id_by_hash(&h1).ok_or("id1")?;
            let e1 = st.torrents.torrents.get(&id1).ok_or("e1")?;
            assert!(e1.flags.needs_verify_on_start && !st.preserve_resume.contains(&h1));
            assert!(!tdir.join(format!("{h1_hex}.magnet")).exists());
            assert!(!tdir.join(&leg_t).exists() && !rdir.join(&leg_r).exists());
            let id2 = st.torrents.id_by_hash(&h2).ok_or("id2")?;
            let e2 = st.torrents.torrents.get(&id2).ok_or("e2")?;
            assert!(e2.flags.local_error.is_some());
            let mag = st.magnets.get(&mh).ok_or("mag")?;
            assert_eq!(mag.announce_list.entries().len(), 1);
            Ok(())
        })();
        let _ = fs::remove_dir_all(&root);
        res
    }
}
