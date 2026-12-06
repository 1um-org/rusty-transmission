#![allow(clippy::disallowed_types)]
//! Deterministic transfer payloads and torrent metainfo for swarm cases.
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tr_codec::crypto::{Xoshiro256, sha1_digest, sha256_digest};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};

use super::matrix::{Kind, Payload, Trace};
use super::{Result, fail, fixture};

const MIB: usize = 1024 * 1024;

type Cached = (PathBuf, Vec<[u8; 20]>, Vec<[u8; 32]>);
type CacheSlot = Arc<Mutex<Option<Cached>>>;
type CacheMap = BTreeMap<(u8, u64), CacheSlot>;

pub(super) struct PayloadCache {
    root: PathBuf,
    entries: Mutex<CacheMap>,
}

impl PayloadCache {
    pub(super) fn new(parent: &Path) -> Result<Self> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        let name = format!(
            "trswarm-cache-{}-{:x}",
            std::process::id(),
            stamp.as_nanos()
        );
        let root = parent.join(name);
        fs::create_dir(&root)?;
        Ok(Self {
            root,
            entries: Mutex::new(BTreeMap::new()),
        })
    }

    fn get_or_build(
        &self,
        shape: Payload,
        seed: u64,
        files: &[(&'static str, u64)],
        piece_size: usize,
    ) -> Result<Cached> {
        let key = (shape as u8, seed);
        let slot = {
            let mut map = self
                .entries
                .lock()
                .map_err(|_| fail("payload cache poisoned"))?;
            Arc::clone(map.entry(key).or_insert_with(|| Arc::new(Mutex::new(None))))
        };
        let mut guard = slot
            .lock()
            .map_err(|_| fail("payload cache entry poisoned"))?;
        if let Some(cached) = guard.as_ref() {
            return Ok(cached.clone());
        }
        let dir = self.root.join(format!("{}-{seed}", key.0));
        fs::create_dir(&dir)?;
        match generate_files(files, piece_size, seed, |i, _| Ok(dir.join(i.to_string()))) {
            Ok((pieces, digests)) => {
                let entry = (dir, pieces, digests);
                *guard = Some(entry.clone());
                Ok(entry)
            }
            Err(err) => {
                let _ = fs::remove_dir_all(&dir);
                Err(err)
            }
        }
    }
}

impl Drop for PayloadCache {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub struct Data {
    pub torrent: PathBuf,
    pub root: String,
    pub hash: String,
    pub size: u64,
    pub files: Vec<(String, [u8; 32])>,
}

impl Data {
    pub(super) fn create(
        path: &Path,
        name: &str,
        kind: Kind,
        trace: Trace,
        seed: u64,
        subnet: u8,
        cache: Option<&PayloadCache>,
    ) -> Result<Self> {
        let shape = match trace {
            Trace::Payload(shape) => shape,
            Trace::Limit(_) => Payload::Rate,
            Trace::Webseed(true) => Payload::Multi,
            _ => Payload::One,
        };
        let (files, piece_size) = layout(shape);
        let directory = path.join("payload");
        let total = files.iter().map(|(_, length)| length).sum::<u64>();
        let root = if files.len() == 1 {
            name.to_owned()
        } else {
            format!("{name}-files")
        };
        let (pieces, raw_digests) = if let Some(cache) = cache {
            let (dir, pieces, digests) = cache.get_or_build(shape, seed, &files, piece_size)?;
            for (index, &(file, _)) in files.iter().enumerate() {
                let dst = dest_path(&directory, &root, file, files.len())?;
                let src = dir.join(index.to_string());
                if fs::hard_link(&src, &dst).is_err() {
                    fs::copy(&src, &dst)?;
                }
            }
            (pieces, digests)
        } else {
            generate_files(&files, piece_size, seed, |_, file| {
                dest_path(&directory, &root, file, files.len())
            })?
        };
        let digests = files
            .iter()
            .zip(raw_digests)
            .map(|(&(file, _), digest)| (rel_path(&root, file, files.len()), digest))
            .collect();
        let mut list = AnnounceList::new();
        if let Some(announce) = tracker(kind, trace, subnet) {
            list.add(&announce, 0);
        }
        let webseeds = match trace {
            Trace::Webseed(_) if files.len() == 1 => {
                vec![format!("http://{}:8080/seed/{root}", fixture(subnet))]
            }
            Trace::Webseed(_) => vec![format!("http://{}:8080/seed/", fixture(subnet))],
            _ => Vec::new(),
        };
        let bytes = makemeta(&MakemetaInput {
            name: &root,
            files: &files,
            piece_size: piece_size as u32,
            piece_hashes: &pieces,
            announce_list: Some(&list),
            webseeds: &webseeds,
            ..MakemetaInput::default()
        })
        .map_err(io::Error::other)?;
        let meta = parse_torrent(&bytes).map_err(io::Error::other)?;
        let torrent = path.join(format!("{name}.torrent"));
        fs::write(&torrent, bytes)?;
        Ok(Self {
            torrent,
            root,
            hash: meta
                .info_hash
                .ok_or_else(|| fail("expected a v1 info hash"))?
                .to_string(),
            size: total,
            files: digests,
        })
    }
}

fn rel_path(root: &str, file: &str, count: usize) -> String {
    if count == 1 {
        root.to_owned()
    } else {
        format!("{root}/{file}")
    }
}

fn dest_path(directory: &Path, root: &str, file: &str, count: usize) -> Result<PathBuf> {
    let dst = directory.join(rel_path(root, file, count));
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(dst)
}

type GeneratedHashes = (Vec<[u8; 20]>, Vec<[u8; 32]>);

fn generate_files(
    files: &[(&'static str, u64)],
    piece_size: usize,
    seed: u64,
    mut dest: impl FnMut(usize, &str) -> Result<PathBuf>,
) -> Result<GeneratedHashes> {
    let mut rng = Xoshiro256::from_seed(seed);
    let mut pieces = Vec::new();
    let mut piece = Vec::with_capacity(piece_size);
    let mut digests = Vec::with_capacity(files.len());
    for (index, &(file, length)) in files.iter().enumerate() {
        let len = usize::try_from(length).map_err(io::Error::other)?;
        let data = fill_payload(len, &mut rng);
        File::create(dest(index, file)?)?.write_all(&data)?;
        for chunk in data.chunks(piece_size) {
            let head = (piece_size - piece.len()).min(chunk.len());
            let (prefix, rest) = chunk
                .split_at_checked(head)
                .ok_or_else(|| fail("piece range"))?;
            piece.extend_from_slice(prefix);
            if piece.len() == piece_size {
                pieces.push(sha1_digest(&piece));
                piece.clear();
            }
            piece.extend_from_slice(rest);
        }
        digests.push(sha256_digest(&data));
    }
    if !piece.is_empty() {
        pieces.push(sha1_digest(&piece));
    }
    Ok((pieces, digests))
}

fn tracker(kind: Kind, trace: Trace, subnet: u8) -> Option<String> {
    if matches!(kind, Kind::Dht | Kind::DhtDaemons | Kind::Lpd) || trace == Trace::Webseed(false) {
        return None;
    }
    let url = match trace {
        Trace::HttpNoncompact => format!("http://{}:6969/announce-noncompact", fixture(subnet)),
        Trace::Udp | Trace::FaultedUdp => format!("udp://{}:6969/announce", fixture(subnet)),
        _ => format!("http://{}:6969/announce", fixture(subnet)),
    };
    Some(url)
}

fn fill_payload(len: usize, rng: &mut Xoshiro256) -> Vec<u8> {
    let mut data = vec![0u8; len];
    let (chunks, tail) = data.as_chunks_mut::<8>();
    for chunk in chunks {
        *chunk = rng.next_u64().to_be_bytes();
    }
    if !tail.is_empty() {
        let bytes = rng.next_u64().to_be_bytes();
        for (dst, src) in tail.iter_mut().zip(bytes) {
            *dst = src;
        }
    }
    data
}

fn layout(shape: Payload) -> (Vec<(&'static str, u64)>, usize) {
    match shape {
        Payload::Tiny => (vec![("tiny.bin", 1000)], 16_384),
        Payload::One => (vec![("one.bin", MIB as u64)], 16_384),
        Payload::Rate => (vec![("rate.bin", 96 * MIB as u64)], 262_144),
        Payload::Piece16 => (vec![("p/x.bin", 1_500_017), ("p/y.bin", 1_000_003)], 16_384),
        Payload::Piece8 => (
            vec![("q/x.bin", 7_000_001), ("q/y.bin", 2_437_188)],
            8 * MIB,
        ),
        Payload::Multi => (
            vec![
                ("a/big.bin", 33_554_431),
                ("a/b/c/mid file.bin", 20_000_003),
                ("empty.dat", 0),
                ("d/one.bin", 1),
                ("d/e/odd.bin", 9_999_999),
                ("naïve/ünï.txt", 1_234_567),
                ("z.bin", 12_345),
            ],
            262_144,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_fill_matches_bytewise_rng() {
        for len in [0, 1, 7, 8, 9, 1000] {
            let (mut a, mut b) = (Xoshiro256::from_seed(42), Xoshiro256::from_seed(42));
            let mut expected = Vec::with_capacity(len);
            while expected.len() < len {
                let bytes = a.next_u64().to_be_bytes();
                expected.extend(bytes.into_iter().take(len - expected.len()));
            }
            assert_eq!(fill_payload(len, &mut b), expected);
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }
}
