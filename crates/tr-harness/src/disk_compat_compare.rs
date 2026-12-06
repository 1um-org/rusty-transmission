//! Semantic comparisons of persisted state from independently launched daemons.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};

use serde_json::Value;
use tr_codec::bencode::{BencValue, encode};
use tr_codec::blocklist::parse_v3;
use tr_codec::compat::convert_incoming;
use tr_codec::crypto::{sha1_digest, sha256_digest, ssha1};
use tr_codec::json::state_files::{self as sf, parse_queue_json};
use tr_codec::metainfo::{parse_magnet, parse_torrent};
use tr_codec::{InfoHash, Style};

use crate::HarnessError;
use crate::oracle::Target;

use super::{ensure, failure};

pub(super) fn dht_seed() -> Vec<u8> {
    encode(&BencValue::Dict(BTreeMap::from([
        (b"id".to_vec(), BencValue::Bytes(vec![0; 20])),
        (b"nodes".to_vec(), BencValue::Bytes(Vec::new())),
        (b"id_timestamp".to_vec(), BencValue::Int(1_700_000_000)),
    ])))
}

#[derive(Default)]
pub(super) struct Snapshot {
    views: [Value; 3],
    files: BTreeMap<PathBuf, String>,
    resume_pieces: BTreeMap<PathBuf, Option<tr_codec::bitfield::Bitfield>>,
    resume_errors: BTreeMap<PathBuf, String>,
}

impl Snapshot {
    pub(super) fn scan(
        stage: &Path,
        writer: Target,
        mut views: [Value; 3],
    ) -> Result<Self, HarnessError> {
        for view in &mut views {
            if let Some(xs) = view.get_mut("torrents").and_then(Value::as_array_mut) {
                xs.sort_by_key(|t| {
                    t.get("hash_string")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                });
            }
        }
        let mut snap = Self {
            views,
            ..Self::default()
        };
        collect(stage, stage, writer, &mut snap)?;
        Ok(snap)
    }

    pub(super) fn compare(&self, other: &Self, label: &str) -> Result<(), HarnessError> {
        self.compare_split(self, other, label, false, false)
    }
    pub(super) fn compare_cold(
        &self,
        other: &Self,
        label: &str,
        allow_corrupt_resume: bool,
    ) -> Result<(), HarnessError> {
        self.compare_split(self, other, label, true, allow_corrupt_resume)
    }

    pub(super) fn compare_split(
        &self,
        files: &Self,
        other: &Self,
        label: &str,
        cold: bool,
        allow_corrupt_resume: bool,
    ) -> Result<(), HarnessError> {
        let snaps = [self, files, other];
        if !allow_corrupt_resume && snaps.iter().any(|s| !s.resume_errors.is_empty()) {
            let errs: Vec<_> = snaps.iter().map(|s| &s.resume_errors).collect();
            return Err(failure(format!("{label}: invalid .resume: {errs:?}")));
        }
        if self.views != other.views {
            return Err(failure(format!(
                "{label}: RPC state differs\nleft: {:?}\nright: {:?}",
                self.views, other.views
            )));
        }
        let is_resume = |p: &Path| p.starts_with("config/resume");
        let src = |p: &Path| if is_resume(p) { files } else { self };
        let bak = Path::new("config/bandwidth-groups.json.bak");
        let eq = |p: &PathBuf| {
            let (left, right) = (src(p).files.get(p), other.files.get(p));
            if cold && p == Path::new("config/queue.json") {
                return sorted_queue(left) == sorted_queue(right);
            }
            if cold && allow_corrupt_resume && p == bak && left.is_none() {
                return right.is_some_and(|h| *h == format!("{:?}", sha256_digest(b"{")));
            }
            left == right
        };
        let keys = self.files.keys().chain(other.files.keys());
        let changed: BTreeSet<_> = keys
            .chain(files.files.keys())
            .filter(|p| {
                !eq(p)
                    || (is_resume(p) && src(p).resume_pieces.get(*p) != other.resume_pieces.get(*p))
            })
            .collect();
        ensure(
            changed.is_empty(),
            format!("{label}: persisted files differ: {changed:?}"),
        )
    }
}

fn sorted_queue(value: Option<&String>) -> Option<Vec<&str>> {
    let mut items: Vec<_> = value?
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    items.sort_unstable();
    Some(items)
}

fn collect(
    root: &Path,
    directory: &Path,
    writer: Target,
    snap: &mut Snapshot,
) -> Result<(), HarnessError> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file = entry.path();
        let rel = file.strip_prefix(root).map_err(failure)?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(root, &file, writer, snap)?;
            continue;
        }
        ensure(
            kind.is_file(),
            format!("unexpected disk object {}", rel.display()),
        )?;
        let stat = entry.metadata()?;
        ensure(
            stat.len() <= 4 << 20 && stat.uid() == fs::metadata(root)?.uid(),
            format!("unexpected disk fixture size/owner {}", rel.display()),
        )?;
        let bytes = fs::read(&file)?;
        let repr = if rel.starts_with("config/resume")
            && file.extension().is_some_and(|ext| ext == "resume")
        {
            match tr_codec::resume::decode(&bytes, None) {
                Ok(mut resume) => {
                    snap.resume_pieces.insert(rel.into(), resume.pieces.clone());
                    (resume.added_date, resume.activity_date, resume.done_date) =
                        (None, None, None);
                    resume.mtimes.clear();
                    resume.fields_loaded = 0;
                    super::fixtures::normalize_resume(&mut resume);
                    format!("{resume:?}")
                }
                Err(error) => {
                    snap.resume_errors.insert(rel.into(), error.to_string());
                    InfoHash::from_bytes(sha1_digest(&bytes)).to_hex()
                }
            }
        } else {
            semantic(rel, &bytes, stat.mode() & 0o777, writer)?
        };
        snap.files.insert(rel.into(), repr);
    }
    Ok(())
}

fn semantic(path: &Path, bytes: &[u8], mode: u32, writer: Target) -> Result<String, HarnessError> {
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or_default();
    let digest = || InfoHash::from_bytes(sha1_digest(bytes)).to_hex();
    if writer == Target::Product
        && matches!(name, "stats.json" | "queue.json" | "bandwidth-groups.json")
    {
        ensure(
            mode == 0o664,
            format!("{} should honor umask 002", path.display()),
        )?;
    }
    match name {
        "settings.json" => settings(bytes, mode, writer),
        "dht.dat" => {
            ensure(
                bytes == dht_seed(),
                "isolated DHT unexpectedly replaced its zero-node seed",
            )?;
            Ok(digest())
        }
        "queue.json" => Ok(format!("{:?}", parse_queue_json(bytes).map_err(failure)?)),
        "stats.json" => {
            let s = sf::parse_stats_json(bytes).map_err(failure)?;
            Ok(format!(
                "{}/{}/{}",
                s.files_added, s.downloaded_bytes, s.uploaded_bytes
            ))
        }
        "bandwidth-groups.json" => Ok(format!(
            "{:?}",
            sf::parse_bandwidth_groups(bytes).map_err(failure)?
        )),
        _ if path.starts_with("config/torrents")
            && name.ends_with(".torrent")
            && name != "ignored.torrent" =>
        {
            let meta = parse_torrent(bytes).map_err(failure)?;
            Ok(format!("{:?}/{:?}", meta.info_hash, meta.files))
        }
        _ if path.starts_with("config/torrents") && name.ends_with(".magnet") => {
            let raw = std::str::from_utf8(bytes).map_err(failure)?;
            Ok(format!("{:?}", parse_magnet(raw.trim()).map_err(failure)?))
        }
        _ if path.starts_with("config/blocklists") && name.ends_with(".bin") => {
            Ok(format!("{:?}", parse_v3(bytes).map_err(failure)?))
        }
        _ => Ok(format!("{:?}", sha256_digest(bytes))),
    }
}

fn settings(bytes: &[u8], mode: u32, writer: Target) -> Result<String, HarnessError> {
    let mut value = Value::Object(sf::parse_settings(bytes).map_err(failure)?);
    convert_incoming(&mut value, Style::Tr5);
    let password = value
        .get("rpc_password")
        .and_then(Value::as_str)
        .ok_or_else(|| failure("no persisted RPC password"))?;
    let salt = password
        .strip_prefix('{')
        .and_then(|value| value.get(40..))
        .ok_or_else(|| failure("RPC password lacks salted SHA-1 form"))?;
    ensure(
        salt.len() == 8
            && salt.bytes().all(|byte| ssha1::SALT_CHARS.contains(&byte))
            && ssha1::verify(password, "fixture"),
        "persisted salted RPC password",
    )?;
    if writer == Target::Product {
        ensure(
            mode == 0o600,
            "product settings with a password must use mode 0600",
        )?;
    }
    let settings = value
        .as_object_mut()
        .ok_or_else(|| failure("settings must be an object"))?;
    settings.insert("rpc_password".into(), "verified fixture password".into());
    if settings.get("peer_port_random_on_start") == Some(&Value::Bool(true))
        && let Some(port) = settings.get_mut("peer_port").filter(|port| port.is_u64())
    {
        *port = 0.into();
    }
    if settings.get("preferred_transports") == Some(&serde_json::json!(["utp", "tcp"])) {
        settings.remove("preferred_transports");
    }
    Ok(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::disk_compat::tests::TempDir;

    #[test]
    fn corrupt_resume_policy() -> Result<(), HarnessError> {
        let tmp = TempDir::new("corrupt-resume")?;
        let key = Path::new("config/resume/0002.resume");
        let scan = |name: &str, bytes: &[u8]| -> Result<Snapshot, HarnessError> {
            let root = tmp.path().join(name);
            fs::create_dir_all(root.join("config/resume"))?;
            fs::write(root.join(key), bytes)?;
            Snapshot::scan(&root, Target::Product, Default::default())
        };
        let (a, b, c) = (scan("a", b"d")?, scan("b", b"d")?, scan("c", b"x")?);
        assert!(a.compare(&b, "b").is_err());
        assert!(a.compare_cold(&b, "cold3", false).is_err());
        a.compare_cold(&b, "cold4", true)?;
        assert!(a.compare_cold(&c, "cold4-diff", true).is_err());
        let expected = InfoHash::from_bytes(sha1_digest(b"d")).to_hex();
        assert_eq!(a.files.get(key), Some(&expected));
        Ok(())
    }
}
