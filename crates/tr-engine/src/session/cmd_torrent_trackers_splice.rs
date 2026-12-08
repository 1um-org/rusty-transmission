//! Splices tracker keys into raw bencoded metainfo without decoding the whole document.

use std::collections::{BTreeMap, VecDeque};

use tr_codec::bencode::{BencValue, encode_into};
use tr_codec::metainfo::AnnounceList;

use crate::error::EngineError;

use super::invalid;

const MAX_DEPTH: usize = 512;

/// Returns the end offset of the bencoded value starting at `start`.
fn skip_value(data: &[u8], start: usize) -> Option<usize> {
    let (mut pos, mut depth) = (start, 0usize);
    loop {
        match *data.get(pos)? {
            b'd' | b'l' => {
                depth += 1;
                pos += 1;
                if depth > MAX_DEPTH {
                    return None;
                }
            }
            b'e' => {
                depth = depth.checked_sub(1)?;
                pos += 1;
            }
            b'i' => pos += data.get(pos..)?.iter().position(|&b| b == b'e')? + 1,
            b'0'..=b'9' => {
                let colon = pos + data.get(pos..)?.iter().position(|&b| b == b':')?;
                let len: usize = std::str::from_utf8(data.get(pos..colon)?)
                    .ok()?
                    .parse()
                    .ok()?;
                pos = colon.checked_add(1)?.checked_add(len)?;
                data.get(..pos)?;
            }
            _ => return None,
        }
        if depth == 0 {
            return Some(pos);
        }
    }
}

fn key_text(data: &[u8], range: (usize, usize)) -> Option<&[u8]> {
    let raw = data.get(range.0..range.1)?;
    let colon = raw.iter().position(|&b| b == b':')?;
    raw.get(colon + 1..)
}

fn string(value: &str) -> BencValue {
    BencValue::Bytes(value.as_bytes().to_vec())
}

fn tracker_entries(trackers: &AnnounceList) -> VecDeque<(&'static [u8], Vec<u8>)> {
    let mut out = VecDeque::new();
    let Some(first) = trackers.entries().first() else {
        return out;
    };
    let mut tiers: BTreeMap<u32, Vec<BencValue>> = BTreeMap::new();
    for tracker in trackers.entries() {
        let tier = tiers.entry(tracker.tier).or_default();
        tier.push(string(&tracker.announce));
    }
    let list = BencValue::List(tiers.into_values().map(BencValue::List).collect());
    for (key, value) in [
        (b"announce".as_slice(), string(&first.announce)),
        (b"announce-list".as_slice(), list),
    ] {
        let mut raw = Vec::new();
        encode_into(&BencValue::Bytes(key.to_vec()), &mut raw);
        encode_into(&value, &mut raw);
        out.push_back((key, raw));
    }
    out
}

/// Replaces `announce` / `announce-list` while copying every other top-level entry verbatim.
pub(super) fn splice_tracker_list(
    original: &[u8],
    trackers: &AnnounceList,
) -> Result<Vec<u8>, EngineError> {
    let bad = || invalid("invalid metainfo dictionary");
    if original.first() != Some(&b'd') {
        return Err(bad());
    }
    let mut extras = tracker_entries(trackers);
    let mut out = Vec::with_capacity(original.len().saturating_add(256));
    out.push(b'd');
    let mut pos = 1;
    while original.get(pos) != Some(&b'e') {
        let key_end = skip_value(original, pos).ok_or_else(bad)?;
        let end = skip_value(original, key_end).ok_or_else(bad)?;
        let key = key_text(original, (pos, key_end)).ok_or_else(bad)?;
        let entry = original.get(pos..end).ok_or_else(bad)?;
        pos = end;
        if key == b"announce" || key == b"announce-list" {
            continue;
        }
        while extras.front().is_some_and(|e| e.0 < key) {
            if let Some((_, raw)) = extras.pop_front() {
                out.extend_from_slice(&raw);
            }
        }
        out.extend_from_slice(entry);
    }
    for (_, raw) in extras {
        out.extend_from_slice(&raw);
    }
    out.push(b'e');
    Ok(out)
}

#[cfg(test)]
use super::{TrackerEdits, TrackerWrite};

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, path::PathBuf};

    use tr_codec::InfoHash;
    use tr_codec::metainfo::{AnnounceList, TorrentFile, TorrentMetainfo};

    use super::{TrackerEdits, TrackerWrite};
    use crate::seams::{EngineSeams, EnvMode, PrivacyProfile, StorageRoots};
    use crate::session::cmd_torrent::TorrentCommands;
    use crate::session::{EngineConfig, init::StartupState};
    use crate::torrent::TorrentId;
    use crate::torrent::lifecycle::AddTorrentParams;

    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn tracker_list_replace_preserves_default_trackers_for_public_only()
    -> Result<(), Box<dyn std::error::Error>> {
        let ns = std::time::UNIX_EPOCH.elapsed()?.as_nanos();
        let root = std::env::temp_dir()
            .canonicalize()?
            .join(format!("tr-trk-{}-{ns}", std::process::id()));
        let (cfg_dir, dl_dir) = (root.join("cfg"), root.join("dl"));
        std::fs::create_dir_all(&cfg_dir)?;
        std::fs::create_dir_all(&dl_dir)?;
        let _tmp = Tmp(root);
        let env = EnvMode::Fixed(Default::default());
        let roots = StorageRoots::new(&dl_dir, None, None, &env)?.with_config_dir(&cfg_dir)?;
        let raw = tr_codec::json::parse(br#"{"default_trackers":"http://def.test/announce"}"#)?;
        let config = EngineConfig {
            raw_settings: raw,
            config_dir: cfg_dir,
            profile: PrivacyProfile::UpstreamCompat,
            roots,
            allow_scripts: false,
            hook_root: None,
            allow_private_fetch: false,
            allow_any_fetch_target: false,
            allowed_redirect_origins: Vec::new(),
        };
        let seams = EngineSeams {
            env,
            ..EngineSeams::default()
        };
        let mut state = StartupState::load(&config, &seams)?;
        let dl = dl_dir.to_string_lossy().into_owned();
        let mut add = |b: u8,
                       is_private: bool|
         -> Result<(TorrentId, InfoHash), Box<dyn std::error::Error>> {
            let hash = InfoHash::from_bytes([b; 20]);
            let mut announce_list = AnnounceList::new();
            announce_list.add("http://old.test/announce", 0);
            let file = TorrentFile {
                path: "f".into(),
                length: 16_384,
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            };
            let meta = TorrentMetainfo {
                info_hash: Some(hash),
                name: format!("t{b}"),
                piece_size: 16_384,
                piece_count: 1,
                pieces: vec![[b; 20]],
                total_size: 16_384,
                is_private,
                announce_list,
                files: vec![file],
                ..TorrentMetainfo::default()
            };
            let id = state.torrents.add(AddTorrentParams {
                info_hash: hash,
                metainfo: Some(meta),
                resume_bytes: None,
                is_new_torrent: false,
                ctor_paused: Some(true),
                download_dir: dl.clone(),
                incomplete_dir: None,
                now_unix: 100,
                has_local_data_override: None,
            })?;
            Ok((id, hash))
        };
        let ((pub_id, pub_h), (priv_id, priv_h)) = (add(1, false)?, add(2, true)?);
        let edits = TrackerEdits::parse(&tr_codec::json::parse(
            br#"{"tracker_list":"http://new.test/announce"}"#,
        )?)?;
        let pub_w = TrackerWrite::prepare(
            &edits,
            state.torrents.torrents.get(&pub_id).ok_or("pub")?,
            None,
        )?
        .ok_or("w")?;
        let priv_w = TrackerWrite::prepare(
            &edits,
            state.torrents.torrents.get(&priv_id).ok_or("priv")?,
            None,
        )?
        .ok_or("w")?;
        let (mut discovery, jobs) = (
            crate::session::cmd_torrent::cmd_torrent_set::test_discovery()?,
            BTreeSet::new(),
        );
        let mut cmds = TorrentCommands {
            state: &mut state,
            config: &config,
            seams: &seams,
            discovery: &mut discovery,
            dns: None,
            torrent_jobs: &jobs,
        };
        assert_eq!(pub_w.apply(&mut cmds), Some(pub_id));
        assert_eq!(priv_w.apply(&mut cmds), Some(priv_id));
        let pub_urls: Vec<_> = discovery
            .announcer
            .tracker_stats(pub_h)
            .into_iter()
            .map(|s| s.announce_url)
            .collect();
        let priv_urls: Vec<_> = discovery
            .announcer
            .tracker_stats(priv_h)
            .into_iter()
            .map(|s| s.announce_url)
            .collect();
        assert_eq!(
            pub_urls,
            ["http://new.test/announce", "http://def.test/announce"]
        );
        assert_eq!(priv_urls, ["http://new.test/announce"]);
        let meta = state
            .torrents
            .torrents
            .get(&pub_id)
            .and_then(|e| e.torrent.metainfo.as_ref())
            .ok_or("meta")?;
        let meta_urls: Vec<_> = meta
            .announce_list
            .entries()
            .iter()
            .map(|e| e.announce.as_str())
            .collect();
        assert_eq!(meta_urls, ["http://new.test/announce"]);
        Ok(())
    }
}
