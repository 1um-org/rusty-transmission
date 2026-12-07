//! Adversarial memory-leak and DoS hardening tests for `tr-codec` (`AGY-10/11/13/14`).

use std::time::{Duration, Instant};

use tr_codec::bitfield::Bitfield;
use tr_codec::geometry::BlockInfo;
use tr_codec::metainfo::{
    MAX_MAGNET_URI_BYTES, MAX_NAME_BYTES, MAX_PATH_BYTES, TorrentFile, ensure_unique_paths,
    is_legal_piece_size, parse_magnet, parse_torrent,
};
use tr_codec::resume::{ResumeData, ResumeShape, decode, encode};
use tr_codec::{CodecError, Style};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TEN_TIB: u64 = 10 * 1024 * 1024 * 1024 * 1024;
const PIECES_10_TIB: u32 = 655_360;
const BLOCKS_10_TIB: u32 = 671_088_640;

fn push_bbytes(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(bytes.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(bytes);
}

fn finish_info(out: &mut Vec<u8>, name: &[u8], piece_len: u64) {
    out.extend_from_slice(b"4:name");
    push_bbytes(out, name);
    out.extend_from_slice(b"12:piece lengthi");
    out.extend_from_slice(piece_len.to_string().as_bytes());
    out.extend_from_slice(b"e6:pieces20:aaaaaaaaaaaaaaaaaaaaee");
}

fn single_torrent(name: &[u8], length: u64, piece_len: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(name.len() + 128);
    out.extend_from_slice(b"d4:infod6:lengthi");
    out.extend_from_slice(length.to_string().as_bytes());
    out.push(b'e');
    finish_info(&mut out, name, piece_len);
    out
}

fn multi_torrent<I, J, B>(name: &[u8], files: I, piece_len: u64) -> Vec<u8>
where
    I: IntoIterator<Item = J>,
    J: IntoIterator<Item = B>,
    B: AsRef<[u8]>,
{
    let mut out = Vec::with_capacity(name.len() + 256);
    out.extend_from_slice(b"d4:infod5:filesl");
    for comps in files {
        out.extend_from_slice(b"d6:lengthi1e4:pathl");
        for comp in comps {
            push_bbytes(&mut out, comp.as_ref());
        }
        out.extend_from_slice(b"ee");
    }
    out.push(b'e');
    finish_info(&mut out, name, piece_len);
    out
}

fn file_entry(path: &str) -> TorrentFile {
    TorrentFile {
        path: path.to_owned(),
        length: 1,
        begin_piece: 0,
        end_piece: 0,
        is_pad: false,
    }
}

#[test]
fn agy10_single_file_slash_bomb_rejected() {
    let joined_slash = vec!["a"; 2_500].join("/");
    assert!(joined_slash.len() > MAX_PATH_BYTES);

    let one_comp = multi_torrent(b"root", [[joined_slash.as_bytes()]], 16_384);
    assert!(parse_torrent(&one_comp).is_err());

    let split_bomb = multi_torrent(b"root", [vec![b"a".as_slice(); 2_500]], 16_384);
    assert!(parse_torrent(&split_bomb).is_err());

    let single_bomb = single_torrent(joined_slash.as_bytes(), 1, 16_384);
    assert!(parse_torrent(&single_bomb).is_err());
}

#[test]
fn agy10_five_thousand_deep_disjoint_paths_no_seen_dirs_blowup() -> TestResult {
    let tail = vec!["a"; 350].join("/");
    let mut raw = Vec::with_capacity(5_000 * (tail.len() + 40));
    raw.extend_from_slice(b"d4:infod5:filesl");
    for i in 0..5_000usize {
        let p = format!("d{i:04}/{tail}");
        raw.extend_from_slice(b"d6:lengthi1e4:pathl");
        push_bbytes(&mut raw, p.as_bytes());
        raw.extend_from_slice(b"ee");
    }
    raw.push(b'e');
    finish_info(&mut raw, b"r", 16_384);

    let start = Instant::now();
    let meta = parse_torrent(&raw)?;
    let elapsed = start.elapsed();
    assert_eq!(meta.files.len(), 5_000);
    assert!(
        elapsed < Duration::from_secs(5),
        "5k deep disjoint paths took {elapsed:?}; indicates quadratic seen_dirs blowup"
    );
    Ok(())
}

#[test]
fn agy10_component_sort_prefix_collision_with_dot_sibling() {
    let bad_sets: [&[&str]; 3] = [
        &["a/b", "a/b.txt", "a/b/d"],
        &["a/b", "a/b-c", "a/b/d"],
        &["a/b/d", "a/b.txt", "a/B"],
    ];
    for bad in bad_sets {
        let entries: Vec<TorrentFile> = bad.iter().map(|p| file_entry(p)).collect();
        assert!(ensure_unique_paths(&entries).is_err(), "{bad:?}");
        let raw = multi_torrent(b"root", bad.iter().map(|p| p.split('/')), 16_384);
        assert!(parse_torrent(&raw).is_err(), "parse_torrent {bad:?}");
    }

    let ok_sets: [&[&str]; 2] = [&["a/b", "a/b.txt"], &["a/b", "a/b-c", "a/b.txt"]];
    for good in ok_sets {
        let entries: Vec<TorrentFile> = good.iter().map(|p| file_entry(p)).collect();
        assert!(ensure_unique_paths(&entries).is_ok(), "{good:?}");
        let raw = multi_torrent(b"root", good.iter().map(|p| p.split('/')), 16_384);
        assert!(parse_torrent(&raw).is_ok(), "parse_torrent {good:?}");
    }
}

#[test]
fn agy11_name_cap_and_joined_total_path_budget() {
    let over_name = vec![b'n'; MAX_NAME_BYTES + 1];
    assert!(parse_torrent(&single_torrent(&over_name, 1, 16_384)).is_err());

    let lossy_name = vec![0xffu8; 100];
    assert!(parse_torrent(&single_torrent(&lossy_name, 1, 16_384)).is_err());

    let exact_name = "n".repeat(MAX_NAME_BYTES);
    let exact_rel = "f".repeat(MAX_PATH_BYTES - MAX_NAME_BYTES - 1);
    assert_eq!(exact_name.len() + 1 + exact_rel.len(), MAX_PATH_BYTES);
    let exact_raw = multi_torrent(exact_name.as_bytes(), [[&exact_rel]], 16_384);
    assert!(parse_torrent(&exact_raw).is_ok());

    let over_rel = "f".repeat(MAX_PATH_BYTES - MAX_NAME_BYTES);
    assert_eq!(exact_name.len() + 1 + over_rel.len(), MAX_PATH_BYTES + 1);
    let over_raw = multi_torrent(exact_name.as_bytes(), [[&over_rel]], 16_384);
    assert!(parse_torrent(&over_raw).is_err());

    let pad = "p".repeat(3_794);
    let mut raw = Vec::with_capacity(8_500 * 3_830);
    raw.extend_from_slice(b"d4:infod5:filesl");
    for i in 0..8_500usize {
        let rel = format!("{i:05}_{pad}");
        raw.extend_from_slice(b"d6:lengthi1e4:pathl");
        push_bbytes(&mut raw, rel.as_bytes());
        raw.extend_from_slice(b"ee");
    }
    raw.push(b'e');
    finish_info(&mut raw, exact_name.as_bytes(), 16_384);
    assert!(parse_torrent(&raw).is_err());
}

#[test]
fn agy13_magnet_webseed_cap_dedup_and_uri_limit() -> TestResult {
    let hash = "d2354010a3ca4ade5b7427bb093a62a3899ff381";
    let mut uri = format!("magnet:?xt=urn:btih:{hash}");
    for i in 0..300usize {
        uri.push_str(&format!("&ws=http%3A%2F%2Fw{i}.example%2Ff"));
    }
    for _ in 0..50 {
        uri.push_str("&ws=http%3A%2F%2Fw0.example%2Ff");
    }
    let parsed = parse_magnet(&uri)?;
    assert_eq!(parsed.webseeds.len(), 256);
    let unique: std::collections::HashSet<&str> =
        parsed.webseeds.iter().map(String::as_str).collect();
    assert_eq!(unique.len(), 256);

    let mut dup_uri = format!("magnet:?xt=urn:btih:{hash}");
    for _ in 0..10 {
        dup_uri.push_str("&ws=http%3A%2F%2Fdup.example%2Ff");
    }
    assert_eq!(parse_magnet(&dup_uri)?.webseeds.len(), 1);

    let mut huge = format!("magnet:?xt=urn:btih:{hash}&dn=");
    huge.push_str(&"a".repeat(MAX_MAGNET_URI_BYTES - huge.len() + 1));
    assert!(matches!(
        parse_magnet(&huge),
        Err(CodecError::TooLarge {
            max: MAX_MAGNET_URI_BYTES
        })
    ));
    Ok(())
}

#[test]
fn agy14_piece_size_and_block_count_caps_preserve_compat() -> TestResult {
    let max_ps = BlockInfo::MAX_PIECE_SIZE;
    for bad in [
        u64::from(max_ps) + 1,
        512 * 1024 * 1024,
        u64::from(u32::MAX),
    ] {
        let err = parse_torrent(&single_torrent(b"a", 1, bad)).err();
        assert!(
            matches!(&err, Some(e) if format!("{e:?}").contains("piece length")),
            "piece length {bad} must fail with 'piece length', got {err:?}"
        );
    }

    assert!(BlockInfo::new(1024 * 1024, max_ps + 1).is_err());
    let max_total = u64::from(BlockInfo::MAX_BLOCKS) * u64::from(BlockInfo::BLOCK_SIZE);
    assert!(BlockInfo::new(max_total + 1, max_ps).is_err());

    assert!(parse_torrent(&single_torrent(b"a", 1, 64 * 1024 * 1024)).is_ok());
    assert!(parse_torrent(&single_torrent(b"a", 1, u64::from(max_ps))).is_ok());
    assert!(is_legal_piece_size(64 * 1024 * 1024));
    assert!(is_legal_piece_size(max_ps));
    assert!(!is_legal_piece_size(512 * 1024 * 1024));

    let ten_tib = BlockInfo::new(TEN_TIB, 16 * 1024 * 1024)?;
    assert_eq!(ten_tib.block_count(), BLOCKS_10_TIB);
    let max_ok = BlockInfo::new(max_total, max_ps)?;
    assert_eq!(max_ok.block_count(), BlockInfo::MAX_BLOCKS);
    assert_eq!(BlockInfo::new(48 * 1024, 24 * 1024)?.piece_count(), 2);
    Ok(())
}

#[test]
fn agy14_resume_encode_has_none_and_has_all_bounded_capacity() -> TestResult {
    for has_all in [false, true] {
        let mut pieces = Bitfield::new(PIECES_10_TIB as usize);
        let mut blocks = Bitfield::new(BLOCKS_10_TIB as usize);
        if has_all {
            pieces.set_has_all();
            blocks.set_has_all();
        } else {
            pieces.set_has_none();
            blocks.set_has_none();
        }
        assert!(pieces.raw_slice().is_none() && blocks.raw_slice().is_none());
        let data = ResumeData {
            pieces: Some(pieces),
            blocks: Some(blocks),
            mtimes: vec![1],
            ..ResumeData::default()
        };
        for style in [Style::Tr4, Style::Tr5] {
            let encoded = encode(&data, style);
            assert!(
                encoded.capacity() <= 4_096,
                "has_all={has_all} {style:?}: capacity {} > 4096",
                encoded.capacity()
            );
        }
    }

    let mut sparse = Bitfield::new(64);
    sparse.set(0, true);
    sparse.set(63, true);
    assert_eq!(sparse.raw_slice(), Some(sparse.raw().as_slice()));
    let data = ResumeData {
        pieces: Some(sparse.clone()),
        ..ResumeData::default()
    };
    let enc = encode(&data, Style::Tr5);
    let shape = ResumeShape {
        file_sizes: &[64 * 16_384],
        piece_count: 64,
        block_count: 64,
    };
    let dec = decode(&enc, Some(shape))?;
    assert_eq!(dec.pieces.as_ref().map(Bitfield::raw), Some(sparse.raw()));
    Ok(())
}
