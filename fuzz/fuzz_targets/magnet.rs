#![no_main]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;
use tr_codec::crypto::{sha1_digest, sha256_digest};
use tr_codec::metainfo::magnet::{
    get_metadata_piece, is_valid_metadata_size, MAX_MAGNET_URI_BYTES,
};
use tr_codec::metainfo::{makemeta, parse_magnet, parse_torrent, MakemetaInput, MetadataDownload};
use tr_codec::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};
use tr_codec::{InfoHash, InfoHashV2};

const MAX_RAW_MAGNET: usize = MAX_MAGNET_URI_BYTES + 1;

fuzz_target!(|input: &[u8]| {
    let raw = input
        .get(..input.len().min(MAX_RAW_MAGNET))
        .unwrap_or_default();
    if !check_raw(raw) {
        std::process::abort();
    }
    if let Some(&[tag, length]) = input.first_chunk::<2>() {
        if !check(tag, length) {
            std::process::abort();
        }
    }
});

fn check_raw(data: &[u8]) -> bool {
    let uri = String::from_utf8_lossy(data);
    if let Ok(value) = parse_magnet(&uri) {
        if value.name.is_empty() || (value.info_hash.is_none() && value.info_hash_v2.is_none()) {
            return false;
        }
    }
    if data.is_empty() {
        return true;
    }
    let Ok(mut download) = MetadataDownload::new(data.len()) else {
        return false;
    };
    let count = download.piece_count();
    for (index, chunk) in data.chunks(METADATA_PIECE_SIZE).enumerate() {
        let expect_complete = index + 1 == count;
        if download.set_metadata_piece(index, chunk) != Ok(expect_complete) {
            return false;
        }
    }
    download.metadata() == data && download.is_complete()
}

fn check(tag: u8, length: u8) -> bool {
    let data = vec![tag; usize::from(length) + 1];
    let v1 = InfoHash::from_bytes(sha1_digest(&data));
    let v2 = InfoHashV2::from_bytes(sha256_digest(&data));
    let uri = format!("magnet:?xt=urn:btih:{v1}&xt=urn:btmh:1220{v2}&dn=fixture%20{tag}");
    let Ok(magnet) = parse_magnet(&uri) else {
        return false;
    };
    let name = format!("fixture {tag}");
    if magnet.info_hash != Some(v1)
        || magnet.info_hash_v2 != Some(v2)
        || magnet.name != name
        || !matches!(parse_magnet(&v1.to_hex()), Ok(value) if value.info_hash == Some(v1))
    {
        return false;
    }

    let Some(canonical) = magnet.to_magnet() else {
        return false;
    };
    if !matches!(parse_magnet(&canonical), Ok(value) if value.info_hash == Some(v1) && value.name == name)
    {
        return false;
    }

    let source = "x".repeat(if tag & 1 == 0 {
        0
    } else {
        METADATA_PIECE_SIZE + usize::from(length)
    });
    let Ok(bytes) = makemeta(&MakemetaInput {
        name: "fixture",
        files: &[("fixture", data.len() as u64)],
        piece_size: 16_384,
        piece_hashes: &[sha1_digest(&data)],
        source: &source,
        ..MakemetaInput::default()
    }) else {
        return false;
    };
    let Ok(meta) = parse_torrent(&bytes) else {
        return false;
    };
    check_metadata(&bytes, &meta)
}

fn check_metadata(bytes: &[u8], meta: &tr_codec::metainfo::TorrentMetainfo) -> bool {
    let Some(hash) = meta.info_hash else {
        return false;
    };
    let Ok(magnet) = parse_magnet(&format!("magnet:?xt=urn:btih:{hash}")) else {
        return false;
    };
    let Ok(mut download) = MetadataDownload::new(meta.info_dict_size) else {
        return false;
    };
    let count = meta.info_dict_size.div_ceil(METADATA_PIECE_SIZE);
    if !is_valid_metadata_size(MAX_METADATA_SIZE)
        || is_valid_metadata_size(0)
        || is_valid_metadata_size(MAX_METADATA_SIZE + 1)
        || download.piece_count() != count
        || download.is_complete()
    {
        return false;
    }
    for index in (0..count).rev() {
        let Some(piece) = get_metadata_piece(bytes, meta, index) else {
            return false;
        };
        if download.piece_length(index) != Some(piece.len())
            || download.set_metadata_piece(index, piece) != Ok(index == 0)
            || download.set_metadata_piece(index, piece) != Ok(false)
        {
            return false;
        }
    }
    let raw_info = meta
        .info_dict_offset
        .checked_add(meta.info_dict_size)
        .and_then(|end| bytes.get(meta.info_dict_offset..end));
    download.is_complete()
        && Some(download.metadata()) == raw_info
        && download.percent() == 1.0
        && get_metadata_piece(bytes, meta, count).is_none()
        && matches!(
            download.finalize_torrent(&hash, &magnet),
            Ok((rebuilt, parsed)) if parsed.info_hash == Some(hash)
                && parsed.files == meta.files
                && parsed.pieces == meta.pieces
                && matches!(parse_torrent(&rebuilt), Ok(roundtrip) if roundtrip == parsed)
        )
}
