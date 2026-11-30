#![forbid(unsafe_code)]

mod common;

#[path = "metainfo/show.rs"]
mod show;

use std::error::Error;

use tr_codec::bencode::{self, BencValue, MAX_DEPTH_METAINFO};
use tr_codec::metainfo::{
    AnnounceList, MakemetaInput, TorrentMetainfo, is_subpath_sanitized, makemeta, parse_torrent,
};
use tr_codec::{CodecError, InfoHash};

use common::fixture;

fn core(name: &str) -> Result<TorrentMetainfo, Box<dyn Error>> {
    let bytes = fixture(&format!("libtransmission/{name}"))?;
    parse_torrent(bytes).map_err(|error| format!("{name}: {error}").into())
}

#[test]
fn core_torrents_have_v1_metadata_and_android_span() -> Result<(), Box<dyn Error>> {
    for name in [
        "alice_in_wonderland_librivox_archive.torrent",
        "debian-11.2.0-amd64-DVD-1.iso.torrent",
        "perfect-pieces.torrent",
        "ubuntu-18.04.6-desktop-amd64.iso.torrent",
        "ubuntu-20.04.4-desktop-amd64.iso.torrent",
    ] {
        let metainfo = core(name)?;
        assert!(metainfo.has_v1_metadata(), "{name}");
        assert!(metainfo.info_hash.is_some(), "{name}");
    }
    let android = core("Android-x86 8.1 r6 iso.torrent")?;
    assert_eq!(android.info_dict_offset, 336);
    assert_eq!(android.info_dict_size, 26_583);
    let archlinux = core("archlinux-2025.05.01-x86_64.iso.torrent")?;
    let arch_hash = InfoHash::from_hex("2e34989b1c60df821b2d046c884d8f4d1858b97a")?;
    assert_eq!(archlinux.info_hash, Some(arch_hash));
    let gimp = core("gimp-2.10.32-1-arm64.dmg.torrent")?;
    let gimp_hash = InfoHash::from_hex("c047b87598f0f4c2bae51dadf4c9fa0269d2cb19")?;
    assert_eq!(gimp.info_hash, Some(gimp_hash));
    assert!(gimp.files.is_empty());
    assert!(fixture("libtransmission/debian-11.2.0-amd64-DVD-1.iso.torrent.added")?.is_empty());
    let dirs = std::str::from_utf8(fixture("libtransmission/user-dirs.dirs")?)?;
    let expected = r#"XDG_DOWNLOAD_DIR="$HOME/UserDirsDownloads""#;
    assert!(dirs.lines().any(|line| line == expected));
    Ok(())
}

#[test]
fn upstream_torrent_rejects_malformed_pieces_and_paths() -> Result<(), Box<dyn Error>> {
    for (name, expected) in [
        ("missing-pieces-key.torrent", "missing v1 metadata"),
        ("bad-pieces-key.torrent", "missing v1 metadata"),
        ("empty-pieces-key.torrent", "missing v1 metadata"),
        (
            "too-few-pieces.torrent",
            "'pieces' and torrent size mismatch: 7, 6",
        ),
        (
            "too-many-pieces.torrent",
            "'pieces' and torrent size mismatch: 5, 6",
        ),
        ("dup-pieces-key.torrent", "invalid duplicate 'pieces'"),
        (
            "invalid-pieces-length.torrent",
            "invalid 'pieces' size: 119",
        ),
        ("dup-files.torrent", "duplicate path:"),
    ] {
        let bytes = fixture(&format!("libtransmission/{name}"))?;
        match parse_torrent(bytes) {
            Err(CodecError::Invalid(message)) => {
                assert!(message.starts_with(expected), "{name}: {message}")
            }
            result => return Err(format!("{name}: {result:?}").into()),
        }
    }
    for (path, valid) in [
        ("5:a.txt", true),
        ("0:5:a.txt", true),
        ("0:0:", false),
        ("7:a/a.txt", true),
        ("1:.5:a.txt", true),
        ("5:a.txt1:.", true),
        ("2:..5:a.txt", true),
        ("5:a.txt2:..", true),
    ] {
        let bytes = format!(
            "d4:infod5:filesld6:lengthi2e4:pathl{path}eed6:lengthi2e4:pathl5:b.txteee4:name3:foo12:piece lengthi32768e6:pieces20:aaaaaaaaaaaaaaaaaaaaee"
        );
        assert_eq!(parse_torrent(bytes.as_bytes()).is_ok(), valid, "{path}");
    }
    for raw in ["", "dhe", "d10:short", "d10:longer than 10 characterse"] {
        assert!(parse_torrent(raw.as_bytes()).is_err(), "{raw:?}");
    }
    Ok(())
}

#[test]
fn upstream_webseed_and_file_path_fixtures() -> Result<(), Box<dyn Error>> {
    let debian = "https://cdimage.debian.org/cdimage";
    let dvd = "11.2.0//srv/cdbuilder.debian.org/dst/deb-cd/weekly-builds/amd64/iso-dvd/debian-11.2.0-amd64-DVD-1.iso";
    let expected = [
        format!("{debian}/release/{dvd}"),
        format!("{debian}/archive/{dvd}"),
    ];
    let torrent = core("debian-11.2.0-amd64-DVD-1.iso.torrent")?;
    assert_eq!(torrent.webseeds, expected);
    let first = "http://www.webseed-one.com/";
    let tracker_list = core("webseed-getright-list.torrent")?;
    assert_eq!(tracker_list.webseeds, [first, "http://webseed-two.com/"]);
    let tracker_string = core("webseed-getright-string.torrent")?;
    assert_eq!(tracker_string.webseeds, [first]);

    let unicode = core("bad-utf8-path.torrent")?;
    let files = unicode.files.iter();
    let paths: Vec<_> = files.map(|file| file.path.as_str()).collect();
    let expected = ["bad-utf8-path/πfile.😀😀😀", "bad-utf8-path/file�.foo"];
    assert_eq!(paths, expected);
    let alice = core("alice_in_wonderland_librivox_archive.torrent")?;
    assert_eq!(alice.primary_mime_type(), "audio/mpeg");

    for path in [".", ".."] {
        assert!(!is_subpath_sanitized(path, false));
        assert!(!is_subpath_sanitized(path, true));
    }
    for path in [
        "foo.",
        "foo..",
        " foo ",
        " foo",
        "foo ",
        "COM1",
        "COM1.txt",
        "Com1",
        "com1",
        "hell:o.txt",
        "hell\to.txt",
    ] {
        assert!(!is_subpath_sanitized(path, false), "{path:?}");
        assert_eq!(is_subpath_sanitized(path, true), !cfg!(windows), "{path:?}");
    }
    for path in [".foo", "com99.txt", "foo", "hello.txt", "hello#.txt"] {
        assert!(is_subpath_sanitized(path, false), "{path}");
        assert!(is_subpath_sanitized(path, true), "{path}");
    }
    Ok(())
}

#[test]
fn upstream_makemeta_single_and_multiple_file_roundtrip() -> Result<(), Box<dyn Error>> {
    let mut trackers = AnnounceList::new();
    let first_url = "udp://tracker.openbittorrent.com:80";
    trackers.add(first_url, 0);
    let seeds = ["https://www.example.com/linux.iso".to_owned()];
    let mut input = MakemetaInput {
        name: "linux.iso",
        files: &[("linux.iso", 100)],
        piece_size: 16_384,
        piece_hashes: &[[42; 20]],
        announce_list: Some(&trackers),
        webseeds: &seeds,
        comment: "This is the comment",
        source: "This is the source",
        created_by: "Transmission test",
        now_unix: 1_756_689_844,
        ..MakemetaInput::default()
    };
    let bytes = makemeta(&input)?;
    let top = bencode::decode(&bytes, MAX_DEPTH_METAINFO)?;
    let announce = top.get(b"announce").and_then(BencValue::as_str);
    assert_eq!(announce, Some(first_url));
    assert!(top.get(b"announce-list").is_none());
    let single = parse_torrent(&bytes)?;
    assert_eq!(single.name, input.name);
    let file = single.files.first().ok_or("missing file")?;
    assert_eq!((file.path.as_str(), file.length), ("linux.iso", 100));
    assert_eq!(single.comment, input.comment);
    assert_eq!(single.source, input.source);
    assert_eq!(single.creator, input.created_by);
    assert_eq!(single.date_created, input.now_unix);
    assert_eq!(single.webseeds, seeds);
    assert!(!single.is_private);

    input.is_private = true;
    let private = parse_torrent(&makemeta(&input)?)?;
    assert!(private.is_private);
    assert_ne!(private.info_hash, single.info_hash);
    input.source = "FOO";
    let sourced = parse_torrent(&makemeta(&input)?)?;
    assert_ne!(sourced.info_hash, private.info_hash);

    let mut multi_trackers = trackers.clone();
    multi_trackers.add("udp://tracker.publicbt.com:80", 1);
    input.announce_list = Some(&multi_trackers);
    input.anonymize = true;
    input.piece_size = 32_768;
    input.name = "root";
    let video = ("root/name.mp4", 20_000);
    let multi_files = [video, ("root/name.info", 2_048), ("root/SHA512sum", 139)];
    input.files = &multi_files;
    let multi_bytes = makemeta(&input)?;
    let top = bencode::decode(&multi_bytes, MAX_DEPTH_METAINFO)?;
    let tiers = top.get(b"announce-list").and_then(BencValue::as_list);
    assert_eq!(tiers.map(<[_]>::len), Some(2));
    let multi = parse_torrent(&multi_bytes)?;
    assert_eq!(multi.name, "root");
    assert_eq!(multi.piece_size, 32_768);
    assert_eq!(multi.primary_mime_type(), "video/mp4");
    let files = multi.files.iter();
    let files: Vec<_> = files.map(|f| (f.path.as_str(), f.length)).collect();
    assert_eq!(files, input.files);
    assert!(multi.creator.is_empty());
    assert_eq!(multi.date_created, 0);
    Ok(())
}
