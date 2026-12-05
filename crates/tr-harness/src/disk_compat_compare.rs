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

pub(super) fn clone_state(source: &Path, destination: &Path) -> Result<(), HarnessError> {
    fs::create_dir(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = destination.join(entry.file_name());
        if kind.is_dir() {
            clone_state(&entry.path(), &target)?;
        } else {
            ensure(kind.is_file(), "unexpected staged disk file type")?;
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

pub(super) struct Snapshot {
    views: [Value; 3],
    files: BTreeMap<PathBuf, String>,
    resume_pieces: BTreeMap<PathBuf, Option<tr_codec::bitfield::Bitfield>>,
}

impl Snapshot {
    pub(super) fn scan(
        stage: &Path,
        writer: Target,
        mut views: [Value; 3],
    ) -> Result<Self, HarnessError> {
        for view in &mut views {
            if let Some(torrents) = view.get_mut("torrents").and_then(Value::as_array_mut) {
                torrents.sort_by_key(|torrent| {
                    torrent
                        .get("hash_string")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                });
            }
        }
        let mut files = BTreeMap::new();
        let mut resume_pieces = BTreeMap::new();
        collect(stage, stage, writer, &mut files, &mut resume_pieces)?;
        Ok(Self {
            views,
            files,
            resume_pieces,
        })
    }

    pub(super) fn compare(&self, other: &Self, label: &str) -> Result<(), HarnessError> {
        self.compare_split(self, other, label, false)
    }

    pub(super) fn compare_cold(&self, other: &Self, label: &str) -> Result<(), HarnessError> {
        self.compare_split(self, other, label, true)
    }

    pub(super) fn compare_split(
        &self,
        files: &Self,
        other: &Self,
        label: &str,
        cold: bool,
    ) -> Result<(), HarnessError> {
        ensure(
            self.views == other.views,
            format!(
                "{label}: RPC state differs\nleft: {:?}\nright: {:?}",
                self.views, other.views
            ),
        )?;
        let eq = |path: &PathBuf| {
            let src = if path.starts_with("config/resume") {
                files
            } else {
                self
            };
            let (left, right) = (src.files.get(path), other.files.get(path));
            if cold && path == Path::new("config/queue.json") {
                return sorted_queue(left) == sorted_queue(right);
            }
            left == right
        };
        let pieces_eq = |path: &PathBuf| {
            let src = if path.starts_with("config/resume") {
                files
            } else {
                self
            };
            src.resume_pieces.get(path) == other.resume_pieces.get(path)
        };
        let keys = self.files.keys().chain(other.files.keys());
        let changed: BTreeSet<_> = keys
            .chain(files.files.keys())
            .filter(|p| !eq(p) || (p.starts_with("config/resume") && !pieces_eq(p)))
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

pub(super) fn settle(rpc: &mut super::Rpc) -> Result<(), HarnessError> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        let res = rpc.call("torrent_get", serde_json::json!({"fields":["status"]}))?;
        let busy = res
            .get("torrents")
            .and_then(Value::as_array)
            .is_some_and(|xs| {
                xs.iter()
                    .any(|t| matches!(t.get("status").and_then(Value::as_u64), Some(1 | 2)))
            });
        if !busy {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    Err(failure("torrents did not settle"))
}

fn collect(
    root: &Path,
    directory: &Path,
    writer: Target,
    output: &mut BTreeMap<PathBuf, String>,
    pieces: &mut BTreeMap<PathBuf, Option<tr_codec::bitfield::Bitfield>>,
) -> Result<(), HarnessError> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file = entry.path();
        let rel = file.strip_prefix(root).map_err(failure)?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(root, &file, writer, output, pieces)?;
            continue;
        }
        ensure(
            kind.is_file(),
            format!("unexpected disk object {}", rel.display()),
        )?;
        let stat = entry.metadata()?;
        ensure(
            stat.len() <= 4 * 1024 * 1024,
            format!("disk fixture too large {}", rel.display()),
        )?;
        ensure(
            stat.uid() == fs::metadata(root)?.uid(),
            format!("unexpected owner {}", rel.display()),
        )?;
        let bytes = fs::read(&file)?;
        let repr = if rel.starts_with("config/resume")
            && file.extension().is_some_and(|ext| ext == "resume")
        {
            let mut resume = tr_codec::resume::decode(&bytes, None)
                .map_err(|error| failure(format!("{}: invalid .resume: {error}", rel.display())))?;
            pieces.insert(rel.into(), resume.pieces.clone());
            (resume.added_date, resume.activity_date, resume.done_date) = (None, None, None);
            resume.mtimes.clear();
            resume.fields_loaded = 0;
            super::fixtures::normalize_resume(&mut resume);
            format!("{resume:?}")
        } else {
            semantic(rel, &bytes, stat.mode() & 0o777, writer)?
        };
        output.insert(rel.into(), repr);
    }
    Ok(())
}

fn semantic(path: &Path, bytes: &[u8], mode: u32, writer: Target) -> Result<String, HarnessError> {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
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
            let stats = sf::parse_stats_json(bytes).map_err(failure)?;
            Ok(format!(
                "{}/{}/{}",
                stats.files_added, stats.downloaded_bytes, stats.uploaded_bytes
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
