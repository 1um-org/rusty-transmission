//! Deterministic transfer payloads and torrent metainfo for swarm cases.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use tr_codec::crypto::{Xoshiro256, sha1_digest, sha256_digest};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};

use super::matrix::{Kind, Payload, Trace};
use super::{Result, fail, fixture};

const MIB: usize = 1024 * 1024;

pub(super) struct Data {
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
        let mut rng = Xoshiro256::from_seed(seed);
        let mut pieces = Vec::new();
        let mut piece = Vec::with_capacity(piece_size);
        let mut digests = Vec::new();
        for &(file, length) in &files {
            let relative = if files.len() == 1 {
                root.clone()
            } else {
                format!("{root}/{file}")
            };
            let destination = directory.join(&relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            let data = write_payload(&mut File::create(destination)?, length, &mut rng)?;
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
            digests.push((relative, sha256_digest(&data)));
        }
        if !piece.is_empty() {
            pieces.push(sha1_digest(&piece));
        }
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

fn write_payload(file: &mut File, length: u64, rng: &mut Xoshiro256) -> Result<Vec<u8>> {
    let len = usize::try_from(length).map_err(io::Error::other)?;
    let mut data = Vec::with_capacity(len);
    while data.len() < len {
        let bytes = rng.next_u64().to_be_bytes();
        data.extend(bytes.into_iter().take(len - data.len()));
    }
    file.write_all(&data)?;
    Ok(data)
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
