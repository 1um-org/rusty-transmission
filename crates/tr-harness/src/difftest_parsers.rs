//! Valid, bounded parser inputs and the archived upstream test assets.

use std::collections::BTreeMap;

use serde_json::json;
use tr_codec::bencode::{self, BencValue, MAX_DEPTH_DEFAULT, MAX_DEPTH_METAINFO};
use tr_codec::crypto::{Xoshiro256, sha1_digest, sha256_digest};
use tr_codec::metainfo::{MakemetaInput, makemeta, parse_magnet, parse_torrent};
use tr_codec::{InfoHash, InfoHashV2};

use crate::HarnessError;

use super::{Transcript, ensure, failure};

#[path = "../../tr-codec/tests/common/mod.rs"]
mod upstream;

const CORE: &[&str] = &[
    "Android-x86 8.1 r6 iso.torrent",
    "alice_in_wonderland_librivox_archive.torrent",
    "archlinux-2025.05.01-x86_64.iso.magnet",
    "archlinux-2025.05.01-x86_64.iso.torrent",
    "bad-pieces-key.torrent",
    "bad-utf8-path.torrent",
    "debian-11.2.0-amd64-DVD-1.iso.torrent",
    "debian-11.2.0-amd64-DVD-1.iso.torrent.added",
    "dup-files.torrent",
    "dup-pieces-key.torrent",
    "empty-pieces-key.torrent",
    "gimp-2.10.32-1-arm64.dmg.torrent",
    "invalid-pieces-length.torrent",
    "missing-pieces-key.torrent",
    "perfect-pieces.torrent",
    "too-few-pieces.torrent",
    "too-many-pieces.torrent",
    "ubuntu-18.04.6-desktop-amd64.iso.torrent",
    "ubuntu-20.04.4-desktop-amd64.iso.torrent",
    "user-dirs.dirs",
    "webseed-getright-list.torrent",
    "webseed-getright-string.torrent",
];

const SHOW: &[&str] = &[
    "Inner_Sanctum_movie_archive",
    "Thor_and_the_Amazon_Women.avi",
    "bitcomet.utf-8.special",
    "bittorrent-v2-hybrid-test",
    "bittorrent-v2-test",
    "hybrid-single-ubuntu-20.04.3-desktop-amd64.iso",
    "ubuntu-20.04.3-desktop-amd64.iso",
];

pub(super) fn run(
    rng: &mut Xoshiro256,
    count: u32,
    output: &mut Transcript,
) -> Result<(), HarnessError> {
    for index in 0..count {
        let mut payload = [0; 32];
        rng.fill_bytes(&mut payload);
        let signed = i64::from(index) - i64::from(count / 2);
        let benc = BencValue::Dict(BTreeMap::from([
            (b"index".to_vec(), BencValue::Int(signed)),
            (b"payload".to_vec(), BencValue::Bytes(payload.to_vec())),
        ]));
        let wire = bencode::encode(&benc);
        ensure(
            bencode::decode(&wire, MAX_DEPTH_DEFAULT).map_err(failure)? == benc,
            "bencode round trip",
        )?;
        output.record("benc", wire);

        let model = json!({"name": format!("fixture-{index}-é"), "parts": [signed, signed + 1],
                           "verified": index.is_multiple_of(2), "ratio": (signed as f64) / 16.0});
        let wire = tr_codec::json::encode_rpc(&model).map_err(failure)?;
        ensure(
            tr_codec::json::parse(wire.as_bytes()).map_err(failure)? == model,
            "JSON round trip",
        )?;
        output.record("json", wire);

        let hash = sha1_digest(&payload);
        let name = format!("fixture-{index}.txt");
        let input = MakemetaInput {
            name: &name,
            files: &[(&name, payload.len() as u64)],
            piece_size: 16_384,
            piece_hashes: &[hash],
            is_private: index.is_multiple_of(2),
            ..MakemetaInput::default()
        };
        let wire = makemeta(&input).map_err(failure)?;
        let torrent = parse_torrent(&wire).map_err(failure)?;
        ensure(
            torrent.name == name
                && torrent.total_size == payload.len() as u64
                && torrent.pieces == [hash]
                && torrent.is_private == input.is_private,
            "v1 metainfo geometry",
        )?;
        let info_hash = torrent
            .info_hash
            .ok_or_else(|| failure("v1 torrent without hash"))?;
        output.record("metainfo", wire);
        let magnet =
            parse_magnet(&format!("magnet:?xt=urn:btih:{info_hash}&dn={name}")).map_err(failure)?;
        ensure(
            magnet.info_hash == Some(info_hash) && magnet.name == name,
            "magnet metadata",
        )?;
        output.record(
            "magnet",
            magnet
                .to_magnet()
                .ok_or_else(|| failure("missing magnet URI"))?,
        );
    }
    assets(output)
}

fn assets(output: &mut Transcript) -> Result<(), HarnessError> {
    for &name in CORE {
        let bytes = upstream::fixture(&format!("libtransmission/{name}")).map_err(failure)?;
        if name.ends_with(".added") {
            ensure(bytes.is_empty(), "watch directory marker contents")?;
        } else if name.ends_with(".dirs") {
            ensure(
                text(bytes)?
                    .lines()
                    .any(|line| line == "XDG_DOWNLOAD_DIR=\"$HOME/UserDirsDownloads\""),
                "XDG download directory fixture",
            )?;
        } else if name.ends_with(".magnet") {
            let magnet = parse_magnet(text(bytes)?.trim()).map_err(failure)?;
            ensure(magnet.info_hash == Some(arch_hash()?), name)?;
        } else if !matches!(
            name,
            "bad-pieces-key.torrent"
                | "dup-files.torrent"
                | "dup-pieces-key.torrent"
                | "empty-pieces-key.torrent"
                | "invalid-pieces-length.torrent"
                | "missing-pieces-key.torrent"
                | "too-few-pieces.torrent"
                | "too-many-pieces.torrent"
        ) {
            let torrent =
                parse_torrent(bytes).map_err(|error| failure(format!("{name}: {error}")))?;
            if name.starts_with("gimp-") {
                let expected = InfoHash::from_hex("c047b87598f0f4c2bae51dadf4c9fa0269d2cb19")
                    .map_err(failure)?;
                ensure(
                    torrent.info_hash == Some(expected) && torrent.files.is_empty(),
                    name,
                )?;
            } else {
                ensure(torrent.has_v1_metadata(), name)?;
            }
            if name.starts_with("archlinux") {
                ensure(torrent.info_hash == Some(arch_hash()?), name)?;
            }
        }
        // Invalid archived metainfo is fingerprinted for inventory only.
        output.record("core_assets", sha256_digest(bytes));
    }
    for &name in SHOW {
        let bytes = upstream::fixture(&format!("utils/{name}.torrent")).map_err(failure)?;
        let show = upstream::fixture(&format!("utils/{name}.show")).map_err(failure)?;
        compare_show(name, bytes, text(show)?)?;
        output.record("utils_assets", sha256_digest(bytes));
        output.record("utils_assets", sha256_digest(show));
    }
    Ok(())
}

fn compare_show(name: &str, bytes: &[u8], show: &str) -> Result<(), HarnessError> {
    let field = |key| {
        show.lines()
            .filter_map(|line| line.trim_start().split_once(": "))
            .find_map(|(field, value)| (field == key).then_some(value))
    };
    if name == "bittorrent-v2-test" {
        let tag = b"4:info";
        let start = bytes
            .windows(tag.len())
            .position(|value| value == tag)
            .map(|position| position + tag.len())
            .ok_or_else(|| failure("missing v2 info dictionary"))?;
        let suffix = bytes
            .get(start..)
            .ok_or_else(|| failure("invalid v2 info offset"))?;
        let (info, len) = bencode::decode_prefix(suffix, MAX_DEPTH_METAINFO).map_err(failure)?;
        let raw = suffix
            .get(..len)
            .ok_or_else(|| failure("invalid v2 info length"))?;
        let hash = InfoHashV2::from_bytes(sha256_digest(raw)).to_hex();
        return ensure(
            info.get(b"name").and_then(BencValue::as_str) == field("Name")
                && Some(hash.as_str()) == field("Hash v2"),
            name,
        );
    }
    let torrent = parse_torrent(bytes).map_err(failure)?;
    let count = field("Piece Count").and_then(|value| value.parse::<u32>().ok());
    ensure(
        Some(torrent.name.as_str()) == field("Name")
            && Some(torrent.piece_count) == count
            && torrent.info_hash.map(|hash| hash.to_hex()).as_deref() == field("Hash v1")
            && field("Hash v2").is_none_or(|expected| {
                torrent.info_hash_v2.map(|hash| hash.to_hex()).as_deref() == Some(expected)
            }),
        name,
    )
}

fn arch_hash() -> Result<InfoHash, HarnessError> {
    InfoHash::from_hex("2e34989b1c60df821b2d046c884d8f4d1858b97a").map_err(failure)
}

fn text(bytes: &[u8]) -> Result<&str, HarnessError> {
    std::str::from_utf8(bytes).map_err(failure)
}
