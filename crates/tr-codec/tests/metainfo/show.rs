#![forbid(unsafe_code)]

use std::error::Error;

use tr_codec::bencode::{self, BencValue, MAX_DEPTH_METAINFO};
use tr_codec::crypto::sha256_digest;
use tr_codec::metainfo::parse_torrent;
use tr_codec::{CodecError, InfoHashV2};

use crate::common::fixture;

fn show_field<'a>(show: &'a str, key: &str) -> Option<&'a str> {
    show.lines()
        .filter_map(|line| line.trim_start().split_once(": "))
        .find_map(|(field, value)| (field == key).then_some(value))
}

#[test]
fn upstream_show_active_torrents_match_metadata() -> Result<(), Box<dyn Error>> {
    for name in [
        "Inner_Sanctum_movie_archive",
        "Thor_and_the_Amazon_Women.avi",
        "bitcomet.utf-8.special",
        "bittorrent-v2-hybrid-test",
        "hybrid-single-ubuntu-20.04.3-desktop-amd64.iso",
        "ubuntu-20.04.3-desktop-amd64.iso",
    ] {
        let bytes = fixture(&format!("utils/{name}.torrent"))?;
        let show = std::str::from_utf8(fixture(&format!("utils/{name}.show"))?)?;
        let meta = parse_torrent(bytes).map_err(|err| format!("{name}: {err}"))?;
        assert_eq!(Some(meta.name.as_str()), show_field(show, "Name"), "{name}");
        assert_eq!(
            meta.info_hash.map(|h| h.to_hex()).as_deref(),
            show_field(show, "Hash v1"),
            "{name}"
        );
        if let Some(v2) = show_field(show, "Hash v2") {
            assert_eq!(
                meta.info_hash_v2.map(|h| h.to_hex()).as_deref(),
                Some(v2),
                "{name}"
            );
        }
        let expected_count: u32 = show_field(show, "Piece Count")
            .ok_or("missing piece count")?
            .parse()?;
        assert_eq!(meta.piece_count, expected_count, "{name}");
        let source = (!meta.source.is_empty()).then_some(meta.source.as_str());
        assert_eq!(source, show_field(show, "Source"), "{name}");
        for file in show
            .split_once("\nFILES\n")
            .ok_or("missing FILES section")?
            .1
            .lines()
        {
            if let Some((path, _)) = file.trim().rsplit_once(" (") {
                assert!(
                    meta.files.iter().any(|entry| entry.path == path),
                    "{name}: {path}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn upstream_disabled_v2_show_matches_raw_info_hash() -> Result<(), Box<dyn Error>> {
    let bytes = fixture("utils/bittorrent-v2-test.torrent")?;
    let show = std::str::from_utf8(fixture("utils/bittorrent-v2-test.show")?)?;
    let torrent = bencode::decode(bytes, MAX_DEPTH_METAINFO)?;
    let info = torrent.get(b"info").ok_or("missing info dict")?;
    let key = b"4:info";
    let start = bytes
        .windows(key.len())
        .position(|window| window == key)
        .ok_or("missing raw info key")?
        + key.len();
    let suffix = bytes.get(start..).ok_or("invalid info offset")?;
    let (parsed, length) = bencode::decode_prefix(suffix, MAX_DEPTH_METAINFO)?;
    assert_eq!(info, &parsed);
    let raw = suffix.get(..length).ok_or("missing raw info dict")?;
    assert_eq!(
        info.get(b"meta version").and_then(BencValue::as_int),
        Some(2)
    );
    assert_eq!(
        info.get(b"name").and_then(BencValue::as_str),
        show_field(show, "Name")
    );
    assert_eq!(
        Some(InfoHashV2::from_bytes(sha256_digest(raw)).to_hex().as_str()),
        show_field(show, "Hash v2")
    );
    assert!(matches!(parse_torrent(bytes), Err(CodecError::Invalid(_))));
    Ok(())
}
